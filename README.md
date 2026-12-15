<div align="center">

<img src="assets/onda-logo.svg" alt="Onda Logo" width="92" height="92" />

# Onda

**A fast, minimalist native Yandex Music desktop player written in Rust.**

[![Release](https://img.shields.io/github/v/release/roy4lity/onda?style=flat-square&color=FFCC00&labelColor=18181B&label=Onda)](https://github.com/roy4lity/onda/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-18181B?style=flat-square&labelColor=18181B&color=3B82F6)](https://github.com/roy4lity/onda/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-2021-orange?style=flat-square&labelColor=18181B)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-22C55E?style=flat-square&labelColor=18181B)](LICENSE)

*Native Rust DSP audio engine (`symphonia` + `rodio`), full My Wave controls, 5-band real-time equalizer, equal-power crossfade, synchronized LRC lyrics, Windows SMTC media keys, system tray, and Discord Rich Presence — zero Electron bloat.*

[Download Windows Installer (x64)](https://github.com/roy4lity/onda/releases/latest) · [Features](#-features) · [Keyboard Shortcuts](#-keyboard-shortcuts) · [Build from Source](#-build-from-source)

</div>

---

## ✨ Features

### 🎵 Native Audio Engine & DSP
- **Pure Rust Audio Decoding** — plays MP3, AAC, and FLAC streams (up to 320 kbps with Yandex Plus) directly via `symphonia` and `rodio`, completely independent of the browser audio stack.
- **Next-Track Preloading & Crossfade** — 3-slot LRU decoded PCM cache with background next-track preloading for instant gapless transitions and smooth equal-power crossfade (`0–6 s`).
- **5-Band Real-Time DSP Equalizer** — lock-free biquad peaking filters (`60 Hz`, `230 Hz`, `910 Hz`, `3.6 kHz`, `14 kHz`, ±12 dB) with 6 built-in presets (*Flat*, *Bass Boost*, *Vocal*, *Electronic*, *Rock*, *Late Night*).
- **Live Audio Device Switching** — hot-swap between headphones, speakers, or external DACs without restarting playback or losing your track position.
- **Loudness Normalization** — automatic per-track RMS volume leveling with peak clipping protection.
- **Sleep Timer** — stop playback after `15 / 30 / 45 / 60 min` or at the end of the current track, complete with a smooth 8-second fade-out.

### 🌊 My Wave & Library
- **Full My Wave (My Vibe)** — endless adaptive radio with **Diversity** (*Favorite*, *Popular*, *Discover*, *Default*), **Mood** (*Energetic*, *Happy*, *Calm*, *Sad*), and **Language** (*Russian*, *Foreign*, *Instrumental*) tuning.
- **Contextual Waves** — launch a tailored Wave station from any track, album, or artist, with one-click return to My Wave.
- **Smart Autoplay** — automatically queues similar recommendations when your playback queue reaches the end.
- **Live Two-Way Yandex Music Sync** — likes, dislikes, favorite artists, saved albums, playlist creation/editing/deletion, listening history, and cloud queues stay synced with your account.
- **Dislikes Management** — dedicated Disliked Tracks library view with one-click undo and automatic filtering inside My Wave.
- **Queue Superpowers** — *Play Next*, *Add to Queue*, remove items, **Drag & Drop** reordering, local search/sort toolbar for libraries, and automatic playback session save/restore across restarts.

### 🖥️ Interface & Windows Integrations
- **Fullscreen Player & Synced Lyrics (LRC)** — immersive cover view with volume and seek controls, real-time karaoke line highlighting, and click-to-seek lyrics.
- **Always-on-Top Mini Player (`Ctrl+M`)** — compact floating widget for multitasking and gaming.
- **Dark & Light Themes + Custom Accents** — instant theme toggle, accent color picker, reduced-motion toggle, and full **English / Russian** UI localization.
- **Windows SMTC & Hardware Media Keys** — native support for keyboard media keys (Play/Pause/Next/Prev), Windows media overlay, and lock-screen controls.
- **System Tray Integration** — optional minimize-to-tray on close with quick actions (*Play/Pause*, *Next Track*, *Like*, *Quit*).
- **Discord Rich Presence** — displays the active track, album cover, live listening progress bar (`Listening`), and Yandex Music link (supports a custom Discord Client ID).

---

## 📦 Installation (Windows 10 / 11 x64)

1. Go to **[Releases](https://github.com/roy4lity/onda/releases/latest)** and download **`Onda-Setup-0.1.0-x64.exe`**.
2. Run the installer — **no administrator privileges required** (installs cleanly to `%LOCALAPPDATA%\Programs\Onda`).
3. Launch **Onda**, click **Sign in with Yandex**, and authenticate via the official Yandex ID window (`oauth.yandex.ru`).

> **Requirements:** Windows 10/11 (64-bit) and Microsoft Edge WebView2 Runtime (preinstalled on Windows 11 and most Windows 10 systems).

---

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Space` | Play / Pause |
| `←` / `→` | Seek backward / forward (configurable step: 2–30 s) |
| `Shift + ←` / `Shift + →` | Previous / Next track |
| `↑` / `↓` | Volume up / down |
| `M` | Toggle mute |
| `F` | Toggle fullscreen player |
| `L` | Open / Toggle synced lyrics |
| `F11` | Toggle native window fullscreen |
| `Ctrl + M` | Toggle always-on-top Mini Player |
| `Ctrl + K` or `/` | Focus search bar |
| `Esc` | Close modal, popover, fullscreen overlay, or queue drawer |

---

## 🏗️ Architecture

```text
onda/
├── src/
│   ├── main.rs          # tao window + WebView2 (wry), IPC router, tray & SMTC wiring
│   ├── audio.rs         # Audio engine: symphonia, rodio, biquad EQ, crossfade, LRU cache
│   ├── yandex.rs        # Async Yandex Music API client, download/lyrics signing, Wave
│   ├── integrations.rs  # Windows SMTC (souvlaki), system tray, Discord Rich Presence
│   ├── config.rs        # Atomic settings and playback session persistence
│   ├── models.rs        # Domain models for tracks, albums, artists, playlists, lyrics
│   └── win_util.rs      # Windows DWM titlebar theming, browser launcher, app icon
├── ui/
│   ├── index.html       # Embedded UI markup (compiled into the binary)
│   ├── styles.css       # Dark/light themes, animations, mini-player, responsive layout
│   └── app.js           # Frontend controller, state sync, LRC lyrics, EN/RU i18n
├── installer/
│   ├── onda.iss         # Inno Setup 6 installer script (EN/RU, per-user install)
│   ├── onda.ico         # Multi-resolution application icon (16–256 px)
│   └── build-installer.ps1
└── assets/
    └── onda-logo.svg
```

---

## 🛠️ Build from Source

### Prerequisites
- [Rust](https://rustup.rs/) (`stable` toolchain, `x86_64-pc-windows-msvc`)
- Visual Studio Build Tools (C++ build tools workload)
- *(Optional, for building the installer)* [Inno Setup 6](https://jrsoftware.org/isinfo.php)

### Build & Run

```powershell
git clone https://github.com/roy4lity/onda.git
cd onda
cargo build --release
.\target\release\onda.exe
```

Or use the quick-launch script:

```powershell
.\run.ps1
```

### Build the Windows Installer (`Onda-Setup-0.1.0-x64.exe`)

```powershell
.\installer\build-installer.ps1
```

The compiled installer will be created at `installer\output\Onda-Setup-0.1.0-x64.exe`.

### Run Tests

```powershell
cargo test -- --nocapture
```

---

## 🔒 Privacy & Security

- **Zero Telemetry or Third-Party Backends**: Onda communicates strictly with official Yandex Music endpoints (`api.music.yandex.net`, `oauth.yandex.ru`) and—only when enabled—your local Discord desktop client via IPC.
- **Local-Only Session Storage**: your OAuth token, settings, and local listening history stay exclusively on your machine inside `%LOCALAPPDATA%\onda-ym\`.
- **Clean Sign-Out**: signing out immediately clears your saved token and local session data.

---

## 📄 Disclaimer & License

Onda is an **unofficial**, independent open-source project and is not affiliated with, endorsed by, or connected to Yandex or Yandex Music. All trademarks and audio content belong to their respective owners.

Licensed under the **[MIT License](LICENSE)**.
