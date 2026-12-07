---
work_item: 20261207-1340-bounded-log-file
created: 2026-12-07T13:47:00+07:00
base: 16c5e4ffb5688aaf13721726b6100bca2278607c
verdict: pass
---

# Review: A small log file that cannot grow without limit

## Checked

- Depth: light. One task changes code, and the diff adds no auth, data handling, migration or payment path.
- Spec: the three acceptance items and D1 to D7. Every logged message was traced to its source: none carries a toast, app name, title or body, and the Windows and I/O error texts carry no user path. The size bound, repeated errors, access change logging and the panic hook were read; no panic was forced.
- Standards: `AGENTS.md`, `GLOSSARY.md` and the smell baseline. `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and `node .loom/validate.mjs check` pass.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `logfile` tests prove format, rotation, bound and fallback | ran | task 01 |
| `scripts/e2e-tray.ps1` finds a start and a stop line | ran | evidence/e2e-tray.txt |
| The README says where the log is, what it holds and how large it gets | read | Read the `## Log` section against `src/logfile.rs` and `src/app.rs` |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | Spec. `src/logfile.rs` `log_panics`: a panic located in a dependency crate logs the absolute path of the Cargo registry on the build machine, which includes the builder's Windows user name (the built programs hold these paths). D6 allows the source location, so this is beyond the spec. Proposal: log only the part after `registry\src\<index>\`. | minor | proposal |
| F2 | Spec. `src/overlay/window.rs` does not handle `WM_ENDSESSION`, so a Windows shutdown or sign-out leaves no `stopped` line. The file is owned by no task. Proposal: log `stopped` when the session ends. | minor | proposal |
| F3 | Spec. `src/logfile.rs` `append_to` has no lock between writers (a panic on another thread, or a `--demo` run beside the normal one). Writers that race can pass 64 KiB by a line each, or rotate twice and lose the older file. | minor | accepted debt |
| F4 | Spec. `src/lib.rs` reports a bad command line on standard error only, not in the log (D5). | minor | accepted debt |

## Accepted debt

- F3: the window is very small and the next rotation restores the bound; a lock across processes costs more than it protects.
- F4: the message quotes the arguments, which can hold a user path, and the task limits logging to the application's own reports.
