(() => {
  "use strict";

  const hasTauri = Boolean(window.__TAURI__ && window.__TAURI__.core);
  const invoke = hasTauri
    ? window.__TAURI__.core.invoke
    : async () => { throw new Error(tr("App is running outside Tauri", "التطبيق يعمل خارج بيئة Tauri")); };
  const convertFileSrc = hasTauri && window.__TAURI__.core.convertFileSrc
    ? window.__TAURI__.core.convertFileSrc
    : (p) => p;
  const appWindow = hasTauri && window.__TAURI__.window && window.__TAURI__.window.getCurrentWindow
    ? window.__TAURI__.window.getCurrentWindow()
    : null;
  const tauriDialog = hasTauri && window.__TAURI__.dialog ? window.__TAURI__.dialog : null;

  // ===== Unified Inline SVG Icons (Zero Emojis) =====
  const ICONS = {
    play: '<svg class="ui-ico" viewBox="0 0 24 24" width="14" height="14" fill="currentColor" aria-hidden="true"><path d="M7 5.5v13a1 1 0 0 0 1.52.85l10.5-6.5a1 1 0 0 0 0-1.7l-10.5-6.5A1 1 0 0 0 7 5.5Z"/></svg>',
    pause: '<svg class="ui-ico" viewBox="0 0 24 24" width="14" height="14" fill="currentColor" aria-hidden="true"><rect x="6" y="4.5" width="4.5" height="15" rx="1.4"/><rect x="13.5" y="4.5" width="4.5" height="15" rx="1.4"/></svg>',
    bolt: '<svg class="ui-ico" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M13 2 4.5 13H11l-1 9 9.5-11H13l1-9Z"/></svg>',
    boltSm: '<svg class="ui-ico ui-ico-inline" viewBox="0 0 24 24" width="11" height="11" fill="currentColor" aria-hidden="true"><path d="M13 2 4.5 13H11l-1 9 9.5-11H13l1-9Z"/></svg>',
    files: '<svg class="ui-ico" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 6h13M8 12h13M8 18h13"/><circle cx="4" cy="6" r="1"/><circle cx="4" cy="12" r="1"/><circle cx="4" cy="18" r="1"/></svg>',
    folder: '<svg class="ui-ico" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7.5A2.5 2.5 0 0 1 5.5 5H9l2 2h7.5A2.5 2.5 0 0 1 21 9.5v8A2.5 2.5 0 0 1 18.5 20h-13A2.5 2.5 0 0 1 3 17.5Z"/></svg>',
    trash: '<svg class="ui-ico" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 6h18"/><path d="M8 6V4.5A1.5 1.5 0 0 1 9.5 3h5A1.5 1.5 0 0 1 16 4.5V6"/><path d="m19 6-.8 13.2A2 2 0 0 1 16.2 21H7.8a2 2 0 0 1-2-1.8L5 6"/><path d="M10 11v5M14 11v5"/></svg>',
    close: '<svg class="ui-ico" viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" aria-hidden="true"><path d="M18 6 6 18M6 6l12 12"/></svg>',
    check: '<svg class="ui-ico" viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>',
    music: '<svg class="ui-ico" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 18V6l11-2v12"/><circle cx="6" cy="18" r="3"/><circle cx="17" cy="16" r="3"/></svg>',
    swap: '<svg class="ui-ico" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m16 3 4 4-4 4"/><path d="M20 7H4"/><path d="m8 21-4-4 4-4"/><path d="M4 17h16"/></svg>',
    arrowDown: '<svg class="ui-ico ui-ico-inline" viewBox="0 0 24 24" width="11" height="11" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 4v15"/><path d="m6 13 6 6 6-6"/></svg>',
    arrowUp: '<svg class="ui-ico ui-ico-inline" viewBox="0 0 24 24" width="11" height="11" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 20V5"/><path d="m6 11 6-6 6 6"/></svg>',
  };

  // ===== State =====
  let settings = {
    download_dir: "",
    default_quality: "1080",
    concurrency: 4,
    auto_paste: true,
    embed_cover_art: true,
    theme: "system",
    preferred_client: "auto",
    cookies: "",
  };
  let tasks = [];
  let currentFilter = "all";
  let currentVideo = null;
  let currentMode = "video";
  let selectedFormatId = null;
  let currentPlaylist = null;
  let plMode = "video";
  let plSelected = new Set();
  let lastClipboardUrl = "";
  let dismissedClipboardUrl = "";
  let pollTimer = null;
  let playingTaskId = null;
  let ffmpegAvailable = false;

  // ===== DOM Helpers =====
  const $ = (id) => document.getElementById(id);
  const isEnLang = () => !window.RD_I18N || window.RD_I18N.getLang() !== "ar";
  const tr = (en, ar) => (isEnLang() ? en : ar);

  function fmtBytes(bytes) {
    if (!bytes || bytes <= 0) return "—";
    const units = ["B", "KB", "MB", "GB"];
    let val = bytes;
    let i = 0;
    while (val >= 1024 && i < units.length - 1) {
      val /= 1024;
      i++;
    }
    return `${val >= 100 || i === 0 ? val.toFixed(0) : val.toFixed(1)} ${units[i]}`;
  }

  function fmtSpeed(bps) {
    if (!bps || bps <= 0) return "";
    return `${fmtBytes(bps)}/s`;
  }

  function fmtDuration(sec) {
    if (!sec || !Number.isFinite(sec) || sec <= 0) return "0:00";
    const s = Math.floor(sec);
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    const r = s % 60;
    if (h > 0) return `${h}:${String(m).padStart(2, "0")}:${String(r).padStart(2, "0")}`;
    return `${m}:${String(r).padStart(2, "0")}`;
  }

  function fmtEta(sec) {
    if (!sec || sec <= 0) return "";
    if (sec < 60) return tr(`${sec}s`, `${sec}ث`);
    const m = Math.floor(sec / 60);
    const r = sec % 60;
    if (m < 60) return tr(`${m}m ${r}s`, `${m}د ${r}ث`);
    const h = Math.floor(m / 60);
    return tr(`${h}h ${m % 60}m`, `${h}س ${m % 60}د`);
  }

  function fmtViews(n) {
    if (!n || n <= 0) return "";
    if (n >= 1_000_000) return tr(`${(n / 1_000_000).toFixed(1)}M views`, `${(n / 1_000_000).toFixed(1)}M مشاهدة`);
    if (n >= 1_000) return tr(`${(n / 1_000).toFixed(1)}K views`, `${(n / 1_000).toFixed(1)}K مشاهدة`);
    return tr(`${n} views`, `${n} مشاهدة`);
  }

  function toast(msg, kind = "info") {
    const stack = $("toast-stack");
    const el = document.createElement("div");
    el.className = `toast ${kind}`;
    el.textContent = msg;
    stack.appendChild(el);
    setTimeout(() => {
      el.style.opacity = "0";
      el.style.transform = "translateY(8px)";
      el.style.transition = "all 0.2s ease";
      setTimeout(() => el.remove(), 220);
    }, 3400);
  }

  function looksLikeMediaUrl(str) {
    if (!str) return false;
    const t = str.trim();
    if (t.length < 10) return false;
    if (/^magnet:\?/i.test(t) && /xt=urn:(btih|btmh):/i.test(t)) return true;
    return /https?:\/\/[^\s]+/i.test(t) && /(youtu\.?be|facebook\.com|fb\.watch|tiktok\.com|instagram\.com|instagr\.am|twitter\.com|x\.com|\.mp4|\.mp3|\.m3u8|\.webm)/i.test(t);
  }

  // ===== Dialog Light-Dismiss Fallback (Modern Web Guidance) =====
  if (!("closedBy" in HTMLDialogElement.prototype)) {
    const isOutside = (e, dialog) => {
      const r = dialog.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    };
    for (const dialog of document.querySelectorAll('dialog[closedby="any"]')) {
      let pressedOutside = false;
      dialog.addEventListener("pointerdown", (e) => { pressedOutside = isOutside(e, dialog); });
      dialog.addEventListener("pointerup", (e) => {
        if (pressedOutside && isOutside(e, dialog)) dialog.close();
      });
    }
  }

  for (const dialog of document.querySelectorAll("dialog")) {
    dialog.addEventListener("close", () => {
      dialog.returnValue = "";
    });
  }

  // ===== Window Chrome Controls =====
  if (appWindow) {
    $("btn-win-min").addEventListener("click", () => appWindow.minimize());
    $("btn-win-max").addEventListener("click", () => appWindow.toggleMaximize());
    $("btn-win-close").addEventListener("click", () => appWindow.close());
  }

  // ===== Navigation =====
  const navItems = [...document.querySelectorAll(".nav-item")];
  const views = {
    home: $("view-home"),
    downloads: $("view-downloads"),
    torrent: $("view-torrent"),
    converter: $("view-converter"),
    settings: $("view-settings"),
  };

  function switchView(name) {
    for (const btn of navItems) {
      const active = btn.dataset.view === name;
      btn.classList.toggle("active", active);
      if (active) btn.setAttribute("aria-current", "page");
      else btn.removeAttribute("aria-current");
    }
    for (const [key, sec] of Object.entries(views)) {
      sec.hidden = key !== name;
      sec.classList.toggle("active", key === name);
    }
    if (name === "downloads") renderDownloads();
    if (name === "torrent") { ensureTorrentReady(); renderTorrents(); }
    if (name === "settings") { loadTorrentSettings(); loadDiagLogs(); }
    if (name === "home") renderRecent();
  }

  navItems.forEach((btn) => {
    btn.addEventListener("click", () => switchView(btn.dataset.view));
  });
  $("btn-see-all-downloads").addEventListener("click", () => switchView("downloads"));

  // ===== Theme Control (Modern Web Guidance 3-state <meta name="color-scheme">) =====
  const colorMeta = document.querySelector('meta[name="color-scheme"]');
  const sysDarkMq = window.matchMedia("(prefers-color-scheme: dark)");

  function updateSystemThemeLabel() {
    const sysBtn = $("theme-system-btn");
    const isEn = window.RD_I18N && window.RD_I18N.getLang() === "en";
    if (sysBtn) {
      sysBtn.textContent = isEn
        ? (sysDarkMq.matches ? "System (Dark)" : "System (Light)")
        : (sysDarkMq.matches ? tr("System (Dark)", "النظام (داكن)") : tr("System (Light)", "النظام (فاتح)"));
    }
  }

  function applyTheme(theme, persist = false) {
    const val = theme === "light" || theme === "dark" ? theme : "system";
    colorMeta.content = val === "system" ? "light dark" : val;
    try {
      if (val === "system") localStorage.removeItem("color-scheme");
      else localStorage.setItem("color-scheme", val);
    } catch (_) {}

    document.querySelectorAll("#theme-selector .seg-btn").forEach((b) => {
      b.setAttribute("aria-checked", String(b.dataset.theme === val));
    });
    updateSystemThemeLabel();
    if (persist) {
      settings.theme = val;
      saveSettingsQuiet();
    }
  }

  sysDarkMq.addEventListener("change", updateSystemThemeLabel);
  window.addEventListener("storage", (e) => {
    if (e.key === "color-scheme") {
      applyTheme(e.newValue ?? "system", false);
    }
  });

  document.querySelectorAll("#theme-selector .seg-btn").forEach((btn) => {
    btn.addEventListener("click", () => applyTheme(btn.dataset.theme, true));
  });

  // ===== Organized Settings Tabs =====
  function switchSettingsTab(name) {
    document.querySelectorAll("#settings-tabs .stab-btn").forEach((b) => {
      const active = b.dataset.stab === name;
      b.classList.toggle("active", active);
      b.setAttribute("aria-selected", String(active));
    });
    document.querySelectorAll(".settings-pane").forEach((p) => {
      const active = p.dataset.spane === name;
      p.classList.toggle("active", active);
      p.hidden = !active;
    });
  }

  document.querySelectorAll("#settings-tabs .stab-btn").forEach((btn) => {
    btn.addEventListener("click", () => switchSettingsTab(btn.dataset.stab));
  });

  // ===== Language Switcher (AR RTL / EN LTR) =====
  function syncDynamicLocalizedText() {
    const isEn = window.RD_I18N && window.RD_I18N.getLang() === "en";
    updateSystemThemeLabel();
    syncTorrentPolicyPill();
    if ($("sidebar-config-label")) {
      const cur = $("sidebar-config-label").textContent || "";
      const valPart = cur.includes(":") ? cur.split(":").slice(1).join(":").trim() : "built-in";
      $("sidebar-config-label").textContent = `${isEn ? "Clients" : "العملاء"}: ${valPart || "built-in"}`;
    }
    if ($("sidebar-ff-label") && /فحص|Checking/i.test($("sidebar-ff-label").textContent || "")) {
      $("sidebar-ff-label").textContent = isEn ? "Checking FFmpeg..." : "جاري فحص FFmpeg...";
    }
    if ($("setting-ffmpeg-status") && /فحص|Checking/i.test($("setting-ffmpeg-status").textContent || "")) {
      $("setting-ffmpeg-status").textContent = isEn ? "Checking..." : "جاري الفحص...";
    }
    if ($("update-status-text") && !pendingUpdateUrl) {
      const pfx = window.RD_I18N ? window.RD_I18N.t("cur_version_prefix") : "الإصدار الحالي";
      $("update-status-text").textContent = `${pfx}: v1.5.8`;
    }
    if ($("diag-log-box") && (!cachedDiagLogs || cachedDiagLogs.length === 0)) {
      $("diag-log-box").dir = isEn ? "ltr" : "rtl";
      $("diag-log-box").textContent = window.RD_I18N ? window.RD_I18N.t("diag_empty") : "لا توجد أخطاء مسجّلة.";
    }
    renderDownloads();
    renderTorrents();
    if (typeof window.__rdRefreshClockLocale === "function") window.__rdRefreshClockLocale();
  }

  document.querySelectorAll("[data-lang-btn]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const next = btn.getAttribute("data-lang-btn") === "en" ? "en" : "ar";
      settings.language = next;
      if (window.RD_I18N) {
        window.RD_I18N.setLang(next);
        toast(window.RD_I18N.t("lang_switched_toast"), "ok");
      }
      saveSettingsQuiet();
    });
  });

  window.addEventListener("rd-lang-changed", syncDynamicLocalizedText);

  // ===== Settings Persistence =====
  function syncSettingsUI() {
    $("setting-dir-display").textContent = settings.download_dir || "";
    $("setting-concurrency").value = String(settings.concurrency || 4);
    $("concurrency-badge").textContent = String(settings.concurrency || 4);
    $("setting-autopaste").checked = Boolean(settings.auto_paste);
    $("setting-coverart").checked = Boolean(settings.embed_cover_art);
    $("setting-client").value = settings.preferred_client || "auto";
    $("setting-cookies").value = settings.cookies || "";
    if (window.RD_I18N && (settings.language === "en" || settings.language === "ar")) {
      window.RD_I18N.setLang(settings.language, false);
    } else if (window.RD_I18N) {
      window.RD_I18N.applyDom();
    }
    applyTheme(settings.theme || "system", false);
  }

  async function saveSettingsQuiet() {
    try {
      settings = await invoke("save_settings", { settings });
      $("setting-dir-display").textContent = settings.download_dir;
    } catch (e) {
      toast(String(e), "err");
    }
  }

  $("setting-concurrency").addEventListener("input", (e) => {
    const v = Number(e.target.value);
    $("concurrency-badge").textContent = String(v);
    settings.concurrency = v;
  });
  $("setting-concurrency").addEventListener("change", () => saveSettingsQuiet());
  $("setting-autopaste").addEventListener("change", (e) => {
    settings.auto_paste = e.target.checked;
    saveSettingsQuiet();
  });
  $("setting-coverart").addEventListener("change", (e) => {
    settings.embed_cover_art = e.target.checked;
    saveSettingsQuiet();
  });
  $("btn-save-advanced").addEventListener("click", async () => {
    settings.preferred_client = $("setting-client").value;
    settings.cookies = $("setting-cookies").value.trim();
    await saveSettingsQuiet();
    toast(window.RD_I18N && window.RD_I18N.getLang() === "en" ? "Advanced settings saved" : "تم حفظ الإعدادات المتقدمة", "ok");
  });

  $("btn-pick-dir").addEventListener("click", async () => {
    try {
      if (!tauriDialog || !tauriDialog.open) {
        toast(tr("Folder picker unavailable", "منتقي المجلدات غير متاح"), "err");
        return;
      }
      const picked = await tauriDialog.open({
        directory: true,
        multiple: false,
        defaultPath: settings.download_dir || undefined,
        title: tr("Choose RustDrop download folder", "اختر مجلد حفظ تحميلات RustDrop"),
      });
      if (typeof picked === "string" && picked.trim()) {
        settings.download_dir = picked;
        await saveSettingsQuiet();
        toast(tr("Download folder updated", "تم تحديث مجلد الحفظ"), "ok");
      }
    } catch (e) {
      toast(String(e), "err");
    }
  });

  const openDlFolder = () => invoke("open_folder", { path: settings.download_dir || "" }).catch((e) => toast(String(e), "err"));
  $("btn-open-dl-folder").addEventListener("click", openDlFolder);
  $("btn-open-dir-settings").addEventListener("click", openDlFolder);

  $("btn-refresh-config").addEventListener("click", async () => {
    const btn = $("btn-refresh-config");
    btn.disabled = true;
    btn.textContent = tr("Updating...", "جاري التحديث...");
    try {
      const msg = await invoke("refresh_clients_config");
      toast(msg, "ok");
      await refreshDesktopInfo();
    } catch (e) {
      toast(tr(`Update failed: ${e}`, `تعذّر التحديث: ${e}`), "err");
    } finally {
      btn.disabled = false;
      btn.textContent = tr("Refresh Clients", "تحديث العملاء الآن");
    }
  });

  $("btn-recheck-ffmpeg").addEventListener("click", async () => {
    await refreshDesktopInfo();
    toast(ffmpegAvailable ? tr("FFmpeg is ready for muxing and trimming", "FFmpeg جاهز للدمج والقص") : tr("FFmpeg is not installed yet", "FFmpeg غير مثبت بعد"), ffmpegAvailable ? "ok" : "info");
  });

  let ffmpegManaged = false;

  async function refreshDesktopInfo() {
    try {
      const info = await invoke("get_desktop_info");
      const isEn = window.RD_I18N && window.RD_I18N.getLang() === "en";
      if ($("sidebar-engine-ver")) $("sidebar-engine-ver").textContent = info.engine_version;
      if ($("setting-engine-ver")) $("setting-engine-ver").textContent = info.engine_version;
      if ($("sidebar-config-label")) $("sidebar-config-label").textContent = `${isEn ? "Clients" : "العملاء"}: ${info.config_label}`;
      if ($("setting-config-label")) $("setting-config-label").textContent = info.config_label;
      ffmpegAvailable = Boolean(info.ffmpeg_available);
      ffmpegManaged = Boolean(info.ffmpeg_managed);
      const ffDot = $("sidebar-ff-dot");
      if (ffDot) ffDot.className = `mini-dot ${ffmpegAvailable ? "ok" : "warn"}`;
      if ($("sidebar-ff-label")) {
        $("sidebar-ff-label").textContent = ffmpegAvailable
          ? (isEn ? "FFmpeg ready" : "FFmpeg متصل وجاهز")
          : (isEn ? "Install FFmpeg" : "تثبيت FFmpeg (اضغط هنا)");
      }
      if ($("setting-ffmpeg-status")) {
        $("setting-ffmpeg-status").textContent = ffmpegAvailable
          ? (ffmpegManaged ? (isEn ? "Installed in RustDrop" : "مثبّت داخل RustDrop") : (isEn ? "System installed" : "مثبّت على النظام"))
          : (isEn ? "Not installed" : "غير مثبت");
      }
      if ($("ffmpeg-hint")) $("ffmpeg-hint").hidden = ffmpegAvailable;
      if ($("btn-install-ffmpeg")) {
        $("btn-install-ffmpeg").textContent = ffmpegAvailable
          ? (isEn ? "Change FFmpeg" : "تغيير نسخة FFmpeg")
          : (isEn ? "Install FFmpeg" : "تثبيت FFmpeg");
      }
      if ($("btn-remove-ffmpeg")) {
        $("btn-remove-ffmpeg").hidden = !ffmpegManaged;
      }
    } catch (_) {}
  }

  // ===== URL Input, Paste, Drag & Drop, Smart Clipboard =====
  const urlInput = $("url-input");
  const clearUrlBtn = $("btn-clear-url");
  const homeErr = $("home-error");
  const dropZone = $("drop-zone");

  function updateClearBtn() {
    clearUrlBtn.hidden = urlInput.value.trim().length === 0;
  }

  urlInput.addEventListener("input", () => {
    updateClearBtn();
    homeErr.hidden = true;
  });

  clearUrlBtn.addEventListener("click", () => {
    urlInput.value = "";
    updateClearBtn();
    homeErr.hidden = true;
    urlInput.focus();
  });

  $("btn-paste-url").addEventListener("click", async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (text && text.trim()) {
        urlInput.value = text.trim();
        updateClearBtn();
        homeErr.hidden = true;
        if (looksLikeMediaUrl(text)) analyzeUrl(text.trim());
      } else {
        toast(tr("Clipboard is empty", "الحافظة فارغة"), "info");
      }
    } catch (_) {
      toast(tr("Press Ctrl+V to paste the link", "اضغط Ctrl+V للصق الرابط داخل الحقل"), "info");
      urlInput.focus();
    }
  });

  // Drag & Drop URLs
  ["dragenter", "dragover"].forEach((ev) => {
    dropZone.addEventListener(ev, (e) => {
      e.preventDefault();
      dropZone.classList.add("drag-over");
    });
  });
  ["dragleave", "drop"].forEach((ev) => {
    dropZone.addEventListener(ev, (e) => {
      e.preventDefault();
      dropZone.classList.remove("drag-over");
    });
  });
  dropZone.addEventListener("drop", (e) => {
    const dropped = e.dataTransfer?.getData("text/uri-list") || e.dataTransfer?.getData("text/plain") || "";
    if (dropped.trim()) {
      urlInput.value = dropped.trim();
      updateClearBtn();
      analyzeUrl(dropped.trim());
    }
  });

  async function checkClipboardBanner() {
    if (!settings.auto_paste || !hasTauri) return;
    try {
      const text = (await navigator.clipboard.readText())?.trim() || "";
      if (text && text !== lastClipboardUrl && text !== dismissedClipboardUrl && looksLikeMediaUrl(text)) {
        lastClipboardUrl = text;
        $("clipboard-url-preview").textContent = text;
        $("clipboard-banner").hidden = false;
      }
    } catch (_) {}
  }

  window.addEventListener("focus", checkClipboardBanner);
  $("btn-clip-dismiss").addEventListener("click", () => {
    dismissedClipboardUrl = lastClipboardUrl;
    $("clipboard-banner").hidden = true;
  });
  $("btn-clip-analyze").addEventListener("click", () => {
    if (!lastClipboardUrl) return;
    urlInput.value = lastClipboardUrl;
    updateClearBtn();
    $("clipboard-banner").hidden = true;
    analyzeUrl(lastClipboardUrl);
  });

  // ===== Resolve URL =====
  function setAnalyzing(loading) {
    const btn = $("btn-analyze");
    btn.disabled = loading;
    btn.querySelector(".btn-spinner").hidden = !loading;
    btn.querySelector(".btn-icon").hidden = loading;
    $("btn-analyze-label").textContent = loading ? tr("Analyzing...", "جاري التحليل...") : tr("Analyze Link", "تحليل الرابط");
  }

  $("resolve-form").addEventListener("submit", (e) => {
    e.preventDefault();
    analyzeUrl(urlInput.value.trim());
  });

  async function analyzeUrl(rawUrl) {
    homeErr.hidden = true;
    if (!rawUrl) {
      homeErr.textContent = tr("Enter a video URL, playlist URL, or magnet link first.", "يرجى إدخال رابط فيديو أو قائمة تشغيل أو رابط magnet أولاً.");
      homeErr.hidden = false;
      urlInput.focus();
      return;
    }
    if (/^magnet:\?/i.test(rawUrl)) {
      switchView("torrent");
      $("torrent-input").value = rawUrl;
      $("btn-clear-torrent").hidden = false;
      inspectTorrent(rawUrl);
      return;
    }
    setAnalyzing(true);
    try {
      const rawJson = await invoke("resolve_url", {
        url: rawUrl,
        preferredClient: settings.preferred_client !== "auto" ? settings.preferred_client : null,
        cookies: settings.cookies || null,
      });
      const res = JSON.parse(rawJson);
      if (!res.ok || !res.data) {
        homeErr.textContent = res.error || tr("Could not analyze link. Check the URL and your connection.", "تعذّر تحليل الرابط، تأكد من صحته واتصالك بالإنترنت.");
        homeErr.hidden = false;
        return;
      }
      if (res.data.kind === "playlist") {
        openPlaylistModal(res.data);
      } else {
        openQualityModal(res.data);
      }
    } catch (e) {
      homeErr.textContent = String(e);
      homeErr.hidden = false;
    } finally {
      setAnalyzing(false);
    }
  }

  // ===== Quality & Tools Modal =====
  const qualityDialog = $("quality-dialog");
  $("qd-close").addEventListener("click", () => qualityDialog.close());

  function openQualityModal(video) {
    currentVideo = video;
    currentMode = "video";
    selectedFormatId = null;

    $("qd-thumb").src = video.thumbnail_url || video.best_thumbnail_url || "logo.png";
    $("qd-duration").textContent = video.is_live ? tr("LIVE", "مباشر") : fmtDuration(video.duration_seconds);
    $("qd-platform").textContent = video.platform || "YouTube";
    $("qd-video-title").textContent = video.title || tr("Untitled video", "فيديو بدون عنوان");
    $("qd-author").textContent = video.author || "";
    $("qd-client-badge").textContent = video.client_used || "DIRECT";

    const viewsText = fmtViews(video.view_count);
    $("qd-views-badge").textContent = viewsText;
    $("qd-views-badge").hidden = !viewsText;

    // Captions button
    const hasCaps = Array.isArray(video.captions) && video.captions.length > 0;
    $("btn-tool-captions").hidden = !hasCaps;
    $("captions-drawer").hidden = true;
    if (hasCaps) {
      const sel = $("cap-lang-select");
      sel.innerHTML = "";
      video.captions.forEach((c, idx) => {
        const opt = document.createElement("option");
        opt.value = String(idx);
        opt.textContent = `${c.name}${c.is_auto ? tr(" (Auto)", " (تلقائي)") : ""}`;
        sel.appendChild(opt);
      });
    }

    $("trim-drawer").hidden = true;
    $("trim-start").value = "";
    $("trim-end").value = "";

    $("mode-video").setAttribute("aria-selected", "true");
    $("mode-audio").setAttribute("aria-selected", "false");

    renderFormats();
    if (!qualityDialog.open) qualityDialog.showModal();
  }

  function renderFormats() {
    if (!currentVideo) return;
    const grid = $("formats-grid");
    const list = currentMode === "video"
      ? (currentVideo.video_formats || [])
      : (currentVideo.audio_formats || []);

    grid.innerHTML = "";
    if (list.length === 0) {
      grid.innerHTML = `<div class="qd-note">${tr("No formats available in this mode.", "لا توجد صيغ متاحة في هذا الوضع.")}</div>`;
      selectedFormatId = null;
      $("qd-mux-note").textContent = "";
      return;
    }

    if (!list.some((f) => f.id === selectedFormatId)) {
      // Auto-select best sensible option (1080p or MP3 320/192)
      const pref = currentMode === "audio"
        ? (list.find((f) => f.transcode_to === "mp3" && f.target_bitrate === 192) || list[0])
        : (list.find((f) => f.height === 1080) || list.find((f) => f.height === 720) || list[0]);
      selectedFormatId = pref.id;
    }

    for (const fmt of list) {
      const card = document.createElement("button");
      card.type = "button";
      card.className = `fmt-card${fmt.id === selectedFormatId ? " selected" : ""}`;
      const sizeStr = fmt.total_size > 0 ? fmtBytes(fmt.total_size) : (fmt.transcode_to ? tr("Auto convert", "تحويل تلقائي") : "—");
      card.innerHTML = `
        <div class="fmt-info">
          <strong>${escapeHtml(fmt.label)}</strong>
          <span>${escapeHtml(fmt.sub_label || fmt.ext.toUpperCase())}</span>
        </div>
        <span class="fmt-size">${escapeHtml(sizeStr)}</span>
      `;
      card.addEventListener("click", () => {
        selectedFormatId = fmt.id;
        renderFormats();
      });
      grid.appendChild(card);
    }

    const activeFmt = list.find((f) => f.id === selectedFormatId);
    if (activeFmt && activeFmt.needs_muxing) {
      $("qd-mux-note").textContent = ffmpegAvailable
        ? tr("Video and audio will be muxed losslessly via FFmpeg.", "سيتم دمج الفيديو والصوت تلقائياً عبر FFmpeg بدون فقد جودة.")
        : tr("Note: FFmpeg is not installed — video and audio will be saved separately.", "ملاحظة: FFmpeg غير مثبت — سيُحفظ الفيديو والصوت منفصلين حتى تثبته.");
    } else if (activeFmt && activeFmt.transcode_to === "mp3") {
      $("qd-mux-note").textContent = tr("Pure Rust LAME MP3 encoding with ID3 tags and embedded cover art.", "تحويل MP3 نقي عبر Rust LAME مع دمج صورة الغلاف ووسوم ID3.");
    } else if (activeFmt && activeFmt.transcode_to === "ogg") {
      $("qd-mux-note").textContent = tr("Lossless OGG Opus remuxing.", "إعادة تغليف OGG Opus بدون أي فقد في الجودة.");
    } else {
      $("qd-mux-note").textContent = tr("Ready for direct parallel download.", "جاهز للتحميل السريع المباشر.");
    }
  }

  $("mode-video").addEventListener("click", () => {
    currentMode = "video";
    selectedFormatId = null;
    $("mode-video").setAttribute("aria-selected", "true");
    $("mode-audio").setAttribute("aria-selected", "false");
    renderFormats();
  });
  $("mode-audio").addEventListener("click", () => {
    currentMode = "audio";
    selectedFormatId = null;
    $("mode-video").setAttribute("aria-selected", "false");
    $("mode-audio").setAttribute("aria-selected", "true");
    renderFormats();
  });

  $("btn-tool-captions").addEventListener("click", () => {
    $("captions-drawer").hidden = !$("captions-drawer").hidden;
  });
  $("btn-tool-trim").addEventListener("click", () => {
    $("trim-drawer").hidden = !$("trim-drawer").hidden;
  });

  $("btn-tool-thumb").addEventListener("click", async () => {
    if (!currentVideo) return;
    const url = currentVideo.best_thumbnail_url || currentVideo.thumbnail_url;
    if (!url) return toast(tr("No thumbnail available", "لا توجد صورة غلاف"), "err");
    try {
      const path = await invoke("download_thumbnail", { url, title: currentVideo.title || "cover" });
      toast(tr(`Cover saved: ${path.split(/[\\/]/).pop()}`, `تم حفظ الغلاف: ${path.split(/[\\/]/).pop()}`), "ok");
    } catch (e) {
      toast(String(e), "err");
    }
  });

  $("btn-save-caption").addEventListener("click", async () => {
    if (!currentVideo || !currentVideo.captions?.length) return;
    const idx = Number($("cap-lang-select").value) || 0;
    const track = currentVideo.captions[idx];
    const fmt = $("cap-fmt-select").value || "srt";
    try {
      const path = await invoke("download_caption", {
        url: track.url,
        format: fmt,
        title: currentVideo.title || "caption",
        lang: track.language_code || "ar",
      });
      toast(tr(`Subtitles saved: ${path.split(/[\\/]/).pop()}`, `تم حفظ الترجمة: ${path.split(/[\\/]/).pop()}`), "ok");
    } catch (e) {
      toast(String(e), "err");
    }
  });

  $("btn-confirm-download").addEventListener("click", async () => {
    if (!currentVideo) return;
    const list = currentMode === "video" ? currentVideo.video_formats : currentVideo.audio_formats;
    const fmt = (list || []).find((f) => f.id === selectedFormatId);
    if (!fmt) return toast(tr("Select a format first", "اختر صيغة أولاً"), "err");

    try {
      await invoke("start_download", {
        payload: {
          source_url: currentVideo.source_url,
          video_id: currentVideo.video_id,
          title: currentVideo.title,
          author: currentVideo.author,
          platform: currentVideo.platform || "YouTube",
          thumbnail_url: currentVideo.thumbnail_url || "",
          best_thumbnail_url: currentVideo.best_thumbnail_url || "",
          format: fmt,
          trim_start: $("trim-start").value.trim() || null,
          trim_end: $("trim-end").value.trim() || null,
        },
      });
      qualityDialog.close();
      toast(tr("Download started", "بدأ التحميل!"), "ok");
      switchView("downloads");
      await pollTasks();
    } catch (e) {
      toast(String(e), "err");
    }
  });

  // ===== Playlist Batch Modal =====
  const plDialog = $("playlist-dialog");
  $("pl-close").addEventListener("click", () => plDialog.close());

  function openPlaylistModal(pl) {
    currentPlaylist = pl;
    plMode = "video";
    plSelected = new Set((pl.items || []).map((i) => i.video_id));
    $("pl-title").textContent = pl.title || tr("Playlist", "قائمة التشغيل");
    $("pl-subtitle").textContent = `${pl.author || ""} • ${pl.item_count || pl.items.length} ${tr("items", "مقطع")}`;
    $("pl-mode-video").classList.add("active");
    $("pl-mode-audio").classList.remove("active");
    renderPlaylistItems();
    if (!plDialog.open) plDialog.showModal();
  }

  function renderPlaylistItems() {
    if (!currentPlaylist) return;
    const box = $("pl-items");
    box.innerHTML = "";
    for (const item of currentPlaylist.items || []) {
      const row = document.createElement("label");
      row.className = "pl-row";
      const checked = plSelected.has(item.video_id);
      row.innerHTML = `
        <input type="checkbox" ${checked ? "checked" : ""} />
        <img src="${escapeAttr(item.thumbnail_url || "logo.png")}" alt="" loading="lazy" />
        <div class="pl-row-info">
          <strong>${escapeHtml(item.title)}</strong>
          <span>${escapeHtml(item.author || "")} • ${fmtDuration(item.duration_seconds)}</span>
        </div>
      `;
      row.querySelector("input").addEventListener("change", (e) => {
        if (e.target.checked) plSelected.add(item.video_id);
        else plSelected.delete(item.video_id);
        updatePlCount();
      });
      box.appendChild(row);
    }
    updatePlCount();
  }

  function updatePlCount() {
    $("pl-count-note").textContent = tr(`${plSelected.size} items selected`, `تم تحديد ${plSelected.size} عناصر`);
    $("btn-pl-download").disabled = plSelected.size === 0;
  }

  $("pl-mode-video").addEventListener("click", () => {
    plMode = "video";
    $("pl-mode-video").classList.add("active");
    $("pl-mode-audio").classList.remove("active");
  });
  $("pl-mode-audio").addEventListener("click", () => {
    plMode = "audio";
    $("pl-mode-video").classList.remove("active");
    $("pl-mode-audio").classList.add("active");
  });
  $("btn-pl-toggle-all").addEventListener("click", () => {
    if (!currentPlaylist) return;
    const allIds = (currentPlaylist.items || []).map((i) => i.video_id);
    if (plSelected.size === allIds.length) plSelected.clear();
    else plSelected = new Set(allIds);
    renderPlaylistItems();
  });

  $("btn-pl-download").addEventListener("click", async () => {
    if (!currentPlaylist || plSelected.size === 0) return;
    const picked = (currentPlaylist.items || []).filter((i) => plSelected.has(i.video_id));
    plDialog.close();
    switchView("downloads");
    toast(tr(`Queueing ${picked.length} items...`, `جاري إضافة ${picked.length} عناصر للتحميل...`), "info");

    for (const item of picked) {
      try {
        const raw = await invoke("resolve_url", {
          url: item.url,
          preferredClient: settings.preferred_client !== "auto" ? settings.preferred_client : null,
          cookies: settings.cookies || null,
        });
        const res = JSON.parse(raw);
        if (!res.ok || !res.data || res.data.kind !== "video") continue;
        const v = res.data;
        const list = plMode === "audio" ? v.audio_formats : v.video_formats;
        const fmt = plMode === "audio"
          ? (list.find((f) => f.transcode_to === "mp3" && f.target_bitrate === 192) || list[0])
          : (list.find((f) => f.height === 1080) || list.find((f) => f.height === 720) || list[0]);
        if (!fmt) continue;
        await invoke("start_download", {
          payload: {
            source_url: v.source_url,
            video_id: v.video_id,
            title: v.title,
            author: v.author,
            platform: v.platform || "YouTube",
            thumbnail_url: v.thumbnail_url || "",
            best_thumbnail_url: v.best_thumbnail_url || "",
            format: fmt,
            trim_start: null,
            trim_end: null,
          },
        });
      } catch (_) {}
    }
    await pollTasks();
  });

  // ===== Downloads Tabs (ARIA keyboard arrow nav) =====
  const tabBtns = [...document.querySelectorAll("#dl-filter-tabs .tab-btn")];
  const dlListEl = $("downloads-list");

  function setFilterTab(btn, focus = false) {
    currentFilter = btn.dataset.filter;
    for (const t of tabBtns) {
      t.setAttribute("aria-selected", String(t === btn));
    }
    dlListEl.setAttribute("aria-labelledby", btn.id);
    if (focus) btn.focus();
    renderDownloads();
  }

  tabBtns.forEach((btn, idx) => {
    btn.addEventListener("click", () => setFilterTab(btn));
    btn.addEventListener("keydown", (e) => {
      if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
        e.preventDefault();
        const dir = e.key === "ArrowLeft" ? 1 : -1; // RTL arrow direction
        const next = tabBtns[(idx + dir + tabBtns.length) % tabBtns.length];
        setFilterTab(next, true);
      }
    });
  });

  $("btn-clear-completed").addEventListener("click", async () => {
    await invoke("clear_completed_tasks").catch(() => {});
    await pollTasks();
    toast(tr("Completed items cleared", "تم مسح العناصر المكتملة"), "ok");
  });

  // ===== Polling & Rendering Downloads =====
  let pollTasksInFlight = false;
  async function pollTasks() {
    if (!hasTauri || pollTasksInFlight) return;
    pollTasksInFlight = true;
    try {
      const next = await invoke("get_tasks");
      if (Array.isArray(next)) {
        tasks = next;
        updateBadges();
        if (!views.downloads.hidden) renderDownloads();
        if (!views.home.hidden) renderRecent();
      }
    } catch (_) {
    } finally {
      pollTasksInFlight = false;
    }
  }

  function updateBadges() {
    const activeCount = tasks.filter((t) => t.status === "downloading" || t.status === "processing").length;
    const badge = $("nav-dl-badge");
    badge.textContent = String(activeCount);
    badge.hidden = activeCount === 0;
  }

  function filteredTasks() {
    if (currentFilter === "active") {
      return tasks.filter((t) => t.status === "downloading" || t.status === "processing");
    }
    if (currentFilter === "completed") {
      return tasks.filter((t) => t.status === "completed");
    }
    if (currentFilter === "paused") {
      return tasks.filter((t) => t.status === "paused" || t.status === "failed" || t.status === "cancelled");
    }
    return tasks;
  }

  function renderRecent() {
    const sec = $("recent-section");
    const grid = $("recent-grid");
    const done = tasks.filter((t) => t.status === "completed").slice(0, 6);
    sec.hidden = done.length === 0;
    if (done.length === 0) return;

    grid.innerHTML = "";
    for (const t of done) {
      const card = document.createElement("div");
      card.className = "recent-card glass-panel";
      card.innerHTML = `
        <img src="${escapeAttr(t.thumbnail_url || "logo.png")}" alt="" loading="lazy" />
        <div class="recent-info">
          <strong>${escapeHtml(t.title)}</strong>
          <span>${escapeHtml(t.ext.toUpperCase())} • ${escapeHtml(fmtBytes(t.total_bytes))}</span>
        </div>
      `;
      card.addEventListener("click", () => {
        if (t.output_path) {
          if (isAudioFile(t.output_path, t.ext)) playInMiniPlayer(t);
          else invoke("open_file", { path: t.output_path }).catch((e) => toast(String(e), "err"));
        }
      });
      grid.appendChild(card);
    }
  }

  function localizeTaskPhase(t) {
    const isEn = window.RD_I18N && window.RD_I18N.getLang() === "en";
    if (!isEn) return t.phase_label || t.status;
    switch (t.status) {
      case "completed": return "Completed";
      case "downloading": return "Downloading";
      case "processing": return t.phase === "muxing" ? "Muxing" : (t.phase === "converting" ? "Converting" : "Processing");
      case "paused": return "Paused";
      case "failed": return "Failed";
      case "cancelled": return "Cancelled";
      default: return t.phase_label || t.status;
    }
  }

  function localizeFormatLabel(t) {
    const isEn = window.RD_I18N && window.RD_I18N.getLang() === "en";
    const raw = t.format_label || t.ext.toUpperCase();
    if (!isEn) return raw;
    return String(raw)
      .replace("صوت مباشر", "Direct Audio")
      .replace("جودة عالية", "HQ")
      .replace("فيديو", "Video")
      .replace("صوت", "Audio");
  }

  const EQ_BARS_HTML = '<span class="rd-eq" aria-hidden="true"><i></i><i></i><i></i></span>';

  function renderDownloads() {
    const list = filteredTasks();
    const empty = $("downloads-empty");
    const isEn = window.RD_I18N && window.RD_I18N.getLang() === "en";
    dlListEl.innerHTML = "";
    empty.hidden = list.length > 0;
    if (list.length === 0) return;

    for (const t of list) {
      const card = document.createElement("article");
      card.className = "dl-card glass-panel";

      const isActive = t.status === "downloading" || t.status === "processing";
      const pct = Math.min(100, Math.max(0, Math.round((t.progress || 0) * 100)));
      const phaseCls = t.status === "completed" ? "ok" : (t.status === "failed" || t.status === "cancelled" ? "err" : (t.status === "processing" ? "work" : ""));

      const metaParts = [
        `<span class="phase-badge ${phaseCls}">${escapeHtml(localizeTaskPhase(t))}</span>`,
        `<span>${escapeHtml(localizeFormatLabel(t))}</span>`,
      ];
      if (t.total_bytes > 0) {
        metaParts.push(`<span dir="ltr">${escapeHtml(isActive ? `${fmtBytes(t.downloaded_bytes)} / ${fmtBytes(t.total_bytes)}` : fmtBytes(t.total_bytes))}</span>`);
      }
      if (t.status === "downloading" && t.speed_bps > 0) {
        metaParts.push(`<span dir="ltr">${escapeHtml(fmtSpeed(t.speed_bps))}</span>`);
      }
      if (t.status === "downloading" && t.eta_seconds > 0) {
        metaParts.push(`<span>${isEn ? "ETA" : "متبقٍ"} ${escapeHtml(fmtEta(t.eta_seconds))}</span>`);
      }
      if (isActive) {
        metaParts.push(`<span dir="ltr">${pct}%</span>`);
      }

      const progressHtml = isActive
        ? (t.status === "processing" || (t.total_bytes === 0 && t.progress <= 0.01)
            ? `<progress class="dl-progress" aria-label="${escapeAttr(t.title)}"></progress>`
            : `<progress class="dl-progress" max="100" value="${pct}" aria-label="${escapeAttr(t.title)}"></progress>`)
        : "";

      const noteHtml = t.note ? `<div class="dl-note">${escapeHtml(t.note)}</div>` : "";
      const errHtml = t.error ? `<div class="dl-err">${escapeHtml(t.error)}</div>` : "";

      const isThisTrack = playingTaskId === t.task_id;
      const isThisPlaying = isThisTrack && !mpAudio.paused;

      const actions = [];
      if (t.status === "downloading") {
        actions.push(`<button type="button" class="icon-btn-sm" data-act="pause" title="${isEn ? "Pause" : "إيقاف مؤقت"}" aria-label="${isEn ? "Pause" : "إيقاف مؤقت"}">${ICONS.pause}</button>`);
        actions.push(`<button type="button" class="icon-btn-sm" data-act="cancel" title="${isEn ? "Cancel" : "إلغاء"}" aria-label="${isEn ? "Cancel" : "إلغاء"}">${ICONS.close}</button>`);
      } else if (t.status === "paused" || t.status === "failed") {
        actions.push(`<button type="button" class="icon-btn-sm" data-act="resume" title="${isEn ? "Resume" : "استئناف"}" aria-label="${isEn ? "Resume" : "استئناف"}">${ICONS.play}</button>`);
        actions.push(`<button type="button" class="icon-btn-sm" data-act="remove" title="${isEn ? "Remove" : "حذف من القائمة"}" aria-label="${isEn ? "Remove" : "حذف"}">${ICONS.trash}</button>`);
      } else if (t.status === "completed") {
        if (t.output_path && isAudioFile(t.output_path, t.ext)) {
          const mCls = isThisPlaying ? " is-playing" : (isThisTrack ? " is-paused-track" : "");
          const mIcon = isThisPlaying ? EQ_BARS_HTML : ICONS.music;
          actions.push(`<button type="button" class="icon-btn-sm${mCls}" data-act="play" title="${isThisPlaying ? (isEn ? "Pause mini player" : "إيقاف مؤقت") : (isEn ? "Play in mini player" : "تشغيل في المشغل المصغّر")}" aria-label="${isEn ? "Play audio" : "تشغيل الصوت"}">${mIcon}</button>`);
        }
        actions.push(`<button type="button" class="icon-btn-sm" data-act="convert" title="${isEn ? "Convert format" : "تحويل الصيغة (دائرة ذكية)"}" aria-label="${isEn ? "Convert" : "تحويل الصيغة"}">${ICONS.swap}</button>`);
        actions.push(`<button type="button" class="icon-btn-sm" data-act="open" title="${isEn ? "Open file" : "تشغيل الملف"}" aria-label="${isEn ? "Open file" : "فتح الملف"}">${ICONS.play}</button>`);
        actions.push(`<button type="button" class="icon-btn-sm" data-act="folder" title="${isEn ? "Show in folder" : "عرض في المجلد"}" aria-label="${isEn ? "Open folder" : "عرض في المجلد"}">${ICONS.folder}</button>`);
        actions.push(`<button type="button" class="icon-btn-sm" data-act="remove" title="${isEn ? "Remove from list" : "إزالة من السجل"}" aria-label="${isEn ? "Remove" : "إزالة"}">${ICONS.close}</button>`);
      } else {
        actions.push(`<button type="button" class="icon-btn-sm" data-act="remove" title="${isEn ? "Remove" : "إزالة"}" aria-label="${isEn ? "Remove" : "إزالة"}">${ICONS.close}</button>`);
      }

      card.innerHTML = `
        <div class="dl-thumb-wrap">
          <img src="${escapeAttr(t.thumbnail_url || "logo.png")}" alt="" loading="lazy" />
          <span class="dl-ext-pill">${escapeHtml(t.ext || "mp4")}</span>
        </div>
        <div class="dl-main">
          <h2 class="dl-title" title="${escapeAttr(t.title)}">${escapeHtml(t.title)}</h2>
          <div class="dl-meta">${metaParts.join("")}</div>
          ${progressHtml}
          ${noteHtml}
          ${errHtml}
        </div>
        <div class="dl-actions">${actions.join("")}</div>
      `;

      card.querySelectorAll("[data-act]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const act = btn.dataset.act;
          try {
            if (act === "pause") await invoke("pause_task", { taskId: t.task_id });
            else if (act === "cancel") await invoke("cancel_task", { taskId: t.task_id });
            else if (act === "resume") await invoke("resume_task", { taskId: t.task_id });
            else if (act === "remove") {
              if (playingTaskId === t.task_id) $("mp-close").click();
              await invoke("remove_task", { taskId: t.task_id });
            } else if (act === "play") {
              if (playingTaskId === t.task_id && !mpEl.hidden) {
                if (mpAudio.paused) mpAudio.play().catch(() => {});
                else mpAudio.pause();
              } else {
                playInMiniPlayer(t);
              }
              return;
            } else if (act === "convert" && t.output_path) {
              await openWheelModal(t.output_path);
              return;
            } else if (act === "open" && t.output_path) {
              await invoke("open_file", { path: t.output_path });
              btn.classList.add("is-flash-ok");
              const prev = btn.innerHTML;
              btn.innerHTML = ICONS.check;
              setTimeout(() => {
                btn.classList.remove("is-flash-ok");
                if (btn.isConnected) btn.innerHTML = prev;
              }, 850);
              return;
            } else if (act === "folder") {
              await invoke("open_folder", { path: t.output_path || settings.download_dir });
              btn.classList.add("is-flash-blue");
              setTimeout(() => btn.classList.remove("is-flash-blue"), 650);
              return;
            }
            await pollTasks();
          } catch (e) {
            toast(String(e), "err");
          }
        });
      });

      dlListEl.appendChild(card);
    }
  }

  function isAudioFile(path, ext) {
    const e = (ext || path.split(".").pop() || "").toLowerCase();
    return ["mp3", "m4a", "ogg", "opus", "wav", "aac", "flac"].includes(e);
  }

  // ===== Mini Audio Player =====
  const mpEl = $("mini-player");
  const mpAudio = $("mp-audio");
  const mpPlayBtn = $("mp-play-btn");
  const mpSeek = $("mp-seek");

  function playInMiniPlayer(task) {
    if (!task.output_path) return;
    playingTaskId = task.task_id;
    $("mp-thumb").src = task.thumbnail_url || "logo.png";
    $("mp-title").textContent = task.title;
    $("mp-sub").textContent = `${task.author || "RustDrop"} • ${task.ext.toUpperCase()}`;
    mpAudio.src = convertFileSrc(task.output_path);
    mpEl.hidden = false;
    document.body.classList.add("has-mini-player");
    // Optimistically show Pause while starting playback, then sync definitively on events
    syncPlayerIcons(true);
    mpAudio.play()
      .then(() => syncPlayerIcons())
      .catch((e) => {
        syncPlayerIcons(false);
        toast(tr(`Could not play audio: ${e}`, `تعذّر تشغيل الصوت: ${e}`), "err");
      });
  }

  const MP_ICON_PLAY = `<svg viewBox="0 0 24 24" width="20" height="20" fill="#ffffff" aria-hidden="true"><path d="M8.5 5.3v13.4a.85.85 0 0 0 1.3.72l10.4-6.7a.85.85 0 0 0 0-1.44L9.8 4.58a.85.85 0 0 0-1.3.72z"/></svg>`;
  const MP_ICON_PAUSE = `<svg viewBox="0 0 24 24" width="20" height="20" fill="#ffffff" aria-hidden="true"><rect x="6.5" y="4.8" width="4.2" height="14.4" rx="1.5"/><rect x="13.3" y="4.8" width="4.2" height="14.4" rx="1.5"/></svg>`;
  let mpLastPlaying = null;

  function syncPlayerIcons(forcePlaying) {
    const playing = typeof forcePlaying === "boolean" ? forcePlaying : !mpAudio.paused;
    const icoSlot = $("mp-play-ico");
    if (mpPlayBtn) {
      mpPlayBtn.dataset.state = playing ? "playing" : "paused";
      const isEn = window.RD_I18N && window.RD_I18N.getLang() === "en";
      mpPlayBtn.setAttribute("aria-label", playing ? (isEn ? "Pause" : "إيقاف مؤقت") : (isEn ? "Play" : "تشغيل"));
    }
    if (icoSlot && (mpLastPlaying !== playing || !icoSlot.querySelector("svg"))) {
      icoSlot.innerHTML = playing ? MP_ICON_PAUSE : MP_ICON_PLAY;
    }
    const changed = mpLastPlaying !== playing;
    mpLastPlaying = playing;
    const thumb = $("mp-thumb");
    if (thumb) thumb.classList.toggle("spinning", playing && !mpEl.hidden);
    if (changed) renderDownloads();
  }

  mpPlayBtn.addEventListener("click", () => {
    if (mpAudio.paused) {
      syncPlayerIcons(true);
      mpAudio.play().then(() => syncPlayerIcons(true)).catch(() => syncPlayerIcons(false));
    } else {
      mpAudio.pause();
      syncPlayerIcons(false);
    }
  });
  mpAudio.addEventListener("play", () => syncPlayerIcons(true));
  mpAudio.addEventListener("playing", () => syncPlayerIcons(true));
  mpAudio.addEventListener("pause", () => syncPlayerIcons(false));
  mpAudio.addEventListener("ended", () => syncPlayerIcons(false));
  mpAudio.addEventListener("timeupdate", () => {
    if (Number.isFinite(mpAudio.duration) && mpAudio.duration > 0) {
      mpSeek.value = String((mpAudio.currentTime / mpAudio.duration) * 100);
      $("mp-time-cur").textContent = fmtDuration(mpAudio.currentTime);
      $("mp-time-dur").textContent = fmtDuration(mpAudio.duration);
    }
  });
  mpSeek.addEventListener("input", () => {
    if (Number.isFinite(mpAudio.duration) && mpAudio.duration > 0) {
      mpAudio.currentTime = (Number(mpSeek.value) / 100) * mpAudio.duration;
    }
  });
  $("mp-close").addEventListener("click", () => {
    mpAudio.pause();
    mpAudio.removeAttribute("src");
    mpAudio.load();
    mpEl.hidden = true;
    document.body.classList.remove("has-mini-player");
    playingTaskId = null;
    syncPlayerIcons(false);
  });

  // ===== Smart Radial Format Wheel (Shared Helper for Converter Tab & Modal) =====
  let lastConvOutput = "";

  function polarXY(r, deg) {
    const rad = ((deg - 90) * Math.PI) / 180;
    return [r * Math.cos(rad), r * Math.sin(rad)];
  }

  function makeWedgePath(rIn, rOut, a0, a1, gapDeg = 3.2) {
    const s = a0 + gapDeg / 2;
    const e = a1 - gapDeg / 2;
    const [x1, y1] = polarXY(rOut, s);
    const [x2, y2] = polarXY(rOut, e);
    const [x3, y3] = polarXY(rIn, e);
    const [x4, y4] = polarXY(rIn, s);
    const large = e - s > 180 ? 1 : 0;
    return `M ${x1.toFixed(2)} ${y1.toFixed(2)} A ${rOut} ${rOut} 0 ${large} 1 ${x2.toFixed(2)} ${y2.toFixed(2)} L ${x3.toFixed(2)} ${y3.toFixed(2)} A ${rIn} ${rIn} 0 ${large} 0 ${x4.toFixed(2)} ${y4.toFixed(2)} Z`;
  }

  function renderRadialWheel(opts) {
    const { groupEl, centerEl, badgeEl, subEl, progressEl, info, onDone } = opts;
    const svgNS = "http://www.w3.org/2000/svg";
    groupEl.innerHTML = "";
    const formats = info.formats || [];
    const defaultBadge = (info.ext || "FILE").toUpperCase();
    const defaultSub = (isEnLang() && /[\u0600-\u06FF]/.test(info.category_label || "")) ? "Choose format" : (info.category_label || tr("Choose format", "اختر صيغة"));
    let busy = false;

    const setCenter = (b, s, cls = "", isSvg = false) => {
      centerEl.className = `rd-wheel-center ${cls}`.trim();
      if (isSvg) {
        badgeEl.innerHTML = b;
      } else {
        badgeEl.textContent = b;
      }
      subEl.textContent = s;
    };

    if (!formats.length) {
      setCenter("!", tr("Unsupported", "غير مدعوم"), "err");
      return;
    }

    setCenter(defaultBadge, defaultSub);
    const step = 360 / formats.length;

    formats.forEach((fmt, i) => {
      const a0 = i * step;
      const a1 = a0 + step;
      const mid = (a0 + a1) / 2;

      const g = document.createElementNS(svgNS, "g");
      g.setAttribute("class", `rd-wedge${fmt.needs_ffmpeg ? " needs-ff" : ""}`);
      g.setAttribute("tabindex", "0");
      g.setAttribute("role", "button");
      g.setAttribute("aria-label", tr(`Convert to ${fmt.label}`, `تحويل إلى ${fmt.label}`));

      const p = document.createElementNS(svgNS, "path");
      p.setAttribute("d", makeWedgePath(63, 148, a0, a1, formats.length > 6 ? 3.2 : 4.2));
      g.appendChild(p);

      const [lx, ly] = polarXY(106, mid);
      const t = document.createElementNS(svgNS, "text");
      t.setAttribute("class", "w-lbl");
      t.setAttribute("x", lx.toFixed(2));
      t.setAttribute("y", (ly - (fmt.needs_ffmpeg ? 5 : 0)).toFixed(2));
      t.textContent = fmt.label;
      g.appendChild(t);

      if (fmt.needs_ffmpeg) {
        const sub = document.createElementNS(svgNS, "text");
        sub.setAttribute("class", "w-sub");
        sub.setAttribute("x", lx.toFixed(2));
        sub.setAttribute("y", (ly + 11).toFixed(2));
        sub.textContent = "FFmpeg";
        g.appendChild(sub);
      }

      const hoverIn = () => {
        if (!busy) setCenter(fmt.label, fmt.needs_ffmpeg ? tr("Requires FFmpeg", "يتطلب FFmpeg") : ((isEnLang() && /[\u0600-\u06FF]/.test(fmt.desc || "")) ? "Click to convert" : (fmt.desc || tr("Click to convert", "اضغط للتحويل"))));
      };
      const hoverOut = () => {
        if (!busy) setCenter(defaultBadge, defaultSub);
      };
      const runConvert = async () => {
        if (busy) return;
        busy = true;
        g.classList.add("active");
        progressEl.hidden = false;
        setCenter("...", tr(`Converting to ${fmt.label}`, `تحويل إلى ${fmt.label}`));
        try {
          const outPath = await invoke("convert_file", {
            path: info.path,
            targetFormat: fmt.ext,
          });
          progressEl.hidden = true;
          const outName = String(outPath).split(/[\\/]/).pop() || fmt.label;
          setCenter(ICONS.check, outName, "ok", true);
          lastConvOutput = String(outPath);
          toast(tr(`Converted: ${outName}`, `تم التحويل: ${outName}`), "ok");
          if (onDone) onDone(String(outPath));
        } catch (e) {
          progressEl.hidden = true;
          g.classList.remove("active");
          setCenter(ICONS.close, String(e).slice(0, 26), "err", true);
          toast(String(e), "err");
          busy = false;
          setTimeout(() => {
            if (!busy) setCenter(defaultBadge, defaultSub);
          }, 2600);
        }
      };

      g.addEventListener("mouseenter", hoverIn);
      g.addEventListener("focus", hoverIn);
      g.addEventListener("mouseleave", hoverOut);
      g.addEventListener("blur", hoverOut);
      g.addEventListener("click", runConvert);
      g.addEventListener("keydown", (ev) => {
        if (ev.key === "Enter" || ev.key === " ") {
          ev.preventDefault();
          runConvert();
        }
      });

      groupEl.appendChild(g);
    });
  }

  // Converter Tab Picker
  async function loadFileIntoConverter(filePath) {
    try {
      const info = await invoke("inspect_file", { path: filePath });
      $("conv-file-chip").hidden = false;
      $("conv-file-name").textContent = info.file_name;
      $("conv-file-meta").textContent = `${info.category_label} • ${fmtBytes(info.size_bytes)}`;
      $("conv-result-bar").hidden = true;
      renderRadialWheel({
        groupEl: $("inline-wedges-group"),
        centerEl: $("inline-wheel-center"),
        badgeEl: $("inline-center-badge"),
        subEl: $("inline-center-sub"),
        progressEl: $("inline-progress-ring"),
        info,
        onDone: (outPath) => {
          $("conv-result-text").textContent = tr(`Saved: ${outPath.split(/[\\/]/).pop()}`, `تم الحفظ: ${outPath.split(/[\\/]/).pop()}`);
          $("conv-result-bar").hidden = false;
        },
      });
    } catch (e) {
      toast(String(e), "err");
    }
  }

  $("btn-conv-pick").addEventListener("click", async () => {
    try {
      if (!tauriDialog || !tauriDialog.open) {
        toast(tr("File picker unavailable", "منتقي الملفات غير متاح"), "err");
        return;
      }
      const picked = await tauriDialog.open({
        multiple: false,
        title: tr("Choose a file to convert with RustDrop", "اختر أي ملف لتحويل صيغته بـ RustDrop"),
      });
      if (typeof picked === "string" && picked.trim()) {
        await loadFileIntoConverter(picked);
      }
    } catch (e) {
      toast(String(e), "err");
    }
  });

  $("btn-conv-open-folder").addEventListener("click", () => {
    if (lastConvOutput) {
      invoke("open_folder", { path: lastConvOutput }).catch((e) => toast(String(e), "err"));
    }
  });

  // In-App Wheel Modal (from completed downloads)
  const wheelDialog = $("wheel-dialog");
  $("wheel-modal-close").addEventListener("click", () => wheelDialog.close());

  async function openWheelModal(filePath) {
    try {
      const info = await invoke("inspect_file", { path: filePath });
      $("modal-wheel-file").textContent = info.file_name;
      renderRadialWheel({
        groupEl: $("modal-wedges-group"),
        centerEl: $("modal-wheel-center"),
        badgeEl: $("modal-center-badge"),
        subEl: $("modal-center-sub"),
        progressEl: $("modal-progress-ring"),
        info,
        onDone: () => {
          setTimeout(() => wheelDialog.close(), 1100);
        },
      });
      if (!wheelDialog.open) wheelDialog.showModal();
    } catch (e) {
      toast(String(e), "err");
    }
  }

  // Windows Explorer Context Menu Toggle
  const ctxToggle = $("setting-context-menu");
  if (ctxToggle) {
    ctxToggle.addEventListener("change", async (e) => {
      try {
        const enabled = await invoke("set_context_menu_enabled", { enabled: e.target.checked });
        ctxToggle.checked = Boolean(enabled);
        toast(enabled ? tr("Windows Explorer context menu enabled", "تم تفعيل قائمة كليك يمين في Windows") : tr("Windows Explorer context menu disabled", "تم تعطيل قائمة كليك يمين"), "ok");
      } catch (err) {
        e.target.checked = !e.target.checked;
        toast(String(err), "err");
      }
    });
  }

  // ===== FFmpeg One-Click Installer Modal =====
  const ffDialog = $("ffmpeg-dialog");
  let ffOptions = [];
  let ffSelectedVariant = "essentials";
  let ffPollTimer = null;

  function renderFfmpegOptions() {
    const listEl = $("ff-options-list");
    listEl.innerHTML = "";
    for (const opt of ffOptions) {
      const card = document.createElement("button");
      card.type = "button";
      card.setAttribute("role", "radio");
      const active = opt.id === ffSelectedVariant;
      card.setAttribute("aria-checked", String(active));
      card.className = `ff-card${active ? " selected" : ""}`;
      card.innerHTML = `
        <div class="ff-card-top">
          <div class="ff-card-title-wrap">
            <span class="ff-card-title">${escapeHtml(opt.title)}</span>
            <span class="ff-badge${opt.recommended ? " rec" : ""}">${escapeHtml(opt.badge)}</span>
          </div>
          <span class="ff-size-pill" dir="ltr">${escapeHtml(opt.download_size)}</span>
        </div>
        <p class="ff-card-desc">${escapeHtml(opt.description)}</p>
        <span class="ff-card-source">${escapeHtml(opt.source_label)}</span>
      `;
      card.addEventListener("click", () => {
        ffSelectedVariant = opt.id;
        $("ff-footer-note").textContent = opt.id === "winget"
          ? tr("Installs FFmpeg system-wide on Windows using winget.", "يثبّت FFmpeg على نظام Windows بالكامل عبر أداة winget الرسمية.")
          : tr("Stored inside RustDrop's app data folder without affecting your system.", "يُحفظ داخل مجلد بيانات RustDrop فقط دون التأثير على نظامك.");
        renderFfmpegOptions();
      });
      listEl.appendChild(card);
    }
  }

  function stopFfPoll() {
    if (ffPollTimer) {
      clearInterval(ffPollTimer);
      ffPollTimer = null;
    }
  }

  async function syncFfInstallState() {
    try {
      const st = await invoke("get_ffmpeg_install_state");
      const running = st.status === "downloading" || st.status === "extracting" || st.status === "installing_winget";
      $("ff-progress-box").hidden = st.status === "idle";
      $("btn-ff-start").disabled = running;
      $("btn-ff-cancel").hidden = st.status !== "downloading";
      $("ff-prog-msg").textContent = st.message || "";

      const bar = $("ff-progress-bar");
      if (st.status === "installing_winget" || st.status === "extracting" || (st.status === "downloading" && st.total_bytes === 0)) {
        bar.removeAttribute("value");
        $("ff-prog-stats").textContent = st.status === "extracting" ? tr("Extracting...", "استخراج...") : "";
      } else {
        const pct = Math.min(100, Math.round((st.progress || 0) * 100));
        bar.value = pct;
        $("ff-prog-stats").textContent = `${pct}%`;
      }

      if (st.status === "downloading" && st.total_bytes > 0) {
        $("ff-prog-speed").textContent = `${fmtBytes(st.downloaded_bytes)} / ${fmtBytes(st.total_bytes)}${st.speed_bps > 0 ? ` • ${fmtSpeed(st.speed_bps)}` : ""}`;
      } else {
        $("ff-prog-speed").textContent = "";
      }

      if (st.status === "completed") {
        stopFfPoll();
        await refreshDesktopInfo();
        toast(tr("FFmpeg installed successfully", "تم تثبيت FFmpeg بنجاح!"), "ok");
        setTimeout(() => {
          if (ffDialog.open) ffDialog.close();
        }, 900);
      } else if (st.status === "failed" || st.status === "cancelled") {
        stopFfPoll();
      }
    } catch (_) {}
  }

  async function openFfmpegDialog() {
    if (!hasTauri) return;
    try {
      ffOptions = await invoke("get_ffmpeg_options");
      renderFfmpegOptions();
      await syncFfInstallState();
      if (!ffDialog.open) ffDialog.showModal();
      const cur = await invoke("get_ffmpeg_install_state");
      if (cur.status === "downloading" || cur.status === "extracting" || cur.status === "installing_winget") {
        stopFfPoll();
        ffPollTimer = setInterval(syncFfInstallState, 320);
      }
    } catch (e) {
      toast(String(e), "err");
    }
  }

  $("ff-close").addEventListener("click", () => {
    stopFfPoll();
    ffDialog.close();
  });
  ffDialog.addEventListener("close", stopFfPoll);

  if ($("btn-install-ffmpeg")) $("btn-install-ffmpeg").addEventListener("click", openFfmpegDialog);
  if ($("btn-sidebar-ffmpeg")) $("btn-sidebar-ffmpeg").addEventListener("click", openFfmpegDialog);

  $("btn-ff-start").addEventListener("click", async () => {
    try {
      await invoke("start_ffmpeg_install", { variant: ffSelectedVariant });
      $("ff-progress-box").hidden = false;
      $("btn-ff-start").disabled = true;
      stopFfPoll();
      await syncFfInstallState();
      ffPollTimer = setInterval(syncFfInstallState, 320);
    } catch (e) {
      toast(String(e), "err");
    }
  });

  $("btn-ff-cancel").addEventListener("click", async () => {
    await invoke("cancel_ffmpeg_install").catch(() => {});
  });

  if ($("btn-remove-ffmpeg")) {
    $("btn-remove-ffmpeg").addEventListener("click", async () => {
      try {
        await invoke("remove_managed_ffmpeg");
        await refreshDesktopInfo();
        toast(tr("Downloaded FFmpeg removed", "تمت إزالة FFmpeg المحمّل"), "ok");
      } catch (e) {
        toast(String(e), "err");
      }
    });
  }

  // ===== BitTorrent Controller (Pure-Rust librqbit + Smart Low-Upload) =====
  let torrents = [];
  let torrentReady = false;
  let torrentSettings = {
    upload_limit_kbps: 200,
    download_limit_kbps: 0,
    stop_seeding_on_complete: true,
    max_active_torrents: 2,
    boost_trackers: true,
    output_dir: "",
    state_dir: "",
  };
  let tpMode = "add"; // "add" | "edit"
  let tpSource = "";
  let tpEditId = null;
  let tpFiles = [];
  let tpSelected = new Set();
  let tpSearchQuery = "";
  let tpExtFilter = "all";
  let tdPendingId = null;
  let pollTorrentsInFlight = false;
  let lastTorrentRenderKey = "";

  const tpDialog = $("torrent-preview-dialog");
  const tdDialog = $("torrent-delete-dialog");
  const trInput = $("torrent-input");
  const trError = $("torrent-error");

  function syncTorrentPolicyPill() {
    const pill = $("torrent-policy-pill");
    if (!pill) return;
    const tFn = window.RD_I18N ? window.RD_I18N.t : (k) => k;
    const upTxt = torrentSettings.upload_limit_kbps > 0
      ? `${torrentSettings.upload_limit_kbps} KB/s`
      : tFn("tr_unlimited");
    const stopTxt = torrentSettings.stop_seeding_on_complete ? ` • ${tFn("tr_stop_100_badge")}` : "";
    pill.textContent = `${tFn("tr_smart_upload")}: ${upTxt}${stopTxt}`;
  }

  function syncTorrentSettingsUI() {
    if ($("tr-upload-limit")) $("tr-upload-limit").value = String(torrentSettings.upload_limit_kbps ?? 200);
    if ($("tr-download-limit")) $("tr-download-limit").value = String(torrentSettings.download_limit_kbps ?? 0);
    if ($("tr-max-active")) $("tr-max-active").value = String(torrentSettings.max_active_torrents ?? 2);
    if ($("tr-stop-seeding")) $("tr-stop-seeding").checked = Boolean(torrentSettings.stop_seeding_on_complete);
    if ($("tr-boost-trackers")) $("tr-boost-trackers").checked = torrentSettings.boost_trackers !== false;
    syncTorrentPolicyPill();
  }

  async function loadTorrentSettings() {
    if (!hasTauri) return;
    try {
      const cfg = await invoke("torrent_get_settings");
      if (cfg && typeof cfg === "object") {
        torrentSettings = { ...torrentSettings, ...cfg };
        syncTorrentSettingsUI();
      }
    } catch (_) {}
  }

  async function ensureTorrentReady() {
    if (!hasTauri || torrentReady) return;
    try {
      const saved = await invoke("torrent_init");
      torrentReady = true;
      if (saved && typeof saved === "object") {
        torrentSettings = { ...torrentSettings, ...saved };
        syncTorrentSettingsUI();
      }
      await pollTorrents();
    } catch (e) {
      if (trError) {
        trError.textContent = String(e);
        trError.hidden = false;
      }
    }
  }

  function localizeTorrentState(state, fallback) {
    switch (state) {
      case "initializing": return tr("Checking...", "جاري الفحص...");
      case "downloading": return tr("Downloading", "جاري التحميل");
      case "completed": return tr("Completed", "مكتمل (إيقاف الرفع)");
      case "seeding": return tr("Seeding", "مكتمل (مشاركة)");
      case "queued": return tr("Queued", "في الانتظار");
      case "paused": return tr("Paused", "متوقف مؤقتاً");
      case "error": return tr("Error", "خطأ");
      default: return isEnLang() && /[\u0600-\u06FF]/.test(fallback || "") ? (state || "Preparing") : (fallback || state || "Preparing");
    }
  }

  async function pollTorrents(forceRender = false) {
    if (!hasTauri || !torrentReady || (pollTorrentsInFlight && !forceRender)) return;
    if (pollTorrentsInFlight) return;
    pollTorrentsInFlight = true;
    try {
      const list = await invoke("torrent_list");
      if (Array.isArray(list)) {
        torrents = list;
        const activeTr = torrents.filter((t) => t.state === "downloading" || t.state === "initializing").length;
        const badge = $("nav-torrent-badge");
        if (badge) {
          badge.textContent = String(activeTr);
          badge.hidden = activeTr === 0;
        }
        const pauseAllBtn = $("btn-torrent-pause-all");
        if (pauseAllBtn) pauseAllBtn.hidden = activeTr === 0;
        if (views.torrent && !views.torrent.hidden) renderTorrents(forceRender);
      }
    } catch (e) {
      console.error("[RustDrop] pollTorrents failed:", e);
      if (trError && views.torrent && !views.torrent.hidden) {
        trError.textContent = String(e);
        trError.hidden = false;
      }
    } finally {
      pollTorrentsInFlight = false;
    }
  }

  function makeSparklineSvg(samples) {
    if (!Array.isArray(samples) || samples.length < 2) return "";
    const maxVal = Math.max(...samples, 1);
    if (samples.every((v) => v <= 0)) return "";
    const w = 240;
    const h = 22;
    const step = w / Math.max(samples.length - 1, 1);
    const pts = samples.map((v, i) => {
      const x = (i * step).toFixed(1);
      const y = (h - 2.5 - (v / maxVal) * (h - 5.5)).toFixed(1);
      return `${x},${y}`;
    }).join(" ");
    const areaPts = `0,${h} ${pts} ${w},${h}`;
    return `<div class="tr-spark-wrap" aria-hidden="true">
      <svg class="tr-sparkline" viewBox="0 0 ${w} ${h}" preserveAspectRatio="none">
        <defs>
          <linearGradient id="rdSparkGrad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="#ff5e3a" stop-opacity="0.28"/>
            <stop offset="100%" stop-color="#ff5e3a" stop-opacity="0.02"/>
          </linearGradient>
        </defs>
        <polygon points="${areaPts}" fill="url(#rdSparkGrad)" />
        <polyline points="${pts}" fill="none" stroke="#ff5e3a" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round" />
      </svg>
    </div>`;
  }

  function torrentRenderKey(list) {
    const lang = isEnLang() ? "en" : "ar";
    return lang + "|" + list.map((it) => [
      it.id,
      it.state,
      it.force_started ? 1 : 0,
      it.finished ? 1 : 0,
      it.downloaded_bytes,
      it.total_bytes,
      it.uploaded_bytes,
      it.down_speed_bps,
      it.up_speed_bps,
      it.peers_live,
      it.peers_seen,
      it.eta_seconds,
      it.file_count || (Array.isArray(it.files) ? it.files.length : 0),
      it.primary_file_path || "",
      it.error || "",
      Array.isArray(it.speed_history) ? it.speed_history.join(",") : "",
    ].join(":")).join(";");
  }

  function renderTorrents(force = false) {
    const listEl = $("torrent-list");
    const emptyEl = $("torrent-empty");
    if (!listEl || !emptyEl) return;
    const key = torrentRenderKey(torrents);
    if (!force && key === lastTorrentRenderKey) return;
    lastTorrentRenderKey = key;

    listEl.innerHTML = "";
    emptyEl.hidden = torrents.length > 0;
    if (torrents.length === 0) return;

    for (const item of torrents) {
      const card = document.createElement("article");
      card.className = "tr-card glass-panel";
      const pct = Math.min(100, Math.max(0, Math.round((item.progress || 0) * 100)));
      const badgeCls = item.state === "completed" ? "done" : (item.state === "error" ? "err" : (item.force_started ? "forced" : ""));
      const stateCls = item.state === "completed"
        ? "ok"
        : (item.state === "error"
          ? "err"
          : (item.state === "queued"
            ? "tr-state-queued"
            : (item.state === "seeding" ? "tr-state-seeding" : (item.state === "downloading" ? "work" : ""))));

      const stateTxt = localizeTorrentState(item.state, item.state_label);
      const meta = [
        `<span class="phase-badge ${stateCls}">${escapeHtml(stateTxt)}${item.force_started ? ` ${ICONS.boltSm}` : ""}</span>`,
      ];
      if (item.total_bytes > 0) {
        meta.push(`<span dir="ltr">${escapeHtml(`${fmtBytes(item.downloaded_bytes)} / ${fmtBytes(item.total_bytes)}`)}</span>`);
      }
      if (item.down_speed_bps > 0) {
        meta.push(`<span class="tr-speed-chip down" dir="ltr">${ICONS.arrowDown} ${escapeHtml(fmtSpeed(item.down_speed_bps))}</span>`);
      } else if (item.state === "downloading") {
        const idleTxt = item.peers_live > 0 ? "0 B/s" : tr("Connecting...", "جاري الاتصال...");
        meta.push(`<span class="tr-speed-chip down" dir="${item.peers_live > 0 ? "ltr" : "auto"}">${ICONS.arrowDown} ${escapeHtml(idleTxt)}</span>`);
      }
      if (item.up_speed_bps > 0) {
        meta.push(`<span class="tr-speed-chip up" dir="ltr">${ICONS.arrowUp} ${escapeHtml(fmtSpeed(item.up_speed_bps))}</span>`);
      }
      if (item.uploaded_bytes > 0) {
        const upLbl = window.RD_I18N ? window.RD_I18N.t("tr_uploaded") : tr("Uploaded", "مرفوع");
        meta.push(`<span>${upLbl} <span dir="ltr">${escapeHtml(fmtBytes(item.uploaded_bytes))}</span></span>`);
      }
      if (item.peers_live > 0 || item.peers_seen > 0) {
        meta.push(`<span dir="ltr">${item.peers_live}/${item.peers_seen} peers</span>`);
      }
      if (item.state === "downloading" && item.eta_seconds > 0) {
        const etaLbl = window.RD_I18N ? window.RD_I18N.t("tr_eta") : tr("ETA", "متبقٍ");
        meta.push(`<span>${etaLbl} ${escapeHtml(fmtEta(item.eta_seconds))}</span>`);
      }
      meta.push(`<span class="tr-pct" dir="ltr">${pct}%</span>`);

      const progHtml = item.state === "initializing"
        ? `<progress class="dl-progress" aria-label="${tr("Checking", "جاري فحص")} ${escapeAttr(item.name)}"></progress>`
        : `<progress class="dl-progress" max="100" value="${pct}" aria-label="${tr("Progress", "تقدّم")} ${escapeAttr(item.name)}"></progress>`;

      const sparkHtml = makeSparklineSvg(item.speed_history);
      const errHtml = item.error ? `<div class="dl-err">${escapeHtml(item.error)}</div>` : "";

      const isActive = item.state === "downloading" || item.state === "seeding" || item.state === "initializing";
      const fileCount = Number(item.file_count || (Array.isArray(item.files) ? item.files.length : 0));
      const actions = [];
      if (item.finished && item.primary_file_path) {
        actions.push(`<button type="button" class="icon-btn-sm" data-tr-act="open-file" title="${tr("Open completed file", "تشغيل/فتح الملف المكتمل")}" aria-label="${tr("Open file", "فتح الملف")}">${ICONS.play}</button>`);
      } else if (isActive) {
        actions.push(`<button type="button" class="icon-btn-sm" data-tr-act="pause" title="${tr("Pause", "إيقاف مؤقت")}" aria-label="${tr("Pause", "إيقاف مؤقت")}">${ICONS.pause}</button>`);
      } else {
        actions.push(`<button type="button" class="icon-btn-sm" data-tr-act="resume" title="${tr("Resume", "استئناف")}" aria-label="${tr("Resume", "استئناف")}">${ICONS.play}</button>`);
      }
      actions.push(`<button type="button" class="icon-btn-sm${item.force_started ? " tr-forced-active" : ""}" data-tr-act="force" title="${item.force_started ? tr("Stop Force Start", "إيقاف البدء الإجباري") : tr("Force Start", "بدء إجباري")}" aria-label="${tr("Force Start", "بدء إجباري")}">${ICONS.bolt}</button>`);
      if (fileCount > 0) {
        actions.push(`<button type="button" class="icon-btn-sm" data-tr-act="files" title="${tr("Edit selected files", "تعديل الملفات المحددة")}" aria-label="${tr("Edit files", "تعديل الملفات")}">${ICONS.files}</button>`);
      }
      actions.push(`<button type="button" class="icon-btn-sm" data-tr-act="folder" title="${tr("Open folder", "فتح المجلد")}" aria-label="${tr("Open folder", "فتح المجلد")}">${ICONS.folder}</button>`);
      actions.push(`<button type="button" class="icon-btn-sm" data-tr-act="delete" title="${tr("Remove torrent", "حذف التورنت")}" aria-label="${tr("Remove torrent", "حذف التورنت")}">${ICONS.trash}</button>`);

      card.innerHTML = `
        <div class="tr-icon-badge ${badgeCls}" aria-hidden="true">${item.finished ? ICONS.check : "P2P"}</div>
        <div class="dl-main">
          <h2 class="dl-title" title="${escapeAttr(item.name)}">${escapeHtml(item.name)}</h2>
          <div class="dl-meta">${meta.join("")}</div>
          ${progHtml}
          ${sparkHtml}
          ${errHtml}
        </div>
        <div class="dl-actions">${actions.join("")}</div>
      `;

      card.querySelectorAll("[data-tr-act]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const act = btn.dataset.trAct;
          try {
            if (act === "open-file" && item.primary_file_path) {
              btn.classList.add("is-flash-ok");
              const oldHtml = btn.innerHTML;
              btn.innerHTML = ICONS.check;
              setTimeout(() => { btn.classList.remove("is-flash-ok"); btn.innerHTML = oldHtml; }, 900);
              await invoke("open_file", { path: item.primary_file_path });
            } else if (act === "pause") {
              btn.disabled = true;
              item.state = "paused";
              item.down_speed_bps = 0;
              item.up_speed_bps = 0;
              renderTorrents(true);
              await invoke("torrent_pause", { id: item.id });
            } else if (act === "resume") {
              btn.disabled = true;
              item.state = "downloading";
              renderTorrents(true);
              await invoke("torrent_resume", { id: item.id, forceStart: false });
            } else if (act === "force") {
              btn.disabled = true;
              if (item.force_started && isActive) {
                item.state = "paused";
                item.force_started = false;
                renderTorrents(true);
                await invoke("torrent_pause", { id: item.id });
                toast(tr("Force Start stopped", "تم إيقاف الوضع الإجباري"), "info");
              } else {
                item.state = "downloading";
                item.force_started = true;
                renderTorrents(true);
                await invoke("torrent_resume", { id: item.id, forceStart: true });
                toast(tr("Force Start enabled", "تم تفعيل البدء الإجباري (Force Start)"), "ok");
              }
            } else if (act === "files") {
              await openTorrentEditDialog(item);
            } else if (act === "folder") {
              btn.classList.add("is-flash-blue");
              setTimeout(() => btn.classList.remove("is-flash-blue"), 850);
              await invoke("open_folder", { path: item.primary_file_path || item.output_folder || settings.download_dir });
            } else if (act === "delete") {
              openTorrentDeleteDialog(item);
            }
            if (act !== "open-file" && act !== "folder" && act !== "files") await pollTorrents(true);
          } catch (e) {
            btn.disabled = false;
            toast(String(e), "err");
            await pollTorrents(true);
          }
        });
      });

      listEl.appendChild(card);
    }
  }

  function fileExtOf(name) {
    const idx = String(name || "").lastIndexOf(".");
    if (idx <= 0 || idx === name.length - 1) return "";
    return name.slice(idx + 1).toLowerCase();
  }

  function filteredTpFiles() {
    const q = tpSearchQuery.trim().toLowerCase();
    return tpFiles.filter((f) => {
      if (tpExtFilter !== "all" && fileExtOf(f.name) !== tpExtFilter) return false;
      if (q && !(f.name || "").toLowerCase().includes(q) && !(f.path || "").toLowerCase().includes(q)) {
        return false;
      }
      return true;
    });
  }

  function renderTpExtChips() {
    const box = $("tp-ext-chips");
    if (!box) return;
    const counts = new Map();
    for (const f of tpFiles) {
      const ext = fileExtOf(f.name);
      if (ext && ext.length <= 6) counts.set(ext, (counts.get(ext) || 0) + 1);
    }
    const top = [...counts.entries()].sort((a, b) => b[1] - a[1]).slice(0, 7);
    box.innerHTML = "";
    if (top.length <= 1) return;

    const addChip = (ext, label) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = `ext-chip${tpExtFilter === ext ? " active" : ""}`;
      b.textContent = label;
      b.addEventListener("click", () => {
        tpExtFilter = ext;
        renderTpExtChips();
        renderTpFiles();
      });
      box.appendChild(b);
    };
    addChip("all", tr(`All (${tpFiles.length})`, `الكل (${tpFiles.length})`));
    for (const [ext, n] of top) addChip(ext, `.${ext} (${n})`);
  }

  function updateTpSummary() {
    let bytes = 0;
    for (const f of tpFiles) {
      if (tpSelected.has(f.index)) bytes += (f.size_bytes || 0);
    }
    $("tp-summary").textContent = tr(`${tpSelected.size} / ${tpFiles.length} files selected • ${fmtBytes(bytes)}`, `تم تحديد ${tpSelected.size} / ${tpFiles.length} ملف • ${fmtBytes(bytes)}`);
    $("btn-tp-confirm").disabled = tpSelected.size === 0;
  }

  function renderTpFiles() {
    const box = $("tp-files-list");
    box.innerHTML = "";
    const visible = filteredTpFiles();
    if (visible.length === 0) {
      box.innerHTML = `<div class="qd-note" style="text-align:center;padding:18px;">${tr("No files match your search.", "لا توجد ملفات مطابقة للبحث.")}</div>`;
      updateTpSummary();
      return;
    }
    for (const f of visible) {
      const row = document.createElement("label");
      row.className = "tr-file-row";
      const checked = tpSelected.has(f.index);
      const progNote = f.downloaded_bytes > 0 && f.size_bytes > 0
        ? ` • ${Math.min(100, Math.round((f.downloaded_bytes / f.size_bytes) * 100))}%`
        : "";
      row.innerHTML = `
        <input type="checkbox" ${checked ? "checked" : ""} />
        <div class="tr-file-info">
          <strong dir="ltr">${escapeHtml(f.name)}</strong>
          <span dir="ltr">${escapeHtml(f.path)}${escapeHtml(progNote)}</span>
        </div>
        <span class="tr-file-size" dir="ltr">${escapeHtml(fmtBytes(f.size_bytes))}</span>
      `;
      row.querySelector("input").addEventListener("change", (e) => {
        if (e.target.checked) tpSelected.add(f.index);
        else tpSelected.delete(f.index);
        updateTpSummary();
      });
      box.appendChild(row);
    }
    updateTpSummary();
  }

  function openTorrentPreviewDialog(preview) {
    tpMode = "add";
    tpSource = preview.source;
    tpEditId = null;
    tpFiles = Array.isArray(preview.files) ? preview.files : [];
    tpSelected = new Set(tpFiles.map((f) => f.index));
    tpSearchQuery = "";
    tpExtFilter = "all";
    if ($("tp-search")) $("tp-search").value = "";
    $("tp-title").textContent = preview.name || tr("Select Torrent Files", "اختيار ملفات التورنت");
    $("tp-subtitle").textContent = `${tpFiles.length} ${tr("files", "ملف")} • ${fmtBytes(preview.total_bytes)}`;
    $("tp-hash-badge").textContent = (preview.info_hash || "").slice(0, 16);
    $("tp-force-row").hidden = false;
    $("tp-force-start").checked = false;
    $("btn-tp-confirm-label").textContent = tr("Start Download", "بدء التحميل");
    renderTpExtChips();
    renderTpFiles();
    if (!tpDialog.open) tpDialog.showModal();
  }

  async function openTorrentEditDialog(item) {
    tpMode = "edit";
    tpSource = "";
    tpEditId = item.id;
    let fileList = Array.isArray(item.files) ? item.files : [];
    if (fileList.length === 0 && hasTauri) {
      const fetched = await invoke("torrent_get_files", { id: item.id });
      fileList = Array.isArray(fetched) ? fetched : [];
    }
    tpFiles = fileList;
    tpSelected = new Set(tpFiles.filter((f) => f.selected !== false).map((f) => f.index));
    if (tpSelected.size === 0) tpSelected = new Set(tpFiles.map((f) => f.index));
    tpSearchQuery = "";
    tpExtFilter = "all";
    if ($("tp-search")) $("tp-search").value = "";
    $("tp-title").textContent = tr(`Edit files: ${item.name}`, `تعديل ملفات: ${item.name}`);
    $("tp-subtitle").textContent = `${tpFiles.length} ${tr("files", "ملف")} • ${fmtBytes(item.total_bytes)}`;
    $("tp-hash-badge").textContent = (item.info_hash || "").slice(0, 16);
    $("tp-force-row").hidden = true;
    $("btn-tp-confirm-label").textContent = tr("Save Selection", "حفظ الملفات المحددة");
    renderTpExtChips();
    renderTpFiles();
    if (!tpDialog.open) tpDialog.showModal();
  }

  function openTorrentDeleteDialog(item) {
    tdPendingId = item.id;
    $("td-name").textContent = item.name;
    $("td-delete-files").checked = false;
    if (!tdDialog.open) tdDialog.showModal();
  }

  function setTorrentInspecting(loading) {
    const btn = $("btn-inspect-torrent");
    if (!btn) return;
    btn.disabled = loading;
    btn.querySelector(".btn-spinner").hidden = !loading;
    $("btn-inspect-torrent-label").textContent = loading ? tr("Fetching metadata...", "جاري جلب الملفات...") : tr("Inspect Torrent", "فحص التورنت");
  }

  async function inspectTorrent(source) {
    if (!trError) return;
    trError.hidden = true;
    if (!source || !source.trim()) {
      trError.textContent = tr("Enter a magnet link or choose a .torrent file first.", "يرجى إدخال رابط magnet أو اختيار ملف .torrent أولاً.");
      trError.hidden = false;
      return;
    }
    setTorrentInspecting(true);
    try {
      await ensureTorrentReady();
      const preview = await invoke("torrent_inspect", { source: source.trim() });
      torrentReady = true;
      openTorrentPreviewDialog(preview);
    } catch (e) {
      trError.textContent = String(e);
      trError.hidden = false;
    } finally {
      setTorrentInspecting(false);
    }
  }

  if (trInput) {
    trInput.addEventListener("input", () => {
      $("btn-clear-torrent").hidden = trInput.value.trim().length === 0;
      trError.hidden = true;
    });
    $("btn-clear-torrent").addEventListener("click", () => {
      trInput.value = "";
      $("btn-clear-torrent").hidden = true;
      trError.hidden = true;
      trInput.focus();
    });
    $("btn-paste-torrent").addEventListener("click", async () => {
      try {
        const text = (await navigator.clipboard.readText())?.trim() || "";
        if (text) {
          trInput.value = text;
          $("btn-clear-torrent").hidden = false;
          if (/^magnet:\?/i.test(text)) inspectTorrent(text);
        } else {
          toast(tr("Clipboard is empty", "الحافظة فارغة"), "info");
        }
      } catch (_) {
        toast(tr("Press Ctrl+V to paste the link", "اضغط Ctrl+V للصق الرابط"), "info");
        trInput.focus();
      }
    });
    $("btn-pick-torrent").addEventListener("click", async () => {
      try {
        if (!tauriDialog || !tauriDialog.open) return toast(tr("File picker unavailable", "منتقي الملفات غير متاح"), "err");
        const picked = await tauriDialog.open({
          multiple: false,
          filters: [{ name: "BitTorrent", extensions: ["torrent"] }],
          title: tr("Select a .torrent file", "اختر ملف .torrent"),
        });
        if (typeof picked === "string" && picked.trim()) {
          trInput.value = picked;
          $("btn-clear-torrent").hidden = false;
          await inspectTorrent(picked);
        }
      } catch (e) {
        toast(String(e), "err");
      }
    });
    $("torrent-form").addEventListener("submit", (e) => {
      e.preventDefault();
      inspectTorrent(trInput.value.trim());
    });
    $("btn-torrent-settings-jump").addEventListener("click", () => {
      switchView("settings");
      switchSettingsTab("torrent");
    });
  }

  if ($("btn-torrent-pause-all")) {
    $("btn-torrent-pause-all").addEventListener("click", async () => {
      try {
        const n = await invoke("torrent_pause_all");
        toast(tr(`Paused ${n || 0} torrent task(s)`, `تم إيقاف ${n || 0} مهمة تورنت مؤقتاً`), "info");
        await pollTorrents();
      } catch (e) {
        toast(String(e), "err");
      }
    });
  }

  if ($("tp-search")) {
    $("tp-search").addEventListener("input", (e) => {
      tpSearchQuery = e.target.value || "";
      renderTpFiles();
    });
  }

  $("tp-close").addEventListener("click", () => tpDialog.close());
  $("btn-tp-select-all").addEventListener("click", () => {
    for (const f of filteredTpFiles()) tpSelected.add(f.index);
    renderTpFiles();
  });
  $("btn-tp-deselect-all").addEventListener("click", () => {
    for (const f of filteredTpFiles()) tpSelected.delete(f.index);
    renderTpFiles();
  });
  $("btn-tp-confirm").addEventListener("click", async () => {
    if (tpSelected.size === 0) return;
    const onlyFiles = [...tpSelected].sort((a, b) => a - b);
    $("btn-tp-confirm").disabled = true;
    try {
      if (tpMode === "edit" && tpEditId !== null) {
        await invoke("torrent_update_files", { id: tpEditId, onlyFiles });
        toast(tr("File selection updated", "تم تحديث الملفات المحددة"), "ok");
      } else {
        const forceStart = Boolean($("tp-force-start").checked);
        await invoke("torrent_add", {
          source: tpSource,
          outputDir: null,
          onlyFiles,
          forceStart,
        });
        toast(forceStart ? tr("Torrent force-started", "بدأ التورنت فوراً (Force Start)!") : tr("Torrent added", "تمت إضافة التورنت بنجاح!"), "ok");
      }
      tpDialog.close();
      await pollTorrents();
    } catch (e) {
      toast(String(e), "err");
    } finally {
      $("btn-tp-confirm").disabled = false;
    }
  });

  $("td-close").addEventListener("click", () => tdDialog.close());
  $("btn-td-cancel").addEventListener("click", () => tdDialog.close());
  $("btn-td-confirm").addEventListener("click", async () => {
    if (tdPendingId === null) return;
    const deleteFiles = Boolean($("td-delete-files").checked);
    try {
      await invoke("torrent_delete", { id: tdPendingId, deleteFiles });
      toast(deleteFiles ? tr("Torrent and files deleted", "تم حذف التورنت وملفاته") : tr("Torrent removed from list", "تم حذف التورنت من القائمة"), "ok");
      tdDialog.close();
      tdPendingId = null;
      await pollTorrents();
    } catch (e) {
      toast(String(e), "err");
    }
  });

  if ($("btn-save-torrent-settings")) {
    $("btn-save-torrent-settings").addEventListener("click", async () => {
      const next = {
        ...torrentSettings,
        upload_limit_kbps: Math.max(0, Math.min(100000, Math.round(Number($("tr-upload-limit").value) || 0))),
        download_limit_kbps: Math.max(0, Math.min(500000, Math.round(Number($("tr-download-limit").value) || 0))),
        max_active_torrents: Math.max(1, Math.min(10, Math.round(Number($("tr-max-active").value) || 2))),
        stop_seeding_on_complete: Boolean($("tr-stop-seeding").checked),
        boost_trackers: Boolean($("tr-boost-trackers")?.checked ?? true),
      };
      try {
        const saved = await invoke("torrent_save_settings", { settings: next });
        torrentSettings = { ...torrentSettings, ...saved };
        syncTorrentSettingsUI();
        toast(tr("Torrent settings saved and applied", "تم حفظ إعدادات التورنت وتطبيق الحدود فوراً"), "ok");
      } catch (e) {
        toast(String(e), "err");
      }
    });
  }

  // ===== Batch Convert & Smart Compress =====
  if ($("btn-batch-pick")) {
    $("btn-batch-pick").addEventListener("click", async () => {
      if (!tauriDialog || !tauriDialog.open) return toast(tr("File picker unavailable", "منتقي الملفات غير متاح"), "err");
      const target = $("batch-target-select").value;
      try {
        const picked = await tauriDialog.open({
          multiple: true,
          title: tr("Select files to convert or compress", "اختر مجموعة ملفات للتحويل أو الضغط"),
        });
        if (!Array.isArray(picked) || picked.length === 0) return;
        const btn = $("btn-batch-pick");
        btn.disabled = true;
        btn.textContent = tr(`Processing ${picked.length} files...`, `جاري معالجة ${picked.length} ملف...`);
        const summary = await invoke("batch_convert_files", { paths: picked, targetFormat: target });
        const saved = summary.total_original_bytes > summary.total_output_bytes && summary.total_original_bytes > 0
          ? tr(` • Saved ${Math.round(((summary.total_original_bytes - summary.total_output_bytes) / summary.total_original_bytes) * 100)}%`, ` • تم توفير ${Math.round(((summary.total_original_bytes - summary.total_output_bytes) / summary.total_original_bytes) * 100)}%`)
          : "";
        $("batch-result-text").textContent = tr(`Converted ${summary.succeeded} / ${summary.total} files${summary.failed > 0 ? ` (${summary.failed} failed)` : ""}${saved}`, `تم تحويل ${summary.succeeded} / ${summary.total} ملف بنجاح${summary.failed > 0 ? ` (فشل ${summary.failed})` : ""}${saved}`);
        $("batch-result-bar").hidden = false;
        toast(tr(`Batch finished: ${summary.succeeded}/${summary.total}`, `اكتملت الدفعة: ${summary.succeeded}/${summary.total}`), summary.failed > 0 ? "info" : "ok");
      } catch (e) {
        toast(String(e), "err");
      } finally {
        $("btn-batch-pick").disabled = false;
        $("btn-batch-pick").textContent = tr("Select Multiple Files", "اختيار عدة ملفات");
      }
    });
  }

  // ===== Floating Drop Bubble =====
  const bubbleToggle = $("setting-drop-bubble");
  if (bubbleToggle) {
    bubbleToggle.addEventListener("change", async (e) => {
      const want = e.target.checked;
      bubbleToggle.disabled = true;
      try {
        const enabled = await invoke("set_drop_bubble_enabled", { enabled: want });
        bubbleToggle.checked = Boolean(enabled);
        toast(enabled ? tr("Drop Bubble enabled", "تم تشغيل كرة السحب العائمة") : tr("Drop Bubble closed", "تم إغلاق كرة السحب العائمة"), "ok");
      } catch (err) {
        bubbleToggle.checked = !want;
        toast(String(err), "err");
      } finally {
        bubbleToggle.disabled = false;
      }
    });
  }

  // ===== Magnet & .torrent Default Handler (Windows) =====
  const magnetToggle = $("setting-magnet-handler");
  if (magnetToggle) {
    magnetToggle.addEventListener("change", async (e) => {
      const want = e.target.checked;
      magnetToggle.disabled = true;
      try {
        const enabled = await invoke("set_magnet_handler_enabled", { enabled: want });
        magnetToggle.checked = Boolean(enabled);
        toast(
          enabled
            ? tr("RustDrop registered for Magnet links and .torrent files — pick it in Windows Default Apps if another app is active.", "تم تسجيل RustDrop لروابط Magnet وملفات .torrent — اختره من إعدادات Windows إن كان هناك تطبيق آخر محدد.")
            : tr("Magnet and .torrent handlers unregistered", "تم إلغاء تسجيل روابط Magnet وملفات .torrent"),
          "ok"
        );
      } catch (err) {
        magnetToggle.checked = !want;
        toast(String(err), "err");
      } finally {
        magnetToggle.disabled = false;
      }
    });
  }
  const btnDefaultApps = $("btn-open-default-apps");
  if (btnDefaultApps) {
    btnDefaultApps.addEventListener("click", async () => {
      try {
        await invoke("open_windows_default_apps");
      } catch (err) {
        toast(String(err), "err");
      }
    });
  }

  // ===== Auto-Update Check =====
  let pendingUpdateUrl = "";
  if ($("btn-check-update")) {
    $("btn-check-update").addEventListener("click", async () => {
      const btn = $("btn-check-update");
      btn.disabled = true;
      btn.textContent = tr("Checking...", "جاري الفحص...");
      try {
        const res = await invoke("check_app_update");
        if (res.update_available) {
          pendingUpdateUrl = res.download_url || res.repo_url || "";
          $("update-status-text").textContent = tr(`Update available: v${res.latest_version}`, `يتوفر تحديث جديد: v${res.latest_version} — ${res.notes_ar || ""}`);
          $("btn-open-update").hidden = !pendingUpdateUrl;
          toast(tr(`Update available: v${res.latest_version}`, `يتوفر تحديث جديد v${res.latest_version}`), "ok");
        } else {
          $("update-status-text").textContent = tr(`You are up to date (v${res.current_version})`, `أنت تستخدم أحدث إصدار (v${res.current_version})`);
          $("btn-open-update").hidden = true;
          toast(tr("Already on the latest version", "لديك أحدث إصدار بالفعل"), "ok");
        }
      } catch (e) {
        $("update-status-text").textContent = String(e);
        toast(String(e), "err");
      } finally {
        btn.disabled = false;
        btn.textContent = tr("Check Updates", "فحص التحديثات");
      }
    });
  }
  if ($("btn-open-update")) {
    $("btn-open-update").addEventListener("click", () => {
      if (pendingUpdateUrl) {
        invoke("open_external_url", { url: pendingUpdateUrl }).catch((e) => toast(String(e), "err"));
      }
    });
  }

  // ===== Diagnostic Error Log =====
  let cachedDiagLogs = [];
  async function loadDiagLogs() {
    if (!hasTauri || !$("diag-log-box")) return;
    try {
      const logs = await invoke("get_diag_logs");
      cachedDiagLogs = Array.isArray(logs) ? logs : [];
      if (cachedDiagLogs.length === 0) {
        const isEn = window.RD_I18N && window.RD_I18N.getLang() === "en";
        $("diag-log-box").dir = isEn ? "ltr" : "rtl";
        $("diag-log-box").textContent = window.RD_I18N ? window.RD_I18N.t("diag_empty") : "لا توجد أخطاء مسجّلة.";
      } else {
        $("diag-log-box").dir = "ltr";
        $("diag-log-box").textContent = cachedDiagLogs
          .map((e) => `[${new Date(e.timestamp_ms).toLocaleTimeString()}] [${e.module}] ${e.message}`)
          .join("\n");
      }
    } catch (_) {}
  }

  if ($("btn-diag-refresh")) $("btn-diag-refresh").addEventListener("click", loadDiagLogs);
  if ($("btn-diag-copy-last")) {
    $("btn-diag-copy-last").addEventListener("click", async () => {
      await loadDiagLogs();
      if (cachedDiagLogs.length === 0) return toast(window.RD_I18N && window.RD_I18N.getLang() === "en" ? "No errors to copy" : "لا توجد أخطاء للنسخ", "info");
      const last = cachedDiagLogs[0];
      const txt = `[${last.module}] ${last.message}`;
      try {
        await navigator.clipboard.writeText(txt);
        toast(window.RD_I18N && window.RD_I18N.getLang() === "en" ? "Last error copied safely" : "تم نسخ آخر خطأ بأمان", "ok");
      } catch (_) {
        toast(window.RD_I18N && window.RD_I18N.getLang() === "en" ? "Clipboard unavailable" : "تعذّر الوصول للحافظة", "err");
      }
    });
  }
  if ($("btn-diag-clear")) {
    $("btn-diag-clear").addEventListener("click", async () => {
      await invoke("clear_diag_logs").catch(() => {});
      cachedDiagLogs = [];
      const isEn = window.RD_I18N && window.RD_I18N.getLang() === "en";
      $("diag-log-box").dir = isEn ? "ltr" : "rtl";
      $("diag-log-box").textContent = window.RD_I18N ? window.RD_I18N.t("diag_empty") : "لا توجد أخطاء مسجّلة.";
      toast(window.RD_I18N && window.RD_I18N.getLang() === "en" ? "Diagnostic log cleared" : "تم مسح السجل التشخيصي", "ok");
    });
  }

  // ===== Escaping =====
  function escapeHtml(s) {
    return String(s ?? "").replace(/[&<>"']/g, (c) => ({
      "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"
    }[c]));
  }
  function escapeAttr(s) {
    return escapeHtml(s);
  }

  // ===== Init =====
  async function init() {
    updateSystemThemeLabel();
    syncPlayerIcons();
    if (hasTauri) {
      try {
        settings = await invoke("load_settings");
        syncSettingsUI();
      } catch (_) {}
      await loadTorrentSettings();
      if (ctxToggle) {
        try {
          ctxToggle.checked = Boolean(await invoke("get_context_menu_status"));
        } catch (_) {}
      }
      if (bubbleToggle) {
        try {
          bubbleToggle.checked = Boolean(await invoke("get_drop_bubble_status"));
        } catch (_) {}
      }
      if (magnetToggle) {
        try {
          magnetToggle.checked = Boolean(await invoke("get_magnet_handler_status"));
        } catch (_) {}
      }

      const openExternalTorrentSource = (rawSrc) => {
        const val = String(rawSrc || "").trim();
        if (!val) return;
        switchView("torrent");
        if (trInput) {
          trInput.value = val;
          if ($("btn-clear-torrent")) $("btn-clear-torrent").hidden = false;
        }
        inspectTorrent(val);
      };

      // Listen for drops from Floating Drop Bubble & Single-Instance magnet:/.torrent links
      if (window.__TAURI__?.event?.listen) {
        window.__TAURI__.event.listen("rustdrop://external-torrent", (event) => {
          openExternalTorrentSource(event?.payload);
        }).catch(() => {});
        window.__TAURI__.event.listen("rustdrop://bubble-state", (event) => {
          if (bubbleToggle) bubbleToggle.checked = Boolean(event?.payload);
        }).catch(() => {});
        window.__TAURI__.event.listen("rustdrop://bubble-drop", (event) => {
          const p = event?.payload;
          if (!p || !p.payload) return;
          const val = String(p.payload).trim();
          if (p.is_file) {
            if (val.toLowerCase().endsWith(".torrent")) {
              openExternalTorrentSource(val);
            } else {
              switchView("converter");
              loadFileIntoConverter(val);
            }
          } else if (/^magnet:\?/i.test(val)) {
            openExternalTorrentSource(val);
          } else {
            switchView("home");
            urlInput.value = val;
            updateClearBtn();
            analyzeUrl(val);
          }
        }).catch(() => {});
      }
      await refreshDesktopInfo();
      await pollTasks();
      // Open any magnet:/file.torrent passed on cold launch (after listeners & settings are ready)
      try {
        const pendingTorrent = await invoke("take_pending_external_torrent");
        if (pendingTorrent) openExternalTorrentSource(pendingTorrent);
      } catch (_) {}
      pollTimer = setInterval(() => {
        pollTasks();
        if (torrentReady) pollTorrents();
      }, 1200);
      setTimeout(checkClipboardBanner, 700);
    } else {
      syncSettingsUI();
      syncTorrentSettingsUI();
    }
  }

  // ===== Tactile Spring-Physics Ripple & Press Reactions =====
  const RIPPLE_SELECTOR = [
    ".btn-glow",
    ".btn-primary-sm",
    ".glass-chip",
    ".action-chip",
    ".well-paste",
    ".well-action",
    ".icon-btn-sm",
    ".nav-item",
    ".tab-btn",
    ".stab-btn",
    ".seg-btn",
    ".ext-chip",
    ".win-btn",
    ".link-btn",
    ".mp-play-btn",
    ".tool-chip",
    ".quick-folder-btn",
    ".engine-ff-btn"
  ].join(",");

  document.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    const btn = e.target.closest(RIPPLE_SELECTOR);
    if (!btn || btn.disabled) return;
    if (window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

    const rect = btn.getBoundingClientRect();
    const size = Math.max(rect.width, rect.height) * 1.35;
    const x = e.clientX - rect.left - size / 2;
    const y = e.clientY - rect.top - size / 2;

    const ripple = document.createElement("span");
    ripple.className = "rd-ripple";
    ripple.style.width = `${size}px`;
    ripple.style.height = `${size}px`;
    ripple.style.left = `${x}px`;
    ripple.style.top = `${y}px`;
    btn.appendChild(ripple);
    ripple.addEventListener("animationend", () => ripple.remove(), { once: true });
    setTimeout(() => { if (ripple.isConnected) ripple.remove(); }, 620);

    btn.classList.remove("rd-pop");
    void btn.offsetWidth;
    btn.classList.add("rd-pop");
    setTimeout(() => btn.classList.remove("rd-pop"), 340);
  }, { passive: true });

  // ===== Luxury 3D Neumorphic Gold Analog Clock (Live PC Time) =====
  function initNeoClock() {
    const shell = $("neo-clock");
    const ticksGroup = $("clk-ticks");
    const hourHand = $("clk-hour");
    const minHand = $("clk-min");
    const secHand = $("clk-sec");
    const dayEl = $("clk-day");
    const wdEl = $("clk-weekday");
    const digEl = $("clk-digital");
    if (!shell || !ticksGroup || !hourHand || !minHand || !secHand) return;

    const NS = "http://www.w3.org/2000/svg";
    const mk = (tag, attrs) => {
      const el = document.createElementNS(NS, tag);
      for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, String(v));
      return el;
    };

    // Build 60 precision watch ticks + 3D beveled gold cardinal indices
    ticksGroup.innerHTML = "";
    for (let i = 0; i < 60; i++) {
      const ang = i * 6;
      const g = mk("g", { transform: `rotate(${ang} 110 110)` });
      if (i === 0) {
        // Double 12 o'clock Swiss baton
        g.appendChild(mk("rect", { class: "clk-tick-cardinal", x: 105.6, y: 18, width: 3.4, height: 15, rx: 1.5 }));
        g.appendChild(mk("rect", { class: "clk-tick-cardinal", x: 111.0, y: 18, width: 3.4, height: 15, rx: 1.5 }));
      } else if (i % 15 === 0) {
        // Skip 3 o'clock baton slightly shorter to frame the date window gracefully
        if (i === 15) {
          g.appendChild(mk("rect", { class: "clk-tick-cardinal", x: 108, y: 18, width: 4, height: 7.5, rx: 1.6 }));
        } else {
          g.appendChild(mk("rect", { class: "clk-tick-cardinal", x: 107.6, y: 18, width: 4.8, height: 14.5, rx: 1.8 }));
        }
      } else if (i % 5 === 0) {
        g.appendChild(mk("line", { class: "clk-tick-hour", x1: 110, y1: 19, x2: 110, y2: 29 }));
      } else {
        g.appendChild(mk("line", { class: "clk-tick-minor", x1: 110, y1: 19.5, x2: 110, y2: 23.5 }));
      }
      ticksGroup.appendChild(g);
    }

    const reducedMotion = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const WEEKDAYS_EN = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];
    const WEEKDAYS_AR = ["أحد", "إثن", "ثلا", "أرب", "خمي", "جمع", "سبت"];
    let lastSecKey = -1;

    function tick() {
      const now = new Date();
      const ms = now.getMilliseconds();
      const s = now.getSeconds();
      const m = now.getMinutes();
      const h = now.getHours();

      const sSmooth = reducedMotion ? s : s + ms / 1000;
      const mSmooth = m + sSmooth / 60;
      const hSmooth = (h % 12) + mSmooth / 60;

      secHand.setAttribute("transform", `rotate(${(sSmooth * 6).toFixed(2)} 110 110)`);
      minHand.setAttribute("transform", `rotate(${(mSmooth * 6).toFixed(2)} 110 110)`);
      hourHand.setAttribute("transform", `rotate(${(hSmooth * 30).toFixed(2)} 110 110)`);

      const secKey = h * 3600 + m * 60 + s;
      if (secKey !== lastSecKey) {
        lastSecKey = secKey;
        const hh = String(h).padStart(2, "0");
        const mm = String(m).padStart(2, "0");
        const ss = String(s).padStart(2, "0");
        if (digEl) digEl.textContent = `${hh}:${mm}`;
        if (dayEl) dayEl.textContent = String(now.getDate());
        const isEn = window.RD_I18N && window.RD_I18N.getLang() === "en";
        if (wdEl) wdEl.textContent = (isEn ? WEEKDAYS_EN : WEEKDAYS_AR)[now.getDay()];
        shell.title = `${hh}:${mm}:${ss} • ${now.toLocaleDateString()}`;
      }
    }

    window.__rdRefreshClockLocale = () => {
      lastSecKey = -1;
      tick();
    };

    tick();
    if (reducedMotion) {
      setInterval(tick, 1000);
    } else {
      const loop = () => {
        if (!document.hidden) tick();
        requestAnimationFrame(loop);
      };
      requestAnimationFrame(loop);
    }

    // Subtle 3D interactive tilt on hover
    const bezel = shell.querySelector(".neo-clock-bezel");
    if (bezel && !reducedMotion) {
      shell.addEventListener("pointermove", (e) => {
        const r = bezel.getBoundingClientRect();
        const nx = ((e.clientX - r.left) / r.width) * 2 - 1;
        const ny = ((e.clientY - r.top) / r.height) * 2 - 1;
        bezel.style.setProperty("--clk-ry", `${(nx * 10).toFixed(2)}deg`);
        bezel.style.setProperty("--clk-rx", `${(-ny * 10).toFixed(2)}deg`);
      });
      shell.addEventListener("pointerleave", () => {
        bezel.style.setProperty("--clk-ry", "0deg");
        bezel.style.setProperty("--clk-rx", "0deg");
      });
    }
  }

  initNeoClock();
  init();
})();
