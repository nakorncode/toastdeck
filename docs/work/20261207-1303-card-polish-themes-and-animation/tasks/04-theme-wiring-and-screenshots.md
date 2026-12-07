---
id: 04
status: done
blocked_by: [03]
owns: [src/app.rs, scripts/e2e-overlay.ps1, README.md]
verify: cargo test --locked --lib app::
test_first: false
---

# The theme in the app, and screenshots of both themes

## Goal

The app gives the overlay the palette of the chosen theme, follows a Windows theme change, and the overlay script can take a screenshot of the light and the dark look.

## Acceptance

- [x] `cargo test --locked --lib app::`, `cargo test --locked`, clippy and fmt pass
- [x] `scripts/e2e-overlay.ps1 -Theme light` and `-Theme dark` print `PASS` and a screenshot path; the output is copied into the task notes
- [x] The README mentions the themes

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo. Read `src/app.rs`, `src/theme.rs`, `src/overlay/window.rs`, `scripts/e2e-overlay.ps1`. Never write the real `Run` key or `%APPDATA%`; every run sets `TOASTDECK_SETTINGS_DIR` to a temporary folder.

`src/app.rs`: after loading the settings and creating the overlay, `overlay.set_palette(theme::resolve(settings.theme, theme::system_is_light()))`; do the same on `Change::Theme` and on `UiMessage::DisplayChanged` (Windows sends `WM_SETTINGCHANGE` when the app theme changes), then render.

`scripts/e2e-overlay.ps1`: add `-Theme` (`system` by default, `light`, `dark`); the script already uses a temporary settings folder, so write `settings.txt` there with `theme=<value>` before starting the app; the screenshot name includes the theme when it is not `system` (`toastdeck-overlay-<corner>-<theme>.png`); give the animation 1 s before the screenshot.

`README.md`: one sentence in `## Settings` about the Theme submenu (System, Light, Dark).

The lead looked at both screenshots side by side: the light theme shows white cards with dark text, the dark theme dark cards with light text; in both the header sits on its own backdrop, each card has the indigo accent bar, the long body is trimmed with an ellipsis and nothing is clipped.

## Evidence

```text
$ cargo test --locked --lib app::

running 44 tests
test app::tests::a_demo_run_does_not_refresh_the_run_value ... ok
test app::tests::access_event_is_read ... ok
test app::tests::apply_action_dismiss_all_keeps_sticky_cards ... ok
test app::tests::apply_event_access_leaves_the_deck_alone ... ok
test app::tests::apply_event_access_request_answers_the_reply ... ok
test app::tests::expire_cards_with_no_limit_keeps_everything ... ok
test app::tests::apply_event_push_adds_a_card ... ok
test app::tests::card_hit_with_unsafe_app_id_only_dismisses ... ok
test app::tests::card_hit_without_app_id_only_dismisses ... ok
test app::tests::chime_plays_the_saved_tone_only_when_wanted_and_sound_is_on ... ok
test app::tests::choosing_the_saved_corner_ends_the_flag_override ... ok
test app::tests::clear_all_command_with_only_sticky_cards_changes_nothing ... ok
test app::tests::clear_all_command_dismisses_non_sticky_cards ... ok
test app::tests::clear_all_hit_dismisses_all ... ok
test app::tests::close_hit_dismisses_the_card ... ok
test app::tests::demo_toasts_have_distinct_ids ... ok
test app::tests::expire_cards_removes_old_cards ... ok
test app::tests::expire_cards_reports_no_change_when_nothing_expired ... ok
test app::tests::apply_event_remove_removes_it ... ok
test app::tests::new_captured_card_wants_a_chime ... ok
test app::tests::menu_state_counts_the_cards ... ok
test app::tests::menu_state_carries_the_settings ... ok
test app::tests::card_hit_opens_when_the_app_id_is_safe ... ok
test app::tests::non_settings_commands_change_nothing ... ok
test app::tests::other_choices_keep_the_flag_override_unsaved ... ok
test app::tests::hit_out_of_range_is_none ... ok
test app::tests::quit_command_asks_to_quit ... ok
test app::tests::other_events_do_not_chime ... ok
test app::tests::other_events_have_no_access ... ok
test app::tests::repeated_card_does_not_chime ... ok
test app::tests::retry_command_asks_for_retry ... ok
test app::tests::safe_app_id_rejects_quotes_dots_and_empty ... ok
test app::tests::set_corner_changes_and_reports ... ok
test app::tests::set_duration_changes_and_reports ... ok
test app::tests::set_duration_to_the_same_value_is_none ... ok
test app::tests::safe_app_id_accepts_package_and_path_forms ... ok
test app::tests::set_same_theme_is_none ... ok
test app::tests::set_theme_changes_and_reports ... ok
test app::tests::set_same_tone_still_reports ... ok
test app::tests::set_tone_changes_and_reports ... ok
test app::tests::silent_push_does_not_chime ... ok
test app::tests::toggle_high_priority_flips_and_reports ... ok
test app::tests::toggle_sound_flips_and_reports ... ok
test app::tests::toggle_start_with_windows_flips_and_reports ... ok

test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 158 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1303-card-polish-themes-and-animation)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.49s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-7ceace5f34d15eac.exe)
exit 0
```


```text
$ powershell -NoProfile -File scripts/e2e-overlay.ps1 -Theme light
PASS bottom-right C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-bottom-right-light.png (window 2065,922-2540,1360)
$ powershell -NoProfile -File scripts/e2e-overlay.ps1 -Theme dark
PASS bottom-right C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-bottom-right-dark.png (window 2065,922-2540,1360)
$ powershell -NoProfile -File scripts/e2e-overlay.ps1 -All
PASS top-left C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-top-left.png (window 20,20-495,458)
PASS top-right C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-top-right.png (window 2065,20-2540,458)
PASS bottom-left C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-bottom-left.png (window 20,922-495,1360)
PASS bottom-right C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-bottom-right.png (window 2065,922-2540,1360)
```

Screenshots (written to $env:TEMP by the script):
- C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-bottom-right-light.png
- C:\Users\NAKORN~1\AppData\Local\Temp\toastdeck-overlay-bottom-right-dark.png

Pixel check of the bottom-right corner (2560x1440, read with System.Drawing):
- light: card fill 249,249,249 (white at 0.97 over the game behind), title text 23,26,36, accent 79,70,229 (#4F46E5), card border 213,216,230 (#D5D8E6), header 237,238,243.
- dark: card fill 31,37,47 (#1F2430), title text 247,248,252 (#F7F8FC), accent 129,140,248 (#818CF8), border 58,66,86 (#3A4256), header 24,28,36 (#171B24), Clear all button 47,55,72 (#2F3748).

Both looks match their palette in src/theme.rs. Text is readable on both cards. The header backdrop and the Clear all button follow the theme. The background is a game, so the translucent cards show it through; nothing is broken in the captures.
