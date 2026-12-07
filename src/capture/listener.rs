//! Reads Windows toast notifications through `UserNotificationListener`.
//!
//! The capture thread keeps its state in local variables and talks to the rest
//! of the app only through the `Mailbox`.

use std::cell::Cell;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::Foundation::TypedEventHandler;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
use windows::UI::Notifications::Management::{
    UserNotificationListener, UserNotificationListenerAccessStatus,
};
use windows::UI::Notifications::{
    KnownNotificationBindings, NotificationKinds, UserNotification,
    UserNotificationChangedEventArgs, UserNotificationChangedKind,
};

use super::text::{title_and_body, toast_id};
use super::tracker::Tracker;
use crate::bus::Mailbox;
use crate::model::{CaptureAccess, Event, Toast};

const DENIED_ID: &str = "capture-denied";
const DENIED_TEXT: &str = "Notification access is off. Use the tray menu to retry.";
const ACCESS_TIMEOUT: Duration = Duration::from_secs(10);
const SUBSCRIBED_ROUND: Duration = Duration::from_secs(5);
/// Used when Windows does not send change events, which is the case for an unpackaged
/// program. Listing the notifications costs processor time, so this trades a little
/// delay for an app that stays light.
const POLLING_ROUND: Duration = Duration::from_millis(1500);
/// How long to wait before asking again while access is denied or unspecified,
/// so a dismissed prompt does not come back on every polling round. A tray "retry"
/// skips the wait.
const RECHECK_ROUND: Duration = Duration::from_secs(30);
const WAIT_SLICE: Duration = Duration::from_millis(250);

thread_local! {
    static WINRT_READY: Cell<bool> = const { Cell::new(false) };
}

