use crate::audio::PlayerSnapshot;
use crate::win_util;
use std::sync::mpsc as std_mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tao::window::Window;

pub const DEFAULT_DISCORD_CLIENT_ID: &str = "1124055337234858005";

#[derive(Debug, Clone)]
pub enum MediaAction {
    Play,
    Pause,
    Toggle,
    Next,
    Prev,
    SeekTo(f64),
    SeekBy(f64),
}

#[derive(Debug, Clone)]
pub enum TrayAction {
    ShowWindow,
    TogglePlay,
    NextTrack,
    ToggleLike,
    Quit,
}

// --- Windows SMTC (System Media Transport Controls + Hardware Media Keys) ---

#[cfg(target_os = "windows")]
pub struct SystemMediaController {
    controls: souvlaki::MediaControls,
    last_track_id: Option<String>,
}

#[cfg(target_os = "windows")]
impl SystemMediaController {
    pub fn new(window: &Window, on_action: impl Fn(MediaAction) + Send + 'static) -> Option<Self> {
        use souvlaki::{MediaControlEvent, MediaControls, PlatformConfig, SeekDirection};
        use tao::platform::windows::WindowExtWindows;

        let hwnd = window.hwnd() as *mut std::ffi::c_void;
        let config = PlatformConfig {
            display_name: "Onda",
            dbus_name: "onda",
            hwnd: Some(hwnd),
        };
        let mut controls = MediaControls::new(config).ok()?;
        controls
            .attach(move |ev: MediaControlEvent| {
                let action = match ev {
                    MediaControlEvent::Play => Some(MediaAction::Play),
                    MediaControlEvent::Pause | MediaControlEvent::Stop => Some(MediaAction::Pause),
                    MediaControlEvent::Toggle => Some(MediaAction::Toggle),
                    MediaControlEvent::Next => Some(MediaAction::Next),
                    MediaControlEvent::Previous => Some(MediaAction::Prev),
                    MediaControlEvent::SetPosition(pos) => {
                        Some(MediaAction::SeekTo(pos.0.as_secs_f64()))
                    }
                    MediaControlEvent::SeekBy(dir, dur) => {
                        let secs = dur.as_secs_f64();
                        Some(MediaAction::SeekBy(match dir {
                            SeekDirection::Forward => secs,
                            SeekDirection::Backward => -secs,
                        }))
                    }
                    _ => None,
                };
                if let Some(a) = action {
                    on_action(a);
                }
            })
            .ok()?;

        Some(Self {
            controls,
            last_track_id: None,
        })
    }

    pub fn update(&mut self, snap: &PlayerSnapshot) {
        use souvlaki::{MediaMetadata, MediaPlayback, MediaPosition};

        let cur_id = snap.track.as_ref().map(|t| t.id.clone());
        if cur_id != self.last_track_id {
            self.last_track_id = cur_id;
            if let Some(ref tr) = snap.track {
                let dur = if snap.duration_secs > 0.0 {
                    Some(Duration::from_secs_f64(snap.duration_secs))
                } else if tr.duration_ms > 0 {
                    Some(Duration::from_millis(tr.duration_ms))
                } else {
                    None
                };
                let _ = self.controls.set_metadata(MediaMetadata {
                    title: Some(&tr.title),
                    artist: Some(&tr.artist),
                    album: tr.album_title.as_deref(),
                    cover_url: tr.artwork_url.as_deref(),
                    duration: dur,
                });
            }
        }

        let pb = if snap.track.is_none() {
            MediaPlayback::Stopped
        } else {
            let pos = Some(MediaPosition(Duration::from_secs_f64(
                snap.position_secs.max(0.0),
            )));
            if snap.is_playing {
                MediaPlayback::Playing { progress: pos }
            } else {
                MediaPlayback::Paused { progress: pos }
            }
        };
        let _ = self.controls.set_playback(pb);
    }
}

#[cfg(not(target_os = "windows"))]
pub struct SystemMediaController;
#[cfg(not(target_os = "windows"))]
impl SystemMediaController {
    pub fn new(_window: &Window, _on_action: impl Fn(MediaAction) + Send + 'static) -> Option<Self> {
        None
    }
    pub fn update(&mut self, _snap: &PlayerSnapshot) {}
}

