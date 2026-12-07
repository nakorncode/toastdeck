---
id: 20261207-1221-tray-icon-and-menu
status: active
created: 2026-12-07T12:21:00+07:00
kind: feature
---

# A tray icon with a menu to retry capture, clear all cards and quit

## Problem

toastdeck has no way to stop it, and no sign that it is running when no card is on screen: its overlay window is hidden while the deck is empty, and the only way to quit is Task Manager. The tray icon is the app's home in Windows. This work adds it, with a small menu. The settings window belongs to the next row (R6), so the menu gains its Settings entry there.

Size: full spec, four tasks. They are written for a weaker implementer; every public item is named.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The tray icon lives on its own message-only window (class `ToastdeckTray`) on the UI thread, and uses `Shell_NotifyIconW`; it shares the message loop of the overlay | A tray icon needs a window that receives its messages; a separate window keeps the overlay code free of tray code | assistant |
| D2 | The menu holds `Retry notification access`, `Clear all` and `Quit`, with a separator before `Quit`; the Settings entry arrives with the settings row, which owns the settings window | There is no settings window to open yet, and a dead entry in a menu is worse than a missing one | assistant; the roadmap row R5 names settings, R6 owns it |
| D3 | `Retry notification access` is enabled only when capture access is not allowed; `Clear all` is enabled only when the deck is not empty; both are decided when the menu opens | The menu shows what can be done now | assistant |
| D4 | A left or right click on the icon opens the menu at the cursor; nothing else (no double click) | One simple rule that works the same for mouse and keyboard | the earlier project did the same |
| D5 | The icon is the executable's embedded icon (resource id 1) at the small-icon size; when the resource is missing (for example in a test binary) the default application icon is used | The brand icon is already embedded; the fallback keeps tests working | docs/work 20261207-1132-brand-icon-set |
| D6 | When Explorer restarts (the `TaskbarCreated` broadcast), the icon is added again | Without it the icon disappears after an Explorer crash and never returns | assistant |
| D7 | The tooltip is `toastdeck` when the deck is empty and `toastdeck - N notifications` otherwise (`1 notification` for one), cut to the 127 UTF-16 units Windows allows | The user can see the count without opening anything | assistant |
| D8 | The tray window also accepts each menu command as a `WM_COMMAND` message, and the menu runs through the same path | An end-to-end script can then drive Quit and Clear all without a mouse | assistant |
| D9 | Quit ends the message loop; on the way out the icon is removed and the capture thread is stopped | A leftover icon in the tray after the process ended is a known Windows annoyance | assistant |
| D10 | A normal start takes a named mutex; a second normal start exits at once with code 0. `--demo` and `--dump-toasts` do not take it | Two copies would capture each toast twice and show two tray icons | assistant |

Withdrawn: a Settings entry that does nothing; a double-click action; a balloon tip on start.

## Acceptance

- [ ] `cargo test --locked --lib` passes, with unit tests for the menu model, the tooltip text, the command mapping and the single-instance guard
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass
- [ ] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [ ] `scripts/e2e-tray.ps1` starts `toastdeck.exe`, finds the tray window, confirms the icon has a rectangle on the taskbar (`Shell_NotifyIconGetRect`), starts a second copy and sees it exit, sends `Quit` and sees the process end within 5 seconds, and prints `PASS` (exit 0) or `FAIL <reason>` (exit 1)
- [ ] After the process ends the icon is gone (no stale rectangle)

## Out of scope

- The Settings entry and window (R6), sound (R7), icon variants for state (R8)
- Showing or hiding the overlay from the tray, a pause mode

## Technical shape

`tray::menu` is pure: `MenuState`, `MenuItem`, `TrayCommand`, `menu_items`, `command_for_id`, `tooltip`. `tray::window` holds `Tray`, the message-only window, the notification icon, the popup menu and a thread-local callback for `TrayCommand`. `instance` holds the named-mutex guard. `app` creates the tray and the guard, keeps the capture handle so Retry can call it, and tells the tray the card count and access state.

Tasks run one after another: 01 menu model, 02 tray window, 03 wiring and single instance, 04 e2e script and README.

## Risks and unverified facts

- Whether `Shell_NotifyIconGetRect` finds an icon that Windows has moved into the overflow flyout is unverified; the script reports what it saw.
- The popup menu cannot be driven from a script on this machine; it is checked by reading the code and through the `WM_COMMAND` path.

## Provenance

- docs/decisions/20261207-1139-app-threading-model.md
- docs/decisions/20261207-1129-runtime-dependency-policy.md
