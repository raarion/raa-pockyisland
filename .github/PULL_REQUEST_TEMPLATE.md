## What changed

<!-- Describe the change and, if it closes an issue, reference it: "Closes #12" -->

## Phase

- [ ] Phase 0 · Phase 1 · Phase 2 · Phase 3 · Phase 4
- [ ] Phase 5 · Phase 6 · Phase 7 · Phase 8 · Phase 9 · Phase 11

## Quality gate (charter §12)

- [ ] `cargo fmt --all --check` (workspace: spike + src-tauri)
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test --all` (unit test raa-core + spike)
- [ ] `npm run build` (TypeScript strict + Vite)
- [ ] `for f in scripts/*.sh scripts/lib/*.sh; do bash -n "$f"; done`
- [ ] `./scripts/phase0-check.sh --e2e`
- [ ] No secret, token, `.env`, `target/`, or personal path added
- [ ] No PII: no hostname, username, or home path in any committed file

## Decisions touched

<!-- New decision needed? Add D-xx to Raa-PockyIsland.md; do not deviate silently. -->
