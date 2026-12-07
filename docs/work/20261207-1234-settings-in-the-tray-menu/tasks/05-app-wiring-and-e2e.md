---
id: 05
status: open
blocked_by: [04]
owns: [src/app.rs, src/cli.rs, src/lib.rs, scripts/e2e-settings.ps1, README.md]
verify: cargo test --locked --lib -- app:: cli::
test_first: true
---

# The settings in the application, and the end-to-end script

## Goal

`app::run` loads the settings, applies them at start, handles every settings command from the tray menu (apply, then save), expires cards after the chosen duration, and `scripts/e2e-settings.ps1` proves it on a real desktop without touching the owner's real settings or Run key.

## Acceptance

- [ ] `cargo test --locked --lib -- app:: cli::` passes with every test named below and the existing ones
- [ ] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [ ] `scripts/e2e-settings.ps1` prints `PASS` (exit 0) or `FAIL <reason>` (exit 1); its output is copied into the task notes
- [ ] The README has a short `## Settings` section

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

## Evidence

