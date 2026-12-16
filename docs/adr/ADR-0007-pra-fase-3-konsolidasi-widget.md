# ADR-0007 — Pra-Fase 3′: Konsolidasi Arah ("Semua adalah Widget") + Pelunasan Temuan Fase 2′

| | |
| :--- | :--- |
| **Status** | Diterima (disetujui Penanggung Jawab, 2026-12-16) |
| **Tanggal** | 2026-12-16 |
| **Konteks keputusan** | Hasil uji mesin target Fase 2′ (N-1..N-5), pengamatan visual pemilik, charter v1.4 |
| **Keputusan baru** | D-20 … D-27 (rinci di §3) |
| **Mengubah / menyentuh** | D-01 (tetap berlaku), D-04 (diperluas dengan tingkat `system`), D-12 (ruang lingkup produk tidak berubah, arsitektur berubah), charter §10 (arsitektur), §11 (roadmap), §14 (performa) |
| **Bukti** | [`reports/phase2-manual-linuxmint-x86_64-20261215T182811Z.md`](../../reports/phase2-manual-linuxmint-x86_64-20261215T182811Z.md); laporan uji ulang `…T223729Z.md` (masuk lewat PR perbaikan terpisah) |
| **Dampak** | `src-tauri/src/{main.rs,windows/,widget_host.rs,widgets/,ipc/,diagnostics/}`, `src/{island,dock,panel,settings,diagnostics}/`, `widgets/`, `docs/WIDGETS.md`, `docs/THEMES.md`, README, charter |

> **Dokumen ini adalah titik masuk tunggal Pra-Fase 3′.** Semua temuan,
> keputusan, paket kerja, gerbang uji, dan kriteria keluar ada di sini.
> Fase 3′ (state PoKo + Quick Toggles) **tidak dimulai** sebelum §7 terpenuhi.

## 1. Konteks

Fase 2′ dibangun dengan 112 uji unit dan validator widget/tema, tetapi baru pada uji pertama di mesin
target (Linux Mint 22.3, X11, 1366×768, **RAM 1673 MB**, WebKitGTK 2.52.6)
terlihat bahwa:

1. Jendela shell (Island, Dock, Panel, Settings, Diagnostics) dan widget
   berjalan sebagai **dua sistem jendela paralel** dengan cara penempatan,
   layer, tema, dan hot reload yang berbeda. Hampir seluruh temuan di §2
   bersumber dari duplikasi ini.
2. Tampilan Island dan Dock belum sesuai maksud desain, dan semua widget
   tampil di atas jendela apa pun (seharusnya di level desktop).
3. Pemakaian memori nyata jauh di atas anggaran charter.

Pemilik mengusulkan satu mesin saja: **Island, Dock, dan seluruh konten
adalah widget bawaan** yang dapat dikonfigurasi tetapi tidak dapat dihapus,
dengan opsi per-widget untuk "selalu di atas jendela" dan "sembunyi saat
layar penuh". Pendapat teknis atas usulan itu dan keputusan akhirnya
dicatat di sini. Waktu perubahan ini termurah sekarang: Island baru berupa
pill jam dan Dock masih rail kosong, belum ada logika Fase 3′ yang dibongkar.

## 2. Temuan

Status bukti: **Terbukti** (kode/log/laporan terbaca), **Observasi**
(dilaporkan pemilik, penyebab belum diverifikasi), **Hipotesis**.

### 2.1 Temuan terbuka (harus selesai di Pra-Fase 3′)

