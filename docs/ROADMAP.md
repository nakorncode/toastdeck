# Roadmap

Optional notes on what may come next. Status is written by `node .loom/validate.mjs roadmap`.

Highest id used: R12

## Foundation

| ID | Item | Work | Status |
|---|---|---|---|
| R1 | A Rust project that builds with very few dependencies, with CI (format, lint, tests), a license and a README | 20261207-1129-rust-project-skeleton | done |
| R2 | The app has its own logo and icon set, built from the chosen pinned-deck mark (tray and executable sizes) | 20261207-1132-brand-icon-set | done |

## Core

| ID | Item | Work | Status |
|---|---|---|---|
| R3 | Windows toast notifications are captured and queued, so none is lost | 20261207-1139-toast-capture | done |
| R4 | Captured toasts stay on screen as stacked cards until dismissed, in a screen corner the user picks | 20261207-1154-stacked-card-overlay | done |
| R5 | A tray icon with a menu to open settings, clear all cards and quit | 20261207-1221-tray-icon-and-menu | done |
| R6 | Settings for start with Windows (with an optional high priority), how long a card stays (default: until dismissed) and sound on or off | 20261207-1234-settings-in-the-tray-menu | done |
| R7 | A chosen set of free notification sounds ships with the app and plays when a card appears | 20261207-1254-notification-sounds | done |

## Polish

| ID | Item | Work | Status |
|---|---|---|---|
| R8 | Cards look refined: spacing, light and dark themes, subtle animation | 20261207-1303-card-polish-themes-and-animation | done |
| R9 | Find out whether the native Windows toast banner can be hidden safely, and decide whether to offer it as a setting | 20261207-1326-native-banner-investigation | done |
| R10 | A one-click installer and a release workflow that publishes it | 20261207-1330-installer-and-release-workflow | done |
| R11 | The app keeps a small log that cannot grow without limit | 20261207-1340-bounded-log-file | done |
| R12 | Documentation for users and for contributors | 20261207-1347-user-and-contributor-docs | in progress |

## Notes

### R1

Rust first, as light as possible. Every dependency needs a reason; prefer the standard library and Windows bindings over frameworks.

### R2

The owner chose the solid pinned-deck mark. Sources are in `logos/toastdeck/` (`variant-03-pinned-solid.svg`, a flat one-colour file and a dark-surface file), with transparent PNGs at 512, 256, 64 and 32 px in `exports/`. What remains: the `.ico` for the executable and tray, and a reverse image search and a trademark search before the first release.

### R7

The owner will choose the sounds later. Only sounds whose license allows redistribution in this repository may ship, and each needs its credit or license file next to it.

The owner picked the Android Open Source Project notification tones. The 53 original `.ogg` files are in `assets/sounds/aosp/` with `NOTICE.md` and the Apache 2.0 text; they must ship with any copy. What remains: choose which tones the app offers and its default, and convert them to a format the app can play without extra dependencies. Phone-maker sets (Pixel, Samsung, Xiaomi, OnePlus) are proprietary and out. The Material Design sound library licence is unverified.
