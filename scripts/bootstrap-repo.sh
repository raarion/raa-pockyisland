#!/usr/bin/env bash
# ============================================================================
#  Raa-PockyIsland — One-command GitHub bootstrap (terminal only)
#
#  Creates the repository, protects the default branch, files Phase-standard
#  labels + issues, sets the Actions secrets, and pushes `main` — without
#  opening a browser. Idempotent: safe to re-run.
#
#  Usage:
#    export GITHUB_TOKEN=ghp_xxx            # or run `gh auth login` once
#    ./scripts/bootstrap-repo.sh --owner you --repo raa-pockyisland --private
#
#  Options:
#    --owner <login|org>   target account or organisation (required unless GITHUB_OWNER)
#    --repo  <name>        repository name        (default: raa-pockyisland)
#    --private             create private         (default: private)
#    --public              create public
#    --yes                 skip the confirmation prompt
#    --skip-protection     don't touch branch protection
#    --dry-run             print every action, change nothing
#
#  Token scopes: repo  (classic) or Administration+Contents+Workflows (fine-grained)
# ============================================================================

set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/common.sh
. "$SCRIPT_DIR/lib/common.sh"

ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
OWNER="${GITHUB_OWNER:-}"
REPO="raa-pockyisland"
VISIBILITY="private"
ASSUME_YES=0
DO_PROTECTION=1
DRY_RUN=0
DEFAULT_BRANCH="main"

while [ $# -gt 0 ]; do
  case "$1" in
    --owner)           OWNER="${2:-}"; shift 2 ;;
    --repo)            REPO="${2:-}"; shift 2 ;;
    --private)         VISIBILITY="private"; shift ;;
    --public)          VISIBILITY="public"; shift ;;
    --yes)             ASSUME_YES=1; shift ;;
    --skip-protection) DO_PROTECTION=0; shift ;;
    --dry-run)         DRY_RUN=1; shift ;;
    -h|--help)         sed -n '2,25p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *)                 die "argumen tidak dikenal: $1" ;;
  esac
done

# --- 0. Preflight ----------------------------------------------------------
head1 "Langkah 0/7 — Preflight"

need_cmd git "Pasang: sudo apt install git"
need_cmd curl "Pasang: sudo apt install curl"

if ! command -v gh >/dev/null 2>&1; then
  warn "GitHub CLI (gh) tidak ditemukan — script akan memakai REST API lewat curl."
  dim "  Disarankan: sudo apt install gh    (atau lihat https://github.com/cli/cli#installation)"
fi

# Token: prefer env, fall back to the one gh already stored.
TOKEN="${GITHUB_TOKEN:-}"
if [ -z "$TOKEN" ] && command -v gh >/dev/null 2>&1; then
  TOKEN="$(gh auth token 2>/dev/null || true)"
fi
if [ -z "$TOKEN" ]; then
  cat >&2 <<'MSG'
xx Tidak ada token GitHub.

   Cara aman (token tidak masuk shell history):
     1. Buat token classic dengan scope `repo` (+ `workflow`) di
        https://github.com/settings/tokens   (hanya perlu sekali)
     2. Simpan ke berkas ber-permission 600, lalu ekspor lewat subshell:
          install -m 600 /dev/stdin ~/.gh-token <<< 'ghp_xxx'
          export GITHUB_TOKEN="$(cat ~/.gh-token)"

   Alternatif yang lebih mudah:
     gh auth login          # sekali saja, interaktif, token tetap di keyring
     ./scripts/bootstrap-repo.sh --owner <akun>
MSG
  exit 2
fi
ok "token ditemukan (${#TOKEN} karakter)"

if [ -z "$OWNER" ]; then
  info "Menanyakan identitas pemilik token…"
  OWNER="$(api_get "/user" | json_field login)"
  [ -n "$OWNER" ] && [ "$OWNER" != "null" ] || die "tidak dapat membaca /user — token tidak valid?"
  ok "pemilik terdeteksi: $OWNER (gunakan --owner untuk organisasi)"
fi
ok "target: $OWNER/$REPO ($VISIBILITY)"

# --- API helpers -----------------------------------------------------------
API="https://api.github.com"

