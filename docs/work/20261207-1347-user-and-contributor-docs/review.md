---
work_item: 20261207-1347-user-and-contributor-docs
created: 2026-12-07T13:50:00+07:00
base: f255079f54bde6f717847d0f8ebbd73c7ea1244c
verdict: pass
---

# Review: A guide for users and a guide for contributors

## Checked

- Depth: light; the only task owns Markdown, and the diff touches no auth, data handling, migrations or payments.
- Spec: the four acceptance items and D1 to D4; statements in both files read against `src/`, `installer/`, `scripts/` and `.github/workflows/`. toastdeck, the end-to-end scripts and the installer were not run.
- Standards: `AGENTS.md`, `CLAUDE.md`, `GLOSSARY.md` and the smell baseline; `node .loom/validate.mjs check` passes.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| README covers the listed user topics | read | Sections compared with the list; content compared with the code |
| `CONTRIBUTING.md` covers the listed contributor topics | read | Sections compared with the list; content compared with the code and scripts |
| Every relative link points at a file in the repository | ran | evidence/links.txt |
| `node .loom/validate.mjs check` passes | ran | task 01 |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | Spec: `CONTRIBUTING.md` said `e2e-overlay.ps1` captures the corner area; it saves the whole primary screen | blocking | fixed in commit c5e74f2 |
| F2 | Spec: README told the user to choose `Retry notification access` for a missing card; the item is greyed out while access is reported as allowed | blocking | fixed in commit cdc62cc |
| F3 | Spec: README pointed at the system sounds volume; the chime is played without `SND_SYSTEM`, so it follows the volume of toastdeck (read from the code, not heard) | minor | fixed in commit 02b71fb |
| F4 | Spec: README said `Clear all` removes every card; the sticky access notice stays | minor | fixed in commit 72124af |
| F5 | Spec: README did not say that a click dismisses a card whose app is unknown | minor | fixed in commit 6e708c8 |
| F6 | Spec: `CONTRIBUTING.md` said `e2e-installer.ps1` writes only to a temporary folder; it also builds into `target/` | minor | fixed in commit 21a8b1e |
| F7 | Spec: the source layout left out `main.rs`, `lib.rs`, `cli.rs` and `tests/` | minor | fixed in commit dbf8155 |
| F8 | Spec: `scripts/check-exe-resources.ps1` expects file version `0.1.0`, so it will fail after the version is raised for a release. Beyond the spec: code changes are out of scope; compare with the version from `cargo metadata` | minor | proposal |

## Accepted debt

none
