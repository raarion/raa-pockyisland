# Panduan Kontribusi Widget

> Sistem widget Raa-PockyIsland mengikuti janji produk **"Tambah Widget =
> Tambah Folder"**: satu folder dengan widget.json valid langsung tampil
> di desktop — tanpa rebuild aplikasi, tanpa restart. Panduan ini adalah
> kontrak resmi untuk penulis widget (charter §9.5, §10.7, D-04, D-05).

Daftar cepat:

- [Struktur folder](#1-struktur-folder)
- [Manifest `widget.json`](#2-manifest-widgetjson)
- [Izin & keamanan](#3-izin--keamanan)
- [API runtime (`__RAA_WIDGET__`, command, event)](#4-api-runtime)
- [Tema & tampilan](#5-tema--tampilan)
- [Hot reload](#6-hot-reload)
- [Menguji widget Anda](#7-menguji-widget-anda)
- [Checklist kontribusi](#8-checklist-kontribusi)

---

## 1. Struktur folder

Satu widget = satu folder, **nama folder harus sama dengan `id`**:

```
widgets/<id>/
├── widget.json      # WAJIB — manifest
├── index.html       # WAJIB — tampilan
├── style.css        # opsional — gaya (boleh inline di HTML)
├── script.js        # opsional — logika
└── README.md        # disarankan — cara pakai + opsi config
```

Aturan:

1. Nama folder dan `id`: `kebab-case` (`jam-analog`, `cuaca2`); tanpa huruf
   besar, tanpa `_`, tanpa spasi.
2. Nama berkas ASCII sederhana — tanpa spasi dan karakter `%` (protokol
   `widget://` menolaknya demi keamanan path).
3. Folder yang diawali `_` (mis. `_template`) dikecualikan dari pemindaian.
4. Ukuran `width`/`height` 16–2048 px; wajib terbaca di 1366x768 (D-13).
5. Folder tanpa `widget.json` valid **tidak dimuat** dan alasannya dicatat
   di log aplikasi (`logs/raa-pockyisland.log*`) — perbaiki, jangan tanya.

Template resmi: `widgets/_template/` — salin sebagai titik awal:

```bash
cp -r widgets/_template widgets/nama-widget-anda
# lalu samakan "id" di widget.json dengan nama folder baru
```

## 2. Manifest `widget.json`

```json
{
  "id": "cuaca",
  "name": "Cuaca",
  "version": "1.0.0",
  "description": "Cuaca lokal saat ini",
  "width": 320,
  "height": 180,
  "permissions": ["network"],
  "config_schema": {
    "city": { "type": "string", "default": "Batam" },
    "lat":  { "type": "number", "default": 1.0833 },
    "lon":  { "type": "number", "default": 104.0333 },
    "on":   { "type": "boolean", "default": true }
  }
}
```

| Field | Wajib | Catatan |
| :--- | :--- | :--- |
| `id` | ya | kebab-case, sama dengan nama folder |
| `name` | ya | nama tampilan |
| `version` | ya | semver ringkas (mis. `1.0.0`) |
| `description` | tidak | satu kalimat |
| `width`, `height` | ya | 16–2048 px |
| `permissions` | tidak | daftar izin (default kosong) |
| `config_schema` | tidak | opsi yang bisa diatur pengguna |

Aturan `config_schema`: tipe yang dikenal hanya `string`, `number`,
`boolean`. `default` (bila ada) harus cocok dengan tipe. Nilai pengguna
disimpan di `config.json` bagian `widgets[].config`; nilai yang hilang atau
bertipe salah otomatis diganti default (dicatat di log sebagai warning).

## 3. Izin & keamanan

Daftar izin **tertutup** (charter §10.7 — penambahan hanya lewat revisi
dokumen):

| Izin | Efek |
| :--- | :--- |
| *(kosong)* | widget murni lokal — tanpa IPC, tanpa jaringan |
| `network` | CSP widget membuka `https:` (fetch ke API publik) |
| `system:read` | boleh memanggil command `widget_system_stats` (CPU/RAM) |
| `mpris:read` | boleh memanggil command `widget_mpris_state` (musik, read-only) |

Apa yang **tidak bisa** dilakukan widget (by design, D-04):

- Membaca berkas widget lain atau berkas pengguna — protokol `widget://`
  hanya melayani folder widget itu sendiri, dengan ekstensi aman
  (html/css/js/json/svg/png/jpg/webp/gif/ico/txt/md/woff2).
- Memanggil command Rust di luar izin manifestnya — ditolak backend,
  dicatat di log sebagai pelanggaran ACL.
- Menjalankan `<script>` inline — CSP hanya `script-src 'self'`; taruh
  logika di `script.js`.
- Menulis `config.json` — hanya jendela Settings (B.3).
- `eval`, `object`, `frame` — diblokir CSP semua widget.

Widget yang gagal (manifest rusak, jendela gagal dibuat) dimatikan dan
dicatat; widget lain serta aplikasi tetap berjalan (isolasi error §10.9).

## 4. API runtime

Sebelum skrip widget berjalan, host meng-inject:

```js
window.__RAA_WIDGET__ = {
  id: "cuaca",
  name: "Cuaca",
  version: "1.0.0",
  permissions: ["network"],
  config: { city: "Batam", lat: 1.0833, lon: 104.0333 }, // schema ⊕ config.json
  theme: "default",
};
```

**Selalu beri fallback** — widget yang dibuka di browser biasa (saat
mengembangkan) tidak punya objek ini:

```js
var meta = window.__RAA_WIDGET__ || {
  id: "cuaca", permissions: [], config: { city: "Batam" }, theme: "default",
};
```

### Command IPC (butuh izin)

```js
// CPU/RAM — izin "system:read"
const stats = await window.__TAURI__.core.invoke("widget_system_stats");
// → { cpu_percent: 12.5, ram_used_mb: 4021.33, ram_total_mb: 7856.1 }

// MPRIS — izin "mpris:read"
const music = await window.__TAURI__.core.invoke("widget_mpris_state");
// → { available: true, reason: null, players: [ { bus, player, status,
//     title, artist, album, art_url } ] }
```

Pemanggilan tanpa izin ditolak backend dengan pesan jelas — tangkap dengan
`.catch` dan tampilkan status di widget Anda.

### Event host → widget

```js
// tema berganti (hot reload) — payload { theme: "<nama>" }
window.__TAURI__.event.listen("theme:changed", (event) => { ... });
```

### Lifecycle

`init → render → update(event/poll) → dispose`. Bersihkan interval/timer
saat `pagehide`:

```js
var timer = window.setInterval(render, 2000);
window.addEventListener("pagehide", function () {
  window.clearInterval(timer);
});
```

## 5. Tema & tampilan

Pasang variabel tema aktif + ikuti pergantian tema (pola baku semua
widget bawaan):

```js
function applyThemeVars() {
  var old = document.getElementById("raa-theme-vars");
  if (old) old.remove();
  var link = document.createElement("link");
  link.id = "raa-theme-vars";
  link.rel = "stylesheet";
  link.href = "theme://" + meta.theme + "/variables.css?v=" + Date.now();
  document.head.appendChild(link);
}
```

Gunakan variabel CSS dari tema (daftar lengkap: [THEMES.md](THEMES.md)) —
mis. `var(--surface-glass)`, `var(--text-strong)`, `var(--radius-card)`.
Widget yang menghormati variabel tema ikut berganti tema tanpa rebuild.

## 6. Hot reload

Host memantau folder `widgets/` dan `themes/` (debounce 200 ms):

| Perubahan | Efek |
| :--- | :--- |
| `style.css` / `script.js` / `index.html` | halaman widget ter-muat ulang |
| `widget.json` | jendela widget dibuat ulang (manifest + config segar) |
| berkas di `themes/` | semua jendela diperingatkan (`theme:changed`) |
| folder widget baru (valid) | langsung tampil — auto-slot di config.json |
| manifest jadi tidak valid | jendela ditutup, alasan dicatat di log |

Event **baca** (open/close) tidak ditindak — hanya Modify/Create/Remove.
Tanpa ini, pemuatan aset sendiri akan memicu loop reload tanpa henti.

## 7. Menguji widget Anda

Validasi cepat tanpa menjalankan aplikasi (cermin dari validator Rust):

```bash
python3 scripts/check_widgets.py          # dari akar repo
```

Lalu uji hidup di mesin target:

```bash
cargo run                                  # shell berjalan
# salin folder widget Anda ke akar konten yang dipakai runtime:
#   dev  : <repo>/widgets/
#   app  : ~/.local/share/io.github.raa.pockyisland/widgets/
# widget baru tampil otomatis; cek alasan penolakan bila tidak:
tail -f ~/.local/share/io.github.raa.pockyisland/logs/raa-pockyisland.log*
```

Buka juga widget langsung di browser untuk iterasi cepat tampilan
(`index.html` — API host tidak tersedia di sana, pastikan fallback).

## 8. Checklist kontribusi

- [ ] Nama folder = `id`, kebab-case keduanya
- [ ] `widget.json` + `index.html` ada; `python3 scripts/check_widgets.py` lolos
- [ ] Ukuran wajar; terbaca di 1366x768 (D-13)
- [ ] Hanya izin yang benar-benar dibutuhkan
- [ ] Fallback `window.__RAA_WIDGET__` untuk mode browser
- [ ] Interval dibersihkan saat `pagehide`
- [ ] Warnanya pakai variabel tema, bukan warna keras
- [ ] Tidak ada `<script>` inline (CSP)
- [ ] README singkat: fungsi, opsi config, sumber data
