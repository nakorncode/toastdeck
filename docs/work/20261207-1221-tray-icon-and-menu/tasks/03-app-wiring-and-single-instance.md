---
id: 03
status: open
blocked_by: [02]
owns: [src/app.rs, src/instance.rs, src/lib.rs, Cargo.toml, Cargo.lock]
verify: cargo test --locked --lib -- instance:: app::
test_first: true
---

# The tray in the application, and one instance at a time

## Goal

`app::run` creates the tray, applies its commands (retry, clear all, quit), keeps the tray's tooltip and menu state in step with the deck and the capture access, and a second normal start exits at once.

## Acceptance

- [ ] `cargo test --locked --lib -- instance:: app::` passes with every test named below, and the old `app::` tests still pass
- [ ] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [ ] Smoke run: `toastdeck.exe` started twice; the second process exits by itself within 3 seconds with code 0; the first keeps running; the first is then stopped (record what you saw in the notes)

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo. Read first: `src/app.rs` (the current `App`, `run`, `handle` and the existing tests), `src/tray/menu.rs` and `src/tray/window.rs` (task 01 and 02, finished), `src/overlay/window.rs` (`quit`, `set_handler`, `run_message_loop`), `src/capture/listener.rs` (`Capture::retry`), `docs/decisions/20261207-1139-app-threading-model.md`.

`src/instance.rs`: `pub const MUTEX_NAME: &str = "Local\\toastdeck-single-instance";` `pub struct Guard` (owns the mutex handle; `Drop` closes it); `pub fn acquire(name: &str) -> Option<Guard>`: `CreateMutexW`; when the call fails or `GetLastError()` is `ERROR_ALREADY_EXISTS` close the handle and return `None`. Add to `Cargo.toml` only the `windows` features that this needs (for example `Win32_System_Threading`, `Win32_Security`). No `unwrap` or `expect` in non-test code.

`src/lib.rs` gains `pub mod instance;`.

`src/app.rs` changes:
- `pub fn apply_command(deck: &mut Deck, command: TrayCommand) -> Outcome` with `pub enum Outcome { Changed(bool), RetryAccess, Quit }` (derive Debug, PartialEq): `ClearAll` gives `Changed(deck.dismiss_all() > 0)`, `RetryAccess` gives `RetryAccess`, `Quit` gives `Quit`.
- `pub fn menu_state(access: CaptureAccess, deck: &Deck) -> MenuState` (cards = `deck.len()`).
- `pub fn access_of(event: &Event) -> Option<CaptureAccess>`: `Some` for `Event::Access`, `None` otherwise.
- `App` keeps the current `CaptureAccess` (initially `Unspecified`); the `Wake` handler reads it from the drained events with `access_of` before it applies them.
- `run(corner, demo)`: when `demo` is false, take `instance::acquire(MUTEX_NAME)` first and return 0 when it is `None`; keep the guard alive until `run` returns. Create the `Tray` after the overlay with a callback that applies `apply_command` to the shared state (the callback and the overlay handler share the state through the same `Rc<RefCell<App>>`, with `try_borrow_mut` so a nested call is ignored): `Changed(true)` re-renders, `RetryAccess` calls `capture.retry()` (so `App` or the closure must own the `Capture`), `Quit` calls `overlay::window::quit()`. After every change that can alter the card count or the access, call `tray.set_state(menu_state(...))`, including once at start. When `Tray::new` fails, `eprintln!` one line and keep running without a tray. On the way out (after `run_message_loop` returns) drop the tray first, then install the no-op handler as before so the window is destroyed, then let the capture stop.

Tests (pure, plus the mutex): `second_acquire_of_the_same_name_fails`, `acquire_works_again_after_drop`, `different_names_do_not_conflict` (use a name made unique per test with the process id, never `MUTEX_NAME`), `clear_all_command_dismisses_non_sticky_cards`, `clear_all_command_with_only_sticky_cards_changes_nothing`, `retry_command_asks_for_retry`, `quit_command_asks_to_quit`, `access_event_is_read`, `other_events_have_no_access`, `menu_state_counts_the_cards`.

## Evidence

