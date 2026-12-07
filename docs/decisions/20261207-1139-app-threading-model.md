---
id: 20261207-1139-app-threading-model
status: in-force
superseded_by: none
created: 2026-12-07T11:39:00+07:00
work_item: 20261207-1139-toast-capture
---

# The UI thread owns all state and background threads talk to it through a mailbox

## Decision

One thread, the UI thread, owns the window, the deck of cards and the settings. Background threads (capture, and any later worker) never touch that state. They post `Event` values to a `Mailbox` and the mailbox wakes the UI thread, which drains it and applies the events. The wake-up is a function installed on the mailbox, so the mailbox itself has no Windows code and can be tested. Notification access is read and requested on the UI thread: a background thread asks for it with an `Event::AccessRequest` that carries a reply channel.

## Why

Win32 windows belong to the thread that made them, and the Windows access prompt needs a UI thread. A single owner removes locks and global statics for state, and a mailbox with an injected wake-up keeps the logic unit-testable without a window.

## Consequences

- New background work posts events; it does not share mutable state.
- The only global the app may hold is what Windows forces, such as a window handle for the wake-up.
- Code that needs the UI thread is written as an event the UI thread answers.
