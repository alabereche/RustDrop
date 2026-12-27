(() => {
  "use strict";
  const hasTauri = Boolean(window.__TAURI__ && window.__TAURI__.core);
  const invoke = hasTauri ? window.__TAURI__.core.invoke : async () => {};
  const listen = hasTauri && window.__TAURI__.event ? window.__TAURI__.event.listen : null;
  const getCurrentWindow = hasTauri && window.__TAURI__.window ? window.__TAURI__.window.getCurrentWindow : null;

  const bubble = document.getElementById("bubble");
  const closeBtn = document.getElementById("bubble-close");
  const statusBadge = document.getElementById("bubble-status");

  const SVG_CHECK = '<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>';
  const SVG_ARROW = '<svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><path d="M7 17 17 7"/><path d="M8 7h9v9"/></svg>';

  let badgeTimer = null;
  function flashBadge(svgMarkup = SVG_CHECK) {
    if (badgeTimer) clearTimeout(badgeTimer);
    statusBadge.innerHTML = svgMarkup;
    statusBadge.hidden = false;
    bubble.classList.remove("popped");
    void bubble.offsetWidth;
    bubble.classList.add("popped");
    badgeTimer = setTimeout(() => { statusBadge.hidden = true; }, 1250);
  }

  // Smooth click-to-open vs drag-to-move detection (avoids conflicting with data-tauri-drag-region)
  let downPos = null;
  let dragging = false;
  bubble.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    downPos = { x: e.screenX, y: e.screenY };
    dragging = false;
  });

  window.addEventListener("pointermove", (e) => {
    if (!downPos || dragging) return;
    const dx = Math.abs(e.screenX - downPos.x);
    const dy = Math.abs(e.screenY - downPos.y);
    if (dx > 4 || dy > 4) {
      dragging = true;
      downPos = null;
      if (getCurrentWindow) {
        try { getCurrentWindow().startDragging().catch(() => {}); } catch (_) {}
      }
    }
  });

  window.addEventListener("pointerup", () => {
    if (downPos && !dragging) {
      bubble.classList.remove("popped");
      void bubble.offsetWidth;
      bubble.classList.add("popped");
      invoke("open_main_from_bubble").catch(() => {});
    }
    downPos = null;
    dragging = false;
  });

  // Right-click closes the bubble cleanly
  bubble.addEventListener("contextmenu", (e) => {
    e.preventDefault();
    invoke("close_drop_bubble").catch(() => {});
  });

  if (closeBtn) {
    closeBtn.addEventListener("pointerdown", (e) => e.stopPropagation());
    closeBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      invoke("close_drop_bubble").catch(() => {});
    });
  }

  // HTML5 text/URI drop (links, magnet:, plain text)
  ["dragenter", "dragover"].forEach((ev) => {
    bubble.addEventListener(ev, (e) => {
      e.preventDefault();
      bubble.classList.add("drag-over");
    });
  });
  ["dragleave", "drop"].forEach((ev) => {
    bubble.addEventListener(ev, (e) => {
      e.preventDefault();
      bubble.classList.remove("drag-over");
    });
  });
  bubble.addEventListener("drop", async (e) => {
    const text = (
      e.dataTransfer?.getData("text/uri-list") ||
      e.dataTransfer?.getData("text/plain") ||
      ""
    ).trim();
    if (text) {
      flashBadge(SVG_ARROW);
      await invoke("drop_bubble_dispatch", { payload: text, isFile: false }).catch(() => {});
    }
  });

  // Tauri native OS file drop (images, audio, video, .torrent)
  if (listen) {
    listen("tauri://drag-enter", () => bubble.classList.add("drag-over")).catch(() => {});
    listen("tauri://drag-leave", () => bubble.classList.remove("drag-over")).catch(() => {});
    listen("tauri://drag-drop", async (event) => {
      bubble.classList.remove("drag-over");
      const paths = event?.payload?.paths;
      if (Array.isArray(paths) && paths.length > 0) {
        flashBadge(SVG_CHECK);
        await invoke("drop_bubble_dispatch", { payload: String(paths[0]), isFile: true }).catch(() => {});
      }
    }).catch(() => {});
  }
})();
