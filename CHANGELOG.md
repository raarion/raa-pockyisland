# Changelog

All notable changes to Raa-PockyIsland are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added — Phase 1: Shell Foundation (ADR-0004)
- Tauri v2 shell (`src-tauri/`): package `raa-app` with lib target `raa_core`
  (pure, testable domain logic) and binary `raa-pockyisland` (wiring: windows,
  tray PoKo, global shortcut, autostart, IPC commands).
- Versioned config (D-06): v1 schema per charter Appendix B.1 with
  `deny_unknown_fields`, explicit migration chain, `.bak` backup before
  migration, `.broken` archival + safe defaults, atomic writes.
- Logging (D-11): `tracing` with daily rolling files in the app data dir;
  Diagnostics page fed by one `diagnostics_snapshot` IPC command
  (version, environment, compositor state, primary monitor, widget count,
  last 40 log lines).
- Central window management (D-07/D-13): `place_role()` computes every role
  window from primary-monitor fractions; 1366x768 reference floor unit-tested.
- Solid-mode fallback (D-08): compositor detection at startup switches CSS
  surfaces via `data-solid-mode`.
- Deny-by-default ACL (D-04): per-window capability files + backend
  double-check (only `settings` may call `config_save`).
- Frontend scaffold: Vite + TypeScript strict, one HTML entry per window role
  (island, dock, panel, settings, diagnostics), shared theme.css CSS variables.
- CI extended: new `frontend` job; `rust` job now covers the whole workspace
  (app + spike) including the Phase 0 probe headless run.
- Phase 1 execution checklist and ADR-0004.

### Added
- Phase 0 technical validation spike (`spike/`): a read-only X11/EWMH probe
  covering checks V-01 … V-09, plus a deterministic EWMH fixture used to test
  the probe itself.
- `scripts/phase0-check.sh` — one-command Phase 0 gate runner producing a
  machine-readable report.
- `scripts/bootstrap-repo.sh` — one-command GitHub bootstrap (repo creation,
  branch protection, labels, issues, Actions secrets) driven entirely from the
  terminal.
- Project documentation for Phase 0: checklist, ADR-0001, execution runbook.
- Project charter document `Raa-PockyIsland.md` (v1.1).

### Added (dev tooling, kemudian dihapus)
- A read-only workspace explorer was built, hardened and tested (26 unit tests),
  then **removed** once `curl` proved to be the better download path. Keeping it
  cost more in repository weight and maintenance than it returned.
  See `docs/adr/ADR-0002-remove-workspace-browser.md`.

### Security / privacy
- Report filenames no longer contain the hostname or username. `safe_slug()` emits
  `<distro>-<arch>` only (e.g. `mint-x86_64`), because reports are committed as
  ADR evidence and a name like `<user>-<laptop-model>` is permanently indexed PII.
  See `docs/adr/ADR-0003-privacy-and-repo-hygiene.md`.
- Added `.gitattributes`, `.editorconfig`, issue and PR templates to keep the
  repository consistent and to block PII/secrets at review time.

### Notes
- No product code yet. Phase 1 begins only after ADR-0001 is signed off.