| ID | Temuan | Bukti | Status | Paket |
| :--- | :--- | :--- | :--- | :--- |
| F-03 | Island/Dock/Panel memanggil `diagnostics_snapshot` (mode solid, D-08) tetapi ACL hanya mengizinkan Diagnostics/Settings: fallback tanpa compositor **tidak pernah aktif** dan 3 WARN pelanggaran ACL tercatat tiap start | Log uji ulang; `shared/solid-mode.ts` | Terbukti | A3 |
| F-04 | Island: pill setinggi 60% jendela dan rata tengah vertikal → tidak menempel ke tepi atas; lebar hanya mengikuti isi (titik + jam) dengan radius 999 px → hampir bulat | CSS `src/island/index.html`; observasi pemilik | Terbukti | A1 |
| F-05 | Dock: rail berisi 5 slot 34 px (≈ 250×62 px) berradius 999 px → hampir kotak membulat; **posisi tampil di atas, sebaris Island**, padahal kode menghitung (342, 691) | CSS; log; observasi | Bentuk terbukti; posisi **Hipotesis**: window manager memindahkan jendela karena tipe jendela (`_NET_WM_WINDOW_TYPE_DOCK`) tidak diatur | A1, C2 |
| F-06 | Semua widget `always_on_top(true)`; tidak ada `always_on_bottom`/type hint | `widget_host.rs:359` | Terbukti | B2 |
| F-07 | `set_focus()` dipanggil tiap jendela dibuat/dibuat ulang → mencuri fokus | `widget_host.rs:370`, `main.rs:399` | Terbukti | A2 |
| F-08 | N-5: start kedua dengan `minimal-dark` tidak mencapai status "siap" dalam 60 dtk (log berhenti setelah 2 WARN slot) | Laporan uji ulang | **Hipotesis** (urut kemungkinan): sisa proses WebKit instance pertama + RAM terbatas; restart macet terlepas dari tema; tema | C3 |
| F-09 | Memori: 10 proses `WebKitWebProcess` + 1 `WebKitNetworkProcess` + shell; **total PSS 620,6 MB** (build debug) vs anggaran §14 150–250 MB. Panel/Settings/Diagnostics dibuat sejak awal walau tersembunyi | Laporan uji (kolom PSS) | Terbukti | B4, C4 |
| F-10 | Satu perubahan manifest → **semua** widget dibuat ulang berurutan (≈ 5 dtk, berkedip) | Log N-3 | Terbukti | B5 |
| F-11 | Penghitung `widget aktif` basi: log menulis 6 padahal 5 setelah widget dihapus | Log N-3 | Terbukti | A6 |
| F-12 | Slot widget yang foldernya sudah tidak ada tetap tinggal di `config.json` dan memicu WARN tiap start | Log | Terbukti | A6 |
| F-13 | Diagnostics membaca `raa-pockyisland.log`, tetapi appender harian menulis `raa-pockyisland.log.YYYY-MM-DD` → tail log kemungkinan selalu kosong | Kode `diagnostics/log.rs` vs `mod.rs` | Terbukti (kode); dampak runtime belum dilihat | A4 |
| F-14 | `Cargo.lock` tidak di-commit (aplikasi biner → build tak reproducible; `cargo audit` memakai lockfile yang dibuat ulang) | Repo | Terbukti | A5 |
| F-15 | ADR-0001 mencatat V-05 777 µs, V-07 rata-rata 222 µs / puncak 6985 µs, 8 jendela; laporan JSON acuan menunjukkan 1145 µs, 128 µs / 170 µs, 6 jendela. W-01/W-03 tidak didukung bukti di repo | ADR-0001 §3–4 vs `reports/phase0-…json` | Terbukti | A7 |
| F-16 | Komentar usang di `main.rs:32` ("single-instance … Phase 11", penomoran sebelum D-19) | Kode | Terbukti | A7 |
| F-17 | `island.position` bertipe `String` bebas, tidak divalidasi sebagai enum | `config/mod.rs` | Terbukti | B7 |
| F-18 | Anggaran memori charter §14 tidak dapat dipenuhi oleh model satu-WebView-per-widget (tiap WebKitWebProcess 39–60 MB PSS); acuan perangkat "2 GB" di proposal awal, aktual **1673 MB** | Laporan uji | Terbukti | C4, D |

### 2.2 Sudah selesai / terverifikasi (dicatat agar tidak diulang)

