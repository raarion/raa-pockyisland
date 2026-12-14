# ADR-0004 — Fase 1: Fondasi Shell, Config Ter-versi & Kualitas

| Field | Isi |
| :--- | :--- |
| **Status** | ✅ **ACCEPTED** |
| **Tanggal** | 14 Desember 2026 |
| **Pemilik keputusan** | Penanggung Jawab Proyek |
| **Terkait** | Charter §11 (Fase 1), D-02, D-04, D-06, D-07, D-08, D-11; ADR-0001 |
| **Menggantikan** | — |

---

## 1. Konteks

Fase 0 lulus (ADR-0001) dan Fase 1 dimulai sesuai syarat: gate PASS, ADR
ditandatangani, `main` bersih. Fase 1 meletakkan fondasi produksi — config
yang tidak bisa merusak aplikasi, log yang bisa didiagnosis, dan CI yang
menjaga kualitas sejak commit pertama — **sebelum** fitur produktif (Fase 2+).

## 2. Keputusan

1. **Satu crate, dua wajah.** `src-tauri` adalah package `raa-app` dengan
   lib target `raa_core` + bin `raa-pockyisland`. Logika domain (config,
   diagnostik, X11, state machine, merge dock, validator manifest) hidup di
   lib sebagai fungsi murni yang bisa diuji tanpa Tauri; `main.rs` hanya
   penghimpun (wiring) tray/jendela/IPC. Alasan: unit test domain tidak
   membutuhkan WebKitGTK atau X server.
2. **Workspace Cargo** di root: `members = [spike, src-tauri]`. Probe Fase 0
   tetap di-build lewat workspace yang sama; `phase0-check.sh` diperbarui
   membaca binary dari `target/` root (bukan `spike/target/`).
3. **Konfigurasi v1 sesuai Lampiran B.1 charter**, `deny_unknown_fields` aktif:
   field baru (mis. `monitor` milik v1.5) ditolak sampai ada versi baru —
   pemunculan skema diam-diam adalah bug kelas konfigurasi.
4. **Migration chain eksplisit** di `config::migrate()`; backup `.bak` sebelum
   tulis migrasi; berkas rusak diarsipkan `.broken` + default aman; tulis
   atomik (tmp+rename). Aplikasi tidak pernah crash karena config.
5. **Penempatan jendela dihitung dari geometri monitor primer (D-07/D-13)**,
   fraksi terhadap layar, dalam `windows::place_role()` — satu tempat
   matematika piksel. 1366x768 adalah lantai acuan dan diuji unit.
6. **ACL dua lapis (D-04).** Lapis 1: `capabilities/*.json` per label jendela
   (island/dock/panel/settings/diagnostics; widget sengaja belum ada — Fase 2
   yang memberi izin per manifest). Lapis 2: backend menolak `config_save`
   dari jendela selain `settings` dan mencatatnya ke log.
7. **Logging `tracing`** ke `logs/` di direktori data aplikasi (rolling harian)
   dan Diagnostics membaca 40 baris terakhir via satu command IPC
   `diagnostics_snapshot` (D-11).
8. **Compositor mati (D-08)** terdeteksi saat startup; frontend mengaplikasikan
   `data-solid-mode` → CSS variabel surface jadi solid. Di sandbox headless
   jalur ini benar-benar terpicu (tanpa WM) dan tercatat di log.

## 3. Konsekuensi

**Positif**

- 38 unit test domain murni berjalan < 1 detik tanpa display (cocok CI).
- Smoke test headless Xvfb 1366x768: aplikasi hidup 25 s, 5 jendela dibuat
  pada posisi benar, tray aktif, log tertulis, config default aman.
- CI kini menguji frontend (TS strict + build) dan workspace Rust penuh.

**Negatif / diterima**

- `tauri.conf.json` window config kosong; semua jendela dibuat dari Rust —
  deklaratif ala Tauri template hilang. Diterima: penempatan dinamis dari
  geometri monitor primer memang tidak bisa dinyatakan statis di JSON.
- Tidak ada global shortcut aktif di build sandbox (Xvfb tanpa WM tidak
  menyediakan XKB grab yang berfungsi); pemasangan shortcut ada di jalur
  dan dicatat sebagai `warn` bila gagal — bukan crash.
- Ikon PoKo berupa pill statis yang dihasilkan skrip (bukan seni final);
  identitas visual matang menunggu Fase 8.

## 4. Bukti Eksekusi (sandbox, 14 Des 2026)

| Item | Hasil |
| :--- | :--- |
| `cargo test --all` | 38 passed, 0 failed (raa-core) |
| `cargo clippy --all-targets -- -D warnings` | bersih |
| `cargo fmt --all --check` | bersih |
| `npm run build` | TS strict + Vite OK, 5 entri jendela |
| Smoke Xvfb 1366x768 | aplikasi berjalan; jendela island 410x69 @ (478,0), dock 683x77 @ (342,691) |
| Log aplikasi | `compositor tidak terdeteksi — mode solid fallback WAJIB (D-08)` tercatat; 5 jendela + tray + autostart tersedia |
| Gate Fase 0 ulang | `--e2e` PASS setelah restuktur workspace |

Catatan lingkungan sandbox: tidak ada `sudo`; WebKitGTK 2.54.3 dan seluruh
rantai GTK di-ekstrak ke `/tmp` dan ditaut via `PKG_CONFIG_PATH` /
`LD_LIBRARY_PATH`. **Mesin target (Mint XFCE) tidak membutuhkan trik ini** —
dependensi terpasang normal via apt (lihat COMMANDS.md bagian prasyarat).

## 5. Alternatif yang Ditolak

| Alternatif | Kenapa ditolak |
| :--- | :--- |
| Crate terpisah `raa-core` di luar `src-tauri` | Menambah layout tanpa manfaat: lib target dalam satu package sudah memberi batas uji yang sama. |
| Membuat jendela via `app.windows[]` tauri.conf.json | Posisi bergantung geometri primer runtime (D-07) — statis JSON tidak cukup. |
| Menunda solid-mode sampai ada tema (Fase 8) | D-08 menyatakan wajib sejak awal; jalurnya murah (data attribute + CSS var). |
| Membangun UI Settings lengkap sekarang | Scope freeze D-12: Settings minimal masuk Fase 7; Fase 1 hanya fondasi. |

## 6. Tanda Tangan

```
Nama      : Penanggung Jawab Proyek Raa-PockyIsland
Keputusan : DITERIMA — Fase 1 fondasi selesai di sandbox, siap uji mesin target
Tanggal   : 14 Desember 2026
```
