---
id: 05
status: done
blocked_by: [04]
owns: [src/app.rs, src/cli.rs, src/lib.rs, scripts/e2e-settings.ps1, README.md]
verify: cargo test --locked --lib -- app:: cli::
test_first: true
---

# The settings in the application, and the end-to-end script

## Goal

`app::run` loads the settings, applies them at start, handles every settings command from the tray menu (apply, then save), expires cards after the chosen duration, and `scripts/e2e-settings.ps1` proves it on a real desktop without touching the owner's real settings or Run key.

## Acceptance

- [x] `cargo test --locked --lib -- app:: cli::` passes with every test named below and the existing ones
- [x] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [x] `scripts/e2e-settings.ps1` prints `PASS` (exit 0) or `FAIL <reason>` (exit 1); its output is copied into the task notes
- [x] The README has a short `## Settings` section

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first for the pure parts. Write scratch output outside the repo. Read `src/app.rs`, `src/cli.rs`, `src/settings.rs`, `src/autostart.rs`, `src/tray/menu.rs`, `src/tray/window.rs`, `src/overlay/window.rs`, `src/deck.rs` (all finished), and `scripts/e2e-tray.ps1` (style).

`src/cli.rs`: `Command::Run { corner, demo }` becomes `corner: Option<Corner>` (`None` when `--corner` is absent); update the parser and its tests (`no_arguments_runs` now expects `corner: None`).

`src/app.rs`:
- `pub enum Change { None, StartWithWindows(bool), HighPriority(bool), Sound(bool), Duration(CardDuration), Corner(Corner) }` (derive Debug, PartialEq) and `pub fn apply_setting(settings: &mut Settings, command: TrayCommand) -> Change`: the three toggles flip the field and return the new value; `SetDuration` and `SetCorner` set the field and return it, or `Change::None` when it is already that value; every non-settings command gives `Change::None`.
- `pub fn expire_cards(deck: &mut Deck, settings: &Settings, now: SystemTime) -> bool`: with `card_duration.limit()` of `None` nothing happens; otherwise `deck.expire(now, limit) > 0`.
- `run(corner: Option<Corner>, demo: bool)`: load `settings::load()`; the corner used is `corner.unwrap_or(settings.corner)` (D8, the flag is not saved); call `autostart::apply_priority(settings.high_priority)`; when `settings.start_with_windows` is true call `autostart::set_enabled(true)` to refresh the path (ignore an error with one `eprintln!` line); set `overlay.set_timer(settings.card_duration.limit().is_some())`. The tray's `MenuState` carries the settings (replace the placeholder `Settings::default()` of task 03). On a settings command from the tray: `apply_setting`; then the side effect: `StartWithWindows(on)` calls `autostart::set_enabled(on)` and on an error restores the old value and prints one line; `HighPriority(on)` calls `autostart::apply_priority(on)`; `Duration(d)` calls `overlay.set_timer(d.limit().is_some())` and runs `expire_cards` once; `Corner(c)` calls `overlay.set_corner(c)` and re-renders; `Sound` has no side effect yet (the sound row plays it). After any change other than `None`: `settings::save(&settings)` (a failure prints one line and goes on), `sync_tray`, and render when the cards or the corner changed. `UiMessage::Tick` runs `expire_cards` with `SystemTime::now()` and, when it returns true, syncs the tray and renders. The `--corner` flag changes the starting corner only; a corner chosen in the menu is saved.
- Tests (pure): `toggle_start_with_windows_flips_and_reports`, `toggle_high_priority_flips_and_reports`, `toggle_sound_flips_and_reports`, `set_duration_to_the_same_value_is_none`, `set_duration_changes_and_reports`, `set_corner_changes_and_reports`, `non_settings_commands_change_nothing`, `expire_cards_with_no_limit_keeps_everything`, `expire_cards_removes_old_cards`, `expire_cards_reports_no_change_when_nothing_expired`. Keep the existing tests green.

