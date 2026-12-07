---
id: 01
status: open
blocked_by: []
owns: [src/lib.rs, src/model.rs, src/deck.rs, src/bus.rs]
verify: cargo test --locked --lib
test_first: true
---

# Toast model, deck and mailbox with unit tests

## Goal

The library has three small pure modules: `model` (toast, access state, event), `deck` (ordered cards with a cap) and `bus` (a mailbox with an injected wake-up).

## Acceptance

- [ ] `cargo test --locked --lib` passes with every test named below
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass
- [ ] `src/lib.rs` keeps `VERSION` and `run` and gains the three `pub mod` lines; `tests/smoke.rs` still passes

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. No new dependency. Each module starts with a `//!` line. Write the tests first (red), then the code. Use only the standard library. Document public items with one `///` line.

`src/lib.rs`: add `pub mod bus; pub mod deck; pub mod model;` below the existing doc line; keep everything else.

`src/model.rs`:
- `pub enum Kind { Captured, Status }` (derive Clone, Copy, Debug, PartialEq, Eq).
- `pub struct Toast { pub id: String, pub title: String, pub body: String, pub app_name: Option<String>, pub app_id: Option<String>, pub kind: Kind, pub sticky: bool, pub received: std::time::SystemTime }` (derive Clone, Debug, PartialEq).
- `Toast::captured(id: impl Into<String>, title: impl Into<String>, body: impl Into<String>) -> Toast`: kind `Captured`, `sticky` false, no app fields, `received` now.
- `Toast::status(id, title, body, sticky: bool) -> Toast`: kind `Status`.
- `pub enum CaptureAccess { Disabled, Allowed, Denied, Unspecified, Unavailable }` (Clone, Copy, Debug, PartialEq, Eq) with `pub fn label(self) -> &'static str` returning `capture off`, `capture on`, `notification access denied`, `notification access needed`, `capture unavailable` in that order.
- `pub enum Event { Push { toast: Toast, sound: bool }, Remove(String), Access(CaptureAccess), AccessRequest { force: bool, reply: std::sync::mpsc::Sender<Result<CaptureAccess, String>> } }` (derive Clone, Debug).
- Tests: `captured_toast_defaults` (kind Captured, not sticky, no app fields), `status_toast_keeps_sticky_flag`, `access_labels` (all five).

`src/deck.rs`:
- `pub const DEFAULT_LIMIT: usize = 50;` and `pub struct Deck { toasts: Vec<Toast>, limit: usize }`.
- `Deck::new()` uses `DEFAULT_LIMIT`; `Deck::with_limit(limit: usize)` stores `limit.max(1)`; `impl Default for Deck`.
- `push(&mut self, toast: Toast) -> bool`: when a card with the same id exists, replace it in place (same position) and return false; otherwise append and return true. After either, while `len > limit`, remove the oldest (lowest index) card that is not sticky; if every card is sticky stop.
- `remove(&mut self, id: &str) -> bool`, `dismiss_all(&mut self) -> usize` (removes every non-sticky card, returns how many), `toasts(&self) -> &[Toast]` (oldest first), `get(&self, id: &str) -> Option<&Toast>`, `len`, `is_empty`.
- Tests: `push_appends_in_arrival_order`, `push_same_id_replaces_in_place` (position and return value), `remove_reports_whether_it_removed`, `dismiss_all_keeps_sticky_cards` (returns the removed count), `limit_drops_the_oldest_non_sticky_card` (limit 3, push 4 cards, the first is gone), `limit_never_drops_sticky_cards` (limit 2, two sticky then one normal: sticky stay, len may exceed limit only when all are sticky), `with_limit_zero_becomes_one`.

`src/bus.rs`:
- `pub struct Mailbox<T> { queue: Mutex<VecDeque<T>>, waker: Mutex<Option<Box<dyn Fn() + Send + Sync>>> }`, `Mailbox::new()`, `impl<T> Default`.
- `set_waker(&self, waker: impl Fn() + Send + Sync + 'static)`, `post(&self, item: T)` (push, release the queue lock, then call the waker if one is set), `drain(&self) -> Vec<T>` (all items, oldest first, leaving the queue empty). Recover a poisoned lock with `unwrap_or_else(|e| e.into_inner())`; never panic on poison.
- Tests: `drain_returns_items_in_order_and_empties`, `waker_runs_once_per_post` (AtomicUsize), `post_without_waker_is_fine`, `threads_can_post_together` (4 threads x 100 posts through an `Arc<Mailbox<u32>>`, 400 items drained, none lost), `set_waker_replaces_the_old_one`.

## Evidence

