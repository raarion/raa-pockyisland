# COMMANDS — Dari Nol sampai Siap Fase 1

Satu halaman perintah untuk menyalin-tempel. Urutannya sudah benar; jangan
melompati langkah verifikasi.

**Isi:** (0) prasyarat · (A) jalankan gate Fase 0 · (B) bootstrap GitHub ·
(C) verifikasi · (D) siapkan Fase 1 · (E) varian manual tanpa script.

---

## 0. Prasyarat (sekali saja)

```bash
# --- Rust ---
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"
rustup component add rustfmt clippy
rustc --version && cargo --version

# --- Dependensi build Tauri v2 + X11 ---
sudo apt update
sudo apt install -y build-essential curl wget file pkg-config \
  libwebkit2gtk-4.1-dev libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev \
  x11-utils xdotool wmctrl xvfb

# --- GitHub CLI (opsional, sangat membantu) ---
sudo apt install -y gh

# --- Pastikan sesi X11 ---
echo "session=$XDG_SESSION_TYPE display=$DISPLAY"     # harapan: x11
```

---

## A. Gate Fase 0

```bash
cd raa-pockyisland

# 1. Uji bahwa probe-nya sendiri benar (tidak butuh sesi grafis)
./scripts/phase0-check.sh --e2e

# 2. Uji sesi nyata Anda — INI gate yang sebenarnya
./scripts/phase0-check.sh
```

Hasil yang harus Anda lihat:

```
VERDICT: PASS — cleared for Phase 1
```

atau `PASS WITH WARNINGS` (lanjut, tapi catat warning-nya).

Jika `BLOCKED` → **berhenti**. Jangan lanjut ke B sebelum masalahnya jelas.

```bash
# Laporan tersimpan di sini:
ls -1 reports/
```

---

## B. Bootstrap GitHub (tanpa membuka browser)

### B.1 Token — pilih satu

```bash
# Opsi 1: gh (paling mudah, token masuk keyring)
gh auth login

# Opsi 2: token manual, tidak masuk shell history
install -m 600 /dev/stdin ~/.gh-token <<< '[REDACTED:github_token]'
export GITHUB_TOKEN="$(cat ~/.gh-token)"
```

Scope classic yang dibutuhkan: **`repo`** dan **`workflow`**.

### B.2 Dry-run (wajib — tidak menyentuh jaringan)

```bash
export GITHUB_OWNER="$(gh api user --jq .login 2>/dev/null || echo '<akun-anda>')"

./scripts/bootstrap-repo.sh --owner "$GITHUB_OWNER" --dry-run --yes
```

Periksa daftar aksinya. Tidak ada yang berubah di GitHub.

### B.3 Jalankan sungguhan

```bash
./scripts/bootstrap-repo.sh --owner "$GITHUB_OWNER" --yes
```

Yang terjadi berurutan:

| # | Aksi |
|---|---|
| 1 | Repo `raa-pockyisland` dibuat (private) |
| 2 | `git init -b main` + commit awal |
| 3 | `git push -u origin main` (token via header sekali-pakai) |
| 4 | Branch protection + kebijakan squash-only |
| 5 | 21 label fase & area |
| 6 | 5 issue Fase 0 & Fase 1 |
| 7 | Verifikasi SHA lokal vs remote |

---

## C. Verifikasi

```bash
# Lokal bersih
git status --short

# Remote sinkron
echo "lokal : $(git rev-parse --short HEAD)"
echo "remote: $(git ls-remote origin refs/heads/main | cut -c1-7)"

# CI
gh run list --limit 3
gh run watch        # tunggu sampai hijau
```

Buka checklist dan tandai progres:

```bash
$EDITOR docs/PHASE0-CHECKLIST.md      # tandai [x] pada item yang sudah lulus
$EDITOR docs/adr/ADR-0001-phase0-findings.md   # isi hasil nyata + tanda tangan
```

Commit dokumentasi hasil:

```bash
git add docs/ reports/
git commit -m "docs(phase-0): catat hasil validasi dan tanda tangan ADR-0001"
git push
```

