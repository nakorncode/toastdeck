---
id: 01
status: done
blocked_by: []
owns: [src/logfile.rs, src/lib.rs, src/app.rs, Cargo.toml, Cargo.lock, scripts/e2e-tray.ps1, README.md]
verify: cargo test --locked --lib logfile
test_first: true
---

# The log module, its use in the app, and the checks

## Goal

toastdeck writes a bounded log of its own events.

## Acceptance

- [x] The `logfile` tests pass, and failed before the functions were written.
- [x] The application logs the events of decision D5 and nothing about notification content.
- [x] `scripts/e2e-tray.ps1` passes and checks the start and stop lines.
- [x] The README describes the log.
- [x] `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings` and
  `cargo test --locked` pass.

## Notes

### `src/logfile.rs` (new, `pub mod logfile;` in `src/lib.rs`, doc comments on every item)

```rust
pub const LOG_FILE: &str = "toastdeck.log";
pub const OLD_LOG_FILE: &str = "toastdeck.log.1";
pub const MAX_BYTES: u64 = 64 * 1024;
pub const MAX_LINE_BYTES: usize = 512;

#[derive(Clone, Copy, Debug)]
pub struct Stamp { pub year: u16, pub month: u16, pub day: u16, pub hour: u16, pub minute: u16, pub second: u16 }

/// "YYYY-MM-DD HH:MM:SS message\n"
pub fn format_line(stamp: Stamp, message: &str) -> String;
/// Appends `line` to `dir/LOG_FILE`, creating `dir`.
pub fn append_to(dir: &Path, line: &str, max_bytes: u64) -> io::Result<()>;
/// Appends `message` with the local time to the log in `crate::settings::settings_dir()`.
pub fn write(message: &str);
/// Adds a panic hook that logs the source location, then runs the previous hook.
pub fn log_panics();
```

- `format_line`: two-digit month, day, hour, minute, second; every `char::is_control` character of the
  message becomes one space; the whole line, newline included, is at most `MAX_LINE_BYTES` bytes, cut
  on a character boundary, and always ends with `\n`.
- `append_to`: let `size` be the current file length (0 when missing). When `size > 0` and
  `size + line.len() > max_bytes`, rename `LOG_FILE` to `OLD_LOG_FILE` (`fs::rename` replaces an
  existing file); when the rename fails, truncate `LOG_FILE`. Then open with create and append and
  write the line with one `write_all`.
- `write`: `GetLocalTime` from `windows::Win32::System::SystemInformation` (add the Cargo feature
  `Win32_System_SystemInformation`), then `append_to(.., MAX_BYTES)`. No folder or any error: do
  nothing. Never print and never panic.
- `log_panics`: `std::panic::take_hook` and `set_hook`; log `"panic at <file>:<line>"` from
  `info.location()` (or `"panic at an unknown place"`). Do NOT log the panic message or payload.

Tests in the module use a unique temporary folder per test (see the `Scratch` guard in the tests of
`src/settings.rs`); never call `write` or `log_panics` in a test. Cover: the exact format with
zero padding; control characters replaced; a long multi-byte message cut within 512 bytes on a
character boundary; append creates the folder and appends twice; rotation moves the full file to the
old name and replaces an earlier old file; after many appends with a small limit both files stay at or
under the limit; with a directory in place of `OLD_LOG_FILE` the current file is emptied and stays at
or under the limit.

Test first: write the tests with the four functions as `todo!()`, then record the red run with
`node .claude/skills/loom-implement/scripts/loom.mjs verify 20261207-1340-bounded-log-file 01 --red`
and only then write the code.

### `src/app.rs`

- Add `fn report(message: &str)` that does `eprintln!("toastdeck: {message}")` and
  `logfile::write(message)`; use it at the five places that now call `eprintln!`.
- In `run`, after the single-instance check: `logfile::log_panics();` then log
  `format!("started, version {}", crate::VERSION)`, with ` (demo)` appended for a demo run. A second
  copy that returns early logs nothing.
