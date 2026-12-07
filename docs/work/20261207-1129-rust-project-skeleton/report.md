---
work_item: 20261207-1129-rust-project-skeleton
created: 2026-12-07T11:31:59+07:00
---

# Report: toastdeck builds as a light Rust project with CI, a license and a README

## Result

toastdeck is now a small Rust project that builds, tests and lints clean, with no dependency of any kind yet. It has an MIT license, a README and a CI workflow for GitHub. The workflow has not run, because the repository has no remote yet. Nothing visible exists so far: the program starts and exits.

## Try it

1. In the repository folder run `cargo test --locked` and see 2 tests pass.
2. Run `cargo build --release --locked` and see `target\release\toastdeck.exe` (about 105 KB).
3. Run `cargo tree --locked --depth 1` and see only `toastdeck`.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo test --locked` passes incl. `tests/smoke.rs` | ran | evidence/task-01.md |
| fmt check and clippy `-D warnings` pass | ran | evidence/task-01.md |
| `cargo build --release --locked` produces `toastdeck.exe` | ran | evidence/task-01.md |
| `cargo tree --locked --depth 1` lists only `toastdeck` | ran | evidence/task-01.md |
| `ci.yml` runs the four checks of D7 | read | ci.yml read: job `check` on windows-latest, push to main and pull_request, `contents: read`, only `actions/checkout@v4` |
| `LICENSE` is MIT of D2; README names build steps, dependency rule, license | read | LICENSE text and README read; sound notice files referenced by README exist |

## Unsure choices

None.

## Undo

Revert the commits of this work item, newest first. `git log --oneline` shows them: `feat: add Rust crate skeleton`, `docs: add README`, `chore: add CI workflow` and `docs: add work item 20261207-1129-rust-project-skeleton`.

## Needs you

- The CI workflow only runs once the repository is on GitHub: create the remote and push `main` yourself (no push was made).
- If the default branch there is not `main`, edit the `branches` list in `.github/workflows/loom.yml` and `ci.yml`.

## Lessons

None.
