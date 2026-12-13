# Phase 0 — Checklist Eksekusi

> **Fase 0 tidak menghasilkan fitur. Fase 0 menghasilkan kepastian.**
> Tujuan tunggalnya: membuktikan asumsi teknis paling berisiko **sebelum** satu
> baris kode produk ditulis — supaya kegagalan terjadi murah, sekarang, bukan
> setelah berminggu-minggu kerja.
>
> Acuan: `Raa-PockyIsland.md` §11 (Fase 0), keputusan D-01, D-03, D-07, D-08, D-09, D-11.

**Legenda:** `[ ]` belum · `[x]` selesai · `[~]` selesai dengan catatan/warning · `[-]` tidak berlaku

| Meta | Isi |
| :--- | :--- |
| Pemilik fase | Penanggung Jawab Proyek |
| Prasyarat masuk | Toolchain Rust, akses sesi X11, repo ter-bootstrap |
| Syarat keluar | Semua item **Gate Wajib** lulus + ADR-0001 ditandatangani |
| Status saat ini | **Gate LULUS di mesin target (13 Des 2026)** — lihat ADR-0001. Sisa: uji manual C-1…C-6 |

---

## 0. Ringkasan Status

| Kelompok | Total | Selesai | Catatan |
| :--- | ---: | ---: | :--- |
| A. Persiapan & toolchain | 6 | 0 | |
| B. Validasi teknis (V-01…V-09) | 9 | **9** | ✅ PASS semua — ADR-0001 §3.2 |
| C. Uji perilaku kritis | 6 | 0 | risiko tertinggi proyek |
| D. Bootstrap repositori & GitHub | 9 | 0 | |
| E. Dokumentasi & keputusan | 5 | 0 | |
| F. Serah terima ke Fase 1 | 5 | 0 | |

**Aturan gate:** jika satu item bertanda 🔴 gagal, Fase 1 **tidak dimulai**.
Item bertanda 🟡 boleh gagal dengan catatan mitigasi tertulis di ADR-0001.

---

## A. Persiapan & Toolchain

- [ ] **A-1 🔴** Rust stable terpasang dan terbaru
  ```bash
  rustup update stable && cargo --version && rustc --version
  ```
  *Bukti:* versi tercatat di ADR-0001.

- [ ] **A-2 🔴** Dependensi build Tauri v2 tersedia di mesin target
  ```bash
  sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file \
    libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
  pkg-config --modversion webkit2gtk-4.1
  ```
  *Bukti:* versi WebKitGTK ≥ 4.1 tercatat.

- [ ] **A-3 🔴** Sesi X11 aktif (bukan Wayland)
  ```bash
  echo "session=$XDG_SESSION_TYPE display=$DISPLAY"
  ```
  Harapan: `session=x11`, `DISPLAY=:0` (atau serupa).

- [ ] **A-4 🟡** Compositor XFCE aktif
  ```bash
  xfconf-query -c xfwm4 -p /general/use_compositing      # harapan: true
  ```
  Jika `false`: aktifkan lewat *Settings → Window Manager Tweaks → Compositor*.
  Jika tetap mati, catat sebagai dasar wajib **mode solid fallback** (D-08).

- [ ] **A-5 🟡** Utilitas diagnostik tersedia (hanya untuk verifikasi manual)
  ```bash
  sudo apt install -y x11-utils xdotool wmctrl
  ```

- [ ] **A-6 🟡** Git & identitas commit benar
  ```bash
  git config user.name && git config user.email
  ```

---

## B. Validasi Teknis Otomatis (V-01 … V-09)

Jalankan gate:

```bash
./scripts/phase0-check.sh
```

