---
id: 02
status: done
blocked_by: [01]
owns: [src/autostart.rs, src/lib.rs, Cargo.toml, Cargo.lock]
verify: cargo test --locked --lib autostart::
test_first: true
---

# Start with Windows and process priority

## Goal

`autostart` writes and removes the per-user Run value and sets the process priority class, so the app can start with Windows and optionally run at high priority.

## Acceptance

- [x] `cargo test --locked --lib autostart::` passes with every test named below
- [x] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass
- [x] No test writes to `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`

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

```text
$ cargo test --locked --lib autostart::

running 7 tests
test autostart::tests::run_value_keeps_spaces ... FAILED
test autostart::tests::run_value_quotes_the_path ... FAILED
test autostart::tests::priority_goes_up_then_back_to_normal ... FAILED
test autostart::tests::delete_of_a_missing_value_succeeds ... FAILED
test autostart::tests::write_then_read_round_trips ... FAILED
test autostart::tests::read_of_a_missing_value_is_none ... FAILED
test autostart::tests::delete_removes_the_value ... FAILED

failures:

---- autostart::tests::run_value_keeps_spaces stdout ----

thread 'autostart::tests::run_value_keeps_spaces' (20844) panicked at src\autostart.rs:19:5:
not yet implemented: run_value

---- autostart::tests::run_value_quotes_the_path stdout ----

thread 'autostart::tests::run_value_quotes_the_path' (18832) panicked at src\autostart.rs:19:5:
not yet implemented: run_value
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- autostart::tests::priority_goes_up_then_back_to_normal stdout ----

thread 'autostart::tests::priority_goes_up_then_back_to_normal' (12888) panicked at src\autostart.rs:47:5:
not yet implemented: apply_priority

---- autostart::tests::delete_of_a_missing_value_succeeds stdout ----

thread 'autostart::tests::delete_of_a_missing_value_succeeds' (21560) panicked at src\autostart.rs:30:5:
not yet implemented: set_enabled_at

---- autostart::tests::write_then_read_round_trips stdout ----

thread 'autostart::tests::write_then_read_round_trips' (15388) panicked at src\autostart.rs:30:5:
not yet implemented: set_enabled_at

---- autostart::tests::read_of_a_missing_value_is_none stdout ----

thread 'autostart::tests::read_of_a_missing_value_is_none' (2100) panicked at src\autostart.rs:41:5:
not yet implemented: read_at

---- autostart::tests::delete_removes_the_value stdout ----

thread 'autostart::tests::delete_removes_the_value' (23212) panicked at src\autostart.rs:30:5:
not yet implemented: set_enabled_at


failures:
    autostart::tests::delete_of_a_missing_value_succeeds
    autostart::tests::delete_removes_the_value
    autostart::tests::priority_goes_up_then_back_to_normal
    autostart::tests::read_of_a_missing_value_is_none
    autostart::tests::run_value_keeps_spaces
    autostart::tests::run_value_quotes_the_path
    autostart::tests::write_then_read_round_trips

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 125 filtered out; finished in 0.00s

   Compiling windows v0.61.3
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1234-settings-in-the-tray-menu)
warning: unused import: `windows::Win32::System::Registry::HKEY`
 --> src\autostart.rs:9:5
  |
9 | use windows::Win32::System::Registry::HKEY;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `exe`
  --> src\autostart.rs:18:18
   |
18 | pub fn run_value(exe: &Path) -> String {
   |                  ^^^ help: if this is intentional, prefix it with an underscore: `_exe`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `enabled`
  --> src\autostart.rs:23:20
   |
23 | pub fn set_enabled(enabled: bool) -> std::io::Result<()> {
   |                    ^^^^^^^ help: if this is intentional, prefix it with an underscore: `_enabled`

warning: unused variable: `subkey`
  --> src\autostart.rs:29:23
   |
29 | pub fn set_enabled_at(subkey: &str, name: &str, value: Option<&str>) -> std::io::Result<()> {
   |                       ^^^^^^ help: if this is intentional, prefix it with an underscore: `_subkey`

warning: unused variable: `name`
  --> src\autostart.rs:29:37
   |
29 | pub fn set_enabled_at(subkey: &str, name: &str, value: Option<&str>) -> std::io::Result<()> {
   |                                     ^^^^ help: if this is intentional, prefix it with an underscore: `_name`

warning: unused variable: `value`
  --> src\autostart.rs:29:49
   |
29 | pub fn set_enabled_at(subkey: &str, name: &str, value: Option<&str>) -> std::io::Result<()> {
   |                                                 ^^^^^ help: if this is intentional, prefix it with an underscore: `_value`

warning: unused variable: `subkey`
  --> src\autostart.rs:40:16
   |
40 | pub fn read_at(subkey: &str, name: &str) -> Option<String> {
   |                ^^^^^^ help: if this is intentional, prefix it with an underscore: `_subkey`

warning: unused variable: `name`
  --> src\autostart.rs:40:30
   |
40 | pub fn read_at(subkey: &str, name: &str) -> Option<String> {
   |                              ^^^^ help: if this is intentional, prefix it with an underscore: `_name`

warning: unused variable: `high`
  --> src\autostart.rs:46:23
   |
46 | pub fn apply_priority(high: bool) {
   |                       ^^^^ help: if this is intentional, prefix it with an underscore: `_high`

warning: `toastdeck` (lib test) generated 9 warnings (run `cargo fix --lib -p toastdeck --tests` to apply 9 suggestions)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 18.33s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-2f842895c55c9f30.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib autostart::

running 7 tests
test autostart::tests::run_value_keeps_spaces ... ok
test autostart::tests::run_value_quotes_the_path ... ok
test autostart::tests::delete_of_a_missing_value_succeeds ... ok
test autostart::tests::read_of_a_missing_value_is_none ... ok
test autostart::tests::priority_goes_up_then_back_to_normal ... ok
test autostart::tests::write_then_read_round_trips ... ok
test autostart::tests::delete_removes_the_value ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 125 filtered out; finished in 0.00s

    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-2f842895c55c9f30.exe)
exit 0
```

