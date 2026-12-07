---
id: 03
status: done
blocked_by: [02]
owns: [src/tray/menu.rs, src/tray/window.rs]
verify: cargo test --locked --lib tray:: -- --include-ignored
test_first: true
---

# Settings items in the tray menu

## Goal

The tray menu gains a `Settings` submenu with three checkable items and two radio submenus, and each choice becomes a `TrayCommand` with a fixed id.

## Acceptance

- [x] `cargo test --locked --lib tray:: -- --include-ignored` passes with every test named below and the existing tray tests
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. Read `src/tray/menu.rs`, `src/tray/window.rs`, `src/settings.rs` (finished). `src/app.rs` constructs `MenuState`; changing `MenuState` breaks it, so make the smallest compatible change there: add `settings: Settings::default()` where `MenuState` is built (`src/app.rs` is otherwise not yours; the wiring task replaces that line). No new dependency.

`src/tray/menu.rs`:
- `MenuState` gains `pub settings: crate::settings::Settings`.
- `TrayCommand` (still `Clone, Copy, Debug, PartialEq, Eq`) gains `ToggleStartWithWindows`, `ToggleHighPriority`, `ToggleSound`, `SetDuration(CardDuration)`, `SetCorner(Corner)`.
- Ids: `ID_START_WITH_WINDOWS = 1004`, `ID_HIGH_PRIORITY = 1005`, `ID_SOUND = 1006`, `ID_DURATION_BASE = 1100` (id = base + index in `CardDuration::ALL`), `ID_CORNER_BASE = 1200` (id = base + index in `Corner::ALL`). `command_for_id` and `id_for_command` cover all of them; any other id is `None`.
- `MenuItem` gains `Check { id: u32, label: &'static str, checked: bool }`, `Radio { id: u32, label: &'static str, selected: bool }` and `Submenu { label: &'static str, items: Vec<MenuItem> }` (keep `Command` and `Separator`; `MenuItem` stays `Clone, Debug, PartialEq, Eq`).
- `menu_items(state)` order: `Retry notification access`, `Clear all`, `Submenu "Settings"` holding `Check "Start with Windows"` (checked = `start_with_windows`), `Check "High priority"`, `Check "Play sound"`, `Separator`, `Submenu "Card duration"` (five `Radio` items with the `CardDuration::label` texts, the current one selected) and `Submenu "Screen corner"` (four `Radio` items labelled `Top left`, `Top right`, `Bottom left`, `Bottom right`, the current one selected); then `Separator`, then `Quit`.
- Tests added: `settings_submenu_follows_the_settings`, `duration_radio_marks_only_the_current_choice`, `corner_radio_marks_only_the_current_corner`, `setting_ids_round_trip_through_commands`, `duration_and_corner_ids_follow_list_order`, `ids_are_unique` (collect every id the menu can produce and check no duplicates), and keep the existing tests green (update them for the new fields).

`src/tray/window.rs`: build the popup menu recursively from `menu_items`: `Command` as before (grayed when disabled), `Check` and `Radio` as `MF_STRING` with `MF_CHECKED` when checked or selected, `Separator`, and `Submenu` with `CreatePopupMenu` and `AppendMenuW(.., MF_POPUP, submenu, label)`; destroying the top menu destroys its submenus, and every handle is released on all paths. `dispatch_id` and the `WM_COMMAND` path already map ids through `command_for_id`, so they cover the new commands. Add an ignored desktop test `wm_command_reaches_the_callback_for_a_setting` (`SendMessageW` with the sound id gives `ToggleSound`, with `ID_DURATION_BASE + 1` gives `SetDuration(Seconds30)`, with `ID_CORNER_BASE` gives `SetCorner(Corner::TopLeft)` or whichever `Corner::ALL[0]` is). Update the existing tray tests for the new `MenuState` field.

## Evidence

```text
$ cargo test --locked --lib tray:: -- --include-ignored
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1234-settings-in-the-tray-menu)
error[E0004]: non-exhaustive patterns: `menu::TrayCommand::ToggleStartWithWindows`, `menu::TrayCommand::ToggleHighPriority`, `menu::TrayCommand::ToggleSound` and 2 more not covered
   --> src\app.rs:197:11
    |
197 |     match command {
    |           ^^^^^^^ patterns `menu::TrayCommand::ToggleStartWithWindows`, `menu::TrayCommand::ToggleHighPriority`, `menu::TrayCommand::ToggleSound` and 2 more not covered
    |
note: `menu::TrayCommand` defined here
   --> src\tray\menu.rs:31:10
    |
 31 | pub enum TrayCommand {
    |          ^^^^^^^^^^^
...
 39 |     ToggleStartWithWindows,
    |     ---------------------- not covered
 40 |     /// Turn the high-priority setting on or off.
 41 |     ToggleHighPriority,
    |     ------------------ not covered
 42 |     /// Turn the sound setting on or off.
 43 |     ToggleSound,
    |     ----------- not covered
 44 |     /// Choose how long a card stays.
 45 |     SetDuration(CardDuration),
    |     ----------- not covered
 46 |     /// Choose the screen corner the overlay sits in.
 47 |     SetCorner(Corner),
    |     --------- not covered
    = note: the matched value is of type `menu::TrayCommand`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern as shown, or multiple match arms
    |
200 ~         TrayCommand::Quit => Outcome::Quit,
201 ~         _ => todo!(),
    |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `toastdeck` (lib test) due to 1 previous error
exit 101
```

