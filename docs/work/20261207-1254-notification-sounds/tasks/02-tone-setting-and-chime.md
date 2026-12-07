---
id: 02
status: done
blocked_by: [01]
owns: [src/settings.rs, src/tray/menu.rs, src/app.rs, scripts/e2e-settings.ps1, README.md]
verify: cargo test --locked --lib -- settings:: tray::menu:: app::
test_first: true
---

# The tone setting, its menu and the chime

## Goal

The user picks a tone in the tray menu, it is saved, and a new card plays it when sound is on.

## Acceptance

- [x] `cargo test --locked --lib -- settings:: tray::menu:: app::` passes with every test named below and the existing ones
- [x] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [x] `scripts/e2e-settings.ps1` passes, now also sending a tone id and requiring `tone=capella` in the settings file; its output is copied into the task notes
- [x] The README says which tones ship, how to pick one, and credits the Android Open Source Project under Apache 2.0

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. Read `src/sound.rs`, `src/settings.rs`, `src/tray/menu.rs`, `src/app.rs`, `scripts/e2e-settings.ps1`. Never write the real `Run` key or `%APPDATA%`: every run of the app sets `TOASTDECK_SETTINGS_DIR` to a temporary folder first, and never send menu id 1004.

`src/settings.rs`: `Settings` gains `pub tone: crate::sound::Tone` (default `Argon`); `parse` and `render` handle the key `tone` with `Tone::name`; a bad value keeps the default. Update `defaults_match_the_spec` and the round-trip test; add `tone_is_parsed_and_rendered`, `bad_tone_keeps_the_default`.

`src/tray/menu.rs`: `TrayCommand` gains `SetTone(Tone)`; `pub const ID_TONE_BASE: u32 = 1300;` (id = base + index in `Tone::ALL`); `command_for_id` and `id_for_command` cover it; in the `Settings` submenu add `Submenu "Sound tone"` with one `Radio` per tone (labels `Tone::label`, current one selected), placed after `Play sound` and before the separator. Add tests `tone_radio_marks_only_the_current_tone`, `tone_ids_follow_list_order`; keep `ids_are_unique` covering the new ids.

`src/app.rs`: `Change` gains `Tone(Tone)`; `apply_setting` handles `SetTone` (`Change::None` is not returned for the same tone: choosing the current tone previews it again, so always return `Change::Tone` and save). The side effect of `Change::Tone(t)` is `sound::play(t)`. Add `pub fn chime_wanted(deck: &Deck, event: &Event) -> bool`: true only for `Event::Push { toast, sound: true }` whose `toast.id` is not already in the deck; call it before the event is applied. In the `Wake` handler, when any drained event wanted a chime and `settings.sound` is true, call `sound::play(settings.tone)` once, after the render. The demo cards and status cards never chime (the status card is pushed with `sound: false`, and the demo cards are added directly to the deck). Tests: `new_captured_card_wants_a_chime`, `repeated_card_does_not_chime`, `silent_push_does_not_chime`, `other_events_do_not_chime`, `set_tone_changes_and_reports`, `set_same_tone_still_reports`.

`scripts/e2e-settings.ps1`: in run 1 also send `WM_COMMAND` with `1306` (Capella, the seventh tone) before reading the file, and require `tone=capella`. The script already uses a temporary settings folder.

`README.md`: add a short `## Sounds` section (the eight tones, default Argon, `Settings` then `Sound tone`, `Play sound` turns it off; credit: notification tones from the Android Open Source Project, Apache License 2.0, see `assets/sounds/wav/NOTICE.md`) and remove the sentence that says the sound arrives later.

Run results (lead agent did not commit; implementer ran these in the worktree):

- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo fmt --all` then `cargo fmt --all --check`: exit 0
- `cargo test --locked`: 166 passed, 0 failed, 12 ignored (lib); the 2 integration tests passed
- `cargo build --locked --release`: `target/release/toastdeck.exe` is 1,208,832 bytes
- Before and after the e2e run: no toastdeck process, `%APPDATA%\toastdeck` absent, no `toastdeck` value under the Run key

`powershell -NoProfile -ExecutionPolicy Bypass -File scripts/e2e-settings.ps1`, exit 0:

```text
step 1: refuse when a tray window already exists
step 2: build with cargo build --locked
run 1: start toastdeck --demo with no --corner
run 1: menu sound off (1006), 10 seconds (1100), top-left (1200), Capella tone (1306)
run 1: the settings file holds the four choices
run 1: the overlay sits at the top-left of the work area
run 1: the demo cards expire after 10 s; waiting up to 20 s for the overlay to hide
run 1: Quit (id 1003); the app must exit within 5 s
run 2: start toastdeck --demo with no --corner; the saved corner must be used
run 2: Quit (id 1003); the app must exit within 5 s
PASS settings saved, applied and restored
```

Notes on the change:

- Choosing a tone in the menu plays it even while `Play sound` is off, so the e2e run 1 plays the Capella preview once. This follows the spec's preview rule.
- `src/tray/window.rs` needed no change; its tests still compile.
- The README `Planned` list still says `free notification sounds`. The spec did not name that line, so it was left alone.

## Evidence

```text
$ cargo test --locked --lib -- settings:: tray::menu:: app::

