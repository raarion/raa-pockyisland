# Bootstrap GitHub — Sepenuhnya Lewat Terminal

Dokumen ini menjelaskan **apa** yang dilakukan `scripts/bootstrap-repo.sh`,
**kenapa** begitu, dan **perintah manual** yang setara bila Anda memilih melakukannya
sendiri. Tidak ada langkah yang memerlukan membuka halaman GitHub.

---

## Ringkasan satu perintah

```bash
export GITHUB_TOKEN="$(cat ~/.gh-token)"      # atau: gh auth login
./scripts/bootstrap-repo.sh --owner <akun> --yes
```

Script bersifat **idempoten** — menjalankan ulang tidak merusak apa pun.

---

## 1. Menyiapkan token tanpa membocorkannya

Tiga cara, dari yang paling aman:

### A. Berkas permission 600 (disarankan untuk skrip)

```bash
install -m 600 /dev/stdin ~/.gh-token <<< 'ghp_xxxxxxxxxxxxxxxx'
export GITHUB_TOKEN="$(cat ~/.gh-token)"
```

Token tidak muncul di `~/.bash_history`, tidak masuk `.git/config`, dan bisa
dicabut kapan saja di <https://github.com/settings/tokens>.

### B. GitHub CLI (paling mudah)

```bash
sudo apt install gh
gh auth login            # ikuti prompt, pilih HTTPS + browser code
```

Script otomatis memakai `gh auth token`. Token disimpan di keyring sistem.

### C. `read -s` (tanpa menyimpan ke berkas)

```bash
read -rsp "Token: " GITHUB_TOKEN; echo; export GITHUB_TOKEN
```

### Scope yang dibutuhkan

| Token | Scope |
| :--- | :--- |
| Classic | `repo`, `workflow` |
| Fine-grained | Contents: RW · Administration: RW · Issues: RW · Workflows: RW · Metadata: R |

> **Jangan** memakai token dengan scope `admin:org` hanya untuk ini.

---

## 2. Apa yang dilakukan script (dan perintah manualnya)

### Langkah 0 — Preflight

Memeriksa `git`, `curl`, keberadaan token, dan target `owner/repo`.
Bila `--owner` tidak diberikan, script membaca `GET /user`.

```bash
curl -sS -H "Authorization: Bearer $GITHUB_TOKEN" https://api.github.com/user | jq -r .login
```

### Langkah 1 — Membuat repositori

```bash
curl -sS -X POST \
  -H "Authorization: Bearer $GITHUB_TOKEN" \
  -H "Accept: application/vnd.github+json" \
  https://api.github.com/user/repos \
  -d '{"name":"raa-pockyisland","private":true,"has_issues":true,"auto_init":false}'
```

Untuk organisasi, ganti `/user/repos` menjadi `/orgs/<ORG>/repos`.

### Langkah 2 — Commit awal

```bash
git init -b main
git add -A
git commit -m "chore(phase-0): bootstrap project, validation spike and docs"
```

### Langkah 3 — Push tanpa menyimpan token

```bash
git remote add origin https://github.com/<owner>/raa-pockyisland.git
git -c http.extraheader="AUTHORIZATION: Bearer $GITHUB_TOKEN" push -u origin main
```

> **Kenapa `-c http.extraheader` dan bukan URL bertoken?**
> URL `https://token@github.com/...` akan **tersimpan permanen** di `.git/config`
> sebagai plaintext. Header sekali-pakai tidak menyentuh disk.

### Langkah 4 — Branch protection

```bash
curl -sS -X PUT \
  -H "Authorization: Bearer $GITHUB_TOKEN" \
  -H "Accept: application/vnd.github+json" \
  https://api.github.com/repos/<owner>/raa-pockyisland/branches/main/protection \
  -d '{
    "required_status_checks": null,
    "enforce_admins": false,
    "required_pull_request_reviews": {"required_approving_review_count": 1},
    "allow_force_pushes": false,
    "allow_deletions": false,
    "required_linear_history": true,
    "required_conversation_resolution": true
  }'
```

