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
