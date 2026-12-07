---
id: 01
status: done
blocked_by: []
owns: [src/theme.rs, src/lib.rs, src/settings.rs, src/tray/menu.rs, src/app.rs]
verify: cargo test --locked --lib -- theme:: settings:: tray::menu:: app::
test_first: true
---

# The palettes, the theme setting and its menu

## Goal

Two readable palettes, a saved theme choice in the tray menu, and the Windows app theme can be read.

## Acceptance

- [x] `cargo test --locked --lib -- theme:: settings:: tray::menu:: app::` passes with every test named below and the existing ones
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. Read `src/settings.rs`, `src/tray/menu.rs`, `src/app.rs`, `src/overlay/window.rs` (the current colour constants near the top), `src/autostart.rs` (registry style). Never write to the registry here (reading only), never touch `%APPDATA%`. No new crate; `Cargo.toml` needs no change if the registry feature is already there.

`src/theme.rs` (`pub mod theme;` in `src/lib.rs`):
- `pub enum ThemeChoice { System, Light, Dark }` (derive Clone, Copy, Debug, PartialEq, Eq, Default with `System`), `ALL: [ThemeChoice; 3]` in that order, `name` (`system`, `light`, `dark`), `parse` (those names, case-insensitive), `label` (`System`, `Light`, `Dark`).
- `pub type Colour = [f32; 4];` (red, green, blue, alpha, each 0.0 to 1.0).
- `pub struct Palette { pub card: Colour, pub card_hover: Colour, pub border: Colour, pub text: Colour, pub muted: Colour, pub accent: Colour, pub header: Colour, pub button: Colour, pub button_hover: Colour, pub close_hover: Colour, pub shadow: Colour }` (derive Clone, Copy, Debug, PartialEq).
- `pub const DARK: Palette` and `pub const LIGHT: Palette`. Dark: card `#1F2430` at 0.96, hover `#2A3140` at 0.98, border `#3A4256`, text `#F7F8FC`, muted `#AAB2C5`, accent `#818CF8`, header `#171B24` at 0.94, button `#2F3748`, button hover `#3D4760`, close hover white at 0.16, shadow black at 0.28. Light: card `#FFFFFF` at 0.97, hover `#F1F2FA`, border `#D5D8E6`, text `#171A24`, muted `#555C70`, accent `#4F46E5`, header `#F4F5FB` at 0.96, button `#E3E5F2`, button hover `#D3D6EB`, close hover black at 0.08, shadow black at 0.18. Provide a `const fn hex(rgb: u32, alpha: f32) -> Colour` helper.
- `pub fn contrast(foreground: Colour, background: Colour) -> f32`: the WCAG contrast ratio of the two opaque colours (alpha ignored), with the sRGB linearisation.
- `pub fn resolve(choice: ThemeChoice, system_is_light: bool) -> &'static Palette`.
- `pub fn system_is_light() -> bool`: reads the DWORD `AppsUseLightTheme` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize` with `RegGetValueW`; any failure gives `false` (dark). The pure part `pub fn light_from_value(value: Option<u32>) -> bool` is `value.map(|v| v != 0).unwrap_or(false)`.
- Tests: `theme_names_round_trip`, `resolve_follows_choice_and_system`, `contrast_of_black_and_white_is_21`, `dark_text_and_muted_are_readable` (text and muted against card, card_hover; text against header and button, button_hover: each at least 4.5), `light_text_and_muted_are_readable` (same pairs), `accent_is_visible_on_both_cards` (accent against card at least 3.0), `light_from_value_reads_zero_as_dark`. If a listed colour fails a threshold, adjust that colour slightly and say so in your report.

`src/settings.rs`: `Settings` gains `pub theme: ThemeChoice` (default `System`), key `theme`; tests `theme_is_parsed_and_rendered`; update the existing default and round-trip tests.

`src/tray/menu.rs`: `TrayCommand::SetTheme(ThemeChoice)`, `pub const ID_THEME_BASE: u32 = 1400;` (base + index in `ThemeChoice::ALL`), a `Submenu "Theme"` of radio items in the `Settings` submenu after `Screen corner`; tests `theme_radio_marks_only_the_current_choice`, `theme_ids_follow_list_order`; keep `ids_are_unique` up to date.

`src/app.rs`: `Change::Theme(ThemeChoice)`, `apply_setting` handles `SetTheme` (`Change::None` for the same value); the side effect of `Change::Theme` is nothing yet (task 04 gives the palette to the overlay). Tests `set_theme_changes_and_reports`, `set_same_theme_is_none`.

## Evidence

```text
$ cargo test --locked --lib -- theme:: settings:: tray::menu:: app::
test settings::tests::load_from_missing_file_gives_defaults ... ok
test settings::tests::render_then_parse_round_trips ... FAILED
test settings::tests::theme_is_parsed_and_rendered ... FAILED
test settings::tests::tone_is_parsed_and_rendered ... ok
test theme::tests::accent_is_visible_on_both_cards ... FAILED
test theme::tests::contrast_of_black_and_white_is_21 ... FAILED
test theme::tests::dark_text_and_muted_are_readable ... FAILED
test theme::tests::light_from_value_reads_zero_as_dark ... FAILED
test theme::tests::light_text_and_muted_are_readable ... FAILED
test theme::tests::resolve_follows_choice_and_system ... FAILED
test tray::menu::tests::clear_all_is_enabled_only_with_cards ... ok
test theme::tests::theme_names_round_trip ... FAILED
test tray::menu::tests::corner_radio_marks_only_the_current_corner ... ok
test tray::menu::tests::duration_and_corner_ids_follow_list_order ... ok
test tray::menu::tests::ids_are_unique ... FAILED
test tray::menu::tests::ids_round_trip_through_commands ... ok
test tray::menu::tests::duration_radio_marks_only_the_current_choice ... ok
test tray::menu::tests::quit_is_always_enabled ... ok
test tray::menu::tests::retry_is_enabled_unless_access_is_allowed ... ok
test tray::menu::tests::separator_comes_before_quit ... ok
test tray::menu::tests::setting_ids_round_trip_through_commands ... ok
test tray::menu::tests::settings_submenu_follows_the_settings ... FAILED
test tray::menu::tests::theme_ids_follow_list_order ... FAILED
test tray::menu::tests::theme_radio_marks_only_the_current_choice ... FAILED
test tray::menu::tests::tone_ids_follow_list_order ... ok
test tray::menu::tests::tooltip_fits_the_limit ... ok
test tray::menu::tests::tone_radio_marks_only_the_current_tone ... ok
test tray::menu::tests::tooltip_for_zero_one_and_many ... ok
test tray::menu::tests::unknown_id_is_not_a_command ... ok
test settings::tests::save_then_load_round_trips_in_a_folder ... FAILED
test settings::tests::save_replaces_an_existing_file ... FAILED
test settings::tests::load_from_reads_only_the_start_of_a_huge_file ... ok