// --- Windows System Tray Icon & Context Menu ---

#[cfg(target_os = "windows")]
pub struct SystemTrayController {
    tray: tray_icon::TrayIcon,
    item_show: tray_icon::menu::MenuItem,
    item_play: tray_icon::menu::MenuItem,
    item_next: tray_icon::menu::MenuItem,
    item_like: tray_icon::menu::MenuItem,
    item_quit: tray_icon::menu::MenuItem,
}

#[cfg(target_os = "windows")]
impl SystemTrayController {
    pub fn new(lang: &str, on_action: impl Fn(TrayAction) + Send + Sync + 'static) -> Option<Self> {
        use std::sync::Arc;
        use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
        use tray_icon::{Icon as TrayImg, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

        let is_en = lang == "en";
        let item_show = MenuItem::with_id(
            "tray_show",
            if is_en { "Open Onda" } else { "Открыть Onda" },
            true,
            None,
        );
        let item_play = MenuItem::with_id(
            "tray_play",
            if is_en { "Play / Pause" } else { "Пауза / Старт" },
            true,
            None,
        );
        let item_next = MenuItem::with_id(
            "tray_next",
            if is_en { "Next Track" } else { "Следующий трек" },
            true,
            None,
        );
        let item_like = MenuItem::with_id(
            "tray_like",
            if is_en { "Like Track" } else { "Мне нравится" },
            true,
            None,
        );
        let item_quit = MenuItem::with_id(
            "tray_quit",
            if is_en { "Quit Onda" } else { "Выйти из Onda" },
            true,
            None,
        );

        let menu = Menu::new();
        let _ = menu.append(&item_show);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&item_play);
        let _ = menu.append(&item_next);
        let _ = menu.append(&item_like);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&item_quit);

        let (rgba, w, h) = win_util::generate_app_icon_rgba();
        let icon = TrayImg::from_rgba(rgba, w, h).ok()?;

        let cb = Arc::new(on_action);
        let cb_tray = Arc::clone(&cb);
        TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| match ev {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
            | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => {
                cb_tray(TrayAction::ShowWindow);
            }
            _ => {}
        }));

        let cb_menu = Arc::clone(&cb);
        MenuEvent::set_event_handler(Some(move |ev: MenuEvent| match ev.id.0.as_str() {
            "tray_show" => cb_menu(TrayAction::ShowWindow),
            "tray_play" => cb_menu(TrayAction::TogglePlay),
            "tray_next" => cb_menu(TrayAction::NextTrack),
            "tray_like" => cb_menu(TrayAction::ToggleLike),
            "tray_quit" => cb_menu(TrayAction::Quit),
            _ => {}
        }));

        let tray = TrayIconBuilder::new()
            .with_tooltip("Onda")
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()
            .ok()?;

        Some(Self {
            tray,
            item_show,
            item_play,
            item_next,
            item_like,
            item_quit,
        })
    }

    pub fn update(&self, snap: &PlayerSnapshot, lang: &str) {
        let is_en = lang == "en";
        self.item_show
            .set_text(if is_en { "Open Onda" } else { "Открыть Onda" });
        self.item_next
            .set_text(if is_en { "Next Track" } else { "Следующий трек" });
        self.item_quit
            .set_text(if is_en { "Quit Onda" } else { "Выйти из Onda" });

        let play_lbl = if snap.is_playing {
            if is_en { "Pause" } else { "Пауза" }
        } else if is_en {
            "Play"
        } else {
            "Воспроизвести"
        };
        self.item_play.set_text(play_lbl);

        let liked = snap.track.as_ref().map(|t| t.liked).unwrap_or(false);
        let like_lbl = if liked {
            if is_en { "♥ Liked" } else { "♥ В любимых" }
        } else if is_en {
            "♡ Like Track"
        } else {
            "♡ Мне нравится"
        };
        self.item_like.set_text(like_lbl);

        let tip = match &snap.track {
            Some(tr) => {
                let raw = format!("Onda — {} — {}", tr.artist, tr.title);
                let clipped: String = raw.chars().take(120).collect();
                clipped
            }
            None => "Onda".to_string(),
        };
        let _ = self.tray.set_tooltip(Some(tip));
    }
}

