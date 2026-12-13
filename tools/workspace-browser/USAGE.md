# Penjelajah Workspace Langit

Server **baca-saja** berbasis stdlib Python untuk menelusuri, mempratinjau, dan
mengunduh isi workspace sandbox (`/home/user`) langsung dari browser — tanpa
dependensi eksternal, tanpa menulis apa pun ke disk.

Dipakai sebagai jembatan antara sandbox dan Anda: alih-alih menebak isi folder,
Anda bisa melihatnya, membaca markdown-nya, dan mengunduh ZIP folder proyek yang
**utuh** (termasuk `.github/` dan `.gitignore`).

```
┌──────────────┐   HTTP    ┌───────────────────────┐   baca-saja   ┌──────────────┐
│  Browser     │ ────────► │ server.py (stdlib)    │ ────────────► │ /home/user   │
│  (preview)   │ ◄──────── │ rute: / /api /view /zip│ ◄──────────── │  workspace   │
└──────────────┘           └───────────────────────┘               └──────────────┘
```

---

## Quick start

```bash
# dari akar repo
./scripts/workspace-browser.sh start          # port 8080, bind 0.0.0.0
./scripts/workspace-browser.sh status
./scripts/workspace-browser.sh url            # cetak URL preview
./scripts/workspace-browser.sh stop
./scripts/workspace-browser.sh test           # 22 unit test
```

Atau langsung:

```bash
python3 tools/workspace-browser/server.py --port 8080 --bind 0.0.0.0 --root /home/user
```

Di sandbox, buka preview: `https://8080-<sandboxId>.e2b.app/`

---

## ⚠ Mengunduh dari dalam pratinjau Arena

Ini batasan browser, bukan bug — dan penting dipahami agar tidak mengejar masalah
yang tidak ada.

| Konteks | Halaman | Tombol ⤓ unduh / ZIP |
| :--- | :--- | :--- |
| Tab browser penuh | ✅ berfungsi | ✅ berfungsi (diuji: `raa-pockyisland.zip`) |
| iframe `sandbox="allow-scripts"` | ✅ (butuh header CORS) | ❌ **diblokir browser** |

Diuji langsung dengan Chromium + Playwright:

```
Tab langsung           → unduhan dimulai, dist.zip / raa-pockyisland.zip
iframe allow-scripts   → fetch OK, klik unduh → 0 unduhan (diblokir)
iframe + same-origin   → halaman OK, klik unduh → tetap 0 unduhan (diblokir)
```

Kesimpulan: **jangan** berusaha memperbaiki tombol unduh agar bekerja di dalam
pratinjau. Pada tingkat itu, unduhan diblokir oleh browser tanpa bisa dilewati
kecuali lewat gestur pengguna di konteks top-level. Yang dilakukan aplikasi:

1. **Deteksi konteks** — panel atas menampilkan lencana `tab langsung`,
   `iframe · fetch OK`, atau `iframe · fetch diblokir`, beserta penjelasan
   spesifik untuk konteks tersebut.
2. **Perintah `curl` siap salin** — jalur yang paling andal, karena berjalan di
   mesin Anda, bukan di browser:
   ```bash
   curl -fLOJ "http://<host>:8080/zip/raa-pockyisland"
   ```
3. **Halaman ekspor per berkas** (`⇧ ekspor`) — memuat isi berkas lewat
   `/api/base64/` dan menyediakan tombol **salin seluruh isi**, yang **selalu**
   berhasil di dalam pratinjau. Tombol "coba simpan" disediakan tetapi diberi
   keterangan jujur bahwa browser akan menolaknya.
4. **Mode relay** (`⇄ mode relay`) — memuat ulang halaman dengan parameter
   `?relay=<origin>&origin=<origin>` untuk mengatasi iframe yang origin-nya
   di-null-kan.

**Pesan "Preview Unavailable" di `sbx-*.arena.site`** berasal dari interstitial
Arena ("Previews open inside Arena"), bukan dari server ini — diuji dengan
`curl`: URL tersebut mengembalikan **HTTP 200** dan HTML aplikasi yang benar.

