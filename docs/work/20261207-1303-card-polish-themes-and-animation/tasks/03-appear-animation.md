---
id: 03
status: done
blocked_by: [02]
owns: [src/anim.rs, src/lib.rs, src/overlay/window.rs]
verify: cargo test --locked --lib -- anim:: overlay:: --include-ignored
test_first: true
---

# New cards fade and slide in

## Goal

A card that was not on screen before fades in and slides 16 DIPs from the screen edge of its corner over 180 ms; a frame timer runs only while something animates; Windows' animation setting is respected.

## Acceptance

- [x] `cargo test --locked --lib -- anim:: overlay:: --include-ignored` passes with every test named below
- [x] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass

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

```text
$ cargo test --locked --lib -- anim:: overlay:: --include-ignored

running 38 tests
test anim::tests::ease_out_is_monotonic ... ok
test anim::tests::known_card_does_not_restart ... FAILED
test anim::tests::removed_card_is_forgotten ... FAILED
test anim::tests::ease_out_starts_at_zero_and_ends_at_one ... FAILED
test anim::tests::card_is_finished_after_the_duration ... FAILED
test anim::tests::left_corner_slides_from_the_left ... FAILED
test overlay::layout::tests::name_round_trips_through_parse ... ok
test overlay::layout::tests::card_height_counts_only_present_lines ... ok
test overlay::layout::tests::bottom_corner_puts_newest_last ... ok
test overlay::layout::tests::hit_test_clear_all ... ok
test overlay::layout::tests::clear_button_is_inside_the_header_at_the_right ... ok
test overlay::layout::tests::default_corner_is_bottom_right ... ok
test overlay::layout::tests::empty_stack_has_no_header ... ok
test overlay::layout::tests::hidden_counts_the_left_out_cards ... ok
test overlay::layout::tests::height_ends_with_padding ... ok
test overlay::layout::tests::hit_test_close_before_card ... ok
test anim::tests::new_card_starts_invisible_and_offset ... FAILED
test overlay::layout::tests::hit_test_outside_is_none ... ok
test anim::tests::idle_state_is_not_active ... FAILED
test overlay::layout::tests::parse_accepts_the_four_names ... ok
test overlay::layout::tests::newest_card_is_always_visible ... ok
test overlay::layout::tests::parse_is_case_insensitive ... ok
test anim::tests::without_animation_cards_are_finished_at_once ... FAILED
test overlay::layout::tests::scaled_rounds ... ok
test overlay::layout::tests::parse_rejects_other_text ... ok
test overlay::layout::tests::stack_keeps_newest_when_room_runs_out ... ok
test overlay::layout::tests::text_width_leaves_room_for_the_accent_bar ... ok
test overlay::layout::tests::top_corner_puts_newest_first ... ok
test overlay::layout::tests::window_origin_for_each_corner ... ok
test overlay::window::tests::dpi_scale_at_144_is_one_and_a_half ... ok
test overlay::window::tests::dpi_scale_at_96_is_one ... ok
test overlay::window::tests::dpi_scale_of_zero_is_one ... ok
test overlay::window::tests::signed_lparam_coordinates_decode_negative_values ... ok
test overlay::window::tests::wake_handle_reaches_the_handler ... ok
test overlay::window::tests::overlay_shows_and_hides ... ok
test overlay::window::tests::set_corner_moves_the_window_on_the_next_render ... ok
test overlay::window::tests::hit_test_finds_the_close_button ... ok
test overlay::window::tests::timer_delivers_ticks ... ok

failures:

---- anim::tests::known_card_does_not_restart stdout ----

thread 'anim::tests::known_card_does_not_restart' (3288) panicked at src\anim.rs:137:9:
assertion `left == right` failed: a known card started again
  left: 0.0
 right: 1.0

---- anim::tests::removed_card_is_forgotten stdout ----

thread 'anim::tests::removed_card_is_forgotten' (23412) panicked at src\anim.rs:147:9:
assertion `left == right` failed: a removed card still has an animation
  left: 0.0
 right: 1.0

---- anim::tests::ease_out_starts_at_zero_and_ends_at_one stdout ----

thread 'anim::tests::ease_out_starts_at_zero_and_ends_at_one' (10932) panicked at src\anim.rs:71:9:
assertion `left == right` failed
  left: 0.0
 right: 1.0

---- anim::tests::card_is_finished_after_the_duration stdout ----

thread 'anim::tests::card_is_finished_after_the_duration' (22872) panicked at src\anim.rs:102:9:
assertion `left == right` failed
  left: 0.0
 right: 1.0
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- anim::tests::left_corner_slides_from_the_left stdout ----

thread 'anim::tests::left_corner_slides_from_the_left' (23556) panicked at src\anim.rs:115:9:
assertion `left == right` failed
  left: 0.0
 right: -16.0

---- anim::tests::new_card_starts_invisible_and_offset stdout ----

thread 'anim::tests::new_card_starts_invisible_and_offset' (9744) panicked at src\anim.rs:93:9:
assertion `left == right` failed
  left: 0.0
 right: 16.0

---- anim::tests::idle_state_is_not_active stdout ----

thread 'anim::tests::idle_state_is_not_active' (11768) panicked at src\anim.rs:160:9:
assertion `left == right` failed
  left: 0.0
 right: 1.0

---- anim::tests::without_animation_cards_are_finished_at_once stdout ----

thread 'anim::tests::without_animation_cards_are_finished_at_once' (17104) panicked at src\anim.rs:124:9:
assertion `left == right` failed
  left: 0.0
 right: 1.0


failures:
    anim::tests::card_is_finished_after_the_duration
    anim::tests::ease_out_starts_at_zero_and_ends_at_one
    anim::tests::idle_state_is_not_active
    anim::tests::known_card_does_not_restart
    anim::tests::left_corner_slides_from_the_left
    anim::tests::new_card_starts_invisible_and_offset
    anim::tests::removed_card_is_forgotten
    anim::tests::without_animation_cards_are_finished_at_once

test result: FAILED. 30 passed; 8 failed; 0 ignored; 0 measured; 163 filtered out; finished in 3.78s

warning: field `started` is never read
  --> src\anim.rs:36:5
   |
34 | pub struct Appear {
   |            ------ field in this struct
35 |     /// Start of each known card; `None` means the card was shown without animation.
36 |     started: HashMap<String, Option<Instant>>,
   |     ^^^^^^^
   |
   = note: `Appear` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `toastdeck` (lib test) generated 1 warning
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-7ceace5f34d15eac.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib -- anim:: overlay:: --include-ignored

running 39 tests
test anim::tests::ease_out_is_monotonic ... ok
test anim::tests::idle_state_is_not_active ... ok
test anim::tests::ease_out_starts_at_zero_and_ends_at_one ... ok
test anim::tests::left_corner_slides_from_the_left ... ok
test anim::tests::known_card_does_not_restart ... ok
test anim::tests::new_card_starts_invisible_and_offset ... ok
test anim::tests::removed_card_is_forgotten ... ok
test overlay::layout::tests::hit_test_outside_is_none ... ok
test overlay::layout::tests::card_height_counts_only_present_lines ... ok
test overlay::layout::tests::bottom_corner_puts_newest_last ... ok
test overlay::layout::tests::default_corner_is_bottom_right ... ok
test anim::tests::card_is_finished_after_the_duration ... ok
test overlay::layout::tests::empty_stack_has_no_header ... ok
test overlay::layout::tests::hidden_counts_the_left_out_cards ... ok
test overlay::layout::tests::parse_accepts_the_four_names ... ok
test anim::tests::without_animation_cards_are_finished_at_once ... ok
test overlay::layout::tests::name_round_trips_through_parse ... ok
test overlay::layout::tests::newest_card_is_always_visible ... ok
test overlay::layout::tests::clear_button_is_inside_the_header_at_the_right ... ok
test overlay::layout::tests::height_ends_with_padding ... ok
test overlay::layout::tests::parse_is_case_insensitive ... ok
test overlay::layout::tests::hit_test_close_before_card ... ok
test overlay::layout::tests::hit_test_clear_all ... ok
test overlay::layout::tests::parse_rejects_other_text ... ok
test overlay::layout::tests::scaled_rounds ... ok
test overlay::layout::tests::stack_keeps_newest_when_room_runs_out ... ok
test overlay::layout::tests::text_width_leaves_room_for_the_accent_bar ... ok
test overlay::layout::tests::top_corner_puts_newest_first ... ok
test overlay::layout::tests::window_origin_for_each_corner ... ok
test overlay::window::tests::dpi_scale_at_144_is_one_and_a_half ... ok
test overlay::window::tests::dpi_scale_at_96_is_one ... ok
test overlay::window::tests::dpi_scale_of_zero_is_one ... ok
test overlay::window::tests::signed_lparam_coordinates_decode_negative_values ... ok
test overlay::window::tests::hit_test_finds_the_close_button ... ok
test overlay::window::tests::wake_handle_reaches_the_handler ... ok
test overlay::window::tests::set_corner_moves_the_window_on_the_next_render ... ok
test overlay::window::tests::overlay_shows_and_hides ... ok
test overlay::window::tests::animation_timer_stops_when_cards_are_still ... ok
test overlay::window::tests::timer_delivers_ticks ... ok

test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 163 filtered out; finished in 3.80s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1303-card-polish-themes-and-animation)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2.42s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-7ceace5f34d15eac.exe)
exit 0
```

Lead checks after the verify run (debug build, `--locked`):

```text
cargo clippy --locked --all-targets -- -D warnings   exit 0
cargo fmt --all --check                              exit 0
cargo test --locked                                  189 passed, 0 failed, 13 ignored (lib); 2 passed (integration)
scripts/e2e-overlay.ps1 -All                          PASS x4 corners
idle CPU, --demo, 3 s to 8 s                          187.5 ms of CPU in 5 s (3.75 %), debug build
idle CPU, --demo, 10 s to 15 s                        203.1 ms of CPU in 5 s (4.06 %), debug build
```
