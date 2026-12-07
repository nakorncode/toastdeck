---
id: 04
status: done
blocked_by: [03]
owns: [src/cli.rs, src/lib.rs, src/main.rs, Cargo.toml, Cargo.lock, scripts/e2e-capture.ps1]
verify: cargo test --locked --lib cli::
test_first: true
---

# toastdeck --dump-toasts prints what it captures

## Goal

`toastdeck --dump-toasts [--out <file>]` starts the capture thread, answers its access requests, and prints one line per access change and per captured toast, so the row can be checked without a window.

## Acceptance

- [x] `cargo test --locked --lib cli::` passes with every test named below
- [x] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [x] `scripts/e2e-capture.ps1` runs and prints `PASS`, or prints `NEEDS-ACCESS` with the access label it saw (exit 3), or `FAIL` (exit 1); the result is copied into the task notes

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

E2E run (`powershell -NoProfile -ExecutionPolicy Bypass -File scripts/e2e-capture.ps1`, exit 0):

```text
access capture on
push windows-3889 | toastdeck-e2e-e7c3fc99d78d4be6a13145e67bb7e575 | e2e body | app=Windows PowerShell
PASS
```

Notes on the run: notification access was already allowed on this machine, so no `NEEDS-ACCESS` case was seen. The `windows-3889` id is the one Windows gave the test toast. No `toastdeck.exe` process was left running afterwards. The red run recorded in Evidence was taken by temporarily putting `todo!()` at the top of `parse`, `format_event` and `dump_toasts`, which is why its log shows unreachable-code warnings; the implementation was then restored byte-for-byte.

## Evidence

```text
$ cargo test --locked --lib cli::

running 11 tests
test cli::tests::access_line_uses_the_label ... FAILED
test cli::tests::push_line_shows_title_body_and_app ... FAILED
test cli::tests::access_request_has_no_line ... FAILED
test cli::tests::dump_toasts_flag ... FAILED
test cli::tests::no_arguments_runs ... FAILED
test cli::tests::out_without_dump_is_an_error ... FAILED
test cli::tests::dump_toasts_with_out_path ... FAILED
test cli::tests::push_line_without_app_shows_a_dash ... FAILED
test cli::tests::remove_line ... FAILED
test cli::tests::unknown_argument_is_an_error ... FAILED
test cli::tests::out_without_value_is_an_error ... FAILED

failures:

---- cli::tests::access_line_uses_the_label stdout ----

thread 'cli::tests::access_line_uses_the_label' (10192) panicked at src\cli.rs:64:5:
not yet implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- cli::tests::push_line_shows_title_body_and_app stdout ----

thread 'cli::tests::push_line_shows_title_body_and_app' (10916) panicked at src\cli.rs:64:5:
not yet implemented

---- cli::tests::access_request_has_no_line stdout ----

thread 'cli::tests::access_request_has_no_line' (3556) panicked at src\cli.rs:64:5:
not yet implemented

---- cli::tests::dump_toasts_flag stdout ----

thread 'cli::tests::dump_toasts_flag' (22060) panicked at src\cli.rs:32:5:
not yet implemented

---- cli::tests::no_arguments_runs stdout ----

thread 'cli::tests::no_arguments_runs' (13196) panicked at src\cli.rs:32:5:
not yet implemented

---- cli::tests::out_without_dump_is_an_error stdout ----

thread 'cli::tests::out_without_dump_is_an_error' (24056) panicked at src\cli.rs:32:5:
not yet implemented

---- cli::tests::dump_toasts_with_out_path stdout ----

thread 'cli::tests::dump_toasts_with_out_path' (23392) panicked at src\cli.rs:32:5:
not yet implemented

---- cli::tests::push_line_without_app_shows_a_dash stdout ----

thread 'cli::tests::push_line_without_app_shows_a_dash' (12604) panicked at src\cli.rs:64:5:
not yet implemented

---- cli::tests::remove_line stdout ----

thread 'cli::tests::remove_line' (24392) panicked at src\cli.rs:64:5:
not yet implemented

---- cli::tests::unknown_argument_is_an_error stdout ----

thread 'cli::tests::unknown_argument_is_an_error' (20452) panicked at src\cli.rs:32:5:
not yet implemented

---- cli::tests::out_without_value_is_an_error stdout ----

thread 'cli::tests::out_without_value_is_an_error' (17020) panicked at src\cli.rs:32:5:
not yet implemented


failures:
    cli::tests::access_line_uses_the_label
    cli::tests::access_request_has_no_line
    cli::tests::dump_toasts_flag
    cli::tests::dump_toasts_with_out_path
    cli::tests::no_arguments_runs
    cli::tests::out_without_dump_is_an_error
    cli::tests::out_without_value_is_an_error
    cli::tests::push_line_shows_title_body_and_app
    cli::tests::push_line_without_app_shows_a_dash
    cli::tests::remove_line
    cli::tests::unknown_argument_is_an_error

test result: FAILED. 0 passed; 11 failed; 0 ignored; 0 measured; 31 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1139-toast-capture)
warning: unreachable statement
  --> src\cli.rs:33:5
   |
32 |     todo!();
   |     ------- any code following this expression is unreachable
33 |     let mut args = args.into_iter().skip(1);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unreachable statement
   |
   = note: `#[warn(unreachable_code)]` (part of `#[warn(unused)]`) on by default

