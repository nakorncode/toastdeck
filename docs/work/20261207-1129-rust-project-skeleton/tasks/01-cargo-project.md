---
id: 01
status: done
blocked_by: []
owns: [Cargo.toml, Cargo.lock, rustfmt.toml, src, tests, LICENSE, .gitignore]
verify: cargo test --locked --test smoke
test_first: true
---

# A Rust crate that builds, tests and lints clean

## Goal

The repository root holds a crate named `toastdeck` with a library, a thin Windows GUI binary, a smoke test, the MIT license and a `.gitignore` that ignores build output.

## Acceptance

- [x] `cargo test --locked --test smoke` passes
- [x] `cargo fmt --all --check` passes
- [x] `cargo clippy --locked --all-targets -- -D warnings` passes
- [x] `cargo build --release --locked` produces `target/release/toastdeck.exe`
- [x] `cargo tree --locked --depth 1` prints only `toastdeck v0.1.0`
- [x] `git check-ignore target` prints `target`

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'` in every shell before running cargo, so builds share one target folder. Do not add any dependency.

Write exactly these files.

`Cargo.toml`:
- `[package]`: `name = "toastdeck"`, `version = "0.1.0"`, `edition = "2021"`, `rust-version = "1.80"`, `description = "Persistent Windows toast notifications you cannot miss."`, `license = "MIT"`, `authors = ["NakornCode"]`, `publish = false`.
- `[lib]`: `name = "toastdeck"`, `path = "src/lib.rs"`.
- `[[bin]]`: `name = "toastdeck"`, `path = "src/main.rs"`.
- No `[dependencies]` entries.
- `[profile.release]`: `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.

`src/lib.rs`: a doc comment line `//! toastdeck keeps Windows toast notifications on screen until you dismiss them.`, then `pub const VERSION: &str = env!("CARGO_PKG_VERSION");` and `pub fn run() -> i32 { 0 }` with a doc comment saying it returns the process exit code.

`src/main.rs`: first line `#![windows_subsystem = "windows"]`, then `fn main() { std::process::exit(toastdeck::run()); }`.

`tests/smoke.rs`: one test `version_matches_manifest` asserting `toastdeck::VERSION == env!("CARGO_PKG_VERSION")`, and one test `run_exits_zero` asserting `toastdeck::run() == 0`.

`rustfmt.toml`: one line `edition = "2021"`.

`LICENSE`: the MIT license text with the line `Copyright (c) 2026 NakornCode`. The standard MIT text; the permission paragraph and the warranty paragraph unchanged.

`.gitignore`: keep the existing two lines (`.loom/worktrees/`, `.loom/merge.lock`) and add `/target`.

Run `cargo generate-lockfile` so that `Cargo.lock` exists, then run `cargo fmt --all` before the checks. Commit nothing; the lead commits.

## Evidence

```text
$ cargo test --locked --test smoke
error: could not find `Cargo.toml` in `G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1129-rust-project-skeleton` or any parent directory
exit 101
```

```text
$ cargo test --locked --test smoke

running 2 tests
test run_exits_zero ... ok
test version_matches_manifest ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1129-rust-project-skeleton)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.29s
     Running tests\smoke.rs (G:/NakornCode/git/toastdeck/target\debug\deps\smoke-d4f1bc083c0fef4b.exe)
exit 0
```