| ID | Hal | Bukti |
| :--- | :--- | :--- |
| F-01 | Halaman shell gagal dimuat (`asset not found: <peran>.html`; Vite menghasilkan `dist/src/<peran>/index.html`) — **diperbaiki** (PR perbaikan terpisah, commit `93fc580`) | Log uji pertama; build ulang |
| F-02 | Skrip uji memberi hasil palsu (`grep -q` + `pipefail` → SIGPIPE) — **diperbaiki**; pengukuran memori kini PSS | Laporan uji ulang |
| V-01 | **IPC dari `widget://` berfungsi** (dugaan "origin remote diblokir" **salah**) dan backend menolak + mencatat command tanpa izin | N-3d, N-4c |
| V-02 | Hot reload CSS widget, tema, dan folder widget baru tanpa restart berfungsi | N-2 |
| V-03 | 5 widget bawaan tampil, config 5 slot valid di 1366×768, tanpa ERROR/panic setelah F-01 | N-1 (uji ulang) |

## 3. Keputusan

| ID | Keputusan | Alasan | Ditolak / Konsekuensi |
| :--- | :--- | :--- | :--- |
| **D-20** | **Satu engine jendela: Island, Dock, dan semua konten adalah widget.** Panel, Settings, dan Diagnostics juga memakai engine yang sama sebagai widget `on_demand`. Hanya **tray** yang bukan widget (jalan pulang, D-23). Widget punya dua tingkat: **`system`** (bawaan aplikasi, izin istimewa, tidak dapat dihapus) dan **`user`** (sandbox ketat seperti D-04). | Dua sistem paralel adalah sumber F-01, F-03, F-04..F-07, F-10. Satu engine = satu penempatan, satu layer, satu tema, satu hot reload, satu konfigurasi. | **Ditolak:** (a) tetap dua sistem dan hanya menambal bug — duplikasi terus melahirkan bug serupa; (b) satu tingkat tanpa pembeda — Island/Dock butuh MPRIS, notifikasi D-Bus, daftar jendela X11, deteksi layar penuh; memberi izin itu ke semua widget merusak D-04; (c) menunda sampai setelah Fase 3′ — biaya migrasi naik begitu logika state PoKo ada. **Konsekuensi:** tingkat `system` hanya dimuat dari folder bawaan aplikasi; manifest `tier: "system"` di folder user ditolak. |
| **D-21** | **Manifest memiliki blok `window`** untuk perilaku jendela: `anchor` (tepi, perataan, margin), `size_mode` (`fixed` \| `content`), `layer` (`desktop` \| `normal` \| `top`), `hide_on_fullscreen`, `click_through`, `lifecycle` (`always` \| `on_demand`). Sketsa di §4.1; skema final ditetapkan di paket B1 dan didokumentasikan di `docs/WIDGETS.md`. Manifest lama tanpa blok ini tetap valid dengan nilai bawaan aman. | Island harus menempel/mengambang di tepi dengan perataan, Dock harus melebar mengikuti isi; keduanya tidak bisa dinyatakan lewat slot x/y tetap. Opsi layer & layar penuh menjadi sifat umum, bukan kode khusus. | **Ditolak:** menaruh perilaku ini di config pengguna saja (pembuat widget tidak bisa menyatakan kebutuhan jendelanya). **Konsekuensi:** pengguna tetap dapat menimpa `layer`, `hide_on_fullscreen`, posisi, dan tampil/sembunyi lewat `config.json`. |
| **D-22** | **Layer & fokus:** bawaan widget `user` = `desktop` (selalu di bawah jendela lain, tidak di taskbar/pager, terlihat di semua workspace); Island & Dock = `top` dengan `hide_on_fullscreen: true`. Jendela **tidak pernah** merebut fokus saat dibuat. Pemetaan X11 (XFCE/xfwm4) — `desktop`: below + skip taskbar/pager + sticky; `top`: type hint Dock + above. | Widget yang menutupi aplikasi dan mencuri fokus tidak layak pakai (F-06, F-07). | **Konsekuensi:** pemetaan ini **belum terbukti** di xfwm4 dan menjadi gerbang P-1/P-3/P-4 (§6). Jika gagal, alternatif ditinjau (type hint Utility + below; integrasi xfdesktop) sebelum lanjut. |
| **D-23** | **Komponen inti terkunci:** widget `system` dapat dikonfigurasi (tampil/sembunyi, layer, layar penuh, posisi, tema) tetapi **tidak dapat dihapus/di-uninstall**. Selalu ada jalan pulang yang tidak bergantung pada widget: menu **tray** dan `raa-pockyisland --reset-widgets`. | Pengguna yang menyembunyikan Island dan Dock tidak boleh terkunci di luar UI. | **Ditolak:** menjadikan tray sebuah widget (bisa ikut tersembunyi). |
| **D-24** | **Spesifikasi visual awal (disetel pada uji visual 1366×768, D-13):** Island **mengambang dengan celah kecil dari tepi atas** (keputusan pemilik) — celah awal 6 px, kapsul penuh tinggi jendela, lebar minimum 168 px, radius kapsul; Dock = kapsul panjang di tengah bawah dengan margin bawah 8 px, lebar mengikuti isi (`size_mode: content`) dengan lebar minimum. Angka adalah titik awal, bukan komitmen. | Memperbaiki F-04 dan F-05 dengan maksud desain yang jelas. | **Ditolak:** Island gaya notch menempel rata (pilihan pemilik: mengambang). |
| **D-25** | **Jendela `on_demand` tidak dibuat sebelum dibuka** (Panel, Settings, Diagnostics) dan ditutup/dibuang saat tidak dipakai. | F-09: tiga WebView tersembunyi menelan ± 150 MB (estimasi, belum diukur). | **Konsekuensi:** latensi buka pertama sedikit lebih besar; diukur di P-6. |
| **D-26** | **Anggaran memori diukur dengan PSS, bukan RSS**, pada kondisi diam (Island + Dock + 5 widget). Anggaran §14 (150–250 MB) **dicabut** karena tidak dapat dicapai model WebView-per-widget (F-18). Target sementara ≈ **450 MB PSS** (build debug; estimasi dari 620,6 MB dikurangi tiga WebView D-25) dan **ditetapkan ulang** setelah paket C4. Opsi menggabungkan widget ringan ke satu WebView dievaluasi sebagai spike di C4 — **bukan keputusan**. | RSS menghitung ganda halaman bersama (2028 MB RSS vs 1673 MB RAM fisik) dan menyesatkan. | **Ditolak:** mempertahankan angka 150–250 MB tanpa pengukuran. |
| **D-27** | **Pra-Fase 3′ adalah gerbang:** semua paket di §4 selesai dan semua gerbang di §6 lulus sebelum Fase 3′ dimulai. Pra-Fase 3′ **tidak menambah fitur produk** (D-12 tetap): hanya perbaikan, refaktor ke engine tunggal, dan pembersihan dokumen. Fitur ide PockyRaa (sholat, clipboard, kantong file, fokus) tetap di luar cakupan dan dibahas setelah Fase 3′. | Mencegah temuan menumpuk dan mencegah Fase 3′ dibangun di atas fondasi yang bergeser. | |

