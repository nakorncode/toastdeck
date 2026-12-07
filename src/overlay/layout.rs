//! Pure layout of the stacked cards: where each card goes, what fits, and what a click hits.
//!
//! Every value is in device-independent pixels (DIPs, 96 per inch) and the origin is the
//! window's top-left corner. Nothing here touches a window.

/// Width of the overlay window in DIPs.
pub const OVERLAY_WIDTH: i32 = 380;
/// Padding between the window edge and the header and cards.
pub const PAD: i32 = 12;
/// Space between cards, and between the header and the first card.
pub const GAP: i32 = 10;
/// Inner padding of a card on each side.
pub const CARD_PAD: i32 = 14;
/// Extra space the card text keeps from its padding, so it clears the accent bar on the left edge.
pub const ACCENT_ROOM: i32 = 6;
/// Side length of the square close button.
pub const CLOSE_SIZE: i32 = 24;
/// Distance of the close button from the card's top and right edges.
pub const CLOSE_INSET: i32 = 8;
/// Height of the header row.
pub const HEADER_HEIGHT: i32 = 28;
/// Width of the "Clear all" button.
pub const CLEAR_WIDTH: i32 = 88;
/// Distance between the window and the work-area edge it sits in.
pub const MARGIN: i32 = 16;
/// Space between two text lines inside a card.
pub const LINE_GAP: i32 = 3;

/// Font size of the sender line in points.
pub const CAPTION_FONT: f32 = 11.0;
/// Font size of the title line in points.
pub const TITLE_FONT: f32 = 14.0;
/// Font size of the body text in points.
pub const BODY_FONT: f32 = 12.0;
/// Ratio of line height to font size.
pub const LINE_FACTOR: f32 = 1.4;
/// Number of body lines a card may show before the text is trimmed.
pub const BODY_LINES: f32 = 2.0;

/// Height of one line of text for a font of `font` points.
pub fn line_height(font: f32) -> f32 {
    font * LINE_FACTOR
}

/// Width available for card text, after padding, the accent room, the close button and its inset.
pub fn text_width() -> i32 {
    OVERLAY_WIDTH - 2 * PAD - 2 * CARD_PAD - ACCENT_ROOM - CLOSE_SIZE - CLOSE_INSET
}

/// A rectangle in DIPs; the left and top edges are inside it, the right and bottom are not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    /// Left edge.
    pub left: i32,
    /// Top edge.
    pub top: i32,
    /// Width.
    pub width: i32,
    /// Height.
    pub height: i32,
}

impl Rect {
    /// Returns true when the point (`x`, `y`) lies inside the rectangle.
    pub fn contains(self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.left + self.width && y >= self.top && y < self.top + self.height
    }
}

/// A screen corner the overlay can sit in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Corner {
    /// Top-left corner of the work area.
    TopLeft,
    /// Top-right corner of the work area.
    TopRight,
    /// Bottom-left corner of the work area.
    BottomLeft,
    /// Bottom-right corner of the work area; the default.
    #[default]
    BottomRight,
}

impl Corner {
    /// Every corner, in a fixed order.
    pub const ALL: [Corner; 4] = [
        Corner::TopLeft,
        Corner::TopRight,
        Corner::BottomLeft,
        Corner::BottomRight,
    ];

    /// The command line spelling of the corner, such as `top-left`.
    pub fn name(self) -> &'static str {
        match self {
            Corner::TopLeft => "top-left",
            Corner::TopRight => "top-right",
            Corner::BottomLeft => "bottom-left",
            Corner::BottomRight => "bottom-right",
        }
    }

    /// Parses a corner name, ignoring ASCII case; any other spelling gives `None`.
    pub fn parse(text: &str) -> Option<Corner> {
        Corner::ALL
            .into_iter()
            .find(|corner| corner.name().eq_ignore_ascii_case(text))
    }

    /// Returns true for the two top corners.
    pub fn is_top(self) -> bool {
        matches!(self, Corner::TopLeft | Corner::TopRight)
    }
}