running 74 tests
test app::tests::a_demo_run_does_not_refresh_the_run_value ... ok
test app::tests::access_event_is_read ... ok
test app::tests::close_hit_dismisses_the_card ... ok
test app::tests::apply_event_push_adds_a_card ... ok
test app::tests::apply_action_dismiss_all_keeps_sticky_cards ... ok
test app::tests::apply_event_access_request_answers_the_reply ... ok
test app::tests::apply_event_remove_removes_it ... ok
test app::tests::card_hit_opens_when_the_app_id_is_safe ... ok
test app::tests::card_hit_without_app_id_only_dismisses ... ok
test app::tests::choosing_the_saved_corner_ends_the_flag_override ... ok
test app::tests::clear_all_command_with_only_sticky_cards_changes_nothing ... ok
test app::tests::clear_all_hit_dismisses_all ... ok
test app::tests::apply_event_access_leaves_the_deck_alone ... ok
test app::tests::expire_cards_removes_old_cards ... ok
test app::tests::demo_toasts_have_distinct_ids ... ok
test app::tests::expire_cards_reports_no_change_when_nothing_expired ... ok
test app::tests::hit_out_of_range_is_none ... ok
test app::tests::card_hit_with_unsafe_app_id_only_dismisses ... ok
test app::tests::clear_all_command_dismisses_non_sticky_cards ... ok
test app::tests::menu_state_carries_the_settings ... ok
test app::tests::expire_cards_with_no_limit_keeps_everything ... ok
test app::tests::menu_state_counts_the_cards ... ok
test app::tests::non_settings_commands_change_nothing ... ok
test app::tests::other_choices_keep_the_flag_override_unsaved ... ok
test app::tests::other_events_do_not_chime ... ok
test app::tests::new_captured_card_wants_a_chime ... FAILED
test app::tests::other_events_have_no_access ... ok
test app::tests::quit_command_asks_to_quit ... ok
test app::tests::retry_command_asks_for_retry ... ok
test app::tests::safe_app_id_accepts_package_and_path_forms ... ok
test app::tests::repeated_card_does_not_chime ... ok
test app::tests::safe_app_id_rejects_quotes_dots_and_empty ... ok
test app::tests::set_corner_changes_and_reports ... ok
test app::tests::set_duration_changes_and_reports ... ok
test app::tests::set_duration_to_the_same_value_is_none ... ok
test app::tests::set_tone_changes_and_reports ... FAILED
test app::tests::set_same_tone_still_reports ... FAILED
test app::tests::silent_push_does_not_chime ... ok
test app::tests::toggle_high_priority_flips_and_reports ... ok
test app::tests::toggle_sound_flips_and_reports ... ok
test app::tests::toggle_start_with_windows_flips_and_reports ... ok
test settings::tests::bad_tone_keeps_the_default ... ok
test settings::tests::defaults_match_the_spec ... ok
test settings::tests::dir_from_prefers_the_variable ... ok
test settings::tests::dir_from_with_nothing_is_none ... ok
test settings::tests::dir_from_uses_appdata_folder ... ok
test settings::tests::duration_names_round_trip ... ok
test settings::tests::duration_limits ... ok
test settings::tests::parse_ignores_unknown_keys_and_bad_values ... ok
test settings::tests::parse_skips_a_byte_order_mark ... ok
test settings::tests::parse_trims_and_skips_comments_and_blank_lines ... ok
test settings::tests::load_from_missing_file_gives_defaults ... ok
test settings::tests::render_then_parse_round_trips ... FAILED
test settings::tests::parse_later_duplicate_wins ... ok
test tray::menu::tests::clear_all_is_enabled_only_with_cards ... ok
test tray::menu::tests::corner_radio_marks_only_the_current_corner ... ok
test tray::menu::tests::duration_radio_marks_only_the_current_choice ... ok
test settings::tests::tone_is_parsed_and_rendered ... FAILED
test tray::menu::tests::duration_and_corner_ids_follow_list_order ... ok
test tray::menu::tests::ids_are_unique ... FAILED
test tray::menu::tests::ids_round_trip_through_commands ... ok
test tray::menu::tests::quit_is_always_enabled ... ok
test tray::menu::tests::retry_is_enabled_unless_access_is_allowed ... ok
test tray::menu::tests::separator_comes_before_quit ... ok
test tray::menu::tests::setting_ids_round_trip_through_commands ... ok
test tray::menu::tests::tone_ids_follow_list_order ... FAILED
test tray::menu::tests::settings_submenu_follows_the_settings ... FAILED
test tray::menu::tests::tooltip_fits_the_limit ... ok
test tray::menu::tests::tooltip_for_zero_one_and_many ... ok
test tray::menu::tests::unknown_id_is_not_a_command ... ok
test tray::menu::tests::tone_radio_marks_only_the_current_tone ... FAILED
test settings::tests::save_replaces_an_existing_file ... FAILED
test settings::tests::save_then_load_round_trips_in_a_folder ... FAILED
test settings::tests::load_from_reads_only_the_start_of_a_huge_file ... ok

