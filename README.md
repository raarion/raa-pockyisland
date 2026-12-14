# Raa-PockyIsland

> **Satu aplikasi untuk widget, panel, dock, dan dynamic island — di atas desktop yang sudah ada.**

[![Phase](https://img.shields.io/badge/phase-1%20shell%20foundation-blue)](docs/PHASE1-CHECKLIST.md)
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

## Status: Phase 1 — Shell Foundation

Phase 0 passed on the target machine (ADR-0001). Phase 1 now builds the
production skeleton: versioned config, logging + Diagnostics, central window
management on the primary monitor, tray PoKo, global shortcut, autostart, ACL
per window — and CI for all of it. Widget engine + bundled content (Phase 2′),
PoKo states + Quick Toggles (Phase 3′), Dock pinned + Launcher + Settings
(Phase 4′) and Dock running + auto-hide (Phase 5′) are deliberately out of scope.

```
npm run build          # TypeScript strict + Vite (5 window entries)
cargo test --all       # 38 domain unit tests
cargo run              # the shell (needs an X11 session)
```

The Phase 0 validation table is archived in
[`docs/PHASE0-CHECKLIST.md`](docs/PHASE0-CHECKLIST.md); the gate itself
(`./scripts/phase0-check.sh`) stays runnable and is still exercised in CI
headless.

**Start here →** [`docs/PHASE1-CHECKLIST.md`](docs/PHASE1-CHECKLIST.md) ·
Phase 0 archive → [`docs/PHASE0-CHECKLIST.md`](docs/PHASE0-CHECKLIST.md) ·
Execution runbook → [`docs/PHASE0-RUNBOOK.md`](docs/PHASE0-RUNBOOK.md) ·
Commands → [`COMMANDS.md`](COMMANDS.md) ·
GitHub bootstrap → [`docs/GITHUB-SETUP.md`](docs/GITHUB-SETUP.md)

---

## Repository layout

```
.
├── Raa-PockyIsland.md          # Product charter v1.4 — decisions & scope
├── COMMANDS.md                 # Copy-paste: gate → GitHub bootstrap → Phase 1
├── src-tauri/                  # Phase 1 shell (lib raa_core + bin raa-pockyisland)
├── src/                        # Phase 1 frontend (Vite + TS, one entry per window)
├── docs/
│   ├── PHASE0-CHECKLIST.md     # To-do / acceptance checklist (tick as you go)
│   ├── PHASE0-RUNBOOK.md       # Local execution: build, run, capture evidence
│   ├── GITHUB-SETUP.md         # Terminal-only GitHub bootstrap, explained
│   └── adr/                    # Architecture Decision Records
├── scripts/
│   ├── phase0-check.sh         # Phase 0 gate runner (headless-capable)
│   ├── bootstrap-repo.sh       # One-command GitHub bootstrap
│   └── lib/                    # Shared shell helpers
├── spike/                      # Phase 0 probe (Rust, read-only, dependency-light)
└── reports/                    # Probe output (local runs are git-ignored)
```

"Not yet present" is now only true for `widgets/` and `themes/` — they arrive
in Phase 2′ (widget engine + bundled content) per the charter (§10.3).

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

Contributions open after Phase 1 establishes CI and the widget contract.
Widgets are folders with a mandatory `widget.json` manifest (D-05); a widget
without a valid manifest is not loaded. Read the security model in
[`SECURITY.md`](SECURITY.md) before proposing anything that touches IPC.

## License

MIT — see [`LICENSE`](LICENSE).
