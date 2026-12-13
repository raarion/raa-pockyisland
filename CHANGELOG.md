# Changelog

All notable changes to Raa-PockyIsland are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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

### Added (dev tooling)
- `tools/workspace-browser/` — read-only workspace explorer (stdlib Python):
  file tree, search, markdown/text/image/audio/PDF preview, single-file download,
  and whole-folder ZIP. 22 unit tests in CI.
- `scripts/workspace-browser.sh` — start / stop / status / url / test runner.

### Added (workspace browser 2.1.0)
- Context detection: the page now reports whether it is in a full tab, a sandboxed
  iframe with working `fetch`, or an iframe where the origin is blocked — with
  specific guidance for each case.
- **Copy-ready `curl` command** per folder — the download path that always works,
  because it runs on your machine rather than in a sandboxed iframe.
- `/export/<rel>` + `/api/base64/<rel>` — per-file export page whose
  "copy entire contents" action works inside the preview where downloads cannot.
- Relay mode (`?relay=&origin=`) for iframes that null the origin.
- `node --check` validation of every embedded script block in CI and locally.

### Fixed (workspace browser)
- Downloads are blocked inside sandboxed iframes **by the browser**; verified with
  Chromium that this cannot be worked around from page JS. The UI now says so
  plainly instead of appearing broken.
- Restored `Access-Control-Allow-Origin: *`, removed by an earlier rewrite —
  without it `fetch` fails inside the preview iframe.
- Two JavaScript escaping bugs that made the page silently non-functional while
  Python still compiled (`Uncaught SyntaxError: Unexpected string`). Both are now
  guarded by unit tests.
- ZIP filename follows the requested folder, not the first directory traversed.

### Fixed (dev tooling)
- Folder ZIP no longer drops `.github/`, `.gitignore`, `.gitattributes` — the
  downloaded project stays a valid repository.
- `dist/`, `build/`, `out/`, `coverage/` are treated as deliverables, not build
  garbage.
- Root-level toolchain homes (`.cargo/`, `.rustup/`, …) are skipped; workspace
  tree went from 2,243 files / 721 MB to 28 files / 389 KB.
- Path-traversal, NUL-byte, and symlink-escape inputs rejected and unit-tested.

### Notes
- No product code yet. Phase 1 begins only after ADR-0001 is signed off.
