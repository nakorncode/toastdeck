---
id: 02
status: done
blocked_by: [01]
owns: [src/overlay/mod.rs, src/overlay/window.rs, Cargo.toml, Cargo.lock]
verify: cargo test --locked --lib overlay::window:: -- --include-ignored
test_first: true
---

# The overlay window and its drawing

## Goal

`overlay::window::Overlay` creates the transparent topmost window, measures and draws the cards from a layout, shows or hides the window, and turns Windows messages into `UiMessage` values for a handler. It knows nothing about the deck or the mailbox.

## Acceptance

- [x] `cargo test --locked --lib overlay::window:: -- --include-ignored` passes (the ignored tests need a real desktop session and run here)
- [x] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo. `src/overlay/mod.rs` gains `pub mod window;`. `Cargo.toml` gains `windows` features only (no new crate): `Foundation_Numerics` (gives `windows::Foundation::Numerics::Vector2`; do NOT add `windows-numerics`), `Win32_Foundation`, `Win32_Graphics_Direct2D`, `Win32_Graphics_Direct2D_Common`, `Win32_Graphics_DirectWrite`, `Win32_Graphics_Dxgi_Common`, `Win32_Graphics_Gdi`, `Win32_System_LibraryLoader`, `Win32_UI_HiDpi`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_WindowsAndMessaging`, and any other the code needs. Keep them to what is used.

A reference for the technique is the owner's earlier project: `G:\NakornCode\git\toastdeck-backup\native\src\overlay.rs` (Direct2D `ID2D1DCRenderTarget`, DirectWrite, `UpdateLayeredWindow`) and its `main.rs` (window class, message loop). Read them, but write fresh code against the current layout module; do not copy its settings, serde or log code, and do not add its crates.

Public interface of `src/overlay/window.rs`:

- `pub enum UiMessage { Wake, MouseMove { x: i32, y: i32 }, MouseLeave, Click { x: i32, y: i32 }, DisplayChanged }` (derive Debug, Clone, Copy, PartialEq, Eq). Coordinates are client pixels.
- `#[derive(Clone, Copy)] pub struct WakeHandle` holding the window handle as an `isize`; it is `Send + Sync`; `pub fn wake(&self)` calls `PostMessageW(WM_APP)` and ignores a failure. This is what the mailbox waker calls from other threads.
- `pub struct Overlay` with `pub fn new(corner: layout::Corner) -> windows::core::Result<Overlay>`: registers a window class once, creates the hidden window with `WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`, creates the Direct2D and DirectWrite resources (Segoe UI), and does not show it. `pub fn wake_handle(&self) -> WakeHandle`. `pub fn render(&mut self, toasts: &[Toast], hover: Option<Hit>)`: with no toasts, hide the window and keep no layout; otherwise measure each card (caption = app name when present, title on one line trimmed with an ellipsis, body on at most `BODY_LINES` lines trimmed with an ellipsis, all wrapped to `layout::text_width()`), call `layout::stack` with the primary monitor work area height (in DIPs) minus twice `MARGIN`, draw the header text `<N> notifications` (N counts every toast; use `1 notification` for one), the `Clear all` button, the cards, close buttons and the hover highlight, then size and place the window with `layout::window_origin` and `UpdateLayeredWindow`, and show it with `SW_SHOWNOACTIVATE`. `pub fn hit_test(&self, x: i32, y: i32) -> Option<Hit>` converts client pixels to DIPs with the current scale and asks the stored layout. `pub fn corner(&self) -> Corner`.
- `pub fn set_handler(handler: Box<dyn FnMut(UiMessage)>)` stores the handler in a thread-local; the window procedure calls it for `WM_APP` (Wake), `WM_MOUSEMOVE` (and starts `TrackMouseEvent` for leave), `WM_MOUSELEAVE`, `WM_LBUTTONUP` (Click), and `WM_DISPLAYCHANGE` / `WM_SETTINGCHANGE` (DisplayChanged). The procedure uses `try_borrow_mut`, so a message that arrives while the handler runs is ignored instead of panicking. It returns 0 for handled messages, `MA_NOACTIVATE` for `WM_MOUSEACTIVATE`, and `DefWindowProcW` otherwise. `pub fn run_message_loop() -> i32` runs `GetMessageW` until `WM_QUIT` and returns its exit code. `pub fn quit()` calls `PostQuitMessage(0)`.
- DPI: the manifest makes the process per-monitor aware v2. Scale = `GetDpiForWindow` / 96 (pure helper `pub fn dpi_scale(dpi: u32) -> f32`, with 0 treated as 96). The layout is in DIPs; the bitmap and window are in pixels (`layout::scaled`). Draw with the render target at 96 dpi after applying a scale transform, or scale every coordinate; either is fine, but text must stay sharp.
- Look: dark rounded cards (radius 10 DIPs) with a thin border, light text, muted caption, a close glyph that highlights on hover, a card highlight on hover, a header button that highlights on hover. Colours are named constants at the top of the file so a later task can theme them. No emoji badges.
- No `unwrap` or `expect` in non-test code; a failed draw is skipped, not fatal. Every `unsafe` block is small and has a one-line comment on why it is sound. Release the GDI objects (`DeleteObject`, `DeleteDC`, `ReleaseDC`) on every path.

