---
id: 20261207-1139-toast-capture
status: active
created: 2026-12-07T11:39:00+07:00
kind: feature
---

# Windows toast notifications are captured and queued

## Problem

Windows shows a toast for a few seconds and then it is only in Action Center. toastdeck must see each toast the moment it arrives and hold it, so a later row can keep it on screen. Nothing is captured today.

Size: full spec, four tasks. They are written for a weaker implementer; every public item is named.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | Toasts are read with the Windows `UserNotificationListener` API, polled and woken by its change event | It is the only supported way to read other apps' toasts; polling backs up a missed event | docs/work notes of the owner's earlier project, same API and polling |
| D2 | The `windows` crate (version 0.61) is added with only the features this row needs; it is the one runtime dependency the policy allows | Every WinRT and Win32 call needs it | docs/decisions/20261207-1129-runtime-dependency-policy.md |
| D3 | Threads follow the mailbox model of the decision record: capture posts `Event`s, the UI thread answers `AccessRequest` | The access prompt needs a UI thread | docs/decisions/20261207-1139-app-threading-model.md |
| D4 | The deck keeps at most 50 cards; when more arrive the oldest card that is not sticky is dropped | A persistent deck must not grow without bound while the user is away for days | assistant |
| D5 | A toast that is already in Windows when capture starts is not shown; only later ones are | Showing every old Action Center entry at launch would flood the screen | assistant |
| D6 | A card that Windows later removes from Action Center stays in the deck until the user dismisses it | Persistence is the purpose of the app | the owner's words, 2026-12-06: the cards should stay until the user returns |
| D7 | `Deck::dismiss_all` removes every card except sticky status cards | A "capture is off" notice must survive a clear so the user can still read how to fix it | assistant |
| D8 | A developer flag, `toastdeck --dump-toasts [--out <file>]`, prints captured toasts and access changes to the console or a file | The window does not exist yet, so this is how the row is checked, and it stays useful for bug reports | assistant |
| D9 | Ids of toasts already seen are remembered for the whole run and never forgotten | Forgetting on a transient empty list would show duplicates; an id costs four bytes | assistant |
| D10 | The title is the first text line of the toast and the body is the remaining lines; with no text the app name is the title | Matches what Windows shows | the owner's earlier project, same rule |

Withdrawn: reading the Action Center database file (private format), a hook of the notification service (fragile and unsafe).

## Acceptance

- [x] `cargo test --locked --lib` passes, with unit tests for the deck, mailbox, text rules, tracker and command line parser
- [x] `cargo test --locked --lib capture::listener -- --include-ignored` passes on a real Windows session: it reads the real notification access status and starts and stops the capture thread within 3 seconds
- [x] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [x] `toastdeck --dump-toasts --out <file>` writes an `access <label>` line when started and one `push` line for each new toast; `scripts/e2e-capture.ps1` shows this end to end when notification access is allowed, and says plainly when it is not
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Out of scope

- Any window, tray, sound or settings (later rows)
- Opening the source app when a card is clicked (the overlay row)
- Persisting cards across restarts

## Technical shape

`model` holds the toast, the access state and the event type. `deck` holds the ordered cards with the cap. `bus` is the mailbox with an injected wake-up. `capture::text` turns Windows text lines into a title and body, `capture::tracker` finds ids not seen before, and `capture::listener` wraps the WinRT listener in a thread that posts events. `cli` parses the command line and prints events.

Tasks 02, 03 and 04 each add one `pub mod` line to a file that an earlier task owns. They are blocked by that task, so they never run side by side.

## Risks and unverified facts

- Whether Windows lets this unpackaged program read notifications without a prompt is unverified on this machine; the end-to-end script reports the access state it sees and the report names it.
- A real toast end-to-end run may be impossible here when access is not granted.

## Provenance

- docs/decisions/20261207-1129-runtime-dependency-policy.md
- docs/decisions/20261207-1139-app-threading-model.md
