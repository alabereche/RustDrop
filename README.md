# RustDrop

Windows (Tauri 2) and Android client for downloading video, audio, and BitTorrent transfers, built around a shared Rust core (`rust-core`).

It handles YouTube, Facebook, TikTok, Instagram, X/Twitter, direct HTTP(S)/HLS URLs, `magnet:` links, and `.torrent` files. It also includes local audio encoding, image and PDF conversion, a Windows right-click radial converter, and a clean English (`LTR`) / Arabic (`RTL`) interface. English is the default on first launch.

![RustDrop home screen in dark mode](docs/screenshots/home-dark.png)

## Downloads

Latest release: [**v1.5.6 (First Stable Release)**](https://github.com/alabereche/RustDrop/releases/tag/v1.5.6)

| Platform | Version | Artifact | Size |
| --- | --- | --- | --- |
| Windows x64 (NSIS installer) | `1.5.6` | [RustDrop-v1.5.6-windows-x64-setup.exe](releases/RustDrop-v1.5.6-windows-x64-setup.exe) | 5.88 MiB (6,165,556 bytes) |
| Windows x64 (portable ZIP) | `1.5.6` | [RustDrop-v1.5.6-windows-x64-portable.zip](releases/RustDrop-v1.5.6-windows-x64-portable.zip) | 7.73 MiB (8,106,131 bytes) |
| Android `arm64-v8a` (signed APK v2) | `1.5.1` | [RustDrop-v1.5.1-arm64-v8a.apk](releases/RustDrop-v1.5.1-arm64-v8a.apk) | 12.32 MiB (12,919,338 bytes) |

The portable archive contains `RustDrop.exe` and `WebView2Loader.dll`. Update metadata is read from [`version.json`](version.json).

## Screenshots

| Light Mode | Downloads & Mini Player |
| :---: | :---: |
| ![RustDrop light mode](docs/screenshots/home-light.png) | ![Downloads and mini audio player](docs/screenshots/downloads-player.png) |

| Smart Radial Converter | Settings |
| :---: | :---: |
| ![Smart radial format wheel](docs/screenshots/converter-wheel.png) | ![Settings panel](docs/screenshots/settings.png) |

| Arabic (RTL) |
| :---: |
| ![RustDrop in Arabic RTL mode](docs/screenshots/home-arabic-rtl.png) |

## Architecture

- **`rust-core/`** (`rustdrop_core`): shared Rust library (`cdylib` and `rlib`) containing URL extraction, multi-connection HTTP downloading, HLS parsing, BitTorrent (`librqbit 8.1.1`), audio transcoding (`symphonia` and `mp3lame-encoder`), image and PDF conversion (`image`), subtitle formatting, redacted diagnostics, and HTTPS update checks.
- **`desktop/`**: Tauri 2 Windows app with a plain HTML/CSS/JS frontend (`desktop/ui/`), optional FFmpeg installer, Explorer context-menu radial wheel (`--convert`), floating drop target window, single-instance routing, and `HKCU` handlers for `magnet:` and `.torrent`.
- **`app/`**: Kotlin / Jetpack Compose Android app linked to `rust-core` via JNI (31 exported functions, 16 KB page aligned) with a foreground torrent service and `MediaMuxer` muxing.

## What it does

### Video and audio downloads
- Rotates across YouTube InnerTube clients (`VISIONOS`, `IOS_PRODUCER`, `IOS`, `ANDROID`, `WEB_EMBEDDED_PLAYER`, `ANDROID_VR`) using [`clients.json`](clients.json), which can be updated remotely from GitHub without reinstalling.
- Extractors for Facebook, Instagram, TikTok, X/Twitter, and direct URLs, plus playlists, HD cover art saving, and subtitles (`SRT`, `VTT`, `TXT`).
- Parallel range downloader (2 MB chunks, 1–8 configurable connections) with pause/resume and HLS (`.m3u8`) fallback.
- Stream muxing uses `MediaMuxer` on Android and FFmpeg on Windows when installed (otherwise streams are saved separately with a note).

### Audio encoding (no FFmpeg needed)
- `MP3` encoding (320 / 192 / 128 kbps) via LAME with UTF-16 ID3v2.3 tags (supports Arabic and Latin metadata) and embedded `APIC` cover art.
- Container/copy output for `OGG Opus`, `M4A`, and `WAV`.

### BitTorrent
- Pure Rust `librqbit 8.1.1` engine with `magnet:` validation, `.torrent` parsing (16 MB cap), and deduplicated public tracker injection.
- File picker with search and extension filters, force start, pause all, speed sparklines, and path containment checks when opening completed files.
- Live upload/download rate limit updates without restarting the session, plus `fastresume` and `dht.json` persistence.
- Android adds `TorrentForegroundService` with notification controls and optional Wi-Fi-only pause/resume.

### Conversion and desktop tools
- Pure Rust image and PDF conversion (`JPG`, `PNG`, `WEBP`, `PDF`) and batch runs on both platforms.
- Compression presets: `balanced` (1920 px), `compact` (1280 px), and `whatsapp` (1080 px) for images, plus H.264 `CRF 28` video compression on Windows with FFmpeg.
- Optional Windows File Explorer context-menu entry opening the radial wheel (`--convert`) at the cursor.
- Optional floating Drop Bubble accepting URLs, `magnet:` links, `.torrent` files, and local media.
- Optional FFmpeg installer on Windows using 8 parallel connections via GitHub CDN.
- Redacted in-app diagnostic log (50 entries) that strips cookies and `Bearer` / `SID` tokens.

### Interface
- English (`LTR`) by default, with full Arabic (`RTL`) switching across views, modals, tooltips, and status messages.
- Dark and light themes following the OS or locked manually, fluid layout from `940×640` up to wide monitors, hidden scrollbars with smooth scrolling, centered non-fullscreen launch (`1220×780`), embedded mini audio player, and a live analog clock in the sidebar.

## Build from source

### Requirements
- Rust toolchain (`rustup`, stable)
- Node.js 20+ (for `desktop/`)
- Android SDK (`compileSdk = 35`) and NDK for Android builds
- MinGW-w64 (`x86_64-w64-mingw32-gcc`) and NSIS (`makensis`) if cross-compiling Windows on Linux

### Core unit tests
```bash
cargo test --manifest-path rust-core/Cargo.toml
```

### Android release APK
Builds `rust-core` for `arm64-v8a` with 16 KB page alignment and packages the signed APK (expects a local `keystore.properties`):
```bash
./build_release.sh
```

### Windows (Tauri 2)
```bash
cd desktop
npm install
npx tauri build --target x86_64-pc-windows-gnu --bundles nsis
```

## Notes
- Published Windows builds are cross-compiled on Linux (`x86_64-pc-windows-gnu`) and are not Authenticode-signed, so SmartScreen may display an unknown publisher prompt on first run.
- Only Windows x64 and Android `arm64-v8a` binaries are published.
- Third-party site extractors depend on upstream markup and APIs; `clients.json` mitigates YouTube client changes, though other sites may occasionally need extractor fixes.

## License

Released under the [MIT License](LICENSE). Copyright (c) 2026 Alaeddine bereche.