#[cfg(not(target_os = "windows"))]
pub struct SystemTrayController;
#[cfg(not(target_os = "windows"))]
impl SystemTrayController {
    pub fn new(_lang: &str, _on_action: impl Fn(TrayAction) + Send + Sync + 'static) -> Option<Self> {
        None
    }
    pub fn update(&self, _snap: &PlayerSnapshot, _lang: &str) {}
}

// --- Discord Rich Presence Background Worker ---

enum DiscordCmd {
    Configure { enabled: bool, client_id: String },
    Update(PlayerSnapshot),
    Shutdown,
}

#[derive(Clone)]
pub struct DiscordRpcController {
    tx: std_mpsc::Sender<DiscordCmd>,
}

impl DiscordRpcController {
    pub fn spawn(initial_enabled: bool, initial_client_id: String) -> Self {
        let (tx, rx) = std_mpsc::channel::<DiscordCmd>();
        let _ = std::thread::Builder::new()
            .name("onda-discord-rpc".into())
            .spawn(move || {
                discord_worker_loop(rx, initial_enabled, initial_client_id);
            });
        Self { tx }
    }

    pub fn configure(&self, enabled: bool, client_id: String) {
        let _ = self.tx.send(DiscordCmd::Configure { enabled, client_id });
    }

    pub fn update(&self, snap: PlayerSnapshot) {
        let _ = self.tx.send(DiscordCmd::Update(snap));
    }

    pub fn shutdown(&self) {
        let _ = self.tx.send(DiscordCmd::Shutdown);
    }
}

