(() => {
  "use strict";

  const invoke = window.__TAURI__?.core?.invoke;
  const $ = (id) => document.getElementById(id);

  let targetPath = "";
  let fileInfo = null;
  let busy = false;

  function polarToXY(r, angleDeg) {
    const rad = ((angleDeg - 90) * Math.PI) / 180;
    return [r * Math.cos(rad), r * Math.sin(rad)];
  }

  function wedgePath(rIn, rOut, a0, a1, gapDeg = 3.2) {
    const s = a0 + gapDeg / 2;
    const e = a1 - gapDeg / 2;
    const [x1, y1] = polarToXY(rOut, s);
    const [x2, y2] = polarToXY(rOut, e);
    const [x3, y3] = polarToXY(rIn, e);
    const [x4, y4] = polarToXY(rIn, s);
    const large = e - s > 180 ? 1 : 0;
    return `M ${x1.toFixed(1)} ${y1.toFixed(1)} A ${rOut} ${rOut} 0 ${large} 1 ${x2.toFixed(1)} ${y2.toFixed(1)} L ${x3.toFixed(1)} ${y3.toFixed(1)} A ${rIn} ${rIn} 0 ${large} 0 ${x4.toFixed(1)} ${y4.toFixed(1)} Z`;
  }

  function closeWheel() {
    if (invoke) invoke("close_wheel_window").catch(() => {});
  }

  const SVG_CHECK = '<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>';
  const SVG_ERR = '<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" aria-hidden="true"><path d="M18 6 6 18M6 6l12 12"/></svg>';

  const isAr = (() => {
    try { return localStorage.getItem("rd_lang") === "ar"; } catch (_) { return false; }
  })();
  const tr = (en, ar) => (isAr ? ar : en);

  function localizedCat(raw) {
    if (!isAr) {
      const m = {
        "صورة": "Image",
        "صوت": "Audio",
        "فيديو": "Video",
        "مستند": "Document",
        "نص": "Text",
      };
      for (const [k, v] of Object.entries(m)) {
        if (raw && raw.includes(k)) return v;
      }
      if (/[\u0600-\u06FF]/.test(raw || "")) return "Choose format";
    }
    return raw || tr("Choose format", "اختر صيغة");
  }

  function localizedDesc(fmt) {
    if (fmt.needs_ffmpeg) return tr("Requires FFmpeg", "يتطلب FFmpeg");
    if (!isAr && /[\u0600-\u06FF]/.test(fmt.desc || "")) return tr("Click to convert", "اضغط للتحويل");
    return fmt.desc || tr("Click to convert", "اضغط للتحويل");
  }

  function setCenter(badge, sub, cls = "", isSvg = false) {
    const c = $("wheel-center");
    c.className = `wheel-center ${cls}`.trim();
    if (isSvg) {
      $("center-badge").innerHTML = badge;
    } else {
      $("center-badge").textContent = badge;
    }
    $("center-sub").textContent = sub;
  }

  function renderWheel(info) {
    const group = $("wedges-group");
    const formats = info.formats || [];
    $("file-tag").textContent = info.file_name || "file";

    if (!formats.length) {
      group.innerHTML = "";
      setCenter("!", tr("Unsupported", "غير مدعوم"), "err");
      return;
    }

    const defaultBadge = (info.ext || "FILE").toUpperCase();
    const catLabel = localizedCat(info.category_label);
    setCenter(defaultBadge, catLabel);

    const step = 360 / formats.length;
    const svgNS = "http://www.w3.org/2000/svg";
    const frag = document.createDocumentFragment();

    formats.forEach((fmt, i) => {
      const a0 = i * step;
      const a1 = a0 + step;
      const mid = (a0 + a1) / 2;

      const g = document.createElementNS(svgNS, "g");
      g.setAttribute("class", `wedge-group${fmt.needs_ffmpeg ? " needs-ff" : ""}`);
      g.setAttribute("tabindex", "0");
      g.setAttribute("role", "button");
      g.setAttribute("aria-label", tr(`Convert to ${fmt.label}`, `تحويل إلى ${fmt.label}`));

      const path = document.createElementNS(svgNS, "path");
      path.setAttribute("class", "wedge-path");
      path.setAttribute("d", wedgePath(68, 158, a0, a1, formats.length > 6 ? 3.2 : 4.2));
      g.appendChild(path);

      const [lx, ly] = polarToXY(114, mid);
      const label = document.createElementNS(svgNS, "text");
      label.setAttribute("class", "wedge-label");
      label.setAttribute("x", lx.toFixed(1));
      label.setAttribute("y", (ly - (fmt.needs_ffmpeg ? 5 : 0)).toFixed(1));
      label.textContent = fmt.label;
      g.appendChild(label);

      if (fmt.needs_ffmpeg) {
        const sub = document.createElementNS(svgNS, "text");
        sub.setAttribute("class", "wedge-sub");
        sub.setAttribute("x", lx.toFixed(1));
        sub.setAttribute("y", (ly + 12).toFixed(1));
        sub.textContent = "FFmpeg";
        g.appendChild(sub);
      }

      const onEnter = () => {
        if (!busy) setCenter(fmt.label, localizedDesc(fmt));
      };
      const onLeave = () => {
        if (!busy) setCenter(defaultBadge, catLabel);
      };
      const onPick = async () => {
        if (busy) return;
        busy = true;
        g.classList.add("active");
        $("progress-ring").hidden = false;
        setCenter("...", tr(`Converting to ${fmt.label}`, `تحويل إلى ${fmt.label}`));
        try {
          const outPath = await invoke("convert_file", {
            path: targetPath,
            targetFormat: fmt.ext,
          });
          $("progress-ring").hidden = true;
          const outName = String(outPath).split(/[\\/]/).pop() || fmt.label;
          setCenter(SVG_CHECK, outName, "ok", true);
          setTimeout(closeWheel, 950);
        } catch (e) {
          $("progress-ring").hidden = true;
          g.classList.remove("active");
          setCenter(SVG_ERR, String(e).slice(0, 26), "err", true);
          busy = false;
          setTimeout(() => {
            if (!busy) setCenter(defaultBadge, catLabel);
          }, 2400);
        }
      };

      g.addEventListener("mouseenter", onEnter);
      g.addEventListener("focus", onEnter);
      g.addEventListener("mouseleave", onLeave);
      g.addEventListener("blur", onLeave);
      g.addEventListener("click", onPick);
      g.addEventListener("keydown", (ev) => {
        if (ev.key === "Enter" || ev.key === " ") {
          ev.preventDefault();
          onPick();
        }
      });

      frag.appendChild(g);
    });

    group.replaceChildren(frag);
  }

  $("wheel-close").addEventListener("click", closeWheel);
  $("wheel-center").addEventListener("click", () => {
    if (!busy) closeWheel();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closeWheel();
  });
  $("wheel-stage").addEventListener("click", (e) => {
    if (e.target === $("wheel-stage") && !busy) closeWheel();
  });

  async function init() {
    if (isAr) {
      $("wheel-stage")?.setAttribute("aria-label", "محوّل الصيغ الدائري RustDrop");
      $("wheel-svg")?.setAttribute("aria-label", "اختيار الصيغة المستهدفة");
      $("wheel-center")?.setAttribute("title", "إغلاق (Esc)");
      $("wheel-close")?.setAttribute("aria-label", "إغلاق");
    }
    // Fast path: zero-IPC instant first-frame preload injected by Rust setup()
    if (window.__WHEEL_PRELOAD__ && window.__WHEEL_PRELOAD__.path) {
      fileInfo = window.__WHEEL_PRELOAD__;
      targetPath = fileInfo.path;
      renderWheel(fileInfo);
      return;
    }

    if (!invoke) return;
    try {
      targetPath = await invoke("get_wheel_target");
      if (!targetPath) {
        setCenter("!", tr("No file", "لا يوجد ملف"), "err");
        return;
      }
      fileInfo = await invoke("inspect_file", { path: targetPath });
      renderWheel(fileInfo);
    } catch (e) {
      setCenter("!", String(e).slice(0, 24), "err");
    }
  }

  init();
})();
