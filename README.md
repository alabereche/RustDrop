# RustDrop (رست دروب) — v1.4.0 (Windows & Android)

تطبيق **أندرويد** و **ويندوز (Tauri 2)** خفيف وسريع لتحميل الفيديوهات والصوتيات من YouTube و Facebook و TikTok و Instagram و X/Twitter والروابط المباشرة، **ومحرك BitTorrent نقي بلغة Rust (`librqbit 8.1.1`)** مع معاينة واختيار الملفات قبل البدء ورفع خفيف ذكي تلقائي، بالإضافة إلى **محوّل صيغ دائري ذكي فوري (Smart Radial Wheel)** ومثبّت **FFmpeg سريع بـ 8 اتصالات متوازية عبر GitHub CDN**، بواجهة عربية **RTL** بتصميم **Apple Liquid Glass + Neumorphism**.

## التحميل المباشر (v1.4.0)
- **Windows x64 v1.4.0 (مثبّت NSIS — Tauri 2):** [`releases/RustDrop-v1.4.0-windows-x64-setup.exe`](releases/RustDrop-v1.4.0-windows-x64-setup.exe) (~5.8 MB)
- **Windows x64 v1.4.0 (نسخة محمولة Portable ZIP):** [`releases/RustDrop-v1.4.0-windows-x64-portable.zip`](releases/RustDrop-v1.4.0-windows-x64-portable.zip) (~7.6 MB — تشمل `RustDrop.exe` + `WebView2Loader.dll`)
- **Android arm64-v8a v1.4.0 (APK موقّع):** [`releases/RustDrop-v1.4.0-arm64-v8a.apk`](releases/RustDrop-v1.4.0-arm64-v8a.apk) (~10.3 MB)

## المميزات الأساسية
- **محرك Rust نقي مشترك (`rust-core`):** يُشغّل نسختي Android و Windows بنفس المنطق.
- **دعم BitTorrent الاحترافي الآمن (v1.4.0):** روابط `magnet:` وملفات `.torrent` (بحد أمان 16 MB)، معاينة واختيار الملفات قبل البدء وتعديلها لاحقاً، إيقاف مؤقت / استئناف / **بدء إجباري (Force Start)**، حفظ الحالة والاستكمال التلقائي (`fastresume`)، **وضع الرفع الذكي الخفيف** افتراضياً (`20 KB/s` + إيقاف الرفع تلقائياً عند `100%`)، حماية ضد path traversal، وبدون أي خادم HTTP مفتوح.
- **بروتوكول InnerTube محدّث (2026) مع نظام ضد التوقف السحابي:** تدوير تلقائي بين عدة عملاء (`VISIONOS` → `IOS_PRODUCER` → `IOS` → `ANDROID` → `WEB_EMBEDDED_PLAYER` → `ANDROID_VR`) مع تحديث `clients.json` عن بُعد من GitHub.
- **صيغ صوت حقيقية بدون FFmpeg:** ترميز `MP3` (320 / 192 / 128 kbps) عبر LAME مع وسوم **ID3v2.3 العربية** وصورة الغلاف `APIC`، بالإضافة إلى `OGG Opus` (بدون فقد جودة)، `M4A`، و `WAV`.
- **أدوات إضافية:** حفظ الغلاف HD، تحميل الترجمة (`SRT` / `VTT` / `TXT`)، قص مقطع (`FFmpeg` على الويندوز أو مدمج)، قوائم التشغيل، مشغّل صوت مصغّر، ورصد ذكي للحافظة.
- **تحميل سريع متعدد الاتصالات:** تقسيم الملف إلى أجزاء `Range` (2 MB) مع عدد اتصالات قابل للتعديل (1–8)، إيقاف مؤقت واستئناف حقيقي، واحتياطي HLS (`.m3u8`).
- **دمج الصوت والفيديو:** على Android عبر **MediaMuxer** المدمج، وعلى Windows عبر **FFmpeg** تلقائياً إذا كان مثبتاً (أو حفظ منفصل مع تنبيه واضح).

## البناء من المصدر
### Android
```bash
./build_release.sh
```
### Windows (Tauri 2)
```bash
cd desktop
npm install
npx tauri build --target x86_64-pc-windows-gnu --bundles nsis
```