---

## D. Fase 1 — fondasi shell

Scaffold sudah ada di branch. Yang perlu Anda jalankan di **mesin target**
(Mint XFCE nyata) untuk menuntaskan Fase 1:

```bash
git switch -c feat/phase-1-shell-foundation   # jika belum
npm install          # sekali saja
npm run build        # TypeScript strict + Vite → dist/
python3 scripts/gen-icons.py  # sekali saja — hasilkan ikon tray (ter-embed saat kompilasi)
cargo run            # jalankan shell (tray PoKo muncul, island & dock tampil)

# Uji manual wajib (docs/PHASE1-CHECKLIST.md §H):
# M-1  aplikasi jalan + jendela di posisi benar + tray berfungsi
# M-2  Super+Space membuka Panel
# M-3  config rusak → default aman + .broken + Diagnostics menjelaskan

# Gate lokal (yang sama dengan CI):
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
bash -n scripts/*.sh scripts/lib/*.sh
```

Commit dan PR:

```bash
git add -A
git commit -m "feat(phase-1): scaffold tauri v2 + vite + typescript"
git push -u origin feat/phase-1-shell-foundation
gh pr create --fill --base main
gh pr merge --squash --delete-branch
```

Setelah PR ini di-merge, Fase 1 tuntas di mesin target. Lanjut ke
**Fase 2′ — Widget Engine + Konten Bawaan** sesuai roadmap v1.4
(`Raa-PockyIsland.md` §11; keputusan D-19,
`docs/adr/ADR-0005-roadmap-consolidation.md`).

## D2. Fase 2′ — Widget Engine + Konten Bawaan

```bash
git switch -c feat/phase-2-widget-engine
npm install
npm run build                      # TS strict + Vite
python3 scripts/gen-icons.py       # ikon tray (build-time, tidak di-commit)
python3 scripts/check_widgets.py  # widget & tema bawaan harus lolos

# Gate lokal (yang sama dengan CI):
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
bash -n scripts/*.sh scripts/lib/*.sh
python3 scripts/check_widgets.py

# Jalankan + uji manual widget (lihat docs/PHASE2-CHECKLIST.md §G, N-1..N-5):
cargo run
#   - 5 widget bawaan tampil otomatis (auto-slot, tertulis ke config.json)
#   - edit widgets/<id>/style.css  → tampilan berubah tanpa restart
#   - drop folder widget baru      → langsung muncul
#   - tray PoKo → "Muat ulang widget" → rescan penuh
#   - log: ~/.local/share/io.github.raa.pockyisland/logs/raa-pockyisland.log*
```

Panduan menulis widget sendiri: `docs/WIDGETS.md`; tema: `docs/THEMES.md`.
Setelah PR ini di-merge dan N-1..N-5 lulus di mesin target, lanjut ke
**Fase 3′ — PoKo Island + Quick Toggles + Kerangka Panel** sesuai
roadmap v1.4 (`Raa-PockyIsland.md` §11).

## D-lama. Siap untuk Fase 1 (arsip)

Prasyarat masuk Fase 1 **semua** harus terpenuhi:

- [ ] `./scripts/phase0-check.sh` berakhir `PASS` / `PASS WITH WARNINGS`
- [ ] Tidak ada check wajib yang `FAIL`
- [ ] ADR-0001 terisi data nyata dan ditandatangani
- [ ] Uji manual C-1…C-4 (click-through, transparansi, mode solid, penempatan) teruji
- [ ] `main` hijau di CI

Lalu:

```bash
git switch -c feat/phase-1-shell-foundation
git push -u origin feat/phase-1-shell-foundation
```

Kerjakan scaffold sesuai charter §10.3 (`src-tauri/`, `src/`, `capabilities/`),
lalu:

```bash
git add -A
git commit -m "feat(phase-1): scaffold tauri v2 + vite + typescript"
git push
gh pr create --fill --base main
gh pr merge --squash --delete-branch
```

---

## E. Varian manual (tanpa script, murni API)