failures:

---- app::tests::new_captured_card_wants_a_chime stdout ----

thread 'app::tests::new_captured_card_wants_a_chime' (24232) panicked at src\app.rs:1067:9:
assertion failed: chime_wanted(&deck, &event)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- app::tests::set_tone_changes_and_reports stdout ----

thread 'app::tests::set_tone_changes_and_reports' (23316) panicked at src\app.rs:1043:9:
assertion `left == right` failed
  left: None
 right: Tone(Capella)

---- app::tests::set_same_tone_still_reports stdout ----

thread 'app::tests::set_same_tone_still_reports' (23356) panicked at src\app.rs:1053:9:
assertion `left == right` failed
  left: None
 right: Tone(Argon)

---- settings::tests::render_then_parse_round_trips stdout ----

thread 'settings::tests::render_then_parse_round_trips' (23380) panicked at src\settings.rs:324:13:
assertion `left == right` failed
  left: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Argon }
 right: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Capella }

---- settings::tests::tone_is_parsed_and_rendered stdout ----

thread 'settings::tests::tone_is_parsed_and_rendered' (20724) panicked at src\settings.rs:306:9:
assertion `left == right` failed
  left: Argon
 right: Capella

---- tray::menu::tests::ids_are_unique stdout ----

thread 'tray::menu::tests::ids_are_unique' (22888) panicked at src\tray\menu.rs:635:13:
assertion `left == right` failed
  left: 15
 right: 23

---- tray::menu::tests::tone_ids_follow_list_order stdout ----

thread 'tray::menu::tests::tone_ids_follow_list_order' (20016) panicked at src\tray\menu.rs:491:13:
assertion `left == right` failed
  left: None
 right: Some(SetTone(Acrux))

---- tray::menu::tests::settings_submenu_follows_the_settings stdout ----

thread 'tray::menu::tests::settings_submenu_follows_the_settings' (23744) panicked at src\tray\menu.rs:403:9:
assertion `left == right` failed
  left: 6
 right: 7

---- tray::menu::tests::tone_radio_marks_only_the_current_tone stdout ----

thread 'tray::menu::tests::tone_radio_marks_only_the_current_tone' (20500) panicked at src\tray\menu.rs:324:14:
menu has the submenu

---- settings::tests::save_replaces_an_existing_file stdout ----

thread 'settings::tests::save_replaces_an_existing_file' (20400) panicked at src\settings.rs:491:9:
assertion `left == right` failed
  left: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Argon }
 right: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Capella }

---- settings::tests::save_then_load_round_trips_in_a_folder stdout ----

thread 'settings::tests::save_then_load_round_trips_in_a_folder' (19696) panicked at src\settings.rs:451:9:
assertion `left == right` failed
  left: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Argon }
 right: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Capella }


failures:
    app::tests::new_captured_card_wants_a_chime
    app::tests::set_same_tone_still_reports
    app::tests::set_tone_changes_and_reports
    settings::tests::render_then_parse_round_trips
    settings::tests::save_replaces_an_existing_file
    settings::tests::save_then_load_round_trips_in_a_folder
    settings::tests::tone_is_parsed_and_rendered
    tray::menu::tests::ids_are_unique
    tray::menu::tests::settings_submenu_follows_the_settings
    tray::menu::tests::tone_ids_follow_list_order
    tray::menu::tests::tone_radio_marks_only_the_current_tone

test result: FAILED. 63 passed; 11 failed; 0 ignored; 0 measured; 104 filtered out; finished in 0.02s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1254-notification-sounds)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.72s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-7ceace5f34d15eac.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib -- settings:: tray::menu:: app::

