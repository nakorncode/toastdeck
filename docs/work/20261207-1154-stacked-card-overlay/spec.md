---
id: 20261207-1154-stacked-card-overlay
status: active
created: 2026-12-07T11:54:47+07:00
kind: feature
---

# Captured toasts stay on screen as stacked cards in a corner the user picks

## Problem

Windows shows a toast for a few seconds and then hides it. toastdeck now captures each toast (work item 20261207-1139-toast-capture) but has no window, so nothing stays on screen. This work adds the overlay: one transparent, always-on-top window in a screen corner that shows every captured toast as a card until the user dismisses it. The user picks the corner; the settings window comes later (R6), so for now the corner is a command line option.

Size: full spec, four tasks. They are written for a weaker implementer; every public item is named.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | One layered window (`WS_EX_LAYERED`, topmost, tool window, no activation) drawn with Direct2D and DirectWrite through a GDI device-context render target and `UpdateLayeredWindow` | Per-pixel alpha gives rounded cards with soft edges, fully transparent pixels let clicks pass through to the apps below, and it adds no dependency beyond `windows` | the owner's earlier project did the same and worked |
| D2 | Layout (corner, stacking, hit testing, overflow) is pure code in `overlay::layout`, tested without a window; the window code only measures text and draws | The part most likely to be wrong is arithmetic, and it is cheap to test | assistant |
| D3 | Corner choices are the four screen corners; default bottom-right; set with `--corner <top-left\|top-right\|bottom-left\|bottom-right>` until settings exist | The owner asked for "a screen corner the user picks"; the settings row will persist it | the owner's roadmap row R4, 2026-12-07 |
| D4 | The newest card sits next to the screen edge of the chosen corner (bottom corners: at the bottom; top corners: at the top); older cards stack away from it; when the cards do not fit the work area, the oldest are left out of the picture but stay in the deck and show again when room appears | A new card appears where the eye already is, and nothing is lost | assistant |
| D5 | A header row at the top of the window shows `<N> notifications` on the left and a `Clear all` button on the right; it is shown only when the deck is not empty | One reachable way to dismiss everything whatever the corner | the earlier project had the same button |
| D6 | A card shows the sender name as a small muted line, the title in bold on one line, and the body on at most two lines, trimmed with an ellipsis; each card has a close button | Compact cards that still say who sent them | assistant |
| D7 | Clicking the close button dismisses the card; clicking elsewhere on a card dismisses it and then tries to open the sending app from its application id | The owner wants to act on a notification and move on, as with a native toast | proposed: a toss-up between "click only dismisses" and "click opens the app"; the earlier project opened the app |
| D8 | Cards are 380 DIPs wide, laid out in DIPs and scaled to the monitor DPI; the primary monitor work area is used | Per-monitor DPI is already set in the manifest; multi-monitor choice can wait for settings | assistant |
| D9 | The window is hidden while the deck is empty and shown without taking focus when a card exists | An invisible always-on-top window must not eat the screen | assistant |
| D10 | A developer flag `--demo` pushes three sample cards at start so the overlay can be seen and tested without real notifications | The e2e script and bug reports need a card on screen on demand | assistant |
| D11 | Text is drawn with the rectangle form of Direct2D `DrawText`, because the layout form needs the `windows-numerics` crate, which is not added (the `windows` crate 0.61 has no `Vector2` of its own) | The dependency policy allows the `windows` crate only | docs/decisions/20261207-1129-runtime-dependency-policy.md |
| D12 | The UI thread owns the window and the deck; the handler of window messages is installed as a thread-local callback, and the capture thread wakes the UI thread with `PostMessageW` through the mailbox waker | The threading decision record; the only global is what Windows forces | docs/decisions/20261207-1139-app-threading-model.md |

Withdrawn: one window per card (flicker, many handles); layout through XAML or a framework (heavy); the sound and tray (later rows).

## Acceptance

- [x] `cargo test --locked --lib` passes, with unit tests for the corner parser, stacking, overflow, window origin, hit testing and the click-to-action mapping
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass
- [x] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [x] `scripts/e2e-overlay.ps1` starts `toastdeck --demo --corner <corner>`, finds the overlay window, checks that it is visible and sits in the chosen corner of the work area, saves a screenshot of the screen, stops the process, and prints `PASS` (exit 0) or `FAIL <reason>` (exit 1); the screenshot path is printed
- [x] The lead looks at the screenshot of each corner at least once and records what it shows in the task notes
- [x] No console window opens when the app is started from Explorer, and the process exits cleanly when the window is closed by the script

## Out of scope

- Tray icon, settings window, persisted corner (R5, R6)
- Sound (R7)
- Themes, animation, app icons on cards, multi-monitor choice (R8)
- Hiding the native Windows banner (R9)

## Technical shape

`overlay::layout` holds `Corner`, `Rect`, `CardSize`, `Layout`, `Hit`, the constants, and the pure functions `stack`, `window_origin` and `hit_test`. `overlay::window` holds `Overlay` (the window, the Direct2D resources, drawing and text measurement), `UiMessage`, `WakeHandle` and the message loop. `app` holds the application state (deck, overlay, hover), the pure `action_for_hit` mapping and `run(corner, demo)`, which starts capture, installs the waker and runs the loop. `cli` gains `--corner` and `--demo`.

The tasks run one after another: 01 layout, 02 window, 03 app wiring, 04 command line and the screenshot script.

## Risks and unverified facts

- A layered window may be missed by a plain screen copy; the e2e script uses GDI `BitBlt` with `CAPTUREBLT`, and the position check reads the window rectangle, because a pixel diff is useless on a changing screen.
- The Direct2D device-context target with premultiplied alpha is known to work from the earlier project; the first run on this machine settles it.
- Opening the sending app from an application id uses the shell `shell:AppsFolder` path; it may do nothing for classic desktop apps. Failure is silent and the card is still dismissed.

## Provenance

- docs/decisions/20261207-1129-runtime-dependency-policy.md
- docs/decisions/20261207-1139-app-threading-model.md