warning: unreachable expression
  --> src\cli.rs:65:5
   |
64 |       todo!();
   |       ------- any code following this expression is unreachable
65 | /     match event {
66 | |         Event::Push { toast, .. } => {
67 | |             let body = toast.body.replace("\r\n", "\n").replace('\n', " / ");
68 | |             let app = toast.app_name.as_deref().unwrap_or("-");
...  |
76 | |         Event::AccessRequest { .. } => None,
77 | |     }
   | |_____^ unreachable expression

warning: unreachable statement
  --> src\cli.rs:84:5
   |
83 |       todo!();
   |       ------- any code following this expression is unreachable
84 | /     let mut sink = match open_sink(out) {
85 | |         Ok(sink) => sink,
86 | |         Err(error) => {
87 | |             eprintln!("toastdeck: cannot open the dump output: {error}");
...  |
90 | |     };
   | |______^ unreachable statement

warning: unused variable: `args`
  --> src\cli.rs:31:46
   |
31 | pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command, String> {
   |                                              ^^^^ help: if this is intentional, prefix it with an underscore: `_args`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `event`
  --> src\cli.rs:63:21
   |
63 | pub fn format_event(event: &Event) -> Option<String> {
   |                     ^^^^^ help: if this is intentional, prefix it with an underscore: `_event`

warning: unused variable: `out`
  --> src\cli.rs:82:20
   |
82 | pub fn dump_toasts(out: Option<&Path>) -> i32 {
   |                    ^^^ help: if this is intentional, prefix it with an underscore: `_out`

warning: `toastdeck` (lib test) generated 6 warnings (run `cargo fix --lib -p toastdeck --tests` to apply 3 suggestions)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.12s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-ab013b1a0f3f5918.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib cli::

running 11 tests
test cli::tests::access_line_uses_the_label ... ok
test cli::tests::access_request_has_no_line ... ok
test cli::tests::dump_toasts_flag ... ok
test cli::tests::dump_toasts_with_out_path ... ok
test cli::tests::push_line_shows_title_body_and_app ... ok
test cli::tests::out_without_value_is_an_error ... ok
test cli::tests::no_arguments_runs ... ok
test cli::tests::push_line_without_app_shows_a_dash ... ok
test cli::tests::out_without_dump_is_an_error ... ok
test cli::tests::unknown_argument_is_an_error ... ok
test cli::tests::remove_line ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 31 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1139-toast-capture)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.36s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-ab013b1a0f3f5918.exe)
exit 0
```