`scripts/e2e-settings.ps1` (Windows PowerShell 5 compatible, ASCII only; never writes the real `Run` key: it never sends id 1004, and never touches `%APPDATA%`): create a unique temporary folder and set `$env:TOASTDECK_SETTINGS_DIR` to it for the script's own processes only. Refuse with `FAIL` when a `ToastdeckTray` window already exists. Build with `cargo build --locked`. Run 1: start `toastdeck.exe --demo` (the demo skips the single-instance guard), wait for the tray window; `SendMessageW(hwnd, WM_COMMAND, 1006, 0)` (sound off), `1100` (10 seconds), `1200 + index of top-left in Corner::ALL` (read the order from `src/overlay/layout.rs`; `ALL` lists `TopLeft` first unless it says otherwise); read `settings.txt` from the temporary folder and require `sound=false`, `card_duration=10s` and `corner=top-left`; require the `ToastdeckOverlay` window to be visible at the top-left of the work area (same rule as `scripts/e2e-overlay.ps1`); wait up to 20 s for the overlay window to become invisible (the demo cards expire after 10 s) and require it; send `1003` (Quit) and require the process to end within 5 s. Run 2: start `toastdeck.exe --demo` again with no `--corner`; require the overlay window at the top-left (the saved corner), then Quit. Always stop only processes the script started and remove the temporary folder. Print `PASS settings saved, applied and restored` or `FAIL <reason>`. Run it once and put the output under `## Notes` in this task file.

`README.md`: add `## Settings`: the tray menu `Settings` submenu, the five settings with their defaults, where the file lives, and `TOASTDECK_SETTINGS_DIR`; say plainly that the sound setting is stored now and the sound itself arrives later.

### Implementation notes

- `src/app.rs`: `apply_command` now returns `Outcome::Setting(command)` for the five settings commands (the placeholder arm is replaced); `handle_command` hands them to `apply_settings_command`, which runs `apply_setting`, the side effect, `settings::save`, `sync_tray`, and a redraw only when the cards or the corner changed. `Outcome::Setting` is an addition to the interface named in this task.
- `src/app.rs`: `menu_state` takes the settings as a third argument; `App` holds `settings`, loaded in `run`. An extra test `menu_state_carries_the_settings` was added beyond the named list.
- `src/cli.rs`: `Command::Run.corner` is `Option<Corner>`; `no_arguments_runs` expects `None`.
- `src/lib.rs`: no change needed (`run_with` passes the parsed values through).
- `scripts/e2e-tray.ps1`, `scripts/e2e-overlay.ps1`: each sets `TOASTDECK_SETTINGS_DIR` to a temporary folder and removes it at the end (the allowed addition).
- `cargo fmt --all` reformatted `src/app.rs` once; no other manual formatting.
- Red stage: the six pure settings tests failed against the stubs (recorded in the Evidence above); the other four named tests passed with the stubs because their expected result was `Change::None` or `false`.

### e2e-settings output (run once, Windows PowerShell 5.1.26100.9818)

```text
step 1: refuse when a tray window already exists
step 2: build with cargo build --locked
run 1: start toastdeck --demo with no --corner
run 1: menu sound off (1006), 10 seconds (1100), top-left (1200)
run 1: the settings file holds the three choices
run 1: the overlay sits at the top-left of the work area
run 1: the demo cards expire after 10 s; waiting up to 20 s for the overlay to hide
run 1: Quit (id 1003); the app must exit within 5 s
run 2: start toastdeck --demo with no --corner; the saved corner must be used
run 2: Quit (id 1003); the app must exit within 5 s
PASS settings saved, applied and restored
```

Exit code 0.

### Other end-to-end runs (rerun once after the change)

- `scripts/e2e-tray.ps1`: `PASS tray icon at 2278,1380-2318,1440` (exit 0)
- `scripts/e2e-overlay.ps1`: `PASS bottom-right C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-bottom-right.png (window 2065,945-2540,1360)` (exit 0)

### Checks

- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo fmt --all --check`: exit 0.
- `cargo test --locked`: 147 passed, 0 failed, 11 ignored (desktop-only tests are not run here); the lib test run includes the 50 app and cli tests.
- Owner safety, after the runs: `%APPDATA%\toastdeck` does not exist (it did not exist before either); no `toastdeck` process is running; no `toastdeck-e2e-*` folder is left in `%TEMP%`; the Run key has no `toastdeck` value. Menu id 1004 is never sent by any script.
- `scripts/e2e-settings.ps1` contains only ASCII characters.

### Not verified here

- Start with Windows writing the real Run key with `start_with_windows=true` was not exercised (by design; the owner must confirm the app starts at sign-in).
- High priority was not checked against the process priority class in the end-to-end run (the unit test `priority_goes_up_then_back_to_normal` covers the call).
- Sound has no effect yet (R7).

## Evidence

```text
$ cargo test --locked --lib -- app:: cli::

