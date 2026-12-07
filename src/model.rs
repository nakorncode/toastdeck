//! Toast, capture access and event types shared by the deck and the mailbox.

use std::sync::mpsc::Sender;
use std::time::SystemTime;

/// Whether a toast was captured from the system or raised by toastdeck itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Forwarded from the Windows notification center.
    Captured,
    /// Raised by toastdeck for its own status messages.
    Status,
}

/// One notification card.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    /// Identifier; a later toast with the same id replaces this one.
    pub id: String,
    /// Title line.
    pub title: String,
    /// Body text.
    pub body: String,
    /// Display name of the sending app, when known.
    pub app_name: Option<String>,
    /// Application identifier of the sender, when known.
    pub app_id: Option<String>,
    /// Origin of the toast.
    pub kind: Kind,
    /// Sticky cards are never dropped by the cap or by dismiss-all.
    pub sticky: bool,
    /// Time the toast was received.
    pub received: SystemTime,
}

impl Toast {
    /// Creates a non-sticky toast captured from the system.
    pub fn captured(
        id: impl Into<String>,
        title: impl Into<String>,
        body: impl Into<String>,
    ) -> Toast {
        Toast {
            id: id.into(),
            title: title.into(),
            body: body.into(),
            app_name: None,
            app_id: None,
            kind: Kind::Captured,
            sticky: false,
            received: SystemTime::now(),
        }
    }

    /// Creates a status toast raised by toastdeck itself.
    pub fn status(
        id: impl Into<String>,
        title: impl Into<String>,
        body: impl Into<String>,
        sticky: bool,
    ) -> Toast {
        Toast {
            kind: Kind::Status,
            sticky,
            ..Toast::captured(id, title, body)
        }
    }
}

/// State of notification capture as reported by Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureAccess {
    /// Capture is switched off by the user.
    Disabled,
    /// Capture is running.
    Allowed,
    /// Windows denied notification access.
    Denied,
    /// Access has not been requested yet.
    Unspecified,
    /// Capture cannot run on this system.
    Unavailable,
}

impl CaptureAccess {
    /// Short human-readable label for this state.
    pub fn label(self) -> &'static str {
        match self {
            CaptureAccess::Disabled => "capture off",
            CaptureAccess::Allowed => "capture on",
            CaptureAccess::Denied => "notification access denied",
            CaptureAccess::Unspecified => "notification access needed",
            CaptureAccess::Unavailable => "capture unavailable",
        }
    }
}

/// Messages handled by the UI thread.
#[derive(Clone, Debug)]
pub enum Event {
    /// Show a toast, optionally with a sound.
    Push {
        /// The toast to show.
        toast: Toast,
        /// Whether to play a sound.
        sound: bool,
    },
    /// Remove the toast with this id.
    Remove(String),
    /// Report a new capture access state.
    Access(CaptureAccess),
    /// Ask for capture access and send the outcome back on `reply`.
    AccessRequest {
        /// Ask again even when a previous answer exists.
        force: bool,
        /// Channel for the answer.
        reply: Sender<Result<CaptureAccess, String>>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captured_toast_defaults() {
        let t = Toast::captured("1", "Title", "Body");
        assert_eq!(t.id, "1");
        assert_eq!(t.title, "Title");
        assert_eq!(t.body, "Body");
        assert_eq!(t.kind, Kind::Captured);
        assert!(!t.sticky);
        assert!(t.app_name.is_none());
        assert!(t.app_id.is_none());
    }

    #[test]
    fn status_toast_keeps_sticky_flag() {
        let t = Toast::status("s", "Status", "Working", true);
        assert_eq!(t.kind, Kind::Status);
        assert!(t.sticky);
        let u = Toast::status("s2", "Status", "Done", false);
        assert!(!u.sticky);
    }

    #[test]
    fn access_labels() {
        assert_eq!(CaptureAccess::Disabled.label(), "capture off");
        assert_eq!(CaptureAccess::Allowed.label(), "capture on");
        assert_eq!(CaptureAccess::Denied.label(), "notification access denied");
        assert_eq!(
            CaptureAccess::Unspecified.label(),
            "notification access needed"
        );
        assert_eq!(CaptureAccess::Unavailable.label(), "capture unavailable");
    }
}
