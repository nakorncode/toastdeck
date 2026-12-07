---
id: 02
status: open
blocked_by: [01]
owns: [src/tray/mod.rs, src/tray/window.rs, Cargo.toml, Cargo.lock]
verify: cargo test --locked --lib tray::window:: -- --include-ignored
test_first: true
---

# The tray window, icon and popup menu

## Goal

`tray::window::Tray` owns a message-only window and a notification-area icon, shows the popup menu built from `tray::menu`, and reports each chosen `TrayCommand` to a callback.

## Acceptance

- [ ] `cargo test --locked --lib tray::window:: -- --include-ignored` passes (the ignored tests need a real desktop session and run here)
- [ ] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo. `src/tray/mod.rs` gains `pub mod window;`. `Cargo.toml` gains `windows` features only, no new crate; `Win32_UI_Shell` and `Win32_UI_WindowsAndMessaging` are already enabled; add what else is needed (for example `Win32_System_LibraryLoader` is already there). Keep them to what is used.

Style references already in the repo: `src/overlay/window.rs` (class registration, thread-local handler with `try_borrow_mut`, `WakeHandle`, `Drop` that destroys the window, small `unsafe` blocks with a SAFETY comment). Follow the same style.

`src/tray/window.rs` public interface:

- `pub const TRAY_CLASS: &str = "ToastdeckTray";` (the class name used by the window; the e2e script finds the window by it). `pub const ICON_ID: u32 = 1;` (the `uID` of the notification icon).
- `pub struct Tray` with `pub fn new(on_command: Box<dyn FnMut(TrayCommand)>) -> windows::core::Result<Tray>`: registers the window class once, creates a message-only window (`HWND_MESSAGE` parent), registers the `TaskbarCreated` message with `RegisterWindowMessageW`, stores the callback in a thread-local, and adds the icon with `Shell_NotifyIconW(NIM_ADD, ...)` (callback message `WM_APP + 1`, flags `NIF_MESSAGE | NIF_ICON | NIF_TIP`, then `NIM_SETVERSION` with `NOTIFYICON_VERSION_4`). The icon is `LoadImageW` of resource id 1 from the module (`IMAGE_ICON`, small-icon metrics `SM_CXSMICON`/`SM_CYSMICON`); when it fails use `LoadIconW(None, IDI_APPLICATION)`.
- `pub fn set_state(&mut self, state: MenuState)`: stores the state used the next time the menu opens, and updates the tooltip with `menu::tooltip(state.cards)` through `NIM_MODIFY` (only when the text changed).
- `pub fn hwnd_value(&self) -> isize` for tests and scripts.
- Window procedure: on the callback message with version 4, the event is in the low word of `lparam`; `WM_LBUTTONUP`, `WM_RBUTTONUP` and `WM_CONTEXTMENU` open the popup menu at the cursor: `SetForegroundWindow(hwnd)`, `CreatePopupMenu`, append the items of `menu_items(state)` (`MF_STRING`, plus `MF_GRAYED` when disabled, `MF_SEPARATOR` for a separator), `TrackPopupMenu` with `TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON` and the cursor position, then `DestroyMenu` and `PostMessageW(hwnd, WM_NULL)`. A chosen id goes to the same `dispatch_id` function as a `WM_COMMAND` whose low word is the id (D8): `command_for_id`, then the callback, ignoring an unknown id and a busy callback (`try_borrow_mut`). The `TaskbarCreated` message re-adds the icon (and sets its version again). `WM_DESTROY` does nothing more.
- `Drop for Tray`: `Shell_NotifyIconW(NIM_DELETE, ...)` then `DestroyWindow`; also clears the thread-local callback.
- No `unwrap` or `expect` in non-test code; a failed `Shell_NotifyIconW` is ignored (the icon is a convenience, the app still works) except that `new` returns the error when the window cannot be created.
- Pure helper (testable): `fn tip_units(text: &str) -> [u16; 128]` that copies the tooltip, NUL-terminated and cut at 127 units.

Tests: pure, always run: `tip_units_is_nul_terminated_and_cut` (a 300-character string fills 127 units then NUL), `tip_units_copies_short_text`. Ignored (`#[ignore = "needs a desktop session"]`): `tray_adds_and_removes_its_icon` (new; `Shell_NotifyIconGetRect` with `NOTIFYICONIDENTIFIER { hWnd, uID: ICON_ID }` returns a non-empty rectangle; after dropping the `Tray` it fails), `wm_command_reaches_the_callback` (callback records commands in an `Rc<RefCell<Vec<_>>>`; `SendMessageW(hwnd, WM_COMMAND, ID_CLEAR_ALL, 0)` leads to `ClearAll`; an unknown id leads to nothing), `set_state_updates_the_tooltip_without_error`. Tests that touch the window run on the test's own thread and are self-contained.

## Evidence

