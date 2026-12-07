---
id: 03
status: done
blocked_by: [02]
owns: [src/app.rs, src/instance.rs, src/lib.rs, Cargo.toml, Cargo.lock]
verify: cargo test --locked --lib -- instance:: app::
test_first: true
---

# The tray in the application, and one instance at a time

## Goal

`app::run` creates the tray, applies its commands (retry, clear all, quit), keeps the tray's tooltip and menu state in step with the deck and the capture access, and a second normal start exits at once.

## Acceptance

- [x] `cargo test --locked --lib -- instance:: app::` passes with every test named below, and the old `app::` tests still pass
- [x] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [x] Smoke run: `toastdeck.exe` started twice; the second process exits by itself within 3 seconds with code 0; the first keeps running; the first is then stopped (record what you saw in the notes)

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo. Read first: `src/app.rs` (the current `App`, `run`, `handle` and the existing tests), `src/tray/menu.rs` and `src/tray/window.rs` (task 01 and 02, finished), `src/overlay/window.rs` (`quit`, `set_handler`, `run_message_loop`), `src/capture/listener.rs` (`Capture::retry`), `docs/decisions/20261207-1139-app-threading-model.md`.

Smoke run (acceptance item 3), debug build `target\debug\toastdeck.exe`, no toastdeck running before. Start 1 (pid 23592) stayed alive. Two seconds later start 2 exited by itself within 3 s with code 0. Start 1 was still alive afterwards and was then stopped by the script. No toastdeck process was left. The tray icon rectangle was not checked here; that is covered by the task 04 script.

Deviations: `cargo fmt --all` reformatted `src/app.rs` after the first green run; the final verify ran after that. `app.rs` keeps `Capture` in an `Arc` shared with the tray callback, so `Capture::retry` can be called from the closure. The `Wake` handler reads `access_of` before `apply_event`, as the spec says. The tray sync runs before the redraw in every change path.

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

