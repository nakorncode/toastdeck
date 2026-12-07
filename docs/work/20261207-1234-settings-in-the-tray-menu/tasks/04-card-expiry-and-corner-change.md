---
id: 04
status: done
blocked_by: [03]
owns: [src/deck.rs, src/overlay/window.rs]
verify: cargo test --locked --lib -- deck:: overlay::window:: --include-ignored
test_first: true
---

# Card expiry, a timer tick and a corner change

## Goal

The deck can drop cards older than a limit, the overlay can send a once-per-second tick, and the overlay's corner can change while it runs.

## Acceptance

- [x] `cargo test --locked --lib -- deck:: overlay::window:: --include-ignored` passes with every test named below and the existing ones
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. Read `src/deck.rs`, `src/overlay/window.rs`, `src/model.rs`. `src/app.rs` matches on `UiMessage`; a new variant makes that match non-exhaustive, so add the smallest arm there that keeps it compiling (`UiMessage::Tick => {}` or the existing wildcard); the wiring task fills it in. No new dependency.

`src/deck.rs`: `pub fn expire(&mut self, now: SystemTime, max_age: Duration) -> usize` removes every non-sticky toast whose age (`now.duration_since(received)`, or zero when `received` is later than `now`) is greater than `max_age`, and returns how many were removed; order of the others is kept. Tests: `expire_removes_cards_older_than_the_limit`, `expire_keeps_cards_at_or_below_the_limit`, `expire_never_removes_sticky_cards`, `expire_treats_a_future_card_as_new`, `expire_keeps_the_order`, `expire_on_an_empty_deck_is_zero`. Build toasts with `received` set from a fixed `SystemTime::UNIX_EPOCH + Duration` so the tests do not depend on the clock.

`src/overlay/window.rs`: `UiMessage` gains `Tick`. `Overlay::set_timer(&mut self, on: bool)` calls `SetTimer(hwnd, 1, 1000, None)` or `KillTimer(hwnd, 1)` (no change when already in that state; a failure is ignored); the window procedure delivers `WM_TIMER` with id 1 as `UiMessage::Tick`. `Overlay::set_corner(&mut self, corner: Corner)` stores the corner used by the next `render` and by `corner()`; it does not redraw. `Drop` kills the timer. Tests (ignored, need a desktop): `timer_delivers_ticks` (a handler counts `Tick`; `set_timer(true)`; pump messages for at most 3 s until two ticks; `set_timer(false)`; no further ticks within 1.5 s), `set_corner_moves_the_window_on_the_next_render` (render two toasts, read `GetWindowRect`, `set_corner` to the opposite horizontal side, render again, the left edge changed).

## Evidence

