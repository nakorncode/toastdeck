---
work_item: 20261207-1234-settings-in-the-tray-menu
created: 2026-12-07T12:54:06+07:00
---

# Report: Settings: start with Windows, high priority, card duration, sound and corner, kept between runs

## Result

The tray menu now has a Settings submenu: Start with Windows, High priority, Play sound, Card duration and Screen corner. Choices apply at once, are saved to a small text file and are restored at the next start; cards expire after the chosen time (default: until dismissed). The review passed after fixes for the corner flag, a demo run rewriting the autostart path, and a huge or BOM-marked settings file.

## Try it

1. Run `target\debug\toastdeck.exe --demo`, open the tray menu, Settings, and pick another corner and a card duration of 10 seconds.
2. Quit and start again; the corner is kept.
3. Run `powershell -File scripts/e2e-settings.ps1` and expect PASS.
4. Turn on Start with Windows, sign out and in, and check that toastdeck starts.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo test --locked --lib` passes with the named unit tests | ran | evidence/checks.txt |
| clippy and fmt pass | ran | evidence/checks.txt |
| `windows` is the only runtime dependency | ran | evidence/checks.txt |
| `scripts/e2e-settings.ps1` shows save, restore and expiry | ran | evidence/e2e.txt |
| The real Run key and settings file are not touched by any test or script | read | Registry tests write only under a private test key; no test calls `set_enabled` or `settings::save`; every script that starts the app normally or with `--demo` sets a temporary settings folder and never sends id 1004; `e2e-capture.ps1` uses `--dump-toasts`, which loads no settings. The machine state in evidence/e2e.txt agrees |

## Unsure choices

None.

## Undo

Revert the commits of this work item from the newest one back to the first; they are listed in the report and on the branch loom/20261207-1234-settings-in-the-tray-menu. If Start with Windows was turned on, turn it off first so the Run value is removed.

## Needs you

- You: confirm that Start with Windows really starts the app at sign-in; no test touched the real Run key.
- The sound setting is stored only; the sound row makes it audible.
- No remote exists, so nothing was pushed.

## Lessons

- A developer flag must not rewrite machine state such as the autostart path.
- Tests of settings and the registry need their own folder and key so they cannot touch the owner's real ones.
