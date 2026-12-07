---
id: 02
status: open
blocked_by: [01]
owns: [src/settings.rs, src/tray/menu.rs, src/app.rs, scripts/e2e-settings.ps1, README.md]
verify: cargo test --locked --lib -- settings:: tray::menu:: app::
test_first: true
---

# The tone setting, its menu and the chime

## Goal

The user picks a tone in the tray menu, it is saved, and a new card plays it when sound is on.

## Acceptance

- [ ] `cargo test --locked --lib -- settings:: tray::menu:: app::` passes with every test named below and the existing ones
- [ ] `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo test --locked` pass
- [ ] `scripts/e2e-settings.ps1` passes, now also sending a tone id and requiring `tone=capella` in the settings file; its output is copied into the task notes
- [ ] The README says which tones ship, how to pick one, and credits the Android Open Source Project under Apache 2.0

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. Read `src/sound.rs`, `src/settings.rs`, `src/tray/menu.rs`, `src/app.rs`, `scripts/e2e-settings.ps1`. Never write the real `Run` key or `%APPDATA%`: every run of the app sets `TOASTDECK_SETTINGS_DIR` to a temporary folder first, and never send menu id 1004.

`src/settings.rs`: `Settings` gains `pub tone: crate::sound::Tone` (default `Argon`); `parse` and `render` handle the key `tone` with `Tone::name`; a bad value keeps the default. Update `defaults_match_the_spec` and the round-trip test; add `tone_is_parsed_and_rendered`, `bad_tone_keeps_the_default`.

`src/tray/menu.rs`: `TrayCommand` gains `SetTone(Tone)`; `pub const ID_TONE_BASE: u32 = 1300;` (id = base + index in `Tone::ALL`); `command_for_id` and `id_for_command` cover it; in the `Settings` submenu add `Submenu "Sound tone"` with one `Radio` per tone (labels `Tone::label`, current one selected), placed after `Play sound` and before the separator. Add tests `tone_radio_marks_only_the_current_tone`, `tone_ids_follow_list_order`; keep `ids_are_unique` covering the new ids.

`src/app.rs`: `Change` gains `Tone(Tone)`; `apply_setting` handles `SetTone` (`Change::None` is not returned for the same tone: choosing the current tone previews it again, so always return `Change::Tone` and save). The side effect of `Change::Tone(t)` is `sound::play(t)`. Add `pub fn chime_wanted(deck: &Deck, event: &Event) -> bool`: true only for `Event::Push { toast, sound: true }` whose `toast.id` is not already in the deck; call it before the event is applied. In the `Wake` handler, when any drained event wanted a chime and `settings.sound` is true, call `sound::play(settings.tone)` once, after the render. The demo cards and status cards never chime (the status card is pushed with `sound: false`, and the demo cards are added directly to the deck). Tests: `new_captured_card_wants_a_chime`, `repeated_card_does_not_chime`, `silent_push_does_not_chime`, `other_events_do_not_chime`, `set_tone_changes_and_reports`, `set_same_tone_still_reports`.

`scripts/e2e-settings.ps1`: in run 1 also send `WM_COMMAND` with `1306` (Capella, the seventh tone) before reading the file, and require `tone=capella`. The script already uses a temporary settings folder.

`README.md`: add a short `## Sounds` section (the eight tones, default Argon, `Settings` then `Sound tone`, `Play sound` turns it off; credit: notification tones from the Android Open Source Project, Apache License 2.0, see `assets/sounds/wav/NOTICE.md`) and remove the sentence that says the sound arrives later.

## Evidence