```text
$ cargo test --locked --lib tray:: -- --include-ignored

running 20 tests
test tray::menu::tests::clear_all_is_enabled_only_with_cards ... ok
test tray::menu::tests::corner_radio_marks_only_the_current_corner ... FAILED
test tray::menu::tests::separator_comes_before_quit ... FAILED
test tray::menu::tests::tooltip_for_zero_one_and_many ... ok
test tray::menu::tests::ids_are_unique ... FAILED
test tray::menu::tests::ids_round_trip_through_commands ... ok
test tray::menu::tests::retry_is_enabled_unless_access_is_allowed ... ok
test tray::menu::tests::duration_and_corner_ids_follow_list_order ... FAILED
test tray::menu::tests::setting_ids_round_trip_through_commands ... FAILED
test tray::menu::tests::settings_submenu_follows_the_settings ... FAILED
test tray::menu::tests::tooltip_fits_the_limit ... ok
test tray::menu::tests::duration_radio_marks_only_the_current_choice ... FAILED
test tray::window::tests::tip_units_copies_short_text ... ok
test tray::window::tests::tip_units_is_nul_terminated_and_cut ... ok
test tray::menu::tests::quit_is_always_enabled ... ok
test tray::menu::tests::unknown_id_is_not_a_command ... ok
test tray::window::tests::wm_command_reaches_the_callback ... ok
test tray::window::tests::wm_command_reaches_the_callback_for_a_setting ... FAILED
test tray::window::tests::set_state_updates_the_tooltip_without_error ... ok
test tray::window::tests::tray_adds_and_removes_its_icon ... ok

failures:

---- tray::menu::tests::corner_radio_marks_only_the_current_corner stdout ----

thread 'tray::menu::tests::corner_radio_marks_only_the_current_corner' (19736) panicked at src\tray\menu.rs:215:14:
menu has the submenu
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- tray::menu::tests::separator_comes_before_quit stdout ----

thread 'tray::menu::tests::separator_comes_before_quit' (7600) panicked at src\tray\menu.rs:271:9:
assertion `left == right` failed
  left: 4
 right: 5

---- tray::menu::tests::ids_are_unique stdout ----

thread 'tray::menu::tests::ids_are_unique' (10936) panicked at src\tray\menu.rs:460:13:
assertion `left == right` failed
  left: 3
 right: 15

---- tray::menu::tests::duration_and_corner_ids_follow_list_order stdout ----

thread 'tray::menu::tests::duration_and_corner_ids_follow_list_order' (18160) panicked at src\tray\menu.rs:431:13:
assertion `left == right` failed
  left: 0
 right: 1100

---- tray::menu::tests::setting_ids_round_trip_through_commands stdout ----

thread 'tray::menu::tests::setting_ids_round_trip_through_commands' (23580) panicked at src\tray\menu.rs:413:13:
assertion `left == right` failed
  left: 0
 right: 1004

---- tray::menu::tests::settings_submenu_follows_the_settings stdout ----

thread 'tray::menu::tests::settings_submenu_follows_the_settings' (22860) panicked at src\tray\menu.rs:215:14:
menu has the submenu

---- tray::menu::tests::duration_radio_marks_only_the_current_choice stdout ----

thread 'tray::menu::tests::duration_radio_marks_only_the_current_choice' (18792) panicked at src\tray\menu.rs:215:14:
menu has the submenu

---- tray::window::tests::wm_command_reaches_the_callback_for_a_setting stdout ----

thread 'tray::window::tests::wm_command_reaches_the_callback_for_a_setting' (22984) panicked at src\tray\window.rs:531:13:
assertion `left == right` failed: id 1006
  left: None
 right: Some(ToggleSound)


failures:
    tray::menu::tests::corner_radio_marks_only_the_current_corner
    tray::menu::tests::duration_and_corner_ids_follow_list_order
    tray::menu::tests::duration_radio_marks_only_the_current_choice
    tray::menu::tests::ids_are_unique
    tray::menu::tests::separator_comes_before_quit
    tray::menu::tests::setting_ids_round_trip_through_commands
    tray::menu::tests::settings_submenu_follows_the_settings
    tray::window::tests::wm_command_reaches_the_callback_for_a_setting

test result: FAILED. 12 passed; 8 failed; 0 ignored; 0 measured; 119 filtered out; finished in 0.03s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1234-settings-in-the-tray-menu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.66s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-2f842895c55c9f30.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib tray:: -- --include-ignored

running 20 tests
test tray::menu::tests::duration_and_corner_ids_follow_list_order ... ok
test tray::menu::tests::clear_all_is_enabled_only_with_cards ... ok
test tray::menu::tests::corner_radio_marks_only_the_current_corner ... ok
test tray::menu::tests::duration_radio_marks_only_the_current_choice ... ok
test tray::menu::tests::tooltip_for_zero_one_and_many ... ok
test tray::menu::tests::retry_is_enabled_unless_access_is_allowed ... ok
test tray::menu::tests::separator_comes_before_quit ... ok
test tray::menu::tests::setting_ids_round_trip_through_commands ... ok
test tray::menu::tests::settings_submenu_follows_the_settings ... ok
test tray::menu::tests::tooltip_fits_the_limit ... ok
test tray::menu::tests::unknown_id_is_not_a_command ... ok
test tray::menu::tests::ids_are_unique ... ok
test tray::window::tests::tip_units_copies_short_text ... ok
test tray::window::tests::tip_units_is_nul_terminated_and_cut ... ok
test tray::menu::tests::ids_round_trip_through_commands ... ok
test tray::menu::tests::quit_is_always_enabled ... ok
test tray::window::tests::wm_command_reaches_the_callback_for_a_setting ... ok
test tray::window::tests::wm_command_reaches_the_callback ... ok
test tray::window::tests::set_state_updates_the_tooltip_without_error ... ok
test tray::window::tests::tray_adds_and_removes_its_icon ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 119 filtered out; finished in 0.02s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1234-settings-in-the-tray-menu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.45s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-2f842895c55c9f30.exe)
exit 0
```

