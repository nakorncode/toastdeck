---
id: 03
status: done
blocked_by: [02]
owns: [src/app.rs, src/lib.rs, Cargo.toml, Cargo.lock]
verify: cargo test --locked --lib app::
test_first: true
---

# The application: deck, overlay, capture and clicks wired together

## Goal

`app::run(corner, demo)` starts capture, owns the deck and the overlay on the UI thread, applies mailbox events, redraws, and turns clicks into dismissals. The pure parts are tested.

## Acceptance

- [x] `cargo test --locked --lib app::` passes with every test named below
- [x] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo. Read first: `src/bus.rs` (`Mailbox::set_waker`, `post`, `drain`), `src/model.rs` (`Event`, `Toast`, `CaptureAccess`), `src/deck.rs`, `src/capture/listener.rs` (`Capture::start`, `read_or_request_access`), `src/overlay/layout.rs` and `src/overlay/window.rs` (`Overlay`, `UiMessage`, `WakeHandle`, `set_handler`, `run_message_loop`), and the threading decision `docs/decisions/20261207-1139-app-threading-model.md`.

`src/lib.rs` gains `pub mod app;` and `run_with` calls `app::run(Corner::default(), false)` for `Command::Run` (a later task adds the flags). `Cargo.toml` gains the `windows` feature `Win32_UI_Shell` only if needed for `ShellExecuteW`.

`src/app.rs` public items:

- `pub enum Action { Dismiss(String), OpenAndDismiss { id: String, app_id: String }, DismissAll }` (derive Debug, PartialEq).
- `pub fn action_for_hit(hit: Hit, toasts: &[Toast]) -> Option<Action>`: `Close(i)` gives `Dismiss(id)`; `Card(i)` gives `OpenAndDismiss` when the toast has an `app_id` that passes `is_safe_app_id`, otherwise `Dismiss`; `ClearAll` gives `DismissAll`; an index out of range gives `None`.
- `pub fn is_safe_app_id(id: &str) -> bool`: the id comes from another program, so it is never passed to the shell unless it is non-empty, at most 256 characters, made only of ASCII letters and digits and the characters `. _ ! { } - \ ( )` and space, and contains no `..`.
- `pub fn apply_event(deck: &mut Deck, event: Event, answer_access: impl FnOnce(bool) -> Result<CaptureAccess, String>) -> bool`: `Push` adds to the deck, `Remove` removes, `Access` changes nothing, `AccessRequest { force, reply }` sends `answer_access(force)` through `reply` (ignore a closed channel); returns true when the deck changed.
- `pub fn apply_action(deck: &mut Deck, action: &Action) -> bool` removes the card(s); for `OpenAndDismiss` it also calls the private `open_source_app(app_id)` (best effort, errors ignored, never blocks: `ShellExecuteW` with `explorer.exe` and the argument `shell:AppsFolder\<app_id>`, hidden window).
- `pub fn demo_toasts() -> Vec<Toast>`: three captured toasts with distinct ids, app names and `app_id: None`; one has a long body that needs trimming.
- `pub fn run(corner: Corner, demo: bool) -> i32`: create the `Overlay` (on error `eprintln!` and return 1), create `Arc<Mailbox<Event>>`, set its waker to the overlay's `WakeHandle::wake`, start `Capture`, push the demo toasts when `demo`, render once, install a handler that keeps the state in an `Rc<RefCell<App>>` (deck, overlay, hover): `Wake` drains the mailbox and applies each event with `read_or_request_access`, `MouseMove` updates the hover `Hit` and redraws only when it changed, `MouseLeave` clears it, `Click` runs `action_for_hit` then `apply_action`, `DisplayChanged` redraws; every change ends with `overlay.render(deck.toasts(), hover)`. Then `run_message_loop()`; on exit the `Capture` is stopped by its `Drop` and the exit code is returned.

Tests (pure): `close_hit_dismisses_the_card`, `card_hit_opens_when_the_app_id_is_safe`, `card_hit_without_app_id_only_dismisses`, `card_hit_with_unsafe_app_id_only_dismisses`, `clear_all_hit_dismisses_all`, `hit_out_of_range_is_none`, `safe_app_id_accepts_package_and_path_forms`, `safe_app_id_rejects_quotes_dots_and_empty`, `apply_event_push_adds_a_card`, `apply_event_remove_removes_it`, `apply_event_access_request_answers_the_reply`, `apply_event_access_leaves_the_deck_alone`, `apply_action_dismiss_all_keeps_sticky_cards`, `demo_toasts_have_distinct_ids`.

## Evidence

