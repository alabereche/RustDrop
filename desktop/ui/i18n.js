(() => {
  "use strict";

  const DICT = {
    ar: {
      // Titlebar & Sidebar
      win_min: "تصغير",
      win_max: "تكبير",
      win_close: "إغلاق",
      sidebar_sub: "محرّك راست نقي",
      nav_home: "الرئيسية",
      nav_downloads: "التحميلات",
      nav_torrent: "التورنت",
      nav_converter: "محوّل الصيغ",
      nav_settings: "الإعدادات",
      open_dl_folder: "فتح مجلد التحميلات",
      clients_prefix: "العملاء",

      // Home
      home_title: "حمّل أي فيديو أو صوت بدقة فائقة",
      home_subtitle: "واجهة زجاجية فائقة النقاء تعمل بمحرّك Rust نقي مع دعم 4K و MP3 320 مع الغلاف و OGG و WAV والترجمة وقص المقاطع.",
      clip_detected: "تم رصد رابط جديد في الحافظة",
      clip_analyze: "تحليل الآن",
      url_placeholder: "https://youtube.com/watch?v=...  أو  TikTok / Facebook / Instagram / X",
      paste: "لصق",
      analyze_btn: "تحليل الرابط",
      analyzing: "جاري التحليل...",
      cap_subs: "ترجمة SRT / VTT",
      cap_trim: "قص مقطع",
      cap_playlists: "قوائم التشغيل",
      feat1_title: "تقسيم ذكي متعدد الاتصالات",
      feat1_desc: "تحميل متوازٍ بقطع 2MB مع استئناف تلقائي وإعادة تجديد الروابط المنتهية.",
      feat2_title: "صوت حقيقي مع غلاف الألبوم",
      feat2_desc: "ترميز MP3 عبر LAME نقي مع وسوم ID3v2.3 العربية وصورة الغلاف المدمجة.",
      feat3_title: "نظام ضد التوقف السحابي",
      feat3_desc: "سلسلة عملاء YouTube محدّثة عن بُعد عبر GitHub بدون حاجة لإعادة التثبيت.",
      recent_title: "آخر الملفات المحمّلة",
      see_all: "عرض الكل",

      // Downloads
      dl_title: "التحميلات",
      dl_subtitle: "تابع السرعة والتقدم، وشغّل الملفات الصوتية مباشرة داخل التطبيق.",
      clear_completed: "مسح المكتمل",
      tab_all: "الكل",
      tab_active: "نشط",
      tab_completed: "مكتمل",
      tab_paused: "متوقف",
      dl_empty_title: "لا توجد تحميلات بعد",
      dl_empty_desc: "الصق أي رابط فيديو أو صوت في الصفحة الرئيسية للبدء فوراً.",

      // Torrent
      tr_title: "التورنت الذكي",
      tr_subtitle: "محرك BitTorrent نقي بلغة Rust مع اختيار الملفات قبل البدء، استكمال، بدء إجباري، ورفع خفيف تلقائي.",
      tr_pause_all: "إيقاف الكل",
      tr_smart_upload: "الرفع الذكي",
      tr_unlimited: "غير محدود",
      tr_stop_100_badge: "إيقاف عند 100%",
      tr_pick_file: "ملف",
      tr_inspect_btn: "فحص التورنت",
      tr_empty_title: "لا توجد مهام تورنت حالياً",
      tr_empty_desc: "أضف رابط magnet أو ملف .torrent لعرض قائمة الملفات واختيار ما تريد تنزيله فقط.",
      tr_uploaded: "مرفوع",
      tr_eta: "متبقٍ",

      // Converter
      conv_title: "محوّل الصيغ الدائري الذكي",
      conv_subtitle: "اختر أو اسحب أي صورة أو صوت أو فيديو أو ملف نصي لتظهر لك الصيغ المناسبة فوراً — وتُحفظ النسخة بجانب الملف الأصلي.",
      conv_pick_title: "اختر ملفاً للتحويل الفوري",
      conv_pick_desc: "يُعرَف نوع الملف تلقائياً وتُظهر الدائرة الذكية الصيغ الأنسب له (صور، صوتيات، فيديوهات، مستندات).",
      conv_pick_btn: "اختيار ملف من الجهاز",
      conv_show_folder: "عرض في المجلد",
      conv_choose_file: "اختر ملفاً",
      conv_ctx_tip_html: "ميزة الويندوز: اضغط <strong>كليك يمين</strong> على أي ملف في الكمبيوتر → <strong>تحويل الصيغة بـ RustDrop</strong> لتظهر لك هذه الدائرة مباشرة عند المؤشر!",
      batch_title: "تحويل وضغط دفعة ملفات (Batch)",
      batch_desc: "اختر عدة صور أو صوتيات أو فيديوهات لتحويلها أو ضغطها كلها دفعة واحدة في مكانها.",
      batch_pick_btn: "اختيار عدة ملفات",
      batch_whatsapp: "ضغط واتساب (1080px)",
      batch_compact: "ضغط مضغوط (1280px)",
      batch_balanced: "ضغط متوازن (1920px)",
      batch_video: "ضغط فيديو (FFmpeg)",

      // Settings Tabs & Organized Layout
      settings_title: "الإعدادات",
      settings_subtitle: "تخصيص المظهر، اللغة، التحميلات، التورنت، وتكامل النظام.",
      stab_general: "عام",
      stab_torrent: "التورنت",
      stab_system: "النظام والمحوّل",
      stab_advanced: "متقدم",

      // Settings -> General
      sec_appearance: "المظهر واللغة",
      set_theme_label: "المظهر (Liquid Glass)",
      set_theme_desc: "يتبع النظام افتراضياً أو يمكنك تثبيت الوضع الداكن أو الفاتح.",
      theme_system: "النظام",
      theme_dark: "داكن",
      theme_light: "فاتح",
      set_lang_label: "اللغة والاتجاه",
      set_lang_desc: "يُبدّل الواجهة فوراً بين العربية (RTL) والإنجليزية (LTR).",
      sec_storage: "التخزين",
      set_dir_label: "مجلد حفظ الملفات",
      set_dir_desc: "المسار الافتراضي لحفظ الفيديوهات والصوتيات والأغلفة والترجمات.",
      btn_change_dir: "تغيير المجلد",
      btn_open_dir: "فتح المجلد",
      sec_performance: "الأداء والصوت",
      set_conc_label: "عدد الاتصالات المتوازية",
      set_conc_desc: "لزيادة سرعة تحميل YouTube (يُفضّل 4 إلى 6).",
      set_autopaste_label: "رصد الحافظة تلقائياً",
      set_autopaste_desc: "عرض شريط ذكي عند نسخ رابط فيديو جديد.",
      set_coverart_label: "دمج الغلاف ووسوم ID3 العربية",
      set_coverart_desc: "يُضاف تلقائياً عند التحويل إلى MP3.",

      // Settings -> Torrent
      sec_tr_limits: "حدود السرعة والمهام",
      set_tr_save: "حفظ الإعدادات",
      set_tr_up: "حد سرعة الرفع (KB/s) — 0 غير محدود",
      set_tr_down: "حد سرعة التنزيل (KB/s) — 0 غير محدود",
      set_tr_max: "أقصى عدد تورنت نشط (بدون Force Start)",
      sec_tr_behavior: "سلوك التحميل الذكي",
      set_tr_stop_label: "إيقاف الرفع تلقائياً عند 100%",
      set_tr_stop_desc: "يُوقف مشاركة الملف تلقائياً (0 KB/s رفع) بمجرد اكتمال التنزيل، إلا إذا ضغطت «بدء إجباري».",
      set_tr_boost_label: "تسريع روابط Magnet بالـ Trackers الذكية",
      set_tr_boost_desc: "يُضيف Trackers عامة موثوقة تلقائياً لتسريع إيجاد الـ Peers. حدود السرعة تُطبَّق فوراً.",
      sec_tr_assoc: "ربط الروابط بالمتصفح",
      set_magnet_label: "التطبيق الافتراضي لروابط Magnet و .torrent",
      set_magnet_desc: "يفتح روابط magnet: من المتصفح مباشرةً داخل RustDrop بدون فتح نسخة ثانية (بدون صلاحيات مسؤول).",
      btn_win_defaults: "إعدادات Windows",

      // Settings -> System & Converter
      sec_win_integration: "تكامل Windows",
      set_ctx_label: "قائمة كليك يمين (دائرة التحويل الذكية)",
      set_ctx_desc: "تظهر «تحويل الصيغة بـ RustDrop» عند الضغط بزر الفأرة الأيمن على أي ملف في الكمبيوتر.",
      set_bubble_label: "كرة السحب العائمة (Drop Bubble)",
      set_bubble_desc: "أيقونة زجاجية صغيرة فوق النوافذ؛ اسحب عليها أي رابط أو magnet أو ملف للعمل فوراً.",
      sec_engine: "المحرّك و FFmpeg",
      set_engine_ver: "إصدار المحرّك",
      set_config_lbl: "قاعدة العملاء السحابية",
      set_ff_lbl: "FFmpeg (لدمج 4K/1080p والقص)",
      btn_install_ff: "تثبيت FFmpeg",
      btn_remove_ff: "إزالة FFmpeg",
      btn_refresh_cfg: "تحديث العملاء",
      btn_recheck_ff: "فحص",
      ff_hint_text: "اختياري: يتيح لك زر «تثبيت FFmpeg» اختيار النسخة الخفيفة (~114 MB) أو الكاملة (~198 MB) أو التثبيت عبر Windows.",

      // Settings -> Advanced
      sec_updates: "التحديثات",
      set_upd_label: "تحديثات RustDrop",
      btn_check_upd: "فحص التحديثات",
      btn_dl_upd: "تحميل التحديث",
      sec_diag: "سجل الأخطاء التشخيصي الآمن",
      set_diag_desc: "يُخفي الكوكيز ورموز الجلسة تلقائياً — يفيد في تشخيص أي خطأ عند تغيّر منصة مثل YouTube أو Instagram.",
      btn_diag_refresh: "تحديث",
      btn_diag_copy: "نسخ آخر خطأ",
      btn_diag_clear: "مسح",
      diag_empty: "لا توجد أخطاء مسجّلة.",
      sec_network: "عميل YouTube و Cookies",
      set_client_label: "عميل YouTube المفضّل",
      set_cookies_label: "ملفات تعريف الارتباط Cookies (اختياري للمقاطع الخاصة أو المقيّدة)",
      btn_save_adv: "حفظ الإعدادات المتقدمة",

      // Common modals
      qd_title: "اختيار الجودة والأدوات",
      qd_thumb: "حفظ الغلاف HD",
      qd_subs: "الترجمة",
      qd_trim: "قص مقطع",
      qd_download: "تحميل الآن",
      qd_video_mode: "فيديو (MP4)",
      qd_audio_mode: "صوت (MP3 / OGG / WAV)",
      save: "حفظ",
      cancel: "إلغاء",
      close: "إغلاق",
      confirm_delete: "تأكيد الحذف",
      select_all: "تحديد الكل",
      select_matching: "تحديد المطابق",
      deselect_matching: "إلغاء المطابق",
      search_files_ph: "بحث داخل أسماء الملفات...",
      force_start_label: "بدء إجباري (Force Start)",
      force_start_desc: "تجاوز حد المهام المتزامنة وبدء التحميل فوراً.",
      start_download: "بدء التحميل",
      td_title: "حذف التورنت",
      td_del_files: "حذف الملفات المحمّلة من القرص أيضاً",
      td_del_files_desc: "إذا لم تحدد هذا الخيار سيتم حذف المهمة من القائمة فقط.",
      ff_title: "تثبيت FFmpeg",
      ff_sub: "يُنزَّل لمرة واحدة لتمكين دمج 1080p/4K، قص المقاطع، وتحويل جميع صيغ الفيديو والصوت.",
      ff_start: "تثبيت النسخة المحددة",
      ff_footer: "يُحفظ داخل مجلد بيانات RustDrop فقط دون التأثير على نظامك.",
      pl_title: "قائمة التشغيل",
      pl_download: "تحميل المحدد",
      pl_video: "فيديو",
      pl_audio: "صوت MP3",
      cur_version_prefix: "الإصدار الحالي",
      lang_switched_toast: "تم التبديل إلى العربية (RTL)",
    },
    en: {
      // Titlebar & Sidebar
      win_min: "Minimize",
      win_max: "Maximize",
      win_close: "Close",
      sidebar_sub: "Pure Rust Engine",
      nav_home: "Home",
      nav_downloads: "Downloads",
      nav_torrent: "Torrent",
      nav_converter: "Converter",
      nav_settings: "Settings",
      open_dl_folder: "Open Downloads Folder",
      clients_prefix: "Clients",

      // Home
      home_title: "Download any video or audio in ultra quality",
      home_subtitle: "Apple Liquid Glass UI powered by a pure Rust engine with 4K, MP3 320 with cover art, OGG, WAV, subtitles, and clipping.",
      clip_detected: "New link detected in clipboard",
      clip_analyze: "Analyze Now",
      url_placeholder: "https://youtube.com/watch?v=...  or  TikTok / Facebook / Instagram / X",
      paste: "Paste",
      analyze_btn: "Analyze Link",
      analyzing: "Analyzing...",
      cap_subs: "SRT / VTT Subs",
      cap_trim: "Clip Trim",
      cap_playlists: "Playlists",
      feat1_title: "Smart Multi-Connection",
      feat1_desc: "Parallel 2MB chunk downloads with auto-resume and expired URL refresh.",
      feat2_title: "True Audio + Cover Art",
      feat2_desc: "Pure LAME MP3 encoding with Unicode ID3v2.3 tags and embedded artwork.",
      feat3_title: "Cloud Resilience",
      feat3_desc: "Remote-updated YouTube InnerTube client chain via GitHub with no reinstall.",
      recent_title: "Recent Downloads",
      see_all: "See All",

      // Downloads
      dl_title: "Downloads",
      dl_subtitle: "Track live speed and progress, and play audio directly inside the app.",
      clear_completed: "Clear Completed",
      tab_all: "All",
      tab_active: "Active",
      tab_completed: "Completed",
      tab_paused: "Paused",
      dl_empty_title: "No downloads yet",
      dl_empty_desc: "Paste any video or audio link on the Home tab to get started.",

      // Torrent
      tr_title: "Smart Torrent",
      tr_subtitle: "Pure-Rust BitTorrent engine with file selection, resume, Force Start, and automatic low-upload mode.",
      tr_pause_all: "Pause All",
      tr_smart_upload: "Smart Upload",
      tr_unlimited: "Unlimited",
      tr_stop_100_badge: "Stop at 100%",
      tr_pick_file: "File",
      tr_inspect_btn: "Inspect Torrent",
      tr_empty_title: "No torrent tasks yet",
      tr_empty_desc: "Add a magnet link or .torrent file to pick exactly which files to download.",
      tr_uploaded: "Uploaded",
      tr_eta: "ETA",

      // Converter
      conv_title: "Smart Radial Converter",
      conv_subtitle: "Pick or drop any image, audio, video, or text file to see matching formats instantly — saved next to the original.",
      conv_pick_title: "Pick a file to convert",
      conv_pick_desc: "File type is detected automatically so the radial wheel shows the best formats (images, audio, video, docs).",
      conv_pick_btn: "Choose File",
      conv_show_folder: "Show in Folder",
      conv_choose_file: "Pick file",
      conv_ctx_tip_html: "Windows tip: <strong>Right-click</strong> any file on your PC → <strong>Convert with RustDrop</strong> to open this wheel right at your cursor!",
      batch_title: "Batch Convert & Smart Compress",
      batch_desc: "Select multiple images, audio files, or videos to convert or compress in one click.",
      batch_pick_btn: "Choose Multiple Files",
      batch_whatsapp: "WhatsApp Compress (1080px)",
      batch_compact: "Compact Compress (1280px)",
      batch_balanced: "Balanced Compress (1920px)",
      batch_video: "Video Compress (FFmpeg)",

      // Settings Tabs & Organized Layout
      settings_title: "Settings",
      settings_subtitle: "Customize appearance, language, downloads, torrent limits, and system integration.",
      stab_general: "General",
      stab_torrent: "Torrent",
      stab_system: "System & Tools",
      stab_advanced: "Advanced",

      // Settings -> General
      sec_appearance: "Appearance & Language",
      set_theme_label: "Theme (Liquid Glass)",
      set_theme_desc: "Follows your system by default, or lock Dark / Light mode.",
      theme_system: "System",
      theme_dark: "Dark",
      theme_light: "Light",
      set_lang_label: "Language & Direction",
      set_lang_desc: "Instantly switches the UI between Arabic (RTL) and English (LTR).",
      sec_storage: "Storage",
      set_dir_label: "Download Folder",
      set_dir_desc: "Default location for videos, audio, covers, and subtitles.",
      btn_change_dir: "Change Folder",
      btn_open_dir: "Open Folder",
      sec_performance: "Performance & Audio",
      set_conc_label: "Parallel Connections",
      set_conc_desc: "Boosts YouTube download speed (4 to 6 recommended).",
      set_autopaste_label: "Auto-Detect Clipboard",
      set_autopaste_desc: "Shows a smart banner when a new video link is copied.",
      set_coverart_label: "Embed Cover Art & ID3 Tags",
      set_coverart_desc: "Automatically added when encoding to MP3.",

      // Settings -> Torrent
      sec_tr_limits: "Speed & Queue Limits",
      set_tr_save: "Save Settings",
      set_tr_up: "Upload limit (KB/s) — 0 unlimited",
      set_tr_down: "Download limit (KB/s) — 0 unlimited",
      set_tr_max: "Max active torrents (excl. Force Start)",
      sec_tr_behavior: "Smart Behavior",
      set_tr_stop_label: "Auto-Stop Seeding at 100%",
      set_tr_stop_desc: "Stops uploading (0 KB/s) once finished unless you trigger Force Start.",
      set_tr_boost_label: "Boost Magnet Links with Public Trackers",
      set_tr_boost_desc: "Automatically appends verified public trackers to find peers faster. Speed limits apply live.",
      sec_tr_assoc: "Browser Integration",
      set_magnet_label: "Default App for Magnet & .torrent",
      set_magnet_desc: "Opens magnet: links from your browser straight inside RustDrop without opening a second copy (no admin needed).",
      btn_win_defaults: "Windows Defaults",

      // Settings -> System & Converter
      sec_win_integration: "Windows Integration",
      set_ctx_label: "Right-Click Context Menu (Radial Wheel)",
      set_ctx_desc: "Adds \"Convert with RustDrop\" when right-clicking any file in File Explorer.",
      set_bubble_label: "Floating Drop Bubble",
      set_bubble_desc: "Tiny translucent desktop orb; drop any link, magnet, or media file onto it.",
      sec_engine: "Engine & FFmpeg",
      set_engine_ver: "Engine Version",
      set_config_lbl: "Remote Client Config",
      set_ff_lbl: "FFmpeg (4K/1080p Mux & Trim)",
      btn_install_ff: "Install FFmpeg",
      btn_remove_ff: "Remove FFmpeg",
      btn_refresh_cfg: "Refresh Clients",
      btn_recheck_ff: "Recheck",
      ff_hint_text: "Optional: Install FFmpeg lets you pick Lite (~114 MB), Full (~198 MB), or Windows package manager.",

      // Settings -> Advanced
      sec_updates: "Updates",
      set_upd_label: "RustDrop Updates",
      btn_check_upd: "Check Updates",
      btn_dl_upd: "Download Update",
      sec_diag: "Safe Diagnostic Error Log",
      set_diag_desc: "Automatically redacts cookies and tokens — helpful when a platform like YouTube or Instagram changes.",
      btn_diag_refresh: "Refresh",
      btn_diag_copy: "Copy Last Error",
      btn_diag_clear: "Clear",
      diag_empty: "No errors recorded.",
      sec_network: "YouTube Client & Cookies",
      set_client_label: "Preferred YouTube Client",
      set_cookies_label: "Cookies (optional for private or restricted videos)",
      btn_save_adv: "Save Advanced Settings",

      // Common modals
      qd_title: "Quality & Tools",
      qd_thumb: "Save HD Cover",
      qd_subs: "Subtitles",
      qd_trim: "Trim Clip",
      qd_download: "Download Now",
      qd_video_mode: "Video (MP4)",
      qd_audio_mode: "Audio (MP3 / OGG / WAV)",
      save: "Save",
      cancel: "Cancel",
      close: "Close",
      confirm_delete: "Confirm Delete",
      select_all: "Select All",
      select_matching: "Select Matching",
      deselect_matching: "Deselect Matching",
      search_files_ph: "Search inside file names...",
      force_start_label: "Force Start",
      force_start_desc: "Bypass queue limit and start downloading immediately.",
      start_download: "Start Download",
      td_title: "Remove Torrent",
      td_del_files: "Also delete downloaded files from disk",
      td_del_files_desc: "Leave unchecked to remove from list only.",
      ff_title: "Install FFmpeg",
      ff_sub: "One-time download to enable 1080p/4K muxing, clip trimming, and full media conversion.",
      ff_start: "Install Selected",
      ff_footer: "Stored inside RustDrop's app data folder without affecting your system.",
      pl_title: "Playlist",
      pl_download: "Download Selected",
      pl_video: "Video",
      pl_audio: "MP3 Audio",
      cur_version_prefix: "Current version",
      lang_switched_toast: "Switched to English (LTR)",
    },
  };

  let curLang = "en";
  try {
    const saved = localStorage.getItem("rd_lang");
    if (saved === "en" || saved === "ar") curLang = saved;
  } catch (_) {}

  function applyDirection(lang) {
    document.documentElement.lang = lang;
    document.documentElement.dir = lang === "en" ? "ltr" : "rtl";
  }

  function t(key) {
    return (DICT[curLang] && DICT[curLang][key]) || (DICT.en && DICT.en[key]) || (DICT.ar && DICT.ar[key]) || key;
  }

  function applyDom() {
    applyDirection(curLang);
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const k = el.getAttribute("data-i18n");
      if (k && DICT[curLang][k] !== undefined) el.textContent = DICT[curLang][k];
    });
    document.querySelectorAll("[data-i18n-html]").forEach((el) => {
      const k = el.getAttribute("data-i18n-html");
      if (k && DICT[curLang][k] !== undefined) el.innerHTML = DICT[curLang][k];
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      const k = el.getAttribute("data-i18n-placeholder");
      if (k && DICT[curLang][k] !== undefined) el.setAttribute("placeholder", DICT[curLang][k]);
    });
    document.querySelectorAll("[data-i18n-title]").forEach((el) => {
      const k = el.getAttribute("data-i18n-title");
      if (k && DICT[curLang][k] !== undefined) el.setAttribute("title", DICT[curLang][k]);
    });
    document.querySelectorAll("[data-i18n-aria]").forEach((el) => {
      const k = el.getAttribute("data-i18n-aria");
      if (k && DICT[curLang][k] !== undefined) el.setAttribute("aria-label", DICT[curLang][k]);
    });
    document.querySelectorAll("[data-lang-btn]").forEach((btn) => {
      const active = btn.getAttribute("data-lang-btn") === curLang;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-checked", String(active));
    });
  }

  function setLang(lang, emit = true) {
    curLang = lang === "en" ? "en" : "ar";
    try { localStorage.setItem("rd_lang", curLang); } catch (_) {}
    applyDom();
    if (emit) {
      window.dispatchEvent(new CustomEvent("rd-lang-changed", { detail: { lang: curLang } }));
    }
  }

  applyDirection(curLang);
  window.RD_I18N = {
    getLang: () => curLang,
    setLang,
    t,
    applyDom,
  };
})();
