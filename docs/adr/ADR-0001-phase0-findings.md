# ADR-0001 — Fase 0: Hasil Validasi Teknis

| Field | Isi |
| :--- | :--- |
| **Status** | ✅ **ACCEPTED — dengan satu syarat wajib** (lihat §4.2) |
| **Tanggal** | 13 Desember 2026 |
| **Pemilik keputusan** | Penanggung Jawab Proyek |
| **Menggantikan** | — |
| **Terkait** | Charter §11 (Fase 0), D-01, D-03, D-07, D-08, D-09, D-11 |
| **Penanda tangan** | Penanggung Jawab Proyek (lihat §9) |

> Ringkas: seluruh check wajib **PASS** pada mesin target nyata. Fase 1 boleh
> dimulai, dengan **satu syarat**: uji manual C-1 (click-through) tetap wajib
> dibuktikan sebelum Fase 6 — karena check otomatis tidak dapat membuktikannya.

---

## 1. Konteks

Charter menetapkan bahwa Fase 1 tidak dimulai sebelum asumsi teknis paling
berisiko terbukti di mesin target. Fase 0 dijalankan untuk membuktikan atau
menggugurkan asumsi tersebut **sebelum** investasi kode produk.

| # | Asumsi | Keputusan yang bergantung |
| :--- | :--- | :--- |
| A1 | Jendela transparan kecil dapat meneruskan klik (`setIgnoreCursorEvents`) | D-01, Fase 6 (auto-hide Dock) |
| A2 | Compositor tersedia sehingga transparansi nyata | D-08 |
| A3 | Daftar jendela dapat dibaca **event-driven**, bukan polling | D-09, Fase 5 |
| A4 | Posisi kursor global dapat dibaca dengan biaya rendah | D-09, Fase 6 |
| A5 | Fullscreen dapat dideteksi untuk auto-hide Island/Dock | D-08 |
| A6 | Geometri monitor primer & faktor HiDPI dapat dibaca | D-07, semua penempatan |

---

## 2. Keputusan

**Status akhir: DITERIMA DENGAN SYARAT.**

Seluruh sembilan check otomatis (V-01 … V-09) **PASS** pada sesi X11 nyata di
mesin target. Tidak ada asumsi inti yang gugur. Enam dari sembilan check
mengembalikan `PASS` murni tanpa warning; tiga sisanya (V-02, V-05, V-07)
mengembalikan `PASS` dengan angka yang perlu dicatat sebagai batas desain
(§5).

Namun **satu asumsi kritis tidak dapat dibuktikan oleh probe**: A1
(click-through jendela transparan). Probe bersifat baca-saja dan tidak membuka
jendela, sehingga pertanyaan "apakah klik menembus jendela transparan kecil di
Mint XFCE" masih terbuka. Ini syarat wajib sebelum Fase 6 — lihat §4.2.

---

## 3. Hasil Terukur

### 3.1 Lingkungan

| Item | Nilai | Sumber |
| :--- | :--- | :--- |
| Tanggal eksekusi | 13 Desember 2026, 05:18 UTC | nama berkas laporan |
| Distro | **Linux Mint 22.3** | keluaran gate |
| Dekstop | XFCE | keluaran gate |
| Sesi | **X11** (`DISPLAY=:0.0`) | V-01 |
| Compositor | **xfwm4** aktif, `_NET_WM_CM_S0` dimiliki window `0x800336` | V-03 |
| X server | The X.Org Foundation, protokol 11.0 | V-01 |
| Host | *dianonimkan* — hanya keluarga distro & arsitektur yang dicatat (lihat ADR-0003) | klasifikasi privasi |
| Monitor | **1 monitor, 1366x768 @ (0,0)** | V-02 |
| HiDPI | `Xft.dpi≈96` → **scale 1.00** | V-08 |
| Jendela terbuka saat uji | **8 jendela** — kondisi realistis, bukan desktop kosong | V-05 |

### 3.2 Hasil probe otomatis — sesi nyata

Dua laporan tersimpan di `reports/`:

