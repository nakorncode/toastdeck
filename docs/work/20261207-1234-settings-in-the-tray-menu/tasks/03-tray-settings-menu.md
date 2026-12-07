---
id: 03
status: open
blocked_by: [02]
owns: [src/tray/menu.rs, src/tray/window.rs]
verify: cargo test --locked --lib tray:: -- --include-ignored
test_first: true
---

# Settings items in the tray menu

## Goal

The tray menu gains a `Settings` submenu with three checkable items and two radio submenus, and each choice becomes a `TrayCommand` with a fixed id.

## Acceptance

- [ ] `cargo test --locked --lib tray:: -- --include-ignored` passes with every test named below and the existing tray tests
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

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

