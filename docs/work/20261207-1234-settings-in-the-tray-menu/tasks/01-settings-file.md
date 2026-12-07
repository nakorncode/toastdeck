---
id: 01
status: open
blocked_by: []
owns: [src/settings.rs, src/lib.rs]
verify: cargo test --locked --lib settings::
test_first: true
---

# The settings record and its text file

## Goal

`settings` holds every setting, turns it into text and back, and loads and saves it from a folder, with the defaults of the spec and no crate.

## Acceptance

- [ ] `cargo test --locked --lib settings::` passes with every test named below
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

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