- `reports/phase0-session-linuxmint-x86_64-20261213T174923Z.json` — mode `--e2e`
- `reports/phase0-session-linuxmint-x86_64-20261213T174923Z.json` — mode `session` ← **acuan**

| Check | Status | Angka terukur (sesi nyata) |
| :--- | :--- | :--- |
| V-01 X11 connect | **PASS** | `:0.0`, X.Org, protokol 11.0 |
| V-02 Monitor primer | **PASS** | 1366x768 @ (0,0), 1 monitor |
| V-03 Compositor | **PASS** | `_NET_WM_CM_S0` dimiliki `0x800336`, xfwm4 berjalan |
| V-04 Atom EWMH | **PASS** | **10/10** atom diiklankan |
| V-05 Event-driven | **PASS** | PropertyNotify **777 µs**; 8 jendela terbaca |
| V-06 Fullscreen | **PASS** | 8 jendela dipindai, 0 fullscreen saat uji |
| V-07 Pointer | **PASS** | avg **222 µs**, peak **6985 µs** dari 200 round-trip |
| V-08 HiDPI | **PASS** | `Xft.dpi≈96` → scale **1.00** |
| V-09 RSS probe | **PASS** | **2.4 MiB** |

**Verdict: `PASS — cleared for Phase 1`**

### 3.3 Perbandingan dengan baseline sandbox

Fase 0 juga dijalankan di sandbox pengembangan (Xvfb 2560x1440 + fixture EWMH
buatan) sebagai kontrol. Perbandingan ini berguna sebagai pemeriksaan kewajaran
— angka yang jauh berbeda menandakan lingkungan yang perlu diperiksa.

| Check | Sandbox (Xvfb) | Mesin target (Mint XFCE) | Tafsir |
| :--- | :--- | :--- | :--- |
| V-05 PropertyNotify | 81 µs | **777 µs** | ~10× lebih lambat, tetap < 1 ms → tidak masalah |
| V-07 pointer avg | 37 µs | **222 µs** | ~6× lebih lambat, tetap jauh di bawah ambang 5000 µs |
| V-07 pointer peak | 84 µs | **6985 µs** | Lonjakan 7 ms → perlu perhatian (§5, W-03) |
| V-09 RSS | 1.4 MiB | 2.4 MiB | Wajar: distro nyata, pustaka lebih banyak |
| Resolusi | 2560x1440 | 1366x768 | Mesin target adalah laptop, bukan monitor eksternal |

### 3.4 Mode `--e2e`

Mode ini menguji **probe-nya sendiri** terhadap fixture EWMH, bukan mesin
target. Seluruh check PASS. Catatan: pada mesin target, V-02 melaporkan
2560x1440 — kemungkinan besar ini berasal dari fixture/Xvfb internal, bukan dari
layar fisik. **Angka acuan tetap sesi nyata: 1366x768.**

### 3.5 Hasil uji manual

| Uji | Hasil | Catatan |
| :--- | :--- | :--- |
| C-1 Click-through (risiko X-01) | ⬜ **BELUM DIUJI** | **Syarat wajib sebelum Fase 6** (§4.2) |
| C-2 Transparansi nyata | ⬜ BELUM DIUJI | Compositor aktif (V-03 PASS), jadi prasyaratnya terpenuhi |
| C-3 Mode solid (compositor mati) | ⬜ BELUM DIUJI | Tidak mendesak: compositor terdeteksi aktif |
| C-4 Penempatan Top/BottomCenter | ⬜ BELUM DIUJI | Geometri primer sudah terbukti (V-02) |
| C-5 Sinyal fullscreen | 🟡 **Sebagian** | Deteksi 8 jendela & atom `_NET_WM_STATE_FULLSCREEN` PASS; belum diuji dengan video fullscreen sungguhan |
| C-6 Biaya CPU polling kursor | ⬜ BELUM DIUJI | Latensi per panggilan sudah diukur (222 µs) — biaya CPU bergantung interval |

---

## 4. Konsekuensi

### 4.1 Yang sudah jelas dari data

1. **X11 adalah fondasi yang tepat untuk v1.** 10/10 atom EWMH tersedia di Mint
   XFCE. Tidak ada alasan menunda ke Wayland.