- Before every return of `run` after that point, and at its normal end, log `"stopped"` (the overlay
  failure return logs its error first).
- Access changes: in `handle`, `UiMessage::Wake`, when `access_of(&event)` gives a value different
  from `app.access`, log `"notification access: <allowed|denied|unspecified|unavailable>"`. Put the
  names in a pure `pub fn access_name(access: CaptureAccess) -> &'static str` with a unit test.
- Access errors: the capture thread asks again every 1.5 s, so log an error only when its text differs
  from the last one logged. Add `last_access_error: Option<String>` to `App` and a pure
  `pub fn is_new_error(last: &mut Option<String>, answer: &Result<CaptureAccess, String>) -> bool`
  with a unit test: true for an `Err` whose text differs from `last` (and stores it); false for the same
  text; an `Ok` clears `last` and returns false. Wrap the `read_or_request_access` closure passed to
  `apply_event` so that a new error goes to `report`.
- Never log a toast, its app name, title, body or id.

### `scripts/e2e-tray.ps1`

After the app has exited (step 9) and before returning PASS, read
`Join-Path $env:TOASTDECK_SETTINGS_DIR 'toastdeck.log'` and return a `FAIL` line when it is missing or
has no line matching ` started, version ` or no line matching ` stopped$`.

### `README.md`

Add a short `## Log` section after `## Settings`: the file is `toastdeck.log` in the settings folder;
it records starts, stops, notification access changes and errors, never notification content; it stays
under 64 KiB and one older file `toastdeck.log.1` is kept.

## Evidence

