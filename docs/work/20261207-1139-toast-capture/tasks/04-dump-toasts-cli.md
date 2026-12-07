---
id: 04
status: open
blocked_by: [03]
owns: [src/cli.rs, src/lib.rs, src/main.rs, Cargo.toml, Cargo.lock, scripts/e2e-capture.ps1]
verify: cargo test --locked --lib cli::
test_first: true
---

# toastdeck --dump-toasts prints what it captures

## Goal

`toastdeck --dump-toasts [--out <file>]` starts the capture thread, answers its access requests, and prints one line per access change and per captured toast, so the row can be checked without a window.

## Acceptance

- [ ] `cargo test --locked --lib cli::` passes with every test named below
- [ ] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [ ] `scripts/e2e-capture.ps1` runs and prints `PASS`, or prints `NEEDS-ACCESS` with the access label it saw (exit 3), or `FAIL` (exit 1); the result is copied into the task notes

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. `src/lib.rs` gains `pub mod cli;` and its `run` is changed as below; `src/main.rs` changes only if needed. `Cargo.toml` gains the `windows` feature `Win32_System_Console`, nothing else.

`src/cli.rs`:
- `pub enum Command { Run, DumpToasts { out: Option<std::path::PathBuf> } }` (derive Debug, PartialEq).
- `pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command, String>`: the first element is the program name and is skipped. No arguments: `Run`. `--dump-toasts` alone: `DumpToasts { out: None }`. `--dump-toasts --out <path>`: with a path. `--out` without `--dump-toasts`, `--out` without a value, or any other argument: `Err` with a one-line message naming the argument.
- `pub fn format_event(event: &Event) -> Option<String>`: `Push` gives `push <id> | <title> | <body with every newline shown as " / "> | app=<app name or ->`; `Remove(id)` gives `remove <id>`; `Access(a)` gives `access <label>`; `AccessRequest` gives `None`.
- `pub fn dump_toasts(out: Option<&Path>) -> i32`: when `out` is None, call `AttachConsole(ATTACH_PARENT_PROCESS)` and write to a file opened from `CONOUT$`; when it is a path, append to that file (create it). Create an `Arc<Mailbox<Event>>`, start a `Capture`, then loop forever: every 100 ms drain the mailbox; answer `AccessRequest { force, reply }` with `read_or_request_access(force)` (this loop is the UI thread of the decision record) and print every other event with `format_event`, flushing after each line. If the output cannot be opened, return 2 without starting the capture thread.
- Tests (pure): `no_arguments_runs`, `dump_toasts_flag`, `dump_toasts_with_out_path`, `out_without_dump_is_an_error`, `out_without_value_is_an_error`, `unknown_argument_is_an_error`, `push_line_shows_title_body_and_app` (newline becomes ` / `), `push_line_without_app_shows_a_dash`, `access_line_uses_the_label`, `remove_line`, `access_request_has_no_line`.

`src/lib.rs`: `run()` parses `std::env::args()`; `Command::Run` returns 0; `Command::DumpToasts { out }` returns `cli::dump_toasts(out.as_deref())`; a parse error is written with `eprintln!` and returns 2. Keep `tests/smoke.rs` passing (`run()` is not called there with arguments, so give it a variant that takes the argument list, for example `run_with(args)`, and keep `run()` as a wrapper).

`scripts/e2e-capture.ps1` (Windows PowerShell 5 compatible): build with `cargo build --locked`; start `toastdeck.exe --dump-toasts --out <temp file>` as a hidden process; wait up to 10 s for a line starting `access`; if it is not `access capture on`, stop the process, print `NEEDS-ACCESS <label>` and exit 3. Otherwise show a toast with Windows PowerShell's WinRT API (`[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime]`, the app id of `powershell.exe`, a toast XML with two text lines, the first containing a unique marker such as `toastdeck-e2e-<guid>`), wait up to 15 s for a `push` line containing the marker, stop the process, print `PASS` and exit 0, or `FAIL <reason>` and exit 1. Always stop the process. Run it once and put its output under `## Notes` in this task file.

## Evidence

