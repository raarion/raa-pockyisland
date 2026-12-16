# Raa-PockyIsland

> **Satu aplikasi untuk widget, panel, dock, dan dynamic island — di atas desktop yang sudah ada.**

[![Phase](https://img.shields.io/badge/phase-2%E2%80%B2%20widget%20engine-blue)](docs/PHASE2-CHECKLIST.md)
[![Platform](https://img.shields.io/badge/platform-Linux%20X11%20(Mint%20XFCE)-informational)](#target-platform)
[![Stack](https://img.shields.io/badge/stack-Tauri%20v2%20%C2%B7%20Rust%20%C2%B7%20TypeScript-blue)](#stack)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)

Raa-PockyIsland is a desktop *experience layer*: a single Tauri v2 application
that renders a **PoKo dynamic island**, a **Raa-Dock** (pinned + running apps,
iOS-style auto-hide), a **hidden panel/launcher**, and a **file-based widget
system** — without replacing the window manager. If it stops or crashes, your
desktop is untouched.

The full product charter lives in **[`Raa-PockyIsland.md`](Raa-PockyIsland.md)**
(v1.4, decisions D-01 … D-19 — the single source of truth for scope, architecture
and quality gates).

---

## Status: Fase 2′ — Widget Engine + Konten Bawaan

Phase 0 passed on the target machine (ADR-0001). Phase 1 shipped the
production skeleton (ADR-0004; manual checks M-1..M-3 pending). Fase 2′ now
implements the product's core promise — **"add a widget = add a folder"**:
manifest validation (D-05), one WebView per widget from `config.json`
positions, per-widget permissions with a hardened `widget://` protocol and
per-widget CSP (D-04), error isolation, file-watcher **hot reload** for
widgets and themes, auto-slots for new folders, plus bundled content —
5 widgets (Jam Analog, Cuaca, System Monitor, Music Controller, Calendar),
the official `_template`, and 3 themes (`default`, `ios-glass`,
`minimal-dark`). PoKo states + Quick Toggles (Fase 3′), Dock contents
(Fase 4′–5′) stay out of scope (D-12).

```
npm run build                     # TypeScript strict + Vite (5 window entries)
python3 scripts/check_widgets.py  # bundled widgets & themes must pass
cargo test --all                 # 112 domain unit tests
python3 scripts/gen-icons.py && cargo run   # the shell (needs an X11 session)
```

Drop a folder with a valid `widget.json` into the widgets root while the
shell runs — it appears on screen immediately, hot-reloaded, never
requiring a rebuild. The two latent Phase 1 defects found on the way
(orphaned `ipc` module, logging guard dropped after setup) are fixed and
recorded in ADR-0006.

**Arah saat ini — Pra-Fase 3′:** konsolidasi "semua adalah widget" dan pelunasan
temuan uji mesin target dicatat di
[`docs/adr/ADR-0007-pra-fase-3-konsolidasi-widget.md`](docs/adr/ADR-0007-pra-fase-3-konsolidasi-widget.md);
Fase 3′ dimulai setelah gerbang di sana lulus.

The Phase 0 validation table is archived in
[`docs/PHASE0-CHECKLIST.md`](docs/PHASE0-CHECKLIST.md); the gate itself
(`./scripts/phase0-check.sh`) stays runnable and is still exercised in CI
headless.

**Start here →** [`docs/PHASE2-CHECKLIST.md`](docs/PHASE2-CHECKLIST.md) ·
Widget authors → [`docs/WIDGETS.md`](docs/WIDGETS.md) ·
Theme authors → [`docs/THEMES.md`](docs/THEMES.md) ·
Phase 1 → [`docs/PHASE1-CHECKLIST.md`](docs/PHASE1-CHECKLIST.md) ·
Phase 0 archive → [`docs/PHASE0-CHECKLIST.md`](docs/PHASE0-CHECKLIST.md) ·
Commands → [`COMMANDS.md`](COMMANDS.md) ·
GitHub bootstrap → [`docs/GITHUB-SETUP.md`](docs/GITHUB-SETUP.md)

---

## Repository layout

```
.
├── Raa-PockyIsland.md          # Product charter v1.4 — decisions & scope
├── COMMANDS.md                 # Copy-paste: gate → GitHub bootstrap → phases
├── src-tauri/                  # Shell (lib raa_core + bin raa-pockyisland + widget_host)
├── src/                        # Frontend (Vite + TS, one entry per window)
├── widgets/                    # Bundled widgets + official _template (Fase 2′)
├── themes/                     # Bundled themes: default, ios-glass, minimal-dark
├── docs/
│   ├── PHASE2-CHECKLIST.md     # Fase 2′ acceptance checklist (tick as you go)
│   ├── WIDGETS.md              # Widget contribution guide (manifest, izin, API)
│   ├── THEMES.md               # Theme reference — full CSS variables
│   ├── PHASE0-CHECKLIST.md     # Phase 0 archive
│   ├── PHASE1-CHECKLIST.md     # Phase 1 archive
│   ├── GITHUB-SETUP.md         # Terminal-only GitHub bootstrap, explained
│   └── adr/                    # Architecture Decision Records
├── scripts/
│   ├── phase0-check.sh         # Phase 0 gate runner (headless-capable)
│   ├── check_widgets.py        # Bundled widget/theme validator (CI gate)
│   ├── gen-icons.py            # PoKo tray icons (build-time, git-ignored)
│   ├── bootstrap-repo.sh       # One-command GitHub bootstrap
│   └── lib/                    # Shared shell helpers
├── spike/                      # Phase 0 probe (Rust, read-only, dependency-light)
└── reports/                    # Probe output (local runs are git-ignored)
```

Every folder under `widgets/` with a valid `widget.json` is a widget (D-05);
`themes/` holds complete themes. Both are hot-reloaded without a rebuild.

## Stack

| Layer | Choice | Why |
| :--- | :--- | :--- |
| Shell | **Tauri v2** | Multi-window, tray, global shortcuts, ACL — small footprint vs Electron |
| Core | **Rust** (`x11rb`, `zbus`, `tokio`, `tracing`) | Real system integration: EWMH, MPRIS, D-Bus |
| UI | **TypeScript + Vite**, CSS variables | Fast iteration, theming without a rebuild |
| Platform | **Linux X11** (Mint XFCE) | Wayland is an abstraction only (D-03) |

## Target platform

- Linux Mint XFCE (primary), X11 session, WebKitGTK 4.1.
- Compositor recommended; **solid-mode fallback required** when absent (D-08).
- Single primary monitor for v1; per-monitor in v1.5 (D-07).

## Getting files out of the sandbox

The browser-based workspace explorer was removed to keep the repository lean.
Deliverables are exchanged two ways instead:

```bash
# 1. Artefacts committed in the repo (reports/, docs/, the charter)
git pull    # then read them locally

# 2. Whole-project ZIP, pulled straight to your machine — no server needed
#    (served by the sandbox preview, works because it is the *browser* that
#    blocks downloads inside an iframe, not the network)
curl -fLOJ "https://<preview-host>/zip/raa-pockyisland"
```

Individual files can be fetched the same way:

```bash
curl -fLOJ "https://<preview-host>/download/<relative/path/to/file>"
```

> Inside the Arena preview iframe, browser security blocks downloads regardless
> of server code. `curl` from your own terminal has no such limitation — which
> is why it is the supported route from now on (decision recorded in ADR-0002).

## Contributing

Widget contributions are open now: read
[`docs/WIDGETS.md`](docs/WIDGETS.md) (structure, manifest, permissions,
API, hot reload) and start from `widgets/_template/`. Themes follow
[`docs/THEMES.md`](docs/THEMES.md). A widget without a valid manifest is
not loaded — run `python3 scripts/check_widgets.py` before proposing
anything, and read the security model in [`SECURITY.md`](SECURITY.md)
before touching IPC.

## License

MIT — see [`LICENSE`](LICENSE).
