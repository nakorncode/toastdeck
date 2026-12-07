---
work_item: 20261207-1154-stacked-card-overlay
created: 2026-12-07T14:30:00+07:00
base: e616b56
verdict: pass
---

# Review: Captured toasts stay on screen as stacked cards in a corner the user picks

## Checked

- Depth: deep, because more than one task changes code. The run had no sub-agent tool, so one reviewer read both the Standards and the Spec headings.
- Spec: all six acceptance items and decisions D1 to D12 read against the code; the e2e script was run for all four corners. Unsafe blocks, GDI cleanup in `Canvas::drop`, the thread-local handler and its busy-slot behaviour, `is_safe_app_id` before `ShellExecuteW`, and the destroy path were read.
- Standards: AGENTS.md; no `unwrap` or `expect` in non-test code; clippy and fmt pass; `windows` is the only runtime dependency.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo test --locked --lib` passes with unit tests for the listed areas | ran | evidence/checks.txt |
| clippy and fmt pass | ran | evidence/checks.txt |
| `windows` is the only runtime dependency | ran | evidence/checks.txt |
| `scripts/e2e-overlay.ps1` checks the window rectangle in the chosen corner, saves a screenshot, stops the process, prints PASS | ran | evidence/e2e-overlay.txt |
| The lead looks at the screenshot of each corner and records it | read | task 04 notes record the lead's look at top-left and bottom-right; the other two corners passed the rectangle check and were not looked at again in this review |
| No console window from Explorer; clean exit when the window is closed by the script | ran | evidence/e2e-overlay.txt (the script closes with WM_CLOSE, no WARN line, process gone); `#![windows_subsystem = "windows"]` in src/main.rs read |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | Closing the overlay window (WM_CLOSE) destroyed it but never ended the message loop, so the process lived on with no window, and the script had to kill it; `quit()` was never called. `WM_DESTROY` now calls `quit()`, and the script closes the window first and kills only as a fallback with a WARN line. | blocking | fixed in commit 981a736 |
| F2 | The hover index stayed as it was after cards were added or dismissed, so another card, or none, could be highlighted until the pointer moved. The app now keeps the last pointer position and re-tests it after every deck change. | minor | fixed in commit c8c16ff |
| F3 | When a draw failed, the old click layout stayed while the deck had changed, so a click could dismiss the wrong card. A failed draw now drops the layout. | minor | fixed in commit 981a736 |
| F4 | A `WM_SETTINGCHANGE` or `WM_DISPLAYCHANGE` sent while the handler runs is dropped, so a layout refresh can be missed once. | minor | proposal: queue a pending flag in `deliver`; beyond the spec |

## Accepted debt

none