/// Measured heights of a card's text lines; a line that is absent has height 0.0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardSize {
    /// Height of the sender line.
    pub caption: f32,
    /// Height of the title line.
    pub title: f32,
    /// Height of the body text.
    pub body: f32,
}

impl CardSize {
    /// Total card height in DIPs: padding on both sides plus the present lines and the gaps between them.
    pub fn height(self) -> i32 {
        let parts = [self.caption, self.title, self.body];
        let present: Vec<f32> = parts.into_iter().filter(|part| *part > 0.0).collect();
        let sum: f32 = present.iter().sum();
        let gaps = (present.len() as i32 - 1).max(0) * LINE_GAP;
        2 * CARD_PAD + sum.ceil() as i32 + gaps
    }
}

/// What a click at a point on the overlay hit.
///
/// The index of a card is its position in the slice given to [`stack`], oldest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// The body of the card at this index.
    Card(usize),
    /// The close button of the card at this index.
    Close(usize),
    /// The "Clear all" button.
    ClearAll,
}

/// The computed picture of the overlay for one deck and corner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Visible cards as (deck index, rectangle), in top-to-bottom order.
    pub cards: Vec<(usize, Rect)>,
    /// The header row, or `None` when the deck is empty.
    pub header: Option<Rect>,
    /// The "Clear all" button inside the header, or `None` when the deck is empty.
    pub clear: Option<Rect>,
    /// Window width in DIPs.
    pub width: i32,
    /// Window height in DIPs.
    pub height: i32,
    /// Number of cards left out of the picture because they do not fit.
    pub hidden: usize,
}

impl Layout {
    /// Finds what is at (`x`, `y`): the clear button first, then close buttons, then card bodies.
    pub fn hit_test(&self, x: i32, y: i32) -> Option<Hit> {
        if self.clear.is_some_and(|clear| clear.contains(x, y)) {
            return Some(Hit::ClearAll);
        }
        for &(index, card) in &self.cards {
            if close_rect(card).contains(x, y) {
                return Some(Hit::Close(index));
            }
        }
        for &(index, card) in &self.cards {
            if card.contains(x, y) {
                return Some(Hit::Card(index));
            }
        }
        None
    }
}

/// Lays out the cards in `sizes` (deck order, oldest first) for `corner`, within `max_height` DIPs.
///
/// The newest cards that fit are shown; the newest card is always shown.
pub fn stack(sizes: &[CardSize], corner: Corner, max_height: i32) -> Layout {
    if sizes.is_empty() {
        return Layout {
            cards: Vec::new(),
            header: None,
            clear: None,
            width: OVERLAY_WIDTH,
            height: 0,
            hidden: 0,
        };
    }

    let header = Rect {
        left: PAD,
        top: PAD,
        width: OVERLAY_WIDTH - 2 * PAD,
        height: HEADER_HEIGHT,
    };
    let clear = Rect {
        left: header.left + header.width - CLEAR_WIDTH,
        top: header.top,
        width: CLEAR_WIDTH,
        height: header.height,
    };

    // Pick the newest cards that fit, walking from the newest card backward.
    // Stacking adds the same heights and gaps whichever way round they are listed,
    // so the fit check does not depend on the corner.
    let start = PAD + HEADER_HEIGHT + GAP;
    let mut chosen: Vec<(usize, i32)> = Vec::new();
    let mut bottom = start;
    for index in (0..sizes.len()).rev() {
        let height = sizes[index].height();
        let next_bottom = if chosen.is_empty() {
            start + height
        } else {
            bottom + GAP + height
        };
        if !chosen.is_empty() && next_bottom + PAD > max_height {
            break;
        }
        chosen.push((index, height));
        bottom = next_bottom;
    }

    // Top corners list the newest first (newest directly under the header);
    // bottom corners list the oldest first so the newest sits at the bottom.
    if !corner.is_top() {
        chosen.reverse();
    }
    let mut cards = Vec::with_capacity(chosen.len());
    let mut top = start;
    for (index, height) in chosen.iter().copied() {
        cards.push((
            index,
            Rect {
                left: PAD,
                top,
                width: OVERLAY_WIDTH - 2 * PAD,
                height,
            },
        ));
        top += height + GAP;
    }

    Layout {
        cards,
        header: Some(header),
        clear: Some(clear),
        width: OVERLAY_WIDTH,
        height: bottom + PAD,
        hidden: sizes.len() - chosen.len(),
    }
}

