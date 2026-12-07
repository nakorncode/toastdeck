---
id: 20261207-1254-notification-sounds
status: active
created: 2026-12-07T12:54:00+07:00
kind: feature
---

# A set of free notification sounds ships with the app and plays when a card appears

## Problem

A new card appears silently, so the user who looks away does not notice it. The owner picked the Android Open Source Project notification tones, which are in the repository as OGG files that Windows cannot play with its simple sound API. This work ships a playable set inside the app, lets the user pick a tone in the tray menu, and plays it when a new card appears and sound is on.

Size: full spec, two tasks. They are written for a weaker implementer; every public item is named.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The app offers eight tones: Acrux, Adara, Altair, Alya, Antares, Argon, Capella and Vega, with Argon as the default | They are AOSP tones already converted to WAV and proven in the earlier project; a short list fits a menu | proposed: the owner said they will choose the sounds later; this is the earlier project's set and default |
| D2 | The tones are 16-bit mono PCM WAV files in `assets/sounds/wav/`, compiled into the executable with `include_bytes!` and played from memory with `PlaySoundW` | One self-contained file, no codec, no dependency, no file lookup at run time; about one megabyte | the dependency policy; assistant |
| D3 | The WAV copies sit next to a `NOTICE.md` that records the conversion and keeps the Apache 2.0 attribution; the licence text stays in `assets/sounds/aosp/` | Apache 2.0 asks that changes are stated and the licence travels with copies | docs/work 20261207-1132 and the R7 roadmap note |
| D4 | A sound plays when a card with `sound: true` is added that was not already in the deck, and the sound setting is on; several cards that arrive together make one sound | Replaced or repeated cards and a burst must not machine-gun the speaker | assistant |
| D5 | Playing is asynchronous and never blocks or fails the app; a machine with no audio device is silent | Sound is a convenience | assistant |
| D6 | The tone is chosen under `Settings`, `Sound tone` (ids 1300 to 1307 in the order of D1); choosing a tone saves it and plays it once as a preview, even when sound is off | The user must hear a tone to choose it | assistant |
| D7 | The status card of the app, the demo cards and the cards already in Windows at start make no sound | Nothing new happened to the user | assistant |

Withdrawn: playing OGG through Media Foundation (a codec may be missing); installing ffmpeg to convert more tones (software outside the repository); shipping the files next to the executable.

## Acceptance

- [ ] `cargo test --locked --lib` passes, with tests that every tone is a PCM WAV, the setting round trips, the menu lists the tones and the chime rule follows D4
- [ ] `cargo test --locked --lib sound:: -- --include-ignored` plays a tone through the real audio API on this machine without error
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass
- [ ] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [ ] `scripts/e2e-settings.ps1` still passes, and shows a chosen tone saved in the settings file
- [ ] `README.md` credits the sounds and their licence

## Out of scope

- Custom sound files, per-app sounds, volume control
- The other 45 AOSP tones (they stay in the repository for a later choice)
- Packaging the licence files into an installer (R10)

## Technical shape

`sound` holds the `Tone` list, its embedded bytes and `play`. `settings` gains the `tone` key. `tray::menu` gains the `Sound tone` submenu and `SetTone`. `app` decides with a pure rule whether a chime is wanted and plays it.

Tasks run one after another: 01 the sound module and files, 02 the setting, the menu and the chime.

## Risks and unverified facts

- Nobody has listened to the tones in this run; the owner must confirm that the default is pleasant.
- `PlaySoundW` returns success even when the output device is muted.

## Provenance

- docs/decisions/20261207-1129-runtime-dependency-policy.md