```text
$ cargo test --locked --lib -- instance:: app::

running 24 tests
test app::tests::access_event_is_read ... FAILED
test app::tests::clear_all_hit_dismisses_all ... ok
test app::tests::apply_event_push_adds_a_card ... ok
test app::tests::apply_event_access_leaves_the_deck_alone ... ok
test app::tests::apply_event_remove_removes_it ... ok
test app::tests::apply_event_access_request_answers_the_reply ... ok
test app::tests::card_hit_with_unsafe_app_id_only_dismisses ... ok
test app::tests::card_hit_opens_when_the_app_id_is_safe ... ok
test app::tests::card_hit_without_app_id_only_dismisses ... ok
test app::tests::clear_all_command_dismisses_non_sticky_cards ... FAILED
test app::tests::clear_all_command_with_only_sticky_cards_changes_nothing ... FAILED
test app::tests::apply_action_dismiss_all_keeps_sticky_cards ... ok
test app::tests::close_hit_dismisses_the_card ... ok
test app::tests::menu_state_counts_the_cards ... FAILED
test app::tests::demo_toasts_have_distinct_ids ... ok
test app::tests::hit_out_of_range_is_none ... ok
test app::tests::quit_command_asks_to_quit ... FAILED
test app::tests::safe_app_id_accepts_package_and_path_forms ... ok
test app::tests::retry_command_asks_for_retry ... FAILED
test app::tests::other_events_have_no_access ... FAILED
test app::tests::safe_app_id_rejects_quotes_dots_and_empty ... ok
test instance::tests::acquire_works_again_after_drop ... FAILED
test instance::tests::different_names_do_not_conflict ... FAILED
test instance::tests::second_acquire_of_the_same_name_fails ... FAILED

failures:

---- app::tests::access_event_is_read stdout ----

thread 'app::tests::access_event_is_read' (20560) panicked at src\app.rs:201:5:
not yet implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- app::tests::clear_all_command_dismisses_non_sticky_cards stdout ----

thread 'app::tests::clear_all_command_dismisses_non_sticky_cards' (24004) panicked at src\app.rs:191:5:
not yet implemented

---- app::tests::clear_all_command_with_only_sticky_cards_changes_nothing stdout ----

thread 'app::tests::clear_all_command_with_only_sticky_cards_changes_nothing' (21244) panicked at src\app.rs:191:5:
not yet implemented

---- app::tests::menu_state_counts_the_cards stdout ----

thread 'app::tests::menu_state_counts_the_cards' (22896) panicked at src\app.rs:196:5:
not yet implemented

---- app::tests::quit_command_asks_to_quit stdout ----

thread 'app::tests::quit_command_asks_to_quit' (19336) panicked at src\app.rs:191:5:
not yet implemented

---- app::tests::retry_command_asks_for_retry stdout ----

thread 'app::tests::retry_command_asks_for_retry' (22992) panicked at src\app.rs:191:5:
not yet implemented

---- app::tests::other_events_have_no_access stdout ----

thread 'app::tests::other_events_have_no_access' (3412) panicked at src\app.rs:201:5:
not yet implemented

---- instance::tests::acquire_works_again_after_drop stdout ----

thread 'instance::tests::acquire_works_again_after_drop' (21400) panicked at src\instance.rs:26:5:
not yet implemented

---- instance::tests::different_names_do_not_conflict stdout ----

thread 'instance::tests::different_names_do_not_conflict' (2336) panicked at src\instance.rs:26:5:
not yet implemented

---- instance::tests::second_acquire_of_the_same_name_fails stdout ----

thread 'instance::tests::second_acquire_of_the_same_name_fails' (22960) panicked at src\instance.rs:26:5:
not yet implemented


failures:
    app::tests::access_event_is_read
    app::tests::clear_all_command_dismisses_non_sticky_cards
    app::tests::clear_all_command_with_only_sticky_cards_changes_nothing
    app::tests::menu_state_counts_the_cards
    app::tests::other_events_have_no_access
    app::tests::quit_command_asks_to_quit
    app::tests::retry_command_asks_for_retry
    instance::tests::acquire_works_again_after_drop
    instance::tests::different_names_do_not_conflict
    instance::tests::second_acquire_of_the_same_name_fails

test result: FAILED. 14 passed; 10 failed; 0 ignored; 0 measured; 88 filtered out; finished in 0.00s

   Compiling windows v0.61.3
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1221-tray-icon-and-menu)
warning: unused import: `windows::core::PCWSTR`
 --> src\instance.rs:3:5
  |
3 | use windows::core::PCWSTR;
  |     ^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused imports: `ERROR_ALREADY_EXISTS` and `GetLastError`
 --> src\instance.rs:4:47
  |
4 | use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
  |                                               ^^^^^^^^^^^^  ^^^^^^^^^^^^^^^^^^^^

warning: unused import: `windows::Win32::System::Threading::CreateMutexW`
 --> src\instance.rs:5:5
  |
5 | use windows::Win32::System::Threading::CreateMutexW;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

warning: `toastdeck` (lib test) generated 3 warnings (run `cargo fix --lib -p toastdeck --tests` to apply 3 suggestions)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 15.85s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-1ebaf22883bf8838.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib -- instance:: app::

running 24 tests
test app::tests::access_event_is_read ... ok
test app::tests::apply_action_dismiss_all_keeps_sticky_cards ... ok
test app::tests::apply_event_access_leaves_the_deck_alone ... ok
test app::tests::clear_all_command_with_only_sticky_cards_changes_nothing ... ok
test app::tests::apply_event_access_request_answers_the_reply ... ok
test app::tests::apply_event_remove_removes_it ... ok
test app::tests::menu_state_counts_the_cards ... ok
test app::tests::card_hit_with_unsafe_app_id_only_dismisses ... ok
test app::tests::card_hit_without_app_id_only_dismisses ... ok
test app::tests::clear_all_hit_dismisses_all ... ok
test app::tests::close_hit_dismisses_the_card ... ok
test app::tests::apply_event_push_adds_a_card ... ok
test app::tests::hit_out_of_range_is_none ... ok
test app::tests::card_hit_opens_when_the_app_id_is_safe ... ok
test app::tests::other_events_have_no_access ... ok
test app::tests::quit_command_asks_to_quit ... ok
test app::tests::retry_command_asks_for_retry ... ok
test app::tests::safe_app_id_accepts_package_and_path_forms ... ok
test app::tests::clear_all_command_dismisses_non_sticky_cards ... ok
test app::tests::safe_app_id_rejects_quotes_dots_and_empty ... ok
test app::tests::demo_toasts_have_distinct_ids ... ok
test instance::tests::different_names_do_not_conflict ... ok
test instance::tests::acquire_works_again_after_drop ... ok
test instance::tests::second_acquire_of_the_same_name_fails ... ok

test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 88 filtered out; finished in 0.00s

    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-1ebaf22883bf8838.exe)
exit 0
```

