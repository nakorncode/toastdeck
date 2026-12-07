---
id: 20261207-1129-rust-project-skeleton
status: active
created: 2026-12-07T11:29:19+07:00
kind: feature
---

# toastdeck builds as a light Rust project with CI, a license and a README

## Problem

The repository holds only loom's setup, a roadmap, the logo and sound files. There is no code, so no later row can start. A contributor cannot build, test or see how the project is meant to stay small.

Size: full spec, three tasks. The code task is written for a weaker implementer: every file and test is named.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | One crate named `toastdeck`, with a library target and a thin binary `toastdeck.exe` | The library lets later rows test logic without a window; one crate keeps the layout flat | assistant |
| D2 | MIT license, "Copyright (c) 2026 NakornCode" | The owner's earlier project uses the same text; MIT suits a small open-source tool | assistant |
| D3 | The runtime depends on the `windows` crate only, added by the first row that needs it; this skeleton has no runtime dependency | The owner asked for very few dependencies; see the decision record | docs/decisions/20261207-1129-runtime-dependency-policy.md |
| D4 | Rust edition 2021, `rust-version = "1.80"`, stable toolchain | A recent floor that still builds on CI's stable | assistant |
| D5 | `Cargo.lock` is committed and every command uses `--locked` | A binary crate; builds must be repeatable | assistant |
| D6 | The release profile favours size: `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true` | The app must be light | assistant |
| D7 | CI on `windows-latest` runs format check, clippy with warnings denied, tests and a release build, on pushes to `main` and on pull requests | These are the checks a contributor can also run locally | assistant |
| D8 | The binary uses the Windows GUI subsystem | The app has no console window | assistant |

Withdrawn: a Cargo workspace (no second crate yet), a third-party CI cache action (one more thing to trust).

## Acceptance

- [ ] `cargo test --locked` passes, including the smoke test in `tests/smoke.rs`
- [ ] `cargo fmt --all --check` and `cargo clippy --locked --all-targets -- -D warnings` pass
- [ ] `cargo build --release --locked` produces `target/release/toastdeck.exe`
- [ ] `cargo tree --locked --depth 1` lists only `toastdeck`: no dependency of any kind
- [ ] `.github/workflows/ci.yml` runs the four checks of D7
- [ ] `LICENSE` is the MIT text of D2 and `README.md` names the build steps, the dependency rule and the license

## Out of scope

- Any window, tray, capture or sound code
- Icons and resources (the brand row), installers and releases

## Technical shape

The library exposes the crate version as a constant and a `run` function that returns an exit code; the binary calls it and exits with that code. Tests live in `tests/`. Formatting rules sit in `rustfmt.toml` and stay near the defaults.

## Risks and unverified facts

- The CI workflow cannot be run here, only read; the same four commands are run locally by the code task.

## Provenance

- docs/decisions/20261207-1129-runtime-dependency-policy.md
