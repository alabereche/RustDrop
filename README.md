# RustDrop

Desktop (Windows, Tauri 2) and Android client for downloading video, audio, and BitTorrent transfers, built on a shared Rust engine (`rust-core`).

Supports YouTube, Facebook, TikTok, Instagram, X/Twitter, direct HTTP(S)/HLS URLs, `magnet:` links, and `.torrent` files. Includes in-app audio encoding, image/PDF conversion and compression, a radial right-click converter on Windows, and a bilingual Arabic (`RTL`) / English (`LTR`) interface.

## Downloads

| Platform | Version | Artifact | Size |
| --- | --- | --- | --- |
| Windows x64 (NSIS installer) | `1.5.5` | [RustDrop-v1.5.5-windows-x64-setup.exe](releases/RustDrop-v1.5.5-windows-x64-setup.exe) | 5.88 MiB (6,165,144 bytes) |
| Windows x64 (portable archive) | `1.5.5` | [RustDrop-v1.5.5-windows-x64-portable.zip](releases/RustDrop-v1.5.5-windows-x64-portable.zip) | 7.73 MiB (8,105,438 bytes) |
| Android `arm64-v8a` (signed APK v2) | `1.5.1` | [RustDrop-v1.5.1-arm64-v8a.apk](releases/RustDrop-v1.5.1-arm64-v8a.apk) | 12.32 MiB (12,919,338 bytes) |

The portable ZIP bundles `RustDrop.exe` and `WebView2Loader.dll`. Update metadata lives in [`version.json`](version.json).

## Architecture

- **`rust-core/`** (`rustdrop_core` `1.5.0`): shared Rust library (`cdylib` + `rlib`) handling URL extraction, multi-connection downloads, HLS parsing, BitTorrent (`librqbit 8.1.1`), audio transcoding (`symphonia` + `mp3lame-encoder`), image conversion (`image`), captions, diagnostics, and HTTPS update checks.
- **`desktop/`**: Tauri 2 Windows app with a plain HTML/CSS/JS frontend (`desktop/ui/`), system FFmpeg installer, Windows context-menu radial wheel (`--convert`), floating drop target window, single-instance handling, and `HKCU` protocol/file associations.
- **`app/`**: Kotlin/Jetpack Compose Android app calling `rust-core` over JNI (31 exported symbols, 16 KB page aligned) with a foreground torrent service and `MediaMuxer` video/audio muxing.

## Capabilities

### Media extraction and downloading
- Multi-client YouTube InnerTube rotation (`VISIONOS`, `IOS_PRODUCER`, `IOS`, `ANDROID`, `WEB_EMBEDDED_PLAYER`, `ANDROID_VR`) backed by a remotely updatable [`clients.json`](clients.json) so broken clients can be swapped without reinstalling.
- Extractors for Facebook, Instagram, TikTok, X/Twitter, and direct links, plus playlist listing, HD thumbnail saving, and subtitle export (`SRT`, `VTT`, `TXT`).
- Range-based parallel downloader (2 MB chunks, 1–8 configurable connections) with pause/resume and an HLS (`.m3u8`) fallback.
- Video and audio muxing uses Android `MediaMuxer` on mobile and FFmpeg on Windows when installed (otherwise streams are saved separately with a warning).

### Audio output (no FFmpeg required)
- `MP3` encoding (320 / 192 / 128 kbps) via LAME with UTF-16 ID3v2.3 tags (supports Arabic metadata) and embedded `APIC` cover art.
- Stream-copy / lossless container options for `OGG Opus`, `M4A`, and `WAV`.

### BitTorrent
- Pure Rust `librqbit 8.1.1` engine with `magnet:` URI validation, `.torrent` file parsing (16 MB safety cap), and deduplicated public tracker injection.
- File selection with search and extension filtering, force start, pause all, live speed sparklines, and safe path containment checks when opening completed files.
- Instant upload/download rate limit updates without restarting the session, plus clean persistence of `fastresume` and `dht.json`.
- Android adds `TorrentForegroundService` with a pause-all notification action and automatic Wi-Fi-only pause/resume.

### Conversion, compression, and desktop tools
- Pure Rust image and PDF conversion (`JPG`, `PNG`, `WEBP`, `PDF`) and batch processing on both platforms.
- Compression presets: `balanced` (1920 px), `compact` (1280 px), and `whatsapp` (1080 px) for images, plus H.264 `CRF 28` video compression on Windows when FFmpeg is installed.
- Optional Windows radial wheel (`--convert`) invoked from File Explorer right-click, displaying target formats appropriate to the selected file.
- Optional floating Drop Bubble window on Windows accepting URLs, `magnet:` links, `.torrent` files, and local media.
- Optional on-demand FFmpeg installer on Windows using 8 parallel connections over GitHub CDN.
- Windows default handler registration under `HKCU` for `magnet:` URIs and `.torrent` files, paired with single-instance routing so clicked links open in the running window.

### Interface and diagnostics
- English (`LTR`) and Arabic (`RTL`) switching across views, badges, and status messages.
- Grouped settings panel (`General`, `Torrent`, `System & Tools`, `Advanced`), dark and light themes, centered non-fullscreen launch (`1220×780`), an embedded mini audio player, and a live analog clock in the desktop sidebar.
- In-app ring-buffered diagnostic log (50 entries) that redacts cookies and `Bearer` / `SID` tokens before display or copy.
- HTTPS-only update checks against `version.json`.

## Build from source

### Prerequisites
- Rust toolchain (`rustup`, stable)
- Node.js 20+ (for `desktop/`)
- Android NDK + SDK (`compileSdk = 35`) for Android builds
- MinGW-w64 (`x86_64-w64-mingw32-gcc`) + NSIS (`makensis`) if cross-compiling Windows from Linux

### Shared core tests
```bash
cargo test --manifest-path rust-core/Cargo.toml
```

### Android release APK
Builds `rust-core` for `arm64-v8a` with 16 KB page alignment and packages the signed release APK (requires local `keystore.properties`):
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
- The published Windows binaries are cross-compiled on Linux (`x86_64-pc-windows-gnu`) and are not Authenticode-signed, so SmartScreen may show an unknown publisher prompt on first launch.
- Only Windows x64 and Android `arm64-v8a` binaries are built and published here.
- Extraction reliability for third-party sites depends on upstream API and markup changes; `clients.json` mitigates YouTube client breakage but other platforms may require extractor updates.