failures:

---- app::tests::set_theme_changes_and_reports stdout ----

thread 'app::tests::set_theme_changes_and_reports' (10920) panicked at src\app.rs:1090:9:
assertion `left == right` failed
  left: None
 right: Theme(Dark)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- settings::tests::render_then_parse_round_trips stdout ----

thread 'settings::tests::render_then_parse_round_trips' (19224) panicked at src\settings.rs:349:13:
assertion `left == right` failed
  left: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Capella, theme: System }
 right: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Capella, theme: Dark }

---- settings::tests::theme_is_parsed_and_rendered stdout ----

thread 'settings::tests::theme_is_parsed_and_rendered' (21984) panicked at src\settings.rs:318:9:
assertion `left == right` failed
  left: System
 right: Dark

---- theme::tests::accent_is_visible_on_both_cards stdout ----

thread 'theme::tests::accent_is_visible_on_both_cards' (11684) panicked at src\theme.rs:105:5:
not yet implemented

---- theme::tests::contrast_of_black_and_white_is_21 stdout ----

thread 'theme::tests::contrast_of_black_and_white_is_21' (21068) panicked at src\theme.rs:105:5:
not yet implemented

---- theme::tests::dark_text_and_muted_are_readable stdout ----

thread 'theme::tests::dark_text_and_muted_are_readable' (20604) panicked at src\theme.rs:105:5:
not yet implemented

