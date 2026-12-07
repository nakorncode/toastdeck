---
id: 03
status: open
blocked_by: [02]
owns: [src/capture/listener.rs, src/capture/mod.rs, Cargo.toml, Cargo.lock]
verify: cargo test --locked --lib capture::listener -- --include-ignored
test_first: true
---

# A capture thread reads Windows toasts and posts events

## Goal

`capture::listener` wraps the WinRT `UserNotificationListener` in a thread that posts `Event`s to a `Mailbox`, and offers the access calls.

## Acceptance

- [ ] `cargo test --locked --lib capture::listener -- --include-ignored` passes on this machine
- [ ] `cargo tree --locked --depth 1` lists `windows` as the only normal dependency (the build dependency from the icon row stays)
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Read the working reference first: `G:\NakornCode\git\toastdeck-backup\native\src\capture.rs` (an earlier version of this module, outside the repository). Port the WinRT calls from it, but follow this design instead of its global state: the thread keeps its state in local variables and talks only through the `Mailbox`.

`Cargo.toml`: add under `[dependencies]` one entry, `windows = { version = "0.61", features = [...] }`, with only the features the code needs (start from `Foundation`, `Foundation_Collections`, `ApplicationModel`, `UI_Notifications`, `UI_Notifications_Management`, `Win32_System_WinRT`, `Win32_System_Com`; remove any that the build does not need). Add `pub mod listener;` to `src/capture/mod.rs`.

`src/capture/listener.rs` (all `#[cfg(windows)]` is not needed; the crate is Windows only):
- `pub fn access_status() -> Result<CaptureAccess, String>`: initialise WinRT for the calling thread if needed (`RoInitialize` with multithreaded mode, ignore the "already initialised" result), then read `UserNotificationListener::Current()?.GetAccessStatus()` without prompting. Map Allowed to `Allowed`, Denied to `Denied`, anything else to `Unspecified`. Put the mapping in a private `fn map_access(status: UserNotificationListenerAccessStatus) -> CaptureAccess`.
- `pub fn read_or_request_access(force_prompt: bool) -> Result<CaptureAccess, String>`: as `access_status`, but when the status is Unspecified or `force_prompt` is true, call `RequestAccessAsync()` and wait for the result. This is the call the UI thread runs when it answers an `Event::AccessRequest`.
- `pub struct Capture` holding an `Arc<AtomicBool>` stop flag, an `Arc<AtomicBool>` retry flag and the thread handle. `Capture::start(mailbox: Arc<Mailbox<Event>>) -> Capture`, `retry(&self)`, `stop(self)` (set the flag, join the thread); `impl Drop` stops the thread too.
- The thread loop (local state only): ask for access by posting `Event::AccessRequest { force, reply }` and waiting on the reply channel with a 10 s timeout (give up with `CaptureAccess::Unavailable` on timeout or an `Err`); post `Event::Access(..)` whenever the state changes. On `Denied` or `Unspecified` post once a sticky status card `Toast::status("capture-denied", "toastdeck", "Notification access is off. Use the tray menu to retry.", true)` with `sound: false`, and post `Event::Remove("capture-denied".into())` when access becomes `Allowed`. When allowed: get the current listener, seed a `Tracker` with the existing toast ids (they are not shown, decision D5), subscribe to `NotificationChanged` with a handler that wakes the loop through a `std::sync::mpsc::sync_channel(1)` (`try_send`), then each round read the toasts (`GetNotificationsAsync(NotificationKinds::Toast)`), take the ids not seen from the tracker and post `Event::Push { toast, sound: true }` for each new one. A round waits for the wake-up channel, the retry flag or the stop flag, in slices of at most 250 ms, for up to 5 s when the subscription worked and 500 ms when it did not. The thread must see the stop flag within 300 ms.
- Build each toast with `Toast::captured(toast_id(id), title, body)` and the app name and app id from the notification's `AppInfo` when present; the text lines are the non-empty `Text()` of the `ToastGeneric` binding's text elements, passed to `title_and_body`.
- Tests: `map_access_covers_the_known_states` (plain, runs everywhere); `#[ignore = "needs a Windows session"] access_status_reads_without_prompting` asserts `access_status()` is `Ok`; `#[ignore = "needs a Windows session"] capture_starts_and_stops_in_time`: create an `Arc<Mailbox<Event>>`, start a `Capture`, loop for 400 ms draining the mailbox and answering every `AccessRequest` with `Ok(CaptureAccess::Unspecified)`, then call `stop()` and assert it returns within 3 s (time it with `Instant`) and that no panic happened.

Write the tests first (red: the module does not exist), then the code. Do not call `RequestAccessAsync` in tests (it can show a prompt).

## Evidence

