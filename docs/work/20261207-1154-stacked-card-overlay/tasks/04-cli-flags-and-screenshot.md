---
id: 04
status: done
blocked_by: [03]
owns: [src/cli.rs, src/lib.rs, scripts/e2e-overlay.ps1, README.md]
verify: cargo test --locked --lib cli::
test_first: true
---

# --corner and --demo, and a screenshot check of the overlay

## Goal

`toastdeck --corner <name>` picks the corner, `toastdeck --demo` puts three sample cards on screen, and `scripts/e2e-overlay.ps1` proves with a screenshot that the cards appear in the chosen corner.

## Acceptance

- [x] `cargo test --locked --lib cli::` passes with every test named below
- [x] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [x] `scripts/e2e-overlay.ps1 -All` runs and prints `PASS <corner> <screenshot path> (window ...)` for the four corners, or `FAIL <reason>` (exit 1); its output is copied into the task notes
- [x] The README documents `--corner` and `--demo` in one short section

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo (screenshots go to `$env:TEMP`, never into the repo). Read `src/cli.rs`, `src/lib.rs`, `src/overlay/layout.rs` (`Corner::parse`, `name`), `src/app.rs` (`run`).

`src/cli.rs`: `Command::Run` becomes `Command::Run { corner: Corner, demo: bool }` (derive stays Debug, PartialEq; `Corner` already derives them). `parse`: `--corner <name>` (value via `Corner::parse`; a missing or unknown value is an `Err` naming the value), `--demo` (flag). Both may be given in any order, each at most once, with no other arguments; the same `Err` rules as before apply to everything else; `--corner` and `--demo` together with `--dump-toasts` are an error. `--out` still needs `--dump-toasts`. Keep every existing test green (update the `no_arguments_runs` expectation to `Run { corner: Corner::default(), demo: false }`) and add: `corner_flag_sets_the_corner`, `corner_flag_without_value_is_an_error`, `corner_flag_with_unknown_name_is_an_error`, `demo_flag_sets_demo`, `corner_and_demo_in_any_order`, `repeated_corner_is_an_error`, `corner_with_dump_toasts_is_an_error`.

`src/lib.rs`: `Command::Run { corner, demo }` returns `app::run(corner, demo)`.

`scripts/e2e-overlay.ps1` (Windows PowerShell 5 compatible, ASCII only): parameters `-Corner` (default `bottom-right`) and `-All` (switch, runs the four corners one after another). It builds with `cargo build --locked`, then for each corner: (1) enable DPI awareness (`Add-Type` a `SetProcessDPIAware` P/Invoke) so screenshot coordinates are physical pixels; (2) take a baseline screenshot of the primary screen with `System.Drawing` `CopyFromScreen` using `CopyPixelOperation` `SourceCopy -bor CaptureBlt`; (3) start `toastdeck.exe --demo --corner <name>` and wait 2 s; (4) take the screenshot and save it as `$env:TEMP\toastdeck-overlay-<name>.png`; (5) compare it with the baseline in two 380 x 300 px regions, the chosen corner and the opposite corner (inset by the work-area margin, so skip a 16 px band at the screen edge, and skip the taskbar by using the work area from `[System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea`); count differing pixels (any channel differing by more than 8); (6) always stop the process, even on error; (7) print `PASS <name> <png path>` when the chosen region has at least 3000 differing pixels and the opposite region fewer than 300, else `FAIL <name> <reason with the two counts>` and exit 1. Run it once with `-All` and put its output under `## Notes` in this task file.

`README.md`: add a short `## Command line` section listing `--corner`, `--demo` and `--dump-toasts [--out <file>]`, and say that the app has no tray yet, so it is stopped from Task Manager until the tray row lands.

e2e run, `powershell -NoProfile -File scripts/e2e-overlay.ps1 -All` from the worktree. The first version compared screenshots and could not work: `CopyFromScreen` rejects the `CaptureBlt` combination, and the screen showed a running game, so a pixel diff is noise. The lead replaced the check with the real window rectangle (class `ToastdeckOverlay`, visible, at the chosen corner of the work area, within the margin) and a GDI `BitBlt` screenshot kept for a human. Output (exit 0, system DPI scale 1.25):

```text
PASS top-left C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-top-left.png (window 20,20-495,435)
PASS top-right C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-top-right.png (window 2065,20-2540,435)
PASS bottom-left C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-bottom-left.png (window 20,945-495,1360)
PASS bottom-right C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-bottom-right.png (window 2065,945-2540,1360)
```