---- theme::tests::light_from_value_reads_zero_as_dark stdout ----

thread 'theme::tests::light_from_value_reads_zero_as_dark' (23028) panicked at src\theme.rs:120:5:
not yet implemented

---- theme::tests::light_text_and_muted_are_readable stdout ----

thread 'theme::tests::light_text_and_muted_are_readable' (11072) panicked at src\theme.rs:105:5:
not yet implemented

---- theme::tests::resolve_follows_choice_and_system stdout ----

thread 'theme::tests::resolve_follows_choice_and_system' (18560) panicked at src\theme.rs:110:5:
not yet implemented

---- theme::tests::theme_names_round_trip stdout ----

thread 'theme::tests::theme_names_round_trip' (19872) panicked at src\theme.rs:24:9:
not yet implemented

---- tray::menu::tests::ids_are_unique stdout ----

thread 'tray::menu::tests::ids_are_unique' (5880) panicked at src\tray\menu.rs:720:13:
assertion `left == right` failed
  left: 23
 right: 26

---- tray::menu::tests::settings_submenu_follows_the_settings stdout ----

thread 'tray::menu::tests::settings_submenu_follows_the_settings' (13904) panicked at src\tray\menu.rs:438:9:
assertion `left == right` failed
  left: 7
 right: 8

---- tray::menu::tests::theme_ids_follow_list_order stdout ----

thread 'tray::menu::tests::theme_ids_follow_list_order' (23624) panicked at src\tray\menu.rs:124:37:
not yet implemented

---- tray::menu::tests::theme_radio_marks_only_the_current_choice stdout ----

thread 'tray::menu::tests::theme_radio_marks_only_the_current_choice' (9880) panicked at src\tray\menu.rs:359:14:
menu has the submenu

---- settings::tests::save_then_load_round_trips_in_a_folder stdout ----

thread 'settings::tests::save_then_load_round_trips_in_a_folder' (24284) panicked at src\settings.rs:477:9:
assertion `left == right` failed
  left: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Capella, theme: System }
 right: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Capella, theme: Dark }

---- settings::tests::save_replaces_an_existing_file stdout ----

thread 'settings::tests::save_replaces_an_existing_file' (20588) panicked at src\settings.rs:517:9:
assertion `left == right` failed
  left: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Capella, theme: System }
 right: Settings { start_with_windows: true, high_priority: true, card_duration: Minute, sound: false, corner: TopLeft, tone: Capella, theme: Dark }


failures:
    app::tests::set_theme_changes_and_reports
    settings::tests::render_then_parse_round_trips
    settings::tests::save_replaces_an_existing_file
    settings::tests::save_then_load_round_trips_in_a_folder
    settings::tests::theme_is_parsed_and_rendered
    theme::tests::accent_is_visible_on_both_cards
    theme::tests::contrast_of_black_and_white_is_21
    theme::tests::dark_text_and_muted_are_readable
    theme::tests::light_from_value_reads_zero_as_dark
    theme::tests::light_text_and_muted_are_readable
    theme::tests::resolve_follows_choice_and_system
    theme::tests::theme_names_round_trip
    tray::menu::tests::ids_are_unique
    tray::menu::tests::settings_submenu_follows_the_settings
    tray::menu::tests::theme_ids_follow_list_order
    tray::menu::tests::theme_radio_marks_only_the_current_choice

test result: FAILED. 71 passed; 16 failed; 0 ignored; 0 measured; 104 filtered out; finished in 0.02s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1303-card-polish-themes-and-animation)
warning: unused variable: `rgb`
  --> src\theme.rs:69:18
   |