Tests: pure, run always: `dpi_scale_at_96_is_one`, `dpi_scale_at_144_is_one_and_a_half`, `dpi_scale_of_zero_is_one`, `signed_lparam_coordinates_decode_negative_values` (a pure `fn point_from_lparam(lparam: isize) -> (i32, i32)` using signed 16-bit halves). Ignored (need a desktop; mark `#[ignore = "needs a desktop session"]`): `overlay_shows_and_hides` (new, render 2 toasts, window visible via `IsWindowVisible`, render none, hidden), `hit_test_finds_the_close_button` (render 2 toasts, take the layout's first card close rect centre in pixels, expect `Hit::Close`), `wake_handle_reaches_the_handler` (set a handler recording messages, call `wake`, run a bounded pump with `PeekMessageW` until the handler saw `UiMessage::Wake`, within 2 s). Tests that touch the window run on the test's own thread; keep each test self-contained.

## Evidence

```text
$ cargo test --locked --lib overlay::window:: -- --include-ignored

running 7 tests
test overlay::window::tests::hit_test_finds_the_close_button ... FAILED
test overlay::window::tests::dpi_scale_at_144_is_one_and_a_half ... FAILED
test overlay::window::tests::wake_handle_reaches_the_handler ... FAILED
test overlay::window::tests::overlay_shows_and_hides ... FAILED
test overlay::window::tests::signed_lparam_coordinates_decode_negative_values ... FAILED
test overlay::window::tests::dpi_scale_of_zero_is_one ... FAILED
test overlay::window::tests::dpi_scale_at_96_is_one ... FAILED

failures:

---- overlay::window::tests::hit_test_finds_the_close_button stdout ----

thread 'overlay::window::tests::hit_test_finds_the_close_button' (11796) panicked at src\overlay\window.rs:67:9:
not yet implemented: create the window and the drawing resources

---- overlay::window::tests::dpi_scale_at_144_is_one_and_a_half stdout ----

thread 'overlay::window::tests::dpi_scale_at_144_is_one_and_a_half' (18052) panicked at src\overlay\window.rs:115:5:
not yet implemented: divide by 96
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- overlay::window::tests::wake_handle_reaches_the_handler stdout ----

thread 'overlay::window::tests::wake_handle_reaches_the_handler' (4524) panicked at src\overlay\window.rs:99:5:
not yet implemented: store the handler in the thread-local slot

---- overlay::window::tests::overlay_shows_and_hides stdout ----

thread 'overlay::window::tests::overlay_shows_and_hides' (19652) panicked at src\overlay\window.rs:67:9:
not yet implemented: create the window and the drawing resources

---- overlay::window::tests::signed_lparam_coordinates_decode_negative_values stdout ----

thread 'overlay::window::tests::signed_lparam_coordinates_decode_negative_values' (24416) panicked at src\overlay\window.rs:121:5:
not yet implemented: decode the low and high signed 16-bit halves

---- overlay::window::tests::dpi_scale_of_zero_is_one stdout ----

thread 'overlay::window::tests::dpi_scale_of_zero_is_one' (3512) panicked at src\overlay\window.rs:115:5:
not yet implemented: divide by 96

---- overlay::window::tests::dpi_scale_at_96_is_one stdout ----

thread 'overlay::window::tests::dpi_scale_at_96_is_one' (19612) panicked at src\overlay\window.rs:115:5:
not yet implemented: divide by 96


failures:
    overlay::window::tests::dpi_scale_at_144_is_one_and_a_half
    overlay::window::tests::dpi_scale_at_96_is_one
    overlay::window::tests::dpi_scale_of_zero_is_one
    overlay::window::tests::hit_test_finds_the_close_button
    overlay::window::tests::overlay_shows_and_hides
    overlay::window::tests::signed_lparam_coordinates_decode_negative_values
    overlay::window::tests::wake_handle_reaches_the_handler

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 61 filtered out; finished in 0.00s

   Compiling windows v0.61.3
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1154-stacked-card-overlay)
warning: field `hwnd` is never read
  --> src\overlay\window.rs:41:5
   |
39 | pub struct WakeHandle {
   |            ---------- field in this struct
40 |     /// The window handle as a plain number, so the handle is `Send` and `Sync`.
41 |     hwnd: isize,
   |     ^^^^
   |
   = note: `WakeHandle` has a derived impl for the trait `Clone`, but this is intentionally ignored during dead code analysis
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `toastdeck` (lib test) generated 1 warning
    Finished `test` profile [unoptimized + debuginfo] target(s) in 20.55s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-150bb3bcd4b82799.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib overlay::window:: -- --include-ignored

running 7 tests
test overlay::window::tests::dpi_scale_at_96_is_one ... ok
test overlay::window::tests::dpi_scale_at_144_is_one_and_a_half ... ok
test overlay::window::tests::dpi_scale_of_zero_is_one ... ok
test overlay::window::tests::signed_lparam_coordinates_decode_negative_values ... ok
test overlay::window::tests::wake_handle_reaches_the_handler ... ok
test overlay::window::tests::overlay_shows_and_hides ... ok
test overlay::window::tests::hit_test_finds_the_close_button ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 61 filtered out; finished in 0.33s

    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-150bb3bcd4b82799.exe)
exit 0
```

```text
$ cargo test --locked --lib overlay::window:: -- --include-ignored

running 7 tests
test overlay::window::tests::dpi_scale_at_144_is_one_and_a_half ... ok
test overlay::window::tests::dpi_scale_at_96_is_one ... ok
test overlay::window::tests::dpi_scale_of_zero_is_one ... ok
test overlay::window::tests::signed_lparam_coordinates_decode_negative_values ... ok
test overlay::window::tests::hit_test_finds_the_close_button ... ok
test overlay::window::tests::overlay_shows_and_hides ... ok
test overlay::window::tests::wake_handle_reaches_the_handler ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 61 filtered out; finished in 0.27s

    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-150bb3bcd4b82799.exe)
exit 0
```

