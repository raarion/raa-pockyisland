#!/usr/bin/env bash
# ============================================================================
#  Raa-PockyIsland — Phase 0 Quality Gate
#
#  Builds the read-only validation probe and runs it against the current
#  X11 session, then writes a machine-readable report.
#
#  Usage:
#    ./scripts/phase0-check.sh                 # normal run on this session
#    ./scripts/phase0-check.sh --headless      # run under Xvfb (CI / no display)
#    ./scripts/phase0-check.sh --e2e           # self-test against EWMH fixture
#    NO_COLOR=1 ./scripts/phase0-check.sh      # plain output
#
#  Exit codes:
#    0  gate passed (warnings allowed, must be logged in ADR-0001)
#    1  a mandatory check failed → do NOT start Phase 1
#    2  toolchain/display problem (nothing was validated)
# ============================================================================

set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/common.sh
. "$SCRIPT_DIR/lib/common.sh"

ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
SPIKE="$ROOT/spike"
OUT_DIR="$ROOT/reports"
MODE="session"

while [ $# -gt 0 ]; do
  case "$1" in
    --headless) MODE="headless"; shift ;;
    --e2e)      MODE="e2e";      shift ;;
    -h|--help)  sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *)          die "argumen tidak dikenal: $1" ;;
  esac
done

head1 "Raa-PockyIsland — Phase 0 gate  (mode: $MODE, os: $(os_pretty_name))"

need_cmd cargo "Pasang Rust: https://rustup.rs (rustup akan menyiapkan cargo)."

# --- 1. Build --------------------------------------------------------------
info "Membangun probe (release)…"
if ! cargo build --release --manifest-path "$SPIKE/Cargo.toml" 2>&1 | tail -n 3; then
  die "build gagal — perbaiki lebih dulu, gate tidak dapat dijalankan"
fi
PROBE="$SPIKE/target/release/raa-phase0-probe"
FIXTURE="$SPIKE/target/release/raa-ewmh-fixture"
[ -x "$PROBE" ] || die "binary probe tidak ditemukan di $PROBE"
ok "probe siap: $PROBE"

mkdir -p "$OUT_DIR"
# Nama berkas sengaja bebas PII: keluarga distro + arsitektur, bukan hostname.
REPORT="$OUT_DIR/phase0-session-$(safe_slug)-$(stamp).json"

# --- 2. Run ----------------------------------------------------------------
run_session() {
  if [ -z "${DISPLAY:-}" ]; then
    die "DISPLAY tidak diset. Jalankan di sesi grafis, atau pakai --headless."
  fi
  info "Menjalankan probe pada DISPLAY=$DISPLAY"
  "$PROBE" --json "$REPORT"
}

run_headless() {
  need_cmd xvfb-run "Pasang Xvfb: sudo apt install xvfb"
  info "Menjalankan probe di dalam Xvfb 2560x1440 (headless)"
  xvfb-run -a -s "-screen 0 2560x1440x24" "$PROBE" --json "$REPORT"
}

run_e2e() {
  # Proves the probe itself: an Xvfb display + the fake EWMH WM.
  need_cmd Xvfb "Pasang Xvfb: sudo apt install xvfb"
  [ -x "$FIXTURE" ] || die "fixture tidak terbangun: $FIXTURE"
  local disp=":77" xpid fpid
  info "E2E: Xvfb pada $disp + EWMH fixture"
  Xvfb "$disp" -screen 0 2560x1440x24 >/dev/null 2>&1 &
  xpid=$!
  sleep 1.5
  DISPLAY="$disp" "$FIXTURE" 15 >/dev/null 2>&1 &
  fpid=$!
  sleep 1.5
  set +e
  DISPLAY="$disp" "$PROBE" --json "$REPORT"
  local rc=$?
  set -e
  kill "$fpid" "$xpid" 2>/dev/null || true
  wait 2>/dev/null || true
  return $rc
}

set +e
case "$MODE" in
  session)  run_session ;;
  headless) run_headless ;;
  e2e)      run_e2e ;;
esac
RC=$?
set -e

# --- 3. Verdict ------------------------------------------------------------
echo
if [ -f "$REPORT" ]; then
  ok "laporan JSON: ${REPORT#"$ROOT"/}"
else
  warn "laporan JSON tidak tertulis (probe gagal sebelum menulis)"
fi

case $RC in
  0) head1 "GATE LULUS — catat hasil & warning ke docs/adr/ADR-0001-phase0-findings.md, lalu mulai Fase 1." ;;
  1) head1 "GATE GAGAL — ada check wajib yang FAIL. JANGAN mulai Fase 1." ;;
  2) head1 "TIDAK ADA YANG TERVALIDASI — masalah toolchain/display." ;;
  *) head1 "Probe keluar dengan kode $RC." ;;
esac
exit $RC
