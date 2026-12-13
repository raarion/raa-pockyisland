#!/usr/bin/env bash
# ============================================================================
#  Raa-PockyIsland — Penjelajah Workspace (runner)
#
#  Menyalakan/mematikan server penjelajah workspace baca-saja untuk sandbox.
#  Server mendengarkan 0.0.0.0 supaya bisa dipakai lewat preview browser.
#
#  Pemakaian:
#    ./scripts/workspace-browser.sh start [--port 8080] [--token]
#    ./scripts/workspace-browser.sh stop
#    ./scripts/workspace-browser.sh status
#    ./scripts/workspace-browser.sh test        # jalankan 18 unit test
#    ./scripts/workspace-browser.sh url         # cetak URL yang bisa dibuka
#
#  Lingkungan:
#    RAA_BROWSE_PORT   port (default 8080)
#    RAA_BROWSE_TOKEN  token akses opsional
# ============================================================================

set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/common.sh
. "$SCRIPT_DIR/lib/common.sh"

ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
SERVER="$ROOT/tools/workspace-browser/server.py"
PORT="${RAA_BROWSE_PORT:-8080}"
STATE_DIR="$ROOT/.run"
PIDFILE="$STATE_DIR/workspace-browser.pid"
LOGFILE="$STATE_DIR/workspace-browser.log"

usage() { sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'; }

running() {
  [ -f "$PIDFILE" ] || return 1
  local pid; pid="$(cat "$PIDFILE" 2>/dev/null || true)"
  [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null
}

cmd_start() {
  need_cmd python3 "Pasang Python 3.9+."
  [ -f "$SERVER" ] || die "server tidak ditemukan: $SERVER"
  if running; then
    ok "sudah berjalan (pid $(cat "$PIDFILE")) — port $PORT"
    cmd_url
    return 0
  fi
  mkdir -p "$STATE_DIR"
  info "menyalakan penjelajah workspace di 0.0.0.0:$PORT…"
  nohup python3 "$SERVER" --port "$PORT" --bind 0.0.0.0 --root /home/user \
        >"$LOGFILE" 2>&1 &
  echo $! >"$PIDFILE"
  sleep 1
  if running; then
    ok "berjalan (pid $(cat "$PIDFILE")) — log: ${LOGFILE#"$ROOT"/}"
    cmd_url
  else
    fail "gagal menyala; 20 baris log terakhir:"
    tail -n 20 "$LOGFILE" >&2 || true
    exit 1
  fi
}

cmd_stop() {
  if running; then
    local pid; pid="$(cat "$PIDFILE")"
    kill "$pid" 2>/dev/null || true
    sleep 0.4
    kill -9 "$pid" 2>/dev/null || true
    rm -f "$PIDFILE"
    ok "berhenti (pid $pid)"
  else
    warn "tidak sedang berjalan"
    rm -f "$PIDFILE"
  fi
}

cmd_status() {
  if running; then
    ok "berjalan — pid $(cat "$PIDFILE"), port $PORT"
    if command -v curl >/dev/null 2>&1; then
      local health
      health="$(curl -fsS --max-time 3 "http://127.0.0.1:$PORT/api/health" 2>/dev/null || true)"
      [ -n "$health" ] && dim "  health: $health"
    fi
  else
    warn "tidak berjalan (port $PORT)"
  fi
}

cmd_url() {
  local sandbox="${SANDBOX_ID:-${E2B_SANDBOX_ID:-}}"
  if [ -n "$sandbox" ]; then
    printf '  URL preview : https://%s-%s.e2b.app/\n' "$PORT" "$sandbox"
  else
    printf '  Lokal       : http://127.0.0.1:%s/\n' "$PORT"
    dim "  Di sandbox, preview memakai host https://<port>-<sandboxId>.e2b.app/"
  fi
  [ -n "${RAA_BROWSE_TOKEN:-}" ] && printf '  Token       : tambahkan ?token=%s\n' "$RAA_BROWSE_TOKEN"
}

cmd_test() {
  need_cmd python3 "Pasang Python 3.9+."
  info "menjalankan unit test penjelajah workspace…"
  ( cd "$ROOT" && python3 tools/workspace-browser/test_server.py )
}

ACTION="${1:-start}"
shift || true

# Opsi tambahan untuk `start`
while [ $# -gt 0 ]; do
  case "$1" in
    --port)  PORT="${2:-$PORT}"; export RAA_BROWSE_PORT="$PORT"; shift 2 ;;
    --token) export RAA_BROWSE_TOKEN="${RAA_BROWSE_TOKEN:-$(python3 -c 'import secrets;print(secrets.token_urlsafe(18))')}"; shift ;;
    -h|--help) usage; exit 0 ;;
    *) die "argumen tidak dikenal: $1" ;;
  esac
done

case "$ACTION" in
  start)  cmd_start ;;
  stop)   cmd_stop ;;
  status) cmd_status ;;
  url)    cmd_url ;;
  test)   cmd_test ;;
  -h|--help|help) usage ;;
  *) die "perintah tidak dikenal: $ACTION (start|stop|status|url|test)" ;;
esac
