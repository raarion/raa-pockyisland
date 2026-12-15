# Cuaca

Izin: `network`. Sumber: [Open-Meteo](https://open-meteo.com) — gratis, tanpa
kunci API, HTTPS saja (CSP widget dengan izin network hanya membuka `https:`).

Config (`config.json` → `widgets[].config`):

- `city` (string, default `Batam`) — nama kota untuk ditampilkan.
- `lat`, `lon` (number, default Batam 1.0833, 104.0333) — koordinat.

Ganti kota cukup edit config lalu simpan — widget ter-reload saat berkas
widget berubah; config berubah setelah restart atau muat ulang widget dari
tray. Refresh otomatis tiap 30 menit.
