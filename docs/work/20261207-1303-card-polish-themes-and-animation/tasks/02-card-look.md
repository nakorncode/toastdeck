---
id: 02
status: open
blocked_by: [01]
owns: [src/overlay/window.rs, src/overlay/layout.rs]
verify: cargo test --locked --lib -- overlay:: --include-ignored
test_first: false
---

# The new card look, drawn with a palette

## Goal

The overlay draws with the `Palette` it is given, with rounded cards, a soft shadow, an accent bar, a header on its own backdrop and a little more space.

## Acceptance

- [ ] `cargo test --locked --lib -- overlay:: --include-ignored` passes (existing tests updated where a size changed)
- [ ] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [ ] `scripts/e2e-overlay.ps1 -All` still passes

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo. Read `src/theme.rs`, `src/overlay/window.rs`, `src/overlay/layout.rs`.

- `Overlay` keeps a `&'static Palette` (default `&theme::DARK`) and `pub fn set_palette(&mut self, palette: &'static Palette)`; the next `render` uses it. Brushes are created from the palette; recreate them (or set their colour) when it changes. Remove the colour constants of `window.rs`.
- Look (all DIPs): card corner radius 12, border 1; a soft shadow under each card and under the header drawn as 4 rounded rectangles, each 1.5 DIPs larger than the previous one, offset 2 DIPs down, each with the shadow colour at a quarter of its alpha, drawn before the card; an accent bar 3 wide in `palette.accent` inside the left edge of each card (rounded ends, 12 from top and bottom of the card); card text starts `CARD_PAD` plus 6 from the left edge so it clears the bar (keep `layout::text_width()` correct: reduce it by 6 and test); the header row has a rounded backdrop (radius 10) in `palette.header` behind the count text and the `Clear all` button; the count text has 10 DIPs left padding inside it. In `layout.rs`, `LINE_GAP` becomes 3 and `CARD_PAD` 14; update the layout tests that depend on these numbers.
- The window must leave room for the shadow: the layout already has `PAD` 12 around the cards, which is enough; do not draw outside the window.
- Hit rectangles stay the ones of the layout (the accent bar and shadow are drawing only).
- No `unwrap` or `expect` in non-test code; release resources as before.
- Add a layout test `text_width_leaves_room_for_the_accent_bar`.

## Evidence

