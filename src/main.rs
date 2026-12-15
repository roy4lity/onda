#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod config;
mod integrations;
mod models;
mod win_util;
mod yandex;

use audio::{
    list_audio_output_devices, AudioEngine, AudioInitConfig, PlayerSnapshot, PositionTick,
    RepeatMode,
};
use config::{webview_data_dir, AppConfig, PlaybackSession};
use integrations::{
    DiscordRpcController, MediaAction, SystemMediaController, SystemTrayController, TrayAction,
};
use models::{Track, UserAccount};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tao::dpi::{LogicalPosition, LogicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Fullscreen, Window, WindowBuilder, WindowId};
use url::form_urlencoded;
use wry::{WebContext, WebView, WebViewBuilder};
use yandex::YandexMusicClient;

const INDEX_HTML: &str = include_str!("../ui/index.html");
const STYLES_CSS: &str = include_str!("../ui/styles.css");
const APP_JS: &str = include_str!("../ui/app.js");

const YANDEX_OAUTH_URL: &str =
    "https://oauth.yandex.ru/authorize?response_type=token&client_id=23cabbbdc6cd418abb4b39c32c41195d";

/// Lightweight hash observer injected strictly to read the OAuth `#access_token=` redirect fragment.
const OAUTH_FRAGMENT_SCRIPT: &str = r#"
(function() {
  function check() {
    try {
      var href = String(window.location.href || "");
      if (href.indexOf("access_token=") !== -1 && window.ipc && window.ipc.postMessage) {
        window.ipc.postMessage(href);
      }
    } catch (_) {}
  }
  check();
  window.addEventListener("hashchange", check);
  setInterval(check, 400);
})();
"#;

#[derive(Debug)]
enum AppEvent {
    IpcRequest(String),
    EvalMainJs(String),
    OpenLoginWindow { clear_existing_session: bool },
    CloseLoginWindow,
    LoginTokenCaptured(String),
    LoginVerifyFailed,
    MarkCookiesDirty,
    SetWindowFullscreen(bool),
    SetWindowTheme(bool),
    SetMiniMode(bool),
    PlayerStateSync(PlayerSnapshot),
    MediaAction(MediaAction),
    TrayAction(TrayAction),
    UpdateTrayLang(String),
    UpdateDiscordConfig { enabled: bool, client_id: String },
}

#[derive(Debug, Deserialize)]
struct IpcEnvelope {
    id: u64,
    cmd: String,
    #[serde(default)]
    payload: Value,
}

#[derive(Debug, Serialize)]
struct AuthStateEvent {
    authenticated: bool,
    user: Option<UserAccount>,
    login_open: bool,
}

struct LoginWindowState {
    window: Window,
    _webview: WebView,
    verifying: bool,
    last_checked_token: Option<String>,
}

fn lock_cfg(cfg: &Mutex<AppConfig>) -> MutexGuard<'_, AppConfig> {
    cfg.lock().unwrap_or_else(|e| e.into_inner())
}

fn persist_cfg_async(cfg: &Arc<Mutex<AppConfig>>) {
    let cfg_c = Arc::clone(cfg);
    tokio::task::spawn_blocking(move || {
        AppConfig::save_from_mutex(&cfg_c);
    });
}

fn to_json<T: Serialize>(value: T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| format!("Serialization error: {e}"))
}

fn extract_access_token_from_url(url_str: &str) -> Option<String> {
    let parsed = url::Url::parse(url_str).ok()?;
    for part in [parsed.fragment(), parsed.query()].into_iter().flatten() {
        for (k, v) in form_urlencoded::parse(part.as_bytes()) {
            if k == "access_token" {
                let tok = v.trim().to_string();
                if !tok.is_empty() {
                    return Some(tok);
                }
            }
        }
    }
    None
}

fn push_event(proxy: &EventLoopProxy<AppEvent>, event_name: &str, data: &impl Serialize) {
    let payload = serde_json::to_string(data).unwrap_or_else(|_| "null".into());
    let name_json = serde_json::to_string(event_name).unwrap_or_else(|_| "\"\"".into());
    let js = format!("window.__ondaOnEvent && window.__ondaOnEvent({name_json}, {payload});");
    let _ = proxy.send_event(AppEvent::EvalMainJs(js));
}

fn push_response(proxy: &EventLoopProxy<AppEvent>, id: u64, ok: bool, data: Value) {
    let payload = serde_json::to_string(&data).unwrap_or_else(|_| "null".into());
    let js = format!("window.__ondaOnResponse && window.__ondaOnResponse({id}, {ok}, {payload});");
    let _ = proxy.send_event(AppEvent::EvalMainJs(js));
}

async fn run_account_sync(
    ym: &YandexMusicClient,
    engine: &AudioEngine,
    proxy: &EventLoopProxy<AppEvent>,
    reason: &str,
) {
    if ym.current_account().await.is_none() {
        return;
    }
    if let Ok(sets) = ym.sync_account_sets().await {
        engine.sync_account_tracks_in_queue(&sets.liked_ids, &sets.disliked_ids);
        push_event(
            proxy,
            "account_sync",
            &json!({
                "liked_ids": sets.liked_ids,
                "disliked_ids": sets.disliked_ids,
                "liked_artist_ids": sets.liked_artist_ids,
                "liked_album_ids": sets.liked_album_ids,
                "reason": reason
            }),
        );
    }
}