The lead looked at the top-left and bottom-right screenshots: three cards (Mail, Downloads, Weather) with sender line, bold title, body trimmed with an ellipsis, close buttons, `3 notifications` and `Clear all` in the header. At the top the newest card sits directly under the header, at the bottom the newest card is last. Weakness seen: the header has no backdrop, so its text is hard to read on a busy picture; left for the polish row.
## Evidence

```text
$ cargo test --locked --lib cli::

running 18 tests
test cli::tests::access_line_uses_the_label ... ok
test cli::tests::access_request_has_no_line ... ok
test cli::tests::unknown_argument_is_an_error ... ok
test cli::tests::corner_flag_without_value_is_an_error ... ok
test cli::tests::dump_toasts_with_out_path ... ok
test cli::tests::dump_toasts_flag ... ok
test cli::tests::corner_flag_sets_the_corner ... FAILED
test cli::tests::demo_flag_sets_demo ... FAILED
test cli::tests::corner_and_demo_in_any_order ... FAILED
test cli::tests::corner_with_dump_toasts_is_an_error ... FAILED
test cli::tests::out_without_value_is_an_error ... ok
test cli::tests::remove_line ... ok
test cli::tests::corner_flag_with_unknown_name_is_an_error ... FAILED
test cli::tests::push_line_without_app_shows_a_dash ... ok
test cli::tests::out_without_dump_is_an_error ... ok
test cli::tests::repeated_corner_is_an_error ... ok
test cli::tests::push_line_shows_title_body_and_app ... ok
test cli::tests::no_arguments_runs ... ok

failures:

---- cli::tests::corner_flag_sets_the_corner stdout ----

thread 'cli::tests::corner_flag_sets_the_corner' (13272) panicked at src\cli.rs:164:9:
assertion `left == right` failed
  left: Err("unknown argument: --corner")
 right: Ok(Run { corner: TopLeft, demo: false })

---- cli::tests::demo_flag_sets_demo stdout ----

thread 'cli::tests::demo_flag_sets_demo' (23408) panicked at src\cli.rs:187:9:
assertion `left == right` failed
  left: Err("unknown argument: --demo")
 right: Ok(Run { corner: BottomRight, demo: true })

---- cli::tests::corner_and_demo_in_any_order stdout ----

thread 'cli::tests::corner_and_demo_in_any_order' (22140) panicked at src\cli.rs:203:9:
assertion `left == right` failed
  left: Err("unknown argument: --corner")
 right: Ok(Run { corner: BottomLeft, demo: true })

---- cli::tests::corner_with_dump_toasts_is_an_error stdout ----

thread 'cli::tests::corner_with_dump_toasts_is_an_error' (7600) panicked at src\cli.rs:216:9:
unknown argument: --corner
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- cli::tests::corner_flag_with_unknown_name_is_an_error stdout ----

thread 'cli::tests::corner_flag_with_unknown_name_is_an_error' (20856) panicked at src\cli.rs:182:9:
unknown argument: --corner


failures:
    cli::tests::corner_and_demo_in_any_order
    cli::tests::corner_flag_sets_the_corner
    cli::tests::corner_flag_with_unknown_name_is_an_error
    cli::tests::corner_with_dump_toasts_is_an_error
    cli::tests::demo_flag_sets_demo

test result: FAILED. 13 passed; 5 failed; 0 ignored; 0 measured; 71 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1154-stacked-card-overlay)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.04s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-98318375a018c1b2.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib cli::

running 18 tests
test cli::tests::access_line_uses_the_label ... ok
test cli::tests::corner_and_demo_in_any_order ... ok
test cli::tests::corner_flag_sets_the_corner ... ok
test cli::tests::corner_flag_with_unknown_name_is_an_error ... ok
test cli::tests::access_request_has_no_line ... ok
test cli::tests::corner_with_dump_toasts_is_an_error ... ok
test cli::tests::demo_flag_sets_demo ... ok
test cli::tests::dump_toasts_flag ... ok
test cli::tests::out_without_value_is_an_error ... ok
test cli::tests::push_line_shows_title_body_and_app ... ok
test cli::tests::out_without_dump_is_an_error ... ok
test cli::tests::push_line_without_app_shows_a_dash ... ok
test cli::tests::dump_toasts_with_out_path ... ok
test cli::tests::repeated_corner_is_an_error ... ok
test cli::tests::corner_flag_without_value_is_an_error ... ok
test cli::tests::no_arguments_runs ... ok
test cli::tests::remove_line ... ok
test cli::tests::unknown_argument_is_an_error ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 71 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1154-stacked-card-overlay)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.97s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-98318375a018c1b2.exe)
exit 0
```

