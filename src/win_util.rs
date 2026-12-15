use tao::window::{Icon, Window};

#[cfg(target_os = "windows")]
pub fn apply_window_theme(window: &Window, is_dark: bool) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_CAPTION_COLOR: u32 = 35;

    let hwnd = window.hwnd() as windows_sys::Win32::Foundation::HWND;
    let enabled: i32 = if is_dark { 1 } else { 0 };
    let caption_bgr: u32 = if is_dark {
        0x000D0C0C // RGB(12, 12, 13)
    } else {
        0x00F9F7F7 // RGB(247, 247, 249)
    };

    // SAFETY: `hwnd` is a valid Win32 window handle owned by `window` for the duration of
    // this call, and both pointers reference properly aligned stack values with exact sizes.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &enabled as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            &caption_bgr as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_window_theme(_window: &Window, _is_dark: bool) {}

pub fn apply_dark_titlebar(window: &Window) {
    apply_window_theme(window, true);
}

#[cfg(target_os = "windows")]
pub fn open_in_browser(url: &str) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let op: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
    let target: Vec<u16> = OsStr::new(url).encode_wide().chain(Some(0)).collect();

    // SAFETY: `op` and `target` are valid NUL-terminated UTF-16 buffers that outlive
    // the synchronous `ShellExecuteW` call; all optional parameters are NULL.
    let res = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if (res as isize) <= 32 {
        Err("Failed to open URL in browser".into())
    } else {
        Ok(())
    }
}

#[cfg(not(target_os = "windows"))]
pub fn open_in_browser(_url: &str) -> Result<(), String> {
    Err("Unsupported OS".into())
}

/// Generate a crisp minimalist 64x64 RGBA icon for Onda (dark squircle + warm amber wave bars).
pub fn generate_app_icon_rgba() -> (Vec<u8>, u32, u32) {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];

    let bars: &[(i32, i32, i32)] = &[
        (16, 26, 38),
        (22, 20, 44),
        (28, 15, 49),
        (34, 18, 46),
        (40, 23, 41),
        (46, 27, 37),
    ];

    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let fx = x as f32 - 31.5;
            let fy = y as f32 - 31.5;

            let bx = fx.abs() - 18.0;
            let by = fy.abs() - 18.0;
            let dist = (bx.max(0.0).hypot(by.max(0.0))) + bx.max(by).min(0.0) - 11.0;

            if dist <= 0.5 {
                let alpha = ((0.5 - dist).clamp(0.0, 1.0) * 255.0) as u8;
                let mut r = 20u8;
                let mut g = 20u8;
                let mut b = 22u8;

                if dist > -1.3 {
                    r = 46;
                    g = 46;
                    b = 52;
                }

                let ix = x as i32;
                let iy = y as i32;
                for &(bx_center, y_top, y_bot) in bars {
                    if (ix - bx_center).abs() <= 1 && iy >= y_top && iy <= y_bot {
                        r = 255;
                        g = 204;
                        b = 0; // Warm Yandex Amber Gold (#FFCC00)
                        break;
                    }
                }

                rgba[idx] = r;
                rgba[idx + 1] = g;
                rgba[idx + 2] = b;
                rgba[idx + 3] = alpha;
            }
        }
    }

    (rgba, size as u32, size as u32)
}

pub fn generate_app_icon() -> Option<Icon> {
    let (rgba, w, h) = generate_app_icon_rgba();
    Icon::from_rgba(rgba, w, h).ok()
}
