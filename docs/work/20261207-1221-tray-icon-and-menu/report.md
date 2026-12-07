---
work_item: 20261207-1221-tray-icon-and-menu
created: 2026-12-07T12:33:45+07:00
---

# Report: A tray icon with a menu to retry capture, clear all cards and quit

## Result

The app now has a tray icon (the brand icon) with a menu: Retry notification access, Clear all and Quit; a click opens it, the tooltip shows the card count, and the icon returns after Explorer restarts. Quit ends the app and removes the icon. A second normal start exits at once. The review passed after one small fix against a nested menu.

## Try it

1. Run `target\debug\toastdeck.exe`, find the icon in the tray and click it; the menu opens.
2. Run `powershell -File scripts/e2e-tray.ps1` and expect PASS.
3. Start a second copy and see that it exits at once.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo test --locked --lib` passes with the unit tests named | ran | evidence/task-03.md |
| clippy with `-D warnings` and `cargo fmt --check` pass | ran | evidence/task-03.md |
| `cargo tree` lists `windows` as the only runtime dependency | ran | evidence/cargo-tree.txt |
| `scripts/e2e-tray.ps1` prints PASS | ran | evidence/e2e-tray.txt |
| After the process ends the icon is gone | ran | evidence/e2e-tray.txt |

## Unsure choices

None.

## Undo

Revert the commits of this work item from the newest one back to the first; they are listed in the report and on the branch loom/20261207-1221-tray-icon-and-menu.

## Needs you

- You: open the tray menu by hand once; the script cannot click it. Settings will join the menu in the settings row.
- Nothing else; no remote exists, so nothing was pushed.

## Lessons

- A tray icon is easy to test through WM_COMMAND, but the popup itself needs a human click.
- A named mutex is a small and reliable single-instance guard.
