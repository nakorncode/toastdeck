---
id: 02
status: open
blocked_by: [01]
owns: [src/autostart.rs, src/lib.rs, Cargo.toml, Cargo.lock]
verify: cargo test --locked --lib autostart::
test_first: true
---

# Start with Windows and process priority

## Goal

`autostart` writes and removes the per-user Run value and sets the process priority class, so the app can start with Windows and optionally run at high priority.

## Acceptance

- [ ] `cargo test --locked --lib autostart::` passes with every test named below
- [ ] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass
- [ ] No test writes to `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. `src/lib.rs` gains `pub mod autostart;`. `Cargo.toml` gains `windows` features only (for example `Win32_System_Registry`), no new crate.

`src/autostart.rs` public items:

- `pub const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";` and `pub const VALUE_NAME: &str = "toastdeck";`
- `pub fn run_value(exe: &Path) -> String`: the path wrapped in double quotes (a path never contains a double quote on Windows); pure.
- `pub fn set_enabled(enabled: bool) -> std::io::Result<()>`: with `enabled`, writes `run_value(std::env::current_exe()?)` as `REG_SZ` under `HKCU\RUN_KEY`; without, deletes the value and treats "not found" as success. It calls `pub fn set_enabled_at(subkey: &str, name: &str, value: Option<&str>) -> std::io::Result<()>` (`Some` writes, `None` deletes), which tests call with a private subkey.
- `pub fn is_enabled() -> bool`, calling `pub fn read_at(subkey: &str, name: &str) -> Option<String>`.
- `pub fn apply_priority(high: bool)`: `SetPriorityClass(GetCurrentProcess(), HIGH_PRIORITY_CLASS)` when `high`, falling back to `ABOVE_NORMAL_PRIORITY_CLASS` when that fails; `NORMAL_PRIORITY_CLASS` when not `high`. It returns nothing and never panics. `pub fn priority_class() -> u32` returns `GetPriorityClass(GetCurrentProcess())`.
- No `unwrap` or `expect` in non-test code; every registry handle is closed on every path (a small guard type with `Drop`); small `unsafe` blocks with a SAFETY comment.

Tests: pure: `run_value_quotes_the_path`, `run_value_keeps_spaces`. Registry, on a private key `Software\toastdeck-test\<process id>-<test name>` that the test creates and deletes at the end (and deletes first if left over): `write_then_read_round_trips`, `delete_removes_the_value`, `delete_of_a_missing_value_succeeds`, `read_of_a_missing_value_is_none`. Priority: `priority_goes_up_then_back_to_normal` (call `apply_priority(true)`, expect `ABOVE_NORMAL_PRIORITY_CLASS` or `HIGH_PRIORITY_CLASS`; call `apply_priority(false)`, expect `NORMAL_PRIORITY_CLASS`; run this test last by restoring in all cases; the test binary shares one process, so the test must restore normal priority even on failure).

## Evidence

