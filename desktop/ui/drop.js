(() => {
  "use strict";
  const hasTauri = Boolean(window.__TAURI__ && window.__TAURI__.core);
  const invoke = hasTauri ? window.__TAURI__.core.invoke : async () => {};
  const listen = hasTauri && window.__TAURI__.event ? window.__TAURI__.event.listen : null;

  const bubble = document.getElementById("bubble");
  const statusBadge = document.getElementById("bubble-status");

  function flashBadge(text = "✓") {
    statusBadge.textContent = text;
    statusBadge.hidden = false;
    setTimeout(() => { statusBadge.hidden = true; }, 1200);
  }

  // Click opens/focuses the main window
  bubble.addEventListener("dblclick", () => {
    invoke("open_main_from_bubble").catch(() => {});
  });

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
      flashBadge("↗");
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
        flashBadge("✓");
        await invoke("drop_bubble_dispatch", { payload: String(paths[0]), isFile: true }).catch(() => {});
      }
    }).catch(() => {});
  }
})();
