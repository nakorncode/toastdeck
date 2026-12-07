//! Ordered toast cards with a cap that drops the oldest non-sticky card.

use std::time::{Duration, SystemTime};

use crate::model::Toast;

/// Default number of cards kept before the oldest non-sticky ones are dropped.
pub const DEFAULT_LIMIT: usize = 50;

/// Ordered list of toast cards, oldest first, with a cap.
#[derive(Debug)]
pub struct Deck {
    toasts: Vec<Toast>,
    limit: usize,
}

impl Deck {
    /// Creates an empty deck with `DEFAULT_LIMIT`.
    pub fn new() -> Deck {
        Deck::with_limit(DEFAULT_LIMIT)
    }

    /// Creates an empty deck; a limit of zero becomes one.
    pub fn with_limit(limit: usize) -> Deck {
        Deck {
            toasts: Vec::new(),
            limit: limit.max(1),
        }
    }

    /// Adds a toast, or replaces the card with the same id in place.
    /// Returns true when a new card was appended.
    pub fn push(&mut self, toast: Toast) -> bool {
        let appended = match self.toasts.iter().position(|t| t.id == toast.id) {
            Some(index) => {
                self.toasts[index] = toast;
                false
            }
            None => {
                self.toasts.push(toast);
                true
            }
        };
        self.enforce_limit();
        appended
    }

    /// Removes the card with this id. Returns true when one was removed.
    pub fn remove(&mut self, id: &str) -> bool {
        match self.toasts.iter().position(|t| t.id == id) {
            Some(index) => {
                self.toasts.remove(index);
                true
            }
            None => false,
        }
    }

    /// Removes every non-sticky card and returns how many were removed.
    pub fn dismiss_all(&mut self) -> usize {
        let before = self.toasts.len();
        self.toasts.retain(|t| t.sticky);
        before - self.toasts.len()
    }

    /// Removes every non-sticky card older than `max_age` at `now` and returns how many were
    /// removed. A card received after `now` counts as brand new. The order of the rest is kept.
    pub fn expire(&mut self, now: SystemTime, max_age: Duration) -> usize {
        let before = self.toasts.len();
        self.toasts.retain(|t| {
            if t.sticky {
                return true;
            }
            // A card received after `now` has no age yet, so it counts as new.
            let age = now.duration_since(t.received).unwrap_or(Duration::ZERO);
            age <= max_age
        });
        before - self.toasts.len()
    }

    /// All cards, oldest first.
    pub fn toasts(&self) -> &[Toast] {
        &self.toasts
    }

    /// Looks up a card by id.
    pub fn get(&self, id: &str) -> Option<&Toast> {
        self.toasts.iter().find(|t| t.id == id)
    }

    /// Number of cards.
    pub fn len(&self) -> usize {
        self.toasts.len()
    }

    /// True when the deck holds no cards.
    pub fn is_empty(&self) -> bool {
        self.toasts.is_empty()
    }

    fn enforce_limit(&mut self) {
        while self.toasts.len() > self.limit {
            match self.toasts.iter().position(|t| !t.sticky) {
                Some(index) => {
                    self.toasts.remove(index);
                }
                None => break,
            }
        }
    }
}