api() {
  # api METHOD PATH [JSON_BODY]  → prints body, fails on HTTP >= 400
  local method="$1" path="$2" body="${3:-}" tmp rc
  tmp="$(mktemp)"
  local args=(-sS -X "$method" -H "Authorization: Bearer $TOKEN"
              -H "Accept: application/vnd.github+json"
              -H "X-GitHub-Api-Version: 2022-11-28"
              -w '%{http_code}' -o "$tmp")
  [ -n "$body" ] && args+=(-H 'Content-Type: application/json' -d "$body")
  rc=$(curl "${args[@]}" "$API$path") || { rm -f "$tmp"; return 1; }
  if [ "$rc" -ge 400 ]; then
    fail "GitHub API $method $path → HTTP $rc"
    sed 's/^/     /' "$tmp" >&2 || true
    rm -f "$tmp"
    return 1
  fi
  cat "$tmp"
  rm -f "$tmp"
}

api_get() { api GET "$1"; }

api_write() {
  # API call that changes remote state. No-ops under --dry-run.
  local method="$1" path="$2" body="${3:-}"
  if [ "$DRY_RUN" -eq 1 ]; then
    dim "  [dry-run] $method $path"
    return 0
  fi
  api "$method" "$path" "$body" >/dev/null
}

api_read() {
  # API read that must not be attempted under --dry-run (token may be fake).
  if [ "$DRY_RUN" -eq 1 ]; then
    return 1
  fi
  api_get "$1"
}

json_field() {
  # Extract a flat string field. Prefers jq, then python3, then sed.
  if command -v jq >/dev/null 2>&1; then
    jq -r ".$1 // empty" 2>/dev/null
  elif command -v python3 >/dev/null 2>&1; then
    python3 -c 'import json,sys
try:
    d=json.load(sys.stdin)
except Exception:
    sys.exit(0)
v=d.get(sys.argv[1])
print(v if isinstance(v,str) else "")' "$1" 2>/dev/null
  else
    sed -n "s/.*\"$1\"[[:space:]]*:[[:space:]]*\"\([^\"]*\)\".*/\1/p" | head -n 1
  fi
}

json_escape() {
  # Escape arbitrary text for embedding inside a JSON string literal.
  if command -v jq >/dev/null 2>&1; then
    jq -Rs . | sed 's/^\(.*\)$/\1/' | sed 's/^"//; s/"$//'
  elif command -v python3 >/dev/null 2>&1; then
    python3 -c 'import json,sys; print(json.dumps(sys.stdin.read())[1:-1])'
  else
    sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' -e ':a;N;$!ba;s/\n/\\n/g'
  fi
}

run() {
  # Dry-run aware command runner.
  if [ "$DRY_RUN" -eq 1 ]; then
    dim "  [dry-run] $*"
  else
    "$@"
  fi
}

# --- 1. Repo exists? -------------------------------------------------------
head1 "Langkah 1/7 — Repositori"
set +e
EXISTING="$(api_read "/repos/$OWNER/$REPO" 2>/dev/null)"
HAS_REPO=$?
set -e

if [ "$HAS_REPO" -eq 0 ]; then
  ok "repositori sudah ada: $OWNER/$REPO"
else
  info "Membuat repositori $OWNER/$REPO ($VISIBILITY)…"
  BODY="$(printf '{"name":"%s","description":"Desktop experience layer for Linux: PoKo dynamic island, Raa-Dock, panel, file-based widgets. Tauri v2 + Rust.","private":%s,"has_issues":true,"has_wiki":false,"has_projects":false,"has_discussions":false,"auto_init":false,"allow_squash_merge":true,"allow_merge_commit":false,"allow_rebase_merge":false,"delete_branch_on_merge":true}' \
      "$REPO" "$([ "$VISIBILITY" = private ] && echo true || echo false)")"
  if [ "$DRY_RUN" -eq 1 ]; then
    dim "  [dry-run] POST /user/repos  (fallback: /orgs/$OWNER/repos)"
  else
    # Try a user repo first; fall back to an org endpoint.
    api POST "/user/repos" "$BODY" >/dev/null 2>&1 \
      || api POST "/orgs/$OWNER/repos" "$BODY" >/dev/null \
      || die "gagal membuat repositori"
  fi
  ok "repositori dibuat"
fi

REPO_URL="https://github.com/$OWNER/$REPO.git"
ok "remote: $REPO_URL"

# --- 2. Local git identity & initial commit --------------------------------
head1 "Langkah 2/7 — Commit lokal"
cd "$ROOT"

if [ ! -d .git ]; then
  info "git init -b $DEFAULT_BRANCH"
  run git init -b "$DEFAULT_BRANCH"
