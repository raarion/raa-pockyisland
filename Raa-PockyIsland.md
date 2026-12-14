# Raa-PockyIsland

> **"Satu Aplikasi untuk Widget, Panel, Dock, dan Dynamic Island — di atas desktop yang sudah ada."**

| Item | Keterangan |
| :--- | :--- |
| **Nama Proyek** | Raa-PockyIsland |
| **Versi Dokumen** | 1.4 — Konsolidasi Fase 2–11 menjadi 6 fase (D-19) |
| **Status** | **Disetujui & Siap Eksekusi** · Fase 0 selesai (ADR-0001) · Fase 1 selesai di sandbox — uji manual mesin target M-1..M-3 tersisa (ADR-0004) |
| **Tanggal** | 14 Desember 2026 |
| **Penanggung Jawab Proyek** | Pemilik keputusan final atas arsitektur, ruang lingkup, dan standar kualitas rilis |
| **Stack Utama** | Tauri v2 (Rust + HTML/CSS/TypeScript + Vite) |
| **Target Platform Utama** | Linux Mint XFCE (X11), WebKitGTK 4.1, compositor aktif |
| **Target Platform Masa Depan** | Wayland — via abstraksi, bukan rilis pertama |
| **Jenis Produk** | Desktop Experience Layer / Shell Companion |
| **Maskot / Persona** | PoKo (Pocket + Koko/Raa) |

---

## Daftar Isi