#[cfg(target_os = "windows")]
fn discord_worker_loop(
    rx: std_mpsc::Receiver<DiscordCmd>,
    mut enabled: bool,
    raw_client_id: String,
) {
    use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};

    let resolve_id = |raw: &str| -> String {
        let trimmed = raw.trim();
        if trimmed.len() >= 15 && trimmed.chars().all(|c| c.is_ascii_digit()) {
            trimmed.to_string()
        } else {
            DEFAULT_DISCORD_CLIENT_ID.to_string()
        }
    };

    let mut client_id = resolve_id(&raw_client_id);
    let mut client: Option<DiscordIpcClient> = None;
    let mut connected = false;
    let mut last_connect_try = Instant::now() - Duration::from_secs(60);
    let mut last_snap: Option<PlayerSnapshot> = None;
    let mut last_sig = String::new();

    let disconnect = |client: &mut Option<DiscordIpcClient>, connected: &mut bool| {
        if let Some(ref mut c) = client {
            if *connected {
                let _ = c.clear_activity();
                let _ = c.close();
            }
        }
        *client = None;
        *connected = false;
    };

    let push_activity = |snap: &PlayerSnapshot,
                         client: &mut Option<DiscordIpcClient>,
                         connected: &mut bool,
                         client_id: &str,
                         last_connect_try: &mut Instant,
                         last_sig: &mut String| {
        let Some(ref tr) = snap.track else {
            if *connected {
                if let Some(ref mut c) = client {
                    let _ = c.clear_activity();
                }
            }
            last_sig.clear();
            return;
        };

        if !snap.is_playing {
            if *connected {
                if let Some(ref mut c) = client {
                    let _ = c.clear_activity();
                }
            }
            last_sig.clear();
            return;
        }

        // Deduplicate updates unless track changed or seek shifted playback start significantly
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        let pos_ms = (snap.position_secs.max(0.0) * 1000.0) as i64;
        let dur_ms = if snap.duration_secs > 1.0 {
            (snap.duration_secs * 1000.0) as i64
        } else {
            tr.duration_ms as i64
        };
        let start_ms = now_ms - pos_ms;
        let end_ms = start_ms + dur_ms;
        let sig = format!("{}|{}|{}", tr.id, snap.is_playing, start_ms / 4000);
        if *last_sig == sig && *connected {
            return;
        }

        if !*connected {
            if last_connect_try.elapsed() < Duration::from_secs(15) {
                return;
            }
            *last_connect_try = Instant::now();
            let mut c = DiscordIpcClient::new(client_id);
            if c.connect().is_ok() {
                *client = Some(c);
                *connected = true;
            } else {
                return;
            }
        }

        let track_url = match tr.album_id {
            Some(aid) => format!("https://music.yandex.ru/album/{aid}/track/{}", tr.id),
            None => format!("https://music.yandex.ru/track/{}", tr.id),
        };
        let sanitize_rpc_text = |raw: &str, fallback: &str| -> String {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                fallback.to_string()
            } else if trimmed.chars().count() < 2 {
                format!("{trimmed} ")
            } else {
                trimmed.chars().take(120).collect()
            }
        };
        let title = sanitize_rpc_text(&tr.title, "Onda");
        let artist = sanitize_rpc_text(&tr.artist, "Yandex Music");
        let album_label = tr
            .album_title
            .as_deref()
            .filter(|s| s.chars().count() >= 2)
            .unwrap_or("Onda · Яндекс Музыка");

        let mut assets = activity::Assets::new().large_text(album_label);
        if let Some(ref art) = tr.artwork_url {
            if art.starts_with("https://") {
                assets = assets.large_image(art.as_str());
            }
        }

        let mut act = activity::Activity::new()
            .activity_type(activity::ActivityType::Listening)
            .status_display_type(activity::StatusDisplayType::Details)
            .name("Onda")
            .details(&title)
            .state(&artist)
            .assets(assets)
            .buttons(vec![activity::Button::new("Яндекс Музыка", &track_url)]);

        if dur_ms > 2000 {
            act = act.timestamps(activity::Timestamps::new().start(start_ms).end(end_ms));
        }

        if let Some(ref mut c) = client {
            if c.set_activity(act).is_err() {
                let _ = c.close();
                *client = None;
                *connected = false;
                last_sig.clear();
            } else {
                *last_sig = sig;
            }
        }
    };

    loop {
        match rx.recv_timeout(Duration::from_secs(10)) {
            Ok(DiscordCmd::Shutdown) | Err(std_mpsc::RecvTimeoutError::Disconnected) => {
                disconnect(&mut client, &mut connected);
                break;
            }
            Ok(DiscordCmd::Configure {
                enabled: next_en,
                client_id: next_raw,
            }) => {
                let next_id = resolve_id(&next_raw);
                let id_changed = next_id != client_id;
                enabled = next_en;
                client_id = next_id;
                if !enabled || id_changed {
                    disconnect(&mut client, &mut connected);
                    last_sig.clear();
                }
                if enabled {
                    if let Some(ref snap) = last_snap {
                        push_activity(
                            snap,
                            &mut client,
                            &mut connected,
                            &client_id,
                            &mut last_connect_try,
                            &mut last_sig,
                        );
                    }
                }
            }
            Ok(DiscordCmd::Update(snap)) => {
                last_snap = Some(snap);
                if enabled {
                    if let Some(ref s) = last_snap {
                        push_activity(
                            s,
                            &mut client,
                            &mut connected,
                            &client_id,
                            &mut last_connect_try,
                            &mut last_sig,
                        );
                    }
                }
            }
            Err(std_mpsc::RecvTimeoutError::Timeout) => {
                // Lazy reconnect if Discord was opened after Onda started playing
                if enabled && !connected {
                    if let Some(ref s) = last_snap {
                        if s.is_playing && s.track.is_some() {
                            push_activity(
                                s,
                                &mut client,
                                &mut connected,
                                &client_id,
                                &mut last_connect_try,
                                &mut last_sig,
                            );
                        }
                    }
                }
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn discord_worker_loop(rx: std_mpsc::Receiver<DiscordCmd>, _enabled: bool, _raw_client_id: String) {
    while let Ok(cmd) = rx.recv() {
        if matches!(cmd, DiscordCmd::Shutdown) {
            break;
        }
    }
}
