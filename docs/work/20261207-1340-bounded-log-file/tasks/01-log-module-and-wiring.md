---
id: 01
status: open
blocked_by: []
owns: [src/logfile.rs, src/lib.rs, src/app.rs, Cargo.toml, Cargo.lock, scripts/e2e-tray.ps1, README.md]
verify: cargo test --locked --lib logfile
test_first: true
---

# The log module, its use in the app, and the checks

## Goal

toastdeck writes a bounded log of its own events.

## Acceptance

- [ ] The `logfile` tests pass, and failed before the functions were written.
- [ ] The application logs the events of decision D5 and nothing about notification content.
- [ ] `scripts/e2e-tray.ps1` passes and checks the start and stop lines.
- [ ] The README describes the log.
- [ ] `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings` and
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
