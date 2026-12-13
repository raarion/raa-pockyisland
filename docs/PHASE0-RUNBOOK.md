# Phase 0 — Execution Runbook

Panduan langkah-demi-langkah untuk menjalankan Fase 0 dari nol sampai siap masuk
Fase 1. Ditulis agar bisa diikuti orang lain tanpa bertanya.

**Waktu baca:** ~10 menit · **Waktu eksekusi:** lihat fase, bukan jam.
**Prasyarat:** Linux (Mint XFCE disarankan), sesi X11, akses `sudo` untuk paket.

---

## 1. Siapkan toolchain

```bash
# Rust (jika belum ada)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
rustup update stable

# Dependensi build Tauri v2 + WebKitGTK
sudo apt update
sudo apt install -y build-essential curl wget file pkg-config \
  libwebkit2gtk-4.1-dev libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev \
  x11-utils xdotool wmctrl
```

Verifikasi:

```bash
cargo --version && rustc --version
pkg-config --modversion webkit2gtk-4.1     # harus ≥ 4.1
echo "session=$XDG_SESSION_TYPE display=$DISPLAY"
```

> **Jika `XDG_SESSION_TYPE=wayland`:** Fase 0 ini adalah gate **X11**.
> Logout dan pilih sesi "Xfce Session" (X11) di layar login.
> Wayland adalah Fase 10, bukan Fase 0.

---

## 2. Jalankan gate otomatis

Dari root repository:

```bash
./scripts/phase0-check.sh
```

Yang terjadi:

1. `spike/` di-build (release).
2. Probe dijalankan terhadap sesi X11 Anda — **read-only**.
3. Verdict dicetak dan laporan JSON ditulis ke `reports/`.

Contoh keluaran yang diharapkan pada mesin sehat:

```
V-01  X11 connect                  PASS  display=:0 vendor=The X.Org Foundation …
V-02  Primary monitor geometry     PASS  randr: 1920x1080 at (0,0) — 1 monitor(s)
V-03  Compositor present           PASS  _NET_WM_CM_S0 owned by window 0x…
V-04  EWMH atoms advertised        PASS  10/10 required atoms advertised
V-05  Event-driven window list     PASS  PropertyNotify delivered in … us
V-06  Fullscreen detection         PASS  …
V-07  Global pointer readable      PASS  … XQueryPointer avg … us
V-08  HiDPI scale factor           PASS  Xft.dpi≈96 → scale factor 1.00
V-09  Process resource baseline    PASS  probe RSS = … MiB
VERDICT: PASS — cleared for Phase 1
```

Mode lain:

```bash
./scripts/phase0-check.sh --headless   # uji di Xvfb (tanpa sesi grafis)
./scripts/phase0-check.sh --e2e        # self-test probe + fixture EWMH
```

### Arti verdict

| Verdict | Arti | Tindakan |
| :--- | :--- | :--- |
| `PASS` | Semua check wajib lolos | Lanjut ke bagian 4 |
| `PASS WITH WARNINGS` | Lolos, ada kondisi yang perlu dicatat | Catat di ADR-0001, lalu lanjut |
| `BLOCKED` | Ada check wajib FAIL | **Jangan** lanjut. Selesaikan dulu. |

### Jika V-03 WARN (compositor tidak terdeteksi)

```bash
xfconf-query -c xfwm4 -p /general/use_compositing           # baca
xfconf-query -c xfwm4 -p /general/use_compositing -s true   # aktifkan
```

Jika tetap mati, ini **bukan** kegagalan gate: ini instruksi bahwa mode solid
fallback (D-08) wajib ada di produk. Catat di ADR-0001.

### Jika V-05 FAIL (event-driven tidak berfungsi)

Ini serius: D-09 (event-driven, polling hanya fallback) jadi tidak bisa
dipenuhi. Hentikan Fase 0 dan tinjau ulang keputusan bersama Penanggung Jawab
Proyek sebelum Fase 1.

---

## 3. Uji manual yang tidak bisa diotomatisasi

Buat jendela Tauri transparan kecil untuk menguji perilaku nyata. Langkah
singkat (detail lengkap ada di `docs/PHASE0-CHECKLIST.md` bagian C):

```bash
# Kerangka uji cepat (dibuang setelah Fase 0 — bukan bagian produk)
npm create tauri-app@latest phase0-window-test -- --template vanilla-ts
# …lalu set di tauri.conf.json:
#   "transparent": true, "decorations": false, "alwaysOnTop": true
#   "width": 400, "height": 80
# …dan di Rust: window.set_ignore_cursor_events(true)
```

Yang harus dibuktikan:

1. **C-1** Klik menembus jendela transparan ke desktop di bawahnya.
2. **C-2** Wallpaper terlihat di belakang jendela (bukan kotak hitam).
3. **C-3** Dengan compositor dimatikan, aplikasi tetap berjalan & bisa dipakai.
4. **C-4** Jendela menempel tepat di tengah bawah monitor primer.
5. **C-5** Deteksi fullscreen memberi sinyal yang bisa dipakai untuk auto-hide.
6. **C-6** Polling kursor 150–250 ms tidak membebani CPU.

> Catat angka & hasilnya. **Jangan** menyerahkan Fase 0 tanpa C-1..C-4 teruji —
> keempatnya adalah dasar Fase 6 (auto-hide Dock).

---

## 4. Isi ADR-0001