## 4. Rancangan ringkas

### 4.1 Sketsa manifest (tidak final)

```json
{
  "id": "island",
  "tier": "system",
  "window": {
    "anchor": { "edge": "top", "align": "center", "margin": 6 },
    "size_mode": "content",
    "layer": "top",
    "hide_on_fullscreen": true,
    "click_through": false,
    "lifecycle": "always"
  },
  "permissions": ["mpris:read", "system:read"]
}
```

Widget `user` tanpa blok `window` setara dengan `layer: desktop`,
`hide_on_fullscreen: false`, `lifecycle: always`, posisi dari `config.json`.

### 4.2 Antarmuka Pengaturan

Island dan Dock tampil sebagai **"Komponen inti"** (sakelar: Tampil,
Di atas jendela, Sembunyi saat layar penuh), terpisah dari daftar
**"Widget"**. Arsitektur seragam tidak boleh bocor ke UI sebagai tombol
"hapus" pada komponen inti.

### 4.3 Narasi produk

> Raa-PockyIsland adalah platform widget; Island dan Dock adalah widget
> bawaannya yang paling istimewa.

## 5. Paket kerja

Urutan: A (perbaikan kecil, aman di model lama maupun baru) → B
(pergeseran arsitektur) → C (gerbang di mesin target) → D (dokumen).
Satu PR per paket/trek kecil; setiap PR menyertakan bukti ujinya.

