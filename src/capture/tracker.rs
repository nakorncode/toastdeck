use std::collections::HashSet;

/// Remembers which Windows notification ids were already shown.
#[derive(Debug)]
pub struct Tracker {
    seen: HashSet<u32>,
}

impl Tracker {
    pub fn new() -> Self {
        Self {
            seen: HashSet::new(),
        }
    }

    /// Marks the ids as seen without reporting them.
    pub fn seed(&mut self, current: &[u32]) {
        self.seen.extend(current.iter().copied());
    }

    /// Returns the ids not seen before, in input order, and marks them seen.
    pub fn fresh(&mut self, current: &[u32]) -> Vec<u32> {
        current
            .iter()
            .copied()
            .filter(|id| self.seen.insert(*id))
            .collect()
    }
}

impl Default for Tracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_before_seed_reports_everything() {
        let mut tracker = Tracker::new();
        assert_eq!(tracker.fresh(&[1, 2, 3]), vec![1, 2, 3]);
    }

    #[test]
    fn seeded_ids_are_not_fresh() {
        let mut tracker = Tracker::new();
        tracker.seed(&[1, 2]);
        assert!(tracker.fresh(&[1, 2]).is_empty());
    }

    #[test]
    fn an_id_is_reported_once() {
        let mut tracker = Tracker::new();
        assert_eq!(tracker.fresh(&[5]), vec![5]);
        assert!(tracker.fresh(&[5]).is_empty());
    }

    #[test]
    fn order_of_input_is_kept() {
        let mut tracker = Tracker::new();
        assert_eq!(tracker.fresh(&[9, 3, 7]), vec![9, 3, 7]);
    }

    #[test]
    fn duplicates_in_one_call_are_reported_once() {
        let mut tracker = Tracker::new();
        assert_eq!(tracker.fresh(&[4, 4, 6, 4]), vec![4, 6]);
    }

    #[test]
    fn an_id_missing_for_a_moment_is_not_reported_again() {
        let mut tracker = Tracker::new();
        assert_eq!(tracker.fresh(&[1, 2]), vec![1, 2]);
        assert!(tracker.fresh(&[]).is_empty());
        assert!(tracker.fresh(&[1, 2]).is_empty());
    }
}