```bash
cp docs/adr/ADR-0001-phase0-findings.md docs/adr/ADR-0001-phase0-findings.md.bak
$EDITOR docs/adr/ADR-0001-phase0-findings.md
```

Isi bagian *Hasil Terukur*, *Warning & Mitigasi*, dan tanda tangani di bagian
akhir. ADR yang masih template = Fase 0 belum selesai.

---

## 5. Bootstrap GitHub (lewat terminal)

### 5.1 Siapkan token sekali saja

Cara aman — token tidak masuk shell history:

```bash
install -m 600 /dev/stdin ~/.gh-token <<< 'ghp_xxxxxxxxxxxxxxxx'
export GITHUB_TOKEN="$(cat ~/.gh-token)"
```

Atau, lebih mudah dan tetap aman:

```bash
sudo apt install gh
gh auth login           # sekali, interaktif, token disimpan di keyring
# script akan otomatis memakai `gh auth token`
```

Scope yang dibutuhkan: **`repo`** dan **`workflow`** (classic).

### 5.2 Dry-run dulu (wajib)

```bash
./scripts/bootstrap-repo.sh --owner <akun-anda> --dry-run --yes
```

Dry-run **tidak** melakukan panggilan jaringan dan **tidak** mengubah apa pun.
Periksa daftar aksi yang akan dilakukan.

### 5.3 Jalankan sungguhan

```bash
./scripts/bootstrap-repo.sh --owner <akun-anda> --yes
```

Yang dilakukan script, berurutan:

| Langkah | Aksi |
| :--- | :--- |
| 0 | Preflight: `git`, `curl`, token, target |
| 1 | Buat repo (private default) via REST API — atau pakai yang sudah ada |
| 2 | `git init -b main`, set identitas bila kosong, commit awal |
| 3 | Tambah remote, `git push` memakai header token sekali-pakai |
| 4 | Branch protection + kebijakan merge squash-only |
| 5 | 21 label fase & area |
| 6 | 5 issue Fase 0 & Fase 1 |
| 7 | Secrets (opsional) + verifikasi SHA lokal vs remote |

Idempoten — aman dijalankan ulang.

### 5.4 Catatan jujur tentang batasan GitHub

- **Branch protection pada repo private milik akun Free tidak tersedia.**
  Script akan memberi warning dan melanjutkan. Ini batasan GitHub, bukan bug.
  Workaround: repo publik, atau akun Pro/Team, atau andalkan review manual.
- **Required status checks** tidak bisa dipasang sebelum CI pernah berjalan
  (GitHub menolak check yang belum dikenal). Script sengaja tidak memasangnya;
  pasang setelah PR pertama lewat:
  *Settings → Branches → Edit → Require status checks*.

---

## 6. Verifikasi akhir Fase 0

```bash
# 1. Gate lulus
./scripts/phase0-check.sh --e2e

# 2. Repo bersih
git status

# 3. Remote sinkron
git rev-parse --short HEAD
git ls-remote origin refs/heads/main | cut -c1-7

# 4. CI hijau (buka URL yang dicetak script)
```

Checklist selesai jika seluruh item 🔴 di
[`PHASE0-CHECKLIST.md`](PHASE0-CHECKLIST.md) sudah ditandai.

---

## 7. Masuk Fase 1

```bash
git switch -c feat/phase-1-shell-foundation

# Kerjakan scaffold sesuai charter §10.3:
#   src-tauri/  src/  capabilities/  .github/workflows/ci.yml

git add -A
git commit -m "feat(phase-1): scaffold tauri v2 + vite + typescript"
git push -u origin feat/phase-1-shell-foundation
gh pr create --fill --base main
```

Fase 1 baru dimulai setelah:

1. Gate Fase 0 lulus,
2. ADR-0001 ditandatangani,
3. Repo `main` hijau.

---

## 8. Troubleshooting

| Gejala | Sebab | Solusi |
| :--- | :--- | :--- |
| `DISPLAY tidak diset` | Bukan sesi grafis / via SSH | Jalankan di terminal desktop, atau `--headless` |
| `probe: command not found` | Build gagal | `cargo build --release --manifest-path spike/Cargo.toml` dan baca error |
| V-07 avg > 5000 µs | X11 via SSH/tunnel | Ukur ulang di sesi lokal — latensi jaringan bukan masalah nyata |
| `Bad credentials` | Token salah/kedaluwarsa | Buat token baru, scope `repo` + `workflow` |
| Push ditolak 403 | Scope token kurang | Pastikan scope `repo`; untuk org, cek izin pembuatan repo |
| Label/issue tidak muncul | Token tanpa akses issues | Classic token dengan scope `repo` sudah cukup; fine-grained perlu *Issues: Read and write* |
| `xvfb-run` tidak ada | Xvfb belum dipasang | `sudo apt install xvfb` |

---

## 9. Prinsip yang dipegang di Fase 0

1. **Baca saja.** Probe tidak mengubah desktop, tidak menulis config pengguna.
2. **Gagal cepat.** Lebih baik tahu hari ini daripada setelah Fase 6.
3. **Bukti, bukan klaim.** Setiap verdict disertai angka yang bisa diperiksa ulang.
4. **Tidak ada rahasia di repo.** Token hanya di memori proses, tidak pernah ke `.git/config`.
5. **Tidak ada scope creep.** Fase 0 tidak menambah fitur (D-12).
