/**
 * Calendar — tanpa izin: kalender bulanan lokal, bahasa Indonesia.
 * `week_starts_monday` (boolean, default true) mengatur kolom pertama.
 */
(function () {
  "use strict";

  var meta = window.__RAA_WIDGET__ || {
    theme: "default",
    config: { week_starts_monday: true },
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

  var MONTHS = [
    "Januari", "Februari", "Maret", "April", "Mei", "Juni",
    "Juli", "Agustus", "September", "Oktober", "November", "Desember",
  ];
  // 0 = Minggu (konvensi Date.getDay())
  var DAYS_SUNDAY_FIRST = ["Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab"];
  var DAYS_MONDAY_FIRST = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];

  var mondayFirst = meta.config.week_starts_monday !== false;
  var today = new Date();
  var viewYear = today.getFullYear();
  var viewMonth = today.getMonth(); // 0..11

  var monthEl = document.getElementById("month");
  var gridEl = document.getElementById("grid");

  function dayNames() {
    return mondayFirst ? DAYS_MONDAY_FIRST : DAYS_SUNDAY_FIRST;
  }

  function render() {
    if (monthEl) monthEl.textContent = MONTHS[viewMonth] + " " + viewYear;
    if (!gridEl) return;

    var days = dayNames();
    var html = "<thead><tr>";
    for (var d = 0; d < 7; d += 1) {
      html += "<th>" + days[d] + "</th>";
    }
    html += "</tr></thead><tbody>";

    // Hari pertama grid: tanggal 1 bulan berjalan, digeser sesuai awal minggu.
    var first = new Date(viewYear, viewMonth, 1);
    var offset = first.getDay() - (mondayFirst ? 1 : 0);
    if (offset < 0) offset += 7;

    // Mulai dari sel kosong / tanggal bulan sebelumnya.
    var cells = [];
    var prevLast = new Date(viewYear, viewMonth, 0).getDate();
    for (var p = offset - 1; p >= 0; p -= 1) {
      cells.push({ day: prevLast - p, dim: true });
    }
    var daysInMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
    for (var i = 1; i <= daysInMonth; i += 1) {
      var isToday =
        i === today.getDate() &&
        viewMonth === today.getMonth() &&
        viewYear === today.getFullYear();
      cells.push({ day: i, dim: false, today: isToday });
    }
    // Genap sisa baris dengan tanggal bulan berikutnya.
    var next = 1;
    while (cells.length % 7 !== 0) {
      cells.push({ day: next, dim: true });
      next += 1;
    }

    for (var c = 0; c < cells.length; c += 1) {
      if (c % 7 === 0) html += "<tr>";
      var cell = cells[c];
      var cls = cell.dim ? "dim" : "";
      if (cell.today) cls = "today";
      html += '<td class="' + cls + '">' + cell.day + "</td>";
      if (c % 7 === 6) html += "</tr>";
    }
    html += "</tbody>";
    gridEl.innerHTML = html;
  }

  var prevBtn = document.getElementById("prev");
  var nextBtn = document.getElementById("next");
  if (prevBtn) {
    prevBtn.addEventListener("click", function () {
      viewMonth -= 1;
      if (viewMonth < 0) {
        viewMonth = 11;
        viewYear -= 1;
      }
      render();
    });
  }
  if (nextBtn) {
    nextBtn.addEventListener("click", function () {
      viewMonth += 1;
      if (viewMonth > 11) {
        viewMonth = 0;
        viewYear += 1;
      }
      render();
    });
  }

  render();
  // Hari berganti tengah malam — cek tiap 10 menit.
  var timer = window.setInterval(function () {
    var now = new Date();
    if (now.getDate() !== today.getDate()) {
      today = now;
      viewYear = today.getFullYear();
      viewMonth = today.getMonth();
      render();
    }
  }, 10 * 60 * 1000);

  window.addEventListener("pagehide", function () {
    window.clearInterval(timer);
  });
})();
