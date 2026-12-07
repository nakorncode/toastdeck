---
work_item: 20261207-1154-stacked-card-overlay
created: 2026-12-07T12:21:01+07:00
---

# Report: Captured toasts stay on screen as stacked cards in a corner the user picks

## Result

Captured toasts now stay on screen as stacked cards in a corner picked with `--corner` (default bottom-right). One transparent topmost window, drawn with Direct2D, shows a header with the count and a Clear all button, and cards with sender, title and trimmed body; close buttons and clicks dismiss cards. `--demo` shows sample cards. The review passed after fixes for a message loop that never ended, a stale hover and a stale click layout.

## Try it

1. Run `target\debug\toastdeck.exe --demo --corner top-left` and look at the cards; stop it from Task Manager (the tray row adds Quit).
2. Click a close button and Clear all; the cards go away.
3. Run `powershell -File scripts/e2e-overlay.ps1 -All` and expect PASS for four corners.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo test --locked --lib` passes with unit tests for the listed areas | ran | evidence/checks.txt |
| clippy and fmt pass | ran | evidence/checks.txt |
| `windows` is the only runtime dependency | ran | evidence/checks.txt |
| `scripts/e2e-overlay.ps1` checks the window rectangle in the chosen corner, saves a screenshot, stops the process, prints PASS | ran | evidence/e2e-overlay.txt |
| The lead looks at the screenshot of each corner and records it | read | task 04 notes record the lead's look at top-left and bottom-right; the other two corners passed the rectangle check and were not looked at again in this review |
| No console window from Explorer; clean exit when the window is closed by the script | ran | evidence/e2e-overlay.txt (the script closes with WM_CLOSE, no WARN line, process gone); `#![windows_subsystem = "windows"]` in src/main.rs read |

## Unsure choices

- D7: Clicking the close button dismisses the card; clicking elsewhere on a card dismisses it and then tries to open the sending app from its application id
Low: clicking a card could open the wrong thing or nothing; changing it is a small edit in `app::action_for_hit`.

## Undo

Revert the commits of this work item from the newest one back to the first; they are listed in the report and on the branch loom/20261207-1154-stacked-card-overlay.

## Needs you

- You: check the look of the cards on your own screen, and say whether a click on a card should open the sending app (decision D7 is proposed).
- Nothing else; no remote exists, so nothing was pushed.

## Lessons

- A pixel diff cannot test an overlay on a changing screen; the window rectangle can.
- The header has no backdrop and is hard to read on a busy picture; the polish row should fix it.
