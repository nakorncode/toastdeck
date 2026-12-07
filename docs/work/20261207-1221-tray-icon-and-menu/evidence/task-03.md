# Evidence of task 03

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
