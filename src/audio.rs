use crate::config::PlaybackSession;
use crate::models::{AudioDeviceInfo, Track, WaveSettings};
use crate::yandex::YandexMusicClient;
use rand::Rng;
use rodio::buffer::SamplesBuffer;
use rodio::cpal::traits::{DeviceTrait, HostTrait};
use rodio::{OutputStream, OutputStreamHandle, Sink, Source};
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::f64::consts::{FRAC_PI_2, PI};
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{mpsc as std_mpsc, Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use tokio::sync::RwLock;

const EQ_FREQS: [f64; 5] = [60.0, 230.0, 910.0, 3600.0, 14000.0];
const EQ_Q: f64 = 1.1;
const PCM_CACHE_MAX: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn from_str(s: &str) -> Self {
        match s {
            "all" => Self::All,
            "one" => Self::One,
            _ => Self::Off,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::All => "all",
            Self::One => "one",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PlayerSnapshot {
    pub track: Option<Track>,
    pub queue: Vec<Track>,
    pub current_index: Option<usize>,
    pub is_playing: bool,
    pub is_loading: bool,
    pub is_preview: bool,
    pub wave_mode: bool,
    pub wave_station: String,
    pub wave_title: Option<String>,
    pub wave_diversity: String,
    pub wave_mood: String,
    pub wave_language: String,
    pub autoplay: bool,
    pub autoplay_start_index: Option<usize>,
    pub crossfade_secs: u32,
    pub sleep_timer_remaining_secs: Option<u64>,
    pub sleep_timer_end_of_track: bool,
    pub bitrate_kbps: u32,
    pub position_secs: f64,
    pub duration_secs: f64,
    pub volume: f32,
    pub muted: bool,
    pub shuffle: bool,
    pub repeat_mode: RepeatMode,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PositionTick {
    pub position_secs: f64,
    pub duration_secs: f64,
    pub sleep_timer_remaining_secs: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct AudioInitConfig {
    pub volume: f32,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub wave_diversity: String,
    pub wave_mood: String,
    pub wave_language: String,
    pub autoplay: bool,
    pub normalize_volume: bool,
    pub crossfade_secs: u32,
    pub eq_enabled: bool,
    pub eq_bands: [f32; 5],
    pub output_device: Option<String>,
}

/// Lock-free real-time 5-band EQ parameters shared with the audio callback thread.
pub struct EqRuntime {
    enabled: AtomicBool,
    gains_tenths: [AtomicI32; 5],
    version: AtomicU64,
}

impl EqRuntime {
    fn new(enabled: bool, bands: [f32; 5]) -> Self {
        let rt = Self {
            enabled: AtomicBool::new(enabled),
            gains_tenths: [
                AtomicI32::new(0),
                AtomicI32::new(0),
                AtomicI32::new(0),
                AtomicI32::new(0),
                AtomicI32::new(0),
            ],
            version: AtomicU64::new(1),
        };
        rt.update(enabled, bands);
        rt
    }

    fn update(&self, enabled: bool, bands: [f32; 5]) {
        self.enabled.store(enabled, Ordering::Relaxed);
        for (i, &g) in bands.iter().enumerate() {
            let safe = if g.is_finite() { g.clamp(-12.0, 12.0) } else { 0.0 };
            self.gains_tenths[i].store((safe * 10.0).round() as i32, Ordering::Relaxed);
        }
        self.version.fetch_add(1, Ordering::Release);
    }

    fn snapshot(&self) -> (bool, [f64; 5], u64) {
        let ver = self.version.load(Ordering::Acquire);
        let en = self.enabled.load(Ordering::Relaxed);
        let mut g = [0.0_f64; 5];
        for i in 0..5 {
            g[i] = (self.gains_tenths[i].load(Ordering::Relaxed) as f64) / 10.0;
        }
        (en, g, ver)
    }
}

#[derive(Clone, Copy)]
struct BiquadCoeffs {
    active: bool,
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

impl BiquadCoeffs {
    const BYPASS: Self = Self {
        active: false,
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    };

    fn peaking(sample_rate: f64, freq: f64, q: f64, gain_db: f64) -> Self {
        if gain_db.abs() < 0.05 || sample_rate <= 0.0 || freq >= sample_rate * 0.45 {
            return Self::BYPASS;
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;

        Self {
            active: true,
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }
}

pub fn list_audio_output_devices() -> Vec<AudioDeviceInfo> {
    let host = rodio::cpal::default_host();
    let default_name = host
        .default_output_device()
        .and_then(|d| d.name().ok());
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    if let Ok(devs) = host.output_devices() {
        for d in devs {
            if let Ok(name) = d.name() {
                if !name.trim().is_empty() && seen.insert(name.clone()) {
                    let is_default = default_name.as_deref() == Some(name.as_str());
                    out.push(AudioDeviceInfo { name, is_default });
                }
            }
        }
    }
    out.sort_by(|a, b| b.is_default.cmp(&a.is_default).then_with(|| a.name.cmp(&b.name)));
    out
}

fn open_output_stream(
    preferred_name: Option<&str>,
) -> Result<(OutputStream, OutputStreamHandle), String> {
    if let Some(target) = preferred_name.filter(|s| !s.trim().is_empty()) {
        let host = rodio::cpal::default_host();
        if let Ok(devs) = host.output_devices() {
            for dev in devs {
                if dev.name().ok().as_deref() == Some(target) {
                    if let Ok(pair) = OutputStream::try_from_device(&dev) {
                        return Ok(pair);
                    }
                }
            }
        }
    }
    OutputStream::try_default().map_err(|_| "No audio output device available".to_string())
}

pub struct DecodedChunk {
    pub samples: Vec<f32>,
    pub channels: u16,
    pub sample_rate: u32,
    pub norm_gain: f32,
}

struct CountingSource {
    inner: SamplesBuffer<f32>,
    channels: u16,
    sample_rate: u32,
    sample_in_frame: u16,
    track_gen: u64,
    active_gen: Arc<AtomicU64>,
    frames_played: Arc<AtomicU64>,
    eq_runtime: Arc<EqRuntime>,
    eq_version: u64,
    eq_enabled: bool,
    eq_coeffs: [BiquadCoeffs; 5],
    eq_state: [[[f64; 2]; 8]; 5], // [band][channel][z1, z2]
    check_counter: u16,
}

impl CountingSource {
    fn new(
        samples: Vec<f32>,
        channels: u16,
        sample_rate: u32,
        track_gen: u64,
        active_gen: Arc<AtomicU64>,
        frames_played: Arc<AtomicU64>,
        active_sample_rate: Arc<AtomicU64>,
        eq_runtime: Arc<EqRuntime>,
    ) -> Self {
        let sr = sample_rate.max(1);
        active_sample_rate.store(sr as u64, Ordering::Relaxed);
        let mut src = Self {
            inner: SamplesBuffer::new(channels, sr, samples),
            channels: channels.max(1),
            sample_rate: sr,
            sample_in_frame: 0,
            track_gen,
            active_gen,
            frames_played,
            eq_runtime,
            eq_version: 0,
            eq_enabled: false,
            eq_coeffs: [BiquadCoeffs::BYPASS; 5],
            eq_state: [[[0.0; 2]; 8]; 5],
            check_counter: 0,
        };
        src.refresh_eq_if_needed();
        src
    }

    fn refresh_eq_if_needed(&mut self) {
        let cur_ver = self.eq_runtime.version.load(Ordering::Acquire);
        if cur_ver == self.eq_version {
            return;
        }
        let (enabled, gains, ver) = self.eq_runtime.snapshot();
        self.eq_version = ver;
        self.eq_enabled = enabled;
        if enabled {
            for (i, &freq) in EQ_FREQS.iter().enumerate() {
                self.eq_coeffs[i] =
                    BiquadCoeffs::peaking(self.sample_rate as f64, freq, EQ_Q, gains[i]);
            }
        }
    }
}

impl Iterator for CountingSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let raw = self.inner.next()?;
        let ch = (self.sample_in_frame as usize).min(7);
        self.sample_in_frame += 1;
        if self.sample_in_frame >= self.channels {
            self.sample_in_frame = 0;
            // Only the currently active track generation advances the position clock
            // so overlapping crossfade sinks never double-count playback frames.
            if self.track_gen == self.active_gen.load(Ordering::Relaxed) {
                self.frames_played.fetch_add(1, Ordering::Relaxed);
            }
            self.check_counter = self.check_counter.wrapping_add(1);
            if self.check_counter & 0xFF == 0 {
                self.refresh_eq_if_needed();
            }
        }
        if !self.eq_enabled {
            return Some(raw);
        }
        let mut x = raw as f64;
        for b in 0..5 {
            let c = self.eq_coeffs[b];
            if !c.active {
                continue;
            }
            let st = &mut self.eq_state[b][ch];
            let y = c.b0 * x + st[0];
            st[0] = c.b1 * x - c.a1 * y + st[1];
            st[1] = c.b2 * x - c.a2 * y;
            x = y;
        }
        Some((x as f32).clamp(-0.995, 0.995))
    }
}

impl Source for CountingSource {
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
}

pub fn decode_audio_bytes(bytes: Arc<[u8]>, hint_ext: Option<&str>) -> Result<DecodedChunk, String> {
    let cursor = Cursor::new(bytes);
    let mss = MediaSourceStream::new(Box::new(cursor), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = hint_ext {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions {
                enable_gapless: true,
                ..Default::default()
            },
            &MetadataOptions::default(),
        )
        .map_err(|e| format!("Audio probe failed: {e}"))?;

    let mut format = probed.format;

    let (track_id, codec_params) = {
        let track = format
            .tracks()
            .iter()
            .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
            .ok_or_else(|| "No decodable audio track found".to_string())?;
        (track.id, track.codec_params.clone())
    };

    let mut decoder = symphonia::default::get_codecs()
        .make(&codec_params, &DecoderOptions::default())
        .map_err(|e| format!("Audio decoder init failed: {e}"))?;

    let mut out_channels: u16 = codec_params
        .channels
        .map(|c| c.count() as u16)
        .unwrap_or(2);
    let mut out_sample_rate: u32 = codec_params.sample_rate.unwrap_or(44100);
    // Pre-allocate PCM buffer from container frame estimate to avoid repeated multi-MB reallocations.
    let estimated_samples = codec_params
        .n_frames
        .and_then(|f| f.checked_mul(out_channels as u64))
        .map(|n| (n as usize).min(60_000_000))
        .unwrap_or(0);
    let mut out_samples: Vec<f32> = Vec::with_capacity(estimated_samples);
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(SymphoniaError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(_) => break,
        };

        if packet.track_id() != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(decoded) => {
                let spec = *decoded.spec();
                out_channels = spec.channels.count() as u16;
                out_sample_rate = spec.rate;

                let capacity = decoded.capacity() as u64;
                let buf = sample_buf.get_or_insert_with(|| SampleBuffer::<f32>::new(capacity, spec));
                if buf.capacity() < decoded.frames() * spec.channels.count() {
                    *buf = SampleBuffer::<f32>::new(capacity, spec);
                }
                buf.copy_interleaved_ref(decoded);
                out_samples.extend_from_slice(buf.samples());
            }
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(SymphoniaError::IoError(_)) => break,
            Err(_) => break,
        }
    }

    if out_samples.is_empty() {
        return Err("Decoded audio chunk is empty".into());
    }

    // Compute RMS loudness normalization gain once on the blocking decode thread.
    let mut sum_sq = 0.0_f64;
    let mut peak = 0.0_f32;
    for &s in &out_samples {
        let a = s.abs();
        if a > peak {
            peak = a;
        }
        sum_sq += (s as f64) * (s as f64);
    }
    let rms = (sum_sq / out_samples.len() as f64).sqrt() as f32;
    let norm_gain = if rms > 0.005 && peak > 0.01 {
        let target_rms = 0.18_f32;
        let max_safe = 0.98_f32 / peak;
        (target_rms / rms).clamp(0.45, 2.2).min(max_safe)
    } else {
        1.0
    };

    Ok(DecodedChunk {
        samples: out_samples,
        channels: out_channels,
        sample_rate: out_sample_rate,
        norm_gain,
    })
}

enum AudioOutputCmd {
    ResetAndSetVolume(f32),
    Append(CountingSource),
    CrossfadeTo {
        source: CountingSource,
        fade_ms: u64,
        target_gain: f32,
    },
    SwitchDevice {
        device_name: Option<String>,
        volume: f32,
    },
    Play,
    Pause,
    SetVolume(f32),
}

struct FadeState {
    sink: Sink,
    started: Instant,
    duration: Duration,
    target_gain: f32,
}

struct AudioOutput {
    tx: std_mpsc::Sender<AudioOutputCmd>,
    is_empty: Arc<AtomicBool>,
}

impl AudioOutput {
    fn spawn(initial_device: Option<String>) -> Result<Self, String> {
        let (tx, rx) = std_mpsc::channel::<AudioOutputCmd>();
        let is_empty = Arc::new(AtomicBool::new(true));
        let e_clone = is_empty.clone();

        let (init_tx, init_rx) = std_mpsc::channel::<Result<(), String>>();

        std::thread::Builder::new()
            .name("onda-audio-out".into())
            .spawn(move || {
                let Ok((mut _stream, mut handle)) = open_output_stream(initial_device.as_deref())
                else {
                    let _ = init_tx.send(Err("No audio output device available".into()));
                    return;
                };

                let Ok(mut sink) = Sink::try_new(&handle) else {
                    let _ = init_tx.send(Err("Failed to create audio sink".into()));
                    return;
                };

                let mut fading: Option<FadeState> = None;
                let _ = init_tx.send(Ok(()));

                let apply_cmd = |cmd: AudioOutputCmd,
                                 stream: &mut OutputStream,
                                 handle: &mut OutputStreamHandle,
                                 sink: &mut Sink,
                                 fading: &mut Option<FadeState>| match cmd {
                    AudioOutputCmd::ResetAndSetVolume(vol) => {
                        if let Some(f) = fading.take() {
                            f.sink.stop();
                        }
                        sink.stop();
                        if let Ok(new_sink) = Sink::try_new(handle) {
                            new_sink.set_volume(vol);
                            *sink = new_sink;
                        }
                    }
                    AudioOutputCmd::Append(src) => {
                        sink.append(src);
                    }
                    AudioOutputCmd::CrossfadeTo {
                        source,
                        fade_ms,
                        target_gain,
                    } => {
                        if let Some(prev_f) = fading.take() {
                            prev_f.sink.stop();
                        }
                        if let Ok(new_sink) = Sink::try_new(handle) {
                            new_sink.set_volume(0.0);
                            new_sink.append(source);
                            new_sink.play();
                            let old_sink = std::mem::replace(sink, new_sink);
                            *fading = Some(FadeState {
                                sink: old_sink,
                                started: Instant::now(),
                                duration: Duration::from_millis(fade_ms.max(100)),
                                target_gain,
                            });
                        }
                    }
                    AudioOutputCmd::SwitchDevice {
                        device_name,
                        volume,
                    } => {
                        if let Some(f) = fading.take() {
                            f.sink.stop();
                        }
                        sink.stop();
                        if let Ok((new_stream, new_handle)) =
                            open_output_stream(device_name.as_deref())
                        {
                            if let Ok(new_sink) = Sink::try_new(&new_handle) {
                                new_sink.set_volume(volume);
                                *stream = new_stream;
                                *handle = new_handle;
                                *sink = new_sink;
                            }
                        }
                    }
                    AudioOutputCmd::Play => {
                        sink.play();
                    }
                    AudioOutputCmd::Pause => {
                        if let Some(f) = fading.take() {
                            f.sink.stop();
                        }
                        sink.pause();
                    }
                    AudioOutputCmd::SetVolume(vol) => {
                        if let Some(ref mut f) = fading {
                            f.target_gain = vol;
                        } else {
                            sink.set_volume(vol);
                        }
                    }
                };

                loop {
                    let wait = if fading.is_some() {
                        Duration::from_millis(20)
                    } else {
                        Duration::from_millis(50)
                    };
                    match rx.recv_timeout(wait) {
                        Ok(cmd) => {
                            apply_cmd(cmd, &mut _stream, &mut handle, &mut sink, &mut fading);
                            while let Ok(more) = rx.try_recv() {
                                apply_cmd(more, &mut _stream, &mut handle, &mut sink, &mut fading);
                            }
                            e_clone.store(sink.empty(), Ordering::SeqCst);
                        }
                        Err(std_mpsc::RecvTimeoutError::Timeout) => {
                            if let Some(ref f) = fading {
                                let t = (f.started.elapsed().as_secs_f64()
                                    / f.duration.as_secs_f64())
                                .clamp(0.0, 1.0);
                                let fade_out = (t * FRAC_PI_2).cos() as f32 * f.target_gain;
                                let fade_in = (t * FRAC_PI_2).sin() as f32 * f.target_gain;
                                f.sink.set_volume(fade_out.max(0.0));
                                sink.set_volume(fade_in.max(0.0));
                                if t >= 1.0 || f.sink.empty() {
                                    let done = fading.take();
                                    if let Some(d) = done {
                                        d.sink.stop();
                                        sink.set_volume(d.target_gain);
                                    }
                                }
                            }
                            e_clone.store(sink.empty(), Ordering::SeqCst);
                        }
                        Err(std_mpsc::RecvTimeoutError::Disconnected) => {
                            if let Some(f) = fading.take() {
                                f.sink.stop();
                            }
                            sink.stop();
                            break;
                        }
                    }
                }
            })
            .map_err(|e| format!("Failed to spawn audio thread: {e}"))?;

        match init_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => Ok(Self { tx, is_empty }),
            Ok(Err(e)) => Err(e),
            Err(_) => Err("Audio output initialization timed out".into()),
        }
    }

    fn send(&self, cmd: AudioOutputCmd) {
        // Mark non-empty before enqueueing Append/Crossfade so the ticker never observes a stale empty state.
        if matches!(
            cmd,
            AudioOutputCmd::Append(_) | AudioOutputCmd::CrossfadeTo { .. }
        ) {
            self.is_empty.store(false, Ordering::SeqCst);
        }
        let _ = self.tx.send(cmd);
    }

    fn is_empty(&self) -> bool {
        self.is_empty.load(Ordering::SeqCst)
    }
}

struct CachedDecodedTrack {
    track_id: String,
    pcm: Arc<DecodedChunk>,
    is_preview: bool,
    bitrate_kbps: u32,
}

struct MutableState {
    queue: Vec<Track>,
    current_index: Option<usize>,
    active_track_id: Option<String>,
    is_playing: bool,
    is_loading: bool,
    is_preview: bool,
    wave_mode: bool,
    wave_station: String,
    wave_title: Option<String>,
    wave_diversity: String,
    wave_mood: String,
    wave_language: String,
    wave_batch_id: Option<String>,
    wave_fetching: bool,
    wave_epoch: u64,
    autoplay: bool,
    autoplay_start_index: Option<usize>,
    normalize_volume: bool,
    crossfade_secs: u32,
    crossfade_triggered: bool,
    sleep_deadline: Option<Instant>,
    sleep_end_of_track: bool,
    sleep_fading: bool,
    preloading_track_id: Option<String>,
    bitrate_kbps: u32,
    seek_base_secs: f64,
    duration_secs: f64,
    volume: f32,
    muted: bool,
    shuffle: bool,
    repeat_mode: RepeatMode,
    error: Option<String>,
    audio_queued: bool,
}

#[derive(Clone)]
pub struct AudioEngine {
    ym: YandexMusicClient,
    output: Arc<Option<AudioOutput>>,
    state: Arc<Mutex<MutableState>>,
    eq: Arc<EqRuntime>,
    generation: Arc<AtomicU64>,
    frames_played: Arc<AtomicU64>,
    active_sample_rate: Arc<AtomicU64>,
    pcm_cache: Arc<RwLock<VecDeque<CachedDecodedTrack>>>,
    on_update: Arc<dyn Fn(PlayerSnapshot) + Send + Sync>,
    on_tick: Arc<dyn Fn(PositionTick) + Send + Sync>,
}

impl AudioEngine {
    pub fn new(
        ym: YandexMusicClient,
        init: AudioInitConfig,
        on_update: impl Fn(PlayerSnapshot) + Send + Sync + 'static,
        on_tick: impl Fn(PositionTick) + Send + Sync + 'static,
    ) -> Self {
        let output = match AudioOutput::spawn(init.output_device.clone()) {
            Ok(out) => Some(out),
            Err(err) => {
                eprintln!("[audio] warning: {err}");
                None
            }
        };

        let engine = Self {
            ym,
            output: Arc::new(output),
            eq: Arc::new(EqRuntime::new(init.eq_enabled, init.eq_bands)),
            state: Arc::new(Mutex::new(MutableState {
                queue: Vec::new(),
                current_index: None,
                active_track_id: None,
                is_playing: false,
                is_loading: false,
                is_preview: false,
                wave_mode: false,
                wave_station: "user:onyourwave".to_string(),
                wave_title: None,
                wave_diversity: YandexMusicClient::normalize_wave_diversity(&init.wave_diversity)
                    .to_string(),
                wave_mood: YandexMusicClient::normalize_wave_mood(&init.wave_mood).to_string(),
                wave_language: YandexMusicClient::normalize_wave_language(&init.wave_language)
                    .to_string(),
                wave_batch_id: None,
                wave_fetching: false,
                wave_epoch: 0,
                autoplay: init.autoplay,
                autoplay_start_index: None,
                normalize_volume: init.normalize_volume,
                crossfade_secs: init.crossfade_secs.min(6),
                crossfade_triggered: false,
                sleep_deadline: None,
                sleep_end_of_track: false,
                sleep_fading: false,
                preloading_track_id: None,
                bitrate_kbps: 0,
                seek_base_secs: 0.0,
                duration_secs: 0.0,
                volume: init.volume.clamp(0.0, 1.0),
                muted: false,
                shuffle: init.shuffle,
                repeat_mode: init.repeat,
                error: None,
                audio_queued: false,
            })),
            generation: Arc::new(AtomicU64::new(0)),
            frames_played: Arc::new(AtomicU64::new(0)),
            active_sample_rate: Arc::new(AtomicU64::new(44100)),
            pcm_cache: Arc::new(RwLock::new(VecDeque::with_capacity(PCM_CACHE_MAX))),
            on_update: Arc::new(on_update),
            on_tick: Arc::new(on_tick),
        };

        engine.spawn_ticker();
        engine
    }

    fn lock_state(&self) -> MutexGuard<'_, MutableState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn current_position_secs(&self, st: &MutableState) -> f64 {
        let sr = self.active_sample_rate.load(Ordering::Relaxed).max(1) as f64;
        let played = self.frames_played.load(Ordering::Relaxed) as f64 / sr;
        if st.duration_secs > 0.0 {
            (st.seek_base_secs + played).min(st.duration_secs)
        } else {
            st.seek_base_secs + played
        }
    }

    fn sleep_remaining_secs(st: &MutableState) -> Option<u64> {
        st.sleep_deadline.map(|dl| {
            dl.saturating_duration_since(Instant::now())
                .as_secs_f64()
                .ceil() as u64
        })
    }

    fn spawn_ticker(&self) {
        let this = self.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(250));
            loop {
                interval.tick().await;
                let (tick_opt, should_advance, should_crossfade, sleep_expired, sleep_fade_gain, gen_now) = {
                    let mut st = this.lock_state();
                    let out_empty = this
                        .output
                        .as_ref()
                        .as_ref()
                        .map(|o| o.is_empty())
                        .unwrap_or(true);

                    let pos = this.current_position_secs(&st);
                    let dur = st.duration_secs;
                    let rem = if dur > 0.0 { (dur - pos).max(0.0) } else { f64::INFINITY };

                    // Sleep timer check & 8-second gentle fade-out
                    let mut expired = false;
                    let mut fade_gain: Option<f32> = None;
                    if let Some(dl) = st.sleep_deadline {
                        let now = Instant::now();
                        if now >= dl {
                            st.sleep_deadline = None;
                            st.sleep_end_of_track = false;
                            st.sleep_fading = false;
                            st.is_playing = false;
                            expired = true;
                        } else if st.is_playing {
                            let srem = dl.saturating_duration_since(now).as_secs_f64();
                            if srem <= 8.0 {
                                st.sleep_fading = true;
                                let base = Self::effective_gain(st.volume, st.muted);
                                fade_gain = Some(base * (srem / 8.0) as f32);
                            }
                        }
                    }

                    let ended = !expired
                        && st.is_playing
                        && !st.is_loading
                        && st.audio_queued
                        && out_empty
                        && st.current_index.is_some();

                    let crossfade_now = !expired
                        && !ended
                        && st.is_playing
                        && !st.is_loading
                        && st.audio_queued
                        && !st.crossfade_triggered
                        && !st.sleep_end_of_track
                        && st.crossfade_secs > 0
                        && st.repeat_mode != RepeatMode::One
                        && dur > (st.crossfade_secs as f64 + 4.0)
                        && rem <= st.crossfade_secs as f64
                        && rem > 0.35;

                    if crossfade_now {
                        st.crossfade_triggered = true;
                    }

                    let sleep_rem = Self::sleep_remaining_secs(&st);
                    let tick = if !expired && ((st.is_playing && !st.is_loading) || sleep_rem.is_some()) {
                        Some(PositionTick {
                            position_secs: pos,
                            duration_secs: dur,
                            sleep_timer_remaining_secs: sleep_rem,
                        })
                    } else {
                        None
                    };

                    (
                        tick,
                        ended,
                        crossfade_now,
                        expired,
                        fade_gain,
                        this.generation.load(Ordering::SeqCst),
                    )
                };

                if sleep_expired {
                    let restore_gain = {
                        let st = this.lock_state();
                        Self::effective_gain(st.volume, st.muted)
                    };
                    if let Some(out) = this.output.as_ref() {
                        out.send(AudioOutputCmd::Pause);
                        out.send(AudioOutputCmd::SetVolume(restore_gain));
                    }
                    this.emit_snapshot();
                } else if should_advance {
                    this.handle_track_ended(gen_now).await;
                } else if should_crossfade {
                    this.handle_crossfade_advance(gen_now).await;
                } else {
                    if let Some(fg) = sleep_fade_gain {
                        if let Some(out) = this.output.as_ref() {
                            out.send(AudioOutputCmd::SetVolume(fg));
                        }
                    }
                    if let Some(tick) = tick_opt {
                        (this.on_tick)(tick);
                    }
                }
            }
        });
    }

    fn effective_gain(volume: f32, muted: bool) -> f32 {
        if muted || volume <= 0.001 {
            0.0
        } else {
            volume.clamp(0.0, 1.0).powf(1.6)
        }
    }

    pub fn snapshot(&self) -> PlayerSnapshot {
        let st = self.lock_state();
        let pos = self.current_position_secs(&st);

        let track = st
            .current_index
            .and_then(|idx| st.queue.get(idx))
            .cloned();

        PlayerSnapshot {
            track,
            queue: st.queue.clone(),
            current_index: st.current_index,
            is_playing: st.is_playing,
            is_loading: st.is_loading,
            is_preview: st.is_preview,
            wave_mode: st.wave_mode,
            wave_station: st.wave_station.clone(),
            wave_title: st.wave_title.clone(),
            wave_diversity: st.wave_diversity.clone(),
            wave_mood: st.wave_mood.clone(),
            wave_language: st.wave_language.clone(),
            autoplay: st.autoplay,
            autoplay_start_index: st.autoplay_start_index,
            crossfade_secs: st.crossfade_secs,
            sleep_timer_remaining_secs: Self::sleep_remaining_secs(&st),
            sleep_timer_end_of_track: st.sleep_end_of_track,
            bitrate_kbps: st.bitrate_kbps,
            position_secs: pos,
            duration_secs: st.duration_secs,
            volume: st.volume,
            muted: st.muted,
            shuffle: st.shuffle,
            repeat_mode: st.repeat_mode,
            error: st.error.clone(),
        }
    }

    pub fn emit_snapshot(&self) {
        (self.on_update)(self.snapshot());
    }

    pub fn update_track_liked_in_queue(&self, track_id: &str, liked: bool) {
        let wave_info = {
            let mut st = self.lock_state();
            let mut matched = None;
            for t in st.queue.iter_mut() {
                if t.id == track_id {
                    t.liked = liked;
                    if liked {
                        t.disliked = false;
                    }
                    matched = Some(t.clone());
                }
            }
            if st.wave_mode {
                matched.map(|tr| (st.wave_station.clone(), st.wave_batch_id.clone(), tr))
            } else {
                None
            }
        };

        if let Some((station, batch_id, tr)) = wave_info {
            let ym_c = self.ym.clone();
            tokio::spawn(async move {
                ym_c.send_wave_feedback(
                    &station,
                    batch_id.as_deref(),
                    if liked { "like" } else { "unlike" },
                    Some(&tr),
                    None,
                )
                .await;
            });
        }
        self.emit_snapshot();
    }

    pub async fn update_track_disliked_in_queue(&self, track_id: &str, disliked: bool) {
        let (wave_info, should_skip) = {
            let mut st = self.lock_state();
            let cur_idx = st.current_index;
            let pos_secs = self.current_position_secs(&st);
            let mut matched = None;
            for t in st.queue.iter_mut() {
                if t.id == track_id {
                    t.disliked = disliked;
                    if disliked {
                        t.liked = false;
                    }
                    matched = Some(t.clone());
                }
            }

            // Drop any future upcoming copies of a disliked track from Wave/Autoplay queue.
            if disliked {
                if let Some(cur) = cur_idx {
                    let mut i = cur + 1;
                    while i < st.queue.len() {
                        if st.queue[i].id == track_id {
                            st.queue.remove(i);
                            if let Some(ap) = st.autoplay_start_index {
                                if i < ap {
                                    st.autoplay_start_index = Some(ap.saturating_sub(1));
                                }
                            }
                        } else {
                            i += 1;
                        }
                    }
                }
            }

            let is_current = cur_idx
                .and_then(|i| st.queue.get(i))
                .map(|t| t.id == track_id)
                .unwrap_or(false);
            let can_advance = st.wave_mode
                || st.autoplay
                || Self::pick_next_index(&st).is_some();
            let skip_now = disliked && is_current && st.is_playing && can_advance;

            let wi = if st.wave_mode {
                matched.map(|tr| {
                    (
                        st.wave_station.clone(),
                        st.wave_batch_id.clone(),
                        tr,
                        pos_secs,
                    )
                })
            } else {
                None
            };
            (wi, skip_now)
        };

        if let Some((station, batch_id, tr, pos)) = wave_info {
            let ym_c = self.ym.clone();
            tokio::spawn(async move {
                ym_c.send_wave_feedback(
                    &station,
                    batch_id.as_deref(),
                    if disliked { "dislike" } else { "undislike" },
                    Some(&tr),
                    if disliked { Some(pos) } else { None },
                )
                .await;
            });
        }

        if should_skip {
            self.advance_to_next_track().await;
            self.maybe_prefetch_wave();
            self.maybe_prefetch_autoplay();
        } else {
            self.emit_snapshot();
        }
    }

    pub fn sync_account_tracks_in_queue(&self, liked_ids: &[String], disliked_ids: &[String]) {
        let liked_set: HashSet<&str> = liked_ids.iter().map(|s| s.as_str()).collect();
        let disliked_set: HashSet<&str> = disliked_ids.iter().map(|s| s.as_str()).collect();
        let changed = {
            let mut st = self.lock_state();
            let mut any = false;
            for t in st.queue.iter_mut() {
                let should_like = liked_set.contains(t.id.as_str());
                let should_dislike = disliked_set.contains(t.id.as_str());
                if t.liked != should_like || t.disliked != should_dislike {
                    t.liked = should_like;
                    t.disliked = should_dislike;
                    any = true;
                }
            }
            any
        };
        if changed {
            self.emit_snapshot();
        }
    }

    pub async fn play_queue(&self, tracks: Vec<Track>, start_index: usize) {
        if tracks.is_empty() {
            return;
        }
        let idx = start_index.min(tracks.len() - 1);
        {
            let mut st = self.lock_state();
            st.queue = tracks;
            st.current_index = Some(idx);
            st.wave_mode = false;
            st.wave_batch_id = None;
            st.wave_title = None;
            st.wave_fetching = false;
            st.autoplay_start_index = None;
            st.wave_epoch = st.wave_epoch.wrapping_add(1);
            st.error = None;
        }
        self.start_current_track(0.0).await;
    }

    pub fn set_autoplay(&self, enabled: bool) {
        {
            let mut st = self.lock_state();
            st.autoplay = enabled;
        }
        self.emit_snapshot();
        if enabled {
            self.maybe_prefetch_autoplay();
        }
    }

    pub fn set_normalize_volume(&self, enabled: bool) {
        let mut st = self.lock_state();
        st.normalize_volume = enabled;
    }

    pub fn set_crossfade(&self, secs: u32) {
        {
            let mut st = self.lock_state();
            st.crossfade_secs = secs.min(6);
        }
        self.emit_snapshot();
    }

    pub fn set_eq(&self, enabled: bool, bands: [f32; 5]) {
        self.eq.update(enabled, bands);
    }

    pub async fn set_output_device(&self, device_name: Option<String>) {
        let (gain, resume_pos, was_playing, had_audio) = {
            let st = self.lock_state();
            (
                Self::effective_gain(st.volume, st.muted),
                self.current_position_secs(&st),
                st.is_playing,
                st.audio_queued && st.current_index.is_some(),
            )
        };
        if let Some(out) = self.output.as_ref() {
            out.send(AudioOutputCmd::SwitchDevice {
                device_name,
                volume: gain,
            });
        }
        if had_audio {
            self.start_current_track_opts(resume_pos, None, was_playing)
                .await;
        }
    }

    pub fn set_sleep_timer(&self, minutes: Option<u64>, end_of_track: bool) {
        let restore_gain = {
            let mut st = self.lock_state();
            let was_fading = st.sleep_fading;
            st.sleep_fading = false;
            if end_of_track {
                st.sleep_deadline = None;
                st.sleep_end_of_track = true;
            } else if let Some(mins) = minutes.filter(|&m| m > 0) {
                st.sleep_deadline = Some(Instant::now() + Duration::from_secs(mins.min(360) * 60));
                st.sleep_end_of_track = false;
            } else {
                st.sleep_deadline = None;
                st.sleep_end_of_track = false;
            }
            if was_fading {
                Some(Self::effective_gain(st.volume, st.muted))
            } else {
                None
            }
        };
        if let Some(g) = restore_gain {
            if let Some(out) = self.output.as_ref() {
                out.send(AudioOutputCmd::SetVolume(g));
            }
        }
        self.emit_snapshot();
    }

    pub fn export_session(&self) -> Option<PlaybackSession> {
        let st = self.lock_state();
        let cur = st.current_index?;
        if st.queue.is_empty() || cur >= st.queue.len() {
            return None;
        }
        let pos = self.current_position_secs(&st);
        let start = cur.saturating_sub(15);
        let end = (start + 60).min(st.queue.len());
        Some(PlaybackSession {
            queue: st.queue[start..end].to_vec(),
            current_index: cur - start,
            position_secs: pos,
            wave_mode: st.wave_mode,
            wave_station: st.wave_station.clone(),
            wave_title: st.wave_title.clone(),
        })
    }

    pub fn restore_session(&self, session: PlaybackSession) {
        if session.queue.is_empty() {
            return;
        }
        let idx = session.current_index.min(session.queue.len() - 1);
        let track_dur = (session.queue[idx].duration_ms as f64) / 1000.0;
        let clamped_pos = if track_dur > 2.0 {
            session.position_secs.clamp(0.0, track_dur - 1.0)
        } else {
            0.0
        };
        {
            let mut st = self.lock_state();
            st.queue = session.queue;
            st.current_index = Some(idx);
            st.active_track_id = None;
            st.is_playing = false;
            st.is_loading = false;
            st.audio_queued = false;
            st.seek_base_secs = clamped_pos;
            st.duration_secs = track_dur;
            st.wave_mode = session.wave_mode;
            st.wave_station = if session.wave_station.trim().is_empty() {
                "user:onyourwave".to_string()
            } else {
                session.wave_station
            };
            st.wave_title = session.wave_title;
            st.error = None;
        }
        self.frames_played.store(0, Ordering::Relaxed);
        self.emit_snapshot();
    }

    pub fn sync_wave_settings_values(&self, settings: &WaveSettings) {
        {
            let mut st = self.lock_state();
            st.wave_diversity =
                YandexMusicClient::normalize_wave_diversity(&settings.diversity).to_string();
            st.wave_mood =
                YandexMusicClient::normalize_wave_mood(&settings.mood_energy).to_string();
            st.wave_language =
                YandexMusicClient::normalize_wave_language(&settings.language).to_string();
        }
        self.emit_snapshot();
    }

    pub async fn set_wave_settings(
        &self,
        diversity: Option<&str>,
        mood_energy: Option<&str>,
        language: Option<&str>,
    ) -> Result<WaveSettings, String> {
        let (cur_div, cur_mood, cur_lang) = {
            let st = self.lock_state();
            (
                st.wave_diversity.clone(),
                st.wave_mood.clone(),
                st.wave_language.clone(),
            )
        };
        let next_div = diversity.unwrap_or(&cur_div);
        let next_mood = mood_energy.unwrap_or(&cur_mood);
        let next_lang = language.unwrap_or(&cur_lang);

        let saved = self
            .ym
            .set_wave_settings(next_div, next_mood, next_lang)
            .await?;

        let refresh_needed = {
            let mut st = self.lock_state();
            st.wave_diversity = saved.diversity.clone();
            st.wave_mood = saved.mood_energy.clone();
            st.wave_language = saved.language.clone();
            if st.wave_mode && st.wave_station == "user:onyourwave" {
                let cur = st.current_index.unwrap_or(0);
                if cur + 1 < st.queue.len() {
                    st.queue.truncate(cur + 1);
                }
                st.wave_fetching = false;
                st.wave_epoch = st.wave_epoch.wrapping_add(1);
                true
            } else {
                false
            }
        };
        self.emit_snapshot();
        if refresh_needed {
            self.maybe_prefetch_wave();
        }
        Ok(saved)
    }

    pub async fn start_wave_station(
        &self,
        station: Option<String>,
        title: Option<String>,
    ) -> Result<(), String> {
        let station_id = station
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "user:onyourwave".to_string());

        if station_id == "user:onyourwave" {
            let (div, mood, lang) = {
                let st = self.lock_state();
                (
                    st.wave_diversity.clone(),
                    st.wave_mood.clone(),
                    st.wave_language.clone(),
                )
            };
            let _ = self.ym.set_wave_settings(&div, &mood, &lang).await;
        }

        let batch = self.ym.get_wave_tracks(&station_id, None).await?;
        if batch.tracks.is_empty() {
            return Err("Wave returned no tracks".into());
        }
        let bid = batch.batch_id.clone();
        {
            let mut st = self.lock_state();
            st.queue = batch.tracks;
            st.current_index = Some(0);
            st.wave_mode = true;
            st.wave_station = station_id.clone();
            st.wave_title = title.filter(|s| !s.trim().is_empty());
            st.wave_batch_id = bid.clone();
            st.wave_fetching = false;
            st.autoplay_start_index = None;
            st.wave_epoch = st.wave_epoch.wrapping_add(1);
            st.error = None;
        }
        let ym_c = self.ym.clone();
        tokio::spawn(async move {
            ym_c.send_wave_feedback(&station_id, bid.as_deref(), "radioStarted", None, None)
                .await;
        });
        self.start_current_track(0.0).await;
        Ok(())
    }

    fn maybe_prefetch_wave(&self) {
        const WAVE_TARGET_AHEAD: usize = 15;
        const WAVE_TRIGGER_AHEAD: usize = 12;

        let trigger = {
            let mut st = self.lock_state();
            if !st.wave_mode || st.wave_fetching {
                return;
            }
            let cur = st.current_index.unwrap_or(0);
            let remaining_ahead = st.queue.len().saturating_sub(cur + 1);
            if remaining_ahead < WAVE_TRIGGER_AHEAD {
                st.wave_fetching = true;
                Some((
                    st.wave_station.clone(),
                    st.wave_epoch,
                    st.queue.last().map(|t| t.id.clone()),
                ))
            } else {
                None
            }
        };

        let Some((station, expected_epoch, mut last_id)) = trigger else {
            return;
        };

        let this = self.clone();
        tokio::spawn(async move {
            for _attempt in 0..4 {
                let batch_res = this
                    .ym
                    .get_wave_tracks(&station, last_id.as_deref())
                    .await;

                let Ok(batch) = batch_res else {
                    break;
                };

                let (keep_going, next_last) = {
                    let mut st = this.lock_state();
                    if !st.wave_mode || st.wave_epoch != expected_epoch {
                        return;
                    }
                    if let Some(bid) = batch.batch_id {
                        st.wave_batch_id = Some(bid);
                    }
                    let existing: HashSet<String> =
                        st.queue.iter().map(|t| t.id.clone()).collect();
                    let mut added = 0usize;
                    for tr in batch.tracks {
                        if !existing.contains(&tr.id) {
                            st.queue.push(tr);
                            added += 1;
                        }
                    }
                    let cur = st.current_index.unwrap_or(0);
                    let remaining_ahead = st.queue.len().saturating_sub(cur + 1);
                    let tail = st.queue.last().map(|t| t.id.clone());
                    (added > 0 && remaining_ahead < WAVE_TARGET_AHEAD, tail)
                };

                this.emit_snapshot();
                last_id = next_last;
                if !keep_going {
                    break;
                }
            }

            {
                let mut st = this.lock_state();
                if st.wave_epoch == expected_epoch {
                    st.wave_fetching = false;
                }
            }
            this.emit_snapshot();
            this.preload_next_track();
        });
    }

    fn maybe_prefetch_autoplay(&self) {
        let trigger = {
            let mut st = self.lock_state();
            if !st.autoplay
                || st.wave_mode
                || st.wave_fetching
                || st.repeat_mode != RepeatMode::Off
            {
                return;
            }
            let Some(cur) = st.current_index else {
                return;
            };
            let remaining_ahead = st.queue.len().saturating_sub(cur + 1);
            if remaining_ahead <= 1 {
                let seed_id = st
                    .queue
                    .last()
                    .or_else(|| st.queue.get(cur))
                    .map(|t| t.id.clone());
                if let Some(sid) = seed_id {
                    st.wave_fetching = true;
                    Some((sid, st.wave_epoch))
                } else {
                    None
                }
            } else {
                None
            }
        };

        let Some((seed_id, expected_epoch)) = trigger else {
            return;
        };

        let this = self.clone();
        tokio::spawn(async move {
            let recs = this.ym.get_autoplay_tracks(&seed_id).await;
            {
                let mut st = this.lock_state();
                if st.wave_epoch == expected_epoch && !st.wave_mode && st.autoplay {
                    let existing: HashSet<String> =
                        st.queue.iter().map(|t| t.id.clone()).collect();
                    let insert_start = st.queue.len();
                    let mut added = 0usize;
                    for tr in recs {
                        if !existing.contains(&tr.id) {
                            st.queue.push(tr);
                            added += 1;
                        }
                    }
                    if added > 0 && st.autoplay_start_index.is_none() {
                        st.autoplay_start_index = Some(insert_start);
                    }
                    st.wave_fetching = false;
                } else if st.wave_epoch == expected_epoch {
                    st.wave_fetching = false;
                }
            }
            this.emit_snapshot();
            this.preload_next_track();
        });
    }

    async fn ensure_autoplay_next(&self) -> Option<usize> {
        let seed_info = {
            let st = self.lock_state();
            if !st.autoplay || st.wave_mode || st.repeat_mode != RepeatMode::Off {
                return None;
            }
            let cur = st.current_index?;
            let seed = st.queue.get(cur)?.id.clone();
            Some((seed, st.wave_epoch))
        }?;

        let (seed_id, expected_epoch) = seed_info;
        let recs = self.ym.get_autoplay_tracks(&seed_id).await;
        let next_idx = {
            let mut st = self.lock_state();
            if st.wave_epoch != expected_epoch || st.wave_mode {
                return None;
            }
            let existing: HashSet<String> = st.queue.iter().map(|t| t.id.clone()).collect();
            let insert_start = st.queue.len();
            let mut added = 0usize;
            for tr in recs {
                if !existing.contains(&tr.id) {
                    st.queue.push(tr);
                    added += 1;
                }
            }
            if added > 0 {
                if st.autoplay_start_index.is_none() {
                    st.autoplay_start_index = Some(insert_start);
                }
                let cur = st.current_index.unwrap_or(0);
                if cur + 1 < st.queue.len() {
                    Some(cur + 1)
                } else {
                    None
                }
            } else {
                None
            }
        };
        if next_idx.is_some() {
            self.emit_snapshot();
        }
        next_idx
    }

    pub async fn play_index(&self, index: usize) {
        let snap = self.snapshot();
        let (valid, skip_info) = {
            let mut st = self.lock_state();
            if index < st.queue.len() {
                let prev = st.current_index;
                let skip = if st.wave_mode && prev != Some(index) {
                    snap.track.clone().map(|tr| {
                        (
                            st.wave_station.clone(),
                            st.wave_batch_id.clone(),
                            tr,
                            snap.position_secs,
                        )
                    })
                } else {
                    None
                };
                st.current_index = Some(index);
                st.error = None;
                (true, skip)
            } else {
                (false, None)
            }
        };
        if let Some((station, bid, tr, pos)) = skip_info {
            let ym_c = self.ym.clone();
            tokio::spawn(async move {
                ym_c.send_wave_feedback(&station, bid.as_deref(), "skip", Some(&tr), Some(pos))
                    .await;
            });
        }
        if valid {
            self.start_current_track(0.0).await;
            self.maybe_prefetch_wave();
            self.maybe_prefetch_autoplay();
        }
    }

    pub fn add_to_queue(&self, track: Track) {
        {
            let mut st = self.lock_state();
            st.queue.push(track);
        }
        self.emit_snapshot();
        self.preload_next_track();
    }

    pub async fn play_next(&self, track: Track) {
        let start_empty = {
            let mut st = self.lock_state();
            if st.queue.is_empty() || st.current_index.is_none() {
                st.queue = vec![track];
                st.current_index = Some(0);
                st.wave_mode = false;
                st.autoplay_start_index = None;
                st.error = None;
                true
            } else {
                let insert_at = (st.current_index.unwrap_or(0) + 1).min(st.queue.len());
                st.queue.insert(insert_at, track);
                if let Some(ap) = st.autoplay_start_index {
                    if insert_at <= ap {
                        st.autoplay_start_index = Some(ap + 1);
                    }
                }
                false
            }
        };
        if start_empty {
            self.start_current_track(0.0).await;
        } else {
            self.emit_snapshot();
            self.preload_next_track();
        }
    }

    pub async fn remove_from_queue(&self, index: usize) {
        let (removed_current, still_has_current) = {
            let mut st = self.lock_state();
            if index >= st.queue.len() {
                return;
            }
            st.queue.remove(index);
            if let Some(ap) = st.autoplay_start_index {
                if index < ap {
                    st.autoplay_start_index = Some(ap.saturating_sub(1));
                } else if ap >= st.queue.len() {
                    st.autoplay_start_index = None;
                }
            }
            match st.current_index {
                Some(cur) if index < cur => {
                    st.current_index = Some(cur - 1);
                    (false, true)
                }
                Some(cur) if index == cur => {
                    if st.queue.is_empty() {
                        st.current_index = None;
                        st.active_track_id = None;
                        st.is_playing = false;
                        st.is_loading = false;
                        st.audio_queued = false;
                        st.duration_secs = 0.0;
                        st.seek_base_secs = 0.0;
                        (true, false)
                    } else {
                        st.current_index = Some(cur.min(st.queue.len() - 1));
                        (true, true)
                    }
                }
                _ => (false, st.current_index.is_some()),
            }
        };

        if removed_current {
            if still_has_current {
                self.start_current_track(0.0).await;
            } else {
                let gain = {
                    let st = self.lock_state();
                    Self::effective_gain(st.volume, st.muted)
                };
                if let Some(out) = self.output.as_ref() {
                    out.send(AudioOutputCmd::ResetAndSetVolume(gain));
                }
                self.frames_played.store(0, Ordering::Relaxed);
                self.emit_snapshot();
            }
        } else {
            self.emit_snapshot();
            self.preload_next_track();
        }
    }

    pub fn move_queue_item(&self, from: usize, to: usize) {
        {
            let mut st = self.lock_state();
            let len = st.queue.len();
            if from >= len || to >= len || from == to {
                return;
            }
            let item = st.queue.remove(from);
            st.queue.insert(to, item);
            if let Some(cur) = st.current_index {
                let new_cur = if cur == from {
                    to
                } else if from < cur && to >= cur {
                    cur - 1
                } else if from > cur && to <= cur {
                    cur + 1
                } else {
                    cur
                };
                st.current_index = Some(new_cur);
            }
            if let Some(ap) = st.autoplay_start_index {
                if from < ap && to >= ap {
                    st.autoplay_start_index = Some(ap.saturating_sub(1));
                } else if from >= ap && to < ap {
                    st.autoplay_start_index = Some((ap + 1).min(st.queue.len()));
                }
            }
        }
        self.emit_snapshot();
        self.preload_next_track();
    }

    pub fn clear_queue(&self) {
        let stop_output = {
            let mut st = self.lock_state();
            if let Some(cur) = st.current_index {
                if cur < st.queue.len() && st.is_playing {
                    let current = st.queue[cur].clone();
                    st.queue = vec![current];
                    st.current_index = Some(0);
                    st.autoplay_start_index = None;
                    st.wave_mode = false;
                    st.wave_epoch = st.wave_epoch.wrapping_add(1);
                    false
                } else {
                    st.queue.clear();
                    st.current_index = None;
                    st.active_track_id = None;
                    st.is_playing = false;
                    st.is_loading = false;
                    st.audio_queued = false;
                    st.autoplay_start_index = None;
                    st.wave_mode = false;
                    st.wave_epoch = st.wave_epoch.wrapping_add(1);
                    st.duration_secs = 0.0;
                    st.seek_base_secs = 0.0;
                    true
                }
            } else {
                st.queue.clear();
                st.autoplay_start_index = None;
                false
            }
        };
        if stop_output {
            let gain = {
                let st = self.lock_state();
                Self::effective_gain(st.volume, st.muted)
            };
            if let Some(out) = self.output.as_ref() {
                out.send(AudioOutputCmd::ResetAndSetVolume(gain));
            }
            self.frames_played.store(0, Ordering::Relaxed);
        }
        self.emit_snapshot();
    }

    pub fn play(&self) {
        let needs_load = {
            let mut st = self.lock_state();
            if st.current_index.is_none() {
                return;
            }
            if !st.audio_queued {
                Some(st.seek_base_secs)
            } else {
                st.is_playing = true;
                None
            }
        };
        if let Some(resume_pos) = needs_load {
            let this = self.clone();
            tokio::spawn(async move {
                this.start_current_track(resume_pos).await;
            });
            return;
        }
        if let Some(out) = self.output.as_ref() {
            out.send(AudioOutputCmd::Play);
        }
        self.emit_snapshot();
    }

    pub fn pause(&self) {
        {
            let mut st = self.lock_state();
            if st.current_index.is_none() {
                return;
            }
            st.is_playing = false;
        }
        if let Some(out) = self.output.as_ref() {
            out.send(AudioOutputCmd::Pause);
        }
        self.emit_snapshot();
    }

    pub fn toggle_play_pause(&self) {
        let should_play = {
            let st = self.lock_state();
            if st.current_index.is_none() {
                return;
            }
            !st.is_playing
        };
        if should_play {
            self.play();
        } else {
            self.pause();
        }
    }

    pub fn set_volume(&self, volume: f32) -> (f32, bool) {
        let safe_vol = if volume.is_finite() { volume } else { 0.8 };
        let (vol, muted) = {
            let mut st = self.lock_state();
            st.volume = safe_vol.clamp(0.0, 1.0);
            if st.volume > 0.0 {
                st.muted = false;
            }
            (st.volume, st.muted)
        };
        if let Some(out) = self.output.as_ref() {
            out.send(AudioOutputCmd::SetVolume(Self::effective_gain(vol, muted)));
        }
        self.emit_snapshot();
        (vol, muted)
    }

    pub fn toggle_mute(&self) {
        let (vol, muted) = {
            let mut st = self.lock_state();
            st.muted = !st.muted;
            (st.volume, st.muted)
        };
        if let Some(out) = self.output.as_ref() {
            out.send(AudioOutputCmd::SetVolume(Self::effective_gain(vol, muted)));
        }
        self.emit_snapshot();
    }

    pub fn toggle_shuffle(&self) -> bool {
        let val = {
            let mut st = self.lock_state();
            st.shuffle = !st.shuffle;
            st.shuffle
        };
        self.emit_snapshot();
        val
    }

    pub fn cycle_repeat(&self) -> RepeatMode {
        let mode = {
            let mut st = self.lock_state();
            st.repeat_mode = st.repeat_mode.cycle();
            st.repeat_mode
        };
        self.emit_snapshot();
        if mode == RepeatMode::Off {
            self.maybe_prefetch_autoplay();
        }
        mode
    }

    fn pick_next_index(st: &MutableState) -> Option<usize> {
        let len = st.queue.len();
        if len == 0 {
            return None;
        }
        let cur = st.current_index.unwrap_or(0);
        if st.shuffle && !st.wave_mode && len > 1 {
            let mut rng = rand::thread_rng();
            let mut pick = rng.gen_range(0..len);
            if pick == cur {
                pick = (pick + 1) % len;
            }
            Some(pick)
        } else if cur + 1 < len {
            Some(cur + 1)
        } else if st.repeat_mode == RepeatMode::All {
            Some(0)
        } else {
            None
        }
    }

    pub async fn next_track(&self) {
        let snap = self.snapshot();
        if snap.wave_mode {
            if let Some(tr) = snap.track {
                let (station, bid) = {
                    let st = self.lock_state();
                    (st.wave_station.clone(), st.wave_batch_id.clone())
                };
                let ym_c = self.ym.clone();
                let pos = snap.position_secs;
                tokio::spawn(async move {
                    ym_c.send_wave_feedback(&station, bid.as_deref(), "skip", Some(&tr), Some(pos))
                        .await;
                });
            }
        }

        self.advance_to_next_track().await;
    }

    pub async fn prev_track(&self) {
        let snap = self.snapshot();
        if snap.position_secs > 3.5 && snap.track.is_some() {
            self.seek(0.0).await;
            return;
        }
        let prev_idx = {
            let st = self.lock_state();
            let len = st.queue.len();
            if len == 0 {
                return;
            }
            let cur = st.current_index.unwrap_or(0);
            if cur > 0 {
                Some(cur - 1)
            } else if st.repeat_mode == RepeatMode::All {
                Some(len - 1)
            } else {
                Some(0)
            }
        };

        if let Some(idx) = prev_idx {
            {
                let mut st = self.lock_state();
                st.current_index = Some(idx);
                st.error = None;
            }
            self.start_current_track(0.0).await;
        }
    }

    pub async fn seek(&self, target_secs: f64) {
        let safe_secs = if target_secs.is_finite() {
            target_secs
        } else {
            0.0
        };
        let clamped = {
            let st = self.lock_state();
            if st.current_index.is_none() {
                return;
            }
            if st.duration_secs > 0.0 {
                safe_secs.clamp(0.0, (st.duration_secs - 0.5).max(0.0))
            } else {
                safe_secs.max(0.0)
            }
        };
        self.start_current_track(clamped).await;
    }

    async fn handle_track_ended(&self, expected_gen: u64) {
        if self.generation.load(Ordering::SeqCst) != expected_gen {
            return;
        }

        let sleep_stop_now = {
            let mut st = self.lock_state();
            if st.sleep_end_of_track {
                st.sleep_end_of_track = false;
                st.sleep_deadline = None;
                st.is_playing = false;
                st.seek_base_secs = st.duration_secs;
                true
            } else {
                false
            }
        };
        if sleep_stop_now {
            self.frames_played.store(0, Ordering::Relaxed);
            self.emit_snapshot();
            return;
        }

        let snap = self.snapshot();
        if snap.wave_mode {
            if let Some(tr) = snap.track {
                let (station, bid) = {
                    let st = self.lock_state();
                    (st.wave_station.clone(), st.wave_batch_id.clone())
                };
                let ym_c = self.ym.clone();
                let dur = snap.duration_secs;
                tokio::spawn(async move {
                    ym_c.send_wave_feedback(
                        &station,
                        bid.as_deref(),
                        "trackFinished",
                        Some(&tr),
                        Some(dur),
                    )
                    .await;
                });
            }
        }

        let (repeat, has_next) = {
            let st = self.lock_state();
            let len = st.queue.len();
            let cur = st.current_index.unwrap_or(0);
            let next_ok =
                (st.shuffle && !st.wave_mode && len > 1) || (cur + 1 < len) || st.repeat_mode == RepeatMode::All;
            (st.repeat_mode, next_ok)
        };

        if repeat == RepeatMode::One {
            self.start_current_track(0.0).await;
        } else if has_next {
            self.advance_to_next_track().await;
        } else if let Some(idx) = self.ensure_autoplay_next().await {
            {
                let mut st = self.lock_state();
                st.current_index = Some(idx);
                st.error = None;
            }
            self.start_current_track(0.0).await;
        } else {
            {
                let mut st = self.lock_state();
                st.is_playing = false;
                st.seek_base_secs = st.duration_secs;
            }
            self.frames_played.store(0, Ordering::Relaxed);
            self.emit_snapshot();
        }
    }

    async fn handle_crossfade_advance(&self, expected_gen: u64) {
        if self.generation.load(Ordering::SeqCst) != expected_gen {
            return;
        }
        let (next_idx, fade_ms, wave_finish) = {
            let st = self.lock_state();
            if st.crossfade_secs == 0 || st.repeat_mode == RepeatMode::One || st.sleep_end_of_track {
                return;
            }
            let Some(ni) = Self::pick_next_index(&st) else {
                return;
            };
            let wf = if st.wave_mode {
                st.current_index
                    .and_then(|i| st.queue.get(i))
                    .cloned()
                    .map(|tr| {
                        (
                            st.wave_station.clone(),
                            st.wave_batch_id.clone(),
                            tr,
                            st.duration_secs,
                        )
                    })
            } else {
                None
            };
            (ni, (st.crossfade_secs as u64) * 1000, wf)
        };

        let next_track_id = {
            let st = self.lock_state();
            st.queue.get(next_idx).map(|t| t.id.clone())
        };
        let Some(tid) = next_track_id else {
            return;
        };

        // Only crossfade smoothly if the next track is already decoded in cache; otherwise let natural end handle it.
        let is_preloaded = {
            let cache = self.pcm_cache.read().await;
            cache.iter().any(|c| c.track_id == tid)
        };
        if !is_preloaded || self.generation.load(Ordering::SeqCst) != expected_gen {
            return;
        }

        if let Some((station, bid, tr, dur)) = wave_finish {
            let ym_c = self.ym.clone();
            tokio::spawn(async move {
                ym_c.send_wave_feedback(
                    &station,
                    bid.as_deref(),
                    "trackFinished",
                    Some(&tr),
                    Some(dur),
                )
                .await;
            });
        }

        {
            let mut st = self.lock_state();
            if next_idx >= st.queue.len() {
                return;
            }
            st.current_index = Some(next_idx);
            st.error = None;
        }
        self.start_current_track_opts(0.0, Some(fade_ms), true)
            .await;
    }

    async fn advance_to_next_track(&self) {
        let next_idx = {
            let st = self.lock_state();
            if st.queue.is_empty() {
                return;
            }
            Self::pick_next_index(&st)
        };

        let next_idx = match next_idx {
            Some(idx) => Some(idx),
            None => self.ensure_autoplay_next().await,
        };

        if let Some(idx) = next_idx {
            {
                let mut st = self.lock_state();
                st.current_index = Some(idx);
                st.error = None;
            }
            self.start_current_track(0.0).await;
        }
    }

    async fn start_current_track(&self, start_secs: f64) {
        self.start_current_track_opts(start_secs, None, true).await;
    }

    async fn start_current_track_opts(
        &self,
        start_secs: f64,
        crossfade_ms: Option<u64>,
        auto_play: bool,
    ) {
        let gen_id = self.generation.fetch_add(1, Ordering::SeqCst) + 1;

        let (track, gain, wave_meta, is_fresh_track) = {
            let mut st = self.lock_state();
            // Bound endless Wave/Autoplay queue memory while keeping 25 recent tracks for Prev.
            if (st.wave_mode || st.autoplay_start_index.is_some()) && st.current_index.unwrap_or(0) > 45 {
                let cur = st.current_index.unwrap_or(0);
                let drop_n = cur.saturating_sub(25);
                if drop_n > 0 && drop_n < st.queue.len() {
                    st.queue.drain(..drop_n);
                    st.current_index = Some(cur - drop_n);
                    st.autoplay_start_index = st
                        .autoplay_start_index
                        .map(|idx| idx.saturating_sub(drop_n));
                }
            }
            let Some(track) = st.current_index.and_then(|i| st.queue.get(i)).cloned() else {
                return;
            };
            let is_seeking_same = st.active_track_id.as_deref() == Some(track.id.as_str());
            let is_cached = self
                .pcm_cache
                .try_read()
                .ok()
                .map(|c| c.iter().any(|d| d.track_id == track.id))
                .unwrap_or(false);

            st.active_track_id = Some(track.id.clone());
            st.is_loading = !is_cached;
            st.is_playing = auto_play;
            st.crossfade_triggered = false;
            st.seek_base_secs = start_secs;
            if st.duration_secs <= 0.0 || !is_seeking_same {
                st.duration_secs = (track.duration_ms as f64) / 1000.0;
            }
            st.error = None;
            st.audio_queued = false;
            let wm = if st.wave_mode && !is_seeking_same {
                Some((st.wave_station.clone(), st.wave_batch_id.clone()))
            } else {
                None
            };
            (
                track,
                Self::effective_gain(st.volume, st.muted),
                wm,
                !is_seeking_same,
            )
        };

        self.frames_played.store(0, Ordering::Relaxed);
        if crossfade_ms.is_none() {
            if let Some(out) = self.output.as_ref() {
                out.send(AudioOutputCmd::ResetAndSetVolume(gain));
            }
        }
        self.emit_snapshot();

        if is_fresh_track {
            let ym_h = self.ym.clone();
            let t_h = track.clone();
            tokio::spawn(async move {
                ym_h.record_play(t_h).await;
            });

            if let Some((station, bid)) = wave_meta {
                let ym_w = self.ym.clone();
                let t_w = track.clone();
                tokio::spawn(async move {
                    ym_w.send_wave_feedback(
                        &station,
                        bid.as_deref(),
                        "trackStarted",
                        Some(&t_w),
                        None,
                    )
                    .await;
                });
            }
            self.maybe_prefetch_wave();
            self.maybe_prefetch_autoplay();
        }

        let this = self.clone();
        tokio::spawn(async move {
            if let Err(err) = this
                .load_and_play(gen_id, track, start_secs, crossfade_ms)
                .await
            {
                if this.generation.load(Ordering::SeqCst) == gen_id {
                    {
                        let mut st = this.lock_state();
                        st.is_loading = false;
                        st.is_playing = false;
                        st.error = Some(err);
                    }
                    this.emit_snapshot();
                }
            }
        });
    }

    async fn fetch_and_decode_track(&self, track_id: &str) -> Result<CachedDecodedTrack, String> {
        let resolved = self.ym.resolve_audio(track_id).await?;
        let bytes: Arc<[u8]> = self
            .ym
            .http()
            .get(&resolved.url)
            .timeout(Duration::from_secs(60))
            .send()
            .await
            .map_err(|e| format!("Failed to download audio: {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("Failed to read audio stream: {e}"))?
            .to_vec()
            .into();

        let hint_ext = match resolved.codec.as_str() {
            "mp3" => Some("mp3"),
            "aac" => Some("mp4"),
            "flac" => Some("flac"),
            _ => None,
        };
        let decoded = tokio::task::spawn_blocking(move || {
            decode_audio_bytes(Arc::clone(&bytes), hint_ext)
                .or_else(|_| decode_audio_bytes(bytes, None))
        })
        .await
        .map_err(|e| format!("Decoder join error: {e}"))??;

        Ok(CachedDecodedTrack {
            track_id: track_id.to_string(),
            pcm: Arc::new(decoded),
            is_preview: resolved.is_preview,
            bitrate_kbps: resolved.bitrate_kbps,
        })
    }

    async fn insert_pcm_cache(&self, entry: CachedDecodedTrack) {
        let mut cache = self.pcm_cache.write().await;
        if let Some(pos) = cache.iter().position(|c| c.track_id == entry.track_id) {
            cache.remove(pos);
        }
        cache.push_back(entry);
        while cache.len() > PCM_CACHE_MAX {
            cache.pop_front();
        }
    }

    fn preload_next_track(&self) {
        let candidate_id = {
            let mut st = self.lock_state();
            if st.shuffle && !st.wave_mode {
                return;
            }
            let Some(cur) = st.current_index else {
                return;
            };
            let next_idx = if cur + 1 < st.queue.len() {
                Some(cur + 1)
            } else if st.repeat_mode == RepeatMode::All && st.queue.len() > 1 {
                Some(0)
            } else {
                None
            };
            let Some(tid) = next_idx
                .and_then(|i| st.queue.get(i))
                .map(|t| t.id.clone())
            else {
                return;
            };
            if st.preloading_track_id.as_deref() == Some(tid.as_str()) {
                return;
            }
            if let Ok(cache) = self.pcm_cache.try_read() {
                if cache.iter().any(|c| c.track_id == tid) {
                    return;
                }
            }
            st.preloading_track_id = Some(tid.clone());
            tid
        };

        let this = self.clone();
        tokio::spawn(async move {
            let res = this.fetch_and_decode_track(&candidate_id).await;
            if let Ok(entry) = res {
                this.insert_pcm_cache(entry).await;
            }
            let mut st = this.lock_state();
            if st.preloading_track_id.as_deref() == Some(candidate_id.as_str()) {
                st.preloading_track_id = None;
            }
        });
    }

    async fn load_and_play(
        &self,
        gen_id: u64,
        track: Track,
        start_secs: f64,
        crossfade_ms: Option<u64>,
    ) -> Result<(), String> {
        if self.output.is_none() {
            return Err("No audio output device available".into());
        }

        let cached = {
            let guard = self.pcm_cache.read().await;
            guard
                .iter()
                .find(|c| c.track_id == track.id)
                .map(|c| (c.pcm.clone(), c.is_preview, c.bitrate_kbps))
        };

        let (pcm, is_preview, bitrate_kbps) = match cached {
            Some(hit) => hit,
            None => {
                let entry = self.fetch_and_decode_track(&track.id).await?;
                if self.generation.load(Ordering::SeqCst) != gen_id {
                    self.insert_pcm_cache(entry).await;
                    return Ok(());
                }
                let ret = (entry.pcm.clone(), entry.is_preview, entry.bitrate_kbps);
                self.insert_pcm_cache(entry).await;
                ret
            }
        };

        if self.generation.load(Ordering::SeqCst) != gen_id {
            return Ok(());
        }

        let total_frames = pcm.samples.len() / (pcm.channels.max(1) as usize);
        let dur_secs = total_frames as f64 / (pcm.sample_rate.max(1) as f64);

        let skip_frames = ((start_secs * pcm.sample_rate as f64) as usize).min(total_frames);
        let skip_samples = skip_frames * (pcm.channels as usize);
        let mut slice = pcm.samples[skip_samples..].to_vec();

        let (do_normalize, playing, target_gain) = {
            let st = self.lock_state();
            (
                st.normalize_volume,
                st.is_playing,
                Self::effective_gain(st.volume, st.muted),
            )
        };
        if do_normalize && (pcm.norm_gain - 1.0).abs() > 0.03 {
            let gain = pcm.norm_gain;
            for s in slice.iter_mut() {
                *s = (*s * gain).clamp(-0.99, 0.99);
            }
        }

        if let Some(out) = self.output.as_ref() {
            let src = CountingSource::new(
                slice,
                pcm.channels,
                pcm.sample_rate,
                gen_id,
                Arc::clone(&self.generation),
                self.frames_played.clone(),
                self.active_sample_rate.clone(),
                Arc::clone(&self.eq),
            );
            if let Some(fade_ms) = crossfade_ms {
                out.send(AudioOutputCmd::CrossfadeTo {
                    source: src,
                    fade_ms,
                    target_gain,
                });
            } else {
                out.send(AudioOutputCmd::Append(src));
                if playing {
                    out.send(AudioOutputCmd::Play);
                } else {
                    out.send(AudioOutputCmd::Pause);
                }
            }
        }

        {
            let mut st = self.lock_state();
            st.duration_secs = dur_secs;
            st.is_preview = is_preview;
            st.bitrate_kbps = bitrate_kbps;
            st.is_loading = false;
            st.audio_queued = true;
        }
        self.emit_snapshot();
        self.preload_next_track();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yandex::YandexMusicClient;

    #[test]
    fn unit_audio_and_parser_invariants() {
        assert_eq!(RepeatMode::from_str("all"), RepeatMode::All);
        assert_eq!(RepeatMode::from_str("one"), RepeatMode::One);
        assert_eq!(RepeatMode::from_str("unknown"), RepeatMode::Off);
        assert_eq!(RepeatMode::Off.cycle(), RepeatMode::All);
        assert_eq!(RepeatMode::All.cycle(), RepeatMode::One);
        assert_eq!(RepeatMode::One.cycle(), RepeatMode::Off);

        assert_eq!(AudioEngine::effective_gain(0.8, true), 0.0);
        assert_eq!(AudioEngine::effective_gain(0.0, false), 0.0);
        assert!(AudioEngine::effective_gain(0.5, false) > 0.0);
        assert!((AudioEngine::effective_gain(1.5, false) - 1.0).abs() < 1e-6);

        assert_eq!(YandexMusicClient::normalize_wave_diversity("favorite"), "favorite");
        assert_eq!(YandexMusicClient::normalize_wave_diversity("popular"), "popular");
        assert_eq!(YandexMusicClient::normalize_wave_diversity("discover"), "discover");
        assert_eq!(YandexMusicClient::normalize_wave_diversity("invalid"), "default");
        assert_eq!(YandexMusicClient::normalize_wave_mood("active"), "active");
        assert_eq!(YandexMusicClient::normalize_wave_mood("sad"), "sad");
        assert_eq!(YandexMusicClient::normalize_wave_mood("bad"), "all");
        assert_eq!(YandexMusicClient::normalize_wave_language("russian"), "russian");
        assert_eq!(YandexMusicClient::normalize_wave_language("without-words"), "without-words");
        assert_eq!(YandexMusicClient::normalize_wave_language("bad"), "any");

        let flat = BiquadCoeffs::peaking(44100.0, 910.0, EQ_Q, 0.0);
        assert!(!flat.active);
        let boost = BiquadCoeffs::peaking(44100.0, 60.0, EQ_Q, 6.0);
        assert!(boost.active && boost.b0.is_finite() && boost.a1.is_finite());

        // Invalid/empty audio bytes should return a clean Err, never panic.
        let empty: Arc<[u8]> = Vec::<u8>::new().into();
        assert!(decode_audio_bytes(empty, Some("mp3")).is_err());
        let garbage: Arc<[u8]> = b"not-a-valid-audio-stream".to_vec().into();
        assert!(decode_audio_bytes(garbage, None).is_err());

        // Track deserialization backward compatibility (older history.json without `disliked`).
        let legacy_json = r#"{"id":"42","album_id":null,"album_title":null,"title":"T","artist":"A","artist_id":null,"artwork_url":null,"duration_ms":1000,"content_warning":null}"#;
        let parsed: Track = serde_json::from_str(legacy_json).expect("legacy track deserialize");
        assert!(!parsed.liked);
        assert!(!parsed.disliked);

        // Crossfade frame counting isolation: only active generation advances frames_played.
        let frames = Arc::new(AtomicU64::new(0));
        let active_sr = Arc::new(AtomicU64::new(44100));
        let active_gen = Arc::new(AtomicU64::new(2));
        let eq = Arc::new(EqRuntime::new(false, [0.0; 5]));

        let mut old_src = CountingSource::new(
            vec![0.1; 20],
            2,
            44100,
            1, // superseded generation (fading out)
            Arc::clone(&active_gen),
            Arc::clone(&frames),
            Arc::clone(&active_sr),
            Arc::clone(&eq),
        );
        let mut new_src = CountingSource::new(
            vec![0.2; 20],
            2,
            44100,
            2, // active generation
            Arc::clone(&active_gen),
            Arc::clone(&frames),
            Arc::clone(&active_sr),
            Arc::clone(&eq),
        );
        for _ in 0..20 {
            let _ = old_src.next();
            let _ = new_src.next();
        }
        assert_eq!(frames.load(Ordering::Relaxed), 10);
    }

    #[tokio::test]
    async fn live_yandex_music_api_and_audio_decode() {
        let ym = YandexMusicClient::new(None, "ru".into());

        // 1. Live Chart / Home
        let home = ym.get_home().await.expect("fetch home/chart");
        assert!(!home.chart_tracks.is_empty(), "chart tracks empty");
        let first = &home.chart_tracks[0];
        assert!(!first.artists.is_empty(), "parsed track artists empty");
        println!("[OK] Chart #1: {} ({} artists) - {}", first.artist, first.artists.len(), first.title);

        // 2. Live Search + Page 2 pagination
        let (p1, artists, albums, _pls) = ym.search_all("lofi").await.expect("search_all");
        assert!(!p1.items.is_empty(), "search tracks page 0 empty");
        assert!(!artists.is_empty(), "search artists empty");
        assert!(!albums.is_empty(), "search albums empty");
        let p2 = ym.search_tracks_page("lofi", 1).await.expect("search page 1");
        assert!(!p2.items.is_empty(), "search tracks page 1 empty");
        println!("[OK] Search pagination: p0={} p1={}", p1.items.len(), p2.items.len());

        // 3. Live Artist Profile + paginated tracks + paginated albums
        if let Some(aid) = first.artist_id {
            let prof = ym.get_artist_profile(aid).await.expect("artist profile");
            assert_eq!(prof.artist.id, aid);
            let at = ym.get_artist_tracks(aid, 0).await.expect("artist tracks");
            assert!(!at.items.is_empty());
            let aa = ym.get_artist_albums(aid, 0).await.expect("artist albums");
            assert!(!aa.items.is_empty());
            println!("[OK] Artist {}: tracks={} albums={}", prof.artist.name, at.items.len(), aa.items.len());
        }

        // 4. Live Album detail
        if let Some(albid) = first.album_id {
            let alb = ym.get_album_detail(albid).await.expect("album detail");
            assert!(!alb.tracks.is_empty());
            println!("[OK] Album {}: {} tracks", alb.summary.title, alb.tracks.len());
        }

        // 5. Live Track Detail + Similar Tracks + Lyrics + LRC parser
        let detail = ym.get_track_detail(&first.id).await.expect("track detail");
        assert_eq!(detail.track.id, first.id);
        assert!(detail.cover_hd_url.is_some());
        println!(
            "[OK] TrackDetail {}: genre={:?} year={:?} labels={:?} similar={}",
            detail.track.title,
            detail.genre,
            detail.year,
            detail.labels,
            detail.similar_tracks.len()
        );

        let classic = ym.get_track_detail("1710808").await.expect("classic track detail");
        let lyr = classic.lyrics.expect("classic track lyrics");
        assert!(!lyr.lines.is_empty(), "classic track lyrics empty");
        println!("[OK] Lyrics (1710808): {} lines", lyr.lines.len());

        let parsed_lrc = crate::yandex::parse_lrc_lines(
            "[ar:Queen]\n[00:01.50]First line\n[00:12.345]Second line\n[01:02.00][02:00.50]Chorus\n",
        );
        assert_eq!(parsed_lrc.len(), 4);
        assert_eq!(parsed_lrc[0].time_ms, Some(1500));
        assert_eq!(parsed_lrc[1].time_ms, Some(12345));
        assert_eq!(parsed_lrc[2].time_ms, Some(62000));
        assert_eq!(parsed_lrc[3].time_ms, Some(120500));

        let auto_recs = ym.get_autoplay_tracks(&first.id).await;
        assert!(!auto_recs.is_empty(), "autoplay recommendations empty");
        println!("[OK] Autoplay tracks for {}: {}", first.title, auto_recs.len());

        // 6. Live MD5-signed audio resolution + Symphonia decode
        let audio = ym.resolve_audio(&first.id).await.expect("resolve audio");
        let bytes: Arc<[u8]> = ym
            .http()
            .get(&audio.url)
            .send()
            .await
            .expect("download audio")
            .bytes()
            .await
            .expect("read audio bytes")
            .to_vec()
            .into();
        let decoded = decode_audio_bytes(bytes, Some(&audio.codec)).expect("decode Yandex MP3/AAC");
        assert!(decoded.norm_gain > 0.4 && decoded.norm_gain <= 2.2);
        let secs = decoded.samples.len() as f64
            / (decoded.sample_rate as f64 * decoded.channels as f64);
        let rms = (decoded.samples.iter().map(|s| s * s).sum::<f32>()
            / decoded.samples.len() as f32)
            .sqrt();
        println!(
            "[OK] Audio decode: {} {}kbps {}Hz {}ch {:.2}s rms={:.4}",
            audio.codec, audio.bitrate_kbps, decoded.sample_rate, decoded.channels, secs, rms
        );
        assert!(secs > 5.0);
        assert!(rms > 0.001);
    }
}
