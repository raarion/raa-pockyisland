# ADR-0006 — Fase 2′: Widget Engine + Konten Bawaan

| | |
| :--- | :--- |
| **Status** | Diterima |
| **Tanggal** | 2026-12-15 |
| **Konteks keputusan** | Roadmap v1.4 §11 Fase 2′ (D-19); charter §9.5, §10.6–10.7 |
| **Keputusan terkait** | D-01, D-03, D-04, D-05, D-06, D-12, D-13, D-19 |
| **Dampak** | `src-tauri/src/widgets/*`, `src-tauri/src/widget_host.rs`, `widgets/`, `themes/`, `docs/WIDGETS.md`, `docs/THEMES.md` |

## 1. Konteks

Fase 2′ (konsolidasi F2 + F8, D-19) membangun fitur inti produk: sistem
"Tambah Widget = Tambah Folder" yang aman dan tervalidasi, plus konten
bawaan — 5 widget, 3 tema, template resmi, dan dokumentasi kontribusi.
Charter menetapkan: manifest wajib (D-05), ACL deny-by-default (D-04),
batas direktori aset per widget (§10.6), hot reload tanpa rebuild (§9.5),
dan jendela kecil per widget — bukan canvas fullscreen (D-01).

## 2. Keputusan

### 2.1 Protokol kustom `widget://` + `theme://` — bukan `file://`/aset Tauri

Widget dimuat lewat `WebviewUrl::External(widget://<id>/index.html)` dari
protokol kustom yang terdaftar di `Builder::register_uri_scheme_protocol`.
Handler menegakkan batas direktori **per permintaan**: id harus kebab-case
dan dikenal di registry manifest; path tanpa `..`/`\`/`%`; hasil
`canonicalize` harus berada di dalam folder widget itu; hanya ekstensi aman
yang dilayani. `theme://` hanya melayani `variables.css`/`dock.css` dari
folder tema dengan nama valid.

**Alasan:** batas aset yang dibangun di dalam protokol sendiri — tidak
bergantung pada scope statis capability yang tidak bisa mengikuti folder
widget dinamis. **Ditolak:** `file://` (tanpa batas), protokol aset Tauri
dengan scope statis (folder widget user tidak bisa dipetakan statis),
`tauri-plugin-hotswap` (mengganti aset frontend, bukan memuat konten user).

### 2.2 CSP per widget dibangun dari izin manifest

Setiap respons `widget://` membawa header `Content-Security-Policy`:
`default-src 'none'`, `script-src 'self'` (tidak ada `<script>` inline),
`style-src 'self' theme: 'unsafe-inline'`, `connect-src ipc:
http://ipc.localhost` — plus `https:` **hanya** bila manifest meminta
`network` (murni fungsi `widgets::csp::build_widget_csp`, teruji unit).
`Cache-Control: no-cache` + `X-Content-Type-Options: nosniff` di semua
respons.

**Alasan:** D-04 — izin jaringan diwujudkan di lapisan CSP, bukan sekadar
konvensi. CSP shell global ditambah `theme:` di `style-src`/`img-src`
agar jendela bawaan bisa memuat tema.

### 2.3 Command widget dicek dua lapis (label + izin manifest)

Capability `capabilities/widget.json` (label `widget-*`) hanya memberi
`core:default` + `core:event:default`. Command aplikasi
`widget_system_stats` / `widget_mpris_state` memverifikasi: (1) label
pemanggil `widget-<id>`, (2) manifest widget itu memiliki izin yang
dipetakan ke command (`ipc::widget_permits` — tabel izin↔command, teruji
unit). Penolakan dicatat di log (§10.6). Command builtin kini juga
**menegakkan** `ipc::allowed_caller` di runtime — sebelumnya kontrak ini
hanya hidup di unit test (lihat §4.1).

### 2.4 `withGlobalTauri` diaktifkan

Halaman widget (HTML statis pengguna, tanpa bundler) membutuhkan
`window.__TAURI__` untuk `invoke` dan `event.listen`. Aman karena IPC
tetap ter-filter dua lapis: ACL capability per label + pemeriksaan izin
manifest di handler. Halaman Vite bawaan tidak berubah (memakai paket
npm).

### 2.5 Auto-slot: janji "tambah folder = tampil" diwujudkan di config

Widget valid tanpa slot mendapat slot `enabled: true` + posisi default
kolom kanan monitor primer (wrap ke kolom kiri bila layar penuh, D-13),
lalu **ditulis balik ke `config.json`** (tulis atomik, D-06) supaya
posisi milik pengguna dan bisa diedit. Widget dimatikan lewat
`enabled: false` — slot tidak dihapus otomatis.

### 2.6 Akar konten: mode dev (repo live) vs ter-install (seed sekali)

Saat `cargo run` dengan folder data aplikasi masih kosong, repo dipakai
**live** — hot reload langsung mengedit sumber. Saat ter-install, folder
bawaan disalin sekali ke data aplikasi dan **tidak pernah menimpa**
milik pengguna. Sumber dev ditanam via `CARGO_MANIFEST_DIR/../widgets`
(tak ada di mesin install — dilewati).

### 2.7 Hot reload menindak hanya event perubahan