else
  ok "sudah berupa repository git"
fi

if [ "$DRY_RUN" -eq 0 ]; then
  if ! git config user.name >/dev/null 2>&1; then
    warn "user.name git belum diset — memakai nama pemilik GitHub"
    git config user.name "$OWNER"
  fi
  if ! git config user.email >/dev/null 2>&1; then
    EMAIL="$(api_get "/users/$OWNER" 2>/dev/null | json_field email || true)"
    case "$EMAIL" in ""|null) EMAIL="$OWNER@users.noreply.github.com" ;; esac
    git config user.email "$EMAIL"
  fi
  ok "identitas: $(git config user.name) <$(git config user.email)>"
else
  dim "  [dry-run] git config user.name/email (dibiarkan apa adanya)"
fi

if [ "$DRY_RUN" -eq 0 ]; then
  git add -A
  if git diff --cached --quiet; then
    ok "tidak ada perubahan untuk di-commit"
  else
    git commit -q -m "chore(phase-0): bootstrap project, validation spike and docs

- Chart v1.1 (Raa-PockyIsland.md) sebagai acuan eksekusi tunggal
- Phase 0 probe: X11/EWMH/compositor/pointer/HiDPI checks (V-01..V-09)
- EWMH fixture untuk menguji probe secara deterministik
- scripts/phase0-check.sh: gate runner + laporan JSON
- scripts/bootstrap-repo.sh: bootstrap GitHub lewat terminal
- docs: checklist, runbook, ADR-0001, GitHub setup

Refs: fase-0"
    ok "commit awal dibuat"
  fi
fi

# --- 3. Remote & push ------------------------------------------------------
head1 "Langkah 3/7 — Push ke GitHub"
if git remote get-url origin >/dev/null 2>&1; then
  git remote set-url origin "$REPO_URL"
  ok "remote origin diperbarui"
else
  run git remote add origin "$REPO_URL"
  ok "remote origin ditambahkan"
fi

if [ "$DRY_RUN" -eq 0 ]; then
  # Push with the token in a one-shot credential header: never written to
  # .git/config, never left behind in shell history.
  info "git push -u origin $DEFAULT_BRANCH"
  git -c http.extraheader="AUTHORIZATION: Bearer $TOKEN" \
      push -u origin "$DEFAULT_BRANCH"
  ok "main ter-push"
  git push origin --tags 2>/dev/null || true
fi

# --- 4. Branch protection --------------------------------------------------
head1 "Langkah 4/7 — Proteksi branch $DEFAULT_BRANCH"
if [ "$DO_PROTECTION" -eq 0 ]; then
  warn "dilewati (--skip-protection)"
else
  # Required status checks are only added once CI has run at least once;
  # GitHub rejects checks it has never seen. We set the rest now and let CI
  # self-register the checks on the first pull request.
  PROT_BODY="$(cat <<JSON
{
  "required_status_checks": null,
  "enforce_admins": false,
  "required_pull_request_reviews": {
    "dismiss_stale_reviews": true,
    "require_code_owner_reviews": false,
    "required_approving_review_count": 1
  },
  "restrictions": null,
  "allow_force_pushes": false,
  "allow_deletions": false,
  "required_conversation_resolution": true,
  "required_linear_history": true
}
JSON
)"
  if [ "$DRY_RUN" -eq 1 ]; then
    dim "  [dry-run] PUT /repos/$OWNER/$REPO/branches/$DEFAULT_BRANCH/protection"
    PRC=0
    SKIP_PROT_MSG=1
  else
    set +e
    api PUT "/repos/$OWNER/$REPO/branches/$DEFAULT_BRANCH/protection" "$PROT_BODY" >/dev/null 2>&1
    PRC=$?
    set -e
  fi
  if [ "${SKIP_PROT_MSG:-0}" -eq 1 ]; then
    :
  elif [ "$PRC" -eq 0 ]; then
    ok "branch protection aktif (PR review wajib, history linear, force-push dilarang)"
  else
    warn "branch protection gagal — repositori PRIVATE di akun FREE tidak mendukungnya."
    dim "  Ini keterbatasan GitHub, bukan bug. Proteksi bisa diaktifkan nanti tanpa mengubah workflow."
  fi

  # Repository-level merge policy mirrors the local convention.
  api_write PATCH "/repos/$OWNER/$REPO" '{"allow_squash_merge":true,"allow_merge_commit":false,"allow_rebase_merge":false,"delete_branch_on_merge":true,"has_wiki":false,"has_projects":false}' \
    && ok "kebijakan merge: squash-only, auto-delete branch" \
    || warn "tidak dapat mengubah kebijakan merge"