**Batasan nyata:** GitHub **tidak** menyediakan branch protection untuk repositori
**privat** pada akun **Free**. Script memberi warning dan melanjutkan; semua
langkah lain tetap berjalan. Pilihan Anda: repo publik, akun Pro/Team, atau review
manual lewat disiplin tim.

### Langkah 5 — Label

```bash
curl -sS -X POST -H "Authorization: Bearer $GITHUB_TOKEN" \
  https://api.github.com/repos/<owner>/raa-pockyisland/labels \
  -d '{"name":"phase-0","color":"fef2c0","description":"Validasi teknis & bootstrap"}'
```

21 label dibuat: 12 fase, 6 area, `quality-gate`, `adr`, `good first issue`.

### Langkah 6 — Issue Fase 0 & 1

Lima issue dibuat, masing-masing dengan label dan acceptance criteria. Script
memeriksa judul yang sudah ada agar tidak membuat duplikat.

### Langkah 7 — Secrets & verifikasi

Secrets hanya diset bila `gh` tersedia dan variabelnya diberikan:

```bash
printf '%s' "$RAA_CI_TOKEN" | gh secret set RAA_CI_TOKEN --repo <owner>/<repo>
```

Verifikasi akhir membandingkan SHA lokal dengan `git ls-remote`.

---

## 3. Opsi script

| Opsi | Arti |
| :--- | :--- |
| `--owner <login\|org>` | Akun/org tujuan (default: `GITHUB_OWNER`, lalu `GET /user`) |
| `--repo <name>` | Nama repo (default `raa-pockyisland`) |
| `--private` / `--public` | Visibilitas (default `private`) |
| `--yes` | Lewati konfirmasi |
| `--dry-run` | Cetak aksi, **tanpa** panggilan jaringan maupun perubahan |
| `--skip-protection` | Jangan sentuh branch protection |

---

## 4. Setelah bootstrap — alur kerja yang dipegang

```
main            ← selalu hijau, dilindungi
 └── feat/phase-N-…   ← satu phase = satu branch = satu PR
```

```bash
git switch -c feat/phase-1-shell-foundation
# …kerja…
git add -A && git commit -m "feat(phase-1): scaffold tauri v2 + vite + ts"
git push -u origin feat/phase-1-shell-foundation
gh pr create --fill --base main
```

Konvensi commit: `feat|fix|chore|docs|refactor|test|perf(phase-N): ringkasan`.
Merge **squash-only**, branch terhapus otomatis.

---

## 5. Bila sesuatu gagal

| Gejala | Arti | Solusi |
| :--- | :--- | :--- |
| `HTTP 401 Bad credentials` | Token salah/kedaluwarsa | Buat baru; cek tidak ada spasi/newline di berkas token |
| `HTTP 403` saat membuat repo | Scope kurang, atau nama sudah dipakai | Pastikan scope `repo`; coba `--repo <nama-lain>` |
| `HTTP 404` setelah repo dibuat | Token tidak punya akses ke org | Pastikan keanggotaan & izin pembuatan repo di org |
| Branch protection gagal | Repo privat di akun Free | Diharapkan; lihat Langkah 4 |
| Push ditolak `non-fast-forward` | Remote sudah punya commit | `git pull --rebase origin main` lalu push ulang |
| Label/issue tidak muncul | Token tanpa akses issues | Classic token scope `repo` cukup; fine-grained perlu Issues RW |

---

## 6. Kebersihan yang dijaga

- Token hanya ada di memori proses; tidak pernah ditulis ke `.git/config`.
- `.gitignore` menolak `.env`, `*.pem`, `*.key`, `.gh-token`.
- Tidak ada `--no-verify`, tidak ada `--force` ke `main`.
- `--dry-run` benar-benar tidak menyentuh jaringan, sehingga aman dijalankan
  dengan token palsu untuk memeriksa alur.