/// The close button of a card: a square inset from the card's top and right edges.
pub fn close_rect(card: Rect) -> Rect {
    Rect {
        left: card.left + card.width - CLOSE_INSET - CLOSE_SIZE,
        top: card.top + CLOSE_INSET,
        width: CLOSE_SIZE,
        height: CLOSE_SIZE,
    }
}

/// The window's top-left position that puts a `width` by `height` window `margin` DIPs from `corner` of `work`.
pub fn window_origin(
    corner: Corner,
    work: Rect,
    width: i32,
    height: i32,
    margin: i32,
) -> (i32, i32) {
    let left = work.left + margin;
    let right = work.left + work.width - width - margin;
    let top = work.top + margin;
    let bottom = work.top + work.height - height - margin;
    match corner {
        Corner::TopLeft => (left, top),
        Corner::TopRight => (right, top),
        Corner::BottomLeft => (left, bottom),
        Corner::BottomRight => (right, bottom),
    }
}

/// Scales a DIP value by `scale`, rounding to the nearest whole pixel.
pub fn scaled(value: i32, scale: f32) -> i32 {
    (value as f32 * scale).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card with one title line of 20 DIPs; its height is 2*CARD_PAD + 20 = 48.
    fn title_card() -> CardSize {
        CardSize {
            caption: 0.0,
            title: 20.0,
            body: 0.0,
        }
    }

    fn tall_card() -> CardSize {
        CardSize {
            caption: 0.0,
            title: 200.0,
            body: 0.0,
        }
    }

    fn work_area() -> Rect {
        Rect {
            left: 100,
            top: 50,
            width: 1000,
            height: 800,
        }
    }

    #[test]
    fn parse_accepts_the_four_names() {
        assert_eq!(Corner::parse("top-left"), Some(Corner::TopLeft));
        assert_eq!(Corner::parse("top-right"), Some(Corner::TopRight));
        assert_eq!(Corner::parse("bottom-left"), Some(Corner::BottomLeft));
        assert_eq!(Corner::parse("bottom-right"), Some(Corner::BottomRight));
    }

    #[test]
    fn parse_is_case_insensitive() {
        assert_eq!(Corner::parse("TOP-LEFT"), Some(Corner::TopLeft));
        assert_eq!(Corner::parse("Top-Right"), Some(Corner::TopRight));
        assert_eq!(Corner::parse("bOTTOM-lEFT"), Some(Corner::BottomLeft));
    }

    #[test]
    fn parse_rejects_other_text() {
        assert_eq!(Corner::parse(""), None);
        assert_eq!(Corner::parse("topleft"), None);
        assert_eq!(Corner::parse("top_left"), None);
        assert_eq!(Corner::parse(" top-left"), None);
        assert_eq!(Corner::parse("top-left "), None);
        assert_eq!(Corner::parse("center"), None);
    }

    #[test]
    fn default_corner_is_bottom_right() {
        assert_eq!(Corner::default(), Corner::BottomRight);
    }

    #[test]
    fn name_round_trips_through_parse() {
        for corner in Corner::ALL {
            assert_eq!(Corner::parse(corner.name()), Some(corner));
        }
        assert_eq!(Corner::TopRight.name(), "top-right");
    }

    #[test]
    fn card_height_counts_only_present_lines() {
        let none = CardSize {
            caption: 0.0,
            title: 0.0,
            body: 0.0,
        };
        assert_eq!(none.height(), 2 * CARD_PAD);

        assert_eq!(title_card().height(), 2 * CARD_PAD + 20);

        // 19.2 + 16.5 = 35.7, ceiling 36, plus one LINE_GAP between the two lines.
        let two = CardSize {
            caption: 0.0,
            title: 19.2,
            body: 16.5,
        };
        assert_eq!(two.height(), 2 * CARD_PAD + 36 + LINE_GAP);

        // 15.4 + 19.6 + 16.8 = 51.8, ceiling 52, plus two LINE_GAPs.
        let three = CardSize {
            caption: 15.4,
            title: 19.6,
            body: 16.8,
        };
        assert_eq!(three.height(), 2 * CARD_PAD + 52 + 2 * LINE_GAP);
    }

    #[test]
    fn empty_stack_has_no_header() {
        let layout = stack(&[], Corner::BottomRight, 1000);
        assert!(layout.cards.is_empty());
        assert_eq!(layout.header, None);
        assert_eq!(layout.clear, None);
        assert_eq!(layout.width, OVERLAY_WIDTH);
        assert_eq!(layout.height, 0);
        assert_eq!(layout.hidden, 0);
    }

    #[test]
    fn top_corner_puts_newest_first() {
        let sizes = [title_card(), title_card(), title_card()];
        let layout = stack(&sizes, Corner::TopRight, 1000);
        let order: Vec<usize> = layout.cards.iter().map(|(index, _)| *index).collect();
        assert_eq!(order, vec![2, 1, 0]);
        // The first card starts under the header: PAD + HEADER_HEIGHT + GAP = 50.
        let tops: Vec<i32> = layout.cards.iter().map(|(_, rect)| rect.top).collect();
        assert_eq!(tops, vec![50, 108, 166]);
        assert_eq!(layout.cards[0].1.left, PAD);
        assert_eq!(layout.cards[0].1.width, OVERLAY_WIDTH - 2 * PAD);
    }

    #[test]
    fn bottom_corner_puts_newest_last() {
        let sizes = [title_card(), title_card(), title_card()];
        let layout = stack(&sizes, Corner::BottomLeft, 1000);
        let order: Vec<usize> = layout.cards.iter().map(|(index, _)| *index).collect();
        assert_eq!(order, vec![0, 1, 2]);
        let tops: Vec<i32> = layout.cards.iter().map(|(_, rect)| rect.top).collect();
        assert_eq!(tops, vec![50, 108, 166]);
    }

    #[test]
    fn stack_keeps_newest_when_room_runs_out() {
        // Three cards end at 50 + 3*48 + 2*10 = 214; with PAD that is 226 <= 230.
        // Four would end at 272, which with PAD is 284 and does not fit.
        let sizes = [
            title_card(),
            title_card(),
            title_card(),
            title_card(),
            title_card(),
        ];
        let layout = stack(&sizes, Corner::TopRight, 230);
        let order: Vec<usize> = layout.cards.iter().map(|(index, _)| *index).collect();
        assert_eq!(order, vec![4, 3, 2]);
    }

    #[test]
    fn hidden_counts_the_left_out_cards() {
        let sizes = [
            title_card(),
            title_card(),
            title_card(),
            title_card(),
            title_card(),
        ];
        let layout = stack(&sizes, Corner::TopRight, 230);
        assert_eq!(layout.hidden, 2);
        let all = stack(&sizes, Corner::TopRight, 1000);
        assert_eq!(all.hidden, 0);
        assert_eq!(all.cards.len(), 5);
    }

    #[test]
    fn newest_card_is_always_visible() {
        // The newest card alone is taller than the window allows, yet it is shown.
        let sizes = [title_card(), tall_card()];
        let layout = stack(&sizes, Corner::BottomRight, 100);
        assert_eq!(layout.cards.len(), 1);
        assert_eq!(layout.cards[0].0, 1);
        assert_eq!(layout.hidden, 1);
    }

    #[test]
    fn height_ends_with_padding() {
        let layout = stack(&[title_card()], Corner::TopLeft, 1000);
        // The single card runs from 50 to 98; the window adds PAD below it.
        assert_eq!(layout.height, 98 + PAD);
        let (_, last) = layout.cards[layout.cards.len() - 1];
        assert_eq!(layout.height, last.top + last.height + PAD);
    }

    #[test]
    fn clear_button_is_inside_the_header_at_the_right() {
        let layout = stack(&[title_card()], Corner::TopLeft, 1000);
        let header = layout.header.expect("header present");
        assert_eq!(
            header,
            Rect {
                left: PAD,
                top: PAD,
                width: OVERLAY_WIDTH - 2 * PAD,
                height: HEADER_HEIGHT,
            }
        );
        let clear = layout.clear.expect("clear present");
        assert_eq!(
            clear,
            Rect {
                left: PAD + (OVERLAY_WIDTH - 2 * PAD) - CLEAR_WIDTH,
                top: PAD,
                width: CLEAR_WIDTH,
                height: HEADER_HEIGHT,
            }
        );
        assert_eq!(clear.left + clear.width, header.left + header.width);
        assert_eq!(clear.top, header.top);
        assert_eq!(clear.height, header.height);
    }

    #[test]
    fn hit_test_close_before_card() {
        let layout = stack(&[title_card()], Corner::TopRight, 1000);
        let card = layout.cards[0].1;
        let close = close_rect(card);
        // A point inside the close button is also inside the card; close wins.
        let x = close.left + 1;
        let y = close.top + 1;
        assert!(card.contains(x, y));
        assert_eq!(layout.hit_test(x, y), Some(Hit::Close(0)));
        // A point in the card body away from the close button hits the card.
        assert_eq!(
            layout.hit_test(card.left + 5, card.top + 5),
            Some(Hit::Card(0))
        );
    }

    #[test]
    fn hit_test_clear_all() {
        let layout = stack(&[title_card()], Corner::TopRight, 1000);
        let clear = layout.clear.expect("clear present");
        assert_eq!(
            layout.hit_test(clear.left + 1, clear.top + 1),
            Some(Hit::ClearAll)
        );
        // The header outside the clear button is not a hit.
        assert_eq!(layout.hit_test(PAD + 2, PAD + 2), None);
    }

    #[test]
    fn hit_test_outside_is_none() {
        let layout = stack(&[title_card()], Corner::TopRight, 1000);
        assert_eq!(layout.hit_test(0, 0), None);
        assert_eq!(layout.hit_test(1000, 1000), None);
        let empty = stack(&[], Corner::TopRight, 1000);
        assert_eq!(empty.hit_test(100, 100), None);
    }

    #[test]
    fn window_origin_for_each_corner() {
        let work = work_area();
        let (w, h, m) = (380, 200, 16);
        assert_eq!(window_origin(Corner::TopLeft, work, w, h, m), (116, 66));
        assert_eq!(window_origin(Corner::TopRight, work, w, h, m), (704, 66));
        assert_eq!(window_origin(Corner::BottomLeft, work, w, h, m), (116, 634));
        assert_eq!(
            window_origin(Corner::BottomRight, work, w, h, m),
            (704, 634)
        );
    }

    #[test]
    fn text_width_leaves_room_for_the_accent_bar() {
        // The text starts ACCENT_ROOM past the padding, so the width gives that room back.
        assert_eq!(
            text_width(),
            OVERLAY_WIDTH - 2 * PAD - 2 * CARD_PAD - ACCENT_ROOM - CLOSE_SIZE - CLOSE_INSET
        );
        assert_eq!(text_width(), 290);
        // The text ends before the close button, measured from the card's left edge.
        let card_width = OVERLAY_WIDTH - 2 * PAD;
        let text_right = CARD_PAD + ACCENT_ROOM + text_width();
        assert!(text_right <= card_width - CLOSE_INSET - CLOSE_SIZE);
    }

    #[test]
    fn scaled_rounds() {
        assert_eq!(scaled(380, 1.0), 380);
        assert_eq!(scaled(380, 1.5), 570);
        assert_eq!(scaled(10, 1.25), 13);
        assert_eq!(scaled(7, 1.25), 9);
        assert_eq!(scaled(10, 1.24), 12);
    }
}
