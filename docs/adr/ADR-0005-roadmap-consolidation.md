# ADR-0005 — Konsolidasi Roadmap: Fase 2–11 menjadi Fase 2′–7′

- Status: Diterima
- Tanggal: 2026-12-14
- Keputusan terkait: D-19 (charter §2); ruang lingkup tetap dibekukan (D-12)

## 1. Konteks

Charter v1.3 memakai Fase 0–11. Fase 0–1 sudah selesai (ADR-0001, ADR-0004).
Fase 2–11 (10 fase) bersifat serial dan dapat digabungkan; setiap fase
menanggung biaya transisi yang sama (branch, PR squash, gate, checklist),
sedangkan beberapa pasangan fase secara alami berbagi konteks teknis
(mis. F4+F7 keduanya berbasis parsing `.desktop`; F5+F6 keduanya perilaku Dock).

## 2. Keputusan

Menggabungkan Fase 2–11 menjadi 6 fase (**Fase 2′–7′**) tanpa mengurangi
Quality Gate. Yang digabungkan adalah **batas fase**, bukan **konten
verifikasi**: setiap Quality Gate fase lama dipertahankan eksplisit di fase
gabungannya dan lulus satu per satu.

Pemetaan lengkap:

| Fase baru | Sumber | Konten inti |
| :--- | :--- | :--- |
| **Fase 2′ — Widget Engine + Konten Bawaan** | F2 + F8 | Pemindai widget, validasi manifest, ACL/izin per widget, WebView per widget, hot reload, 5 widget bawaan (Jam, Cuaca, System Monitor, Music, Calendar), 2 tema Dock |
| **Fase 3′ — PoKo Island + Quick Toggles + Kerangka Panel** | F3 + F7 (Quick Toggles) | State machine 4 status, antrean notifikasi, MPRIS/D-Bus, animasi, Quick Toggles, auto-hide Island saat fullscreen, kerangka minimal Panel |
| **Fase 4′ — Dock Pinned + Launcher + Settings Minimal** | F4 + F7 (Launcher/Settings) | Parsing `.desktop` + ikon, menjalankan pinned apps, pencarian fuzzy Launcher, menu sistem, Settings minimal menulis ke `config.json` |
| **Fase 5′ — Dock Running + Grouping + Auto-Hide + Fullscreen** | F5 + F6 | X11 `PropertyNotify` + `x-win`, merge pinned+running, grouping + badge, fokus, tooltip, context menu, auto-hide/hover, `setIgnoreCursorEvents`, fullscreen |
| **Fase 6′ — Hardening + Packaging Dry-Run** | F9 + F11 (dry-run) | Audit keamanan, optimasi performa, aksesibilitas, kasus tepi, Diagnostics lengkap, dry-run paket `.deb`/AppImage + instalasi bersih |
| **Fase 7′ — Wayland (opsional) + Rilis Final** | F10 + F11 (final) | Verifikasi `WindowProvider` Wayland, signing, rilis final, dokumentasi final |

Fase 0 dan Fase 1 tidak berubah. **F9 (Hardening) sengaja tidak dilebur ke
fase fitur** — ia garis pemisah prototipe→produk; **F10 (Wayland) sengaja
tidak dicampur jalur X11** — anti scope creep.

## 3. Alternatif yang ditolak

- **Tetap 10 fase**: biaya seremonial berulang tanpa manfaat verifikasi
  tambahan.
- **Konsolidasi lebih agresif (F9 dilebur ke fase fitur)**: menghapus garis
  pemisah prototipe→produk; audit keamanan mudah terganggu ritme fitur.
- **Meliburkan Fase 10 ke jalur X11**: scope creep Wayland.

## 4. Dampak

- Charter dinaikkan ke **v1.4**: §11 diganti (Fase 0–1 tetap + 6 fase baru),
  §12.1 dipetakan ulang ke nomor fase baru, §13 (Fase 10 → Fase 7′), §15.2
  (rentang fase baru), Lampiran A dikelompokkan ulang (semua checkbox
  dipertahankan), Lampiran C diperbarui (D-01…D-19), keputusan baru **D-19**,
  baris **D-15** disesuaikan ("gerbang wajib Fase 6" → "Fase 5′"), §9.5
  ("Fase 2" → "Fase 2′"), plus subbab Riwayat Revisi.
- File tersinkron: `README.md` (charter v1.4 / D-01…D-19, daftar fase di luar
  scope, widgets/+themes/ → Phase 2′), `COMMANDS.md` (penunjuk ke Fase 2′),
  `docs/PHASE1-CHECKLIST.md` (nomor fase pada bagian scope freeze).
- **ADR-0001…0004 dan arsip Phase 0 tidak diubah** — nomor fase historis hanya
  berlaku pada dokumen lama.
- Issue/label GitHub untuk Fase 2′–7′ dibuat setelah pembaruan dokumen selesai.

## 5. Tanda tangan

Penanggung Jawab Proyek: ____________  Tanggal: ____________
