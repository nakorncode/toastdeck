---
id: 20261207-1340-bounded-log-file
status: active
created: 2026-12-07T13:40:33+07:00
kind: feature
---

# A small log file that cannot grow without limit

## Problem

toastdeck is a windowed program, so the errors it writes to standard error are seen by nobody. When
it does not start with Windows, loses notification access or crashes, the user has nothing to look at
or to attach to a report.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The log is `toastdeck.log` in the settings folder (`%APPDATA%\toastdeck`, or `TOASTDECK_SETTINGS_DIR`) | One folder to find; scripts already redirect it, so tests never touch the user's folder | assistant |
| D2 | The file stays at or under 64 KiB; before a line would pass that, the file becomes `toastdeck.log.1`, replacing the older one | A hard bound of 128 KiB with some history kept | assistant |
| D3 | When the rename fails, the current file is emptied instead | The bound holds even when something holds the old file | assistant |
| D4 | One line per event: local date and time, then the message; control characters become spaces; a line is at most 512 bytes | Readable in any editor, and one message cannot fill the file | assistant |
| D5 | Logged: start, stop, notification access changes, a new access error, the errors already reported on standard error, and where a panic happened | What a bug report needs | assistant |
| D6 | Notification content is never logged: no app names, titles or bodies; a panic records its source location only | Notifications are private, and a panic message can quote text | assistant |
| D7 | A failure to write the log is ignored, and there is no logging dependency | The log must never stop the app; see the runtime dependency decision | `docs/decisions/20261207-1129-runtime-dependency-policy.md` |

Withdrawn: the Windows event log; log levels; a menu entry that opens the log.

## Acceptance

- [x] `cargo test --locked --lib logfile` proves the line format, the rotation at the limit, the bound
  after many lines and the fallback when the rename fails.
- [x] `scripts/e2e-tray.ps1` finds a start line and a stop line in the log of its temporary folder.
- [x] The README says where the log is, what it holds and how large it can get.

## Out of scope

- Showing or sending the log from the app.
- Logging in the `--dump-toasts` developer mode.

## Technical shape

A new module with two pure parts, formatting a line and appending to a folder with a size limit, and
two thin parts that read the clock and hook panics. The application calls it where it now writes to
standard error.

## Risks and unverified facts

- A panic is not forced in any check; the hook is read in review only.

## Provenance

- `docs/decisions/20261207-1129-runtime-dependency-policy.md`.
