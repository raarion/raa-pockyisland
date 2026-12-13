# Security Policy

## Supported versions

Raa-PockyIsland has not shipped a release yet. During Phase 0/1 there is no
supported version; security reports are still welcome and will be triaged.

| Version | Supported |
| :--- | :--- |
| pre-release (Phase 0–1) | Triage only |

## Reporting a vulnerability

**Do not open a public issue for a security problem.**

- Preferred: GitHub private advisory — *Security → Report a vulnerability*.
- Alternative: email the maintainer listed in `SECURITY-CONTACT` (created at
  bootstrap time; see `docs/PHASE0-RUNBOOK.md`, step "Security contact").

Please include: affected commit, exact steps to reproduce, expected vs actual
behaviour, and whether the issue can be triggered by an untrusted **widget**
(see the threat model in `Raa-PockyIsland.md` §10.6, decision D-04).

## Scope that matters most

Because widgets are untrusted HTML/JS loaded from a user-writable folder, the
highest-severity class of bug is **sandbox escape**: any way for a widget to

1. call a Tauri command not listed in its `widget.json` → `permissions`,
2. read files outside its own widget folder,
3. reach the network without the `network` permission, or
4. execute a process.

Any of the four is treated as critical and blocks a release.

## Our commitments

- Acknowledgement within 7 days.
- A fix or a documented mitigation before any release that contains the issue.
- Credit in the changelog unless you ask otherwise.
