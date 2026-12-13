# ADR-0003 — Privasi Artefak & Kebersihan Repositori

| Field | Isi |
| :--- | :--- |
| **Status** | ✅ **ACCEPTED** |
| **Tanggal** | 13 Desember 2026 |
| **Pemilik keputusan** | Penanggung Jawab Proyek |
| **Terkait** | ADR-0001 (hasil Fase 0), charter D-11 (quality gate) |

---

## 1. Konteks

Laporan probe Fase 0 (`reports/*.json`) dirancang untuk di-commit sebagai bukti
yang dapat diverifikasi terhadap ADR-0001. Namun nama berkasnya memuat
`hostname` mesin pengguna:

```
phase0-report-<username>-<laptop-model>_-20261213T051846Z.json
              ^^^^^^^^^^ ^^^^^^^^^^^^^^
              nama akun   model perangkat
```

*(Nilai sebenarnya sengaja tidak ditulis di dokumen ini — menuliskannya justru
akan memindahkan PII ke dalam repo yang sedianya dibersihkan.)*

Pola `"<user>-<model-laptop>"` adalah **PII**: ia mengidentifikasi orang dan
perangkat kerasnya. Bila repo dibuka publik, nama berkas ini terindeks mesin
pencari dan sulit ditarik kembali. Git juga menyimpan riwayat — menghapus berkas
di commit berikutnya **tidak** menghapusnya dari history.

Isi JSON-nya sendiri sudah aman: hanya OS, kernel, tipe sesi, `DISPLAY`, vendor X
server, geometri layar, dan hasil check. Tidak ada username, hostname, path home,
atau nama jendela.

Selain itu, folder `reports/` berpotensi menerima laporan dari setiap mesin yang
menjalankan gate — termasuk mesin kontributor lain.

---

## 2. Keputusan

**D-16 — Nama berkas laporan tidak boleh memuat PII.**

`safe_hostname()` diganti `safe_slug()`, yang menghasilkan
`<distro-id>-<arch>` (contoh: `mint-x86_64`, `debian-x86_64`). Hostname dan
username **tidak pernah** dipakai. Fungsi lama dipertahankan sebagai alias agar
pemanggil lama tidak rusak, tetapi tidak lagi mengembalikan hostname.

Pola nama berkas menjadi:

```
reports/phase0-session-<distro>-<arch>-<UTC timestamp>.json
```

**D-17 — `reports/` di-commit secara selektif, bukan borongan.**

Yang boleh masuk repo hanya laporan yang menjadi **acuan keputusan** di ADR, dan
hanya setelah diperiksa bebas PII. Laporan lokal hasil percobaan (`--e2e`,
`--headless`) tidak di-commit.

**D-18 — Setiap commit diperiksa sebelum push.**

Pemeriksaan minimum: tidak ada `.env`, kunci, token, `target/`, `node_modules/`,
dan tidak ada username/hostname di berkas mana pun.

---

## 3. Konsekuensi

**Positif**

- Repo aman dibuka publik kapan saja tanpa pembersihan history.
- Laporan tetap dapat diverifikasi: distro + arsitektur + timestamp cukup untuk
  membuktikan pada platform apa gate dijalankan.
- Kontributor tidak perlu menyunting nama berkas secara manual.

**Negatif / diterima**

- Kehilangan pembeda antar-mesin dengan distro & arsitektur sama. Diterima: bila
  suatu saat perlu membedakan dua mesin, gunakan label yang diberikan pengguna
  secara sadar (`RAA_REPORT_LABEL`), bukan hostname.
- Riwayat nama berkas lama di mesin pengguna tidak berubah. Diterima: repo belum
  pernah di-push, jadi tidak ada history yang perlu dibersihkan.

---

## 4. Aturan `.gitignore` yang Ditegaskan

| Pola | Alasan |
| :--- | :--- |
| `target/`, `node_modules/`, `__pycache__/`, `.venv/`, `dist/` | Artefak build, selalu dapat dibuat ulang |
| `.run/`, `*.pid`, `*.log` | State runtime |
| `.env`, `.env.*`, `*.pem`, `*.key`, `.gh-token`, `.netrc` | Rahasia — sekali masuk history harus `filter-repo` |
| `reports/local/`, `*.probe.json` | Percobaan lokal |
| `.DS_Store`, `Thumbs.db`, `*~`, `*.swp`, `.idea/` | Sampah OS/editor |

Catatan: **`Cargo.lock` justru WAJIB di-commit** untuk proyek yang menghasilkan
binary — tanpa itu build tidak reproducible.

---

## 5. Tanda Tangan

```
Nama      : Penanggung Jawab Proyek Raa-PockyIsland
Keputusan : DITERIMA — D-16, D-17, D-18
Tanggal   : 13 Desember 2026
```
