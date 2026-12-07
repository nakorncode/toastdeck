---
id: 02
status: done
blocked_by: [01]
owns: [src/tray/mod.rs, src/tray/window.rs, Cargo.toml, Cargo.lock]
verify: cargo test --locked --lib tray::window:: -- --include-ignored
test_first: true
---

# The tray window, icon and popup menu

## Goal

`tray::window::Tray` owns a message-only window and a notification-area icon, shows the popup menu built from `tray::menu`, and reports each chosen `TrayCommand` to a callback.

## Acceptance

- [x] `cargo test --locked --lib tray::window:: -- --include-ignored` passes (the ignored tests need a real desktop session and run here)
- [x] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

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

```text
$ cargo test --locked --lib tray::window:: -- --include-ignored

running 5 tests
test tray::window::tests::tip_units_copies_short_text ... FAILED
test tray::window::tests::tray_adds_and_removes_its_icon ... FAILED
test tray::window::tests::tip_units_is_nul_terminated_and_cut ... FAILED
test tray::window::tests::set_state_updates_the_tooltip_without_error ... FAILED
test tray::window::tests::wm_command_reaches_the_callback ... FAILED

failures:

---- tray::window::tests::tip_units_copies_short_text stdout ----

thread 'tray::window::tests::tip_units_copies_short_text' (20900) panicked at src\tray\window.rs:44:5:
not yet implemented

---- tray::window::tests::tray_adds_and_removes_its_icon stdout ----

thread 'tray::window::tests::tray_adds_and_removes_its_icon' (23968) panicked at src\tray\window.rs:26:9:
not yet implemented

---- tray::window::tests::tip_units_is_nul_terminated_and_cut stdout ----

thread 'tray::window::tests::tip_units_is_nul_terminated_and_cut' (22820) panicked at src\tray\window.rs:44:5:
not yet implemented

---- tray::window::tests::set_state_updates_the_tooltip_without_error stdout ----

thread 'tray::window::tests::set_state_updates_the_tooltip_without_error' (2200) panicked at src\tray\window.rs:26:9:
not yet implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- tray::window::tests::wm_command_reaches_the_callback stdout ----

thread 'tray::window::tests::wm_command_reaches_the_callback' (22108) panicked at src\tray\window.rs:26:9:
not yet implemented


failures:
    tray::window::tests::set_state_updates_the_tooltip_without_error
    tray::window::tests::tip_units_copies_short_text
    tray::window::tests::tip_units_is_nul_terminated_and_cut
    tray::window::tests::tray_adds_and_removes_its_icon
    tray::window::tests::wm_command_reaches_the_callback

test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 97 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1221-tray-icon-and-menu)
warning: field `hwnd` is never read
  --> src\tray\window.rs:19:5
   |
17 | pub struct Tray {
   |            ---- field in this struct
18 |     /// The message-only window; destroyed when the tray is dropped.
19 |     hwnd: HWND,
   |     ^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `toastdeck` (lib test) generated 1 warning
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.42s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-98318375a018c1b2.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib tray::window:: -- --include-ignored

running 5 tests
test tray::window::tests::tip_units_is_nul_terminated_and_cut ... ok
test tray::window::tests::tip_units_copies_short_text ... ok
test tray::window::tests::wm_command_reaches_the_callback ... ok
test tray::window::tests::set_state_updates_the_tooltip_without_error ... ok
test tray::window::tests::tray_adds_and_removes_its_icon ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 97 filtered out; finished in 0.02s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1221-tray-icon-and-menu)
warning: unused import: `std::ffi::c_void`
 --> src\tray\window.rs:7:5
  |
7 | use std::ffi::c_void;
  |     ^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: `toastdeck` (lib test) generated 1 warning (run `cargo fix --lib -p toastdeck --tests` to apply 1 suggestion)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.50s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-98318375a018c1b2.exe)
exit 0
```

```text
$ cargo test --locked --lib tray::window:: -- --include-ignored

running 5 tests
test tray::window::tests::tip_units_copies_short_text ... ok
test tray::window::tests::tip_units_is_nul_terminated_and_cut ... ok
test tray::window::tests::wm_command_reaches_the_callback ... ok
test tray::window::tests::set_state_updates_the_tooltip_without_error ... ok
test tray::window::tests::tray_adds_and_removes_its_icon ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 97 filtered out; finished in 0.02s

    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-98318375a018c1b2.exe)
exit 0
```

