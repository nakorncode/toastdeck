---
id: 02
status: open
blocked_by: [01]
owns: [src/overlay/mod.rs, src/overlay/window.rs, Cargo.toml, Cargo.lock]
verify: cargo test --locked --lib overlay::window:: -- --include-ignored
test_first: true
---

# The overlay window and its drawing

## Goal

`overlay::window::Overlay` creates the transparent topmost window, measures and draws the cards from a layout, shows or hides the window, and turns Windows messages into `UiMessage` values for a handler. It knows nothing about the deck or the mailbox.

## Acceptance

- [ ] `cargo test --locked --lib overlay::window:: -- --include-ignored` passes (the ignored tests need a real desktop session and run here)
- [ ] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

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