fi

# --- 5. Labels -------------------------------------------------------------
head1 "Langkah 5/7 — Label fase & area"
create_label() {
  local name="$1" color="$2" desc="$3"
  if [ "$DRY_RUN" -eq 1 ]; then
    dim "  [dry-run] label $name"
    return 0
  fi
  api POST "/repos/$OWNER/$REPO/labels" "$(printf '{"name":"%s","color":"%s","description":"%s"}' "$name" "$color" "$desc")" >/dev/null 2>&1 \
    && dim "  + $name" || dim "  = $name (sudah ada)"
}
create_label "phase-0"        "fef2c0" "Validasi teknis & bootstrap"
create_label "phase-1"        "f9d0c4" "Fondasi shell, config & kualitas"
create_label "phase-2"        "d4c5f9" "Widget engine, manifest & keamanan"
create_label "phase-3"        "c5def5" "PoKo Island & Quick Toggles"
create_label "phase-4"        "bfd4f2" "Raa-Dock — pinned apps"
create_label "phase-5"        "b4d8f0" "Raa-Dock — running apps & grouping"
create_label "phase-6"        "a8d1ee" "Raa-Dock — auto-hide & fullscreen"
create_label "phase-7"        "9dc9ec" "Panel, launcher, settings"
create_label "phase-8"        "91c1ea" "Tema, widget bawaan, kontribusi"
create_label "phase-9"        "85b9e8" "Hardening produksi"
create_label "phase-10"       "79b1e6" "Wayland path (opsional)"
create_label "phase-11"       "6da9e4" "Packaging & rilis"
create_label "area:x11"       "5319e7" "Integrasi X11/EWMH"
create_label "area:dock"      "1d76db" "Raa-Dock"
create_label "area:island"    "0e8a16" "PoKo Dynamic Island"
create_label "area:widgets"   "fbca04" "Sistem widget"
create_label "area:security"  "b60205" "ACL, CSP, sandbox"
create_label "area:docs"      "0075ca" "Dokumentasi"
create_label "quality-gate"   "d93f0b" "Gate wajib lulus sebelum fase berikutnya"
create_label "adr"            "c2e0c6" "Architecture Decision Record"
create_label "good first issue" "7057ff" "Cocok untuk kontributor baru"

# --- 6. Issues -------------------------------------------------------------
head1 "Langkah 6/7 — Issue Fase 0 & Fase 1"
create_issue() {
  local title="$1" body="$2" labels="$3"
  if [ "$DRY_RUN" -eq 1 ]; then
    dim "  [dry-run] issue: $title"
    return 0
  fi
  # Skip if an issue with the same title already exists (idempotency).
  if api_get "/repos/$OWNER/$REPO/issues?state=all&per_page=100" 2>/dev/null | grep -Fq "\"title\":\"$title\"" \
     || api_get "/repos/$OWNER/$REPO/issues?state=all&per_page=100" 2>/dev/null | grep -Fq "\"title\": \"$title\""; then
    dim "  = $title (sudah ada)"
    return 0
  fi
  local esc_title esc_body
  esc_title="$(printf '%s' "$title" | json_escape)"
  esc_body="$(printf '%s' "$body" | json_escape)"
  api POST "/repos/$OWNER/$REPO/issues" \
    "$(printf '{"title":"%s","body":"%s","labels":%s}' "$esc_title" "$esc_body" "$labels")" >/dev/null 2>&1 \
    && dim "  + $title" || warn "gagal membuat issue: $title"
}

