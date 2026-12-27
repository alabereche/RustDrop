# RustDrop (رست دروب) — v1.5.4 (Windows) & v1.5.1 (Android)

تطبيق **أندرويد** و **ويندوز (Tauri 2)** خفيف وسريع لتحميل الفيديوهات والصوتيات من YouTube و Facebook و TikTok و Instagram و X/Twitter والروابط المباشرة، **ومحرك BitTorrent احترافي نقي بلغة Rust (`librqbit 8.1.1`)** مع تسريع Trackers وتحديث حدود السرعة فوراً ودعم **روابط Magnet وملفات `.torrent` الافتراضية مع Single-Instance**، بالإضافة إلى **محوّل صيغ دائري ذكي فوري (Smart Radial Wheel)** مع **الضغط الذكي وتحويل دفعات الصور (Batch)**، و**ساعة ذهبية ثلاثية الأبعاد بلمسة Neumorphism**، و**كرة السحب العائمة (Drop Bubble)** على ويندوز، و**دعم اللغتين العربية (RTL) والإنجليزية (LTR)**، و**إعدادات منظّمة بتصميم Apple System Settings**، و**سجل الأخطاء التشخيصي الآمن**، و**فحص التحديثات التلقائي**، ومثبّت **FFmpeg سريع بـ 8 اتصالات متوازية عبر GitHub CDN**.

## التحميل المباشر
- **Windows x64 v1.5.4 (مثبّت NSIS — Tauri 2):** [`releases/RustDrop-v1.5.4-windows-x64-setup.exe`](releases/RustDrop-v1.5.4-windows-x64-setup.exe) (~5.88 MiB / 6,162,907 bytes)
- **Windows x64 v1.5.4 (نسخة محمولة Portable ZIP):** [`releases/RustDrop-v1.5.4-windows-x64-portable.zip`](releases/RustDrop-v1.5.4-windows-x64-portable.zip) (~7.73 MiB / 8,104,416 bytes — تشمل `RustDrop.exe` + `WebView2Loader.dll`)
- **Android arm64-v8a v1.5.1 (APK موقّع v2 — أيقونة موحّدة مطابقة للكمبيوتر):** [`releases/RustDrop-v1.5.1-arm64-v8a.apk`](releases/RustDrop-v1.5.1-arm64-v8a.apk) (~12.32 MiB / 12,919,338 bytes)

## المميزات الأساسية
- **محرك Rust نقي مشترك (`rust-core v1.5.0`):** يُشغّل نسختي Android و Windows بنفس المنطق (`media_tools`، `diag`، `updater`، `torrent`).
- **BitTorrent Pro (v1.5.0):** روابط `magnet:` وملفات `.torrent` (بحد أمان 16 MB)، تسريع تلقائي بالـ Trackers العامة (`boost_trackers` مع إزالة التكرار وترميز RFC 3986)، **تطبيق حدود السرعة فوراً بدون إعادة تشغيل** (`ArcSwapOption`)، إغلاق آمن يحفظ `fastresume` و `dht.json`، رسوم بيانية للسرعة (Sparklines)، بحث وتصفية بالامتداد داخل نافذة اختيار الملفات، فتح الملف المكتمل مباشرةً مع فحص احتواء المسار، إيقاف الكل (`Pause All`)، **خدمة خلفية `TorrentForegroundService` على أندرويد** مع زر إيقاف الكل، و**إيقاف/استئناف تلقائي حسب Wi-Fi Only**، وتنظيف ملفات `picked_*.torrent` المؤقتة تلقائياً.
- **المحوّل والضغط الذكي (v1.5.0):** محرك صور وPDF نقي بلغة Rust (`JPG`/`PNG`/`WEBP`/`PDF`)، أوضاع **ضغط ذكي** (`balanced` 1920px، `compact` 1280px، `whatsapp` 1080px للصور + H.264 CRF 28 للفيديو عبر FFmpeg)، **تحويل دفعات (Batch)** على Windows و Android (`ConverterSheet`)، وعجلة التحويل الدائرية السريعة على سطح المكتب.
- **أدوات يومية ذكية (v1.5.0):** **كرة السحب العائمة (Drop Bubble)** على ويندوز (اختيارية، تقبل الروابط و`magnet:` و`.torrent` والوسائط)، **سجل أخطاء تشخيصي آمن** (50 مدخل مع إزالة تلقائية للكوكيز ومفاتيح `Bearer`/`Cookie`/`SID` ونسخ آخر خطأ)، و**فحص التحديثات** عبر HTTPS فقط من `version.json` على GitHub.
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
