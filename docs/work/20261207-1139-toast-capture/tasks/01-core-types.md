---
id: 01
status: done
blocked_by: []
owns: [src/lib.rs, src/model.rs, src/deck.rs, src/bus.rs]
verify: cargo test --locked --lib
test_first: true
---

# Toast model, deck and mailbox with unit tests

## Goal

The library has three small pure modules: `model` (toast, access state, event), `deck` (ordered cards with a cap) and `bus` (a mailbox with an injected wake-up).

## Acceptance

- [x] `cargo test --locked --lib` passes with every test named below
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass
- [x] `src/lib.rs` keeps `VERSION` and `run` and gains the three `pub mod` lines; `tests/smoke.rs` still passes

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

```text
$ cargo test --locked --lib
  |                       no `Toast` in `model`

error[E0425]: cannot find type `Mailbox` in this scope
  --> src\bus.rs:21:22
   |
21 |         let mailbox: Mailbox<u32> = Mailbox::new();
   |                      ^^^^^^^ not found in this scope

error[E0425]: cannot find type `Mailbox` in this scope
  --> src\bus.rs:34:22
   |
34 |         let mailbox: Mailbox<&str> = Mailbox::default();
   |                      ^^^^^^^ not found in this scope

error[E0425]: cannot find type `Mailbox` in this scope
  --> src\bus.rs:41:26
   |
41 |         let mailbox: Arc<Mailbox<u32>> = Arc::new(Mailbox::new());
   |                          ^^^^^^^ not found in this scope

error[E0425]: cannot find type `Mailbox` in this scope
  --> src\bus.rs:64:22
   |
64 |         let mailbox: Mailbox<u32> = Mailbox::new();
   |                      ^^^^^^^ not found in this scope

error[E0425]: cannot find type `Deck` in this scope
  --> src\deck.rs:16:19
   |
16 |     fn ids(deck: &Deck) -> Vec<String> {
   |                   ^^^^ not found in this scope

error[E0425]: cannot find value `DEFAULT_LIMIT` in this scope
  --> src\deck.rs:97:20
   |
97 |         assert_eq!(DEFAULT_LIMIT, 50);
   |                    ^^^^^^^^^^^^^ not found in this scope

warning: unused import: `super::*`
 --> src\bus.rs:5:9
  |
5 |     use super::*;
  |         ^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `super::*`
 --> src\deck.rs:5:9
  |
5 |     use super::*;
  |         ^^^^^^^^

warning: unused import: `super::*`
 --> src\model.rs:5:9
  |
5 |     use super::*;
  |         ^^^^^^^^

error[E0433]: cannot find type `Mailbox` in this scope
  --> src\bus.rs:11:23
   |
11 |         let mailbox = Mailbox::new();
   |                       ^^^^^^^ use of undeclared type `Mailbox`

error[E0433]: cannot find type `Mailbox` in this scope
  --> src\bus.rs:21:37
   |
21 |         let mailbox: Mailbox<u32> = Mailbox::new();
   |                                     ^^^^^^^ use of undeclared type `Mailbox`

error[E0433]: cannot find type `Mailbox` in this scope
  --> src\bus.rs:34:38
   |
34 |         let mailbox: Mailbox<&str> = Mailbox::default();
   |                                      ^^^^^^^ use of undeclared type `Mailbox`

error[E0433]: cannot find type `Mailbox` in this scope
  --> src\bus.rs:41:51
   |
41 |         let mailbox: Arc<Mailbox<u32>> = Arc::new(Mailbox::new());
   |                                                   ^^^^^^^ use of undeclared type `Mailbox`

error[E0433]: cannot find type `Mailbox` in this scope
  --> src\bus.rs:64:37
   |
64 |         let mailbox: Mailbox<u32> = Mailbox::new();
   |                                     ^^^^^^^ use of undeclared type `Mailbox`

error[E0433]: cannot find type `Deck` in this scope
  --> src\deck.rs:22:24
   |
22 |         let mut deck = Deck::new();
   |                        ^^^^ use of undeclared type `Deck`

error[E0433]: cannot find type `Deck` in this scope
  --> src\deck.rs:35:24
   |
35 |         let mut deck = Deck::new();
   |                        ^^^^ use of undeclared type `Deck`

error[E0433]: cannot find type `Deck` in this scope
  --> src\deck.rs:48:24
   |
48 |         let mut deck = Deck::new();
   |                        ^^^^ use of undeclared type `Deck`

error[E0433]: cannot find type `Deck` in this scope
  --> src\deck.rs:57:24
   |
57 |         let mut deck = Deck::new();
   |                        ^^^^ use of undeclared type `Deck`

error[E0433]: cannot find type `Deck` in this scope
  --> src\deck.rs:68:24
   |
68 |         let mut deck = Deck::with_limit(3);
   |                        ^^^^ use of undeclared type `Deck`

error[E0433]: cannot find type `Deck` in this scope
  --> src\deck.rs:80:24
   |
80 |         let mut deck = Deck::with_limit(2);
   |                        ^^^^ use of undeclared type `Deck`

error[E0433]: cannot find type `Deck` in this scope
  --> src\deck.rs:92:24
   |
92 |         let mut deck = Deck::with_limit(0);
   |                        ^^^^ use of undeclared type `Deck`

error[E0433]: cannot find type `Deck` in this scope
  --> src\deck.rs:96:20
   |
96 |         assert_eq!(Deck::default().len(), 0);
   |                    ^^^^ use of undeclared type `Deck`

error[E0433]: cannot find type `Toast` in this scope
 --> src\model.rs:9:17
  |
9 |         let t = Toast::captured("1", "Title", "Body");
  |                 ^^^^^ use of undeclared type `Toast`

error[E0433]: cannot find type `Kind` in this scope
  --> src\model.rs:13:28
   |
13 |         assert_eq!(t.kind, Kind::Captured);
   |                            ^^^^ use of undeclared type `Kind`

error[E0433]: cannot find type `Toast` in this scope
  --> src\model.rs:21:17
   |
21 |         let t = Toast::status("s", "Status", "Working", true);
   |                 ^^^^^ use of undeclared type `Toast`

error[E0433]: cannot find type `Kind` in this scope
  --> src\model.rs:22:28
   |
22 |         assert_eq!(t.kind, Kind::Status);
   |                            ^^^^ use of undeclared type `Kind`

error[E0433]: cannot find type `Toast` in this scope
  --> src\model.rs:24:17
   |
24 |         let u = Toast::status("s2", "Status", "Done", false);
   |                 ^^^^^ use of undeclared type `Toast`

error[E0433]: cannot find type `CaptureAccess` in this scope
  --> src\model.rs:30:20
   |
30 |         assert_eq!(CaptureAccess::Disabled.label(), "capture off");
   |                    ^^^^^^^^^^^^^ use of undeclared type `CaptureAccess`

error[E0433]: cannot find type `CaptureAccess` in this scope
  --> src\model.rs:31:20
   |
31 |         assert_eq!(CaptureAccess::Allowed.label(), "capture on");
   |                    ^^^^^^^^^^^^^ use of undeclared type `CaptureAccess`

error[E0433]: cannot find type `CaptureAccess` in this scope
  --> src\model.rs:32:20
   |
32 |         assert_eq!(CaptureAccess::Denied.label(), "notification access denied");
   |                    ^^^^^^^^^^^^^ use of undeclared type `CaptureAccess`

error[E0433]: cannot find type `CaptureAccess` in this scope
  --> src\model.rs:34:13
   |
34 |             CaptureAccess::Unspecified.label(),
   |             ^^^^^^^^^^^^^ use of undeclared type `CaptureAccess`

error[E0433]: cannot find type `CaptureAccess` in this scope
  --> src\model.rs:37:20
   |
37 |         assert_eq!(CaptureAccess::Unavailable.label(), "capture unavailable");
   |                    ^^^^^^^^^^^^^ use of undeclared type `CaptureAccess`

Some errors have detailed explanations: E0425, E0432, E0433.
For more information about an error, try `rustc --explain E0425`.
warning: `toastdeck` (lib test) generated 3 warnings
error: could not compile `toastdeck` (lib test) due to 30 previous errors; 3 warnings emitted
exit 101
```

```text
$ cargo test --locked --lib

running 16 tests
test bus::tests::set_waker_replaces_the_old_one ... ok
test bus::tests::drain_returns_items_in_order_and_empties ... ok
test bus::tests::waker_runs_once_per_post ... ok
test deck::tests::dismiss_all_keeps_sticky_cards ... ok
test bus::tests::post_without_waker_is_fine ... ok
test deck::tests::limit_drops_the_oldest_non_sticky_card ... ok
test deck::tests::limit_never_drops_sticky_cards ... ok
test model::tests::captured_toast_defaults ... ok
test deck::tests::limit_may_be_exceeded_only_by_sticky_cards ... ok
test deck::tests::push_same_id_replaces_in_place ... ok
test deck::tests::remove_reports_whether_it_removed ... ok
test deck::tests::with_limit_zero_becomes_one ... ok
test model::tests::status_toast_keeps_sticky_flag ... ok
test deck::tests::push_appends_in_arrival_order ... ok
test model::tests::access_labels ... ok
test bus::tests::threads_can_post_together ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.03s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-d04a6b400be0cf33.exe)
exit 0
```

