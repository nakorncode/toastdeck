---
id: 03
status: done
blocked_by: []
owns: [src/overlay]
---

# Arrow over the cards, hand over the buttons

## Goal

Spec decision D7 holds.

## Acceptance

- [x] The overlay window class has the arrow cursor.
- [x] A pure function says that `Hit::ClearAll` and `Hit::Close(_)` want the hand, and `Hit::Card(_)` and `None` the arrow, with a unit test.
- [x] `WM_SETCURSOR` over the client area sets the cursor chosen by the last `render`, and `WM_MOUSEMOVE` sets it again after the handler ran.

## Notes

`src/overlay/window.rs` only. Keep the wanted cursor in a thread local that `Overlay::render` writes
from its `hover` argument; `window_proc` reads it. `register_class` sets `hCursor` with
`LoadCursorW(None, IDC_ARROW)`. `WM_SETCURSOR`: when the low word of `lparam` is `HTCLIENT`, call
`SetCursor` and return `LRESULT(1)`, otherwise fall through to `DefWindowProcW`. Call `SetCursor`
only from the window procedure. Add one ignored desktop test: render with `Some(Hit::Close(0))`,
send `WM_SETCURSOR` with `HTCLIENT`, and compare `GetCursor()` with the loaded hand cursor.

Check: `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`,
`cargo test --locked`.

Done: fmt, clippy and `cargo test --locked` passed (208 and 2 tests); the ignored desktop test of the
hand cursor and the four ignored tray tests passed.
