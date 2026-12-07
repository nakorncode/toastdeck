---
id: 02
status: done
blocked_by: [01]
owns: [src/overlay/window.rs, src/overlay/layout.rs]
verify: cargo test --locked --lib -- overlay:: --include-ignored
test_first: false
---

# The new card look, drawn with a palette

## Goal

The overlay draws with the `Palette` it is given, with rounded cards, a soft shadow, an accent bar, a header on its own backdrop and a little more space.

## Acceptance

- [x] `cargo test --locked --lib -- overlay:: --include-ignored` passes (existing tests updated where a size changed)
- [x] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [x] `scripts/e2e-overlay.ps1 -All` still passes

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo. Read `src/theme.rs`, `src/overlay/window.rs`, `src/overlay/layout.rs`.

- `Overlay` keeps a `&'static Palette` (default `&theme::DARK`) and `pub fn set_palette(&mut self, palette: &'static Palette)`; the next `render` uses it. Brushes are created from the palette; recreate them (or set their colour) when it changes. Remove the colour constants of `window.rs`.
- Look (all DIPs): card corner radius 12, border 1; a soft shadow under each card and under the header drawn as 4 rounded rectangles, each 1.5 DIPs larger than the previous one, offset 2 DIPs down, each with the shadow colour at a quarter of its alpha, drawn before the card; an accent bar 3 wide in `palette.accent` inside the left edge of each card (rounded ends, 12 from top and bottom of the card); card text starts `CARD_PAD` plus 6 from the left edge so it clears the bar (keep `layout::text_width()` correct: reduce it by 6 and test); the header row has a rounded backdrop (radius 10) in `palette.header` behind the count text and the `Clear all` button; the count text has 10 DIPs left padding inside it. In `layout.rs`, `LINE_GAP` becomes 3 and `CARD_PAD` 14; update the layout tests that depend on these numbers.
- The window must leave room for the shadow: the layout already has `PAD` 12 around the cards, which is enough; do not draw outside the window.
- Hit rectangles stay the ones of the layout (the accent bar and shadow are drawing only).
- No `unwrap` or `expect` in non-test code; release resources as before.
- Add a layout test `text_width_leaves_room_for_the_accent_bar`.

## Evidence

```text
$ cargo test --locked --lib -- overlay:: --include-ignored

running 29 tests
test overlay::layout::tests::card_height_counts_only_present_lines ... ok
test overlay::layout::tests::clear_button_is_inside_the_header_at_the_right ... ok
test overlay::layout::tests::empty_stack_has_no_header ... ok
test overlay::layout::tests::height_ends_with_padding ... ok
test overlay::layout::tests::hidden_counts_the_left_out_cards ... ok
test overlay::layout::tests::default_corner_is_bottom_right ... ok
test overlay::layout::tests::hit_test_outside_is_none ... ok
test overlay::layout::tests::hit_test_close_before_card ... ok
test overlay::layout::tests::name_round_trips_through_parse ... ok
test overlay::layout::tests::bottom_corner_puts_newest_last ... ok
test overlay::layout::tests::newest_card_is_always_visible ... ok
test overlay::layout::tests::parse_accepts_the_four_names ... ok
test overlay::layout::tests::stack_keeps_newest_when_room_runs_out ... ok
test overlay::layout::tests::scaled_rounds ... ok
test overlay::layout::tests::text_width_leaves_room_for_the_accent_bar ... ok
test overlay::layout::tests::top_corner_puts_newest_first ... ok
test overlay::layout::tests::window_origin_for_each_corner ... ok
test overlay::layout::tests::hit_test_clear_all ... ok
test overlay::window::tests::dpi_scale_at_144_is_one_and_a_half ... ok
test overlay::layout::tests::parse_rejects_other_text ... ok
test overlay::layout::tests::parse_is_case_insensitive ... ok
test overlay::window::tests::dpi_scale_at_96_is_one ... ok
test overlay::window::tests::dpi_scale_of_zero_is_one ... ok
test overlay::window::tests::signed_lparam_coordinates_decode_negative_values ... ok
test overlay::window::tests::wake_handle_reaches_the_handler ... ok
test overlay::window::tests::overlay_shows_and_hides ... ok
test overlay::window::tests::set_corner_moves_the_window_on_the_next_render ... ok
test overlay::window::tests::hit_test_finds_the_close_button ... ok
test overlay::window::tests::timer_delivers_ticks ... ok

test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 163 filtered out; finished in 3.81s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1303-card-polish-themes-and-animation)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2.34s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-7ceace5f34d15eac.exe)
exit 0
```


Checks run after verify (all in the worktree, CARGO_TARGET_DIR set):
- cargo clippy --locked --all-targets -- -D warnings: exit 0.
- cargo fmt --all, then cargo fmt --all -- --check: exit 0.
- cargo test --locked: 180 passed, 0 failed, 12 ignored (lib); 2 passed in the other test target.
- scripts/e2e-overlay.ps1 -All: PASS for top-left, top-right, bottom-left and bottom-right.

Screenshot (bottom-right): rounded cards with a thin border, an indigo accent bar inside each left edge, a dark header backdrop with the count text padded from the left and the Clear all button inside it. No clipping and no overlap; body text is trimmed with an ellipsis as before. The shadow is only faintly visible against the dark game background.

Interpretations: each shadow layer grows 1.5 DIPs per side more than the one before (layer i grows 1.5 times i per side). The accent bar sits 4 DIPs from the card's left edge; the spec does not give that offset. ACCENT_ROOM (6) is a new layout constant that text_width() subtracts.
