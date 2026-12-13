# Raa-PockyIsland

> **Satu aplikasi untuk widget, panel, dock, dan dynamic island — di atas desktop yang sudah ada.**

[![Phase](https://img.shields.io/badge/phase-0%20validation-yellow)](docs/PHASE0-CHECKLIST.md)
[![Platform](https://img.shields.io/badge/platform-Linux%20X11%20(Mint%20XFCE)-informational)](#target-platform)
[![Stack](https://img.shields.io/badge/stack-Tauri%20v2%20%C2%B7%20Rust%20%C2%B7%20TypeScript-blue)](#stack)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)

Raa-PockyIsland is a desktop *experience layer*: a single Tauri v2 application
that renders a **PoKo dynamic island**, a **Raa-Dock** (pinned + running apps,
iOS-style auto-hide), a **hidden panel/launcher**, and a **file-based widget
system** — without replacing the window manager. If it stops or crashes, your
desktop is untouched.

The full product charter lives in **[`Raa-PockyIsland.md`](Raa-PockyIsland.md)**
(v1.1, decisions D-01 … D-12 — the single source of truth for scope, architecture
and quality gates).

---

## Status: Phase 0 — Technical Validation

No product code is written until the riskiest technical assumptions are proven
on the target machine. Phase 0 exists for exactly one reason: **fail cheaply, now.**

| Check | Question it answers | Blocks Phase 1? |
| :--- | :--- | :--- |
| **V-01** X11 connect | Can we reach an X display at all? | Yes |
| **V-02** Primary monitor geometry | Does RandR give us a reliable primary monitor? | Yes |
| **V-03** Compositor present | Is transparency actually available? (D-08) | Yes (warn → solid mode) |
| **V-04** EWMH atoms | Are the atoms the Dock needs advertised? | Yes |
| **V-05** Event-driven window list | Can we avoid polling? (D-09) | Yes |
| **V-06** Fullscreen detection | Can we hide Island/Dock over fullscreen apps? (D-08) | Yes |
| **V-07** Global pointer | Is auto-hide affordable? (D-09) | Yes |
| **V-08** HiDPI scale | Do we know the scale factor? | Yes |
| **V-09** Resource baseline | What is our memory floor? (target 150–250 MiB) | No (informational) |

Run the gate:

```bash
./scripts/phase0-check.sh
```

It prints a verdict and writes `reports/phase0-report-<host>-<stamp>.json`.
Sign the result into [`docs/adr/ADR-0001-phase0-findings.md`](docs/adr/ADR-0001-phase0-findings.md).

**Start here →** [`docs/PHASE0-CHECKLIST.md`](docs/PHASE0-CHECKLIST.md) ·
Execution runbook → [`docs/PHASE0-RUNBOOK.md`](docs/PHASE0-RUNBOOK.md) ·
Commands → [`COMMANDS.md`](COMMANDS.md) ·
GitHub bootstrap → [`docs/GITHUB-SETUP.md`](docs/GITHUB-SETUP.md)

---

## Repository layout

```
.
├── Raa-PockyIsland.md          # Product charter v1.1 — decisions & scope
├── COMMANDS.md                 # Copy-paste: gate → GitHub bootstrap → Phase 1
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
├── tools/
│   └── workspace-browser/      # Read-only workspace explorer for the sandbox
└── reports/                    # Probe output (local runs are git-ignored)
```

Not yet present — by design: `src-tauri/`, `src/`, `widgets/`, `themes/`.
They are created in Phase 1/2 per the charter (§10.3).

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

## Dev tooling: workspace explorer

A zero-dependency, read-only HTTP browser for inspecting and downloading the
sandbox workspace — useful for reading docs, previewing markdown, and grabbing a
folder as a ZIP that stays a valid repository (`.github/` and `.gitignore` are
preserved).

```bash
./scripts/workspace-browser.sh start     # http://0.0.0.0:8080
./scripts/workspace-browser.sh test      # 26 unit tests
./scripts/workspace-browser.sh stop
```

See [`tools/workspace-browser/USAGE.md`](tools/workspace-browser/USAGE.md), including
[why downloads are blocked inside the preview iframe](tools/workspace-browser/USAGE.md#-mengunduh-dari-dalam-pratinjau-arena)
and which path to use instead.

> It is a development aid, **not** product code. It must never become a
> precedent for the widget security model in the charter (§10.6).

## Contributing

Contributions open after Phase 1 establishes CI and the widget contract.
Widgets are folders with a mandatory `widget.json` manifest (D-05); a widget
without a valid manifest is not loaded. Read the security model in
[`SECURITY.md`](SECURITY.md) before proposing anything that touches IPC.

## License

MIT — see [`LICENSE`](LICENSE).