```text
$ cargo test --locked --lib -- deck:: overlay::window:: --include-ignored

running 23 tests
test deck::tests::with_limit_zero_becomes_one ... ok
test deck::tests::dismiss_all_keeps_sticky_cards ... ok
test deck::tests::expire_keeps_cards_at_or_below_the_limit ... ok
test deck::tests::expire_treats_a_future_card_as_new ... ok
test deck::tests::limit_never_drops_sticky_cards ... ok
test deck::tests::expire_removes_cards_older_than_the_limit ... FAILED
test deck::tests::expire_keeps_the_order ... FAILED
test deck::tests::push_appends_in_arrival_order ... ok
test deck::tests::expire_never_removes_sticky_cards ... FAILED
test deck::tests::push_same_id_replaces_in_place ... ok
test deck::tests::remove_reports_whether_it_removed ... ok
test deck::tests::expire_on_an_empty_deck_is_zero ... ok
test overlay::window::tests::dpi_scale_at_144_is_one_and_a_half ... ok
test overlay::window::tests::dpi_scale_at_96_is_one ... ok
test deck::tests::limit_drops_the_oldest_non_sticky_card ... ok
test overlay::window::tests::dpi_scale_of_zero_is_one ... ok
test deck::tests::limit_may_be_exceeded_only_by_sticky_cards ... ok
test overlay::window::tests::signed_lparam_coordinates_decode_negative_values ... ok
test overlay::window::tests::hit_test_finds_the_close_button ... ok
test overlay::window::tests::overlay_shows_and_hides ... ok
test overlay::window::tests::set_corner_moves_the_window_on_the_next_render ... FAILED
test overlay::window::tests::wake_handle_reaches_the_handler ... ok
test overlay::window::tests::timer_delivers_ticks ... FAILED

failures:

---- deck::tests::expire_removes_cards_older_than_the_limit stdout ----

thread 'deck::tests::expire_removes_cards_older_than_the_limit' (15444) panicked at src\deck.rs:239:9:
assertion `left == right` failed
  left: 0
 right: 1

---- deck::tests::expire_keeps_the_order stdout ----

thread 'deck::tests::expire_keeps_the_order' (20284) panicked at src\deck.rs:280:9:
assertion `left == right` failed
  left: 0
 right: 2
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- deck::tests::expire_never_removes_sticky_cards stdout ----

thread 'deck::tests::expire_never_removes_sticky_cards' (9880) panicked at src\deck.rs:259:9:
assertion `left == right` failed
  left: 0
 right: 1

---- overlay::window::tests::set_corner_moves_the_window_on_the_next_render stdout ----

thread 'overlay::window::tests::set_corner_moves_the_window_on_the_next_render' (21244) panicked at src\overlay\window.rs:1153:9:
assertion `left != right` failed: the left edge did not move
  left: 2065
 right: 2065

---- overlay::window::tests::timer_delivers_ticks stdout ----

thread 'overlay::window::tests::timer_delivers_ticks' (22912) panicked at src\overlay\window.rs:1127:13:
two ticks did not arrive within 3 s


failures:
    deck::tests::expire_keeps_the_order
    deck::tests::expire_never_removes_sticky_cards
    deck::tests::expire_removes_cards_older_than_the_limit
    overlay::window::tests::set_corner_moves_the_window_on_the_next_render
    overlay::window::tests::timer_delivers_ticks

test result: FAILED. 18 passed; 5 failed; 0 ignored; 0 measured; 124 filtered out; finished in 3.28s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1234-settings-in-the-tray-menu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.60s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-2f842895c55c9f30.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib -- deck:: overlay::window:: --include-ignored

running 23 tests
test overlay::window::tests::dpi_scale_at_144_is_one_and_a_half ... ok
test deck::tests::expire_on_an_empty_deck_is_zero ... ok
test deck::tests::expire_keeps_the_order ... ok
test deck::tests::expire_keeps_cards_at_or_below_the_limit ... ok
test deck::tests::dismiss_all_keeps_sticky_cards ... ok
test deck::tests::expire_removes_cards_older_than_the_limit ... ok
test deck::tests::expire_treats_a_future_card_as_new ... ok
test deck::tests::limit_drops_the_oldest_non_sticky_card ... ok
test deck::tests::remove_reports_whether_it_removed ... ok
test deck::tests::with_limit_zero_becomes_one ... ok
test deck::tests::push_same_id_replaces_in_place ... ok
test deck::tests::limit_never_drops_sticky_cards ... ok
test overlay::window::tests::dpi_scale_at_96_is_one ... ok
test overlay::window::tests::dpi_scale_of_zero_is_one ... ok
test deck::tests::push_appends_in_arrival_order ... ok
test deck::tests::limit_may_be_exceeded_only_by_sticky_cards ... ok
test deck::tests::expire_never_removes_sticky_cards ... ok
test overlay::window::tests::signed_lparam_coordinates_decode_negative_values ... ok
test overlay::window::tests::overlay_shows_and_hides ... ok
test overlay::window::tests::hit_test_finds_the_close_button ... ok
test overlay::window::tests::set_corner_moves_the_window_on_the_next_render ... ok
test overlay::window::tests::wake_handle_reaches_the_handler ... ok
test overlay::window::tests::timer_delivers_ticks ... ok

test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 124 filtered out; finished in 3.76s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1234-settings-in-the-tray-menu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.53s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-2f842895c55c9f30.exe)
exit 0
```

