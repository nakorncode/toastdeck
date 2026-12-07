---
work_item: 20261207-1139-toast-capture
created: 2026-12-07T11:53:44+07:00
---

# Report: Windows toast notifications are captured and queued

## Result

Toast capture now works end to end without a window: a capture thread reads Windows notifications through UserNotificationListener, queues them in a bounded deck through a mailbox, and never loses or repeats a toast. `toastdeck --dump-toasts` prints each access change and captured toast, and the e2e script showed a real toast being captured. The review passed after one fix to the seen-id tracker.

## Try it

1. Run `powershell -File scripts/e2e-capture.ps1` and expect PASS (or NEEDS-ACCESS with the access label).
2. Run `target\debug\toastdeck.exe --dump-toasts`, send yourself a toast, and watch a `push` line appear.
3. Run `cargo test --locked`.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo test --locked --lib` passes with unit tests | ran | evidence/checks.txt |
| listener tests pass on a real session, stop within 3 s | ran | evidence/checks.txt |
| `windows` is the only runtime dependency | ran | evidence/checks.txt |
| `--dump-toasts --out` writes `access` and `push` lines; e2e script works | ran | evidence/e2e-capture.txt |
| clippy and fmt pass | ran | evidence/checks.txt |

## Unsure choices

None.

## Undo

Revert the commits of this work item from the newest one back to the first; they are listed in the report and on the branch loom/20261207-1139-toast-capture.

## Needs you

- You (only if the e2e prints NEEDS-ACCESS): turn on notification access for toastdeck in Windows Settings, then rerun scripts/e2e-capture.ps1.
- Nothing else; no remote exists, so nothing was pushed.

## Lessons

- A tracker that outlives capture sessions is needed so a retry never re-shows old toasts.
- The loom verify demands a red run first, so a test-first task has to record a failing run.