69 | pub const fn hex(rgb: u32, alpha: f32) -> Colour {
   |                  ^^^ help: if this is intentional, prefix it with an underscore: `_rgb`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `text`
  --> src\theme.rs:28:18
   |
28 |     pub fn parse(text: &str) -> Option<ThemeChoice> {
   |                  ^^^^ help: if this is intentional, prefix it with an underscore: `_text`

warning: unused variable: `foreground`
   --> src\theme.rs:104:17
    |
104 | pub fn contrast(foreground: Colour, background: Colour) -> f32 {
    |                 ^^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_foreground`

warning: unused variable: `background`
   --> src\theme.rs:104:37
    |
104 | pub fn contrast(foreground: Colour, background: Colour) -> f32 {
    |                                     ^^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_background`

warning: unused variable: `choice`
   --> src\theme.rs:109:16
    |
109 | pub fn resolve(choice: ThemeChoice, system_is_light: bool) -> &'static Palette {
    |                ^^^^^^ help: if this is intentional, prefix it with an underscore: `_choice`

warning: unused variable: `system_is_light`
   --> src\theme.rs:109:37
    |
109 | pub fn resolve(choice: ThemeChoice, system_is_light: bool) -> &'static Palette {
    |                                     ^^^^^^^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_system_is_light`

warning: unused variable: `value`
   --> src\theme.rs:119:25
    |
119 | pub fn light_from_value(value: Option<u32>) -> bool {
    |                         ^^^^^ help: if this is intentional, prefix it with an underscore: `_value`

warning: `toastdeck` (lib test) generated 7 warnings (run `cargo fix --lib -p toastdeck --tests` to apply 7 suggestions)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.14s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-7ceace5f34d15eac.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib -- theme:: settings:: tray::menu:: app::

running 87 tests
test app::tests::access_event_is_read ... ok
test app::tests::a_demo_run_does_not_refresh_the_run_value ... ok
test app::tests::card_hit_opens_when_the_app_id_is_safe ... ok
test app::tests::apply_event_access_leaves_the_deck_alone ... ok
test app::tests::apply_event_push_adds_a_card ... ok
test app::tests::expire_cards_with_no_limit_keeps_everything ... ok
test app::tests::card_hit_with_unsafe_app_id_only_dismisses ... ok
test app::tests::apply_event_access_request_answers_the_reply ... ok
test app::tests::apply_action_dismiss_all_keeps_sticky_cards ... ok
test app::tests::card_hit_without_app_id_only_dismisses ... ok
test app::tests::chime_plays_the_saved_tone_only_when_wanted_and_sound_is_on ... ok
test app::tests::choosing_the_saved_corner_ends_the_flag_override ... ok
test app::tests::clear_all_command_dismisses_non_sticky_cards ... ok
test app::tests::clear_all_hit_dismisses_all ... ok
test app::tests::clear_all_command_with_only_sticky_cards_changes_nothing ... ok
test app::tests::close_hit_dismisses_the_card ... ok
test app::tests::demo_toasts_have_distinct_ids ... ok
test app::tests::expire_cards_removes_old_cards ... ok
test app::tests::expire_cards_reports_no_change_when_nothing_expired ... ok
test app::tests::apply_event_remove_removes_it ... ok
test app::tests::hit_out_of_range_is_none ... ok
test app::tests::new_captured_card_wants_a_chime ... ok
test app::tests::menu_state_carries_the_settings ... ok
test app::tests::menu_state_counts_the_cards ... ok
test app::tests::non_settings_commands_change_nothing ... ok
test app::tests::other_choices_keep_the_flag_override_unsaved ... ok
test app::tests::other_events_do_not_chime ... ok
test app::tests::other_events_have_no_access ... ok
test app::tests::repeated_card_does_not_chime ... ok
test app::tests::quit_command_asks_to_quit ... ok
test app::tests::retry_command_asks_for_retry ... ok
test app::tests::safe_app_id_accepts_package_and_path_forms ... ok
test app::tests::safe_app_id_rejects_quotes_dots_and_empty ... ok
test app::tests::set_corner_changes_and_reports ... ok
test app::tests::set_duration_changes_and_reports ... ok
test app::tests::set_duration_to_the_same_value_is_none ... ok
test app::tests::set_same_theme_is_none ... ok
test app::tests::set_same_tone_still_reports ... ok
test app::tests::set_theme_changes_and_reports ... ok
test app::tests::set_tone_changes_and_reports ... ok
test app::tests::silent_push_does_not_chime ... ok
test app::tests::toggle_high_priority_flips_and_reports ... ok
test app::tests::toggle_sound_flips_and_reports ... ok
test app::tests::toggle_start_with_windows_flips_and_reports ... ok
test settings::tests::bad_tone_keeps_the_default ... ok
test settings::tests::defaults_match_the_spec ... ok
test settings::tests::dir_from_uses_appdata_folder ... ok
test settings::tests::dir_from_prefers_the_variable ... ok
test settings::tests::dir_from_with_nothing_is_none ... ok
test settings::tests::duration_limits ... ok
test settings::tests::duration_names_round_trip ... ok
test settings::tests::load_from_missing_file_gives_defaults ... ok
test settings::tests::parse_ignores_unknown_keys_and_bad_values ... ok
test settings::tests::parse_later_duplicate_wins ... ok
test settings::tests::parse_skips_a_byte_order_mark ... ok
test settings::tests::parse_trims_and_skips_comments_and_blank_lines ... ok
test settings::tests::render_then_parse_round_trips ... ok
test settings::tests::theme_is_parsed_and_rendered ... ok
test settings::tests::tone_is_parsed_and_rendered ... ok
test theme::tests::accent_is_visible_on_both_cards ... ok
test theme::tests::contrast_of_black_and_white_is_21 ... ok
test theme::tests::dark_text_and_muted_are_readable ... ok
test theme::tests::light_from_value_reads_zero_as_dark ... ok
test theme::tests::light_text_and_muted_are_readable ... ok
test theme::tests::resolve_follows_choice_and_system ... ok
test theme::tests::theme_names_round_trip ... ok
test tray::menu::tests::clear_all_is_enabled_only_with_cards ... ok
test tray::menu::tests::corner_radio_marks_only_the_current_corner ... ok
test tray::menu::tests::duration_and_corner_ids_follow_list_order ... ok
test tray::menu::tests::duration_radio_marks_only_the_current_choice ... ok
test tray::menu::tests::ids_are_unique ... ok
test tray::menu::tests::ids_round_trip_through_commands ... ok
test tray::menu::tests::quit_is_always_enabled ... ok
test tray::menu::tests::retry_is_enabled_unless_access_is_allowed ... ok
test tray::menu::tests::separator_comes_before_quit ... ok
test tray::menu::tests::setting_ids_round_trip_through_commands ... ok
test tray::menu::tests::settings_submenu_follows_the_settings ... ok
test tray::menu::tests::theme_ids_follow_list_order ... ok
test tray::menu::tests::theme_radio_marks_only_the_current_choice ... ok
test tray::menu::tests::tone_ids_follow_list_order ... ok
test tray::menu::tests::tone_radio_marks_only_the_current_tone ... ok
test tray::menu::tests::tooltip_fits_the_limit ... ok
test tray::menu::tests::tooltip_for_zero_one_and_many ... ok
test tray::menu::tests::unknown_id_is_not_a_command ... ok
test settings::tests::save_then_load_round_trips_in_a_folder ... ok
test settings::tests::save_replaces_an_existing_file ... ok
test settings::tests::load_from_reads_only_the_start_of_a_huge_file ... ok

test result: ok. 87 passed; 0 failed; 0 ignored; 0 measured; 104 filtered out; finished in 0.02s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1303-card-polish-themes-and-animation)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.84s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-7ceace5f34d15eac.exe)
exit 0
```