running 50 tests
test app::tests::access_event_is_read ... ok
test app::tests::apply_action_dismiss_all_keeps_sticky_cards ... ok
test app::tests::apply_event_access_request_answers_the_reply ... ok
test app::tests::card_hit_with_unsafe_app_id_only_dismisses ... ok
test app::tests::apply_event_push_adds_a_card ... ok
test app::tests::clear_all_command_with_only_sticky_cards_changes_nothing ... ok
test app::tests::expire_cards_with_no_limit_keeps_everything ... ok
test app::tests::menu_state_carries_the_settings ... ok
test app::tests::card_hit_without_app_id_only_dismisses ... ok
test app::tests::clear_all_command_dismisses_non_sticky_cards ... ok
test app::tests::clear_all_hit_dismisses_all ... ok
test app::tests::close_hit_dismisses_the_card ... ok
test app::tests::demo_toasts_have_distinct_ids ... ok
test app::tests::apply_event_remove_removes_it ... ok
test app::tests::expire_cards_reports_no_change_when_nothing_expired ... ok
test app::tests::card_hit_opens_when_the_app_id_is_safe ... ok
test app::tests::hit_out_of_range_is_none ... ok
test app::tests::expire_cards_removes_old_cards ... FAILED
test app::tests::apply_event_access_leaves_the_deck_alone ... ok
test app::tests::non_settings_commands_change_nothing ... ok
test app::tests::menu_state_counts_the_cards ... ok
test app::tests::other_events_have_no_access ... ok
test app::tests::quit_command_asks_to_quit ... ok
test app::tests::retry_command_asks_for_retry ... ok
test app::tests::safe_app_id_rejects_quotes_dots_and_empty ... ok
test app::tests::safe_app_id_accepts_package_and_path_forms ... ok
test app::tests::set_corner_changes_and_reports ... FAILED
test app::tests::set_duration_changes_and_reports ... FAILED
test app::tests::set_duration_to_the_same_value_is_none ... ok
test app::tests::toggle_high_priority_flips_and_reports ... FAILED
test app::tests::toggle_sound_flips_and_reports ... FAILED
test app::tests::toggle_start_with_windows_flips_and_reports ... FAILED
test cli::tests::access_line_uses_the_label ... ok
test cli::tests::access_request_has_no_line ... ok
test cli::tests::corner_and_demo_in_any_order ... ok
test cli::tests::corner_flag_sets_the_corner ... ok
test cli::tests::corner_flag_with_unknown_name_is_an_error ... ok
test cli::tests::corner_flag_without_value_is_an_error ... ok
test cli::tests::corner_with_dump_toasts_is_an_error ... ok
test cli::tests::demo_flag_sets_demo ... ok
test cli::tests::dump_toasts_flag ... ok
test cli::tests::no_arguments_runs ... ok
test cli::tests::dump_toasts_with_out_path ... ok
test cli::tests::out_without_dump_is_an_error ... ok
test cli::tests::out_without_value_is_an_error ... ok
test cli::tests::push_line_without_app_shows_a_dash ... ok
test cli::tests::push_line_shows_title_body_and_app ... ok
test cli::tests::remove_line ... ok
test cli::tests::repeated_corner_is_an_error ... ok
test cli::tests::unknown_argument_is_an_error ... ok

failures:

---- app::tests::expire_cards_removes_old_cards stdout ----

thread 'app::tests::expire_cards_removes_old_cards' (13176) panicked at src\app.rs:875:9:
assertion failed: expire_cards(&mut deck, &settings, now_at(100))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- app::tests::set_corner_changes_and_reports stdout ----

thread 'app::tests::set_corner_changes_and_reports' (18440) panicked at src\app.rs:833:9:
assertion `left == right` failed
  left: None
 right: Corner(TopLeft)

---- app::tests::set_duration_changes_and_reports stdout ----

thread 'app::tests::set_duration_changes_and_reports' (19104) panicked at src\app.rs:823:9:
assertion `left == right` failed
  left: None
 right: Duration(Minute)

---- app::tests::toggle_high_priority_flips_and_reports stdout ----

thread 'app::tests::toggle_high_priority_flips_and_reports' (23344) panicked at src\app.rs:780:9:
assertion `left == right` failed
  left: None
 right: HighPriority(true)

---- app::tests::toggle_sound_flips_and_reports stdout ----

thread 'app::tests::toggle_sound_flips_and_reports' (14832) panicked at src\app.rs:795:9:
assertion `left == right` failed
  left: None
 right: Sound(false)

---- app::tests::toggle_start_with_windows_flips_and_reports stdout ----

thread 'app::tests::toggle_start_with_windows_flips_and_reports' (8552) panicked at src\app.rs:765:9:
assertion `left == right` failed
  left: None
 right: StartWithWindows(true)


