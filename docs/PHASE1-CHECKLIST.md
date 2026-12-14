# Fase 1 — Checklist Eksekusi

> Fase 1 meletakkan fondasi produksi: struktur repo, config ter-versi,
> logging, jendela terpusat, tray, CI. **Bukan** fase fitur — tidak ada
> Island state, tidak ada widget engine, tidak ada dock berisi aplikasi.

Acuan: `Raa-PockyIsland.md` §11 (Fase 1), keputusan D-02, D-04, D-06, D-07,
D-08, D-11. Keputusan arsitekturtur fase ini: `docs/adr/ADR-0004-phase1-shell-foundation.md`.

**Legenda:** `[ ]` belum · `[x]` selesai · `[~]` selesai dengan catatan · `[-]` tidak berlaku

| Meta | Isi |
| :--- | :--- |
| Pemilik fase | Penanggung Jawab Proyek |
| Branch | `feat/phase-1-shell-foundation` |
| Prasyarat masuk | Gate Fase 0 PASS, ADR-0001 ditandatangani, `main` bersih |
| Syarat keluar | Semua item 🔴 lulus + CI hijau + uji manual M-1..M-3 di mesin target |

---

## 0. Ringkasan Status

| Kelompok | Total | Selesai |
| :--- | ---: | ---: |
| A. Struktur repo & scaffold | 6 | 6 (sandbox) |
| B. Config ter-versi (D-06) | 8 | 8 — 38 unit test |
| C. Logging & Diagnostics (D-11) | 5 | 5 |
| D. Manajemen jendela (D-07/D-08) | 6 | 5; 1 catatan |
| E. Tray, shortcut, autostart | 4 | 3; shortcut catatan sandbox |
| F. Keamanan ACL & CSP (D-04) | 4 | 4 |
| G. CI & gate lokal | 6 | 6 |
| H. Uji manual mesin target | 3 | 0 — **menunggu Anda** |

---

## A. Struktur repo & scaffold

- [x] **A-1 🔴** Workspace Cargo: `spike` + `src-tauri` dalam satu `Cargo.toml`
- [x] **A-2 🔴** Scaffold `src-tauri` (lib `raa_core` + bin `raa-pockyisland`)
  sesuai struktur charter §10.3 (`config/ windows/ widgets/ dock/ island/ system/ ipc/ diagnostics/`)
- [x] **A-3 🔴** Frontend Vite + TypeScript strict, satu entri HTML per peran jendela
- [x] **A-4 🟡** Ikon PoKo (pill) via `scripts/gen-icons.py` — placeholder visual, bukan seni final
- [x] **A-5 🔴** `phase0-check.sh` menemukan binary probe setelah restuktur workspace
- [x] **A-6 🔴** `.gitignore` menutup `target/` root, `node_modules/`, `dist/`, `src-tauri/gen/schemas/`

## B. Config ter-versi (D-06)

- [x] **B-1 🔴** Skema v1 sesuai Lampiran B.1 charter, `deny_unknown_fields`
- [x] **B-2 🔴** Baca → validasi → migrasi → backup `.bak` → tulis atomik
- [x] **B-3 🔴** Config rusak → arsip `.broken` + default aman, tidak crash
- [x] **B-4 🔴** Versi masa depan ditolak dengan pesan jelas
- [x] **B-5 🟡** Command IPC `config_get` (semua jendela bawaan) & `config_save` (hanya settings)
- [x] **B-6 🔴** Unit test: default valid, roundtrip, rusak, migrasi, atomik, contoh charter
- [x] **B-7 🟡** Settings GUI minimal: toggle island/dock/panel menulis ke config.json
- [x] **B-8 🟡** Uji manual config rusak di sandbox: lulus (lihat ADR-0004 §4)

## C. Logging & Diagnostics (D-11)

