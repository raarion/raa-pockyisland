/**
 * Cuaca — izin `network`. Sumber: Open-Meteo (bebas kunci API).
 * Kode cuaca WMO → label Indonesia + ikon SVG sederhana.
 */
(function () {
  "use strict";

  var meta = window.__RAA_WIDGET__ || {
    theme: "default",
    config: { city: "Batam", lat: 1.0833, lon: 104.0333 },
  };
  var cfg = meta.config;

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

  var cityEl = document.getElementById("city");
  var tempEl = document.getElementById("temp");
  var descEl = document.getElementById("desc");
  var iconEl = document.getElementById("icon");
  if (cityEl) cityEl.textContent = String(cfg.city || "—");

  // WMO weather code → (label, tipe ikon)
  function describe(code) {
    if (code === 0) return { label: "Cerah", kind: "sun" };
    if (code <= 2) return { label: "Cerah berawan", kind: "sun-cloud" };
    if (code === 3) return { label: "Berawan", kind: "cloud" };
    if (code === 45 || code === 48) return { label: "Berkabut", kind: "fog" };
    if (code >= 51 && code <= 57) return { label: "Gerimis", kind: "rain" };
    if (code >= 61 && code <= 67) return { label: "Hujan", kind: "rain" };
    if (code >= 71 && code <= 77) return { label: "Salju", kind: "snow" };
    if (code >= 80 && code <= 82) return { label: "Hujan deras", kind: "rain" };
    if (code >= 85 && code <= 86) return { label: "Hujan salju", kind: "snow" };
    if (code >= 95) return { label: "Badai petir", kind: "storm" };
    return { label: "Tidak diketahui", kind: "cloud" };
  }

  var ICONS = {
    sun: '<circle cx="17" cy="17" r="7" fill="#f2b01e"/><g stroke="#f2b01e" stroke-width="2" stroke-linecap="round"><line x1="17" y1="2" x2="17" y2="6"/><line x1="17" y1="28" x2="17" y2="32"/><line x1="2" y1="17" x2="6" y2="17"/><line x1="28" y1="17" x2="32" y2="17"/><line x1="6.4" y1="6.4" x2="9.2" y2="9.2"/><line x1="24.8" y1="24.8" x2="27.6" y2="27.6"/><line x1="6.4" y1="27.6" x2="9.2" y2="24.8"/><line x1="24.8" y1="9.2" x2="27.6" y2="6.4"/></g>',
    "sun-cloud": '<circle cx="12" cy="12" r="6" fill="#f2b01e"/><path d="M14 27a6 6 0 1 1 1.1-11.9A8 8 0 0 1 30 17a6 6 0 0 1-1 11.9Z" fill="#8fa3b8"/>',
    cloud: '<path d="M9 27a7 7 0 1 1 1.3-13.9A9 9 0 0 1 28 16.5A7 7 0 0 1 27 27Z" fill="#8fa3b8"/>',
    fog: '<path d="M9 21a7 7 0 1 1 1.3-13.9A9 9 0 0 1 28 10.5A7 7 0 0 1 27 21Z" fill="#a9b6c4"/><g stroke="#a9b6c4" stroke-width="2.5" stroke-linecap="round"><line x1="6" y1="26" x2="26" y2="26"/><line x1="12" y1="30.5" x2="30" y2="30.5"/></g>',
    rain: '<path d="M9 22a7 7 0 1 1 1.3-13.9A9 9 0 0 1 28 11.5A7 7 0 0 1 27 22Z" fill="#8fa3b8"/><g stroke="#4a7fb5" stroke-width="2.5" stroke-linecap="round"><line x1="11" y1="25.5" x2="9" y2="30"/><line x1="17" y1="25.5" x2="15" y2="30"/><line x1="23" y1="25.5" x2="21" y2="30"/></g>',
    snow: '<path d="M9 22a7 7 0 1 1 1.3-13.9A9 9 0 0 1 28 11.5A7 7 0 0 1 27 22Z" fill="#8fa3b8"/><g fill="#9fc2e8"><circle cx="12" cy="27" r="2"/><circle cx="19" cy="29" r="2"/><circle cx="25" cy="27" r="2"/></g>',
    storm: '<path d="M9 21a7 7 0 1 1 1.3-13.9A9 9 0 0 1 28 10.5A7 7 0 0 1 27 21Z" fill="#6b7f93"/><path d="M16 22l6 6h-4l3 6-8-7h5l-2-5Z" fill="#f2b01e"/>',
  };

  function setIcon(kind) {
    if (!iconEl) return;
    iconEl.innerHTML =
      '<svg viewBox="0 0 34 34" xmlns="http://www.w3.org/2000/svg">' +
      (ICONS[kind] || ICONS.cloud) +
      "</svg>";
  }

  function fail(message) {
    if (descEl) descEl.textContent = message;
    if (tempEl) tempEl.textContent = "--°";
    setIcon("cloud");
  }

  // Bila dibuka di browser biasa (tanpa host), tampilkan status izin.
  if (!window.__RAA_WIDGET__ && typeof fetch !== "function") {
    fail("fetch tidak tersedia");
  }

  function load() {
    var url =
      "https://api.open-meteo.com/v1/forecast?latitude=" +
      encodeURIComponent(Number(cfg.lat)) +
      "&longitude=" +
      encodeURIComponent(Number(cfg.lon)) +
      "&current=temperature_2m,weather_code&timezone=auto";

    if (typeof fetch !== "function") {
      fail("fetch tidak tersedia");
      return;
    }

    fetch(url)
      .then(function (res) {
        if (!res.ok) throw new Error("HTTP " + res.status);
        return res.json();
      })
      .then(function (data) {
        var current = data && data.current;
        if (!current) throw new Error("data kosong");
        var info = describe(Number(current.weather_code));
        if (tempEl) tempEl.textContent = Math.round(current.temperature_2m) + "°C";
        if (descEl) descEl.textContent = info.label;
        setIcon(info.kind);
      })
      .catch(function (err) {
        fail("gagal memuat cuaca: " + String(err && err.message ? err.message : err));
      });
  }

  load();
  // Cuaca jarang berubah — 30 menit cukup hemat (§14 hemat resource).
  var timer = window.setInterval(load, 30 * 60 * 1000);

  window.addEventListener("pagehide", function () {
    window.clearInterval(timer);
  });
})();