fn main() {
    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Failed to start Tokio runtime"),
    );

    let cfg = Arc::new(Mutex::new(AppConfig::load()));
    let init_cfg = lock_cfg(&cfg).clone();
    let init_is_dark = init_cfg.theme != "light";

    let ym = YandexMusicClient::new(init_cfg.yandex_token.clone(), init_cfg.language.clone());
    rt.block_on(ym.set_audio_quality(&init_cfg.audio_quality));

    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let app_icon = win_util::generate_app_icon();

    let main_window = WindowBuilder::new()
        .with_title("Onda")
        .with_inner_size(LogicalSize::new(1120.0, 740.0))
        .with_min_inner_size(LogicalSize::new(780.0, 540.0))
        .with_window_icon(app_icon.clone())
        .build(&event_loop)
        .expect("Failed to create main window");

    win_util::apply_window_theme(&main_window, init_is_dark);
    let main_window_id: WindowId = main_window.id();

    let mut main_web_context = WebContext::new(Some(webview_data_dir().join("app")));

    let init_bg = if init_is_dark {
        (12, 12, 13, 255)
    } else {
        (247, 247, 249, 255)
    };

    let ipc_proxy = proxy.clone();
    let main_webview = WebViewBuilder::new_with_web_context(&mut main_web_context)
        .with_background_color(init_bg)
        .with_custom_protocol("onda".into(), move |_id, request| {
            let path = request.uri().path();
            let (mime, body): (&str, &[u8]) = match path {
                "/styles.css" => ("text/css; charset=utf-8", STYLES_CSS.as_bytes()),
                "/app.js" => ("application/javascript; charset=utf-8", APP_JS.as_bytes()),
                _ => ("text/html; charset=utf-8", INDEX_HTML.as_bytes()),
            };
            http::Response::builder()
                .status(200)
                .header(http::header::CONTENT_TYPE, mime)
                .body(std::borrow::Cow::Borrowed(body))
                .unwrap()
        })
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(AppEvent::IpcRequest(req.body().to_string()));
        })
        .with_url("onda://localhost/index.html")
        .build(&main_window)
        .expect("Failed to build main WebView2");

    let mut login_web_context = WebContext::new(Some(webview_data_dir().join("yandex-login")));

    let discord_rpc =
        DiscordRpcController::spawn(init_cfg.discord_rpc, init_cfg.discord_client_id.clone());

    let smtc_proxy = proxy.clone();
    let mut smtc = SystemMediaController::new(&main_window, move |action| {
        let _ = smtc_proxy.send_event(AppEvent::MediaAction(action));
    });

    let tray_proxy = proxy.clone();
    let tray = SystemTrayController::new(&init_cfg.language, move |action| {
        let _ = tray_proxy.send_event(AppEvent::TrayAction(action));
    });

    let audio_proxy = proxy.clone();
    let tick_proxy = proxy.clone();
    let discord_for_audio = discord_rpc.clone();
    let engine = {
        let _guard = rt.enter();
        AudioEngine::new(
            ym.clone(),
            AudioInitConfig {
                volume: init_cfg.volume,
                shuffle: init_cfg.shuffle,
                repeat: RepeatMode::from_str(&init_cfg.repeat_mode),
                wave_diversity: init_cfg.wave_diversity.clone(),
                wave_mood: init_cfg.wave_mood.clone(),
                wave_language: init_cfg.wave_language.clone(),
                autoplay: init_cfg.autoplay,
                normalize_volume: init_cfg.normalize_volume,
                crossfade_secs: init_cfg.crossfade_secs,
                eq_enabled: init_cfg.eq_enabled,
                eq_bands: init_cfg.eq_bands,
                output_device: init_cfg.output_device.clone(),
            },
            move |snapshot: PlayerSnapshot| {
                push_event(&audio_proxy, "player_state", &snapshot);
                discord_for_audio.update(snapshot.clone());
                let _ = audio_proxy.send_event(AppEvent::PlayerStateSync(snapshot));
            },
            move |tick: PositionTick| {
                push_event(&tick_proxy, "player_tick", &tick);
            },
        )
    };

    // Restore last playback session (paused at exact saved second)
    if init_cfg.restore_session {
        if let Some(sess) = PlaybackSession::load() {
            engine.restore_session(sess);
        }
    }

    // Periodic live account synchronization every 30 seconds
    {
        let ym_sync = ym.clone();
        let eng_sync = engine.clone();
        let proxy_sync = proxy.clone();
        rt.spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(30));
            interval.tick().await;
            loop {
                interval.tick().await;
                run_account_sync(&ym_sync, &eng_sync, &proxy_sync, "poll").await;
            }
        });
    }

    // Periodic session snapshot saver (every 15 seconds when a track is loaded)
    {
        let eng_sess = engine.clone();
        let cfg_sess = cfg.clone();
        rt.spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(15));
            interval.tick().await;
            loop {
                interval.tick().await;
                if lock_cfg(&cfg_sess).restore_session {
                    if let Some(sess) = eng_sess.export_session() {
                        tokio::task::spawn_blocking(move || sess.save_atomic());
                    }
                }
            }
        });
    }

    let mut login_state: Option<LoginWindowState> = None;
    let mut cookies_need_clear = false;
    let mut last_focus_sync = Instant::now() - Duration::from_secs(60);
    let mut mini_mode = false;
    let mut saved_normal_bounds: Option<(LogicalSize<f64>, Option<PhysicalPosition<i32>>)> = None;

    event_loop.run(move |event, elwt, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                window_id,
                event: WindowEvent::Focused(true),
                ..
            } if window_id == main_window_id => {
                if last_focus_sync.elapsed() >= Duration::from_secs(6) {
                    last_focus_sync = Instant::now();
                    let ym_c = ym.clone();
                    let eng_c = engine.clone();
                    let p = proxy.clone();
                    rt.spawn(async move {
                        run_account_sync(&ym_c, &eng_c, &p, "focus").await;
                    });
                }
            }

            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if window_id == main_window_id {
                    let close_to_tray = lock_cfg(&cfg).close_to_tray && tray.is_some();
                    if lock_cfg(&cfg).restore_session {
                        if let Some(sess) = engine.export_session() {
                            sess.save_atomic();
                        }
                    }
                    if close_to_tray {
                        main_window.set_visible(false);
                    } else {
                        login_state = None;
                        discord_rpc.shutdown();
                        *control_flow = ControlFlow::Exit;
                    }
                } else if login_state
                    .as_ref()
                    .map(|l| l.window.id() == window_id)
                    .unwrap_or(false)
                {
                    login_state = None;
                    let ym_c = ym.clone();
                    let p = proxy.clone();
                    rt.spawn(async move {
                        let user = ym_c.current_account().await;
                        push_event(
                            &p,
                            "auth_state",
                            &AuthStateEvent {
                                authenticated: user.is_some(),
                                user,
                                login_open: false,
                            },
                        );
                    });
                }
            }

            Event::UserEvent(app_event) => match app_event {
                AppEvent::EvalMainJs(js) => {
                    let _ = main_webview.evaluate_script(&js);
                }

                AppEvent::MarkCookiesDirty => {
                    cookies_need_clear = true;
                }

                AppEvent::SetWindowFullscreen(fs) => {
                    main_window.set_fullscreen(if fs {
                        Some(Fullscreen::Borderless(None))
                    } else {
                        None
                    });
                    push_event(&proxy, "window_fullscreen", &json!({ "fullscreen": fs }));
                }

                AppEvent::SetWindowTheme(is_dark) => {
                    win_util::apply_window_theme(&main_window, is_dark);
                }

                AppEvent::SetMiniMode(enable) => {
                    if enable == mini_mode {
                        push_event(&proxy, "mini_mode", &json!({ "enabled": mini_mode }));
                        return;
                    }
                    if enable {
                        if main_window.fullscreen().is_some() {
                            main_window.set_fullscreen(None);
                            push_event(&proxy, "window_fullscreen", &json!({ "fullscreen": false }));
                        }
                        let scale = main_window.scale_factor().max(1.0);
                        let sz = main_window.inner_size().to_logical::<f64>(scale);
                        let pos = main_window.outer_position().ok();
                        saved_normal_bounds = Some((sz, pos));
                        main_window.set_min_inner_size(Some(LogicalSize::new(340.0, 120.0)));
                        main_window.set_inner_size(LogicalSize::new(380.0, 138.0));
                        main_window.set_always_on_top(true);
                        mini_mode = true;
                    } else {
                        main_window.set_always_on_top(false);
                        main_window.set_min_inner_size(Some(LogicalSize::new(780.0, 540.0)));
                        if let Some((sz, pos)) = saved_normal_bounds.take() {
                            main_window.set_inner_size(LogicalSize::new(
                                sz.width.max(780.0),
                                sz.height.max(540.0),
                            ));
                            if let Some(p) = pos {
                                main_window.set_outer_position(p);
                            }
                        } else {
                            main_window.set_inner_size(LogicalSize::new(1120.0, 740.0));
                        }
                        mini_mode = false;
                    }
                    push_event(&proxy, "mini_mode", &json!({ "enabled": mini_mode }));
                }

                AppEvent::PlayerStateSync(snap) => {
                    if let Some(ref mut s) = smtc {
                        s.update(&snap);
                    }
                    if let Some(ref tr) = tray {
                        let lang = lock_cfg(&cfg).language.clone();
                        tr.update(&snap, &lang);
                    }
                }

                AppEvent::UpdateTrayLang(lang) => {
                    if let Some(ref tr) = tray {
                        let snap = engine.snapshot();
                        tr.update(&snap, &lang);
                    }
                }

                AppEvent::UpdateDiscordConfig { enabled, client_id } => {
                    discord_rpc.configure(enabled, client_id);
                }

                AppEvent::MediaAction(action) => match action {
                    MediaAction::Play => engine.play(),
                    MediaAction::Pause => engine.pause(),
                    MediaAction::Toggle => engine.toggle_play_pause(),
                    MediaAction::Next => {
                        let eng_c = engine.clone();
                        rt.spawn(async move { eng_c.next_track().await });
                    }
                    MediaAction::Prev => {
                        let eng_c = engine.clone();
                        rt.spawn(async move { eng_c.prev_track().await });
                    }
                    MediaAction::SeekTo(secs) => {
                        let eng_c = engine.clone();
                        rt.spawn(async move { eng_c.seek(secs).await });
                    }
                    MediaAction::SeekBy(delta) => {
                        let eng_c = engine.clone();
                        let cur = engine.snapshot().position_secs;
                        rt.spawn(async move { eng_c.seek((cur + delta).max(0.0)).await });
                    }
                },

                AppEvent::TrayAction(action) => match action {
                    TrayAction::ShowWindow => {
                        main_window.set_visible(true);
                        main_window.set_minimized(false);
                        main_window.set_focus();
                    }
                    TrayAction::TogglePlay => engine.toggle_play_pause(),
                    TrayAction::NextTrack => {
                        let eng_c = engine.clone();
                        rt.spawn(async move { eng_c.next_track().await });
                    }
                    TrayAction::ToggleLike => {
                        let ym_c = ym.clone();
                        let eng_c = engine.clone();
                        let p = proxy.clone();
                        rt.spawn(async move {
                            if let Some(tr) = eng_c.snapshot().track {
                                if let Ok(now_liked) =
                                    ym_c.toggle_like(&tr.id, tr.album_id, !tr.liked).await
                                {
                                    eng_c.update_track_liked_in_queue(&tr.id, now_liked);
                                    run_account_sync(&ym_c, &eng_c, &p, "tray_like").await;
                                }
                            }
                        });
                    }
                    TrayAction::Quit => {
                        if lock_cfg(&cfg).restore_session {
                            if let Some(sess) = engine.export_session() {
                                sess.save_atomic();
                            }
                        }
                        login_state = None;
                        discord_rpc.shutdown();
                        *control_flow = ControlFlow::Exit;
                    }
                },

                AppEvent::OpenLoginWindow {
                    clear_existing_session,
                } => {
                    if let Some(existing) = &login_state {
                        existing.window.set_minimized(false);
                        existing.window.set_focus();
                        return;
                    }

                    let clear_now = clear_existing_session || cookies_need_clear;
                    cookies_need_clear = false;

                    let (win_w, win_h, win_pos) = {
                        let target_w = 560.0_f64;
                        let target_h = 720.0_f64;
                        if let Some(mon) = main_window.current_monitor() {
                            let scale = mon.scale_factor().max(1.0);
                            let mon_pos = mon.position();
                            let mon_size = mon.size();
                            let mon_w = (mon_size.width as f64) / scale;
                            let mon_h = (mon_size.height as f64) / scale;
                            let w = target_w.min((mon_w - 64.0).max(420.0));
                            let h = target_h.min((mon_h - 80.0).max(520.0));
                            let x = (mon_pos.x as f64) / scale + (mon_w - w) / 2.0;
                            let y = (mon_pos.y as f64) / scale + (mon_h - h) / 2.0;
                            (w, h, Some(LogicalPosition::new(x, y)))
                        } else {
                            (target_w, target_h, None)
                        }
                    };

                    let login_title = if lock_cfg(&cfg).language == "en" {
                        "Onda — Sign in to Yandex Music"
                    } else {
                        "Onda — Вход в Яндекс Музыку"
                    };

                    let mut wb = WindowBuilder::new()
                        .with_title(login_title)
                        .with_inner_size(LogicalSize::new(win_w, win_h))
                        .with_min_inner_size(LogicalSize::new(420.0, 520.0))
                        .with_window_icon(app_icon.clone());
                    if let Some(pos) = win_pos {
                        wb = wb.with_position(pos);
                    }

                    match wb.build(elwt) {
                        Ok(win) => {
                            win_util::apply_dark_titlebar(&win);
                            let nav_proxy = proxy.clone();
                            let ipc_login_proxy = proxy.clone();

                            match WebViewBuilder::new_with_web_context(&mut login_web_context)
                                .with_background_color((18, 18, 20, 255))
                                .with_initialization_script(OAUTH_FRAGMENT_SCRIPT)
                                .with_navigation_handler(move |url| {
                                    if let Some(tok) = extract_access_token_from_url(&url) {
                                        let _ = nav_proxy
                                            .send_event(AppEvent::LoginTokenCaptured(tok));
                                    }
                                    true
                                })
                                .with_ipc_handler(move |req| {
                                    if let Some(tok) = extract_access_token_from_url(req.body()) {
                                        let _ = ipc_login_proxy
                                            .send_event(AppEvent::LoginTokenCaptured(tok));
                                    }
                                })
                                .with_url(YANDEX_OAUTH_URL)
                                .build(&win)
                            {
                                Ok(wv) => {
                                    if clear_now {
                                        for origin in [
                                            "https://yandex.ru",
                                            "https://passport.yandex.ru",
                                            "https://oauth.yandex.ru",
                                            "https://music.yandex.ru",
                                        ] {
                                            if let Ok(cookies) = wv.cookies_for_url(origin) {
                                                for c in cookies {
                                                    let _ = wv.delete_cookie(&c);
                                                }
                                            }
                                        }
                                        let _ = wv.load_url(YANDEX_OAUTH_URL);
                                    }

                                    login_state = Some(LoginWindowState {
                                        window: win,
                                        _webview: wv,
                                        verifying: false,
                                        last_checked_token: None,
                                    });

                                    let ym_c = ym.clone();
                                    let p = proxy.clone();
                                    rt.spawn(async move {
                                        let user = ym_c.current_account().await;
                                        push_event(
                                            &p,
                                            "auth_state",
                                            &AuthStateEvent {
                                                authenticated: user.is_some(),
                                                user,
                                                login_open: true,
                                            },
                                        );
                                    });
                                }
                                Err(err) => {
                                    push_event(
                                        &proxy,
                                        "toast",
                                        &json!({ "kind": "error", "message": format!("WebView error: {err}") }),
                                    );
                                }
                            }
                        }
                        Err(err) => {
                            push_event(
                                &proxy,
                                "toast",
                                &json!({ "kind": "error", "message": format!("Window error: {err}") }),
                            );
                        }
                    }
                }

                AppEvent::CloseLoginWindow => {
                    login_state = None;
                    main_window.set_minimized(false);
                    main_window.set_focus();
                }

                AppEvent::LoginVerifyFailed => {
                    if let Some(ls) = login_state.as_mut() {
                        ls.verifying = false;
                    }
                }

                AppEvent::LoginTokenCaptured(token) => {
                    let Some(ls) = login_state.as_mut() else {
                        return;
                    };
                    if ls.verifying || ls.last_checked_token.as_deref() == Some(token.as_str()) {
                        return;
                    }
                    ls.verifying = true;
                    ls.last_checked_token = Some(token.clone());

                    let ym_c = ym.clone();
                    let eng_c = engine.clone();
                    let cfg_c = cfg.clone();
                    let p = proxy.clone();
                    rt.spawn(async move {
                        ym_c.set_token(Some(token.clone())).await;
                        match ym_c.fetch_account().await {
                            Ok(acc) => {
                                let lang = {
                                    let mut c = lock_cfg(&cfg_c);
                                    c.yandex_token = Some(token);
                                    c.language.clone()
                                };
                                persist_cfg_async(&cfg_c);
                                let _ = p.send_event(AppEvent::CloseLoginWindow);
                                push_event(
                                    &p,
                                    "auth_state",
                                    &AuthStateEvent {
                                        authenticated: true,
                                        user: Some(acc.clone()),
                                        login_open: false,
                                    },
                                );
                                let msg = if lang == "en" {
                                    format!("Welcome, {}", acc.display_name)
                                } else {
                                    format!("Добро пожаловать, {}", acc.display_name)
                                };
                                push_event(
                                    &p,
                                    "toast",
                                    &json!({ "kind": "success", "message": msg }),
                                );
                                run_account_sync(&ym_c, &eng_c, &p, "login").await;
                            }
                            Err(_) => {
                                ym_c.set_token(None).await;
                                let _ = p.send_event(AppEvent::LoginVerifyFailed);
                            }
                        }
                    });
                }

                AppEvent::IpcRequest(raw) => {
                    let Ok(env) = serde_json::from_str::<IpcEnvelope>(&raw) else {
                        return;
                    };

                    let ym_c = ym.clone();
                    let eng_c = engine.clone();
                    let cfg_c = cfg.clone();
                    let p = proxy.clone();
                    let login_open_now = login_state.is_some();

                    rt.spawn(async move {
                        let res = handle_ipc_command(
                            &env.cmd,
                            env.payload,
                            &ym_c,
                            &eng_c,
                            &cfg_c,
                            &p,
                            login_open_now,
                        )
                        .await;

                        match res {
                            Ok(val) => push_response(&p, env.id, true, val),
                            Err(err) => push_response(&p, env.id, false, json!({ "error": err })),
                        }
                    });
                }
            },

            _ => {}
        }
    });
}