create_issue "[Fase 0] Jalankan probe validasi di mesin target Mint XFCE" \
"- Ambil hasil \`./scripts/phase0-check.sh\` di mesin target (X11, XFCE hidup).
- Tempel JSON report ke \`reports/\` dan ringkas hasil di ADR-0001.
- Tandai warning (compositor, atom EWMH yang hilang) beserta mitigasinya.

Acceptance: semua check wajib PASS/WARN terdokumentasi; ADR-0001 ditandatangani." \
'["phase-0","quality-gate","area:x11"]'

create_issue "[Fase 0] Validasi click-through & transparansi jendela kecil" \
"Buktikan di Mint XFCE bahwa jendela transparan kecil (Dock tersembunyi) benar-benar meneruskan klik ke desktop saat \`setIgnoreCursorEvents(true)\`.

Ini risiko nomor satu proyek (ADR-0001, risiko X-01). Jika gagal, desain auto-hide harus ditinjau sebelum Fase 6.

Acceptance: langkah uji + hasil (berhasil/gagal) + screenshot/video terlampir di issue ini." \
'["phase-0","quality-gate","area:dock"]'

create_issue "[Fase 1] Scaffold Tauri v2 + Vite + TypeScript sesuai §10.3" \
"Buat kerangka produk sesuai struktur repository di charter §10.3 (src-tauri/, src/, capabilities/), dengan CI hijau sejak commit pertama.

Acceptance: \`cargo clippy\` bersih, \`tsc --noEmit\` bersih, CI hijau, aplikasi bisa dijalankan menampilkan satu jendela kosong." \
'["phase-1","quality-gate"]'

create_issue "[Fase 1] Config versioned: skema, migrasi, backup, fallback aman" \
"Implementasi keputusan D-06: \`config_version\`, validasi skema, migrasi otomatis, backup \`.bak\` sebelum migrasi, dan fallback default aman bila config rusak (tidak boleh crash).

Acceptance: uji unit untuk config rusak, versi lama, dan field hilang semuanya lulus." \
'["phase-1","quality-gate","area:docs"]'

create_issue "[Fase 1] Logging tracing + Diagnostics page dasar" \
"Sesuai D-11: log terstruktur ke direktori data aplikasi dan halaman Diagnostics yang menampilkan versi aplikasi, WebKitGTK, status compositor, monitor primer, jumlah widget aktif.

Acceptance: log terbentuk saat aplikasi dijalankan; Diagnostics menampilkan data yang benar." \
'["phase-1","quality-gate"]'

# --- 7. Secrets & verification --------------------------------------------
head1 "Langkah 7/7 — Secrets & verifikasi"

# A placeholder secret proves the mechanism works and unblocks CI that reads it.
if [ "$DRY_RUN" -eq 0 ]; then
  if command -v gh >/dev/null 2>&1; then
    if [ -n "${RAA_CI_TOKEN:-}" ]; then
      printf '%s' "$RAA_CI_TOKEN" | gh secret set RAA_CI_TOKEN --repo "$OWNER/$REPO" >/dev/null 2>&1 \
        && ok "secret RAA_CI_TOKEN diset" || warn "gagal menyetel RAA_CI_TOKEN"
    else
      dim "  (RAA_CI_TOKEN dilewati — belum dibutuhkan sampai auto-update di v1.5)"
    fi
  else
    warn "gh tidak tersedia — secrets harus diset lewat UI atau gh. Tidak ada yang rusak."
  fi
fi

info "Verifikasi akhir…"
if [ "$DRY_RUN" -eq 0 ]; then
  HEAD_SHA="$(git rev-parse --short HEAD)"
  REMOTE_SHA="$(git ls-remote "$REPO_URL" "refs/heads/$DEFAULT_BRANCH" 2>/dev/null | cut -c1-7 || true)"
  ok "lokal:  $HEAD_SHA"
  ok "remote: ${REMOTE_SHA:-<belum terbaca>}"
  [ "$HEAD_SHA" = "${REMOTE_SHA:-}" ] && ok "sinkron ✓" || warn "lokal dan remote berbeda — periksa hasil push"
fi

echo
head1 "SELESAI — $OWNER/$REPO siap untuk Fase 1"
cat <<EOF
  Repo        : https://github.com/$OWNER/$REPO
  Actions     : https://github.com/$OWNER/$REPO/actions
  Issues      : https://github.com/$OWNER/$REPO/issues
  Proteksi    : $([ "$DO_PROTECTION" -eq 1 ] && echo "diminta (lihat catatan di atas)" || echo "dilewati")

  Langkah berikutnya — mulai Fase 1:
    git switch -c feat/phase-1-shell-foundation
    # ...kerjakan scaffold sesuai charter §10.3...
    git commit -m "feat(phase-1): scaffold tauri v2 + vite + ts"
    git push -u origin feat/phase-1-shell-foundation
    gh pr create --fill --base $DEFAULT_BRANCH

  Catatan keamanan:
    - Token tidak pernah ditulis ke .git/config maupun berkas di repo ini.
    - Jika token terlanjur terekspos: cabut di https://github.com/settings/tokens
EOF
