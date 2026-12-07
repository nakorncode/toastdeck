---
id: 04
status: open
blocked_by: [03]
owns: [src/cli.rs, src/lib.rs, scripts/e2e-overlay.ps1, README.md]
verify: cargo test --locked --lib cli::
test_first: true
---

# --corner and --demo, and a screenshot check of the overlay

## Goal

`toastdeck --corner <name>` picks the corner, `toastdeck --demo` puts three sample cards on screen, and `scripts/e2e-overlay.ps1` proves with a screenshot that the cards appear in the chosen corner.

## Acceptance

- [ ] `cargo test --locked --lib cli::` passes with every test named below
- [ ] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [ ] `scripts/e2e-overlay.ps1 -All` runs and prints `PASS <corner> <screenshot path>` for the four corners, or `FAIL <reason>` (exit 1); its output is copied into the task notes
- [ ] The README documents `--corner` and `--demo` in one short section

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo (screenshots go to `$env:TEMP`, never into the repo). Read `src/cli.rs`, `src/lib.rs`, `src/overlay/layout.rs` (`Corner::parse`, `name`), `src/app.rs` (`run`).

`src/cli.rs`: `Command::Run` becomes `Command::Run { corner: Corner, demo: bool }` (derive stays Debug, PartialEq; `Corner` already derives them). `parse`: `--corner <name>` (value via `Corner::parse`; a missing or unknown value is an `Err` naming the value), `--demo` (flag). Both may be given in any order, each at most once, with no other arguments; the same `Err` rules as before apply to everything else; `--corner` and `--demo` together with `--dump-toasts` are an error. `--out` still needs `--dump-toasts`. Keep every existing test green (update the `no_arguments_runs` expectation to `Run { corner: Corner::default(), demo: false }`) and add: `corner_flag_sets_the_corner`, `corner_flag_without_value_is_an_error`, `corner_flag_with_unknown_name_is_an_error`, `demo_flag_sets_demo`, `corner_and_demo_in_any_order`, `repeated_corner_is_an_error`, `corner_with_dump_toasts_is_an_error`.

`src/lib.rs`: `Command::Run { corner, demo }` returns `app::run(corner, demo)`.

`scripts/e2e-overlay.ps1` (Windows PowerShell 5 compatible, ASCII only): parameters `-Corner` (default `bottom-right`) and `-All` (switch, runs the four corners one after another). It builds with `cargo build --locked`, then for each corner: (1) enable DPI awareness (`Add-Type` a `SetProcessDPIAware` P/Invoke) so screenshot coordinates are physical pixels; (2) take a baseline screenshot of the primary screen with `System.Drawing` `CopyFromScreen` using `CopyPixelOperation` `SourceCopy -bor CaptureBlt`; (3) start `toastdeck.exe --demo --corner <name>` and wait 2 s; (4) take the screenshot and save it as `$env:TEMP\toastdeck-overlay-<name>.png`; (5) compare it with the baseline in two 380 x 300 px regions, the chosen corner and the opposite corner (inset by the work-area margin, so skip a 16 px band at the screen edge, and skip the taskbar by using the work area from `[System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea`); count differing pixels (any channel differing by more than 8); (6) always stop the process, even on error; (7) print `PASS <name> <png path>` when the chosen region has at least 3000 differing pixels and the opposite region fewer than 300, else `FAIL <name> <reason with the two counts>` and exit 1. Run it once with `-All` and put its output under `## Notes` in this task file.

`README.md`: add a short `## Command line` section listing `--corner`, `--demo` and `--dump-toasts [--out <file>]`, and say that the app has no tray yet, so it is stopped from Task Manager until the tray row lands.

## Evidence