---

## Rute

| Rute | Fungsi |
| :--- | :--- |
| `GET /` | Halaman penjelajah (pohon folder, pencarian, tombol unduh) |
| `GET /api/tree` | JSON pohon berkas + statistik (berkas, folder, byte) |
| `GET /api/search?q=` | Pencarian substring nama berkas lintas folder |
| `GET /api/health` | Status server, versi, akar, apakah token aktif |
| `GET /view/<rel>` | Pratinjau: markdown (dirender), teks/kode, gambar, audio, PDF |
| `GET /raw/<rel>` | Berkas mentah inline (untuk `<img>`, `<audio>`, `<embed>`) |
| `GET /download/<rel>` | Unduh satu berkas (attachment) |
| `GET /zip/<rel>` | Unduh **folder** sebagai ZIP utuh |
| `GET /export/<rel>` | Halaman ekspor: salin isi / coba simpan (tahan iframe) |
| `GET /api/base64/<rel>` | Isi berkas sebagai base64 (dipakai halaman ekspor) |

Parameter `?hidden=0` menyembunyikan berkas/folder titik; `?build=1` pada `/zip`
menyertakan artefak build (`target/`, `node_modules/`).

---

## Apa yang diperbaiki dari versi awal

Versi yang Anda kirim sudah berfungsi, tetapi memiliki empat masalah nyata.
Semuanya diperbaiki dan **dikunci dengan uji**.

### 1. 🔴 ZIP folder proyek merusak repo (paling serius)

`zip_dir()` membuang **semua** entri yang diawali titik. Akibatnya ZIP dari
`raa-pockyisland/` kehilangan `.github/workflows/ci.yml`, `.gitignore`, dan semua
berkas titik lain — folder yang diunduh **tidak lagi berfungsi sebagai repo**.

```
Sebelum: 17 entri  →  .github: TIDAK ADA, .gitignore: TIDAK ADA
Sesudah: 23 entri  →  .github/workflows/ci.yml: ADA, .gitignore: ADA
```

Sekarang `.github/`, `.vscode/`, `.devcontainer/`, `.gitignore`,
`.gitattributes`, dan `.editorconfig` selalu ikut.

### 2. 🔴 `dist/` dan `build/` salah dianggap sampah

Daftar `SKIP_DIRS` lama memuat `dist`, `build`, `out`, `coverage` — padahal di
banyak proyek itu **folder hasil rilis** yang justru ingin diunduh. Sekarang
hanya artefak yang benar-benar tidak bernilai yang dilewati.

### 3. 🟡 Toolchain home menggelembungkan pohon

Hasil pemindaian awal: **2.243 berkas / 721 MB** karena `.cargo/` dan `.rustup/`
ikut terbaca. Sekarang direktori toolchain raksasa dilewati **hanya di akar**;
kalau muncul di dalam proyek (mis. `proj/.cargo/config.toml`) tetap ditampilkan.

```
Sebelum: 2243 berkas, 721 MB
Sesudah:   28 berkas, 389 KB
```

### 4. 🟡 Tidak bisa melihat isi berkas

Hanya bisa mengunduh. Sekarang ada pratinjau di browser: markdown dirender
(tabel, code fence, blockquote), kode ditampilkan monospace, gambar/audio/PDF
inline. Semua teks **di-escape** lebih dulu, jadi berkas berisi HTML mentah tidak
dapat mengeksekusi skrip.

### Tambahan

