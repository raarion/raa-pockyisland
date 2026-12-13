#!/usr/bin/env bash
# Shared shell helpers for Raa-PockyIsland scripts.
# Sourced, never executed directly.

set -euo pipefail

# --- Output ----------------------------------------------------------------
# Colours only when attached to a TTY, so CI logs stay clean.
if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
  C_RESET=$'\033[0m'; C_DIM=$'\033[2m'; C_RED=$'\033[31m'
  C_GREEN=$'\033[32m'; C_YELLOW=$'\033[33m'; C_BLUE=$'\033[34m'; C_BOLD=$'\033[1m'
else
  C_RESET=''; C_DIM=''; C_RED=''; C_GREEN=''; C_YELLOW=''; C_BLUE=''; C_BOLD=''
fi

info()  { printf '%s==>%s %s\n' "$C_BLUE"  "$C_RESET" "$*"; }
ok()    { printf '%s  ok%s %s\n' "$C_GREEN" "$C_RESET" "$*"; }
warn()  { printf '%s  !!%s %s\n' "$C_YELLOW" "$C_RESET" "$*"; }
fail()  { printf '%s  xx%s %s\n' "$C_RED"   "$C_RESET" "$*" >&2; }
die()   { fail "$*"; exit 1; }
dim()   { printf '%s%s%s\n' "$C_DIM" "$*" "$C_RESET"; }
head1() { printf '\n%s%s%s\n' "$C_BOLD" "$*" "$C_RESET"; }

# --- Guards ----------------------------------------------------------------

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || die "perintah '$1' tidak ditemukan. $2"
}

confirm() {
  # confirm "Pertanyaan?" [y|n]   — default is no unless given.
  local prompt="$1" default="${2:-n}" reply
  if [ ! -t 0 ]; then
    [ "$default" = "y" ] && return 0 || return 1
  fi
  read -r -p "$prompt [${default}] " reply || true
  reply="${reply:-$default}"
  [[ "$reply" =~ ^[Yy]$ ]]
}

# --- Repo helpers ----------------------------------------------------------

repo_root() {
  git rev-parse --show-toplevel 2>/dev/null || die "bukan di dalam repository git"
}

stamp() { date -u '+%Y%m%dT%H%M%SZ'; }

# Slug non-PII untuk nama berkas laporan.
#
# SECURITY: hostname dan username TIDAK PERNAH masuk nama berkas. Laporan probe
# biasanya di-commit ke repo (untuk bukti ADR), sehingga hostname seperti
# "<user>-<model-laptop>" adalah PII yang terindeks permanen bila repo dibuka.
# Yang dipakai hanya keluarga distro + arsitektur, mis. "mint-x86_64".
safe_slug() {
  local distro arch
  if [ -r /etc/os-release ]; then
    # shellcheck disable=SC1091
    distro="$(. /etc/os-release 2>/dev/null && printf '%s' "${ID:-linux}")"
  else
    distro="linux"
  fi
  [ -n "$distro" ] || distro="linux"
  arch="$(uname -m 2>/dev/null || echo unknown)"
  printf '%s-%s' "$distro" "$arch" | tr -c 'A-Za-z0-9._-' '_' | cut -c1-32
}

# Dipertahankan sebagai alias agar pemanggil lama tidak rusak, tetapi kini
# sengaja TIDAK mengembalikan hostname.
safe_hostname() { safe_slug; }

# Detect a suitable Linux release name for the report header.
os_pretty_name() {
  if [ -r /etc/os-release ]; then
    # shellcheck disable=SC1091
    . /etc/os-release
    printf '%s' "${PRETTY_NAME:-Linux}"
  else
    printf 'Linux'
  fi
}
