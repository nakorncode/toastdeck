---
work_item: 20261208-0807-tray-menu-cursor-and-icon-polish
created: 2026-12-08T08:17:43+07:00
---

# Report: a larger tray icon, a clearer menu, all Android tones and normal cursors

## Result

The tray icon now fills its slot. `Settings` keeps starting with Windows and high priority in their own
section, and high priority can be chosen only while starting with Windows is on. All 53 Android tones
are offered, the cards show the arrow and their buttons the hand, and the menu can send a test
notification and show the version. Five pairs of Android tones are the same sound under two names, so
there are 48 different sounds.

## Try it

1. Run `target\installer\toastdeck-setup-0.1.0.exe`; it closes the running toastdeck and installs
   over it. The tray icon looks as large as its neighbours.
2. Open the tray menu and choose `Send test notification`: a card appears within about two seconds
   and your chosen tone plays.
3. Move the pointer over the card, its close button and `Clear all`: arrow, hand, hand.
4. Open `Settings`: `High priority` is greyed until `Start with Windows` is on.
5. Open `Settings`, `Sound tone` and choose a tone: it plays once.
6. Open `About`: it shows toastdeck 0.1.0.

## Checked

- The art of every icon image spans at least 90 percent of the canvas width: ran, 95 to 100 percent.
- `Settings` order, and `High priority` greyed and unchecked while start is off: ran, menu unit tests.
- The priority is raised only while both settings are on: ran, unit test and a desktop run with start off.
- `Sound tone` lists 53 tones in three columns, all passing the WAV test: ran, `cargo test`; how the
  columns look is for a person.
- A test notification is read by the notification listener: ran, on the desktop.
- The top menu holds `Send test notification` and `About` with the version: ran, unit tests.
- Arrow on the cards, hand over close and `Clear all`: ran, unit and desktop tests; the look on screen
  is for a person.
- fmt, clippy and tests pass: ran.

## Unsure choices

None.

## Undo

Revert the commits of this work item, from `14a3116` to the closing commit, newest first.

## Needs you

- Install the new setup file and look at the icon, the cursors and the tone columns.
- The tray, overlay and settings end-to-end scripts were not run because your toastdeck was running.
- If a card arrives or expires under a still pointer, the cursor updates at the next mouse movement.

## Lessons

The icon kept the logo's margin because nothing measured it; the `logo-design` skill now has an
`--icon` render that fails below 90 percent. A task that changes a committed artifact should own the
artifact's test too.
