---
work_item: 20261207-1234-settings-in-the-tray-menu
created: 2026-12-07T12:53:44+07:00
base: 26a3268d4171b47e60714de03f13c2c94f7c16ef
verdict: pass
---

# Review: Settings: start with Windows, high priority, card duration, sound and corner, kept between runs

## Checked

- Depth: deep, because five tasks change code and the diff handles registry writes and user data. One reviewer made both passes; no separate reader agents were started.
- Spec: every acceptance item and decision D1 to D10, over the diff from the base to the branch head.
- Standards: AGENTS.md, CLAUDE.md, the runtime dependency policy and the smell baseline. The repository has no GLOSSARY.md.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo test --locked --lib` passes with the named unit tests | ran | evidence/checks.txt |
| clippy and fmt pass | ran | evidence/checks.txt |
| `windows` is the only runtime dependency | ran | evidence/checks.txt |
| `scripts/e2e-settings.ps1` shows save, restore and expiry | ran | evidence/e2e.txt |
| The real Run key and settings file are not touched by any test or script | read | Registry tests write only under a private test key; no test calls `set_enabled` or `settings::save`; every script that starts the app normally or with `--demo` sets a temporary settings folder and never sends id 1004; `e2e-capture.ps1` uses `--dump-toasts`, which loads no settings. The machine state in evidence/e2e.txt agrees |

Not covered by any check: that Windows starts toastdeck at sign-in. The owner has to confirm it.

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | Spec (D8, D9). With `--corner`, the menu marked the saved corner instead of the one in use, and choosing the saved corner did nothing (`src/app.rs`) | blocking | fixed in commit 1f122c4 |
| F2 | Spec (D6). A `--demo` start with start with Windows on rewrote the real Run value with its own path, so a demo from a build folder repointed the sign-in start (`src/app.rs`). Task 05 asked for the refresh at every start; demo runs are now left out | blocking | fixed in commit 6959be8 |
| F3 | Spec (D4). The whole settings file was read into memory, so a huge file could stop the start, and a byte order mark hid the first key (`src/settings.rs`) | minor | fixed in commit 386a416 |
| F4 | Spec. The README still said `--corner` defaults to `bottom-right` (`README.md`) | minor | fixed in commit 6606383 |
| F5 | Spec (D5). The three e2e scripts left `TOASTDECK_SETTINGS_DIR` set in the caller's PowerShell session, so a later start from it used a deleted temporary folder (`scripts/`) | minor | fixed in commit 799d2ee |
| F6 | Spec. The menu shows the saved flag, not the Run value. If a save fails after the Run write, or the settings file is lost, toastdeck can start at sign-in while the item is unchecked (`src/app.rs`; `autostart::is_enabled` has no caller). Beyond the spec, which makes the file the record: read the Run value at start for the check mark | minor | proposal |
| F7 | Spec. The temporary settings file is not flushed to disk before the rename, so a power loss could leave an empty file and default settings (`src/settings.rs`). Suspected. Beyond the spec: D4 asks only for write and rename | minor | proposal |
| F8 | Standards (smell 12). Commit 8eb4990 turned `src/overlay/window.rs` from CRLF to LF line endings, so its diff shows every line | minor | accepted debt |

## Accepted debt

- F8: LF matches the other source files, and turning it back would rewrite the file a second time.
