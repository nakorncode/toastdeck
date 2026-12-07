//! Mailbox that queues items from any thread and wakes the owner after each post.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};

type Waker = Box<dyn Fn() + Send + Sync>;

/// Thread-safe queue whose owner is woken after every post.
pub struct Mailbox<T> {
    queue: Mutex<VecDeque<T>>,
    waker: Mutex<Option<Waker>>,
}

impl<T> Mailbox<T> {
    /// Creates an empty mailbox with no waker.
    pub fn new() -> Mailbox<T> {
        Mailbox {
            queue: Mutex::new(VecDeque::new()),
            waker: Mutex::new(None),
        }
    }

    /// Replaces the wake-up callback run after each post.
    pub fn set_waker(&self, waker: impl Fn() + Send + Sync + 'static) {
        *lock(&self.waker) = Some(Box::new(waker));
    }

    /// Queues an item, then runs the waker when one is set.
    pub fn post(&self, item: T) {
        lock(&self.queue).push_back(item);
        if let Some(waker) = lock(&self.waker).as_ref() {
            waker();
        }
    }

    /// Takes every queued item, oldest first, leaving the queue empty.
    pub fn drain(&self) -> Vec<T> {
        lock(&self.queue).drain(..).collect()
    }
}

impl<T> Default for Mailbox<T> {
    fn default() -> Self {
        Mailbox::new()
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn drain_returns_items_in_order_and_empties() {
        let mailbox = Mailbox::new();
        mailbox.post(1);
        mailbox.post(2);
        mailbox.post(3);
        assert_eq!(mailbox.drain(), vec![1, 2, 3]);
        assert!(mailbox.drain().is_empty());
    }

    #[test]
    fn waker_runs_once_per_post() {
        let mailbox: Mailbox<u32> = Mailbox::new();
        let count = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&count);
        mailbox.set_waker(move || {
            seen.fetch_add(1, Ordering::SeqCst);
        });
        mailbox.post(1);
        mailbox.post(2);
        assert_eq!(count.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn post_without_waker_is_fine() {
        let mailbox: Mailbox<&str> = Mailbox::default();
        mailbox.post("hello");
        assert_eq!(mailbox.drain(), vec!["hello"]);
    }

    #[test]
    fn threads_can_post_together() {
        let mailbox: Arc<Mailbox<u32>> = Arc::new(Mailbox::new());
        let handles: Vec<_> = (0..4)
            .map(|t| {
                let mailbox = Arc::clone(&mailbox);
                std::thread::spawn(move || {
                    for i in 0..100 {
                        mailbox.post(t * 100 + i);
                    }
                })
            })
            .collect();
        for handle in handles {
            handle.join().expect("thread panicked");
        }
        let mut items = mailbox.drain();
        assert_eq!(items.len(), 400);
        items.sort_unstable();
        items.dedup();
        assert_eq!(items.len(), 400);
    }

    #[test]
    fn set_waker_replaces_the_old_one() {
        let mailbox: Mailbox<u32> = Mailbox::new();
        let first = Arc::new(AtomicUsize::new(0));
        let second = Arc::new(AtomicUsize::new(0));
        let a = Arc::clone(&first);
        mailbox.set_waker(move || {
            a.fetch_add(1, Ordering::SeqCst);
        });
        let b = Arc::clone(&second);
        mailbox.set_waker(move || {
            b.fetch_add(1, Ordering::SeqCst);
        });
        mailbox.post(1);
        assert_eq!(first.load(Ordering::SeqCst), 0);
        assert_eq!(second.load(Ordering::SeqCst), 1);
    }
}