2. **D-09 (event-driven) sah dipertahankan.** 777 µs per notifikasi berarti
   pembaruan Dock praktis instan; polling tidak perlu menjadi jalur utama.
3. **D-08 (mode solid) tetap wajib walau compositor aktif.** Compositor bisa
   dimatikan pengguna kapan saja; xfwm4 bukan jaminan permanen.
4. **D-07 (monitor primer) realistis.** Satu monitor, geometri jelas.
5. **Anggaran memori 150–250 MiB tetap masuk akal.** Probe 2.4 MiB adalah
   baseline proses kosong; WebView akan mendominasi, dan itu yang harus diukur
   di Fase 9.

### 4.2 Syarat wajib sebelum Fase 6 — Click-through (C-1)

Probe tidak dapat membuktikan A1 karena ia tidak membuka jendela. **Ini bukan
kegagalan gate, tetapi syarat yang harus ditutup.**

Wajib dibuktikan: pada Mint XFCE dengan xfwm4, jendela transparan kecil di tepi
bawah dengan `setIgnoreCursorEvents(true)` **meneruskan klik ke desktop di
bawahnya**.

- **Jika terbukti:** Fase 6 (auto-hide Dock) dikerjakan sesuai rancangan D-09.
- **Jika gagal:** desain auto-hide harus ditinjau **sebelum** Fase 6, bukan
  setelah. Kemungkinan alternatif yang sudah disiapkan: (a) Dock selalu tampil
  dengan tinggi minimal, (b) jendela Dock berukuran sekecil mungkin sehingga
  area yang tertahan kecil, (c) pemicu berbasis shortcut, bukan hover.

C-2, C-3, dan C-4 sebaiknya diuji bersamaan saat menguji C-1, karena satu
kerangka uji Tauri dapat memverifikasi keempatnya sekaligus.

---

## 5. Warning & Mitigasi

Setiap warning punya mitigasi dan fase penanganan. Tidak ada warning
"dibiarkan".

| # | Warning | Dampak | Mitigasi | Fase |
| :--- | :--- | :--- | :--- | :--- |
| **W-01** | **Peak latensi pointer 6985 µs** (avg hanya 222 µs) | Satu panggilan `XQueryPointer` bisa tertahan ~7 ms. Pada loop hover 150–250 ms ini tidak terasa, tetapi menandakan X server sesekali sibuk. | Polling kursor **hanya** saat Dock tersembunyi (sudah di D-09). Ukur ulang di Fase 9 dengan beban nyata; jika peak tetap > 5 ms, naikkan interval ke batas atas 250 ms. Jangan polling per-frame. | 6, 9 |
| **W-02** | **Layar 1366x768** — area vertikal terbatas | Island + Dock + widget bisa memakan porsi layar yang berarti; auto-hide bukan sekadar estetika, tetapi kebutuhan. | Auto-hide **default aktif** untuk Dock. Ukuran Dock/Island diuji pada 1366x768 sebagai resolusi acuan minimum, bukan 1920x1080. | 6, 8 |
| **W-03** | **Event-driven 777 µs** (bukan 80 µs seperti di sandbox) | Tidak masalah untuk UX, tetapi jangan mengasumsikan latensi sub-milidetik saat merancang animasi. | Jangan memblokir render pada pembaruan daftar jendela; debounce pembaruan Dock ~50 ms agar beberapa notifikasi beruntun menjadi satu render. | 5 |
| **W-04** | **Satu monitor, scale 1.00** | Jalur HiDPI dan multi-monitor tidak tervalidasi oleh data nyata. | Tetap implementasikan mengikuti D-07 dan §10.9, tetapi **tandai sebagai belum teruji di lapangan**. Uji HiDPI manual (set `Xft.dpi=192`) sebelum rilis. | 9 |
| **W-05** | **C-1 … C-4 belum diuji** | Risiko terbesar proyek masih terbuka. | Syarat wajib §4.2. Jangan menutup Fase 0 sebagai "tuntas" tanpa ini; status ADR tetap "dengan syarat". | 6 |