Gunakan bila Anda ingin melihat setiap panggilan. Ganti `OWNER` dan `TOKEN`.

```bash
OWNER="akun-anda"
TOKEN="$(cat ~/.gh-token)"

# 1. Buat repo
curl -sS -X POST \
  -H "Authorization: Bearer $TOKEN" \
  -H "Accept: application/vnd.github+json" \
  https://api.github.com/user/repos \
  -d '{"name":"raa-pockyisland","private":true,"has_issues":true,"auto_init":false}'

# 2. Commit & push (token tidak tersimpan di .git/config)
git init -b main
git add -A
git commit -m "chore(phase-0): bootstrap project, validation spike and docs"
git remote add origin "https://github.com/$OWNER/raa-pockyisland.git"
git -c http.extraheader="AUTHORIZATION: Bearer $TOKEN" push -u origin main

# 3. Branch protection (catatan: butuh repo publik / akun Pro)
curl -sS -X PUT \
  -H "Authorization: Bearer $TOKEN" \
  -H "Accept: application/vnd.github+json" \
  "https://api.github.com/repos/$OWNER/raa-pockyisland/branches/main/protection" \
  -d '{"required_status_checks":null,"enforce_admins":false,
       "required_pull_request_reviews":{"required_approving_review_count":1},
       "allow_force_pushes":false,"allow_deletions":false,
       "required_linear_history":true,"required_conversation_resolution":true}'

# 4. Label contoh
curl -sS -X POST -H "Authorization: Bearer $TOKEN" \
  -H "Accept: application/vnd.github+json" \
  https://api.github.com/repos/$OWNER/raa-pockyisland/labels \
  -d '{"name":"phase-0","color":"fef2c0","description":"Validasi teknis & bootstrap"}'

# 5. Issue contoh
curl -sS -X POST -H "Authorization: Bearer $TOKEN" \
  -H "Accept: application/vnd.github+json" \
  https://api.github.com/repos/$OWNER/raa-pockyisland/issues \
  -d '{"title":"[Fase 0] Jalankan probe validasi di mesin target",
       "body":"Lihat docs/PHASE0-CHECKLIST.md","labels":["phase-0","quality-gate"]}'
```

---

## F. Bila ada yang gagal

| Gejala | Solusi |
| :--- | :--- |
| `DISPLAY tidak diset` | Jalankan di terminal desktop, atau pakai `--headless` |
| `xvfb-run tidak ada` | `sudo apt install xvfb` |
| `cargo fmt: no such command` | `rustup component add rustfmt clippy` |
| `HTTP 401 Bad credentials` | Token salah/kedaluwarsa — buat ulang |
| Branch protection gagal | Repo privat di akun Free tidak mendukung; lanjutkan, ini diharapkan |
| Push ditolak non-fast-forward | `git pull --rebase origin main` lalu push ulang |
| CI merah di `cargo fmt` | `cd spike && cargo fmt --all && git commit -am "style: fmt" |

---

## G. Mengambil berkas dari sandbox (via curl)

Penjelajah workspace berbasis browser sudah **dihapus** (ADR-0002) agar repo tetap
ramping. Unduhan dilakukan dari terminal Anda — tidak terpengaruh pemblokiran iframe.

```bash
# ZIP seluruh proyek (termasuk .github/ dan .gitignore)
curl -fLOJ "https://<preview-host>/zip/raa-pockyisland"

# satu berkas, mis. laporan probe
curl -fLOJ "https://<preview-host>/download/reports/phase0-report-....json"
```

`<preview-host>` adalah host preview sandbox yang sedang aktif
(bentuknya `https://<port>-<sandboxId>.e2b.app`).

---

## H. Aturan bersih yang dipegang

1. Tidak ada `--force` ke `main`.
2. Tidak ada `--no-verify`.
3. Token tidak pernah ditulis ke `.git/config`, `.env`, atau berkas repo.
4. Satu fase = satu branch = satu PR (squash merge).
5. `main` selalu hijau; jika merah, perbaiki dulu sebelum lanjut.