### Trek A — Perbaikan cepat

| Paket | Isi | Temuan | Selesai bila |
| :--- | :--- | :--- | :--- |
| A1 | CSS Island (rata atas, celah 6 px, lebar minimum) dan Dock (kapsul panjang); diagnosis posisi Dock di xfwm4 (`xwininfo -root -tree`, `xprop -root _NET_WORKAREA`) | F-04, F-05 | Foto/ukur posisi aktual = posisi diminta (P-2, P-3) |
| A2 | Hapus `set_focus()` saat pembuatan jendela | F-07 | Membuat/membuat ulang widget tidak memindahkan fokus |
| A3 | Izinkan pembacaan lingkungan untuk mode solid bagi Island/Dock/Panel (command minimal) atau pindahkan deteksi ke sisi Rust | F-03 | Tidak ada WARN ACL saat start; mode solid dapat aktif |
| A4 | Samakan nama berkas log antara appender dan pembaca Diagnostics | F-13 | Tail log di Diagnostics terisi |
| A5 | Commit `Cargo.lock`; sesuaikan CI (`cargo audit` memakai lockfile repo) | F-14 | CI hijau dengan lockfile |
| A6 | Perbaiki penghitung widget aktif; pangkas slot yatim di config | F-11, F-12 | Log akurat; tidak ada WARN slot yatim |
| A7 | Rekonsiliasi ADR-0001 dengan laporan acuan; hapus komentar usang `main.rs:32`; perbarui centang Lampiran A charter | F-15, F-16 | Angka ADR = angka laporan di repo |

### Trek B — Pergeseran arsitektur (D-20..D-25)

| Paket | Isi | Selesai bila |
| :--- | :--- | :--- |
| B1 | Skema manifest v2 (`tier`, blok `window`) + validasi + migrasi manifest lama; uji unit | `check_widgets.py` & uji unit lulus; manifest lama tetap valid |
| B2 | Pembuat jendela tunggal: anchor, `size_mode`, layer X11 (below/above/type hint), `hide_on_fullscreen`, tanpa fokus | P-1, P-2, P-3, P-4 lulus |
| B3 | Migrasi Island, Dock, Panel, Settings, Diagnostics menjadi widget `system` (folder bawaan, tidak bisa dihapus); `WindowRole`/`place_role` dipensiunkan | Tidak ada jalur jendela shell terpisah di kode |
| B4 | `lifecycle: on_demand` untuk Panel/Settings/Diagnostics | Tidak ada WebView tersembunyi saat diam (P-6) |
| B5 | Hot reload selektif: hanya widget yang berubah yang dibuat ulang | Satu perubahan manifest tidak mengedipkan widget lain |
| B6 | Pengaturan "Komponen inti"; tray sebagai jalan pulang; `--reset-widgets` | P-7 lulus |
| B7 | Migrasi `config.json` ke versi baru (kerangka migrasi D-03 yang ada); `island.position` menjadi enum/`anchor` | Config lama termigrasi tanpa kehilangan data; ada cadangan `.bak` |

### Trek C — Gerbang & investigasi di mesin target

| Paket | Isi | Temuan |
| :--- | :--- | :--- |
| C1 | Generalisasi `scripts/phase2-n-check.sh` agar mencakup gerbang §6 dan menghasilkan laporan otomatis | — |
| C2 | Diagnosis penempatan Dock oleh window manager | F-05 |
| C3 | Investigasi restart (start–stop–start berulang, proses WebKit yatim, memori) | F-08 |
| C4 | Ukur PSS sebelum/sesudah B4; spike satu-WebView-untuk-widget-ringan; tetapkan ulang anggaran | F-09, F-18 |

### Trek D — Dokumen

| Paket | Isi |
| :--- | :--- |
| D1 | Charter v1.5: arsitektur (§10), roadmap (§11), performa (§14), D-20..D-27, Lampiran A, acuan perangkat 1673 MB |
| D2 | `docs/WIDGETS.md` (skema manifest v2, tier, layer), `docs/THEMES.md` (variabel baru bila ada) |
| D3 | README (status & narasi §4.3), CHANGELOG |
| D4 | `docs/PRA-FASE3-CHECKLIST.md` — gerbang §6 + kriteria keluar §7 dengan kolom bukti, mengikuti pola checklist fase sebelumnya |