1. [Ringkasan Eksekutif](#1-ringkasan-eksekutif)
2. [Keputusan Final & Akuntabilitas](#2-keputusan-final--akuntabilitas)
3. [Perubahan dari v1.0 ke v1.1](#3-perubahan-dari-v10-ke-v11)
4. [Latar Belakang & Permasalahan](#4-latar-belakang--permasalahan)
5. [Visi, Misi & Tujuan Produk](#5-visi-misi--tujuan-produk)
6. [Target Pengguna & Lingkungan Target](#6-target-pengguna--lingkungan-target)
7. [Ruang Lingkup: MVP, v1.5, dan Ditunda](#7-ruang-lingkup-mvp-v15-dan-ditunda)
8. [Konsep Produk](#8-konsep-produk)
9. [Fitur Utama](#9-fitur-utama)
10. [Arsitektur Teknis](#10-arsitektur-teknis)
11. [Roadmap Eksekusi](#11-roadmap-eksekusi)
12. [Strategi Pengujian & Quality Gates](#12-strategi-pengujian--quality-gates)
13. [Risiko & Mitigasi](#13-risiko--mitigasi)
14. [Target Performa & Batasan](#14-target-performa--batasan)
15. [Kriteria Keberhasilan & Definition of Done Rilis](#15-kriteria-keberhasilan--definition-of-done-rilis)
16. [Referensi & Inspirasi](#16-referensi--inspirasi)
17. [Lampiran A — Checklist Eksekusi v1.4](#lampiran-a--checklist-eksekusi-v14)
18. [Lampiran B — Contoh File Konfigurasi & Manifest](#lampiran-b--contoh-file-konfigurasi--manifest)
19. [Lampiran C — Pernyataan Akuntabilitas](#lampiran-c--pernyataan-akuntabilitas)

---

## 1. Ringkasan Eksekutif

Raa-PockyIsland adalah aplikasi *desktop experience layer* berbasis **Tauri v2 (Rust + Web Tech)** yang menyatukan empat elemen desktop ke dalam satu proses terpadu:

1. **PoKo Dynamic Island** — pusat interaksi cerdas di tengah atas layar yang mengembang secara kontekstual.
2. **Raa-Dock** — dock bergaya iOS di tengah bawah layar untuk aplikasi yang dipin dan aplikasi yang sedang berjalan.
3. **Panel & Launcher** — panel tersembunyi untuk launcher aplikasi, pusat kontrol, dan menu sistem.
4. **Sistem Widget Berbasis File** — setiap widget adalah jendela WebView terpisah berisi HTML/CSS/JS yang dapat ditambah, diubah, dan di-*reload* tanpa *rebuild* aplikasi.

**Keputusan arsitektur terpenting di v1.1:** tidak ada jendela fullscreen "Wallpaper Canvas". Wallpaper tetap ditangani desktop environment (XFCE). Widget, Island, dan Dock adalah jendela kecil terpisah yang diposisikan di atas desktop. Keputusan ini diambil untuk menghilangkan masalah *click-through* fullscreen di X11 dan menghemat resource — lihat Keputusan D-01.

Aplikasi ini berjalan **di atas** desktop environment yang sudah ada. Ia tidak mengganti window manager. Jika aplikasi berhenti atau crash, desktop asli tetap berfungsi penuh sebagai fallback.

Dokumen ini adalah **satu-satunya acuan eksekusi**. Semua keputusan di Bagian 2 bersifat final dan menjadi tanggung jawab Penanggung Jawab Proyek.

---

## 2. Keputusan Final & Akuntabilitas

Sebagai Penanggung Jawab Proyek — merangkap perencana, analis, quality control, dan pengambil keputusan — saya menetapkan keputusan berikut. Setiap keputusan dicatat beserta alasan, konsekuensi, dan alternatif yang ditolak, agar dapat dipertanggungjawabkan.

| ID | Keputusan Final | Alasan | Konsekuensi & Alternatif yang Ditolak |
| :--- | :--- | :--- | :--- |
| **D-01** | **Hapus jendela fullscreen Wallpaper Canvas.** Widget, Island, dan Dock adalah jendela kecil terpisah. Wallpaper ditangani XFCE. | Di X11, jendela fullscreen transparan tetap menerima klik dari X Server kecuali memakai X11 Shape Extension yang tidak diekspos Tauri. Canvas fullscreen adalah risiko teknis terbesar dan boros resource. | Ditolak: canvas fullscreen + `pointer-events`. Diterima: model Seelen-UI — jendela per widget. |
| **D-02** | **Stack tetap Tauri v2 + Rust + TypeScript/Vite.** Frontend memakai Vite + TypeScript strict. | Tauri v2 adalah pilihan production-grade: ringan dibanding Electron, ekosistem plugin aktif, dan cocok untuk multi-jendela. Vite adalah standar bundler Tauri v2. | Ditolak: Electron (terlalu berat), GTK native (kehilangan fleksibilitas CSS/JS), vanilla JS tanpa bundler (tidak scalable). |
| **D-03** | **X11 adalah target rilis pertama. Wayland hanya abstraksi arsitektur.** | Target pengguna adalah Mint XFCE (X11). Integrasi layer-shell di Tauri (winit/TAO, bukan GTK) berisiko tinggi dan tidak boleh menghalangi rilis pertama. | Ditolak: Wayland-first. Diterima: trait `WindowProvider` dengan implementasi X11 aktif, Wayland disiapkan di fase terpisah. |
| **D-04** | **Keamanan deny-by-default.** Setiap widget hanya boleh memanggil command Rust yang diizinkan lewat Tauri v2 Capabilities/ACL + manifest permissions. CSP ketat untuk semua WebView. | Widget memuat HTML/JS dari folder user. Tanpa ACL, satu widget dapat memanggil command sistem apa pun. Ini syarat mutlak production-grade. | Ditolak: IPC terbuka untuk semua widget. Diterima: allowlist per widget, audit keamanan wajib sebelum rilis. |
| **D-05** | **Setiap widget wajib memiliki `widget.json` manifest.** Tanpa manifest, widget tidak dimuat. | Manifest memberi identitas, versi, ukuran, izin, dan skema konfigurasi per widget. Tanpa ini tidak ada versioning, sandbox, atau validasi. | Ditolak: konvensi folder saja. Diterima: manifest wajib + validasi saat pemindaian. |
| **D-06** | **`config.json` adalah source of truth, berversi, dan dapat dimigrasi.** Settings GUI (minimal) menulis ke file yang sama. Pengguna tetap dapat mengedit manual. | Satu sumber kebenaran menghindari konflik GUI vs file. Versioning mencegah config lama merusak aplikasi baru. GUI minimal menurunkan barrier pengguna awam. | Ditolak: GUI dan file terpisah. Ditolak: JSON tanpa versi. Diterima: `config_version` + migrasi otomatis + backup sebelum migrasi. |
| **D-07** | **v1: Island & Dock hanya di monitor primer. Arsitektur disiapkan untuk per-monitor.** | Multi-monitor penuh melipatgandakan kompleksitas posisi dan state. Monitor primer mencakup mayoritas penggunaan v1. | Ditolak: per-monitor penuh di v1. Diterima: deteksi monitor primer via RandR/X11, posisi dihitung dari geometri primer, per-monitor dijadwalkan v1.5. |
| **D-08** | **Penanganan fullscreen, compositor mati, dan HiDPI adalah wajib, bukan opsional.** | Tanpa ini produk gagal di skenario nyata: video fullscreen tertutup Island, jendela hitam saat compositor mati, tampilan pecah di HiDPI. | Ditolak: mengabaikan edge case. Diterima: auto-hide saat fullscreen, deteksi compositor + mode solid fallback, skala mengikuti faktor HiDPI X11. |
| **D-09** | **Event-driven untuk daftar jendela (X11 `PropertyNotify`). Polling hanya fallback.** Posisi kursor dibaca via crate `x11rb`, bukan `xdotool`. | Polling terus-menerus boros CPU dan lambat. `xdotool` adalah dependensi eksternal yang rapuh untuk produksi. | Ditolak: polling murni + `xdotool`. Diterima: event X11 primer, polling berinterval hanya sebagai fallback dan hanya saat Dock tersembunyi. |
| **D-10** | **PoKo memakai state machine dengan prioritas tetap:** `Notification > Music > System > Idle`. Quick Toggles adalah panel terpisah, bukan state Island. | Tanpa prioritas, musik dan notifikasi berebut tampilan. Quick Toggles sebagai state akan mengacaukan animasi Island. | Ditolak: state tanpa prioritas. Diterima: tabel prioritas + antrian notifikasi (satu tampil, sisanya menunggu). |
| **D-11** | **Logging, diagnostics, CI, dan quality gates adalah syarat rilis.** Tidak ada rilis tanpa lulus gate di Bagian 12. | Produk desktop yang tidak dapat didiagnosis akan sulit dirawat. Standar ini yang membedakan prototipe dari produk produksi. | Ditolak: rilis tanpa CI/test. Diterima: `cargo fmt`, `clippy`, unit test Rust, audit dependensi, dan checklist manual wajib lulus. |
| **D-12** | **Ruang lingkup dibekukan per rilis:** MVP (Bagian 7) adalah komitmen rilis pertama. Fitur pengaya masuk v1.5. Marketplace, cloud sync, dan window thumbnail ditunda. | Mencegah scope creep — penyebab utama proyek tidak pernah rilis. Setiap fitur harus masuk salah satu kategori sebelum dikerjakan. | Ditolak: semua ide masuk MVP. Diterima: MVP terkunci, penambahan hanya lewat revisi dokumen yang disetujui Penanggung Jawab. |
| **D-13** | **Resolusi acuan minimum pengujian UI adalah 1366x768.** Semua tata letak Island/Dock/Widget harus terbaca dan tidak menutupi area kerja pada resolusi ini. | Mesin target aktual (V-02) adalah laptop 1366x768, bukan monitor eksternal 1920x1080 ataupun 2560x1440. | Ditolak: menguji hanya di resolusi besar lalu berasumsi "mengecil sendiri". Diterima: 1366x768 sebagai batas bawah yang wajib lulus. **Sumber: ADR-0001 (W-02).** |
| **D-14** | **Pembaruan daftar jendela di-debounce ±50 ms sebelum render Dock.** Beberapa `PropertyNotify` beruntun harus menjadi satu render. | Latensi event terukur 777 µs di mesin target (V-05); tanpa debounce, membuka 5 jendela sekaligus memicu 5 render. | Ditolak: render langsung per event. Diterima: debounce 50 ms dengan render akhir tetap dijamin. **Sumber: ADR-0001 (W-03).** |
| **D-15** | **Uji manual C-1 (click-through jendela transparan) adalah gerbang wajib Fase 5′.** Jika gagal, desain auto-hide ditinjau sebelum implementasi. | Probe baca-saja tidak dapat membuktikan A1; ini satu-satunya asumsi kritis yang belum terbukti di mesin target. | Ditolak: menganggapnya "pasti berhasil". Diterima: gerbang eksplisit + tiga alternatif desain yang sudah disiapkan (ADR-0001 §4.2). *(Referensi fase diperbarui dari "Fase 6" lama ke "Fase 5′" sesuai D-19.)* |
| **D-16** | **Nama berkas artefak tidak boleh memuat PII.** Laporan probe memakai `<distro>-<arch>-<timestamp>`, bukan hostname/username. | Laporan di-commit sebagai bukti ADR; nama seperti `<user>-<model-laptop>` adalah PII yang terindeks permanen jika repo dibuka. | Ditolak: hostname di nama berkas. Diterima: `safe_slug()` + alias kompatibel. **Sumber: ADR-0003.** |
| **D-17** | **`reports/` di-commit selektif**, hanya laporan yang menjadi acuan ADR dan sudah diperiksa bebas PII. Laporan percobaan lokal tidak di-commit. | Mencegah repo dipenuhi noise dan mencegah artefak mesin pribadi ikut tersebar. | Ditolak: commit borongan. Diterima: seleksi per laporan. **Sumber: ADR-0003.** |
| **D-18** | **Setiap commit diperiksa sebelum push**: tanpa `.env`, kunci, token, `target/`, `node_modules/`, serta tanpa username/hostname di berkas mana pun. | Sekali rahasia masuk history, `git rm` tidak menghapusnya — perlu `filter-repo`. Pencegahan jauh lebih murah. | Ditolak: mengandalkan review setelah push. Diterima: pemeriksaan pra-push + `.gitignore` + template PR. **Sumber: ADR-0003.** |
| **D-19** | **Konsolidasi Fase 2–11 menjadi 6 fase (Fase 2′–7′) tanpa mengurangi Quality Gate.** | Roadmap lama memiliki 10 fase serial (F2–F11) dengan biaya transisi antar-fase yang berulang (branch, PR, gate, checklist per fase); konsolidasi memangkas biaya seremonial itu dan mempercepat dimulainya Fase 2. | Konsekuensi: ruang lingkup tidak berubah (D-12 tetap berlaku); setiap Quality Gate fase lama dipertahankan eksplisit di fase gabungannya dan lulus satu per satu; nomor fase baru tidak lagi sama dengan nomor fase historis; roadmap §11 dan checklist Lampiran A disusun ulang; Hardening tetap terpusat (inti Fase 6′) dan tidak disebar ke fase fitur; Wayland tetap independen (inti Fase 7′). Alternatif ditolak: tetap 10 fase (biaya seremonial berulang); konsolidasi lebih agresif seperti melebur F9 ke fase fitur (menghapus garis pemisah prototipe→produk). **Rincian: ADR-0005.** |

---

## 3. Perubahan dari v1.0 ke v1.1

| Perubahan | Bagian Terkait |
| :--- | :--- |
| Wallpaper Canvas fullscreen dihapus; widget menjadi jendela terpisah | D-01, Bagian 8–10 |
| Ditambahkan: Keamanan & Capabilities (ACL, CSP, allowlist) | D-04, Bagian 10.6 |
| Ditambahkan: Spesifikasi Widget Manifest (`widget.json`) | D-05, Bagian 10.7 |
| Ditambahkan: Config versioning, migrasi, dan backup | D-06, Bagian 10.8 |
| Ditambahkan: Penanganan fullscreen, multi-monitor primer, HiDPI, compositor | D-07, D-08, Bagian 10.9 |
| Ditambahkan: State machine PoKo + prioritas + Quick Toggles | D-10, Bagian 9.2 |
| Ditambahkan: Grouping jendela per aplikasi, indikator workspace, search launcher | Bagian 9.3–9.4 |
| Ditambahkan: Logging, diagnostics, struktur repo, CI & quality gates | D-11, Bagian 10.10, 12 |
| Ditambahkan: Keputusan Settings GUI minimal masuk MVP | D-06, Bagian 9.6 |
| Roadmap disusun ulang menjadi Fase 0–11 tanpa estimasi waktu | Bagian 11 |
| Ditambahkan: Fitur pengaya terprioritasi (MVP / v1.5 / Ditunda) | Bagian 7 |

---

## 4. Latar Belakang & Permasalahan

- Panel desktop tradisional (XFCE, GNOME) fungsional tetapi kaku dan terpisah-pisah secara visual.
- Aplikasi *Dynamic Island* yang ada (Nusa, CouCou) fokus pada *notch* pusat, tetapi belum menyatukan **seluruh elemen desktop** — widget, panel, dan dock — dalam satu kesatuan yang koheren.
- Kustomisasi ekstrem biasanya menuntut edit banyak file tersebar atau *rebuild* aplikasi.
- Dock, launcher, dan widget pada umumnya terpisah, sehingga tampilan desktop terasa tidak utuh.

Dengan Tauri v2, seluruh antarmuka dirender dari HTML/CSS/JS sementara logika sistem ditangani Rust. Kombinasi ini memungkinkan satu proses mengelola banyak jendela transparan, widget diubah lewat file tanpa *rebuild*, dan integrasi sistem Linux dilakukan dari Rust dengan crate yang tersedia.

---

## 5. Visi, Misi & Tujuan Produk

### 5.1. Visi

> **"Satu aplikasi, satu pengalaman — di atas desktop yang sudah kamu cintai."**

### 5.2. Misi

1. Menyediakan PoKo sebagai pusat interaksi cerdas yang adaptif terhadap aktivitas sistem.
2. Menyediakan Raa-Dock sebagai akses cepat ke aplikasi yang dipin dan yang sedang berjalan.
3. Menyediakan sistem widget dan tema berbasis file yang dapat dikustomisasi tanpa *rebuild*.
4. Menjaga stabilitas desktop asli dengan berjalan sebagai *companion layer*, bukan pengganti window manager.

### 5.3. Tujuan Produk

| Tujuan | Ukuran Keberhasilan |
| :--- | :--- |
| Satu proses untuk semua elemen | Island, Dock, Panel, dan Widget dikelola dari satu aplikasi Tauri |
| Kustomisasi tanpa *rebuild* | Widget dan tema diubah lewat file HTML/CSS/JS + manifest |
| Interaksi kontekstual | PoKo dan Dock berubah halus mengikuti aktivitas sistem |
| Stabil & aman | Desktop asli berfungsi penuh saat Raa-PockyIsland tidak berjalan; widget ter-sandbox ACL |
| Ringan untuk ukuran sebuah shell | Resource terukur untuk 5–8 widget aktif (Bagian 14) |

---

## 6. Target Pengguna & Lingkungan Target

### 6.1. Target Pengguna

- Pengguna Linux yang menginginkan desktop lebih personal dan modern tanpa meninggalkan desktop environment favoritnya.
- Pengguna yang terbiasa mengutak-atik HTML/CSS/JS dan ingin mengontrol tampilan desktop secara penuh.
- Pengguna yang menyukai konsep *Dynamic Island* dan dock ala iOS dalam satu aplikasi yang utuh.

### 6.2. Lingkungan Target

| Aspek | Syarat v1 (Wajib) | Catatan |
| :--- | :--- | :--- |
| **Distro / DE** | Linux Mint XFCE (X11) | Target utama dan acuan pengujian |
| **Display Server** | X11 | Wayland ditunda (D-03) |
| **WebKitGTK** | Versi 4.1 (sesuai syarat Tauri v2) | Dicek saat startup; tampilkan pesan jelas jika tidak terpenuhi |
| **Compositor** | Aktif (xfwm4 compositor) | Jika mati, aplikasi masuk mode solid fallback (D-08) |
| **Monitor** | Monitor primer | Per-monitor penuh di v1.5 (D-07) |
| **Mode Instalasi** | Autostart bersama desktop | Paket `.deb` / `AppImage` di fase rilis |

---

## 7. Ruang Lingkup: MVP, v1.5, dan Ditunda

Ruang lingkup dibekukan sesuai D-12. Tidak ada fitur yang dikerjakan di luar kategorinya tanpa revisi dokumen.

### 7.1. MVP — Komitmen Rilis Pertama

- Satu proses Tauri v2, manajemen multi-jendela terpusat.
- PoKo Island: state Idle, Music, Notification, System dengan prioritas tetap (D-10).
- Raa-Dock: Pinned Apps, Running Apps (X11, event-driven), grouping per aplikasi, indikator running, tooltip, auto-hide/hover, mode selalu tampil.
- Panel tersembunyi, Launcher dengan pencarian, indikator workspace, menu sistem.
- Quick Toggles (WiFi, Bluetooth, volume, brightness) di Panel.
- Sistem widget: pemindaian folder, manifest wajib, WebView per widget, penempatan dari config, *hot reload*.
- Keamanan: Capabilities/ACL deny-by-default, CSP, allowlist command per widget.
- Tema CSS untuk Island, Dock, Panel, Widget + 2 tema Dock bawaan.
- Settings GUI minimal (toggle Island/Dock/Widget, atur pinned apps) yang menulis ke `config.json`.
- Tray icon PoKo, global shortcut, autostart.
- Penanganan fullscreen, compositor fallback, HiDPI, monitor primer.
- Logging, diagnostics page, config versioning + migrasi + backup.
- Widget bawaan: Jam Analog, Cuaca, System Monitor, Music Controller, Calendar.
- Dokumentasi struktur folder, manifest, dan panduan kontribusi widget.
- Paket instalasi + skrip struktur direktori default.

### 7.2. v1.5 — Fitur Pengaya Terjadwal

- Island & Dock per-monitor.
- Export/import config & tema (zip).
- Mode hemat baterai (jeda update widget yang tidak terlihat).
- CLI scaffolding widget (`raa create widget`).
- Auto-update via Tauri Updater (dengan signing).
- Lokalisasi (Bahasa Indonesia + English).

### 7.3. Ditunda — Tidak Dikerjakan di v1/v1.5

- Dukungan Wayland penuh (hanya abstraksi di MVP).
- Window thumbnail preview di Dock.
- Marketplace widget daring.
- Sinkronisasi cloud untuk konfigurasi.

---

## 8. Konsep Produk

### 8.1. Arsitektur Konsep: "Satu Proses, Banyak Jendela Kecil"

Tidak ada jendela fullscreen milik Raa-PockyIsland (D-01). Setiap komponen adalah jendela kecil transparan yang diposisikan secara presisi:

| Jendela | Peran | Sifat |
| :--- | :--- | :--- |
| **PoKo Island** | Dynamic Island di tengah atas monitor primer | `alwaysOnTop`, transparan, tanpa dekorasi |
| **Raa-Dock** | Dock di tengah bawah monitor primer | `alwaysOnTop`, transparan, tanpa dekorasi, auto-hide opsional |
| **Panel / Launcher** | Panel tersembunyi untuk launcher, Quick Toggles, workspace, menu sistem | Tersembunyi, muncul saat dipanggil |
| **Settings** | Jendela pengaturan minimal | Muncul dari tray/Panel, bukan selalu aktif |
| **Widget** | Satu jendela per widget aktif | Transparan, tanpa dekorasi, posisi dari config |
| **Wallpaper** | Ditangani XFCE (bukan jendela Raa-PockyIsland) | — |

### 8.2. Maskot: PoKo

PoKo (Pocket + Koko/Raa) adalah persona Dynamic Island: menyusut menjadi *pill* saat idle, mengembang halus saat ada aktivitas, dan menjadi wajah aplikasi di tray icon serta *about screen*.

### 8.3. Gambaran Visual

```
┌─────────────────────────────────────────────────────────┐
│                    Layar Desktop (XFCE)                 │
│                                                         │
│              ┌─── PoKo Island ───┐                      │
│              │  (tengah atas)    │                      │
│              └───────────────────┘                      │
│                                                         │
│   ┌────────┐        ┌────────┐        ┌────────┐        │
│   │ Widget │        │ Widget │        │ Widget │        │
│   └────────┘        └────────┘        └────────┘        │
│                                                         │
│              ┌─── Raa-Dock ───┐                         │
│              │  (tengah bawah)│                         │
│              └────────────────┘                         │
│                                                         │
│   Wallpaper XFCE (bukan jendela Raa-PockyIsland)        │
└─────────────────────────────────────────────────────────┘
```

---

## 9. Fitur Utama

### 9.1. PoKo Dynamic Island

Terinspirasi dari CouCou (*layer-shell* di kompositor yang mendukung). PoKo memakai **state machine dengan prioritas tetap** (D-10):

| Prioritas | State | Deskripsi |
| :--- | :--- | :--- |
| 1 (tertinggi) | **Notification** | Ikon aplikasi + cuplikan pesan. Satu notifikasi tampil; sisanya antre. |
| 2 | **Music** | Judul lagu, artis, kontrol pemutaran (MPRIS via Rust). |
| 3 | **System** | CPU/RAM/baterai saat di-hover. |
| 4 (terendah) | **Idle** | *Pill* kecil berisi jam dan indikator status minimal. |

Animasi transisi memakai CSS transitions / Web Animations API. Jika dua state aktif bersamaan, state dengan prioritas lebih tinggi yang tampil.

### 9.2. Quick Toggles

Panel terpisah dari Island (D-10): toggle WiFi, Bluetooth, volume, dan brightness via D-Bus. Dapat diakses dari Panel atau klik pada Island.

### 9.3. Raa-Dock (Dock Tepi Bawah)

#### Konsep Visual

Jendela transparan tanpa dekorasi di **tengah bawah monitor primer**, menampilkan:

1. **Pinned Apps** — aplikasi pilihan pengguna yang selalu ada.
2. **Running Apps** — aplikasi yang jendelanya sedang terbuka, **dikelompokkan per aplikasi** (beberapa jendela satu aplikasi = satu ikon dengan badge jumlah).

Saat kursor mendekat, Dock mengembang ke atas dengan animasi halus. Saat kursor pergi, Dock menyusut dan bersembunyi setelah jeda singkat. Animasi *magnification* per-ikon ala iOS **tidak** diwajibkan di MVP — transform skala sederhana pada seluruh Dock adalah titik awal yang disetujui.

#### Membaca Ikon Aplikasi (dari Rust)

**Pinned Apps:** parse file `.desktop` di `/usr/share/applications/` dan `~/.local/share/applications/` dengan `freedesktop-file-parser`, ambil `Icon=`, resolve dengan crate `freedesktop` mengikuti Icon Theme Freedesktop, kirim ke frontend via IPC sebagai data URL / aset Tauri.

**Running Apps (X11):** gunakan `x-win` untuk `get_open_windows()` dan `get_window_icon()` (data URL PNG). Di balik layar membaca EWMH (`_NET_CLIENT_LIST`, `_NET_WM_ICON`). Daftar jendela diperbarui secara **event-driven** lewat `PropertyNotify` pada `_NET_CLIENT_LIST` (D-09); polling berinterval hanya fallback.

**Running Apps (Wayland, masa depan):** protokol `wlr-foreign-toplevel-management` via `wlr-rs`. Disiapkan sebagai abstraksi `WindowProvider`, tidak diimplementasikan penuh di MVP (D-03).

#### Perilaku Tampilan: Selalu Tampil vs Auto-Hide

1. **Posisi & sifat:** `tauri-plugin-positioner` ke `BottomCenter`, `setAlwaysOnTop(true)`, `setDecorations(false)`, `transparent: true`.
2. **Deteksi kursor:** posisi kursor global dibaca via `x11rb` (`XQueryPointer`). Parameter `hover_margin` (2–5 px) dan `hide_delay_ms` (±500 ms) dapat dikonfigurasi. Polling kursor hanya berjalan saat Dock tersembunyi.
3. **Click-through:** saat tersembunyi, `setIgnoreCursorEvents(true)`; saat kursor masuk area hover, `setIgnoreCursorEvents(false)` + animasi muncul; saat pergi dan jeda habis, kembali `true` + animasi sembunyi.

Mode selalu tampil: `"dock_mode": "always_visible"` menonaktifkan auto-hide dan polling kursor.

#### Interaksi

- Klik pinned → jalankan via `Exec=` dari `.desktop` (`std::process::Command`).
- Klik running → fokuskan jendela via `_NET_ACTIVE_WINDOW`.
- Hover ikon → *tooltip* nama aplikasi.
- Klik kanan ikon → menu konteks (pin/unpin, tutup semua jendela aplikasi, fokus).
- Tampilan dikendalikan `dock.css` di folder tema, tanpa *rebuild*.

### 9.4. Panel, Launcher & Workspace

- Panel tersembunyi, muncul via *global shortcut* atau klik Island.
- Launcher membaca file `.desktop` dengan **pencarian fuzzy**.
- **Indikator workspace XFCE** dari `_NET_CURRENT_DESKTOP` + `_NET_CLIENT_LIST`.
- Menu sistem (shutdown, reboot, lock, settings).
- Kontrol tampil/sembunyi Dock dan Widget dari Panel.

### 9.5. Sistem Widget Berbasis File

- Aplikasi memindai `widgets/`. Setiap sub-folder **dengan `widget.json` valid** adalah satu widget (D-05).
- Satu WebView terpisah per widget aktif, diposisikan dari `config.json`.
- *Hot reload* via file watcher / `tauri-plugin-hotswap` (setelah validasi keamanan di Fase 2′).
- Widget bawaan MVP: Jam Analog, Cuaca, System Monitor, Music Controller, Calendar.
- Widget tanpa manifest valid **tidak dimuat** dan dicatat di log dengan alasan jelas.

### 9.6. Settings GUI Minimal (MVP)

Jendela Settings sederhana yang menulis ke `config.json` yang sama (D-06):

- Toggle Island, Dock, Panel.
- Daftar pinned apps (tambah/hapus dari daftar aplikasi terinstal).
- Daftar widget aktif (toggle on/off).
- Pilihan tema.

Editor tema CSS penuh dan pengaturan lanjutan **bukan** bagian MVP — tetap lewat file.

### 9.7. Sistem Tema & Kustomisasi

- Seluruh UI dirender HTML/CSS dengan **CSS variables** yang terdokumentasi (warna, radius, blur, spacing).
- Tema bawaan: `default`, Dock `iOS Glass`, Dock `Minimal Dark`.
- Override per widget didukung. Perubahan CSS diterapkan tanpa *rebuild*.

### 9.8. Tray, Shortcut & Autostart

- Tray icon PoKo dengan menu: tampil/sembunyikan komponen, buka Settings, keluar.
- Global shortcut untuk Panel/Launcher dan Dock.
- Autostart bersama desktop; panel XFCE dapat disembunyikan secara opsional oleh pengguna.

---

## 10. Arsitektur Teknis

### 10.1. Diagram Arsitektur

```
┌──────────────────────────────────────────────────────────────────┐
│                     Raa-PockyIsland (Tauri v2)                   │
│                                                                  │
│  ┌─────────────┐   ┌─────────────┐   ┌─────────────┐             │
│  │    PoKo     │   │  Raa-Dock   │   │   Panel /   │             │
│  │   Island    │   │             │   │  Launcher   │             │
│  │ (WebView)   │   │ (WebView)   │   │ (WebView)   │             │
│  └──────┬──────┘   └──────┬──────┘   └──────┬──────┘             │
│         │                 │                 │                    │
│  ┌──────┴──────┐   ┌──────┴──────┐   ┌──────┴──────┐             │
│  │   Widget    │   │   Widget    │   │  Settings   │             │
│  │  (WebView)  │   │  (WebView)  │   │ (WebView)   │             │
│  └──────┬──────┘   └──────┬──────┘   └──────┬──────┘             │
│         └─────────────────┼─────────────────┘                    │
│                           │ IPC (Commands + Events, ACL)         │
│  ┌────────────────────────┴──────────────────────────────┐       │
│  │              Backend Rust (State Terpusat)            │       │
│  │  • Manajemen jendela & posisi (monitor primer)        │       │
│  │  • Pemindai widget + validasi manifest                │       │
│  │  • Config versioned + migrasi + backup                │       │
│  │  • WindowProvider (X11 aktif / Wayland abstraksi)     │       │
│  │  • Event X11 PropertyNotify + polling fallback        │       │
│  │  • State machine PoKo + antrian notifikasi            │       │
│  │  • MPRIS / D-Bus (musik, notifikasi, quick toggles)   │       │
│  │  • Logging (tracing) + diagnostics                    │       │
│  │  • Tray icon & global shortcut                        │       │
│  └────────────────────────┬──────────────────────────────┘       │
└───────────────────────────┼──────────────────────────────────────┘
                            │
        ┌───────────────────┼───────────────────┐
        │                   │                   │
   X Server (EWMH)    File Sistem         D-Bus
   _NET_CLIENT_LIST   .desktop, icon      MPRIS, notifikasi,
   _NET_WM_ICON        theme, widget      WiFi/BT/volume
   _NET_ACTIVE_WINDOW  config.json
   PropertyNotify
```

### 10.2. Stack & Crate

| Lapisan | Teknologi | Peran |
| :--- | :--- | :--- |
| Kerangka | **Tauri v2** | Multi-jendela, tray, global shortcut, ACL/Capabilities |
| Backend | **Rust** (tokio, `thiserror`, `tracing`) | Logika sistem, IPC, integrasi X11/D-Bus, state terpusat |
| Frontend | **TypeScript + Vite** (strict) | Island, Dock, Panel, Settings, Widget |
| Styling | CSS Variables | Tema tanpa preprocessor yang mengunci |
| Posisi jendela | `tauri-plugin-positioner` + API Window Tauri | `TopCenter`, `BottomCenter`, `alwaysOnTop`, `setIgnoreCursorEvents` |
| X11 | `x-win`, `x11rb` | Daftar/icon/fokus jendela, posisi kursor, event `PropertyNotify` |
| `.desktop` & icon | `freedesktop-file-parser`, `freedesktop` | Pinned apps + resolusi icon theme |
| D-Bus | `zbus` (+ crate MPRIS) | Musik, notifikasi, Quick Toggles |
| Wayland (abstraksi) | `wlr-rs`, `gtk-layer-shell` (eksplorasi) | Jalur masa depan, bukan MVP |
| Hot reload | File watcher kustom / `tauri-plugin-hotswap` | Reload widget & tema tanpa *rebuild* |

### 10.3. Struktur Repository

```
raa-pockyisland/
├── src-tauri/                 # Backend Rust
│   ├── src/
│   │   ├── main.rs
│   │   ├── config/            # Skema, validasi, migrasi config
│   │   ├── windows/           # Manajemen jendela & posisi
│   │   ├── widgets/           # Pemindai + validasi manifest
│   │   ├── dock/              # Pinned, running, grouping, auto-hide
│   │   ├── island/            # State machine PoKo
│   │   ├── system/            # WindowProvider X11/Wayland, MPRIS, D-Bus
│   │   ├── ipc/               # Commands + events (allowlist)
│   │   └── diagnostics/       # Logging & info sistem
│   ├── capabilities/          # Tauri v2 ACL per jendela/widget
│   └── Cargo.toml
├── src/                       # Frontend (Vite + TS)
│   ├── island/  dock/  panel/  settings/
│   └── shared/                # IPC client, tema, util
├── widgets/                   # Widget bawaan (contoh + template)
├── themes/                    # Tema bawaan
├── docs/                      # Dokumentasi pengguna & kontributor
└── .github/workflows/         # CI: fmt, clippy, test, audit, build
```

### 10.4. Manajemen Jendela

1. `WebviewWindowBuilder` untuk Island, Dock, Panel, Settings, dan Widget.
2. `"transparent": true`, `"alwaysOnTop": true`, `"decorations": false` untuk Island/Dock/Widget.
3. Tipe jendela EWMH diset sesuai peran (`_NET_WM_WINDOW_TYPE_DOCK` untuk Dock, `NORMAL`/`UTILITY` untuk widget) agar window manager memperlakukan dengan benar.
4. *Click-through* hanya untuk jendela kecil (Dock tersembunyi, area kosong widget) via `setIgnoreCursorEvents` + `pointer-events` di konten. Tidak ada jendela fullscreen (D-01).
5. Semua posisi dihitung dari geometri **monitor primer** (D-07) dengan faktor skala HiDPI.

### 10.5. IPC & Event Bus

- **Commands (frontend → Rust):** allowlist ketat, misalnya `dock:launch`, `dock:focus`, `widget:reload`, `settings:save`. Setiap command divalidasi di backend; frontend tidak pernah menerima command mentah dari widget pihak ketiga.
- **Events (Rust → frontend):** `windows:changed`, `island:state`, `dock:visibility`, `config:changed`. Frontend berlangganan event, bukan polling.
- Widget pihak ketiga hanya menerima event dan command sesuai izin manifest-nya (Bagian 10.6).

### 10.6. Keamanan & Capabilities (Wajib, D-04)

- **Deny-by-default:** secara default widget tidak boleh memanggil command Rust apa pun.
- **Capabilities Tauri v2** didefinisikan per jenis jendela: Island, Dock, Panel, Settings, dan Widget memiliki set izin berbeda. Settings adalah satu-satunya yang boleh menulis config.
- **Izin per widget** dideklarasikan di `widget.json` (misalnya `network`, `mpris:read`). Backend menolak panggilan di luar izin tersebut dan mencatatnya di log.
- **CSP ketat** untuk semua WebView: tidak ada `eval`, tidak ada sumber eksternal tanpa izin `network`, tidak ada akses file sistem langsung dari JS.
- **Aset widget** di-serve lewat protokol aset Tauri dengan batas direktori folder widget tersebut — widget tidak dapat membaca folder widget lain atau file user.
- **Audit keamanan** adalah quality gate rilis (Bagian 12): uji bahwa widget tanpa izin tidak dapat memanggil command terlarang.

### 10.7. Widget API & Manifest (Wajib, D-05)

Setiap widget adalah folder berisi minimal:

```
widgets/<id>/
├── widget.json      # Wajib — manifest
├── index.html       # Wajib — tampilan
├── style.css        # Opsional — gaya (boleh inline di HTML)
└── script.js        # Opsional — logika
```

Contoh `widget.json`:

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
    "city": { "type": "string", "default": "Batam" }
  }
}
```

Aturan API:

- `id` unik, format `kebab-case`, sama dengan nama folder.
- `permissions` adalah allowlist; nilai yang dikenal: `network`, `mpris:read`, `system:read`. Izin baru hanya ditambahkan lewat revisi dokumen.
- `config_schema` mendefinisikan opsi per widget; nilai disimpan di `config.json` pada bagian widget tersebut.
- Lifecycle: `init` → `render` → `update` (event) → `dispose`. Widget yang error saat init dimatikan dan dicatat di log, tidak menjatuhkan aplikasi.
- Template widget resmi disediakan di `widgets/_template/` dan didokumentasikan di `docs/`.

### 10.8. Konfigurasi & Versioning (D-06)

- `config.json` memiliki field wajib `"config_version": 1`.
- Saat startup: baca → validasi skema → jika versi lama, jalankan migrasi → **backup config lama** (`config.json.bak`) sebelum menulis hasil migrasi.
- Jika config rusak/tidak valid: aplikasi berjalan dengan default aman, config rusak diarsipkan, dan pengguna diberi tahu lewat notifikasi + log. Aplikasi tidak boleh crash karena config.
- Settings GUI dan edit manual menulis format yang sama. Tidak ada dua sumber kebenaran.

### 10.9. Penanganan Kondisi Khusus (Wajib, D-07 & D-08)

| Kondisi | Perilaku yang Diputuskan |
| :--- | :--- |
| **Jendela fullscreen aktif** | Island & Dock otomatis disembunyikan; muncul kembali saat fullscreen berakhir. Deteksi via `_NET_WM_STATE_FULLSCREEN`. |
| **Compositor mati** | Deteksi saat startup. Jika tidak ada compositor, masuk **mode solid** (latar tidak transparan) dan beri tahu pengguna lewat notifikasi. |
| **Multi-monitor** | v1: Island & Dock di monitor primer saja. Posisi dihitung dari geometri primer. Per-monitor di v1.5. |
| **HiDPI** | Semua ukuran dikali faktor skala X11. Tidak ada nilai piksel mentah tanpa skala. |
| **WebKitGTK tidak memenuhi syarat** | Startup menampilkan pesan jelas berisi versi yang dibutuhkan, lalu berhenti dengan aman. |
| **Widget error/crash** | Widget tersebut dimatikan, error dicatat, widget lain tetap berjalan. |
| **Config rusak** | Fallback ke default aman + arsip backup (Bagian 10.8). |

### 10.10. Logging, Diagnostics & Error Handling (D-11)

- Logging terstruktur dengan `tracing` ke file log di direktori data aplikasi + ringkasan di Diagnostics page.
- Diagnostics page menampilkan: versi aplikasi, versi WebKitGTK, status compositor, monitor primer, jumlah widget aktif, dan log terakhir.
- Error Rust memakai `thiserror` dengan konteks yang jelas; error frontend ditangkap dan diteruskan ke log backend.
- Tidak ada `panic` yang dapat dijangkau dari input widget/config — semua input tidak tepercaya divalidasi.

### 10.11. Integrasi Sistem

| Integrasi | Sumber Data | Konsumen |
| :--- | :--- | :--- |
| Daftar aplikasi & icon | `.desktop` + Icon Theme | Dock (pinned), Launcher, Settings |
| Jendela terbuka, icon, fokus | EWMH via `x-win` + `PropertyNotify` | Dock (running), workspace |
| Posisi kursor global | `x11rb` (`XQueryPointer`) | Auto-hide Dock |
| Musik & media | MPRIS via D-Bus (`zbus`) | PoKo (Music), Widget Music |
| Notifikasi | D-Bus Notification | PoKo (Notification) |
| WiFi/BT/volume/brightness | D-Bus / NetworkManager | Quick Toggles |
| CPU/RAM/baterai | Sistem Linux via Rust | PoKo (System), Widget System Monitor |
| Workspace aktif | `_NET_CURRENT_DESKTOP` | Panel |

---

## 11. Roadmap Eksekusi

> Roadmap disusun sebagai **urutan fase logis**. Setiap fase dapat berhenti, diulang, atau diperlambat. Roadmap ini **tidak menggunakan estimasi hari** — cukup fase, keterangan pekerjaan, dan deskripsinya. Setiap fase memiliki **Quality Gate** yang wajib lulus sebelum lanjut (Bagian 12).
>
> **v1.4 (D-19):** Fase 2–11 lama dikonsolidasikan menjadi 6 fase (**Fase 2′–7′**) **tanpa mengurangi Quality Gate**. Yang digabungkan adalah batas fase, bukan konten verifikasi — setiap gate fase lama dipertahankan eksplisit di fase gabungannya dan lulus satu per satu. Pemetaan lengkap item lama → fase baru tercatat di ADR-0005; nomor fase historis (F2–F11) hanya berlaku pada dokumen lama.

### Fase 0: Validasi & Spike Teknis *(selesai — ADR-0001)*

**Tujuan:** Membuktikan asumsi teknis riskiest sebelum investasi besar.

**Yang Dikerjakan:**

- Membuat proyek Tauri + Vite + TypeScript kosong dengan satu jendela transparan `alwaysOnTop` tanpa dekorasi.
- Menempatkan jendela di tengah atas dan tengah bawah monitor primer via `tauri-plugin-positioner`.
- Memuat `index.html` dari folder eksternal; menguji `setIgnoreCursorEvents` pada jendela kecil.
- Menguji deteksi compositor aktif dan mode solid fallback.
- Menguji pembacaan posisi kursor via `x11rb` dan event `PropertyNotify` pada `_NET_CLIENT_LIST`.
- Mengukur baseline RAM/CPU prototipe dan mencatat versi WebKitGTK target.

**Deskripsi:** Gerbang teknis proyek. Jika transparansi, posisi, atau event X11 tidak berperilaku benar di Mint XFCE, arsitektur ditinjau ulang di sini — bukan setelah banyak kode ditulis.

**Deliverable:** Prototipe validasi + catatan hasil ukur + keputusan lanjut/tinjau ulang.

**Kriteria Selesai:** Jendela transparan tampil di posisi benar, klik di sekitarnya tidak terganggu, event daftar jendela terdeteksi, dan baseline resource tercatat.

**Quality Gate:** Checklist validasi ditandatangani Penanggung Jawab Proyek.

---

### Fase 1: Fondasi Shell, Config & Kualitas *(selesai di sandbox — ADR-0004; uji manual mesin target M-1..M-3 tersisa)*

**Tujuan:** Kerangka aplikasi yang aman dan terukur sejak awal.

**Yang Dikerjakan:**

- Membuat struktur repository (Bagian 10.3) dengan CI: format, lint, unit test, audit dependensi.
- Mengimplementasikan config versioned: skema, validasi, migrasi, backup, fallback default aman.
- Mengimplementasikan logging `tracing` + Diagnostics page dasar.
- Membuat manajemen jendela terpusat (Island, Dock, Panel, Settings, Widget) untuk monitor primer.
- Membuat tray icon PoKo, global shortcut, dan autostart.
- Menyiapkan Capabilities/ACL dasar per jenis jendela dan CSP.

**Deskripsi:** Fase ini meletakkan fondasi produksi: config yang tidak bisa merusak aplikasi, log yang bisa didiagnosis, dan CI yang menjaga kualitas sejak commit pertama.

**Deliverable:** Aplikasi berjalan dengan tray, config versioned, logging, Diagnostics dasar, dan CI hijau.

**Kriteria Selesai:** Config rusak tidak membuat aplikasi crash; CI lulus; Diagnostics menampilkan info sistem yang benar.

**Quality Gate:** CI hijau + uji manual config rusak & migrasi lulus.

---

### Fase 2′: Widget Engine + Konten Bawaan *(konsolidasi F2 + F8)*

**Tujuan:** Sistem "Tambah Widget = Tambah Folder" yang aman dan tervalidasi, sekaligus puncak fleksibilitas dan kelengkapan konten MVP.

**Yang Dikerjakan:**

- Mengimplementasikan pemindai `widgets/` dengan validasi `widget.json` (skema di Bagian 10.7).
- Membuat satu WebView per widget aktif dengan posisi dari `config.json`.
- Mengimplementasikan allowlist command + izin per widget (D-04) dan batas direktori aset.
- Mengimplementasikan lifecycle widget dan isolasi error (widget gagal tidak menjatuhkan aplikasi).
- Membuat template widget resmi (`widgets/_template/`) + widget bukti konsep Jam Analog.
- Menyiapkan *hot reload* widget/tema dari file watcher (validasi keamanan §9.5).
- Mendokumentasikan CSS variables tema dan struktur widget/manifest.
- Melengkapi widget bawaan: Cuaca, System Monitor, Music Controller, Calendar — melengkapi Jam Analog.
- Menyediakan tema Dock bawaan: "iOS Glass" dan "Minimal Dark".
- Memastikan *hot reload* tema/widget tanpa *rebuild* dan tanpa restart.
- Menyiapkan panduan kontribusi widget untuk kontributor luar.

**Deskripsi:** Ini fitur inti produk. Keamanan dibangun bersama engine-nya, bukan ditambahkan belakangan; konten bawaan (widget + tema) dan dokumentasi kustomisasi membuat sistem ini langsung berguna dan dapat dikontribusikan. Pengguna dapat mendesain ulang tampilan hanya dengan mengedit file.

**Deliverable:** Widget engine dengan manifest, ACL, template, *hot reload*, set widget + tema bawaan lengkap, dokumentasi kustomisasi, dan panduan kontribusi.

**Kriteria Selesai:** Folder widget valid tampil otomatis; folder tanpa manifest tidak dimuat dan tercatat di log; widget tanpa izin tidak dapat memanggil command terlarang (diuji); perubahan CSS langsung terlihat; seluruh widget bawaan berfungsi; kontributor dapat membuat widget baru dari template tanpa bantuan langsung.

**Quality Gate:** Uji keamanan ACL lulus + uji isolasi error widget lulus + uji *hot reload* + uji widget bawaan di mesin target lulus.

---

### Fase 3′: PoKo Island + Quick Toggles + Kerangka Panel *(konsolidasi F3 + bagian Quick Toggles F7)*

**Tujuan:** Island hidup dengan state machine yang jelas, plus akses cepat Quick Toggles lewat kerangka Panel minimal.

**Yang Dikerjakan:**

- Mengimplementasikan state machine PoKo dengan prioritas `Notification > Music > System > Idle` (D-10) + antrean notifikasi (satu tampil, sisanya menunggu).
- Mengintegrasikan MPRIS via `zbus` untuk state Music dan notifikasi D-Bus untuk state Notification.
- Mengimplementasikan animasi mengembang/menyusut (CSS transitions / WAAPI).
- Mengimplementasikan Quick Toggles (WiFi, Bluetooth, volume, brightness) via D-Bus.
- Membuat **kerangka minimal Panel** — jendela tersembunyi yang muncul via global shortcut / klik Island, hanya sebagai wadah Quick Toggles (Launcher, menu sistem, dan Settings menyusul di Fase 4′).
- Menyiapkan auto-hide Island saat jendela fullscreen aktif (D-08).

**Deskripsi:** PoKo adalah wajah produk. State machine yang tegas mencegah tampilan berebut dan animasi patah-patah. Panel hadir dini hanya sebesar kebutuhan Quick Toggles — sisanya menyusul di Fase 4′.

**Deliverable:** PoKo dengan keempat state, antrean notifikasi, Quick Toggles berfungsi di kerangka Panel, dan perilaku fullscreen.

**Kriteria Selesai:** Musik + notifikasi bersamaan menampilkan notifikasi dulu; fullscreen menyembunyikan Island; Quick Toggles berfungsi.

**Quality Gate:** Uji skenario prioritas state + uji fullscreen lulus + fungsi Quick Toggles lulus.

---

### Fase 4′: Dock Pinned + Launcher + Settings Minimal *(konsolidasi F4 + bagian Launcher/Settings F7)*

**Tujuan:** Dock menampilkan dan menjalankan pinned apps; pengguna awam dapat meluncurkan aplikasi dan mengubah pengaturan tanpa edit file.

**Yang Dikerjakan:**

- Mengimplementasikan pembacaan `.desktop` (`freedesktop-file-parser`) dan resolusi icon (`freedesktop`) mengikuti Icon Theme Freedesktop.
- Merender daftar ikon via IPC ke frontend sebagai baris `<img>` / data URL / aset Tauri.
- Mengimplementasikan klik untuk menjalankan aplikasi via `Exec=`.
- Menerapkan tampilan dasar lewat `dock.css` + CSS variables tema.
- Menyiapkan data grouping per aplikasi (fondasi untuk Fase 5′).
- Membuat Launcher dari `.desktop` dengan **pencarian fuzzy**.
- Melengkapi Panel di atas kerangka Fase 3′: menu sistem (shutdown, reboot, lock, settings) dan kontrol tampil/sembunyi Dock & Widget.
- Membuat Settings GUI minimal (D-06): toggle komponen, atur pinned apps, toggle widget, pilih tema — semua menulis ke `config.json`.

**Deskripsi:** Fondasi visual dan fungsional Dock disatukan dengan kontrol pengguna: daftar pinned diatur dari `config.json` dan Settings, peluncuran lewat pencarian, dan menu sistem — semua komponen kini dapat dikontrol pengguna awam maupun ahli.

**Deliverable:** Dock dengan pinned apps yang dapat dijalankan, Launcher pencarian fuzzy, menu sistem, dan Settings minimal yang berfungsi.

**Kriteria Selesai:** Klik ikon membuka aplikasi yang sesuai; ikon tampil benar untuk aplikasi terinstal umum; pengguna dapat meluncurkan aplikasi via pencarian; mengubah pinned apps dari Settings tersimpan di `config.json` dan konsisten setelah restart.

**Quality Gate:** Uji daftar aplikasi terinstal di mesin target lulus + uji alur Settings → config → restart konsisten lulus + pencarian Launcher akurat.

---

### Fase 5′: Dock Running + Grouping + Auto-Hide + Fullscreen *(konsolidasi F5 + F6)*

**Tujuan:** Dock mencerminkan jendela yang sedang terbuka secara real-time dan berperilaku halus seperti dock iOS di semua skenario.

**Yang Dikerjakan:**

- Mengintegrasikan `x-win` + event `PropertyNotify` pada `_NET_CLIENT_LIST` untuk daftar/ikon jendela — event-driven primer dengan debounce ±50 ms (D-09, D-14); polling hanya fallback.
- Menggabungkan pinned + running tanpa duplikasi via `app_id`/`StartupWMClass`, dengan grouping dan badge jumlah jendela.
- Mengimplementasikan indikator running, *tooltip*, menu konteks (pin/unpin, tutup semua, fokus), dan fokus via `_NET_ACTIVE_WINDOW`.
- Mengimplementasikan indikator workspace XFCE di Panel (`_NET_CURRENT_DESKTOP`).
- Mengimplementasikan polling kursor via `x11rb` hanya saat Dock tersembunyi, dengan `hover_margin` (2–5 px) dan `hide_delay_ms` (±500 ms) dari config.
- Menghubungkan logika `setIgnoreCursorEvents` + animasi muncul/sembunyi.
- Menyediakan mode `"dock_mode": "always_visible"`.
- Mengimplementasikan auto-hide Dock saat jendela fullscreen aktif (`_NET_WM_STATE_FULLSCREEN`).

**Deskripsi:** Fase yang membuat Dock terasa seperti dock sungguhan: ikon muncul saat aplikasi dibuka, klik membawa fokus ke jendela yang tepat, dan dock tersembunyi tidak menahan satu klik pun di desktop.

**⚠️ Prasyarat kritis (D-15):** Gate **C-1 (click-through jendela transparan)** wajib terverifikasi ulang di fase ini — jika hasil Fase 0 adalah "PASS WITH WARNINGS", Fase 5′ harus membuktikan kembali bahwa Dock dalam keadaan tersembunyi tidak memblokir klik. Jika gagal, desain auto-hide ditinjau sebelum implementasi (alternatif di ADR-0001 §4.2).

**Deliverable:** Dock pinned + running tergabung, grouping, menu konteks, indikator workspace, auto-hide/hover halus, mode selalu tampil, perilaku fullscreen.

**Kriteria Selesai:** Buka/tutup aplikasi dan ikon Dock berubah real-time tanpa duplikat; klik ikon memfokuskan jendela yang benar; Dock tidak menutupi aplikasi fullscreen; tidak ada klik yang tertahan saat Dock tersembunyi.

**Quality Gate:** Uji buka/tutup/fokus banyak aplikasi lulus tanpa flicker berlebihan + uji hover, jeda sembunyi, dan fullscreen lulus + **verifikasi ulang C-1**.

---

### Fase 6′: Hardening + Packaging Dry-Run *(konsolidasi F9 + bagian dry-run F11)*

**Tujuan:** Mengubah fitur lengkap menjadi produk yang aman, cepat, dan terawat — dan membuktikan paketnya dapat diinstal bersih, tanpa menutup rilis.

**Yang Dikerjakan:**

- Audit keamanan: uji ACL, CSP, batas aset, dan input tidak tepercaya (config, manifest, `.desktop`).
- Optimasi performa: lazy-load widget, jeda update widget tersembunyi, cache icon, hindari polling yang tidak perlu.
- Aksesibilitas: navigasi keyboard untuk Dock/Panel/Launcher, fokus yang terlihat, kontras tema bawaan yang memadai.
- Penanganan kondisi khusus terverifikasi: compositor mati, HiDPI, monitor primer, WebKit tidak memenuhi syarat, widget error.
- Melengkapi Diagnostics page dan log untuk dukungan pengguna.
- Menjalankan seluruh quality gates (Bagian 12) dan memperbaiki semua temuan.
- **Dry-run packaging:** membuat paket `.deb`/AppImage dan melakukan verifikasi instalasi bersih di mesin target — tanpa signing dan tanpa tag rilis final (keduanya di Fase 7′).

**Deskripsi:** Fase ini adalah pembeda prototipe dan produk. Tidak ada jalan pintas: semua temuan audit harus ditutup sebelum bagian rilis final. Dry-run packaging dipindah ke sini agar masalah instalasi ketahuan sebelum finalisasi.

**Deliverable:** Laporan audit + hasil optimasi + Diagnostics lengkap + paket dry-run terverifikasi + semua gate hijau.

**Kriteria Selesai:** Audit keamanan bersih (tanpa temuan yang belum ditutup); target performa Bagian 14 tercapai (~150–250 MB untuk 5–8 widget); checklist aksesibilitas dasar lulus; instalasi bersih dry-run lulus.

**Quality Gate:** Penandatanganan tahap hardening oleh Penanggung Jawab Proyek setelah semua gate lulus + verifikasi instalasi bersih dry-run. (Penandatanganan rilis final tetap di Fase 7′.)

---

### Fase 7′: Wayland (opsional) + Rilis Final *(konsolidasi F10 + bagian final F11)*

**Tujuan:** Memastikan arsitektur tidak terkunci pada X11, lalu menutup rilis pertama sebagai produk yang dapat diinstal dan dibagikan.

**Yang Dikerjakan:**

- Mengeksplorasi `wlr-rs` dan protokol `wlr-foreign-toplevel-management`.
- Memastikan trait `WindowProvider` dapat diimplementasikan `WaylandWindowProvider` tanpa mengubah konsumennya.
- Mengeksplorasi `gtk-layer-shell` di Tauri dan mencatat batasannya secara jujur di dokumen.
- Finalisasi paket `.deb` dan `AppImage` dengan dependensi WebKitGTK yang jelas.
- Menyiapkan signing (jika auto-update v1.5 disiapkan) dan skrip struktur direktori default.
- Menyusun dokumentasi pengguna lengkap dan halaman *about* dengan identitas PoKo.
- Melakukan instalasi bersih final di mesin target, verifikasi autostart, dan tag rilis.

**Deskripsi:** Bagian Wayland bersifat opsional dan tidak menghalangi rilis X11; tujuannya memastikan arsitektur tidak terkunci pada X11. Bagian rilis final mengubah kode menjadi rilis pertama yang dapat diinstal pengguna lain.

**Deliverable:** Abstraksi `WindowProvider` terverifikasi + catatan eksplorasi Wayland + paket final, dokumentasi, dan rilis pertama.

**Kriteria Selesai:** Jalur X11 tidak terpengaruh dan build X11 tetap hijau; jalur Wayland terdokumentasi; instalasi bersih berhasil; aplikasi berjalan sebagai autostart; seluruh kriteria keberhasilan Bagian 15 terpenuhi.

**Quality Gate:** Jalur X11 tidak terpengaruh + DoD final (Bagian 15.2) terpenuhi seluruhnya + penandatanganan rilis final.

---

## 12. Strategi Pengujian & Quality Gates

### 12.1. Jenis Pengujian

| Jenis | Fokus | Wajib di Fase |
| :--- | :--- | :--- |
| Unit test Rust | Parser config/manifest, migrasi, penggabungan pinned+running, state machine PoKo | 1, 2′, 3′, 5′ |
| Uji keamanan | ACL deny-by-default, CSP, batas aset, input tidak tepercaya | 2′, 6′ |
| Uji integrasi sistem | `.desktop`, icon theme, EWMH/event X11, MPRIS, D-Bus, fokus jendela | 3′–5′ |
| Uji perilaku | Auto-hide, prioritas state, fullscreen, compositor, HiDPI, monitor primer | 3′, 5′, 6′ |
| Uji widget & tema | Manifest valid/invalid, penempatan, *hot reload*, isolasi error | 2′ |
| Uji stabilitas | Crash satu widget tidak menjatuhkan aplikasi; config rusak tidak crash; autostart konsisten | 1, 6′ |
| Uji performa | RAM/CPU dengan 5–8 widget + Dock aktif | 0, 6′ |
| Uji instalasi bersih | Paket di mesin target tanpa instalasi sebelumnya | 6′ (dry-run), 7′ (final) |

### 12.2. Quality Gates (Syarat Lanjut & Rilis)

Setiap gate wajib lulus; kegagalan menghentikan lanjut ke fase berikutnya.

1. **Gate Kode:** `cargo fmt --check`, `cargo clippy` bersih, TypeScript strict tanpa error, audit dependensi tanpa kerentanan kritis.
2. **Gate Unit:** Semua unit test Rust lulus di CI.
3. **Gate Keamanan:** Uji ACL/CSP lulus; tidak ada command yang dapat dipanggil widget tanpa izin.
4. **Gate Fungsional:** Kriteria selesai fase terpenuhi di mesin target (Mint XFCE).
5. **Gate Performa:** Konsumsi dalam target Bagian 14.
6. **Gate Rilis:** Audit keamanan bersih + instalasi bersih berhasil + penandatanganan Penanggung Jawab Proyek.

---

## 13. Risiko & Mitigasi

| Risiko | Dampak | Mitigasi yang Diputuskan |
| :--- | :--- | :--- |
| **WebKitGTK antar driver GPU** | Visual tidak mulus / crash | Validasi di Fase 0; opsi `WEBKIT_DISABLE_DMABUF_RENDERER=1` sebagai fallback terdokumentasi; cek versi saat startup. |
| **Compositor mati** | Jendela transparan jadi hitam/kotak | Deteksi + mode solid fallback + notifikasi (D-08). |
| **Konsumsi memori WebView** | Berat dibanding panel native | Target ~150–250 MB untuk 5–8 widget; lazy-load, jeda widget tersembunyi, cache icon. |
| **`x-win` hanya X11** | Tidak berfungsi di Wayland | X11 adalah target v1; abstraksi `WindowProvider` untuk Wayland (D-03). |
| **Layer-shell di Tauri** | Penempatan Wayland tidak sehalus native | Eksplorasi jujur di Fase 7′; tidak menghalangi rilis X11. |
| **Polling kursor membebani CPU** | Boros resource | Event-driven primer; polling hanya saat Dock tersembunyi, interval 150–250 ms. |
| **`setIgnoreCursorEvents` di Linux** | Klik tertahan jendela transparan | Uji di Fase 0; jendela kecil saja (tanpa fullscreen); fallback ukuran jendela lebih kecil. |
| **Duplikasi pinned + running** | Dock berantakan | Penggabungan `app_id`/`StartupWMClass` + grouping + badge jumlah. |
| **Widget jahat / config rusak** | Keamanan & stabilitas | ACL deny-by-default, CSP, validasi manifest/config, isolasi error, backup config. |
| **Scope creep** | Proyek tidak pernah rilis | Ruang lingkup dibekukan (D-12); penambahan hanya lewat revisi dokumen. |

---

## 14. Target Performa & Batasan

| Aspek | Target / Batasan yang Diputuskan |
| :--- | :--- |
| Konsumsi memori | ~150–250 MB seluruh shell dengan 5–8 widget aktif |
| Polling kursor (fallback) | Interval 150–250 ms, hanya saat Dock tersembunyi |
| Hover margin Dock | 2–5 px dari tepi bawah (dapat dikonfigurasi) |
| Hide delay Dock | ±500 ms (dapat dikonfigurasi) |
| Daftar jendela | Event-driven (`PropertyNotify`); polling hanya fallback |
| Perilaku saat crash | Desktop XFCE tetap berfungsi penuh; satu widget crash tidak menjatuhkan aplikasi |
| Kustomisasi | Seluruh tampilan dapat diubah lewat file tanpa *rebuild* |
| Monitor | v1: monitor primer; per-monitor di v1.5 |

---

## 15. Kriteria Keberhasilan & Definition of Done Rilis

### 15.1. Kriteria Keberhasilan Produk

1. Satu aplikasi, satu pengalaman: Island, Dock, Panel, dan Widget berjalan dalam satu proses dan terasa utuh.
2. Kustomisasi tanpa *rebuild*: tambah widget lewat folder + manifest; ubah tampilan lewat CSS.
3. Dock berfungsi penuh: pinned dapat dijalankan, running dapat difokuskan, auto-hide halus, grouping rapi.
4. PoKo hidup: state machine berjalan sesuai prioritas untuk notifikasi, musik, dan info sistem.
5. Stabil dan aman: desktop asli tidak terganggu; widget ter-sandbox ACL; config rusak tidak crash.
6. Ringan untuk ukuran sebuah shell: resource dalam target Bagian 14.

### 15.2. Definition of Done Rilis

Rilis dinyatakan selesai hanya jika **semua** terpenuhi:

- [ ] Seluruh kriteria selesai Fase 0–1 dan Fase 2′–6′, serta bagian rilis final Fase 7′, terpenuhi.
- [ ] Semua quality gates Bagian 12 lulus dan tercatat.
- [ ] Audit keamanan bersih (ACL, CSP, input tidak tepercaya).
- [ ] Target performa Bagian 14 terukur dan terpenuhi.
- [ ] Instalasi bersih di mesin target berhasil dan autostart berfungsi.
- [ ] Dokumentasi pengguna dan panduan kontribusi widget tersedia.
- [ ] Penandatanganan rilis oleh Penanggung Jawab Proyek.

---

## 16. Referensi & Inspirasi

- **Nusa** — *Dynamic Island* open-source untuk Hyprland dengan panel adaptif.
- **CouCou** — Implementasi *layer-shell* untuk tepi atas pada berbagai kompositor Linux.
- **ReyLand** — *Dynamic Island* modular dengan fitur produktivitas.
- **Seelen-UI** — Referensi sistem widget Tauri sebagai WebView terpisah dengan *hot reload*.
- **tauri-plugin-positioner** — Penempatan jendela presisi (`TopCenter`, `BottomCenter`).
- **tauri-plugin-hotswap** — Penggantian aset frontend tanpa *rebuild* binary.
- **x-win** — Daftar jendela dan icon di X11 via EWMH.
- **x11rb** — Klien X11 Rust untuk posisi kursor dan event.
- **freedesktop-file-parser + freedesktop** — Pembacaan `.desktop` dan resolusi icon theme.
- **zbus** — D-Bus Rust untuk MPRIS, notifikasi, dan Quick Toggles.
- **wlr-rs** — Binding `wlr-foreign-toplevel-management` (jalur Wayland).

---

## Lampiran A — Checklist Eksekusi v1.4

> Dikelompokkan ulang sesuai roadmap v1.4 (D-19). Setiap checkbox dari v1.3
> dipertahankan; hanya dipindah ke bawah judul fase barunya. Item Fase 0–1
> ditandai selesai sesuai progres aktual (ADR-0001, ADR-0004).

### Fase 0–1 — Fondasi & Keamanan *(sudah dieksekusi)*

- [x] Validasi transparansi, posisi, compositor, event X11, dan baseline resource (Fase 0)
- [x] Struktur repo + CI (fmt, clippy, test, audit) hijau
- [x] Config versioned + migrasi + backup + fallback aman
- [x] Logging `tracing` + Diagnostics page dasar
- [x] Capabilities/ACL + CSP per jenis jendela
- [x] Tray PoKo, global shortcut, autostart *(uji manual M-1..M-3 di mesin target tersisa — `docs/PHASE1-CHECKLIST.md` §H)*

### Fase 2′ — Widget Engine + Konten Bawaan

- [ ] Pemindai widget + validasi `widget.json`
- [ ] WebView per widget + penempatan dari config
- [ ] Allowlist command + izin per widget teruji
- [ ] Isolasi error widget teruji
- [ ] *Hot reload* widget/tema berfungsi
- [ ] Widget bawaan lengkap (Jam, Cuaca, System Monitor, Music, Calendar)
- [ ] Tema bawaan (default, iOS Glass, Minimal Dark)

### Fase 3′ — PoKo Island + Quick Toggles

- [ ] State machine PoKo + antrean notifikasi
- [ ] Quick Toggles berfungsi
- [ ] Auto-hide Island saat fullscreen

### Fase 4′ — Dock Pinned, Panel & Settings

- [ ] Pinned apps dari `.desktop` + icon theme
- [ ] Panel, Launcher pencarian fuzzy, indikator workspace
- [ ] Menu sistem
- [ ] Settings GUI minimal menulis ke `config.json`

### Fase 5′ — Dock Running & Auto-Hide

- [ ] Running apps event-driven + grouping + badge
- [ ] Fokus jendela + tooltip + menu konteks
- [ ] Auto-hide/hover + mode selalu tampil
- [ ] C-1 click-through terverifikasi ulang saat Dock tersembunyi (D-15)

### Fase 6′–7′ — Hardening & Rilis

- [ ] Audit keamanan bersih
- [ ] Target performa terpenuhi
- [ ] Aksesibilitas dasar lulus
- [ ] Abstraksi `WindowProvider` untuk Wayland disiapkan
- [ ] Paket instalasi + dokumentasi + instalasi bersih terverifikasi (dry-run F6′, final F7′)
- [ ] Penandatanganan rilis oleh Penanggung Jawab Proyek

---

## Lampiran B — Contoh File Konfigurasi & Manifest

### B.1. `config.json` (versi 1)

```json
{
  "config_version": 1,
  "island": {
    "enabled": true,
    "position": "top_center",
    "monitor": "primary"
  },
  "dock": {
    "enabled": true,
    "position": "bottom_center",
    "dock_mode": "auto_hide",
    "hover_margin_px": 4,
    "hide_delay_ms": 500,
    "pinned_apps": [
      "firefox.desktop",
      "thunar.desktop",
      "mousepad.desktop"
    ]
  },
  "panel": {
    "enabled": true,
    "shortcut": "Super+Space"
  },
  "widgets": [
    { "id": "jam-analog", "x": 40, "y": 40, "enabled": true, "config": {} },
    { "id": "cuaca", "x": 40, "y": 220, "enabled": true, "config": { "city": "Batam" } }
  ],
  "theme": "default"
}
```

### B.2. `widget.json` (contoh widget Cuaca)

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
    "city": { "type": "string", "default": "Batam" }
  }
}
```

### B.3. Prinsip Capabilities (ilustrasi)

- **Island/Dock/Panel:** boleh menerima event sistem, tidak boleh menulis config.
- **Settings:** satu-satunya yang boleh memanggil command tulis config.
- **Widget:** hanya command sesuai `permissions` di manifest-nya; selain itu ditolak dan dicatat di log.

---

## Lampiran C — Pernyataan Akuntabilitas

Dokumen v1.4 ini menetapkan keputusan final atas arsitektur, ruang lingkup, dan standar kualitas Raa-PockyIsland. Keputusan D-01 sampai D-19 adalah keputusan Penanggung Jawab Proyek dan menjadi dasar eksekusi.

D-19 mencatat reorganisasi roadmap (konsolidasi Fase 2–11 menjadi Fase 2′–7′) tanpa mengubah ruang lingkup maupun melonggarkan Quality Gate.

Setiap penyimpangan dari keputusan ini — termasuk penambahan fitur di luar MVP, perubahan stack, atau pelonggaran quality gates — hanya sah jika dicatat sebagai revisi dokumen yang disetujui Penanggung Jawab Proyek, beserta alasan dan konsekuensinya.

Rilis pertama dinyatakan berhasil hanya jika Definition of Done di Bagian 15.2 terpenuhi secara utuh dan ditandatangani. Dengan pernyataan ini, arah proyek, batasannya, dan standar kualitasnya dapat dipertanggungjawabkan secara terbuka.

---

## Riwayat Revisi

| Versi | Perubahan |
| :--- | :--- |
| 1.1 | Revisi production-grade awal; rincian di Bagian 3 |
| 1.3 | Keputusan D-13…D-18 (hasil Fase 0 + privasi repo) |
| **1.4** | **D-19: Fase 2–11 dikonsolidasikan menjadi Fase 2′–7′ tanpa mengurangi Quality Gate. §11 disusun ulang (6 fase baru), §12.1/§13/§15.2 dipetakan ulang, Lampiran A dikelompokkan ulang, Lampiran C diperbarui, D-15 & §9.5 disesuaikan. Rincian: ADR-0005.** |

---

*Dokumen v1.1 merupakan revisi production-grade atas gabungan Proposal 1 (fondasi shell, PoKo Island, widget, tema) dan Proposal 2 (Raa-Dock: pinned apps, running apps, auto-hide, jalur Wayland), dengan keputusan final yang diambil dan dipertanggungjawabkan oleh Penanggung Jawab Proyek.*
