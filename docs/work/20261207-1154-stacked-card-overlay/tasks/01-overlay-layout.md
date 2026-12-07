---
id: 01
status: open
blocked_by: []
owns: [src/overlay/mod.rs, src/overlay/layout.rs, src/lib.rs]
verify: cargo test --locked --lib overlay::layout::
test_first: true
---

# Pure layout of the stacked cards

## Goal

`overlay::layout` decides, with no window, where every card goes for a given corner, how many fit, where the header and the buttons are, and what a click at a point hits.

## Acceptance

- [ ] `cargo test --locked --lib overlay::layout::` passes with every test named below
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. `src/lib.rs` gains `pub mod overlay;`; `src/overlay/mod.rs` holds only `pub mod layout;` for now (a later task adds `pub mod window;`). No Windows API in this task, no new dependency. All values are DIPs (device-independent pixels, 96 per inch) and the origin is the window's top-left.

`src/overlay/layout.rs` public items:

- Constants (`pub const`, `i32` unless noted): `OVERLAY_WIDTH = 380`, `PAD = 12`, `GAP = 10` (between cards and below the header), `CARD_PAD = 12`, `CLOSE_SIZE = 24`, `CLOSE_INSET = 8`, `HEADER_HEIGHT = 28`, `CLEAR_WIDTH = 88`, `MARGIN = 16` (window to work-area edge), `LINE_GAP = 2`. Fonts (`f32`): `CAPTION_FONT = 11.0`, `TITLE_FONT = 14.0`, `BODY_FONT = 12.0`, `LINE_FACTOR = 1.4`, `BODY_LINES = 2.0`. `pub fn line_height(font: f32) -> f32` is `font * LINE_FACTOR`. `pub fn text_width() -> i32` is the width available for card text: `OVERLAY_WIDTH - 2*PAD - 2*CARD_PAD - CLOSE_SIZE - CLOSE_INSET`.
- `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Rect { left, top, width, height: i32 }` with `contains(x, y) -> bool` (left and top inclusive, right and bottom exclusive).
- `#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub enum Corner { TopLeft, TopRight, BottomLeft, #[default] BottomRight }` with `pub const ALL: [Corner; 4]`, `pub fn name(self) -> &'static str` giving `top-left`, `top-right`, `bottom-left`, `bottom-right`, and `pub fn parse(text: &str) -> Option<Corner>` (exact names, case-insensitive, no other spelling), plus `is_top(self) -> bool`.
- `#[derive(Clone, Copy, Debug, PartialEq)] pub struct CardSize { pub caption: f32, pub title: f32, pub body: f32 }` (measured text heights, 0.0 when a line is absent) with `pub fn height(self) -> i32`: `2*CARD_PAD` plus the ceiling of the sum of the non-zero parts plus `LINE_GAP` between consecutive non-zero parts.
- `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Hit { Card(usize), Close(usize), ClearAll }`; the index is the card's index in the slice given to `stack` (the deck order, oldest first).
- `#[derive(Clone, Debug, PartialEq, Eq)] pub struct Layout { pub cards: Vec<(usize, Rect)>, pub header: Option<Rect>, pub clear: Option<Rect>, pub width: i32, pub height: i32, pub hidden: usize }`. `cards` lists the visible cards in top-to-bottom order. `header` is `Rect { PAD, PAD, OVERLAY_WIDTH - 2*PAD, HEADER_HEIGHT }`; `clear` is the right-aligned `CLEAR_WIDTH`-wide button inside it, full header height. `hidden` counts cards left out. An empty layout has no header, no clear, no cards, `width = OVERLAY_WIDTH`, `height = 0`, `hidden = 0`.
- `pub fn stack(sizes: &[CardSize], corner: Corner, max_height: i32) -> Layout`. With no sizes, the empty layout. Otherwise the header sits at the top; cards start at `PAD + HEADER_HEIGHT + GAP` and are `OVERLAY_WIDTH - 2*PAD` wide with `GAP` between them. The visible cards are the newest ones (highest indices) that fit: add cards from the newest backward while `bottom_of_last + PAD <= max_height`; the newest card is always visible, even if it alone is taller than `max_height`. Top corners list them newest first (newest directly under the header); bottom corners list the oldest visible first and the newest last (newest at the bottom of the window). `height = bottom_of_last + PAD`.
- `pub fn close_rect(card: Rect) -> Rect`: `CLOSE_SIZE` square, `CLOSE_INSET` from the card's top and right edges.
- `Layout::hit_test(&self, x: i32, y: i32) -> Option<Hit>`: ClearAll first, then a card's close rect, then the card body, else `None`.
- `pub fn window_origin(corner: Corner, work: Rect, width: i32, height: i32, margin: i32) -> (i32, i32)`: the window's top-left so that it sits `margin` from the corner of `work`.
- `pub fn scaled(value: i32, scale: f32) -> i32`: `(value as f32 * scale).round() as i32`.

Tests (pure): `parse_accepts_the_four_names`, `parse_is_case_insensitive`, `parse_rejects_other_text`, `default_corner_is_bottom_right`, `name_round_trips_through_parse`, `card_height_counts_only_present_lines`, `empty_stack_has_no_header`, `top_corner_puts_newest_first`, `bottom_corner_puts_newest_last`, `stack_keeps_newest_when_room_runs_out`, `hidden_counts_the_left_out_cards`, `newest_card_is_always_visible`, `height_ends_with_padding`, `clear_button_is_inside_the_header_at_the_right`, `hit_test_close_before_card`, `hit_test_clear_all`, `hit_test_outside_is_none`, `window_origin_for_each_corner`, `scaled_rounds`.

## Evidence