- [x] **C-1 🔴** `tracing` aktif, file rolling harian di `logs/` dir data aplikasi
- [x] **C-2 🔴** Diagnostics page: versi, environment, compositor, monitor, jumlah widget, 40 baris log terakhir
- [x] **C-3 🔴** Semua event penting startup tercatat (compositor, monitor, jendela, autostart)
- [x] **C-4 🟡** Error command IPC tidak menjatuhkan aplikasi
- [x] **C-5 🟡** `tail_log_lines` dibatasi (unit test: baca N baris terakhir saja)

## D. Manajemen jendela (D-07/D-08)

- [x] **D-1 🔴** Satu tempat penempatan: `windows::place_role()` fraksi terhadap monitor primer
- [x] **D-2 🔴** Island top-center, Dock bottom-center, Panel/Settings/Diagnostics tersembunyi
- [x] **D-3 🔴** Transparan, tanpa dekorasi, skip taskbar; island+dock always-on-top
- [x] **D-4 🔴** 1366x768 lantai acuan: unit test lebar island & tinggi gabungan
- [x] **D-5 🟡** Deteksi compositor → mode solid via CSS var `--surface-solid`
- [~] **D-6 🟡** Penempatan via `tauri-plugin-positioner` sebagai re-anchor; hasil
  paling authority tetap `place_role()` — cek konflik saat uji manual C-4 Fase 0

## E. Tray, shortcut, autostart

- [x] **E-1 🔴** Tray PoKo: Settings, Diagnostics, toggle Island/Dock, Keluar
- [x] **E-2 🟡** Autostart manager tersedia (default mati, dikendalikan config/future settings)
- [~] **E-3 🟡** Shortcut panel `Super+Space` dipasang saat startup; di Xvfb tanpa WM
  tidak bisa diverifikasi — uji di mesin target (M-2)
- [x] **E-4 🟡** Kegagalan pemasangan shortcut tercatat `warn`, tidak crash

## F. Keamanan ACL & CSP (D-04)

- [x] **F-1 🔴** `capabilities/*.json` per label jendela; tanpa capability widget (Fase 2′)
- [x] **F-2 🔴** Backend tolak `config_save` dari jendela non-settings + log
- [x] **F-3 🔴** CSP ketat: default-src 'self', tanpa eval, object/frame none
- [x] **F-4 🟡** Unit test `ipc::allowed_caller`: hanya settings menulis, widget tanpa command

## G. CI & gate lokal

- [x] **G-1 🔴** Job `frontend` (npm ci + TS strict + build) di CI
- [x] **G-2 🔴** Job `rust` fmt+clippy+test workspace + probe headless
- [x] **G-3 🔴** Gate lokal dijalankan: fmt/clippy/test 38 lulus, npm build OK
- [x] **G-4 🟡** Job `audit`, `scripts`, `docs` tetap; job `gate` meng-agregasi semua
- [x] **G-5 🟡** PR template diperbarui (workspace + frontend)
- [x] **G-6 🟡** Smoke headless sandbox: aplikasi hidup 25 s, 5 jendela + tray

## H. Uji manual mesin target (🔴 wajib sebelum Fase 2′)

- [ ] **M-1 🔴** `cargo build` + `npm run build` di Mint XFCE nyata, aplikasi berjalan
  dengan tray, jendela island/dock tampil di posisi benar
- [ ] **M-2 🔴** Shortcut `Super+Space` membuka Panel (di mesin nyata dengan WM)
- [ ] **M-3 🔴** Kill config (`echo '{bad' > config.json`), restart aplikasi:
  default aman dipakai, `.broken` terbentuk, Diagnostics menampilkan alasannya

---

## Yang **Bukan** Tugas Fase 1 (scope freeze D-12)

> Nomor fase mengikuti roadmap v1.4 (`Raa-PockyIsland.md` §11, D-19):
> Fase 2′–7′ menggantikan Fase 2–11 lama.

- ❌ Widget engine, manifest loading, WebView per widget — Fase 2′
- ❌ PoKo state machine berjalan (Music/Notification/System) — Fase 3′
- ❌ Dock berisi ikon aplikasi — Fase 4′–5′
- ❌ Launcher/Quick Toggles/menu sistem — Fase 3′–4′
- ❌ Tema selain `default` — Fase 2′
