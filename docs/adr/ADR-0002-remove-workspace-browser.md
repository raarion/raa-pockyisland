# ADR-0002 — Menghapus Penjelajah Workspace Berbasis Browser

| Field | Isi |
| :--- | :--- |
| **Status** | ✅ **ACCEPTED** |
| **Tanggal** | 13 Desember 2026 |
| **Pemilik keputusan** | Penanggung Jawab Proyek |
| **Terkait** | ADR-0001, charter D-12 (disiplin ruang lingkup) |

---

## 1. Konteks

Selama Fase 0 dibangun alat bantu pengembangan: `tools/workspace-browser/`, server
HTTP stdlib baca-saja untuk menelusuri, mempratinjau, dan mengunduh isi workspace
sandbox dari browser. Alat ini berfungsi, diperbaiki dari versi awal, dan diuji
dengan 26 unit test — termasuk menutup bug nyata (ZIP yang membuang `.github/` dan
`.gitignore`, serta dua bug escaping JavaScript yang mematikan halaman).

Saat diuji di pratinjau Arena, ditemukan bahwa **browser memblokir unduhan di
dalam iframe ber-sandbox**, dan pemblokiran itu tidak dapat dilewati dari
JavaScript halaman. Pengujian dengan Chromium membuktikan:

| Konteks | Halaman | Klik unduh |
| :--- | :--- | :--- |
| Tab penuh | ✅ | ✅ berhasil |
| iframe `allow-scripts` | ❌ fetch gagal | ❌ diblokir |
| iframe `+ allow-same-origin` | ✅ | ❌ tetap diblokir |

Sementara itu `curl` dari terminal pengguna bekerja tanpa hambatan, karena
pemblokiran itu terjadi di browser, bukan di jaringan.

## 2. Keputusan

**Hapus `tools/workspace-browser/` beserta `scripts/workspace-browser.sh`, job CI
`browser`, dan seluruh referensinya di README/COMMANDS.**

Jalur pengambilan berkas dari sandbox ditetapkan menjadi:

```bash
curl -fLOJ "https://<preview-host>/zip/raa-pockyisland"
curl -fLOJ "https://<preview-host>/download/<rel>"
```

## 3. Alasan

1. **Nilai alat ini tidak sebanding dengan bobotnya.** Tujuan satu-satunya adalah
   memindahkan berkas keluar sandbox; `curl` melakukan itu lebih baik, tanpa
   server, tanpa 26 test, tanpa permukaan serangan.
2. **Ia tidak akan pernah menyelesaikan masalah yang membuatnya dibuat.** Unduhan
   di dalam pratinjau diblokir browser secara desain. Menambah kode di sisi server
   tidak mengubah fakta itu.
3. **Permukaan serangan tidak nol.** Server menyajikan seluruh `/home/user`
   dengan bind `0.0.0.0` dan tanpa autentikasi default. Untuk sandbox pribadi itu
   dapat diterima, tetapi tidak layak dipertahankan sebagai bagian repo.
4. **Disiplin ruang lingkup (D-12).** Charter menetapkan tidak ada fitur di luar
   MVP tanpa revisi dokumen. Alat ini bukan bagian produk sama sekali.
5. **Repo harus tetap ramping.** Satu folder alat bantu beserta dokumentasinya
   menambah ~50 KB dan satu job CI yang harus dijaga selamanya.

## 4. Konsekuensi

**Positif**

- Repo lebih ramping; satu job CI lebih sedikit.
- Tidak ada server HTTP yang perlu diatribusikan atau diamankan.
- README/COMMANDS kini mengarahkan ke satu jalur yang benar-benar bekerja.

**Negatif / diterima**

- Kehilangan pratinjau markdown langsung di browser. Diterima: dokumen tetap
  dapat dibaca lewat `curl` + editor lokal, atau lewat `view` bawaan GitHub
  setelah repo di-push.
- Kehilangan pencarian nama berkas lintas folder dari browser. Diterima:
  `grep -r`/`fd` di terminal lebih cepat.
- Riwayat pengembangan alat ini tidak lagi ada di `main`. Diterima: keputusan dan
  pelajarannya diabadikan di ADR ini dan di CHANGELOG.

## 5. Pelajaran yang Diabadikan

Tiga hal dari pekerjaan ini tetap berlaku, meski kodenya dihapus:

1. **Jangan menyelesaikan masalah di lapisan yang salah.** Unduhan diblokir
   browser; menambal server tidak akan pernah berhasil. Uji konteksnya lebih dulu
   sebelum menulis kode.
2. **ZIP proyek wajib menyertakan berkas bertitik.** Membuang entri berawalan titik
   merusak repo hasil unduhan. Jika alat ZIP dibuat lagi, aturan ini berlaku.
3. **JavaScript yang disematkan di string Python wajib divalidasi.** Dua kali
   halaman mati total sementara Python tetap compile. `node --check` pada blok
   `<script>` adalah pengaman yang murah.

## 6. Alternatif yang Ditolak

| Alternatif | Alasan ditolak |
| :--- | :--- |
| Menyimpan alat tetapi menonaktifkannya dari CI | Tetap menambah bobot repo dan permukaan serangan tanpa manfaat. |
| Mengubahnya menjadi CLI (`raa-browse list/zip`) | `curl` + `tar`/`zip` sudah melakukan hal yang sama; menambah kode yang harus dirawat. |
| Menambah token wajib lalu mempertahankannya | Menyelesaikan masalah keamanan, bukan masalah utama: alat ini tidak diperlukan. |

---

## 7. Tanda Tangan

```
Nama      : Penanggung Jawab Proyek Raa-PockyIsland
Keputusan : DITERIMA — alat dihapus, jalur curl ditetapkan
Tanggal   : 13 Desember 2026
```
