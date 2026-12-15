#!/usr/bin/env bash
# Uji mesin target Fase 2' (N-1..N-5): build, jalankan, uji, dokumentasikan, commit.
# Tidak pernah push. Tidak menyentuh berkas selain laporan + centang checklist.
# Opsi env: RAA_GATE=1 (jalankan juga fmt/clippy/test cargo), RAA_KEEP_DATA=1.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null)" || { echo "xx jalankan di dalam repo" >&2; exit 1; }
cd "$ROOT"
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
SLUG="$(. scripts/lib/common.sh; safe_slug)"
OSNAME="$(. scripts/lib/common.sh; os_pretty_name)"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}/io.github.raa.pockyisland"
LOGDIR="$DATA/logs"
BIN="$ROOT/target/debug/raa-pockyisland"
RUN="$(mktemp -d)"
RES="$RUN/results.tsv"; : >"$RES"
REPORT="reports/phase2-manual-$SLUG-$STAMP.md"
BACKUP=""; APP=""; MARK=0; MEM=""; OWNED=""
H="$(hostname 2>/dev/null)"
case "${SLUG,,} ${OSNAME,,}" in *"${H,,}"*) H="";; esac   # hostname generik (mis. "mint") bukan PII yang perlu disensor

info() { printf '\n==> %s\n' "$*"; }
note() { printf '    %s\n' "$*"; }
die()  { printf 'xx %s\n' "$*" >&2; exit 1; }

# chk ID STATUS "deskripsi" "detail"   (STATUS: PASS|FAIL|SKIP)
chk() { local d="${4:-}"; d="${d//$'\n'/ | }"; printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$d" >>"$RES"; printf '   [%s] %s %s\n' "$2" "$1" "$3"; }

# ---------- log ----------
clean_log() { cat "$LOGDIR"/raa-pockyisland.log* 2>/dev/null | sed -E 's/\x1b\[[0-9;]*m//g'; }
mark()  { MARK="$(clean_log | wc -l)"; }
since() { clean_log | tail -n +"$((MARK + 1))"; }
wait_for() { # wait_for "teks tetap" detik
  local t=0; while [ "$t" -lt "$(($2 * 2))" ]; do
    since | grep -F -- "$1" >/dev/null && return 0; sleep 0.5; t=$((t + 1)); done; return 1; }
alive() { [ -n "$APP" ] && kill -0 "$APP" 2>/dev/null; }

start_app() {
  mark; : >"$RUN/app.out"
  "$BIN" >"$RUN/app.out" 2>&1 & APP=$!
  wait_for "siap" 60
}
stop_app() {
  [ -n "$APP" ] && kill "$APP" 2>/dev/null && wait "$APP" 2>/dev/null
  APP=""; return 0
}

# ---------- manual ----------
have_tty() { ( : </dev/tty ) 2>/dev/null; }
ask() { local r; have_tty || return 2
  while true; do read -r -p "   ? $1 [y/n/s=lewati] " r </dev/tty || return 2
    case "${r,,}" in y) return 0;; n) return 1;; s) return 2;; esac; done; }
manual() { # manual ID "deskripsi" "pertanyaan"
  ask "$3"; case $? in 0) chk "$1" PASS "$2";; 1) chk "$1" FAIL "$2" "dijawab tidak";; *) chk "$1" SKIP "$2" "dilewati";; esac; }
shot() { mkdir -p reports/local; local f="reports/local/$1-$STAMP.png"
  { xfce4-screenshooter -f -s "$f" || scrot "$f" || import -window root "$f"; } >/dev/null 2>&1 || true; }

