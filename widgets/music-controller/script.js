/**
 * Music Controller — izin `mpris:read`.
 * Menampilkan pemutar aktif via command `widget_mpris_state` (zbus, D-Bus).
 * Read-only per rancangan: kontrol pemutaran butuh izin baru lewat revisi
 * dokumen (charter §10.7 — daftar izin tertutup).
 */
(function () {
  "use strict";

  var meta = window.__RAA_WIDGET__ || {
    theme: "default",
    config: { interval_ms: 2000 },
    permissions: ["mpris:read"],
  };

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
  try {
    var api = window.__TAURI__ && window.__TAURI__.event;
    if (api && api.listen) {
      api.listen("theme:changed", function (event) {
        var payload = event.payload || {};
        if (payload.theme) meta.theme = payload.theme;
        applyThemeVars();
      });
    }
  } catch (e) {
    /* tanpa host — biarkan */
  }

  var titleEl = document.getElementById("title");
  var artistEl = document.getElementById("artist");
  var stateEl = document.getElementById("state");
  var discEl = document.getElementById("disc");

  var STATUS_LABEL = {
    Playing: "bermain",
    Paused: "jeda",
    Stopped: "berhenti",
  };

  function hasPermission() {
    return (meta.permissions || []).indexOf("mpris:read") !== -1;
  }

  function invokeAvailable() {
    return !!(window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke);
  }

  function emptyState(message) {
    if (titleEl) titleEl.textContent = message;
    if (artistEl) artistEl.textContent = "—";
    if (stateEl) {
      stateEl.textContent = "idle";
      stateEl.className = "state";
    }
    if (discEl) discEl.className = "disc";
  }

  function render(state) {
    // Prioritas: pemutar yang bermain; kalau tidak ada, yang pertama
    // (logika pick_display_player di backend sudah mengurutkan).
    var players = (state && state.players) || [];
    if (players.length === 0) {
      emptyState("Tidak ada pemutar aktif");
      return;
    }
    var p = players[0];
    if (titleEl) titleEl.textContent = p.title || "Tanpa judul";
    if (artistEl) artistEl.textContent = p.artist || p.player || "—";
    var playing = p.status === "Playing";
    if (stateEl) {
      stateEl.textContent = STATUS_LABEL[p.status] || p.status.toLowerCase();
      stateEl.className = "state" + (playing ? " playing" : "");
    }
    if (discEl) discEl.className = "disc" + (playing ? " playing" : "");
  }

  function load() {
    if (!hasPermission()) {
      emptyState("izin 'mpris:read' tidak ada");
      return;
    }
    if (!invokeAvailable()) {
      emptyState("mode browser: tanpa host IPC");
      return;
    }
    window.__TAURI__.core
      .invoke("widget_mpris_state")
      .then(function (state) {
        if (state && state.available === false) {
          emptyState("MPRIS tidak tersedia (" + (state.reason || "tanpa D-Bus") + ")");
          return;
        }
        render(state);
      })
      .catch(function (err) {
        emptyState("ditolak host: " + String(err));
      });
  }

  load();
  var interval = Math.max(1000, Number(meta.config.interval_ms) || 2000);
  var timer = window.setInterval(load, interval);

  window.addEventListener("pagehide", function () {
    window.clearInterval(timer);
  });
})();
