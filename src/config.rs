use crate::models::Track;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

static CONFIG_SAVE_LOCK: Mutex<()> = Mutex::new(());
static SESSION_SAVE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub yandex_token: Option<String>,
    #[serde(default = "default_volume")]
    pub volume: f32,
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default = "default_repeat")]
    pub repeat_mode: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_wave_diversity")]
    pub wave_diversity: String,
    #[serde(default = "default_wave_mood")]
    pub wave_mood: String,
    #[serde(default = "default_wave_language")]
    pub wave_language: String,
    #[serde(default = "default_true")]
    pub autoplay: bool,
    #[serde(default = "default_audio_quality")]
    pub audio_quality: String,
    #[serde(default)]
    pub normalize_volume: bool,
    #[serde(default)]
    pub crossfade_secs: u32,
    #[serde(default)]
    pub eq_enabled: bool,
    #[serde(default = "default_eq_preset")]
    pub eq_preset: String,
    #[serde(default = "default_eq_bands")]
    pub eq_bands: [f32; 5],
    #[serde(default)]
    pub output_device: Option<String>,
    #[serde(default = "default_seek_step")]
    pub seek_step_secs: u32,
    #[serde(default = "default_accent")]
    pub accent_color: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_true")]
    pub animations_enabled: bool,
    #[serde(default = "default_true")]
    pub show_bitrate_badge: bool,
    #[serde(default)]
    pub close_to_tray: bool,
    #[serde(default = "default_true")]
    pub discord_rpc: bool,
    #[serde(default)]
    pub discord_client_id: String,
    #[serde(default = "default_true")]
    pub restore_session: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerSettingsView {
    pub language: String,
    pub wave_diversity: String,
    pub wave_mood: String,
    pub wave_language: String,
    pub autoplay: bool,
    pub audio_quality: String,
    pub normalize_volume: bool,
    pub crossfade_secs: u32,
    pub eq_enabled: bool,
    pub eq_preset: String,
    pub eq_bands: [f32; 5],
    pub output_device: Option<String>,
    pub seek_step_secs: u32,
    pub accent_color: String,
    pub theme: String,
    pub animations_enabled: bool,
    pub show_bitrate_badge: bool,
    pub close_to_tray: bool,
    pub discord_rpc: bool,
    pub discord_client_id: String,
    pub restore_session: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackSession {
    pub queue: Vec<Track>,
    pub current_index: usize,
    pub position_secs: f64,
    #[serde(default)]
    pub wave_mode: bool,
    #[serde(default = "default_wave_station")]
    pub wave_station: String,
    #[serde(default)]
    pub wave_title: Option<String>,
}

fn default_volume() -> f32 {
    0.8
}

fn default_repeat() -> String {
    "off".to_string()
}

fn default_language() -> String {
    "en".to_string()
}

fn default_wave_diversity() -> String {
    "default".to_string()
}

fn default_wave_mood() -> String {
    "all".to_string()
}

fn default_wave_language() -> String {
    "any".to_string()
}

fn default_wave_station() -> String {
    "user:onyourwave".to_string()
}

fn default_eq_preset() -> String {
    "flat".to_string()
}

fn default_eq_bands() -> [f32; 5] {
    [0.0; 5]
}

fn default_true() -> bool {
    true
}

fn default_audio_quality() -> String {
    "high".to_string()
}

fn default_seek_step() -> u32 {
    5
}

fn default_accent() -> String {
    "gold".to_string()
}

fn default_theme() -> String {
    "dark".to_string()
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            yandex_token: None,
            volume: default_volume(),
            shuffle: false,
            repeat_mode: default_repeat(),
            language: default_language(),
            wave_diversity: default_wave_diversity(),
            wave_mood: default_wave_mood(),
            wave_language: default_wave_language(),
            autoplay: true,
            audio_quality: default_audio_quality(),
            normalize_volume: false,
            crossfade_secs: 0,
            eq_enabled: false,
            eq_preset: default_eq_preset(),
            eq_bands: default_eq_bands(),
            output_device: None,
            seek_step_secs: default_seek_step(),
            accent_color: default_accent(),
            theme: default_theme(),
            animations_enabled: true,
            show_bitrate_badge: true,
            close_to_tray: false,
            discord_rpc: true,
            discord_client_id: String::new(),
            restore_session: true,
        }
    }
}

