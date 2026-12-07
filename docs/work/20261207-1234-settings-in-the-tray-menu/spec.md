---
id: 20261207-1234-settings-in-the-tray-menu
status: active
created: 2026-12-07T12:34:00+07:00
kind: feature
---

# Settings: start with Windows, high priority, card duration, sound and corner, kept between runs

## Problem

The corner is a command line option, cards never go away by themselves, the app cannot start with Windows and nothing is remembered. The owner asked for a tray icon "with settings": start with Windows with an optional high priority, how long a card stays (default: until dismissed) and sound on or off. This work adds those settings, stores them, and puts them in the tray menu. The sound setting is stored and shown now; the sound row (R7) makes it audible.

Size: full spec, five tasks. They are written for a weaker implementer; every public item is named.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | Settings are checkable items and two radio submenus inside a `Settings` submenu of the tray menu; there is no settings window | The earlier project did it this way and it works; it adds no window, no common-controls manifest entry and almost no code, which fits "light" | the owner's earlier project; the owner asked for the app to be light |
| D2 | The settings are `start_with_windows` (default off), `high_priority` (default off), `card_duration` (default until dismissed), `sound` (default on) and `corner` (default bottom-right) | The owner named the first four; the corner was chosen in the overlay row and must be remembered. Nothing that changes the machine is on by default | the owner's roadmap row R6, 2026-12-07; defaults by assistant |
| D3 | Card duration choices are 10 seconds, 30 seconds, 1 minute, 5 minutes and until dismissed; a card is dismissed when it is older than the choice, counted from the moment it was received; sticky cards never expire | A short list is enough for a menu; the owner's default is "infinite" | the owner's words, 2026-12-06: duration default infinite |
| D4 | The file is plain text, one `key=value` per line, at `%APPDATA%\toastdeck\settings.txt`; unknown keys and bad values are ignored and take their default; the file is written to a temporary name and renamed | No serde and no parser crate (dependency policy); a partly broken file must never stop the app from starting | docs/decisions/20261207-1129-runtime-dependency-policy.md |
| D5 | The environment variable `TOASTDECK_SETTINGS_DIR`, when set, replaces the folder | Tests and scripts must never read or write the owner's real settings | assistant |
| D6 | Start with Windows is the value `toastdeck` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, holding the quoted path of the running executable; turning it off deletes the value. Tests use a private test key and never the real `Run` key | Per user, no admin rights, and the one place Windows documents for it | assistant |
| D7 | High priority sets the process priority class to `HIGH_PRIORITY_CLASS` and falls back to `ABOVE_NORMAL_PRIORITY_CLASS` when Windows refuses; it is applied at start and at each change (off returns to normal) | "High priority" in the owner's words; the earlier project did the same | the owner's earlier project |
| D8 | `--corner` on the command line wins over the saved corner for that run and is not saved; a corner chosen in the menu is saved | The flag is for scripts and bug reports | assistant |
| D9 | A change made in the menu takes effect at once and is saved at once; a failed save is reported on stderr and the app goes on | A settings failure must not take notifications away | assistant |
| D10 | The tray menu ids are fixed: 1001 retry, 1002 clear all, 1003 quit, 1004 start with Windows, 1005 high priority, 1006 sound, 1100 to 1104 duration in list order, 1200 to 1203 corner in `Corner::ALL` order | The end-to-end script drives the app by id through `WM_COMMAND` | assistant |

Withdrawn: a settings window (more code, a manifest change); a JSON file (needs a crate); the Run key through a scheduled task (needs more rights).

## Acceptance

- [x] `cargo test --locked --lib` passes, with unit tests for the file format, the expiry rule, the menu model, the run value quoting and the command mapping
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass
- [x] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [x] `scripts/e2e-settings.ps1` (always with `TOASTDECK_SETTINGS_DIR` set to a temporary folder) shows that a menu command is saved to the file, that the saved corner is used at the next start, and that a card disappears after the chosen duration; it prints `PASS` (exit 0) or `FAIL <reason>` (exit 1)
- [x] The real `Run` key and the owner's real settings file are not touched by any test or script (checked by reading the code and the script)

## Out of scope

- Sound playing (R7); themes and animation (R8); hiding the native banner (R9)
- A settings window; multiple monitors; per-app rules

## Technical shape

`settings` holds the `Settings` record, `CardDuration`, the text format and loading and saving. `autostart` holds the Run key and the process priority. `tray::menu` and `tray::window` grow check items, radio items and a submenu, and new `TrayCommand` values. `deck` gains `expire`. `overlay::window` gains a one-second timer message and a corner change. `app` loads the settings, applies them, handles the new commands and saves.

Tasks run one after another: 01 settings file, 02 autostart and priority, 03 tray settings menu, 04 card expiry and corner change, 05 wiring and the end-to-end script.

## Risks and unverified facts

- Whether Windows refuses `HIGH_PRIORITY_CLASS` for a standard user is unverified; the fallback covers it.
- The Run key write is never exercised against the real key by the tests, so only the owner can confirm the app starts at login; the report says so.

## Provenance

- docs/decisions/20261207-1129-runtime-dependency-policy.md
- docs/decisions/20261207-1139-app-threading-model.md