- [x] **B-1 🔴 V-01 Display X11 dapat dijangkau** — probe terhubung ke X server.
- [x] **B-2 🔴 V-02 Geometri monitor primer terbaca** — RandR melaporkan monitor primer; resolusi & offset tercatat (dasar penempatan Island/Dock, D-07).
- [x] **B-3 🔴 V-03 Compositor terdeteksi** — `_NET_WM_CM_S0` dimiliki; jika tidak, jalur mode solid wajib terbukti (D-08).
- [x] **B-4 🔴 V-04 Atom EWMH yang dibutuhkan diiklankan** — `_NET_CLIENT_LIST`, `_NET_WM_STATE_FULLSCREEN`, `_NET_ACTIVE_WINDOW`, `_NET_WM_ICON`, `_NET_CURRENT_DESKTOP`, `_NET_WM_WINDOW_TYPE_DOCK`.
- [x] **B-5 🔴 V-05 Daftar jendela bisa dibaca event-driven** — `PropertyNotify` diterima < 500 ms. **Jika gagal, D-09 harus ditinjau ulang** karena Dock akan terpaksa polling.
- [x] **B-6 🔴 V-06 Deteksi fullscreen berfungsi** — jumlah jendela fullscreen terbaca dari `_NET_WM_STATE`.
- [x] **B-7 🔴 V-07 Posisi kursor global terbaca & murah** — `XQueryPointer` avg < 5000 µs. Nilai terukur dicatat.
- [x] **B-8 🔴 V-08 Faktor skala HiDPI diketahui** — dari `Xft.dpi` atau DPI fisik layar.
- [x] **B-9 🟡 V-09 Baseline resource tercatat** — RSS probe sebagai titik awal pembanding target 150–250 MiB (§14).

**Hasil terukur (13 Des 2026, Linux Mint 22.3, 1366x768, xfwm4):**

| Check | Angka |
| :--- | :--- |
| V-05 event | 777 µs |
| V-07 pointer | avg 222 µs / peak 6985 µs |
| V-08 HiDPI | Xft.dpi 96 → scale 1.00 |
| V-09 RSS | 2.4 MiB |

**Bukti wajib disimpan:**

- [ ] **B-10** Laporan JSON ada di `reports/phase0-report-*.json` dan dilampirkan ke issue `[Fase 0]`.
- [ ] **B-11** Output konsol (verdict + note) disalin ke ADR-0001 bagian *Hasil Terukur*.

---

## C. Uji Perilaku Kritis (Manual — Tidak Bisa Diotomatisasi Penuh)

Ini inti Fase 0. Empat uji pertama adalah **risiko nomor satu** proyek.

- [ ] **C-1 🔴 Click-through jendela transparan (risiko X-01)** — ⚠ **GERBANG WAJIB FASE 6** (D-15)
  Buka jendela Tauri transparan kecil di tepi bawah, set `setIgnoreCursorEvents(true)`,
  lalu klik area yang tertutup jendela tersebut.
  *Lulus jika:* klik sampai ke desktop/ikon di bawahnya.
  *Jika gagal:* desain auto-hide Dock (Fase 6) harus dirancang ulang — laporkan sebelum lanjut.

- [ ] **C-2 🔴 Transparansi nyata dengan compositor hidup**
  Jendela transparan harus memperlihatkan wallpaper di belakangnya, bukan kotak hitam.
  *Lulus jika:* latar tembus pandang dan blur (jika dipakai) bekerja.

- [ ] **C-3 🔴 Mode solid fallback saat compositor dimatikan**
  Matikan compositor (`xfconf-query -c xfwm4 -p /general/use_compositing -s false`),
  jalankan aplikasi. *Lulus jika:* aplikasi mendeteksi kondisi ini dan tetap dapat dipakai
  dengan latar solid, tanpa crash dan tanpa kotak hitam.

- [ ] **C-4 🔴 Penempatan presisi di monitor primer**
  Posisikan jendela `TopCenter` dan `BottomCenter`. *Lulus jika:* menempel tepat di tengah
  atas/bawah pada monitor primer, termasuk saat taskbar XFCE mengubah *work area*.

- [ ] **C-5 🟡 Perilaku `alwaysOnTop` + fullscreen**
  Buka video/presentasi fullscreen. *Lulus jika:* mekanisme deteksi (V-06) memberi sinyal
  yang bisa dipakai untuk menyembunyikan Island/Dock (D-08).

- [ ] **C-6 🟡 Biaya polling kursor saat Dock tersembunyi**
  Ukur CPU saat polling 150–250 ms berjalan. *Lulus jika:* dampak CPU dapat diabaikan
  (< 1% pada mesin target). Catat angka aktual.

---

## D. Bootstrap Repositori & GitHub

