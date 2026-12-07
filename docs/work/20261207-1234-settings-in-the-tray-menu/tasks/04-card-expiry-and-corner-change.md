---
id: 04
status: open
blocked_by: [03]
owns: [src/deck.rs, src/overlay/window.rs]
verify: cargo test --locked --lib -- deck:: overlay::window:: --include-ignored
test_first: true
---

# Card expiry, a timer tick and a corner change

## Goal

The deck can drop cards older than a limit, the overlay can send a once-per-second tick, and the overlay's corner can change while it runs.

## Acceptance

- [ ] `cargo test --locked --lib -- deck:: overlay::window:: --include-ignored` passes with every test named below and the existing ones
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. Read `src/deck.rs`, `src/overlay/window.rs`, `src/model.rs`. `src/app.rs` matches on `UiMessage`; a new variant makes that match non-exhaustive, so add the smallest arm there that keeps it compiling (`UiMessage::Tick => {}` or the existing wildcard); the wiring task fills it in. No new dependency.

`src/deck.rs`: `pub fn expire(&mut self, now: SystemTime, max_age: Duration) -> usize` removes every non-sticky toast whose age (`now.duration_since(received)`, or zero when `received` is later than `now`) is greater than `max_age`, and returns how many were removed; order of the others is kept. Tests: `expire_removes_cards_older_than_the_limit`, `expire_keeps_cards_at_or_below_the_limit`, `expire_never_removes_sticky_cards`, `expire_treats_a_future_card_as_new`, `expire_keeps_the_order`, `expire_on_an_empty_deck_is_zero`. Build toasts with `received` set from a fixed `SystemTime::UNIX_EPOCH + Duration` so the tests do not depend on the clock.

`src/overlay/window.rs`: `UiMessage` gains `Tick`. `Overlay::set_timer(&mut self, on: bool)` calls `SetTimer(hwnd, 1, 1000, None)` or `KillTimer(hwnd, 1)` (no change when already in that state; a failure is ignored); the window procedure delivers `WM_TIMER` with id 1 as `UiMessage::Tick`. `Overlay::set_corner(&mut self, corner: Corner)` stores the corner used by the next `render` and by `corner()`; it does not redraw. `Drop` kills the timer. Tests (ignored, need a desktop): `timer_delivers_ticks` (a handler counts `Tick`; `set_timer(true)`; pump messages for at most 3 s until two ticks; `set_timer(false)`; no further ticks within 1.5 s), `set_corner_moves_the_window_on_the_next_render` (render two toasts, read `GetWindowRect`, `set_corner` to the opposite horizontal side, render again, the left edge changed).

## Evidence