impl AppConfig {
    pub fn settings_view(&self) -> PlayerSettingsView {
        PlayerSettingsView {
            language: self.language.clone(),
            wave_diversity: self.wave_diversity.clone(),
            wave_mood: self.wave_mood.clone(),
            wave_language: self.wave_language.clone(),
            autoplay: self.autoplay,
            audio_quality: self.audio_quality.clone(),
            normalize_volume: self.normalize_volume,
            crossfade_secs: self.crossfade_secs,
            eq_enabled: self.eq_enabled,
            eq_preset: self.eq_preset.clone(),
            eq_bands: self.eq_bands,
            output_device: self.output_device.clone(),
            seek_step_secs: self.seek_step_secs,
            accent_color: self.accent_color.clone(),
            theme: self.theme.clone(),
            animations_enabled: self.animations_enabled,
            show_bitrate_badge: self.show_bitrate_badge,
            close_to_tray: self.close_to_tray,
            discord_rpc: self.discord_rpc,
            discord_client_id: self.discord_client_id.clone(),
            restore_session: self.restore_session,
        }
    }
}

pub fn app_data_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir);
    let dir = base.join("onda-ym");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn webview_data_dir() -> PathBuf {
    let dir = app_data_dir().join("webview-profile");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn config_path() -> PathBuf {
    app_data_dir().join("session.json")
}

pub fn local_history_path() -> PathBuf {
    app_data_dir().join("history.json")
}

pub fn playback_session_path() -> PathBuf {
    app_data_dir().join("playback_session.json")
}

impl PlaybackSession {
    pub fn load() -> Option<Self> {
        let content = fs::read_to_string(playback_session_path()).ok()?;
        let mut s: Self = serde_json::from_str(&content).ok()?;
        if s.queue.is_empty() {
            return None;
        }
        if s.current_index >= s.queue.len() {
            s.current_index = 0;
        }
        if !s.position_secs.is_finite() || s.position_secs < 0.0 {
            s.position_secs = 0.0;
        }
        Some(s)
    }

    pub fn save_atomic(&self) {
        let _guard = SESSION_SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let path = playback_session_path();
        if let Ok(json) = serde_json::to_string(self) {
            let tmp = path.with_extension("json.tmp");
            if fs::write(&tmp, &json).is_ok() {
                if fs::rename(&tmp, &path).is_err() {
                    let _ = fs::write(&path, &json);
                    let _ = fs::remove_file(&tmp);
                }
            }
        }
    }
}

impl AppConfig {
    pub fn load() -> Self {
        let path = config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&content) {
                if cfg.language != "en" && cfg.language != "ru" {
                    cfg.language = default_language();
                }
                if !cfg.volume.is_finite() {
                    cfg.volume = default_volume();
                } else {
                    cfg.volume = cfg.volume.clamp(0.0, 1.0);
                }
                cfg.seek_step_secs = cfg.seek_step_secs.clamp(2, 30);
                cfg.crossfade_secs = cfg.crossfade_secs.min(6);
                for g in cfg.eq_bands.iter_mut() {
                    *g = if g.is_finite() {
                        g.clamp(-12.0, 12.0)
                    } else {
                        0.0
                    };
                }
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save_from_mutex(cfg: &Mutex<AppConfig>) {
        let _guard = CONFIG_SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let snapshot = cfg.lock().unwrap_or_else(|e| e.into_inner()).clone();
        Self::write_atomic(&snapshot);
    }

    fn write_atomic(cfg: &AppConfig) {
        let path = config_path();
        if let Ok(json) = serde_json::to_string_pretty(cfg) {
            let tmp = path.with_extension("json.tmp");
            if fs::write(&tmp, &json).is_ok() {
                if fs::rename(&tmp, &path).is_err() {
                    let _ = fs::write(&path, &json);
                    let _ = fs::remove_file(&tmp);
                }
            }
        }
    }
}