- [ ] **D-1 🔴** `.gitignore` mencegah artefak build & rahasia masuk repo (`target/`, `node_modules/`, `.env`).
- [ ] **D-2 🔴** Repo lokal bersih: `git status` tanpa file tak terlacak yang tidak diinginkan.
- [ ] **D-3 🔴** Token GitHub disiapkan **tanpa** masuk shell history
  ```bash
  install -m 600 /dev/stdin ~/.gh-token <<< 'ghp_xxx'
  export GITHUB_TOKEN="$(cat ~/.gh-token)"
  ```
- [ ] **D-4 🔴** Dry-run bootstrap bersih (tidak ada panggilan jaringan)
  ```bash
  ./scripts/bootstrap-repo.sh --owner <akun> --dry-run --yes
  ```
- [ ] **D-5 🔴** Bootstrap nyata berhasil
  ```bash
  ./scripts/bootstrap-repo.sh --owner <akun> --yes
  ```
- [ ] **D-6 🟡** Branch protection aktif (butuh repo publik **atau** akun Pro — batasan GitHub)
- [ ] **D-7 🟡** Label fase & area terbentuk (21 label)
- [ ] **D-8 🟡** Issue Fase 0 & Fase 1 terbentuk (5 issue)
- [ ] **D-9 🟡** CI hijau pada commit pertama (`Actions → CI`)

---

## E. Dokumentasi & Keputusan

- [ ] **E-1 🔴** `docs/adr/ADR-0001-phase0-findings.md` diisi dengan **hasil nyata**, bukan template.
- [ ] **E-2 🔴** Setiap warning (compositor mati, atom hilang, latensi kursor tinggi) memiliki mitigasi tertulis.
- [ ] **E-3 🟡** `README.md` diperbarui: status fase, cara menjalankan gate, tautan laporan.
- [ ] **E-4 🟡** `CHANGELOG.md` mencatat penambahan Fase 0.
- [ ] **E-5 🟡** `docs/PHASE0-RUNBOOK.md` terverifikasi bisa diikuti orang lain tanpa bertanya.

---

## F. Serah Terima ke Fase 1

- [x] **F-1 🔴** Verdict gate: **GATE LULUS** (13 Des 2026).
- [ ] **F-2 🔴** Tidak ada item 🔴 yang gagal — semua V-* PASS; C-1 masih terbuka sebagai syarat Fase 6, bukan Fase 1.
- [x] **F-3 🔴** ADR-0001 diisi dan ditandatangani — status *DITERIMA DENGAN SYARAT*.
- [x] **F-4 🟡** Keputusan turunan dicatat di charter: **D-13, D-14, D-15**.
- [ ] **F-5 🟡** Branch `feat/phase-1-shell-foundation` dibuat dari `main` yang sudah hijau.

---

## Template Laporan Hasil (salin ke ADR-0001)

```
Tanggal        :
Mesin          : <distro, versi, DE>
Sesi           : X11 / Wayland   Display:
Compositor     : aktif / mati (nama)
WebKitGTK      : versi
Monitor primer : <WxH> @ (<x>,<y>)   HiDPI scale:
Verdict probe  : PASS / PASS WITH WARNINGS / BLOCKED
Laporan JSON   : reports/<nama-file>.json

Hasil per check:
  V-01 ... V-09 : <PASS/WARN/FAIL + angka terukur>

Uji manual:
  C-1 click-through      : lulus / gagal / tidak diuji  — catatan:
  C-2 transparansi       : ...
  C-3 mode solid         : ...
  C-4 penempatan         : ...
  C-5 fullscreen         : ...
  C-6 biaya polling CPU  : ... % CPU

Warning & mitigasi:
  1.
  2.

Keputusan:
  [ ] Lanjut ke Fase 1
  [ ] Lanjut dengan syarat: ......
  [ ] Tunda — alasan: ......

Ditandatangani: ....................  Tanggal: ..........
```

---

## Yang **Bukan** Tugas Fase 0

Agar tidak terjadi *scope creep* (D-12):

- ❌ Menulis UI Island, Dock, Panel — itu Fase 3–7.
- ❌ Mengimplementasikan widget engine — itu Fase 2.
- ❌ Memilih palet warna atau membuat tema — itu Fase 8.
- ❌ Menyempurnakan packaging `.deb` — itu Fase 11.
- ❌ Menambah fitur di luar charter, sekecil apa pun, tanpa revisi dokumen.