```text
$ cargo test --locked --lib app::

running 14 tests
test app::tests::safe_app_id_rejects_quotes_dots_and_empty ... FAILED
test app::tests::apply_action_dismiss_all_keeps_sticky_cards ... FAILED
test app::tests::apply_event_remove_removes_it ... FAILED
test app::tests::apply_event_access_leaves_the_deck_alone ... FAILED
test app::tests::apply_event_access_request_answers_the_reply ... FAILED
test app::tests::card_hit_opens_when_the_app_id_is_safe ... FAILED
test app::tests::card_hit_with_unsafe_app_id_only_dismisses ... FAILED
test app::tests::card_hit_without_app_id_only_dismisses ... FAILED
test app::tests::clear_all_hit_dismisses_all ... FAILED
test app::tests::demo_toasts_have_distinct_ids ... FAILED
test app::tests::close_hit_dismisses_the_card ... FAILED
test app::tests::hit_out_of_range_is_none ... FAILED
test app::tests::apply_event_push_adds_a_card ... FAILED
test app::tests::safe_app_id_accepts_package_and_path_forms ... FAILED

failures:

---- app::tests::safe_app_id_rejects_quotes_dots_and_empty stdout ----

thread 'app::tests::safe_app_id_rejects_quotes_dots_and_empty' (23432) panicked at src\app.rs:30:5:
not yet implemented: 

---- app::tests::apply_action_dismiss_all_keeps_sticky_cards stdout ----

thread 'app::tests::apply_action_dismiss_all_keeps_sticky_cards' (21124) panicked at src\app.rs:44:5:
not yet implemented: 4

---- app::tests::apply_event_remove_removes_it stdout ----

thread 'app::tests::apply_event_remove_removes_it' (19696) panicked at src\app.rs:39:5:
not yet implemented: 2
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- app::tests::apply_event_access_leaves_the_deck_alone stdout ----

thread 'app::tests::apply_event_access_leaves_the_deck_alone' (24036) panicked at src\app.rs:39:5:
not yet implemented: 3

---- app::tests::apply_event_access_request_answers_the_reply stdout ----

thread 'app::tests::apply_event_access_request_answers_the_reply' (20696) panicked at src\app.rs:39:5:
not yet implemented: 1

---- app::tests::card_hit_opens_when_the_app_id_is_safe stdout ----

thread 'app::tests::card_hit_opens_when_the_app_id_is_safe' (9684) panicked at src\app.rs:25:5:
not yet implemented: Card(0) 1

---- app::tests::card_hit_with_unsafe_app_id_only_dismisses stdout ----

thread 'app::tests::card_hit_with_unsafe_app_id_only_dismisses' (19432) panicked at src\app.rs:25:5:
not yet implemented: Card(0) 1

---- app::tests::card_hit_without_app_id_only_dismisses stdout ----

thread 'app::tests::card_hit_without_app_id_only_dismisses' (19476) panicked at src\app.rs:25:5:
not yet implemented: Card(0) 1

---- app::tests::clear_all_hit_dismisses_all stdout ----

thread 'app::tests::clear_all_hit_dismisses_all' (3052) panicked at src\app.rs:25:5:
not yet implemented: ClearAll 1

---- app::tests::demo_toasts_have_distinct_ids stdout ----

thread 'app::tests::demo_toasts_have_distinct_ids' (24260) panicked at src\app.rs:49:5:
not yet implemented

---- app::tests::close_hit_dismisses_the_card stdout ----

thread 'app::tests::close_hit_dismisses_the_card' (20440) panicked at src\app.rs:25:5:
not yet implemented: Close(0) 1

---- app::tests::hit_out_of_range_is_none stdout ----

thread 'app::tests::hit_out_of_range_is_none' (3896) panicked at src\app.rs:25:5:
not yet implemented: Card(5) 1

---- app::tests::apply_event_push_adds_a_card stdout ----

thread 'app::tests::apply_event_push_adds_a_card' (5900) panicked at src\app.rs:39:5:
not yet implemented: 1

---- app::tests::safe_app_id_accepts_package_and_path_forms stdout ----

thread 'app::tests::safe_app_id_accepts_package_and_path_forms' (23084) panicked at src\app.rs:30:5:
not yet implemented: Microsoft.WindowsCalculator_8wekyb3d8bbwe!App


failures:
    app::tests::apply_action_dismiss_all_keeps_sticky_cards
    app::tests::apply_event_access_leaves_the_deck_alone
    app::tests::apply_event_access_request_answers_the_reply
    app::tests::apply_event_push_adds_a_card
    app::tests::apply_event_remove_removes_it
    app::tests::card_hit_opens_when_the_app_id_is_safe
    app::tests::card_hit_with_unsafe_app_id_only_dismisses
    app::tests::card_hit_without_app_id_only_dismisses
    app::tests::clear_all_hit_dismisses_all
    app::tests::close_hit_dismisses_the_card
    app::tests::demo_toasts_have_distinct_ids
    app::tests::hit_out_of_range_is_none
    app::tests::safe_app_id_accepts_package_and_path_forms
    app::tests::safe_app_id_rejects_quotes_dots_and_empty

test result: FAILED. 0 passed; 14 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1154-stacked-card-overlay)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.51s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-150bb3bcd4b82799.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib app::

running 14 tests
test app::tests::apply_event_remove_removes_it ... ok
test app::tests::apply_action_dismiss_all_keeps_sticky_cards ... ok
test app::tests::clear_all_hit_dismisses_all ... ok
test app::tests::apply_event_access_request_answers_the_reply ... ok
test app::tests::apply_event_access_leaves_the_deck_alone ... ok
test app::tests::safe_app_id_rejects_quotes_dots_and_empty ... ok
test app::tests::card_hit_with_unsafe_app_id_only_dismisses ... ok
test app::tests::card_hit_without_app_id_only_dismisses ... ok
test app::tests::apply_event_push_adds_a_card ... ok
test app::tests::close_hit_dismisses_the_card ... ok
test app::tests::demo_toasts_have_distinct_ids ... ok
test app::tests::hit_out_of_range_is_none ... ok
test app::tests::safe_app_id_accepts_package_and_path_forms ... ok
test app::tests::card_hit_opens_when_the_app_id_is_safe ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.00s

    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-98318375a018c1b2.exe)
exit 0
```

