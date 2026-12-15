/**
 * Template widget resmi — pola dasar semua widget Raa-PockyIsland.
 *
 * Kontrak widget (docs/WIDGETS.md, charter §10.7):
 * 1. window.__RAA_WIDGET__ di-inject sebelum script berjalan, berisi:
 *    { id, name, version, permissions, config, theme }
 * 2. Semua nilai harus dibaca dengan fallback: widget juga layak dibuka
 *    di browser biasa saat pengembangan (tanpa __RAA_WIDGET__).
 * 3. Lifecycle: init (di sini) → render → update (event) → dispose
 *    (bersihkan interval saat 'pagehide'). Widget yang error saat init
 *    dimatikan oleh host — jangan melempar error yang tidak perlu.
 */
(function () {
  "use strict";

  var meta = window.__RAA_WIDGET__ || {
    id: "my-widget",
    name: "Widget Saya",
    version: "0.1.0",
    permissions: [],
    config: { title: "mode browser (tanpa host)" },
    theme: "default",
  };

  // --- tema: pasang variabel tema aktif + ikuti perubahan (hot reload) ---
  function applyThemeVars() {
    var old = document.getElementById("raa-theme-vars");
    if (old) old.remove();
    var link = document.createElement("link");
    link.id = "raa-theme-vars";
    link.rel = "stylesheet";
    link.href = "theme://" + meta.theme + "/variables.css?v=" + Date.now();
    document.head.appendChild(link);
  }
  applyThemeVars();
  listenThemeChanged(applyThemeVars);

  /** Dengarkan theme:changed bila host tersedia; abaikan bila tidak. */
  function listenThemeChanged(handler) {
    try {
      var api = window.__TAURI__ && window.__TAURI__.event;
      if (api && api.listen) {
        api.listen("theme:changed", function (event) {
          var payload = event.payload || {};
          if (payload.theme) {
            meta.theme = payload.theme;
          }
          handler();
        });
      }
    } catch (e) {
      /* tanpa host — biarkan */
    }
  }

  // --- contoh penggunaan config (digabung dengan default manifest) ---
  function render() {
    var title = document.getElementById("title");
    var metaEl = document.getElementById("meta");
    if (title) {
      title.textContent = String(meta.config.title || "tanpa judul");
    }
    if (metaEl) {
      metaEl.textContent =
        meta.id + " v" + meta.version + " — izin: " +
        (meta.permissions.length ? meta.permissions.join(", ") : "tanpa izin");
    }
  }

  // --- lifecycle: render + contoh update berkala ---
  render();
  var timer = window.setInterval(render, 10000);

  // dispose: bersihkan sumber daya saat halaman dimuat ulang/ditutup.
  window.addEventListener("pagehide", function () {
    window.clearInterval(timer);
  });
})();
