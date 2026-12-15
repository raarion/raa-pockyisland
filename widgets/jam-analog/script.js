/**
 * Jam Analog — bukti konsep widget engine Fase 2′.
 * Tanpa izin: murni render lokal, tanpa IPC, tanpa jaringan.
 */
(function () {
  "use strict";

  var meta = window.__RAA_WIDGET__ || {
    theme: "default",
    config: { show_seconds: true },
  };

  // --- tema aktif + ikuti hot reload tema ---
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

  // --- penanda jam dibangun sekali ---
  var ticks = document.querySelector(".ticks");
  if (ticks) {
    for (var i = 0; i < 60; i += 1) {
      var major = i % 5 === 0;
      var len = major ? 12 : 5;
      var line = document.createElementNS("http://www.w3.org/2000/svg", "line");
      line.setAttribute("class", "tick" + (major ? " major" : ""));
      line.setAttribute("x1", 100);
      line.setAttribute("y1", 8 + len);
      line.setAttribute("x2", 100);
      line.setAttribute("y2", 8);
      var g = document.createElementNS("http://www.w3.org/2000/svg", "g");
      g.setAttribute("transform", "rotate(" + i * 6 + " 100 100)");
      g.appendChild(line);
      ticks.appendChild(g);
    }
  }

  var showSeconds = meta.config.show_seconds !== false;
  var secondHand = document.getElementById("hand-second");
  if (secondHand && !showSeconds) {
    secondHand.style.display = "none";
  }

  var hour = document.getElementById("hand-hour");
  var minute = document.getElementById("hand-minute");

  function tick() {
    var now = new Date();
    var s = now.getSeconds();
    var m = now.getMinutes() + (showSeconds ? s / 60 : 0);
    var h = (now.getHours() % 12) + m / 60;
    if (hour) hour.setAttribute("transform", "rotate(" + h * 30 + " 100 100)");
    if (minute) minute.setAttribute("transform", "rotate(" + m * 6 + " 100 100)");
    if (secondHand && showSeconds) {
      secondHand.setAttribute("transform", "rotate(" + s * 6 + " 100 100)");
    }
  }

  tick();
  var timer = window.setInterval(tick, 1000);

  window.addEventListener("pagehide", function () {
    window.clearInterval(timer);
  });
})();
