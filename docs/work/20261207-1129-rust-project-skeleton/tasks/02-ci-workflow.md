---
id: 02
status: done
blocked_by: []
owns: [.github/workflows/ci.yml]
verify: none
test_first: false
---

# CI runs format, lint, test and release build

## Goal

Pushes to `main` and pull requests run the four checks a contributor can run locally, on `windows-latest`.

## Acceptance

- [x] `.github/workflows/ci.yml` has one job `check` on `windows-latest` with the steps: checkout, rustup update with the `rustfmt` and `clippy` components, `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --release --locked`
- [x] The workflow triggers on `push` to `main` and on `pull_request`, and asks for `contents: read` permission only
- [x] It uses `actions/checkout@v4` and no other third-party action

## Notes

The file must not touch `.github/workflows/loom.yml`. Use `rustup update stable --no-self-update` and `rustup component add rustfmt clippy` as `run` steps. The file cannot be run here; the review reads it.

## Evidence

No per-task run; the review's full check proves this task.