failures:
    app::tests::expire_cards_removes_old_cards
    app::tests::set_corner_changes_and_reports
    app::tests::set_duration_changes_and_reports
    app::tests::toggle_high_priority_flips_and_reports
    app::tests::toggle_sound_flips_and_reports
    app::tests::toggle_start_with_windows_flips_and_reports

test result: FAILED. 44 passed; 6 failed; 0 ignored; 0 measured; 108 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1234-settings-in-the-tray-menu)
warning: unused import: `crate::autostart`
  --> src\app.rs:13:5
   |
13 | use crate::autostart;
   |     ^^^^^^^^^^^^^^^^
   |
   = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `self`
  --> src\app.rs:21:23
   |
21 | use crate::settings::{self, CardDuration, Settings};
   |                       ^^^^

warning: `toastdeck` (lib test) generated 2 warnings (run `cargo fix --lib -p toastdeck --tests` to apply 2 suggestions)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.71s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-2f842895c55c9f30.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib -- app:: cli::

running 50 tests
test app::tests::access_event_is_read ... ok
test app::tests::apply_event_remove_removes_it ... ok
test app::tests::card_hit_with_unsafe_app_id_only_dismisses ... ok
test app::tests::demo_toasts_have_distinct_ids ... ok
test app::tests::apply_action_dismiss_all_keeps_sticky_cards ... ok
test app::tests::expire_cards_reports_no_change_when_nothing_expired ... ok
test app::tests::apply_event_access_request_answers_the_reply ... ok
test app::tests::apply_event_access_leaves_the_deck_alone ... ok
test app::tests::card_hit_without_app_id_only_dismisses ... ok
test app::tests::clear_all_command_dismisses_non_sticky_cards ... ok
test app::tests::clear_all_command_with_only_sticky_cards_changes_nothing ... ok
test app::tests::clear_all_hit_dismisses_all ... ok
test app::tests::apply_event_push_adds_a_card ... ok
test app::tests::expire_cards_removes_old_cards ... ok
test app::tests::expire_cards_with_no_limit_keeps_everything ... ok
test app::tests::card_hit_opens_when_the_app_id_is_safe ... ok
test app::tests::hit_out_of_range_is_none ... ok
test app::tests::menu_state_counts_the_cards ... ok
test app::tests::menu_state_carries_the_settings ... ok
test app::tests::close_hit_dismisses_the_card ... ok
test app::tests::non_settings_commands_change_nothing ... ok
test app::tests::other_events_have_no_access ... ok
test app::tests::quit_command_asks_to_quit ... ok
test app::tests::retry_command_asks_for_retry ... ok
test app::tests::safe_app_id_accepts_package_and_path_forms ... ok
test app::tests::safe_app_id_rejects_quotes_dots_and_empty ... ok
test app::tests::set_corner_changes_and_reports ... ok
test app::tests::set_duration_changes_and_reports ... ok
test app::tests::set_duration_to_the_same_value_is_none ... ok
test app::tests::toggle_high_priority_flips_and_reports ... ok
test app::tests::toggle_sound_flips_and_reports ... ok
test app::tests::toggle_start_with_windows_flips_and_reports ... ok
test cli::tests::access_line_uses_the_label ... ok
test cli::tests::access_request_has_no_line ... ok
test cli::tests::corner_and_demo_in_any_order ... ok
test cli::tests::corner_flag_sets_the_corner ... ok
test cli::tests::corner_flag_with_unknown_name_is_an_error ... ok
test cli::tests::corner_flag_without_value_is_an_error ... ok
test cli::tests::corner_with_dump_toasts_is_an_error ... ok
test cli::tests::demo_flag_sets_demo ... ok
test cli::tests::dump_toasts_flag ... ok
test cli::tests::dump_toasts_with_out_path ... ok
test cli::tests::no_arguments_runs ... ok
test cli::tests::out_without_dump_is_an_error ... ok
test cli::tests::out_without_value_is_an_error ... ok
test cli::tests::push_line_shows_title_body_and_app ... ok
test cli::tests::push_line_without_app_shows_a_dash ... ok
test cli::tests::remove_line ... ok
test cli::tests::repeated_corner_is_an_error ... ok
test cli::tests::unknown_argument_is_an_error ... ok

test result: ok. 50 passed; 0 failed; 0 ignored; 0 measured; 108 filtered out; finished in 0.00s

    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-2f842895c55c9f30.exe)
exit 0
```