/// Owns the capture thread. Dropping it stops the thread.
pub struct Capture {
    stop: Arc<AtomicBool>,
    retry: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Capture {
    /// Starts the capture thread, which posts its events to `mailbox`.
    pub fn start(mailbox: Arc<Mailbox<Event>>) -> Capture {
        let stop = Arc::new(AtomicBool::new(false));
        let retry = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let thread_retry = Arc::clone(&retry);
        let handle = std::thread::spawn(move || run(&mailbox, &thread_stop, &thread_retry));
        Capture {
            stop,
            retry,
            handle: Some(handle),
        }
    }

    /// Asks the thread to request access again on its next round.
    pub fn retry(&self) {
        self.retry.store(true, Ordering::SeqCst);
    }

    /// Sets the stop flag and waits for the thread to finish.
    ///
    /// Panics when the capture thread panicked.
    pub fn stop(mut self) {
        self.finish().expect("capture thread panicked");
    }

    fn finish(&mut self) -> std::thread::Result<()> {
        self.stop.store(true, Ordering::SeqCst);
        match self.handle.take() {
            Some(handle) => handle.join(),
            None => Ok(()),
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

/// Reads the notification access state without prompting.
pub fn access_status() -> Result<CaptureAccess, String> {
    init_winrt();
    let status = current_listener()?
        .GetAccessStatus()
        .map_err(|error| format!("Could not read notification access: {error}"))?;
    Ok(map_access(status))
}

/// Reads the access state, and requests access when it is unspecified or
/// `force_prompt` is true. Runs on the UI thread for `Event::AccessRequest`.
pub fn read_or_request_access(force_prompt: bool) -> Result<CaptureAccess, String> {
    init_winrt();
    let listener = current_listener()?;
    let mut status = listener
        .GetAccessStatus()
        .map_err(|error| format!("Could not read notification access: {error}"))?;

    if status == UserNotificationListenerAccessStatus::Unspecified || force_prompt {
        status = listener
            .RequestAccessAsync()
            .and_then(|operation| operation.get())
            .map_err(|error| format!("Notification access request failed: {error}"))?;
    }

    Ok(map_access(status))
}

/// Initialises WinRT once per thread. "Already initialised" is not an error.
fn init_winrt() {
    WINRT_READY.with(|ready| {
        if !ready.get() {
            let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
            ready.set(true);
        }
    });
}

fn current_listener() -> Result<UserNotificationListener, String> {
    UserNotificationListener::Current()
        .map_err(|error| format!("UserNotificationListener is unavailable: {error}"))
}

fn map_access(status: UserNotificationListenerAccessStatus) -> CaptureAccess {
    if status == UserNotificationListenerAccessStatus::Allowed {
        CaptureAccess::Allowed
    } else if status == UserNotificationListenerAccessStatus::Denied {
        CaptureAccess::Denied
    } else {
        CaptureAccess::Unspecified
    }
}

/// The capture thread body. Its state lives in the locals below.
fn run(mailbox: &Mailbox<Event>, stop: &AtomicBool, retry: &AtomicBool) {
    // Kept alive for the whole run, so `wake_rx` never reports a disconnect.
    let (wake_tx, wake_rx) = mpsc::sync_channel::<()>(1);
    let mut shown: Option<CaptureAccess> = None;
    let mut announced = false;
    // Lives for the whole run (D9). `None` until a first listing seeds it (D5).
    let mut tracker: Option<Tracker> = None;

    while !stop.load(Ordering::SeqCst) {
        let force = retry.swap(false, Ordering::SeqCst);
        let Some(mut access) = request_access(mailbox, stop, force) else {
            return;
        };

        let mut listener = None;
        if access == CaptureAccess::Allowed {
            listener = current_listener().ok();
            if listener.is_none() {
                access = CaptureAccess::Unavailable;
            }
        }

        if shown != Some(access) {
            shown = Some(access);
            mailbox.post(Event::Access(access));
            if access == CaptureAccess::Allowed {
                announced = false;
                mailbox.post(Event::Remove(DENIED_ID.to_string()));
            }
        }

        if matches!(access, CaptureAccess::Denied | CaptureAccess::Unspecified) && !announced {
            announced = true;
            mailbox.post(Event::Push {
                toast: Toast::status(DENIED_ID, "toastdeck", DENIED_TEXT, true),
                sound: false,
            });
        }

        match listener {
            Some(listener) => capture_session(
                mailbox,
                &listener,
                &mut tracker,
                &wake_tx,
                &wake_rx,
                stop,
                retry,
            ),
            None => {
                let round = match access {
                    CaptureAccess::Denied | CaptureAccess::Unspecified => RECHECK_ROUND,
                    _ => POLLING_ROUND,
                };
                wait_for(&wake_rx, stop, retry, round);
            }
        }
    }
}

/// Posts `Event::AccessRequest` and waits for the answer. Returns `None` when
/// the stop flag is set first, and `Unavailable` on error or timeout.
fn request_access(
    mailbox: &Mailbox<Event>,
    stop: &AtomicBool,
    force: bool,
) -> Option<CaptureAccess> {
    let (reply, answer) = mpsc::channel();
    mailbox.post(Event::AccessRequest { force, reply });

    let deadline = Instant::now() + ACCESS_TIMEOUT;
    loop {
        if stop.load(Ordering::SeqCst) {
            return None;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        match answer.recv_timeout(remaining.min(WAIT_SLICE)) {
            Ok(Ok(access)) => return Some(access),
            Ok(Err(_)) | Err(RecvTimeoutError::Disconnected) => {
                return Some(CaptureAccess::Unavailable)
            }
            Err(RecvTimeoutError::Timeout) => {
                if Instant::now() >= deadline {
                    return Some(CaptureAccess::Unavailable);
                }
            }
        }
    }
}

/// Captures new toasts while access is allowed. Returns when the stop or
/// retry flag is set.
fn capture_session(
    mailbox: &Mailbox<Event>,
    listener: &UserNotificationListener,
    tracker: &mut Option<Tracker>,
    wake_tx: &SyncSender<()>,
    wake_rx: &Receiver<()>,
    stop: &AtomicBool,
    retry: &AtomicBool,
) {
    let token = subscribe_changes(listener, wake_tx.clone()).ok();
    let round = if token.is_some() {
        SUBSCRIBED_ROUND
    } else {
        POLLING_ROUND
    };

    while !(stop.load(Ordering::SeqCst) || retry.load(Ordering::SeqCst)) {
        if let Some(toasts) = current_toasts(listener) {
            match tracker {
                Some(tracker) => capture_new(mailbox, tracker, &toasts),
                None => {
                    // The first successful listing is the toasts already in
                    // Windows; they are remembered but not shown.
                    let ids: Vec<u32> = toasts.iter().map(|(id, _)| *id).collect();
                    let mut seeded = Tracker::new();
                    seeded.seed(&ids);
                    *tracker = Some(seeded);
                }
            }
        }
        wait_for(wake_rx, stop, retry, round);
    }

    if let Some(token) = token {
        let _ = listener.RemoveNotificationChanged(token);
    }
}

/// Waits for a wake-up, the stop flag or the retry flag, for at most `interval`.
fn wait_for(wake_rx: &Receiver<()>, stop: &AtomicBool, retry: &AtomicBool, interval: Duration) {
    let deadline = Instant::now() + interval;
    while !(stop.load(Ordering::SeqCst) || retry.load(Ordering::SeqCst)) {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return;
        }
        match wake_rx.recv_timeout(remaining.min(WAIT_SLICE)) {
            Ok(()) | Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

fn subscribe_changes(
    listener: &UserNotificationListener,
    wake_tx: SyncSender<()>,
) -> windows::core::Result<i64> {
    let handler =
        TypedEventHandler::<UserNotificationListener, UserNotificationChangedEventArgs>::new(
            move |_sender, args| {
                if let Ok(args) = args.ok() {
                    if args.ChangeKind() == Ok(UserNotificationChangedKind::Added) {
                        let _ = wake_tx.try_send(());
                    }
                }
                Ok(())
            },
        );
    listener.NotificationChanged(&handler)
}

/// Posts a toast for each notification whose id the tracker has not seen.
fn capture_new(
    mailbox: &Mailbox<Event>,
    tracker: &mut Tracker,
    toasts: &[(u32, UserNotification)],
) {
    let ids: Vec<u32> = toasts.iter().map(|(id, _)| *id).collect();
    let fresh: HashSet<u32> = tracker.fresh(&ids).into_iter().collect();

    for (id, notification) in toasts.iter().filter(|(id, _)| fresh.contains(id)) {
        if let Some(toast) = build_toast(*id, notification) {
            mailbox.post(Event::Push { toast, sound: true });
        }
    }
}

/// Lists the toast notifications, or `None` when Windows cannot list them.
fn current_toasts(listener: &UserNotificationListener) -> Option<Vec<(u32, UserNotification)>> {
    let notifications = listener
        .GetNotificationsAsync(NotificationKinds::Toast)
        .and_then(|operation| operation.get())
        .ok()?;
    let size = notifications.Size().ok()?;

    let mut items = Vec::new();
    for index in 0..size {
        let Ok(notification) = notifications.GetAt(index) else {
            continue;
        };
        let Ok(id) = notification.Id() else {
            continue;
        };
        items.push((id, notification));
    }
    Some(items)
}

/// Builds the card for one notification, or `None` when its text is unreadable.
fn build_toast(id: u32, notification: &UserNotification) -> Option<Toast> {
    let texts = toast_texts(notification)?;
    let (app_name, app_id) = source_of(notification);
    let (title, body) = title_and_body(&texts, app_name.as_deref(), id);

    let mut toast = Toast::captured(toast_id(id), title, body);
    toast.app_name = app_name;
    toast.app_id = app_id;
    Some(toast)
}

/// The non-empty text lines of the `ToastGeneric` binding.
fn toast_texts(notification: &UserNotification) -> Option<Vec<String>> {
    let payload = notification.Notification().ok()?;
    let visual = payload.Visual().ok()?;
    let template = KnownNotificationBindings::ToastGeneric().ok()?;
    let binding = visual.GetBinding(&template).ok()?;
    let elements = binding.GetTextElements().ok()?;
    let size = elements.Size().ok()?;

    let mut texts = Vec::new();
    for index in 0..size {
        let Ok(element) = elements.GetAt(index) else {
            continue;
        };
        let Ok(text) = element.Text() else {
            continue;
        };
        let text = text.to_string_lossy();
        if !text.trim().is_empty() {
            texts.push(text);
        }
    }
    Some(texts)
}

/// The display name and application id of the sending app, when present.
fn source_of(notification: &UserNotification) -> (Option<String>, Option<String>) {
    let Ok(app_info) = notification.AppInfo() else {
        return (None, None);
    };
    let name = app_info
        .DisplayInfo()
        .and_then(|info| info.DisplayName())
        .ok()
        .map(|name| name.to_string_lossy())
        .filter(|name| !name.trim().is_empty());
    let app_id = app_info
        .AppUserModelId()
        .ok()
        .map(|id| id.to_string_lossy())
        .filter(|id| !id.trim().is_empty());
    (name, app_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::UI::Notifications::Management::UserNotificationListenerAccessStatus;

    #[test]
    fn map_access_covers_the_known_states() {
        assert_eq!(
            map_access(UserNotificationListenerAccessStatus::Allowed),
            CaptureAccess::Allowed
        );
        assert_eq!(
            map_access(UserNotificationListenerAccessStatus::Denied),
            CaptureAccess::Denied
        );
        assert_eq!(
            map_access(UserNotificationListenerAccessStatus::Unspecified),
            CaptureAccess::Unspecified
        );
    }

    #[test]
    #[ignore = "needs a Windows session"]
    fn access_status_reads_without_prompting() {
        assert!(access_status().is_ok());
    }

    #[test]
    #[ignore = "needs a Windows session"]
    fn capture_starts_and_stops_in_time() {
        let mailbox: Arc<Mailbox<Event>> = Arc::new(Mailbox::new());
        let capture = Capture::start(Arc::clone(&mailbox));

        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(400) {
            for event in mailbox.drain() {
                if let Event::AccessRequest { reply, .. } = event {
                    let _ = reply.send(Ok(CaptureAccess::Unspecified));
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }

        let stopping = Instant::now();
        // `stop` panics when the capture thread panicked, so reaching the
        // assertion below also proves that no panic happened.
        capture.stop();
        assert!(
            stopping.elapsed() < Duration::from_secs(3),
            "capture did not stop within 3 s"
        );
    }
}
