---
work_item: 20261207-1139-toast-capture
created: 2026-12-07T13:00:00+07:00
base: 548abb9
verdict: pass
---

# Review: Windows toast notifications are captured and queued

## Checked

- Depth: deep, because more than one task changes code. The run had no sub-agent tool, so one reviewer read both the Standards and the Spec headings.
- Spec: all five acceptance items and decisions D1 to D10 read against the code and run; threading (UI thread answers `AccessRequest`, the capture thread waits at most 10 s and polls the stop flag every 250 ms), cleanup (event token removed, thread joined on drop) and panics were read.
- Standards: AGENTS.md and GLOSSARY.md; no `unwrap` in non-test code, two documented `expect` calls only in `Capture::stop` and in a test; clippy and fmt pass.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo test --locked --lib` passes with unit tests | ran | evidence/checks.txt |
| listener tests pass on a real session, stop within 3 s | ran | evidence/checks.txt |
| `windows` is the only runtime dependency | ran | evidence/checks.txt |
| `--dump-toasts --out` writes `access` and `push` lines; e2e script works | ran | evidence/e2e-capture.txt |
| clippy and fmt pass | ran | evidence/checks.txt |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | `capture_session` built a new `Tracker` on each entry, so ids were forgotten after a retry (breaks D9), and when the first listing failed the tracker stayed unseeded so every existing toast was shown (breaks D5). Now the tracker lives in `run` and is seeded by the first successful listing. | blocking | fixed in commit 6ababa7 |
| F2 | Access revoked while a session is running is not noticed until a retry; the session keeps polling and gets empty or failed lists. | minor | proposal: re-read `access_status` every few minutes in `capture_session`; beyond the spec because no acceptance item covers it |
| F3 | `IAsyncOperation::get()` on the capture thread has no timeout, so a hung Windows call delays stop. | minor | proposal: poll the operation with a deadline; beyond the spec |

## Accepted debt

none