running 74 tests
test app::tests::a_demo_run_does_not_refresh_the_run_value ... ok
test app::tests::apply_event_remove_removes_it ... ok
test app::tests::apply_action_dismiss_all_keeps_sticky_cards ... ok
test app::tests::card_hit_without_app_id_only_dismisses ... ok
test app::tests::apply_event_access_leaves_the_deck_alone ... ok
test app::tests::expire_cards_reports_no_change_when_nothing_expired ... ok
test app::tests::apply_event_push_adds_a_card ... ok
test app::tests::clear_all_command_dismisses_non_sticky_cards ... ok
test app::tests::card_hit_with_unsafe_app_id_only_dismisses ... ok
test app::tests::card_hit_opens_when_the_app_id_is_safe ... ok
test app::tests::apply_event_access_request_answers_the_reply ... ok
test app::tests::clear_all_command_with_only_sticky_cards_changes_nothing ... ok
test app::tests::close_hit_dismisses_the_card ... ok
test app::tests::expire_cards_removes_old_cards ... ok
test app::tests::demo_toasts_have_distinct_ids ... ok
test app::tests::access_event_is_read ... ok
test app::tests::expire_cards_with_no_limit_keeps_everything ... ok
test app::tests::hit_out_of_range_is_none ... ok
test app::tests::menu_state_counts_the_cards ... ok
test app::tests::clear_all_hit_dismisses_all ... ok
test app::tests::new_captured_card_wants_a_chime ... ok
test app::tests::non_settings_commands_change_nothing ... ok
test app::tests::menu_state_carries_the_settings ... ok
test app::tests::choosing_the_saved_corner_ends_the_flag_override ... ok
test app::tests::other_choices_keep_the_flag_override_unsaved ... ok
test app::tests::other_events_do_not_chime ... ok
test app::tests::other_events_have_no_access ... ok
test app::tests::retry_command_asks_for_retry ... ok
test app::tests::repeated_card_does_not_chime ... ok
test app::tests::quit_command_asks_to_quit ... ok
test app::tests::safe_app_id_accepts_package_and_path_forms ... ok
test app::tests::set_duration_changes_and_reports ... ok
test app::tests::set_corner_changes_and_reports ... ok
test app::tests::safe_app_id_rejects_quotes_dots_and_empty ... ok
test app::tests::set_duration_to_the_same_value_is_none ... ok
test app::tests::set_same_tone_still_reports ... ok
test app::tests::set_tone_changes_and_reports ... ok
test app::tests::toggle_start_with_windows_flips_and_reports ... ok
test app::tests::toggle_high_priority_flips_and_reports ... ok
test app::tests::toggle_sound_flips_and_reports ... ok
test settings::tests::bad_tone_keeps_the_default ... ok
test app::tests::silent_push_does_not_chime ... ok
test settings::tests::defaults_match_the_spec ... ok
test settings::tests::dir_from_prefers_the_variable ... ok
test settings::tests::dir_from_uses_appdata_folder ... ok
test settings::tests::dir_from_with_nothing_is_none ... ok
test settings::tests::duration_limits ... ok
test settings::tests::duration_names_round_trip ... ok
test settings::tests::parse_ignores_unknown_keys_and_bad_values ... ok
test settings::tests::parse_later_duplicate_wins ... ok
test settings::tests::parse_skips_a_byte_order_mark ... ok
test settings::tests::parse_trims_and_skips_comments_and_blank_lines ... ok
test settings::tests::render_then_parse_round_trips ... ok
test settings::tests::load_from_missing_file_gives_defaults ... ok
test settings::tests::tone_is_parsed_and_rendered ... ok
test tray::menu::tests::clear_all_is_enabled_only_with_cards ... ok
test tray::menu::tests::corner_radio_marks_only_the_current_corner ... ok
test tray::menu::tests::duration_and_corner_ids_follow_list_order ... ok
test tray::menu::tests::duration_radio_marks_only_the_current_choice ... ok
test tray::menu::tests::ids_round_trip_through_commands ... ok
test tray::menu::tests::ids_are_unique ... ok
test tray::menu::tests::quit_is_always_enabled ... ok
test tray::menu::tests::retry_is_enabled_unless_access_is_allowed ... ok
test tray::menu::tests::separator_comes_before_quit ... ok
test tray::menu::tests::setting_ids_round_trip_through_commands ... ok
test tray::menu::tests::settings_submenu_follows_the_settings ... ok
test tray::menu::tests::tone_ids_follow_list_order ... ok
test tray::menu::tests::tone_radio_marks_only_the_current_tone ... ok
test tray::menu::tests::tooltip_fits_the_limit ... ok
test tray::menu::tests::tooltip_for_zero_one_and_many ... ok
test tray::menu::tests::unknown_id_is_not_a_command ... ok
test settings::tests::save_replaces_an_existing_file ... ok
test settings::tests::save_then_load_round_trips_in_a_folder ... ok
test settings::tests::load_from_reads_only_the_start_of_a_huge_file ... ok

test result: ok. 74 passed; 0 failed; 0 ignored; 0 measured; 104 filtered out; finished in 0.02s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1254-notification-sounds)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.60s
     Running unittests src\lib.rs (G:/NakornCode/git/toastdeck/target\debug\deps\toastdeck-7ceace5f34d15eac.exe)
exit 0
```

