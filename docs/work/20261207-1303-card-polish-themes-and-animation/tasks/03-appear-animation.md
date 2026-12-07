---
id: 03
status: open
blocked_by: [02]
owns: [src/anim.rs, src/lib.rs, src/overlay/window.rs]
verify: cargo test --locked --lib -- anim:: overlay:: --include-ignored
test_first: true
---

# New cards fade and slide in

## Goal

A card that was not on screen before fades in and slides 16 DIPs from the screen edge of its corner over 180 ms; a frame timer runs only while something animates; Windows' animation setting is respected.

## Acceptance

- [ ] `cargo test --locked --lib -- anim:: overlay:: --include-ignored` passes with every test named below
- [ ] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first for `anim`. Write scratch output outside the repo. Read `src/overlay/window.rs`, `src/overlay/layout.rs` (`Corner`).

`src/anim.rs` (`pub mod anim;` in `src/lib.rs`), pure, no Windows:
- `pub const APPEAR: Duration` = 180 ms and `pub const SLIDE: f32` = 16.0.
- `pub fn ease_out(t: f32) -> f32`: `1 - (1 - t)^3` with `t` clamped to 0..1.
- `pub struct Frame { pub opacity: f32, pub offset_x: f32 }`.
- `pub struct Appear` (Default): `pub fn sync(&mut self, ids: &[&str], now: Instant, animate: bool)`: ids that were not known start animating now (when `animate` is false they start already finished); ids no longer present are forgotten. `pub fn frame(&self, id: &str, now: Instant, from_left: bool) -> Frame`: progress `p = ease_out(elapsed / APPEAR)`; opacity `p`; `offset_x = (1 - p) * SLIDE`, negative when `from_left` (it slides in from the left edge), positive otherwise; an unknown id is a finished frame (`opacity` 1, offset 0). `pub fn is_active(&self, now: Instant) -> bool`: some known id has not finished.
- Tests: `ease_out_starts_at_zero_and_ends_at_one`, `ease_out_is_monotonic`, `new_card_starts_invisible_and_offset`, `card_is_finished_after_the_duration`, `left_corner_slides_from_the_left`, `without_animation_cards_are_finished_at_once`, `known_card_does_not_restart`, `removed_card_is_forgotten`, `idle_state_is_not_active`.

`src/overlay/window.rs`: the `Overlay` owns an `Appear`. `render` calls `sync` with the visible card ids (the app passes toasts; use their ids), asks `frame` for each card, draws the card (its shadow, accent, text, close button) with that opacity (multiply the alpha of every brush, or use a layer) and horizontal offset (in DIPs); the header is not animated. `animate` is false when `SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION)` reports false (read it at each `render`). While `is_active` the overlay runs a second timer (`SetTimer` id 2, 15 ms) that redraws the same toasts and hover; it stores the last toasts and hover for that; when nothing is active it kills the timer. `WM_TIMER` id 2 redraws inside the window procedure and is not delivered to the handler. The existing one-second timer (id 1, `UiMessage::Tick`) is unchanged. The redraw from the timer must not re-enter a borrowed `Overlay`: the overlay is owned by the app, so keep the animation redraw state (the last frame's data and the canvas work) somewhere the window procedure can reach safely, for example a thread-local redraw callback that the app installs, or deliver `UiMessage::Frame` to the handler and let the app call `render` again. Prefer delivering `UiMessage::Frame` and handling it in `app.rs` by calling `overlay.render(deck.toasts(), hover)` (this is the only change allowed in `src/app.rs`: one match arm). Hit testing uses the final positions. Tests (ignored, desktop): `animation_timer_stops_when_cards_are_still` (render one card with animation, pump until `UiMessage::Frame` messages arrive, keep rendering on each, then no more `Frame` within 600 ms after 400 ms). No `unwrap` or `expect` in non-test code.

## Evidence