| Fitur | Keterangan |
| :--- | :--- |
| **Pencarian** | Cari nama berkas di seluruh workspace dari kotak pencarian |
| **Gerbang token** | `--token` / `RAA_BROWSE_TOKEN` — wajibkan `?token=` atau header `X-Workspace-Token` |
| **Anti traversal** | Diuji terhadap `../`, path absolut, `%2e%2e`, NUL byte, dan symlink keluar ROOT |
| **Simlink ditandai** | Ditampilkan sebagai `type: symlink` dengan penanda bila menunjuk keluar workspace |
| **Header keamanan** | `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `Cache-Control: no-store` |
| **Batas aman** | Pratinjau 2 MiB, unduhan 512 MiB, isi ZIP 1 GiB / 20.000 entri |
| **HTTP/1.1** | Keep-alive, `Content-Length` selalu benar, `HEAD` didukung di semua rute |
| **Tahan klien putus** | `BrokenPipeError` ditangani; tidak ada traceback di log |

---

## Keamanan

Server ini **mendengarkan 0.0.0.0** agar bisa dijangkau preview browser, dan
menyajikan **seluruh** `/home/user`. Itu disengaja untuk sandbox pribadi, tetapi
perlu kesadaran:

- **Tanpa token**, siapa pun yang punya URL preview bisa membaca semua berkas di
  workspace. Untuk sandbox sekali-pakai ini dapat diterima; untuk apa pun yang
  berumur panjang, nyalakan token:
  ```bash
  ./scripts/workspace-browser.sh start --token
  # atau
  RAA_BROWSE_TOKEN="$(python3 -c 'import secrets;print(secrets.token_urlsafe(24))')" \
    python3 tools/workspace-browser/server.py
  ```
- Server **tidak pernah menulis**, menghapus, atau mengeksekusi berkas.
- Tidak ada eksekusi HTML dari berkas: pratinjau selalu di-escape.
- Symlink yang menunjuk keluar `/home/user` ditolak oleh `safe()`.

**Batasan yang diakui:** server ini bukan produk Raa-PockyIsland dan tidak akan
dikirim ke pengguna. Ia alat bantu pengembangan, dan **tidak** boleh menjadi
preseden bagi arsitektur keamanan widget di charter §10.6 — widget memakai
sandbox ACL Tauri, bukan server HTTP.

---

## Uji

```bash
python3 tools/workspace-browser/test_server.py      # 26 test, < 1 detik
```

Yang dikunci oleh uji:

| Kelas uji | Regresi yang dijaga |
| :--- | :--- |
| `SafePathTests` | Traversal, path absolut, NUL byte, symlink escape |
| `ZipTests` | `.github/` & `.gitignore` wajib ikut; artefak build dikecualikan; `include_build` berfungsi |
| `TreeTests` | Urutan folder-dulu, `.github` terlihat, `node_modules` tersembunyi, statistik benar |
| `HeavyHomeTests` | `.cargo`/`.rustup` di akar disembunyikan, tapi `.cargo` di dalam proyek tetap tampil |
| `DeliverableFolderTests` | `dist/` dan `build/` adalah konten, bukan sampah |
| `MarkdownTests` | HTML di-escape, tabel & code fence dirender |
| `GeneratedJavascriptTests` | JavaScript yang disematkan wajib lolos `node --check` |
| `HumanTests` | Format byte konsisten |

**Mengapa `GeneratedJavascriptTests` ada:** halaman kita menyematkan JavaScript di
dalam string Python. Dua kali dalam pengembangan ini, salah-escape (`\n` yang
menjadi newline mentah, atau `\"` yang menjadi kutip penutup) membuat halaman
**mati total tanpa kesalahan Python sama sekali** — Python tetap compile, tetapi
browser melaporkan `Uncaught SyntaxError`. Uji ini mengekstrak blok `<script>` dan
memvalidasinya dengan `node --check`, sehingga kelas bug itu tidak bisa terulang.

---

## Batasan yang diketahui

1. **Bind `0.0.0.0`** — perlu untuk preview; lihat bagian keamanan.
2. **Tanpa streaming** — berkas dibaca utuh ke memori; batas unduhan 512 MiB.
3. **ZIP dibangun di memori** — folder sangat besar dibatasi 1 GiB / 20.000 entri.
4. **Pencarian hanya nama**, bukan isi berkas.
5. **Markdown-nya minimal** — tanpa reflow/referensi kaki; cukup untuk dokumen
   proyek ini.
6. **Tanpa HTTPS** — TLS ditangani lapisan preview, bukan server ini.