Watcher `notify` (debounce 200 ms, pola D-14) **mengabaikan event
`Access`** (open/close = baca). Tanpa filter ini terbentuk loop umpan
balik tanpa henti: memuat aset widget/tema memicu event baca → watcher
menyalakan reload → reload membaca lagi → … Ditemukan dan diverifikasi
di sandbox (reproduksi: 90+ event spam per 35 dtk + jendela reload
terus-menerus). Kini: konten berubah → `location.reload()`;
`widget.json` berubah → recreate jendela (config segar); tema berubah →
event `theme:changed` → semua jendela memuat ulang CSS dengan cache-buster.

### 2.8 MPRIS read-only di Fase 2′, dipakai bersama Fase 3′

Jalur baca MPRIS (zbus blocking, di thread pool) dibangun sekarang untuk
widget Music Controller; state machine PoKo (Fase 3′) memakai modul yang
sama. **Kontrol pemutaran sengaja tidak ada**: izin charter tertutup
(§10.7 — hanya `network`, `mpris:read`, `system:read`) dan menambah
`mpris:control` hanya sah lewat revisi dokumen. Widget menampilkan
empty state yang jujur, bukan tombol mati.

### 2.9 `dock.dock_theme` — field config aditif tanpa bump versi

`DockConfig` mendapat `dock_theme` (default `ios-glass`) untuk memilih
`themes/<nama>/dock.css`. Aditif dengan default serde — berkas v1 lama
tetap valid, tanpa migrasi (D-06: bump versi hanya untuk perubahan
semantik yang merusak).

### 2.10 Statistik sistem via sysinfo (izin `system:read`)

`SystemStats` (CPU agregat + RAM) di-refresh di host dan dilayani lewat
command ber-izin — widget tidak pernah membaca `/proc` sendiri. Warm-up
satu kali di startup (CPU pertama sysinfo selalu 0).

## 3. Konsekuensi

- Seluruh keputusan murni teruji unit: `raa_core::widgets::{manifest,
  scanner, registry, lifecycle, csp, theme, watcher}` + `system::{stats,
  mpris}` + `ipc` — 99 test lib + 7 test bin; CI menambah gate "konten
  bawaan harus valid" (rusak satu widget/tema → build merah).
- Label jendela `widget-<id>` menjadi kontrak ACL — dijaga oleh
  `ipc::widget_id_from_label`.
- Limitasi diterima dan dicatat: tipe jendela EWMH
  (`_NET_WM_WINDOW_TYPE_UTILITY`) tidak diekspos Tauri v2 — ditunda ke
  fase hardening bila perlu; widget sengaja `alwaysOnTop` sesuai §10.4.2
  charter.
- Musik: UI kontrol ditunda sampai revisi izin disetujui — dicatat di
  PHASE2-CHECKLIST §C-5 supaya tidak hilang dari radar.

## 4. Bug laten Fase 1 yang ditemukan dan diperbaiki

Ditemukan saat membangun fase ini; dilaporkan terbuka (budaya ADR-0001)
dan diperbaiki di fase ini karena menghalangi verifikasi:

1. **Modul `ipc` tidak pernah dikompilasi** — `pub mod ipc;` tidak ada di
   `lib.rs`; unit test `allowed_caller` (checklist F-4 Fase 1) tidak
   pernah berjalan di CI. Diperbaiki: modul terpasang, test berjalan,
   kontrak kini juga ditegakkan runtime.
2. **Log mati setelah startup** — `LogGuard` di-binding lokal di scope
   `setup`; drop saat setup selesai menghentikan thread penulis
   non-blocking, sehingga semua log setelah "siap" hilang (termasuk log
   watcher). Diperbaiki: guard hidup di state aplikasi.

## 5. Hasil verifikasi sandbox (headless)

- `cargo test --workspace`: 112 lulus; `clippy -D warnings` bersih;
  `npm run build` (TS strict) hijau; `scripts/check_widgets.py` lolos.
- Smoke Xvfb + dbus: tray + 5 jendela peran + 5 jendela widget pada
  posisi auto-slot; config tertulis; hot reload konten/manifest/drop-in
  terverifikasi dari log; manifest invalid ditolak dengan alasan;
  baseline hening (tanpa loop umpan balik).
- Sisa untuk mesin target: N-1..N-5 (`docs/PHASE2-CHECKLIST.md` §G).

## 6. Alternatif yang ditolak

| Alternatif | Alasan ditolak |
| :--- | :--- |
| Fase lama F2 & F8 terpisah | D-19 — biaya seremonial transisi fase berulang |
| `file://` untuk aset widget | tanpa batas direktori — melanggar D-04 |
| Aset Tauri + scope capability statis | tidak mengikuti folder widget dinamis user |
| `tauri-plugin-hotswap` | mengganti aset frontend build, bukan konten user |
| Widget menghitung CPU/ membaca /proc sendiri | menembus deny-by-default; data lewat command ber-izin |
| Kontrol MPRIS sekarang | butuh izin baru — hanya sah via revisi dokumen (§10.7) |
| Reload window untuk semua perubahan konten | `location.reload()` cukup; recreate hanya untuk manifest |
