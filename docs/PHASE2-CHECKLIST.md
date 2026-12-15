# Fase 2′ — Checklist Eksekusi

> Fase 2′ meletakkan **fitur inti produk**: sistem "Tambah Widget = Tambah
> Folder" yang aman dan tervalidasi, plus konten bawaan lengkap — 5 widget,
> 3 tema, template, dan dokumentasi kontribusi (roadmap v1.4 §11, D-19).

Acuan: `Raa-PockyIsland.md` §11 (Fase 2′ — konsolidasi F2 + F8), keputusan
D-01, D-04, D-05, D-06, D-12, D-13, D-19. Keputusan arsitektur fase ini:
`docs/adr/ADR-0006-phase2-widget-engine.md`.

**Legenda:** `[ ]` belum · `[x]` selesai · `[~]` selesai dengan catatan · `[-]` tidak berlaku

| Meta | Isi |
| :--- | :--- |
| Pemilik fase | Penanggung Jawab Proyek |
| Branch | `feat/phase-2-widget-engine` |
| Prasyarat masuk | Fase 1 di sandbox + roadmap v1.4 di main (ADR-0005) |
| Syarat keluar | Semua item 🔴 lulus + CI hijau + uji manual N-1..N-5 di mesin target |

---

## 0. Ringkasan Status

| Kelompok | Total | Selesai |
| :--- | ---: | ---: |
| A. Widget engine (scanner, jendela, ACL, isolasi) | 8 | 8 (sandbox) |
| B. Hot reload (watcher, tema, tanpa restart) | 5 | 5 |
| C. Konten bawaan (5 widget + template + 3 tema) | 7 | 7 |
| D. Dokumentasi (vars tema, kontribusi, checklist, ADR) | 4 | 4 |
| E. Keamanan (CSP per widget, batas aset, izin command) | 5 | 5 — 17 unit test |
| F. CI & gate lokal | 4 | 4 — 112 unit test hijau |
| G. Uji manual mesin target | 5 | 0 — **menunggu Anda** |

---

## A. Widget engine

- [x] **A-1 🔴** Pemindai `widgets/` + validasi `widget.json` (D-05):
  ukuran 16–2048 px (D-13), izin tertutup, tipe config `string|number|boolean`
  + kecocokan default, folder reservasi `_` dikecualikan
- [x] **A-2 🔴** Jendela WebView per widget aktif — label `widget-<id>`,
  transparan, tanpa dekorasi, always-on-top, ukuran manifest × skala HiDPI
- [x] **A-3 🔴** Posisi dari `config.json`; clamp ke dalam monitor primer
  (D-07/D-13) — slot keluar layar tetap terlihat
- [x] **A-4 🔴** Auto-slot: widget valid tanpa slot → slot aktif + posisi
  default kolom kanan (wrap bila layar penuh), **tertulis ke config.json** —
  inti "tambah folder = tampil"
- [x] **A-5 🔴** Config final = default schema ⊕ nilai user; tipe salah →
  default + warning log; kunci asing diabaikan + warning
- [x] **A-6 🔴** Isolasi error: satu widget gagal (manifest/jendela) →
  dicatat `Failed`, widget lain dan aplikasi lanjut (§10.9)
- [x] **A-7 🟡** Akar konten: mode dev (repo live — `cargo run` mengedit
  langsung) vs ter-install (seed sekali ke data aplikasi, tanpa menimpa)
- [x] **A-8 🟡** Retry recreate jendela saat race `close()` asinkron
  (hot reload manifest / muat ulang tray)

## B. Hot reload (§9.5)

- [x] **B-1 🔴** File watcher (`notify`, inotify) pada `widgets/` +
  `themes/`, debounce 200 ms (pola D-14)
- [x] **B-2 🔴** Klasifikasi murni: konten → `location.reload()`;
  `widget.json` → recreate jendela; tema → event `theme:changed`
- [x] **B-3 🔴** **Filter event baca (Access) — pencegah loop umpan balik**:
  serving aset sendiri memicu open/close; hanya Modify/Create/Remove
  yang ditindak
- [x] **B-4 🔴** Verifikasi sandbox: edit CSS/JS → reload halaman; edit
  manifest → recreate; drop folder baru valid → tampil; manifest rusak →
  jendela ditutup + alasan di log
- [x] **B-5 🔴** Tema berganti tanpa restart: semua jendela (termasuk
  widget) memuat ulang CSS via cache-buster

## C. Konten bawaan

- [x] **C-1 🔴** Template resmi `widgets/_template/` + README langkah
- [x] **C-2 🔴** `jam-analog` — SVG, tanpa izin (bukti konsep F2)
- [x] **C-3 🔴** `cuaca` — Open-Meteo (izin `network`), ikon SVG + label
  Indonesia, tanpa kunci API
- [x] **C-4 🔴** `system-monitor` — CPU/RAM via `widget_system_stats`
  (izin `system:read`)
- [x] **C-5 🟡** `music-controller` — tampilan MPRIS read-only (izin
  `mpris:read`); kontrol pemutaran menunggu izin baru via revisi dokumen