## 6. Gerbang uji di mesin target (Mint 22.3 / X11 / 1366×768)

Dijalankan lewat skrip uji (C1); hasil di `reports/` secara selektif (D-17,
bebas PII, D-16/D-18).

| Gerbang | Yang dibuktikan |
| :--- | :--- |
| P-1 | Widget `layer: desktop` selalu di bawah jendela aplikasi; tetap terlihat di desktop; tidak mencuri fokus |
| P-2 | Island: posisi & ukuran aktual sama dengan yang diminta; kapsul sesuai D-24 (mengambang dengan celah) |
| P-3 | Dock: berada di bawah, tidak dipindah window manager; bentuk sesuai D-24 |
| P-4 | Layar penuh (video/permainan): Island, Dock, dan widget bertanda `hide_on_fullscreen` bersembunyi lalu kembali |
| P-5 | Start–stop–start ≥ 3 kali: tidak ada proses WebKit yatim; N-5 (tema `minimal-dark`) lulus |
| P-6 | PSS kondisi diam terukur dan dicatat; tidak ada WebView untuk jendela `on_demand` yang tertutup |
| P-7 | Island & Dock disembunyikan lalu dipulihkan lewat tray dan `--reset-widgets` |
| P-8 | N-1..N-5 diulang dan lulus semua; tidak ada WARN ACL palsu (F-03) |

## 7. Kriteria keluar Pra-Fase 3′

- [ ] Semua temuan §2.1 berstatus selesai atau dipindah dengan alasan tertulis.
- [ ] Paket A1–A7, B1–B7, C1–C4, D1–D4 selesai.
- [ ] Gerbang P-1 … P-8 lulus dan terdokumentasi.
- [ ] CI hijau dengan `Cargo.lock` di repo.
- [ ] Charter v1.5, `docs/WIDGETS.md`, README konsisten dengan ADR ini.
- [ ] Anggaran memori baru ditetapkan berdasarkan pengukuran PSS.

## 8. Risiko

| Risiko | Mitigasi |
| :--- | :--- |
| Widget `system` menjadi celah hak istimewa | Hanya dimuat dari folder bawaan aplikasi; `tier: "system"` di folder user ditolak; izin tetap tertulis di manifest |
| xfwm4 tidak menghormati below/type hint seperti dugaan | Gerbang P-1/P-3/P-4 sebelum paket B bergantung padanya; alternatif disiapkan di D-22 |
| Island dinamis (resize) memicu kedip atau masalah click-through (gerbang C-1 charter) | Uji di P-2/P-4; ukuran konten dibatasi; tinjau desain sebelum Fase 3′ jika gagal |
| Migrasi shell → widget memecah hot reload/uji yang ada | B1 lebih dulu dengan manifest lama tetap valid; uji unit dipertahankan |
| Pra-Fase 3′ melebar menjadi fitur baru | D-27: tanpa fitur produk; fitur ide PockyRaa ditunda |
| Anggaran memori tetap terlalu besar di RAM 1,6 GB | C4: ukur, evaluasi satu-WebView, tetapkan ulang target |

## 9. Di luar cakupan

State PoKo dan Quick Toggles (Fase 3′), isi Dock (Fase 4′–5′), fitur
PockyRaa (jadwal sholat, clipboard, kantong file, fokus, QR share),
multi-monitor, Wayland (Fase 7′), marketplace.

## 10. Catatan kejujuran

- Penyebab F-05 (posisi Dock) dan F-08 (restart macet) **belum diketahui**;
  yang tertulis adalah hipotesis, diselesaikan di C2/C3.
- Pemetaan layer X11 (D-22) dan target memori (D-26) adalah **dugaan teknis**
  sampai gerbang P-1..P-6 lulus.
- Sebelum B3 selesai, Island/Dock/Panel masih berjalan sebagai jendela shell;
  dokumen lain (README, charter) masih menggambarkan arsitektur lama sampai D1–D3.