async fn handle_ipc_command(
    cmd: &str,
    payload: Value,
    ym: &YandexMusicClient,
    engine: &AudioEngine,
    cfg: &Arc<Mutex<AppConfig>>,
    proxy: &EventLoopProxy<AppEvent>,
    login_open: bool,
) -> Result<Value, String> {
    match cmd {
        "bootstrap" => {
            let user = if ym.has_token().await {
                match ym.fetch_account().await {
                    Ok(u) => {
                        let _ = ym.sync_account_sets().await;
                        if let Some(cloud_ws) = ym.get_wave_settings().await {
                            engine.sync_wave_settings_values(&cloud_ws);
                            {
                                let mut c = lock_cfg(cfg);
                                c.wave_diversity = cloud_ws.diversity;
                                c.wave_mood = cloud_ws.mood_energy;
                                c.wave_language = cloud_ws.language;
                            }
                            persist_cfg_async(cfg);
                        }
                        Some(u)
                    }
                    Err(_) => {
                        ym.set_token(None).await;
                        lock_cfg(cfg).yandex_token = None;
                        persist_cfg_async(cfg);
                        None
                    }
                }
            } else {
                None
            };

            let settings = lock_cfg(cfg).settings_view();
            let language = settings.language.clone();
            let liked_ids = ym.liked_track_id_list().await;
            let disliked_ids = ym.disliked_track_id_list().await;
            let liked_artist_ids = ym.liked_artist_id_list().await;
            let liked_album_ids = ym.liked_album_id_list().await;
            let audio_devices = tokio::task::spawn_blocking(list_audio_output_devices)
                .await
                .unwrap_or_default();
            let player = engine.snapshot();
            Ok(json!({
                "authenticated": user.is_some(),
                "user": user,
                "login_open": login_open,
                "language": language,
                "settings": settings,
                "liked_ids": liked_ids,
                "disliked_ids": disliked_ids,
                "liked_artist_ids": liked_artist_ids,
                "liked_album_ids": liked_album_ids,
                "audio_devices": audio_devices,
                "player": player
            }))
        }

        "set_language" => {
            let lang = payload
                .get("language")
                .and_then(|v| v.as_str())
                .unwrap_or("ru");
            let normalized = if lang == "en" { "en" } else { "ru" };
            ym.set_language(normalized).await;
            {
                let mut c = lock_cfg(cfg);
                c.language = normalized.to_string();
            }
            persist_cfg_async(cfg);
            let _ = proxy.send_event(AppEvent::UpdateTrayLang(normalized.to_string()));
            Ok(json!({ "language": normalized }))
        }

        "update_settings" => {
            let new_lang = payload
                .get("language")
                .and_then(|v| v.as_str())
                .map(|s| if s == "en" { "en" } else { "ru" }.to_string());
            let new_autoplay = payload.get("autoplay").and_then(|v| v.as_bool());
            let new_quality = payload
                .get("audio_quality")
                .and_then(|v| v.as_str())
                .map(|s| match s {
                    "max" | "high" | "medium" | "low" => s.to_string(),
                    _ => "high".to_string(),
                });
            let new_normalize = payload.get("normalize_volume").and_then(|v| v.as_bool());
            let new_crossfade = payload
                .get("crossfade_secs")
                .and_then(|v| v.as_u64())
                .map(|n| n.min(6) as u32);
            let new_eq_enabled = payload.get("eq_enabled").and_then(|v| v.as_bool());
            let new_eq_preset = payload
                .get("eq_preset")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let new_eq_bands = payload.get("eq_bands").and_then(|v| v.as_array()).and_then(|arr| {
                if arr.len() == 5 {
                    let mut out = [0.0_f32; 5];
                    for (i, item) in arr.iter().enumerate() {
                        let f = item.as_f64().unwrap_or(0.0) as f32;
                        out[i] = if f.is_finite() { f.clamp(-12.0, 12.0) } else { 0.0 };
                    }
                    Some(out)
                } else {
                    None
                }
            });
            let new_output_device = payload.get("output_device").map(|v| {
                v.as_str()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            });
            let new_seek_step = payload
                .get("seek_step_secs")
                .and_then(|v| v.as_u64())
                .map(|n| n.clamp(2, 30) as u32);
            let new_accent = payload
                .get("accent_color")
                .and_then(|v| v.as_str())
                .map(|s| match s {
                    "gold" | "coral" | "emerald" | "sky" | "violet" | "mono" => s.to_string(),
                    _ => "gold".to_string(),
                });
            let new_theme = payload
                .get("theme")
                .and_then(|v| v.as_str())
                .map(|s| if s == "light" { "light" } else { "dark" }.to_string());
            let new_anims = payload.get("animations_enabled").and_then(|v| v.as_bool());
            let new_badge = payload.get("show_bitrate_badge").and_then(|v| v.as_bool());
            let new_close_to_tray = payload.get("close_to_tray").and_then(|v| v.as_bool());
            let new_discord_rpc = payload.get("discord_rpc").and_then(|v| v.as_bool());
            let new_discord_cid = payload
                .get("discord_client_id")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string());
            let new_restore_session = payload.get("restore_session").and_then(|v| v.as_bool());

            if let Some(ref l) = new_lang {
                ym.set_language(l).await;
                let _ = proxy.send_event(AppEvent::UpdateTrayLang(l.clone()));
            }
            if let Some(ref q) = new_quality {
                ym.set_audio_quality(q).await;
            }
            if let Some(ap) = new_autoplay {
                engine.set_autoplay(ap);
            }
            if let Some(norm) = new_normalize {
                engine.set_normalize_volume(norm);
            }
            if let Some(cf) = new_crossfade {
                engine.set_crossfade(cf);
            }
            if let Some(ref dev_opt) = new_output_device {
                engine.set_output_device(dev_opt.clone()).await;
            }
            if let Some(ref th) = new_theme {
                let _ = proxy.send_event(AppEvent::SetWindowTheme(th != "light"));
            }

            let (updated, eq_sync, discord_sync) = {
                let mut c = lock_cfg(cfg);
                if let Some(l) = new_lang {
                    c.language = l;
                }
                if let Some(ap) = new_autoplay {
                    c.autoplay = ap;
                }
                if let Some(q) = new_quality {
                    c.audio_quality = q;
                }
                if let Some(norm) = new_normalize {
                    c.normalize_volume = norm;
                }
                if let Some(cf) = new_crossfade {
                    c.crossfade_secs = cf;
                }
                let eq_changed = new_eq_enabled.is_some() || new_eq_bands.is_some();
                if let Some(en) = new_eq_enabled {
                    c.eq_enabled = en;
                }
                if let Some(p) = new_eq_preset {
                    c.eq_preset = p;
                }
                if let Some(b) = new_eq_bands {
                    c.eq_bands = b;
                }
                if let Some(dev) = new_output_device {
                    c.output_device = dev;
                }
                if let Some(step) = new_seek_step {
                    c.seek_step_secs = step;
                }
                if let Some(acc) = new_accent {
                    c.accent_color = acc;
                }
                if let Some(th) = new_theme {
                    c.theme = th;
                }
                if let Some(an) = new_anims {
                    c.animations_enabled = an;
                }
                if let Some(b) = new_badge {
                    c.show_bitrate_badge = b;
                }
                if let Some(ct) = new_close_to_tray {
                    c.close_to_tray = ct;
                }
                let discord_changed = new_discord_rpc.is_some() || new_discord_cid.is_some();
                if let Some(dr) = new_discord_rpc {
                    c.discord_rpc = dr;
                }
                if let Some(cid) = new_discord_cid {
                    c.discord_client_id = cid;
                }
                if let Some(rs) = new_restore_session {
                    c.restore_session = rs;
                }
                (
                    c.settings_view(),
                    if eq_changed {
                        Some((c.eq_enabled, c.eq_bands))
                    } else {
                        None
                    },
                    if discord_changed {
                        Some((c.discord_rpc, c.discord_client_id.clone()))
                    } else {
                        None
                    },
                )
            };

            if let Some((en, bands)) = eq_sync {
                engine.set_eq(en, bands);
            }
            if let Some((en, cid)) = discord_sync {
                let _ = proxy.send_event(AppEvent::UpdateDiscordConfig {
                    enabled: en,
                    client_id: cid,
                });
            }
            persist_cfg_async(cfg);
            to_json(updated)
        }

        "get_audio_devices" => {
            let devices = tokio::task::spawn_blocking(list_audio_output_devices)
                .await
                .unwrap_or_default();
            to_json(devices)
        }

        "set_sleep_timer" => {
            let minutes = payload.get("minutes").and_then(|v| v.as_u64());
            let end_of_track = payload
                .get("end_of_track")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            engine.set_sleep_timer(minutes, end_of_track);
            Ok(json!({ "ok": true }))
        }

        "set_mini_mode" => {
            let enabled = payload
                .get("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let _ = proxy.send_event(AppEvent::SetMiniMode(enabled));
            Ok(json!({ "enabled": enabled }))
        }

        "clear_history" => {
            ym.clear_local_history().await;
            Ok(json!({ "ok": true }))
        }

        "sync_now" => {
            run_account_sync(ym, engine, proxy, "manual").await;
            Ok(json!({
                "liked_ids": ym.liked_track_id_list().await,
                "disliked_ids": ym.disliked_track_id_list().await,
                "liked_artist_ids": ym.liked_artist_id_list().await,
                "liked_album_ids": ym.liked_album_id_list().await
            }))
        }

        "open_login" => {
            let clear = payload
                .get("clear")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let _ = proxy.send_event(AppEvent::OpenLoginWindow {
                clear_existing_session: clear,
            });
            Ok(json!({ "opened": true }))
        }

        "logout" => {
            ym.set_token(None).await;
            let lang = {
                let mut c = lock_cfg(cfg);
                c.yandex_token = None;
                c.language.clone()
            };
            persist_cfg_async(cfg);
            let _ = proxy.send_event(AppEvent::MarkCookiesDirty);
            push_event(
                proxy,
                "auth_state",
                &AuthStateEvent {
                    authenticated: false,
                    user: None,
                    login_open: false,
                },
            );
            let msg = if lang == "en" {
                "Signed out of Yandex Music"
            } else {
                "Вы вышли из Яндекс Музыки"
            };
            push_event(proxy, "toast", &json!({ "kind": "info", "message": msg }));
            Ok(json!({ "ok": true }))
        }

        "open_external_url" => {
            let url = payload
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("https://music.yandex.ru");
            if url.starts_with("https://") {
                win_util::open_in_browser(url)?;
            }
            Ok(json!({ "ok": true }))
        }

        "get_home" => {
            let home = ym.get_home().await?;
            to_json(home)
        }

        "start_wave" => {
            let station = payload
                .get("station")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let title = payload
                .get("title")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            engine.start_wave_station(station, title).await?;
            Ok(json!({ "ok": true }))
        }

        "set_wave_diversity" => {
            let diversity = payload
                .get("diversity")
                .and_then(|v| v.as_str())
                .unwrap_or("default");
            let saved = engine.set_wave_settings(Some(diversity), None, None).await?;
            {
                let mut c = lock_cfg(cfg);
                c.wave_diversity = saved.diversity.clone();
            }
            persist_cfg_async(cfg);
            Ok(json!({
                "diversity": saved.diversity,
                "mood_energy": saved.mood_energy,
                "language": saved.language
            }))
        }

        "set_wave_settings" => {
            let diversity = payload.get("diversity").and_then(|v| v.as_str());
            let mood = payload.get("mood_energy").and_then(|v| v.as_str());
            let language = payload.get("language").and_then(|v| v.as_str());
            let saved = engine.set_wave_settings(diversity, mood, language).await?;
            {
                let mut c = lock_cfg(cfg);
                c.wave_diversity = saved.diversity.clone();
                c.wave_mood = saved.mood_energy.clone();
                c.wave_language = saved.language.clone();
            }
            persist_cfg_async(cfg);
            to_json(saved)
        }

        "get_liked_artists" => {
            let artists = ym.get_liked_artists().await?;
            to_json(artists)
        }

        "get_liked_albums" => {
            let albums = ym.get_liked_albums().await?;
            to_json(albums)
        }

        "toggle_album_like" => {
            let album_id = payload
                .get("album_id")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing album_id".to_string())?;
            let like = payload
                .get("like")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let now_liked = ym.toggle_album_like(album_id, like).await?;
            Ok(json!({ "album_id": album_id, "liked": now_liked }))
        }

        "get_own_playlists" => {
            let pls = ym.get_own_playlists().await?;
            to_json(pls)
        }

        "create_playlist" => {
            let title = payload
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let created = ym.create_playlist(title).await?;
            to_json(created)
        }

        "delete_playlist" => {
            let kind = payload
                .get("kind")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing playlist kind".to_string())?;
            ym.delete_playlist(kind).await?;
            Ok(json!({ "ok": true }))
        }

        "add_track_to_playlist" => {
            let kind = payload
                .get("kind")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing playlist kind".to_string())?;
            let track_id = payload
                .get("track_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing track_id".to_string())?;
            let album_id = payload.get("album_id").and_then(|v| v.as_u64());
            ym.add_track_to_playlist(kind, track_id, album_id).await?;
            Ok(json!({ "ok": true }))
        }

        "remove_track_from_playlist" => {
            let kind = payload
                .get("kind")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing playlist kind".to_string())?;
            let index = payload
                .get("index")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing track index".to_string())? as usize;
            let track_id = payload
                .get("track_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing track_id".to_string())?;
            let album_id = payload.get("album_id").and_then(|v| v.as_u64());
            ym.remove_track_from_playlist(kind, index, track_id, album_id)
                .await?;
            Ok(json!({ "ok": true }))
        }

        "get_likes" => {
            let page = payload.get("page").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let res = ym.get_likes(page).await?;
            to_json(res)
        }

        "get_dislikes" => {
            let page = payload.get("page").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let res = ym.get_dislikes(page).await?;
            to_json(res)
        }

        "get_history" => {
            let tracks = ym.get_history().await?;
            to_json(tracks)
        }

        "get_user_playlists" => {
            let playlists = ym.get_user_playlists().await?;
            to_json(playlists)
        }

        "get_playlist_detail" => {
            let owner_uid = payload
                .get("owner_uid")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing owner_uid".to_string())?;
            let kind = payload
                .get("kind")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing playlist kind".to_string())?;
            let detail = ym.get_playlist_detail(owner_uid, kind).await?;
            to_json(detail)
        }

        "get_album_detail" => {
            let album_id = payload
                .get("album_id")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing album_id".to_string())?;
            let detail = ym.get_album_detail(album_id).await?;
            to_json(detail)
        }

        "get_track_detail" => {
            let track_id = payload
                .get("track_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing track_id".to_string())?;
            let detail = ym.get_track_detail(track_id).await?;
            to_json(detail)
        }

        "get_track_lyrics" => {
            let track_id = payload
                .get("track_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing track_id".to_string())?;
            let lyrics = ym.get_track_lyrics(track_id, true, true).await;
            to_json(lyrics)
        }

        "set_window_fullscreen" => {
            let fs = payload
                .get("fullscreen")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let _ = proxy.send_event(AppEvent::SetWindowFullscreen(fs));
            Ok(json!({ "fullscreen": fs }))
        }

        "get_artist_profile" => {
            let artist_id = payload
                .get("artist_id")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing artist_id".to_string())?;
            let profile = ym.get_artist_profile(artist_id).await?;
            to_json(profile)
        }

        "get_artist_tracks" => {
            let artist_id = payload
                .get("artist_id")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing artist_id".to_string())?;
            let page = payload.get("page").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let res = ym.get_artist_tracks(artist_id, page).await?;
            to_json(res)
        }

        "get_artist_albums" => {
            let artist_id = payload
                .get("artist_id")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing artist_id".to_string())?;
            let page = payload.get("page").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let res = ym.get_artist_albums(artist_id, page).await?;
            to_json(res)
        }

        "toggle_like" => {
            let track_id = payload
                .get("track_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing track_id".to_string())?;
            let album_id = payload.get("album_id").and_then(|v| v.as_u64());
            let like = payload
                .get("like")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let now_liked = ym.toggle_like(track_id, album_id, like).await?;
            engine.update_track_liked_in_queue(track_id, now_liked);
            Ok(json!({
                "track_id": track_id,
                "liked": now_liked,
                "disliked_cleared": now_liked
            }))
        }

        "toggle_dislike" => {
            let track_id = payload
                .get("track_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing track_id".to_string())?;
            let album_id = payload.get("album_id").and_then(|v| v.as_u64());
            let dislike = payload
                .get("dislike")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let now_disliked = ym.toggle_dislike(track_id, album_id, dislike).await?;
            engine
                .update_track_disliked_in_queue(track_id, now_disliked)
                .await;
            Ok(json!({
                "track_id": track_id,
                "disliked": now_disliked,
                "liked_cleared": now_disliked
            }))
        }

        "toggle_artist_like" => {
            let artist_id = payload
                .get("artist_id")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing artist_id".to_string())?;
            let like = payload
                .get("like")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let now_liked = ym.toggle_artist_like(artist_id, like).await?;
            Ok(json!({ "artist_id": artist_id, "liked": now_liked }))
        }

        "search" => {
            let query = payload
                .get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let (tracks, artists, albums, playlists) = ym.search_all(query).await?;
            Ok(json!({
                "tracks": tracks,
                "artists": artists,
                "albums": albums,
                "playlists": playlists
            }))
        }

        "search_tracks_page" => {
            let query = payload
                .get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let page = payload.get("page").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
            let res = ym.search_tracks_page(query, page).await?;
            to_json(res)
        }

        "play_queue" => {
            let tracks: Vec<Track> = serde_json::from_value(
                payload.get("tracks").cloned().unwrap_or(Value::Array(vec![])),
            )
            .map_err(|e| format!("Invalid track queue: {e}"))?;
            let index = payload
                .get("index")
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as usize;
            engine.play_queue(tracks, index).await;
            Ok(json!({ "ok": true }))
        }

        "play_index" => {
            let index = payload
                .get("index")
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as usize;
            engine.play_index(index).await;
            Ok(json!({ "ok": true }))
        }

        "add_to_queue" => {
            let track: Track = serde_json::from_value(payload)
                .map_err(|e| format!("Invalid track payload: {e}"))?;
            let title = track.title.clone();
            engine.add_to_queue(track);
            let lang = lock_cfg(cfg).language.clone();
            let msg = if lang == "en" {
                format!("Added to queue: {title}")
            } else {
                format!("Добавлено в очередь: {title}")
            };
            push_event(proxy, "toast", &json!({ "kind": "info", "message": msg }));
            Ok(json!({ "ok": true }))
        }

        "play_next" => {
            let track: Track = serde_json::from_value(payload)
                .map_err(|e| format!("Invalid track payload: {e}"))?;
            let title = track.title.clone();
            engine.play_next(track).await;
            let lang = lock_cfg(cfg).language.clone();
            let msg = if lang == "en" {
                format!("Playing next: {title}")
            } else {
                format!("Будет играть следующим: {title}")
            };
            push_event(proxy, "toast", &json!({ "kind": "info", "message": msg }));
            Ok(json!({ "ok": true }))
        }

        "remove_from_queue" => {
            let index = payload
                .get("index")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing queue index".to_string())? as usize;
            engine.remove_from_queue(index).await;
            Ok(json!({ "ok": true }))
        }

        "move_queue_item" => {
            let from = payload
                .get("from")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing from index".to_string())? as usize;
            let to = payload
                .get("to")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "Missing to index".to_string())? as usize;
            engine.move_queue_item(from, to);
            Ok(json!({ "ok": true }))
        }

        "clear_queue" => {
            engine.clear_queue();
            Ok(json!({ "ok": true }))
        }

        "toggle_play" => {
            engine.toggle_play_pause();
            Ok(json!({ "ok": true }))
        }

        "next" => {
            engine.next_track().await;
            Ok(json!({ "ok": true }))
        }

        "prev" => {
            engine.prev_track().await;
            Ok(json!({ "ok": true }))
        }

        "seek" => {
            let secs = payload
                .get("secs")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            engine.seek(secs).await;
            Ok(json!({ "ok": true }))
        }

        "set_volume" => {
            let volume = payload
                .get("volume")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.8) as f32;
            let (vol, _) = engine.set_volume(volume);
            lock_cfg(cfg).volume = vol;
            persist_cfg_async(cfg);
            Ok(json!({ "volume": vol }))
        }

        "toggle_mute" => {
            engine.toggle_mute();
            Ok(json!({ "ok": true }))
        }

        "toggle_shuffle" => {
            let val = engine.toggle_shuffle();
            lock_cfg(cfg).shuffle = val;
            persist_cfg_async(cfg);
            Ok(json!({ "shuffle": val }))
        }

        "cycle_repeat" => {
            let mode = engine.cycle_repeat();
            lock_cfg(cfg).repeat_mode = mode.as_str().to_string();
            persist_cfg_async(cfg);
            Ok(json!({ "repeat_mode": mode }))
        }

        _ => Err(format!("Unknown command: {cmd}")),
    }
}
