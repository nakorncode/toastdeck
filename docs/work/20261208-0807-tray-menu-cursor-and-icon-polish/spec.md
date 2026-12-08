---
id: 20261208-0807-tray-menu-cursor-and-icon-polish
status: active
created: 2026-12-08T08:07:57+07:00
kind: feature
---

# A larger tray icon, a clearer menu, all Android tones and normal cursors

## Problem

On first use the tray icon looks small because the icon art keeps the wide margin of the logo
artboard. Pointing at a card shows the busy cursor. `High priority` can be chosen although it belongs
to starting with Windows. Only eight tones are offered. There is no way to see whether a notification
reaches a card, and no place that shows the version.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The icon is rendered from a tight crop of the mark, and gains 20 and 40 pixel images; the logo files keep their margin | A tray icon has no room for a margin; 20 and 40 are the small-icon sizes at 125 and 250 percent scaling | the user's words 2026-12-08; sizes assistant |
| D2 | `Start with Windows` and `High priority` form their own section at the top of `Settings` | The two belong together | the user's words 2026-12-08 |
| D3 | While `Start with Windows` is off, `High priority` is greyed, unchecked and not in effect; the saved choice returns when starting with Windows is turned on again | A greyed item that still raised the priority would mislead; keeping the choice costs nothing | the user's words 2026-12-08; behaviour assistant |
| D4 | All 53 Android notification tones are built in, the eight earlier ones among them, as 16-bit mono WAV at 44.1 kHz | Same format as before, so nothing new can fail to play; the program grows by about 6 MB | the user's words 2026-12-08; format assistant |
| D5 | The tones are listed alphabetically in three columns of one menu | Every tone stays one click away; one column would not fit the screen | assistant |
| D6 | Choosing a tone plays it once, as it already did | Measured on 2026-12-08: choosing a tone produces sound from the program | the user's words 2026-12-08 |
| D7 | The cards show the arrow cursor, and the hand cursor over a close button and over `Clear all` | The buttons are what a pointer user expects to be marked | the user's words 2026-12-08 |
| D8 | `Send test notification` in the top menu sends a real Windows notification from the tray icon, without the Windows sound | It travels the same way as any notification, needs no registration, and leaves the chosen tone audible | the user's words 2026-12-08; method assistant |
| D9 | An `About` submenu shows the name and version, the origin of the sounds and the licence | A menu needs no window | the user's words 2026-12-08; content assistant |

Withdrawn: compressed tones (a codec that could fail); a notification sent through a registered
application id (writes to the registry); an About window.

## Acceptance

- [ ] The art of every icon image spans at least 90 percent of the canvas width.
- [ ] `Settings` starts with `Start with Windows`, `High priority`, then a separator; with the first off
  the second is greyed and unchecked.
- [ ] The process priority is raised only while both settings are on.
- [ ] `Sound tone` lists 53 tones in three columns, and every tone passes the WAV test in `cargo test`.
- [ ] A test notification from the menu is read by the notification listener.
- [ ] The top menu holds `Send test notification` and `About`, and `About` shows the crate version.
- [ ] The overlay window shows the arrow, and the hand over the close button and `Clear all`.
- [ ] `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings` and
  `cargo test --locked` pass.

## Out of scope

- A new logo design, a settings window, a menu that stays open while tones are tried.

## Technical shape

The tray menu model stays free of Windows calls and gains greyed check items, column breaks and
information lines. The overlay chooses its cursor from what it last drew as hovered. Size: not small;
sized for a weak implementer.

## Risks and unverified facts

- The end-to-end scripts for the tray and the settings refuse to run while the owner's toastdeck is
  running; a check aimed at one process stands in for them.
- The cursor and the icon are not judged by eye on the owner's screen until a new installer is tried.

## Provenance

- `docs/decisions/20261207-1129-runtime-dependency-policy.md`.
