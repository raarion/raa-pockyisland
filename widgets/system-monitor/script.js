/**
 * System Monitor — izin `system:read`.
 * Data lewat command IPC `widget_system_stats` (backend Rust: sysinfo);
 * widget tanpa izin akan ditolak backend dan menampilkan status tolakan.
 */
(function () {
  "use strict";

  var meta = window.__RAA_WIDGET__ || {
    theme: "default",
    config: { interval_ms: 2000 },
    permissions: ["system:read"],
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

  var cpuValue = document.getElementById("cpu-value");
  var cpuBar = document.getElementById("cpu-bar");
  var ramValue = document.getElementById("ram-value");
  var ramBar = document.getElementById("ram-bar");
  var status = document.getElementById("status");

  function setStatus(text) {
    if (status) status.textContent = text;
  }

  function hasPermission() {
    return (meta.permissions || []).indexOf("system:read") !== -1;
  }

  function invokeAvailable() {
    return !!(window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke);
  }

  function render(stats) {
    var cpu = Math.max(0, Math.min(100, Number(stats.cpu_percent) || 0));
    var ramPct = stats.ram_total_mb > 0 ? (stats.ram_used_mb / stats.ram_total_mb) * 100 : 0;
    if (cpuValue) cpuValue.textContent = cpu.toFixed(0) + "%";
    if (cpuBar) cpuBar.style.width = cpu.toFixed(1) + "%";
    if (ramValue) {
      ramValue.textContent =
        stats.ram_used_mb.toFixed(0) + " / " + stats.ram_total_mb.toFixed(0) + " MB";
    }
    if (ramBar) ramBar.style.width = Math.min(100, ramPct).toFixed(1) + "%";
    setStatus("diperbarui " + new Date().toLocaleTimeString("id-ID"));
  }

  function load() {
    if (!hasPermission()) {
      setStatus("izin 'system:read' tidak ada di manifest — command ditolak backend");
      return;
    }
    if (!invokeAvailable()) {
      setStatus("mode browser: tanpa host IPC");
      return;
    }
    window.__TAURI__.core
      .invoke("widget_system_stats")
      .then(render)
      .catch(function (err) {
        setStatus("ditolak host: " + String(err));
      });
  }

  load();
  var interval = Math.max(1000, Number(meta.config.interval_ms) || 2000);
  var timer = window.setInterval(load, interval);

  window.addEventListener("pagehide", function () {
    window.clearInterval(timer);
  });
})();
