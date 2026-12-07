//! Pure animation state for cards that appear: how far each card has come, with no Windows calls.
//!
//! A card that was not on screen before fades in and slides in from the screen edge of its
//! corner. The state only answers questions about time; the window decides when to draw.

use std::collections::HashMap;
use std::time::{Duration, Instant};

/// How long a new card takes to fade and slide in.
pub const APPEAR: Duration = Duration::from_millis(180);

/// How far in DIPs a new card starts from its place, on the side of its screen edge.
pub const SLIDE: f32 = 16.0;

/// Eases an animation out: it starts fast and slows down near the end.
///
/// `t` is clamped to 0..=1 first, so the result is always between 0 and 1.
pub fn ease_out(t: f32) -> f32 {
    let remaining = 1.0 - t.clamp(0.0, 1.0);
    1.0 - remaining * remaining * remaining
}

/// How a card looks at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Opacity from 0 (invisible) to 1 (opaque).
    pub opacity: f32,
    /// Horizontal offset in DIPs from the card's place; negative when it is left of its place.
    pub offset_x: f32,
}

/// The cards on screen and the moment each one started to appear.
#[derive(Debug, Default)]
pub struct Appear {
    /// Start of each known card; `None` means the card was shown without animation.
    started: HashMap<String, Option<Instant>>,
}

impl Appear {
    /// Makes the known cards match `ids`. A new id starts animating at `now`, or is finished
    /// at once when `animate` is false. An id that is no longer present is forgotten.
    pub fn sync(&mut self, ids: &[&str], now: Instant, animate: bool) {
        self.started.retain(|id, _| ids.contains(&id.as_str()));
        for id in ids {
            self.started
                .entry((*id).to_string())
                .or_insert_with(|| animate.then_some(now));
        }
    }

    /// The look of card `id` at `now`. Its opacity follows the ease-out curve over `APPEAR`, and
    /// its offset is `SLIDE` at the start, pointing left when `from_left` is true. An unknown id,
    /// or a finished card, is fully opaque with no offset.
    pub fn frame(&self, id: &str, now: Instant, from_left: bool) -> Frame {
        let opacity = match self.started.get(id) {
            Some(Some(start)) => {
                let elapsed = now.saturating_duration_since(*start);
                ease_out(elapsed.as_secs_f32() / APPEAR.as_secs_f32())
            }
            _ => 1.0,
        };
        let distance = (1.0 - opacity) * SLIDE;
        Frame {
            opacity,
            offset_x: if from_left { -distance } else { distance },
        }
    }

    /// Returns true while some known card has not finished appearing at `now`.
    pub fn is_active(&self, now: Instant) -> bool {
        self.started.values().any(
            |start| matches!(start, Some(start) if now.saturating_duration_since(*start) < APPEAR),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ease_out_starts_at_zero_and_ends_at_one() {
        assert_eq!(ease_out(0.0), 0.0);
        assert_eq!(ease_out(1.0), 1.0);
        assert_eq!(ease_out(-1.0), 0.0);
        assert_eq!(ease_out(2.0), 1.0);
    }

    #[test]
    fn ease_out_is_monotonic() {
        let mut previous = ease_out(0.0);
        for step in 1..=100 {
            let current = ease_out(step as f32 / 100.0);
            assert!(current >= previous, "ease_out fell at step {step}");
            previous = current;
        }
    }

    #[test]
    fn new_card_starts_invisible_and_offset() {
        let start = Instant::now();
        let mut appear = Appear::default();
        appear.sync(&["a"], start, true);
        let frame = appear.frame("a", start, false);
        assert_eq!(frame.opacity, 0.0);
        assert_eq!(frame.offset_x, SLIDE);
    }

    #[test]
    fn card_is_finished_after_the_duration() {
        let start = Instant::now();
        let mut appear = Appear::default();
        appear.sync(&["a"], start, true);
        let done = appear.frame("a", start + APPEAR, false);
        assert_eq!(done.opacity, 1.0);
        assert_eq!(done.offset_x, 0.0);
        let later = appear.frame("a", start + APPEAR + Duration::from_secs(1), false);
        assert_eq!(later.opacity, 1.0);
        assert_eq!(later.offset_x, 0.0);
    }

    #[test]
    fn left_corner_slides_from_the_left() {
        let start = Instant::now();
        let mut appear = Appear::default();
        appear.sync(&["a"], start, true);
        let frame = appear.frame("a", start, true);
        assert_eq!(frame.offset_x, -SLIDE);
    }

    #[test]
    fn without_animation_cards_are_finished_at_once() {
        let start = Instant::now();
        let mut appear = Appear::default();
        appear.sync(&["a"], start, false);
        let frame = appear.frame("a", start, false);
        assert_eq!(frame.opacity, 1.0);
        assert_eq!(frame.offset_x, 0.0);
        assert!(!appear.is_active(start));
    }

    #[test]
    fn known_card_does_not_restart() {
        let start = Instant::now();
        let mut appear = Appear::default();
        appear.sync(&["a"], start, true);
        let later = start + APPEAR;
        appear.sync(&["a"], later - Duration::from_millis(100), true);
        let frame = appear.frame("a", later, false);
        assert_eq!(frame.opacity, 1.0, "a known card started again");
    }

    #[test]
    fn removed_card_is_forgotten() {
        let start = Instant::now();
        let mut appear = Appear::default();
        appear.sync(&["a"], start, true);
        appear.sync(&[], start + Duration::from_millis(10), true);
        let gone = appear.frame("a", start + Duration::from_millis(10), false);
        assert_eq!(gone.opacity, 1.0, "a removed card still has an animation");
        let back = start + Duration::from_millis(20);
        appear.sync(&["a"], back, true);
        let again = appear.frame("a", back, false);
        assert!(again.opacity < 1.0, "a card added again did not restart");
    }

    #[test]
    fn state_is_idle_once_every_card_has_appeared() {
        let start = Instant::now();
        let mut appear = Appear::default();
        appear.sync(&["a"], start, true);
        assert!(appear.is_active(start));
        assert!(appear.is_active(start + APPEAR - Duration::from_millis(1)));
        assert!(!appear.is_active(start + APPEAR));
        // Drawing the same cards again brings no new work.
        appear.sync(&["a"], start + APPEAR, true);
        assert!(!appear.is_active(start + APPEAR));
    }

    #[test]
    fn idle_state_is_not_active() {
        let appear = Appear::default();
        let now = Instant::now();
        assert!(!appear.is_active(now));
        let frame = appear.frame("unknown", now, true);
        assert_eq!(frame.opacity, 1.0);
        assert_eq!(frame.offset_x, 0.0);
    }
}