impl Default for Deck {
    fn default() -> Self {
        Deck::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Toast;

    fn plain(id: &str) -> Toast {
        Toast::captured(id, "t", "b")
    }

    fn sticky(id: &str) -> Toast {
        Toast::status(id, "t", "b", true)
    }

    fn ids(deck: &Deck) -> Vec<String> {
        deck.toasts().iter().map(|t| t.id.clone()).collect()
    }

    #[test]
    fn push_appends_in_arrival_order() {
        let mut deck = Deck::new();
        assert!(deck.push(plain("a")));
        assert!(deck.push(plain("b")));
        assert!(deck.push(plain("c")));
        assert_eq!(ids(&deck), ["a", "b", "c"]);
        assert_eq!(deck.len(), 3);
        assert!(!deck.is_empty());
        assert!(deck.get("b").is_some());
        assert!(deck.get("z").is_none());
    }

    #[test]
    fn push_same_id_replaces_in_place() {
        let mut deck = Deck::new();
        assert!(deck.push(plain("a")));
        assert!(deck.push(plain("b")));
        let mut updated = plain("a");
        updated.title = "new".to_string();
        assert!(!deck.push(updated));
        assert_eq!(ids(&deck), ["a", "b"]);
        assert_eq!(deck.get("a").map(|t| t.title.as_str()), Some("new"));
        assert_eq!(deck.len(), 2);
    }

    #[test]
    fn remove_reports_whether_it_removed() {
        let mut deck = Deck::new();
        deck.push(plain("a"));
        assert!(deck.remove("a"));
        assert!(!deck.remove("a"));
        assert!(deck.is_empty());
    }

    #[test]
    fn dismiss_all_keeps_sticky_cards() {
        let mut deck = Deck::new();
        deck.push(plain("a"));
        deck.push(sticky("s"));
        deck.push(plain("b"));
        assert_eq!(deck.dismiss_all(), 2);
        assert_eq!(ids(&deck), ["s"]);
        assert_eq!(deck.dismiss_all(), 0);
    }

    #[test]
    fn limit_drops_the_oldest_non_sticky_card() {
        let mut deck = Deck::with_limit(3);
        deck.push(plain("a"));
        deck.push(plain("b"));
        deck.push(plain("c"));
        deck.push(plain("d"));
        assert_eq!(deck.len(), 3);
        assert!(deck.get("a").is_none());
        assert_eq!(ids(&deck), ["b", "c", "d"]);
    }

    #[test]
    fn limit_never_drops_sticky_cards() {
        let mut deck = Deck::with_limit(2);
        deck.push(sticky("s1"));
        deck.push(sticky("s2"));
        deck.push(plain("n"));
        assert_eq!(ids(&deck), ["s1", "s2"]);
        deck.push(plain("m"));
        assert_eq!(ids(&deck), ["s1", "s2"]);
    }

    #[test]
    fn limit_may_be_exceeded_only_by_sticky_cards() {
        let mut deck = Deck::with_limit(2);
        deck.push(sticky("s1"));
        deck.push(sticky("s2"));
        deck.push(sticky("s3"));
        assert_eq!(ids(&deck), ["s1", "s2", "s3"]);
        assert_eq!(deck.len(), 3);
    }

    #[test]
    fn with_limit_zero_becomes_one() {
        let mut deck = Deck::with_limit(0);
        deck.push(plain("a"));
        deck.push(plain("b"));
        assert_eq!(ids(&deck), ["b"]);
        assert_eq!(Deck::default().len(), 0);
        assert_eq!(DEFAULT_LIMIT, 50);
    }

    /// A toast received `secs` seconds after the fixed test epoch, so no test reads the clock.
    fn aged(id: &str, secs: u64, sticky: bool) -> Toast {
        let mut toast = if sticky {
            Toast::status(id, "t", "b", true)
        } else {
            Toast::captured(id, "t", "b")
        };
        toast.received = SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
        toast
    }

    /// The fixed "now" used by the expiry tests.
    fn epoch_at(secs: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(secs)
    }

    #[test]
    fn expire_removes_cards_older_than_the_limit() {
        let mut deck = Deck::new();
        deck.push(aged("old", 0, false));
        deck.push(aged("new", 90, false));
        let removed = deck.expire(epoch_at(100), Duration::from_secs(60));
        assert_eq!(removed, 1);
        assert_eq!(ids(&deck), ["new"]);
    }

    #[test]
    fn expire_keeps_cards_at_or_below_the_limit() {
        let mut deck = Deck::new();
        deck.push(aged("edge", 40, false));
        deck.push(aged("young", 70, false));
        let removed = deck.expire(epoch_at(100), Duration::from_secs(60));
        assert_eq!(removed, 0);
        assert_eq!(ids(&deck), ["edge", "young"]);
    }

    #[test]
    fn expire_never_removes_sticky_cards() {
        let mut deck = Deck::new();
        deck.push(aged("s", 0, true));
        deck.push(aged("n", 0, false));
        let removed = deck.expire(epoch_at(1000), Duration::from_secs(60));
        assert_eq!(removed, 1);
        assert_eq!(ids(&deck), ["s"]);
    }

    #[test]
    fn expire_treats_a_future_card_as_new() {
        let mut deck = Deck::new();
        deck.push(aged("future", 500, false));
        let removed = deck.expire(epoch_at(100), Duration::from_secs(60));
        assert_eq!(removed, 0);
        assert_eq!(ids(&deck), ["future"]);
    }

    #[test]
    fn expire_keeps_the_order() {
        let mut deck = Deck::new();
        deck.push(aged("a", 95, false));
        deck.push(aged("old", 0, false));
        deck.push(aged("b", 96, false));
        deck.push(aged("c", 10, false));
        let removed = deck.expire(epoch_at(100), Duration::from_secs(60));
        assert_eq!(removed, 2);
        assert_eq!(ids(&deck), ["a", "b"]);
    }

    #[test]
    fn expire_on_an_empty_deck_is_zero() {
        let mut deck = Deck::new();
        assert_eq!(deck.expire(epoch_at(100), Duration::from_secs(60)), 0);
        assert!(deck.is_empty());
    }
}