- [x] **C-6 🔴** `calendar` — kalender Indonesia, penanda hari ini
- [x] **C-7 🔴** Tema: `default` + `ios-glass` + `minimal-dark`
  (variables.css + dock.css lengkap masing-masing)

## D. Dokumentasi

- [x] **D-1 🔴** `docs/WIDGETS.md` — panduan kontribusi lengkap: struktur,
  manifest, izin, API runtime, tema, hot reload, checklist kontribusi
- [x] **D-2 🔴** `docs/THEMES.md` — referensi seluruh variabel CSS + cara
  bikin tema + mode solid
- [x] **D-3 🔴** README/COMMANDS/charter disinkronkan (roadmap v1.4)
- [x] **D-4 🔴** ADR-0006 — keputusan arsitektur fase + dua bug laten
  ditemukan & diperbaiki (lihat §Catatan)

## E. Keamanan (D-04)

- [x] **E-1 🔴** Protokol `widget://<id>/<berkas>` — hanya folder widget
  sendiri (canonicalize + prefix check), ekstensi aman, id kebab valid,
  traversal ditolak (unit test)
- [x] **E-2 🔴** CSP per widget dari izin manifest: `default-src 'none'`,
  script hanya `script.js` sendiri, `network` ⇔ `https:` (unit test)
- [x] **E-3 🔴** Command `widget_system_stats` / `widget_mpris_state`
  hanya untuk label `widget-<id>` dengan izin sesuai; penolakan dicatat
- [x] **E-4 🔴** Command builtin (`config_get`, `config_save`,
  `diagnostics_snapshot`) kini **menegakkan** `allowed_caller` di runtime —
  jendela widget tidak bisa membaca seluruh config
- [x] **E-5 🔴** Capability `widget.json` (label `widget-*`): hanya
  `core:default` + `core:event:default` (deny-by-default)

## F. CI & gate lokal

- [x] **F-1 🔴** 112 unit test hijau (99 lib + 7 bin + spike) termasuk
  gate konten: **semua widget/tema bawaan harus valid atau CI merah**
- [x] **F-2 🔴** `cargo fmt` + `clippy -D warnings` bersih; `npm run build`
  (TS strict) hijau
- [x] **F-3 🟡** `scripts/check_widgets.py` (cermin Python validator) +
  job CI `scripts` diperluas
- [x] **F-4 🟡** Smoke headless sandbox (Xvfb + dbus): tray + 5 jendela
  peran + 5 jendela widget + auto-slot tertulis + hot reload terverifikasi
  (lihat ADR-0006 §5)

## G. Uji manual mesin target (🔴 wajib sebelum Fase 3′)

> Jalankan di Mint XFCE nyata. Persis seperti M-1..M-3 Fase 1, ini
> penghalang masuk Fase 3′ — semua item di bawah harus lulus di log dan
> mata Anda sendiri.

- [ ] **N-1 🔴** `cargo run` — 5 widget bawaan tampil otomatis di kolom
  kanan monitor primer; posisi tertulis di `config.json` (`widgets[]`)
- [ ] **N-2 🔴** Hot reload tanpa restart: (a) edit `style.css` widget →
  tampilan berubah; (b) edit `themes/default/variables.css` → semua
  jendela ikut; (c) drop folder widget baru → langsung muncul
- [ ] **N-3 🔴** Izin ditegakkan: hapus `system:read` dari manifest
  `system-monitor` → widget menampilkan status ditolak, aplikasi tidak
  crash, pelanggaran tercatat di log; kembalikan manifest → pulih
- [ ] **N-4 🔴** Widget bawaan berfungsi: jam berdetak; cuaca memuat
  (butuh internet); monitor menampilkan angka riil; music menampilkan
  pemutar aktif; kalender menandai hari ini
- [ ] **N-5 🔴** Transparansi & tema: ganti `"theme": "minimal-dark"` di
  config → restart → seluruh UI (island, dock, widget) ikut gelap

---

## Catatan perbaikan bug laten (dari ADR-0006)

Dua cacat warisan Fase 1 ditemukan saat membangun fase ini dan diperbaiki
bersama (jujur dicatat, bukan disembunyikan):

1. **Modul `ipc` tidak pernah dikompilasi** — `pub mod ipc;` hilang dari
   `lib.rs`, sehingga unit test `allowed_caller` tidak pernah berjalan di
   CI Fase 1. Sekarang terpasang + dijalankan.
2. **Log mati setelah startup** — guard `tracing` di-binding di scope
   `setup`, drop saat setup selesai, seluruh log setelahnya hilang.
   Sekarang guard hidup di state aplikasi sepanjang umur proses.

## Yang **Bukan** Tugas Fase 2′ (scope freeze D-12)

> Nomor fase mengikuti roadmap v1.4 (`Raa-PockyIsland.md` §11, D-19).

- ❌ PoKo state machine berjalan (Music/Notification/System) — Fase 3′
- ❌ Quick Toggles & kerangka Panel — Fase 3′
- ❌ Dock berisi ikon aplikasi, Launcher, Settings GUI — Fase 4′
- ❌ Kontrol pemutaran musik (butuh izin baru via revisi dokumen §10.7)
- ❌ Widget marketplace, per-monitor, export/import tema — v1.5/ditunda