# ---------- util ----------
screen_res() { xrandr --current 2>/dev/null | awk '/\*/{print $1; exit}'; }
mem_tree() { # "nama RSS_MB PSS_MB" per proses + TOTAL, untuk $APP dan semua turunannya
  local pid comm rss pss tr=0 tp=0
  while read -r pid comm rss; do
    pss="$(awk '/^Pss:/{printf "%.1f", $2/1024}' "/proc/$pid/smaps_rollup" 2>/dev/null)"; pss="${pss:-0}"
    printf '%s %.1f %s\n' "$comm" "$(awk -v r="$rss" 'BEGIN{print r/1024}')" "$pss"
    tr=$((tr + rss)); tp="$(awk -v a="$tp" -v b="$pss" 'BEGIN{print a+b}')"
  done < <(ps -eo pid=,ppid=,rss=,comm= | awk -v root="$APP" '{p[$1]=$2; r[$1]=$3; c[$1]=$4}
    END{s[root]=1; ch=1; while(ch){ch=0; for(i in p) if(!(i in s) && (p[i] in s)){s[i]=1; ch=1}}
    for(i in s) if(i in r) print i, c[i], r[i]}')
  printf 'TOTAL %.1f %s\n' "$(awk -v r="$tr" 'BEGIN{print r/1024}')" "$tp"
}
cfg_py() { python3 - "$DATA/config.json" "$@" <<'PY'
import json, sys
p, mode = sys.argv[1], sys.argv[2]
c = json.load(open(p))
if mode == "slots":      # slots <W> <H> <id...>
    W, H, ids = int(sys.argv[3]), int(sys.argv[4]), sys.argv[5:]
    s = {w["id"]: w for w in c.get("widgets", [])}
    bad = [i for i in ids if i not in s or not s[i].get("enabled")
           or not (0 <= s[i]["x"] < W and 0 <= s[i]["y"] < H)]
    print("OK" if not bad else "BAD " + ",".join(bad))
elif mode == "has":      # has <id>
    print("OK" if any(w["id"] == sys.argv[3] for w in c.get("widgets", [])) else "NO")
elif mode == "settheme": # settheme <nama>
    c["theme"] = sys.argv[3]
    json.dump(c, open(p, "w"), indent=2, ensure_ascii=False)
    print("OK")
PY
}
sanitize() { sed -E "s#${HOME}#~#g; s#/home/[^/ ]+#~#g"${H:+" ; s#\\b${H}\\b#<host>#g"}; }

cleanup() {
  stop_app
  [ -n "$OWNED" ] || return 0     # belum menyentuh apa pun: jangan hapus/pulihkan apa pun
  git checkout -q -- widgets themes 2>/dev/null
  rm -rf widgets/uji-folder-baru widgets/uji-acl-probe widgets/.stage-uji
  if [ -z "${RAA_KEEP_DATA:-}" ]; then
    rm -rf "$DATA"; [ -n "$BACKUP" ] && mv "$BACKUP" "$DATA"
  fi
  return 0
}

# ---------- tahap ----------
preflight() {
  info "Pemeriksaan awal"
  [ "${XDG_SESSION_TYPE:-}" = x11 ] || die "sesi harus X11 (sekarang: ${XDG_SESSION_TYPE:-?}). Login ulang pilih sesi Xfce/X11."
  [ -n "${DISPLAY:-}" ] || die "DISPLAY kosong"
  for c in cargo node npm python3 git xrandr; do command -v "$c" >/dev/null || die "perintah '$c' tidak ada"; done
  git diff --quiet && git diff --cached --quiet || die "ada perubahan pada berkas terlacak; mulai dari clone bersih"
  [ -z "$(pgrep -x raa-pockyisland)" ] || die "raa-pockyisland sudah berjalan; tutup dulu"
  OWNED=1
  if [ -d "$DATA" ]; then BACKUP="$DATA.sebelum-uji-$STAMP"; mv "$DATA" "$BACKUP"; note "data lama dicadangkan sementara (dipulihkan di akhir)"; fi
  note "OS: $OSNAME | layar: $(screen_res) | RAM: $(awk '/MemTotal/{printf "%d MB",$2/1024}' /proc/meminfo)"
}

build() {
  info "Build frontend + validasi widget"
  npm ci --silent && python3 scripts/gen-icons.py >/dev/null && npm run build --silent \
    && chk B-1 PASS "npm ci + gen-icons + npm run build" || { chk B-1 FAIL "build frontend"; return 1; }
  python3 scripts/check_widgets.py >/dev/null && chk B-2 PASS "check_widgets.py" || chk B-2 FAIL "check_widgets.py"
  bash -n scripts/*.sh scripts/lib/*.sh && chk B-3 PASS "bash -n semua skrip" || chk B-3 FAIL "bash -n"
  if [ -n "${RAA_GATE:-}" ]; then
    info "Gate cargo (RAA_GATE=1) — lama"
    cargo fmt --all --check && chk G-1 PASS "cargo fmt --check" || chk G-1 FAIL "cargo fmt --check"
    cargo clippy --all-targets -- -D warnings && chk G-2 PASS "cargo clippy -D warnings" || chk G-2 FAIL "cargo clippy"
    cargo test --all && chk G-3 PASS "cargo test --all" || chk G-3 FAIL "cargo test --all"
  fi
  info "Kompilasi shell (debug; sabar, bisa belasan menit)"
  local jobs; jobs="$(awk '/MemTotal/{print ($2<3000000)?1:2}' /proc/meminfo)"
  CARGO_BUILD_JOBS="$jobs" cargo build -p raa-app --features tauri/custom-protocol \
    && chk B-4 PASS "cargo build (jobs=$jobs, frontend ter-embed)" || { chk B-4 FAIL "cargo build"; return 1; }
}

test_n1() {
  info "N-1: widget bawaan tampil otomatis"
  if ! start_app; then chk N-1a FAIL "aplikasi mencapai status 'siap' dalam 60 dtk" "$(tail -3 "$RUN/app.out" | sanitize)"; return; fi
  chk N-1a PASS "aplikasi mencapai status 'siap'"
  sleep 3
  local n; n="$(since | grep -oE 'widget aktif: [0-9]+' | tail -1 | grep -oE '[0-9]+')"
  [ "${n:-0}" = 5 ] && chk N-1b PASS "log: widget aktif = 5" || chk N-1b FAIL "log: widget aktif = 5" "terbaca: ${n:-tidak ada}"
  local id miss=""; for id in jam-analog cuaca system-monitor music-controller calendar; do
    since | grep -F "jendela widget '$id' dibuat" >/dev/null || miss="$miss $id"; done
  [ -z "$miss" ] && chk N-1c PASS "kelima jendela widget dibuat" || chk N-1c FAIL "kelima jendela widget dibuat" "tidak dibuat:$miss"
  local W H; W="$(screen_res | cut -dx -f1)"; H="$(screen_res | cut -dx -f2)"
  local r; r="$(cfg_py slots "$W" "$H" jam-analog cuaca system-monitor music-controller calendar 2>&1)"
  [ "$r" = OK ] && chk N-1d PASS "config.json: 5 slot aktif, posisi di dalam layar ${W}x${H}" || chk N-1d FAIL "config.json: 5 slot aktif di dalam layar" "$r"
  if since | grep -E ' (ERROR|PANIC)|panicked' >/dev/null; then chk N-1e FAIL "tidak ada ERROR/panic di log" "$(since | grep -E ' ERROR|panicked' | head -3 | sanitize)"; else chk N-1e PASS "tidak ada ERROR/panic di log"; fi
  MEM="$(mem_tree)"; shot n1
  manual N-1f "tampilan: 5 widget terlihat di layar + tray PoKo ada" "Apakah 5 widget terlihat di layar dan ikon tray PoKo muncul?"
}

test_n2() {
  info "N-2: hot reload tanpa restart"
  mark; printf '\nhtml{outline:4px solid #ff00aa !important;outline-offset:-4px}\n' >>widgets/jam-analog/style.css
  wait_for "konten widget 'jam-analog' berubah" 12 && chk N-2a PASS "log: edit style.css memicu reload halaman" || chk N-2a FAIL "log: edit style.css memicu reload halaman"
  manual N-2b "tampilan: Jam Analog berbingkai magenta tanpa restart" "Apakah widget Jam Analog kini berbingkai magenta?"
  mark; printf '\n:root{--poko-accent:#ff00aa;--poko-accent-strong:#ff00aa;--surface-glass:rgba(255,0,170,.55);--surface-glass-strong:rgba(255,0,170,.85)}\n' >>themes/default/variables.css
  wait_for "tema berubah" 12 && chk N-2c PASS "log: edit variables.css memicu theme:changed" || chk N-2c FAIL "log: edit variables.css memicu theme:changed"
  manual N-2d "tampilan: warna tema berubah di island/widget" "Apakah pill Island / widget berubah warna ke magenta?"
  mark; mkdir widgets/.stage-uji && cp -r widgets/_template/. widgets/.stage-uji/
  sed -i 's/"my-widget"/"uji-folder-baru"/' widgets/.stage-uji/widget.json && mv widgets/.stage-uji widgets/uji-folder-baru
  wait_for "jendela widget 'uji-folder-baru' dibuat" 15 && chk N-2e PASS "log: folder widget baru langsung berjendela" || chk N-2e FAIL "log: folder widget baru langsung berjendela"
  [ "$(cfg_py has uji-folder-baru)" = OK ] && chk N-2f PASS "auto-slot tertulis ke config.json" || chk N-2f FAIL "auto-slot tertulis ke config.json"
  manual N-2g "tampilan: widget baru muncul tanpa restart" "Apakah widget 'Widget Saya' muncul di layar?"
  git checkout -q -- widgets themes; rm -rf widgets/uji-folder-baru; sleep 4
}

test_n3() {
  info "N-3: izin ditegakkan"
  mark
  python3 - <<'PY'
import json
p = "widgets/system-monitor/widget.json"
m = json.load(open(p)); m["permissions"] = [p for p in m.get("permissions", []) if p != "system:read"]
json.dump(m, open(p, "w"), indent=2, ensure_ascii=False)
PY
  wait_for "manifest widget 'system-monitor' berubah" 12 && chk N-3a PASS "log: perubahan manifest memicu recreate jendela" || chk N-3a FAIL "log: perubahan manifest memicu recreate jendela"
  alive && chk N-3b PASS "aplikasi tetap hidup" || chk N-3b FAIL "aplikasi tetap hidup"
  manual N-3c "tampilan: System Monitor menampilkan status izin ditolak" "Apakah System Monitor kini menampilkan status penolakan izin 'system:read'?"
  # Probe ACL backend: widget tanpa izin memanggil command berizin. Widget bawaan berhenti di sisi klien,
  # jadi probe ini satu-satunya cara memicu penolakan backend (dan sekaligus menguji IPC dari widget://).
  mark; mkdir widgets/.stage-uji
  printf '%s\n' '{"id":"uji-acl-probe","name":"Probe ACL","version":"0.0.1","width":160,"height":60,"permissions":[]}' >widgets/.stage-uji/widget.json
  printf '%s\n' '<!doctype html><meta charset="utf-8"><p>probe</p><script src="script.js"></script>' >widgets/.stage-uji/index.html
  printf '%s\n' 'var c=window.__TAURI__&&window.__TAURI__.core;if(c){c.invoke("widget_system_stats").catch(function(){});c.invoke("widget_mpris_state").catch(function(){});}' >widgets/.stage-uji/script.js
  mv widgets/.stage-uji widgets/uji-acl-probe
  if wait_for "widget 'uji-acl-probe' memanggil 'widget_system_stats' tanpa izin" 20; then
    chk N-3d PASS "backend mencatat penolakan command tanpa izin (ACL + IPC dari widget:// jalan)"
  else
    chk N-3d FAIL "backend mencatat penolakan command tanpa izin" "tidak ada catatan: IPC dari widget:// kemungkinan diblokir (origin remote tanpa capability) atau window.__TAURI__ tidak ada"
  fi
  git checkout -q -- widgets; rm -rf widgets/uji-acl-probe
  wait_for "jendela widget 'system-monitor' dibuat" 12 >/dev/null; sleep 2
}

test_n4() {
  info "N-4: widget bawaan berfungsi"
  note "Putar lagu di pemutar apa saja (Spotify/browser/VLC) dan pastikan internet menyala."
  have_tty && read -r -p "   Tekan Enter jika siap... " _ </dev/tty
  shot n4
  manual N-4a "Jam Analog berdetak"           "Apakah jarum detik Jam Analog bergerak?"
  manual N-4b "Cuaca memuat data"             "Apakah widget Cuaca menampilkan data cuaca?"
  manual N-4c "System Monitor angka riil"     "Apakah System Monitor menampilkan CPU/RAM yang berubah-ubah (bukan status penolakan)?"
  manual N-4d "Music Controller menampilkan pemutar aktif" "Apakah Music Controller menampilkan judul lagu yang sedang diputar?"
  manual N-4e "Calendar menandai hari ini"    "Apakah Calendar menandai tanggal hari ini?"
}

test_n5() {
  info "N-5: tema dari config"
  stop_app
  [ "$(cfg_py settheme minimal-dark)" = OK ] && chk N-5a PASS "theme di config.json diubah ke minimal-dark" || { chk N-5a FAIL "ubah theme di config.json"; return; }
  if ! start_app; then chk N-5b FAIL "aplikasi start dengan tema minimal-dark" "$(tail -3 "$RUN/app.out" | sanitize)"; return; fi
  sleep 3
  chk N-5b PASS "aplikasi start dengan tema minimal-dark"
  ls "$DATA"/config.json.broken* >/dev/null 2>&1 && chk N-5c FAIL "config tidak dianggap rusak" "ditemukan .broken" || chk N-5c PASS "config tidak dianggap rusak"
  since | grep -F "theme:// 404" >/dev/null && chk N-5d FAIL "tidak ada 404 theme://" "$(since | grep -F 'theme:// 404' | head -2 | sanitize)" || chk N-5d PASS "tidak ada 404 theme://"
  shot n5
  manual N-5e "tampilan: seluruh UI (island, dock, widget) gelap" "Apakah seluruh UI kini bertema gelap (minimal-dark)?"
}

status_of() { # status_of N-3 -> PASS|FAIL|PARTIAL|TIDAK DIUJI
  awk -F'\t' -v p="^$1" '$1 ~ p {n++; if($2=="FAIL")f++; if($2=="SKIP")s++}
    END{ if(!n) print "TIDAK DIUJI"; else if(f) print "FAIL"; else if(s) print "PARTIAL"; else print "PASS"}' "$RES"; }

write_report() {
  info "Menulis laporan: $REPORT"
  mkdir -p reports
  local ev; ev="$(clean_log | grep -E 'siap|widget aktif|dibuat|berubah|tema berubah|ditolak|terdeteksi|auto-slot|hot reload|WARN| ERROR|panicked' | tail -50 | sanitize)"
  {
    echo "# Laporan Uji Mesin Target — Fase 2′ (N-1 … N-5)"
    echo
    echo "| Field | Isi |"; echo "| :--- | :--- |"
    echo "| Tanggal (UTC) | $STAMP |"
    echo "| Commit diuji | \`$(git rev-parse --short HEAD)\` |"
    echo "| OS | $OSNAME ($SLUG) |"
    echo "| Kernel | $(uname -r) |"
    echo "| Sesi / layar | ${XDG_SESSION_TYPE:-?} / $(screen_res) |"
    echo "| RAM total | $(awk '/MemTotal/{printf "%d MB",$2/1024}' /proc/meminfo) |"
    echo "| WebKitGTK | $(dpkg-query -W -f='${Version}' libwebkit2gtk-4.1-0 2>/dev/null || echo ?) |"
    echo "| rustc / node | $(rustc --version | cut -d' ' -f2) / $(node --version) |"
    echo "| Build | debug, \`--features tauri/custom-protocol\` |"
    echo "| Skrip | \`scripts/phase2-n-check.sh\` |"
    echo
    echo "## Ringkasan"; echo
    echo "| Uji | Hasil |"; echo "| :--- | :--- |"
    for n in 1 2 3 4 5; do echo "| N-$n | $(status_of "N-$n") |"; done
    echo
    echo "## Rincian"; echo
    awk -F'\t' '{printf "- **%s** [%s] %s%s\n", $1, $2, $3, ($4!="" ? " — " $4 : "")}' "$RES"
    echo
    echo "## Memori saat 5 widget aktif (N-1)"; echo
    echo "Kolom: proses, RSS (MB), PSS (MB). PSS membagi halaman bersama secara adil, jadi TOTAL PSS ≈ pemakaian nyata; TOTAL RSS adalah batas atas."; echo
    echo '```'; echo "${MEM:-tidak terukur}"; echo '```'
    echo
    echo "Acuan charter §14: ~150–250 MB untuk 5–8 widget."
    echo
    echo "## Catatan"; echo
    echo "- N-3 asli meminta \"pelanggaran tercatat di log\"; widget System Monitor bawaan berhenti di sisi klien saat izin hilang, jadi pencatatan backend diuji lewat widget probe sementara (N-3d)."
    echo "- Widget uji sementara dihapus dan berkas widget/tema dipulihkan lewat \`git checkout\` setelah uji."
    echo "- Tangkapan layar disimpan lokal (\`reports/local/\`, git-ignored) dan tidak di-commit."
    echo
    echo "## Bukti log (disanitasi, 50 baris terakhir yang relevan)"; echo
    echo '```'; echo "$ev"; echo '```'
  } >"$REPORT"
}

finish_git() {
  info "Centang checklist + commit"
  local hits; hits="$(grep -nE "ghp_|github_pat_|/home/${H:+|\\b$H\\b}" "$REPORT" || true)"
  [ -z "$hits" ] || { echo "$hits"; die "kemungkinan PII/rahasia pada berkas yang akan di-commit (D-18); commit dibatalkan"; }
  local n
  for n in 1 2 3 4 5; do
    [ "$(status_of "N-$n")" = PASS ] && sed -i -E "s/^- \[ \] (\*\*N-$n )/- [x] \1/" docs/PHASE2-CHECKLIST.md
  done
  local br="docs/phase2-n-tests-${STAMP%T*}-$SLUG"
  git rev-parse --verify -q "$br" >/dev/null && br="$br-${STAMP#*T}"
  if [ "$(git branch --show-current)" = main ]; then git switch -q -c "$br" || die "gagal membuat branch $br"; else br="$(git branch --show-current)"; fi
  git add -- "$REPORT" docs/PHASE2-CHECKLIST.md scripts/phase2-n-check.sh
  git commit -q -m "docs(phase-2): catat hasil uji mesin target N-1..N-5 ($SLUG)" \
    -m "N-1 $(status_of N-1) · N-2 $(status_of N-2) · N-3 $(status_of N-3) · N-4 $(status_of N-4) · N-5 $(status_of N-5). Laporan: $REPORT" \
    || die "commit gagal (cek git config user.name/user.email)"
  echo; git --no-pager show --stat --format='%h %s' HEAD
  echo; echo "Siap. Jalankan sendiri:"
  echo "  git push -u origin $br"
  echo "  gh pr create --base main --fill"
}

main() {
  trap cleanup EXIT
  preflight; build || { write_report; die "build gagal; lihat $RUN"; }
  test_n1; alive && { test_n2; test_n3; test_n4; }; test_n5
  stop_app; write_report; finish_git
  echo; echo "Ringkasan:"; for n in 1 2 3 4 5; do echo "  N-$n: $(status_of "N-$n")"; done
}
[[ "${BASH_SOURCE[0]}" == "$0" ]] && main "$@"