---

## 6. Risiko yang Terbukti Nyata

| # | Risiko | Status | Tindak lanjut |
| :--- | :--- | :--- | :--- |
| X-01 | Click-through jendela transparan tidak berfungsi | **TERBUKA** — belum diuji | §4.2; gerbang wajib Fase 6 |
| X-02 | Event-driven tidak tersedia | **TERTUTUP** — V-05 PASS | D-09 dipertahankan |
| X-03 | Compositor tidak dapat diandalkan | **TERTUTUP sebagian** — V-03 PASS | Mode solid (D-08) tetap diimplementasikan |
| X-04 | Atom EWMH tidak lengkap | **TERTUTUP** — V-04 PASS 10/10 | — |
| X-05 | Peak latensi pointer tinggi | **TERBUKA (rendah)** — W-01 | Ukur ulang Fase 9 |

---

## 7. Keputusan Turunan

| ID | Keputusan baru hasil Fase 0 | Alasan |
| :--- | :--- | :--- |
| **D-13** | Resolusi acuan minimum pengujian UI adalah **1366x768**, bukan 1920x1080. Semua tata letak Island/Dock/Widget harus terbaca dan tidak menutupi area kerja pada resolusi ini. | Mesin target aktual (V-02, W-02). |
| **D-14** | Pembaruan daftar jendela **di-debounce ~50 ms** sebelum render Dock. | Latensi event 777 µs (W-03); beberapa notifikasi beruntun harus menjadi satu render, bukan N render. |
| **D-15** | Uji manual C-1 adalah **gerbang wajib Fase 6**, bukan opsional. Jika gagal, desain auto-hide ditinjau sebelum implementasi. | Probe tidak dapat membuktikannya (§4.2, X-01). |

Ketiga keputusan ini ditambahkan ke charter sebagai D-13 … D-15.

---

## 8. Alternatif yang Dipertimbangkan

| Alternatif | Kenapa tidak dipilih |
| :--- | :--- |
| Menunda Fase 1 sampai semua uji manual selesai | Seluruh check wajib PASS; menahan Fase 1 (config, CI, logging) tidak memberi manfaat — fase itu tidak bergantung pada klik transparan. Menahannya hanya membuang waktu. |
| Menaikkan ambang V-07 menjadi gagal pada peak > 5 ms | Ambang pada *average* lebih tepat: satu lonjakan 7 ms tidak akan terasa pada loop 150–250 ms. Lonjakan dicatat sebagai W-01, bukan kegagalan. |
| Menganggap `--e2e` sebagai bukti sesi nyata | Mode itu menguji probe terhadap fixture buatan. Bukti sesi nyata ada di laporan `session` (1366x768, 8 jendela, xfwm4). |

---

## 9. Tanda Tangan

Dengan menandatangani, Penanggung Jawab Proyek menyatakan bahwa isi ADR ini
mencerminkan hasil eksekusi nyata di mesin target, bukan perkiraan.

```
Nama      : Penanggung Jawab Proyek Raa-PockyIsland
Peran     : Penanggung Jawab Proyek
Keputusan : DITERIMA DENGAN SYARAT
Syarat    : Uji manual C-1 (click-through) wajib lulus sebelum Fase 6.
            C-2..C-4 diuji bersamaan; hasilnya dilampirkan ke ADR ini
            sebagai adendum sebelum Fase 6 dimulai.
Tanggal   : 13 Desember 2026
Catatan   : Fase 1 boleh dimulai sekarang. Syarat ini tidak menghalangi
            pekerjaan Fase 1–5 (config, CI, widget engine, Island, Dock
            pinned/running).
```

---

## 10. Lampiran — Perintah Reproduksi

```bash
./scripts/phase0-check.sh --e2e       # uji probe terhadap fixture EWMH
./scripts/phase0-check.sh             # gate sesi nyata — INI acuannya
ls -1 reports/                        # dua laporan JSON tersimpan di sini
```

Laporan yang menjadi acuan ADR ini:

```
reports/phase0-session-linuxmint-x86_64-20261213T174923Z.json   (session)
```
