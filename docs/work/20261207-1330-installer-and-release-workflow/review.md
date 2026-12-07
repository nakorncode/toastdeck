---
work_item: 20261207-1330-installer-and-release-workflow
created: 2026-12-07T13:37:30+07:00
base: 6b876cb1c50be3f7987dabe447d0e0b67bd73f55
verdict: pass
---

# Review: Install toastdeck with one click, and release it from a version tag

## Checked

- Depth: deep, because both tasks change code or the workflow, and the installer deletes files and writes the registry. One reviewer made both passes; no separate readers were started.
- Spec: the four acceptance items and D1 to D10, with the overlay window class, the way `WM_CLOSE` ends the program and the Run value format compared against `src/`.
- Standards: `AGENTS.md`, `GLOSSARY.md` and the smell baseline. `node .loom/validate.mjs check`, `cargo fmt --all --check` and `cargo clippy --locked --all-targets -- -D warnings` pass. `cargo test` was not run: no Rust file changed, and its tests write to the registry, which this review was told not to do.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| The build script writes the setup file and makensis reports no warning | ran | evidence/review-installer.txt |
| The check installs and removes the test variant and the machine entries do not change | ran | evidence/review-installer.txt |
| The release workflow runs for `v*` tags, writes contents only, refuses a differing tag and creates a draft | read | `.github/workflows/release.yml`; the tag reaches the script only through an environment variable; the workflow has never run |
| The README says how to install, update, remove and release | read | `README.md` |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | Spec (D5, D6): `installer/toastdeck.nsi` went on when `toastdeck.exe` stayed in use. A silent setup exited 0 with the file in use (reproduced with the test variant); by reading, uninstall would also remove the installed-apps entry and the shortcut and leave the program behind. | blocking | fixed in commit e64823f |
| F2 | Spec (D9): the compile-log guard in `scripts/e2e-installer.ps1` did not see `Delete` or `RMDir` outside the target folder, so a moved guard could have removed the real Start menu shortcut during a check. | minor | fixed in commit 5eb672f |
| F3 | Spec: `toastdeck.exe` imports `VCRUNTIME140.dll`, which the installer does not ship. On a Windows without the Visual C++ runtime the installed program would not start. | blocking | proposal |
| F4 | Standards: `.github/workflows/release.yml` gives `contents: write` to the one job that also compiles dependencies and installs an unpinned Chocolatey package, and names `actions/checkout` by a movable tag. | minor | proposal |

Proposals, not applied:

- F3 (beyond the spec: no acceptance item or decision covers the runtime): link the C runtime statically with `-C target-feature=+crt-static` for the MSVC target in `.cargo/config.toml`, a file no task owns, and settle it before the first release.
- F4 (beyond the spec: the acceptance asks only for contents write access): build in a job with `contents: read`, create the draft in a second job that only downloads the files, pin the action to a commit and the NSIS package to a version.

## Accepted debt

none