```text
$ cargo test --locked --lib logfile

running 7 tests
test logfile::tests::format_line_replaces_control_characters_with_spaces ... FAILED
test logfile::tests::format_line_cuts_a_long_multibyte_message_on_a_character_boundary ... FAILED
test logfile::tests::format_line_uses_zero_padded_fields ... FAILED
test logfile::tests::many_lines_keep_both_files_within_the_limit ... FAILED
test logfile::tests::append_creates_the_folder_and_appends_twice ... FAILED
test logfile::tests::a_failed_rename_empties_the_current_file ... FAILED
test logfile::tests::rotation_moves_the_full_file_and_replaces_an_older_one ... FAILED

failures:

---- logfile::tests::format_line_replaces_control_characters_with_spaces stdout ----

thread 'logfile::tests::format_line_replaces_control_characters_with_spaces' (24476) panicked at src\logfile.rs:40:5:
not yet implemented

---- logfile::tests::format_line_cuts_a_long_multibyte_message_on_a_character_boundary stdout ----

thread 'logfile::tests::format_line_cuts_a_long_multibyte_message_on_a_character_boundary' (22096) panicked at src\logfile.rs:40:5:
not yet implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- logfile::tests::format_line_uses_zero_padded_fields stdout ----

thread 'logfile::tests::format_line_uses_zero_padded_fields' (3420) panicked at src\logfile.rs:40:5:
not yet implemented

---- logfile::tests::many_lines_keep_both_files_within_the_limit stdout ----

thread 'logfile::tests::many_lines_keep_both_files_within_the_limit' (20436) panicked at src\logfile.rs:40:5:
not yet implemented

---- logfile::tests::append_creates_the_folder_and_appends_twice stdout ----

thread 'logfile::tests::append_creates_the_folder_and_appends_twice' (20568) panicked at src\logfile.rs:49:5:
not yet implemented

---- logfile::tests::a_failed_rename_empties_the_current_file stdout ----

thread 'logfile::tests::a_failed_rename_empties_the_current_file' (20180) panicked at src\logfile.rs:49:5:
not yet implemented

---- logfile::tests::rotation_moves_the_full_file_and_replaces_an_older_one stdout ----

thread 'logfile::tests::rotation_moves_the_full_file_and_replaces_an_older_one' (22556) panicked at src\logfile.rs:49:5:
not yet implemented


failures:
    logfile::tests::a_failed_rename_empties_the_current_file
    logfile::tests::append_creates_the_folder_and_appends_twice
    logfile::tests::format_line_cuts_a_long_multibyte_message_on_a_character_boundary
    logfile::tests::format_line_replaces_control_characters_with_spaces
    logfile::tests::format_line_uses_zero_padded_fields
    logfile::tests::many_lines_keep_both_files_within_the_limit
    logfile::tests::rotation_moves_the_full_file_and_replaces_an_older_one

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 203 filtered out; finished in 0.00s

   Compiling proc-macro2 v1.0.107
   Compiling quote v1.0.47
   Compiling unicode-ident v1.0.27
   Compiling windows-link v0.1.3
   Compiling serde_core v1.0.229
   Compiling winnow v1.0.5
   Compiling version_check v0.9.5
   Compiling windows-strings v0.4.2
   Compiling windows-result v0.3.4
   Compiling windows-threading v0.1.0
   Compiling toml_parser v1.1.7+spec-1.1.0
   Compiling syn v2.0.119
   Compiling serde_spanned v1.1.3
   Compiling toml_datetime v1.1.3+spec-1.1.0
   Compiling toml v1.2.3+spec-1.1.0
   Compiling winresource v0.1.34
   Compiling windows-interface v0.59.3
   Compiling windows-implement v0.60.2
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1340-bounded-log-file)
   Compiling windows-core v0.61.2
   Compiling windows-numerics v0.2.0
   Compiling windows-future v0.2.1
   Compiling windows-collections v0.2.0
   Compiling windows v0.61.3
warning: unused variable: `stamp`
  --> src\logfile.rs:39:20
   |
39 | pub fn format_line(stamp: Stamp, message: &str) -> String {
   |                    ^^^^^ help: if this is intentional, prefix it with an underscore: `_stamp`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `message`
  --> src\logfile.rs:39:34
   |
39 | pub fn format_line(stamp: Stamp, message: &str) -> String {
   |                                  ^^^^^^^ help: if this is intentional, prefix it with an underscore: `_message`

warning: unused variable: `dir`
  --> src\logfile.rs:48:18
   |
48 | pub fn append_to(dir: &Path, line: &str, max_bytes: u64) -> io::Result<()> {
   |                  ^^^ help: if this is intentional, prefix it with an underscore: `_dir`

warning: unused variable: `line`
  --> src\logfile.rs:48:30
   |
48 | pub fn append_to(dir: &Path, line: &str, max_bytes: u64) -> io::Result<()> {
   |                              ^^^^ help: if this is intentional, prefix it with an underscore: `_line`

warning: unused variable: `max_bytes`
  --> src\logfile.rs:48:42
   |
48 | pub fn append_to(dir: &Path, line: &str, max_bytes: u64) -> io::Result<()> {
   |                                          ^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_max_bytes`

warning: unused variable: `message`
  --> src\logfile.rs:56:14
   |
56 | pub fn write(message: &str) {
   |              ^^^^^^^ help: if this is intentional, prefix it with an underscore: `_message`

warning: `toastdeck` (lib test) generated 6 warnings (run `cargo fix --lib -p toastdeck --tests` to apply 6 suggestions)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 32.20s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-bb89903d31c37def.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib logfile

running 7 tests
test logfile::tests::format_line_replaces_control_characters_with_spaces ... ok
test logfile::tests::format_line_uses_zero_padded_fields ... ok
test logfile::tests::format_line_cuts_a_long_multibyte_message_on_a_character_boundary ... ok
test logfile::tests::append_creates_the_folder_and_appends_twice ... ok
test logfile::tests::a_failed_rename_empties_the_current_file ... ok
test logfile::tests::rotation_moves_the_full_file_and_replaces_an_older_one ... ok
test logfile::tests::many_lines_keep_both_files_within_the_limit ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 205 filtered out; finished in 0.28s

   Compiling windows v0.61.3
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1340-bounded-log-file)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 18.93s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-69f2f37b9ee6ff46.exe)
exit 0
```
