---
id: 01
status: done
blocked_by: []
owns: [src/settings.rs, src/lib.rs]
verify: cargo test --locked --lib settings::
test_first: true
---

# The settings record and its text file

## Goal

`settings` holds every setting, turns it into text and back, and loads and saves it from a folder, with the defaults of the spec and no crate.

## Acceptance

- [x] `cargo test --locked --lib settings::` passes with every test named below
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. `src/lib.rs` gains `pub mod settings;`. No Windows API except reading `%APPDATA%` through `std::env::var_os("APPDATA")`; no new dependency. Tests use a folder under `std::env::temp_dir()` made unique per test with the process id and the test name, and remove it at the end; they never touch `%APPDATA%` and never read `TOASTDECK_SETTINGS_DIR` (the function that reads the variable is a thin wrapper around a function that takes the folder).

`src/settings.rs` public items:

- `#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub enum CardDuration { Seconds10, Seconds30, Minute, Minutes5, #[default] UntilDismissed }` with `pub const ALL: [CardDuration; 5]` in that order, `pub fn name(self) -> &'static str` (`10s`, `30s`, `1m`, `5m`, `never`), `pub fn parse(text: &str) -> Option<CardDuration>` (exactly those names), `pub fn label(self) -> &'static str` (`10 seconds`, `30 seconds`, `1 minute`, `5 minutes`, `Until dismissed`) and `pub fn limit(self) -> Option<std::time::Duration>` (`None` for `UntilDismissed`).
- `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Settings { pub start_with_windows: bool, pub high_priority: bool, pub card_duration: CardDuration, pub sound: bool, pub corner: crate::overlay::layout::Corner }` and `impl Default` giving: `false`, `false`, `UntilDismissed`, `true`, `Corner::default()`.
- `pub fn parse(text: &str) -> Settings`: lines `key=value`; keys `start_with_windows`, `high_priority`, `sound` take `true` or `false`; `card_duration` takes a `CardDuration::name`; `corner` takes `Corner::name`. Whitespace around keys and values is trimmed; empty lines and lines starting with `#` are ignored; an unknown key, a line without `=`, and a bad value are ignored and leave that field at its default; a later duplicate key wins.
- `pub fn render(settings: &Settings) -> String`: one `key=value` per line in the field order above, newline-terminated, starting with the comment line `# toastdeck settings`.
- `pub const SETTINGS_FILE: &str = "settings.txt";` `pub const FOLDER_NAME: &str = "toastdeck";` `pub const DIR_VARIABLE: &str = "TOASTDECK_SETTINGS_DIR";`
- `pub fn settings_dir() -> Option<std::path::PathBuf>`: the value of `DIR_VARIABLE` when it is set and non-empty, else `%APPDATA%\toastdeck`, else `None`. It calls `pub fn dir_from(variable: Option<OsString>, appdata: Option<OsString>) -> Option<PathBuf>` (pure, tested).
- `pub fn load_from(dir: &Path) -> Settings`: reads `settings.txt`; a missing or unreadable file gives the defaults.
- `pub fn save_to(dir: &Path, settings: &Settings) -> std::io::Result<()>`: creates the folder, writes `settings.txt.tmp`, then renames it over `settings.txt` (on Windows `std::fs::rename` replaces an existing file).
- `pub fn load() -> Settings` and `pub fn save(settings: &Settings) -> std::io::Result<()>` use `settings_dir()`; with no folder, `load` gives the defaults and `save` returns an `Err` of kind `NotFound`.

Tests: `defaults_match_the_spec`, `render_then_parse_round_trips`, `parse_ignores_unknown_keys_and_bad_values`, `parse_trims_and_skips_comments_and_blank_lines`, `parse_later_duplicate_wins`, `duration_names_round_trip`, `duration_limits`, `dir_from_prefers_the_variable`, `dir_from_uses_appdata_folder`, `dir_from_with_nothing_is_none`, `save_then_load_round_trips_in_a_folder`, `load_from_missing_file_gives_defaults`, `save_replaces_an_existing_file`.

## Evidence

