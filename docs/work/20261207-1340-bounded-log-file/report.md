---
work_item: 20261207-1340-bounded-log-file
created: 2026-12-07T13:46:58+07:00
---

# Report: A small log file that cannot grow without limit

## Result

toastdeck now writes its starts, stops, notification access changes, errors and crash locations to toastdeck.log in its settings folder. The file stays under 64 KiB with one older copy, and notification content is never written.

## Try it

1. Run `cargo run --release`, then choose Quit in the tray menu. 2. Open `%APPDATA%\toastdeck\toastdeck.log`.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `logfile` tests prove format, rotation, bound and fallback | ran | evidence/task-01.md |
| `scripts/e2e-tray.ps1` finds a start and a stop line | ran | evidence/e2e-tray.txt |
| The README says where the log is, what it holds and how large it gets | read | Read the `## Log` section against `src/logfile.rs` and `src/app.rs` |

## Unsure choices

None.

## Undo

Revert with `git revert` the commits of this work item on main, newest first. Log files already written can be deleted by hand.

## Needs you

Nothing to decide. Known limits from the review: a Windows shutdown or sign-out writes no stopped line, and a crash inside a library logs the path from the build machine.

## Lessons

A repeated error must be logged once, or a polling loop pushes the useful lines out. Log where a panic happened, never its message.