```text
$ cargo test --locked --lib settings::

running 13 tests
test settings::tests::defaults_match_the_spec ... ok
test settings::tests::duration_limits ... FAILED
test settings::tests::dir_from_with_nothing_is_none ... FAILED
test settings::tests::dir_from_prefers_the_variable ... FAILED
test settings::tests::duration_names_round_trip ... FAILED
test settings::tests::parse_ignores_unknown_keys_and_bad_values ... FAILED
test settings::tests::parse_trims_and_skips_comments_and_blank_lines ... FAILED
test settings::tests::render_then_parse_round_trips ... FAILED
test settings::tests::dir_from_uses_appdata_folder ... FAILED
test settings::tests::save_then_load_round_trips_in_a_folder ... FAILED
test settings::tests::parse_later_duplicate_wins ... FAILED
test settings::tests::load_from_missing_file_gives_defaults ... FAILED
test settings::tests::save_replaces_an_existing_file ... FAILED

failures:

---- settings::tests::duration_limits stdout ----

thread 'settings::tests::duration_limits' (9596) panicked at src\settings.rs:63:9:
not yet implemented

---- settings::tests::dir_from_with_nothing_is_none stdout ----

thread 'settings::tests::dir_from_with_nothing_is_none' (22980) panicked at src\settings.rs:112:5:
not yet implemented

---- settings::tests::dir_from_prefers_the_variable stdout ----

thread 'settings::tests::dir_from_prefers_the_variable' (19792) panicked at src\settings.rs:112:5:
not yet implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- settings::tests::duration_names_round_trip stdout ----

thread 'settings::tests::duration_names_round_trip' (21048) panicked at src\settings.rs:48:9:
not yet implemented

---- settings::tests::parse_ignores_unknown_keys_and_bad_values stdout ----

thread 'settings::tests::parse_ignores_unknown_keys_and_bad_values' (20328) panicked at src\settings.rs:96:5:
not yet implemented

---- settings::tests::parse_trims_and_skips_comments_and_blank_lines stdout ----

thread 'settings::tests::parse_trims_and_skips_comments_and_blank_lines' (18488) panicked at src\settings.rs:96:5:
not yet implemented

---- settings::tests::render_then_parse_round_trips stdout ----

thread 'settings::tests::render_then_parse_round_trips' (24124) panicked at src\settings.rs:101:5:
not yet implemented

---- settings::tests::dir_from_uses_appdata_folder stdout ----

thread 'settings::tests::dir_from_uses_appdata_folder' (3412) panicked at src\settings.rs:112:5:
not yet implemented

---- settings::tests::save_then_load_round_trips_in_a_folder stdout ----

thread 'settings::tests::save_then_load_round_trips_in_a_folder' (19924) panicked at src\settings.rs:122:5:
not yet implemented

---- settings::tests::parse_later_duplicate_wins stdout ----

thread 'settings::tests::parse_later_duplicate_wins' (7776) panicked at src\settings.rs:96:5:
not yet implemented

---- settings::tests::load_from_missing_file_gives_defaults stdout ----

thread 'settings::tests::load_from_missing_file_gives_defaults' (13544) panicked at src\settings.rs:117:5:
not yet implemented

---- settings::tests::save_replaces_an_existing_file stdout ----

thread 'settings::tests::save_replaces_an_existing_file' (17912) panicked at src\settings.rs:122:5:
not yet implemented


failures:
    settings::tests::dir_from_prefers_the_variable
    settings::tests::dir_from_uses_appdata_folder
    settings::tests::dir_from_with_nothing_is_none
    settings::tests::duration_limits
    settings::tests::duration_names_round_trip
    settings::tests::load_from_missing_file_gives_defaults
    settings::tests::parse_ignores_unknown_keys_and_bad_values
    settings::tests::parse_later_duplicate_wins
    settings::tests::parse_trims_and_skips_comments_and_blank_lines
    settings::tests::render_then_parse_round_trips
    settings::tests::save_replaces_an_existing_file
    settings::tests::save_then_load_round_trips_in_a_folder

test result: FAILED. 1 passed; 12 failed; 0 ignored; 0 measured; 112 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1234-settings-in-the-tray-menu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.35s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-1ebaf22883bf8838.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib settings::

running 13 tests
test settings::tests::defaults_match_the_spec ... ok
test settings::tests::dir_from_prefers_the_variable ... ok
test settings::tests::duration_limits ... ok
test settings::tests::dir_from_uses_appdata_folder ... ok
test settings::tests::parse_ignores_unknown_keys_and_bad_values ... ok
test settings::tests::parse_later_duplicate_wins ... ok
test settings::tests::parse_trims_and_skips_comments_and_blank_lines ... ok
test settings::tests::load_from_missing_file_gives_defaults ... ok
test settings::tests::dir_from_with_nothing_is_none ... ok
test settings::tests::duration_names_round_trip ... ok
test settings::tests::render_then_parse_round_trips ... ok
test settings::tests::save_then_load_round_trips_in_a_folder ... ok
test settings::tests::save_replaces_an_existing_file ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 112 filtered out; finished in 0.01s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1234-settings-in-the-tray-menu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.38s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-1ebaf22883bf8838.exe)
exit 0
```

