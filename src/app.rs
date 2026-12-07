//! The application: the deck, the overlay and capture, wired together on the UI thread.

use std::cell::RefCell;
use std::iter::once;
use std::rc::Rc;
use std::sync::Arc;

use windows::core::{w, PCWSTR};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

use crate::bus::Mailbox;
use crate::capture::listener::{read_or_request_access, Capture};
use crate::deck::Deck;
use crate::model::{CaptureAccess, Event, Toast};
use crate::overlay::layout::{Corner, Hit};
use crate::overlay::window::{self, Overlay, UiMessage};

/// Longest application id accepted, in bytes (ids are ASCII, so bytes are characters).
const MAX_APP_ID_LEN: usize = 256;

/// Punctuation, besides ASCII letters and digits, that an application id may contain.
const APP_ID_SYMBOLS: &[char] = &['.', '_', '!', '{', '}', '-', '\\', '(', ')', ' '];

/// Everything the UI thread owns: the cards, the window and the pointer highlight.
struct App {
    /// The cards, oldest first.
    deck: Deck,
    /// The window that draws the cards.
    overlay: Overlay,
    /// What the pointer is over, as of the last redraw.
    hover: Option<Hit>,
    /// Where the pointer last was over the window, in client pixels; `None` when it left.
    pointer: Option<(i32, i32)>,
}

/// What a click on a card or button asks for.
#[derive(Debug, PartialEq)]
pub enum Action {
    /// Remove the card with this id.
    Dismiss(String),
    /// Remove the card with this id, then try to open the app with this application id.
    OpenAndDismiss {
        /// Id of the card.
        id: String,
        /// Application id of the sending app.
        app_id: String,
    },
    /// Remove every non-sticky card.
    DismissAll,
}

/// Maps a click on the overlay to the action it asks for; `None` when nothing was hit.
pub fn action_for_hit(hit: Hit, toasts: &[Toast]) -> Option<Action> {
    match hit {
        Hit::ClearAll => Some(Action::DismissAll),
        Hit::Close(index) => toasts
            .get(index)
            .map(|toast| Action::Dismiss(toast.id.clone())),
        Hit::Card(index) => toasts
            .get(index)
            .map(|toast| match toast.app_id.as_deref() {
                // The application id comes from another program, so it is checked before use.
                Some(app_id) if is_safe_app_id(app_id) => Action::OpenAndDismiss {
                    id: toast.id.clone(),
                    app_id: app_id.to_string(),
                },
                _ => Action::Dismiss(toast.id.clone()),
            }),
    }
}

/// Returns true when `id` may be passed to the shell as part of an application id.
///
/// The id must be non-empty, at most 256 bytes, made only of ASCII letters, digits and
/// the characters `. _ ! { } - \ ( )` and space, and must not contain `..`.
pub fn is_safe_app_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_APP_ID_LEN
        && !id.contains("..")
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || APP_ID_SYMBOLS.contains(&c))
}

/// Applies one event from the mailbox to the deck; returns true when the deck changed.
///
/// `answer_access` gives the answer to an access request, which is sent back on the
/// request's reply channel. A closed channel is ignored.
pub fn apply_event(
    deck: &mut Deck,
    event: Event,
    answer_access: impl FnOnce(bool) -> Result<CaptureAccess, String>,
) -> bool {
    match event {
        Event::Push { toast, .. } => {
            deck.push(toast);
            true
        }
        Event::Remove(id) => deck.remove(&id),
        Event::Access(_) => false,
        Event::AccessRequest { force, reply } => {
            let _ = reply.send(answer_access(force));
            false
        }
    }
}

/// Applies an action to the deck; returns true when the deck changed.
///
/// For `OpenAndDismiss` the sending app is opened too, on a best-effort basis.
pub fn apply_action(deck: &mut Deck, action: &Action) -> bool {
    match action {
        Action::Dismiss(id) => deck.remove(id),
        Action::OpenAndDismiss { id, app_id } => {
            let removed = deck.remove(id);
            open_source_app(app_id);
            removed
        }
        Action::DismissAll => deck.dismiss_all() > 0,
    }
}

/// Opens the app with this application id through the shell's apps folder.
///
/// The id is checked again here, so no caller can pass an unchecked id to the shell.
/// Failures are ignored: the card is dismissed either way.
fn open_source_app(app_id: &str) {
    if !is_safe_app_id(app_id) {
        return;
    }
    let parameters: Vec<u16> = format!("\"shell:AppsFolder\\{app_id}\"")
        .encode_utf16()
        .chain(once(0))
        .collect();
    // SAFETY: every pointer is a local or a static string that lives for the call; the
    // parameter buffer is NUL-terminated. ShellExecuteW only starts the process and does not wait.
    let _ = unsafe {
        ShellExecuteW(
            None,
            PCWSTR::null(),
            w!("explorer.exe"),
            PCWSTR(parameters.as_ptr()),
            PCWSTR::null(),
            SW_HIDE,
        )
    };
}

/// One sample card with an app name and no application id.
fn demo_toast(id: &str, app_name: &str, title: &str, body: &str) -> Toast {
    let mut toast = Toast::captured(id, title, body);
    toast.app_name = Some(app_name.to_string());
    toast
}

/// Three sample cards for `--demo`, with distinct ids and no application id.
pub fn demo_toasts() -> Vec<Toast> {
    vec![
        demo_toast(
            "demo-1",
            "Mail",
            "New message from Ada",
            "Can you check the build before lunch?",
        ),
        demo_toast(
            "demo-2",
            "Downloads",
            "Download finished",
            "setup-tools.zip is ready in your Downloads folder. Open it when you are ready to \
             install it, or leave it for later and it will stay in the list until you close the card.",
        ),
        demo_toast("demo-3", "Weather", "Rain expected", "Light rain from 17:00."),
    ]
}

/// Runs the application until the overlay closes and returns the exit code.
///
/// Returns 1 when the overlay window cannot be created. The capture thread stops when
/// this function returns.
pub fn run(corner: Corner, demo: bool) -> i32 {
    let overlay = match Overlay::new(corner) {
        Ok(overlay) => overlay,
        Err(error) => {
            eprintln!("toastdeck: could not create the overlay window: {error}");
            return 1;
        }
    };

    let mailbox: Arc<Mailbox<Event>> = Arc::new(Mailbox::new());
    let wake = overlay.wake_handle();
    mailbox.set_waker(move || wake.wake());
    let _capture = Capture::start(Arc::clone(&mailbox));

    let mut deck = Deck::new();
    if demo {
        for toast in demo_toasts() {
            deck.push(toast);
        }
    }
    let mut app = App {
        deck,
        overlay,
        hover: None,
        pointer: None,
    };
    app.overlay.render(app.deck.toasts(), app.hover);

    let state = Rc::new(RefCell::new(app));
    let handler_state = Rc::clone(&state);
    let handler_mailbox = Arc::clone(&mailbox);
    window::set_handler(Box::new(move |message| {
        // The window never re-enters the handler, so this borrow always succeeds; a
        // failed borrow would only drop this one message.
        if let Ok(mut app) = handler_state.try_borrow_mut() {
            handle(&mut app, message, &handler_mailbox);
        }
    }));

    let code = window::run_message_loop();

    // Dropping the handler releases the overlay, which destroys its window.
    window::set_handler(Box::new(|_| {}));
    code
}

/// Redraws after the deck changed, then looks again at what is under the pointer.
///
/// Cards shift when one is added or removed, so the hover from before the change may name
/// another card or one that no longer exists.
fn redraw_after_change(app: &mut App) {
    app.overlay.render(app.deck.toasts(), None);
    app.hover = app.pointer.and_then(|(x, y)| app.overlay.hit_test(x, y));
    if app.hover.is_some() {
        app.overlay.render(app.deck.toasts(), app.hover);
    }
}

/// Handles one message from the window on the UI thread. Every change ends with a redraw.
fn handle(app: &mut App, message: UiMessage, mailbox: &Mailbox<Event>) {
    match message {
        UiMessage::Wake => {
            let mut changed = false;
            for event in mailbox.drain() {
                changed |= apply_event(&mut app.deck, event, read_or_request_access);
            }
            if changed {
                redraw_after_change(app);
            }
        }
        UiMessage::MouseMove { x, y } => {
            app.pointer = Some((x, y));
            let hover = app.overlay.hit_test(x, y);
            if hover != app.hover {
                app.hover = hover;
                app.overlay.render(app.deck.toasts(), app.hover);
            }
        }
        UiMessage::MouseLeave => {
            app.pointer = None;
            if app.hover.take().is_some() {
                app.overlay.render(app.deck.toasts(), app.hover);
            }
        }
        UiMessage::Click { x, y } => {
            let action = app
                .overlay
                .hit_test(x, y)
                .and_then(|hit| action_for_hit(hit, app.deck.toasts()));
            let changed = match action {
                Some(action) => apply_action(&mut app.deck, &action),
                None => false,
            };
            if changed {
                redraw_after_change(app);
            }
        }
        UiMessage::DisplayChanged => {
            redraw_after_change(app);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Toast;
    use std::cell::Cell;
    use std::sync::mpsc;

    fn app_toast(id: &str, app_id: Option<&str>) -> Toast {
        let mut toast = Toast::captured(id, "Title", "Body");
        toast.app_id = app_id.map(str::to_string);
        toast
    }

    fn ids(deck: &Deck) -> Vec<String> {
        deck.toasts().iter().map(|t| t.id.clone()).collect()
    }

    #[test]
    fn close_hit_dismisses_the_card() {
        let toasts = [app_toast("a", Some("Safe.App"))];
        assert_eq!(
            action_for_hit(Hit::Close(0), &toasts),
            Some(Action::Dismiss("a".to_string()))
        );
    }

    #[test]
    fn card_hit_opens_when_the_app_id_is_safe() {
        let toasts = [app_toast(
            "a",
            Some("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
        )];
        assert_eq!(
            action_for_hit(Hit::Card(0), &toasts),
            Some(Action::OpenAndDismiss {
                id: "a".to_string(),
                app_id: "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".to_string(),
            })
        );
    }

    #[test]
    fn card_hit_without_app_id_only_dismisses() {
        let toasts = [app_toast("a", None)];
        assert_eq!(
            action_for_hit(Hit::Card(0), &toasts),
            Some(Action::Dismiss("a".to_string()))
        );
    }

    #[test]
    fn card_hit_with_unsafe_app_id_only_dismisses() {
        let toasts = [app_toast("a", Some("evil\" & calc"))];
        assert_eq!(
            action_for_hit(Hit::Card(0), &toasts),
            Some(Action::Dismiss("a".to_string()))
        );
    }

    #[test]
    fn clear_all_hit_dismisses_all() {
        let toasts = [app_toast("a", None)];
        assert_eq!(
            action_for_hit(Hit::ClearAll, &toasts),
            Some(Action::DismissAll)
        );
    }

    #[test]
    fn hit_out_of_range_is_none() {
        let toasts = [app_toast("a", None)];
        assert_eq!(action_for_hit(Hit::Card(5), &toasts), None);
        assert_eq!(action_for_hit(Hit::Close(3), &toasts), None);
        assert_eq!(action_for_hit(Hit::Card(0), &[]), None);
    }

    #[test]
    fn safe_app_id_accepts_package_and_path_forms() {
        assert!(is_safe_app_id(
            "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"
        ));
        assert!(is_safe_app_id(
            "{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\\WindowsPowerShell\\v1.0\\powershell.exe"
        ));
        assert!(is_safe_app_id("Vendor Name.App-1.0 (x64)"));
        assert!(is_safe_app_id("a_b"));
    }

    #[test]
    fn safe_app_id_rejects_quotes_dots_and_empty() {
        assert!(!is_safe_app_id(""));
        assert!(!is_safe_app_id("a\"b"));
        assert!(!is_safe_app_id("a'b"));
        assert!(!is_safe_app_id("a..b"));
        assert!(!is_safe_app_id(".."));
        assert!(!is_safe_app_id("a;calc"));
        assert!(!is_safe_app_id("a&calc"));
        assert!(!is_safe_app_id("a|b"));
        assert!(!is_safe_app_id("a/b"));
        assert!(!is_safe_app_id("a%PATH%b"));
        assert!(!is_safe_app_id("caf\u{e9}"));
        assert!(is_safe_app_id(&"a".repeat(256)));
        assert!(!is_safe_app_id(&"a".repeat(257)));
    }

    #[test]
    fn apply_event_push_adds_a_card() {
        let mut deck = Deck::new();
        let changed = apply_event(
            &mut deck,
            Event::Push {
                toast: app_toast("a", None),
                sound: true,
            },
            |_| Ok(CaptureAccess::Allowed),
        );
        assert!(changed);
        assert_eq!(ids(&deck), ["a"]);
    }

    #[test]
    fn apply_event_remove_removes_it() {
        let mut deck = Deck::new();
        deck.push(app_toast("a", None));
        assert!(apply_event(
            &mut deck,
            Event::Remove("a".to_string()),
            |_| Ok(CaptureAccess::Allowed)
        ));
        assert!(deck.is_empty());
        assert!(!apply_event(
            &mut deck,
            Event::Remove("a".to_string()),
            |_| Ok(CaptureAccess::Allowed)
        ));
    }

    #[test]
    fn apply_event_access_request_answers_the_reply() {
        let mut deck = Deck::new();
        let (reply, answer) = mpsc::channel();
        let asked_force = Cell::new(None);
        let changed = apply_event(
            &mut deck,
            Event::AccessRequest { force: true, reply },
            |force| {
                asked_force.set(Some(force));
                Ok(CaptureAccess::Denied)
            },
        );
        assert!(!changed);
        assert_eq!(asked_force.get(), Some(true));
        assert_eq!(answer.try_recv(), Ok(Ok(CaptureAccess::Denied)));

        // A closed reply channel is ignored without a panic.
        let (reply, answer) = mpsc::channel();
        drop(answer);
        let changed = apply_event(
            &mut deck,
            Event::AccessRequest {
                force: false,
                reply,
            },
            |_| Ok(CaptureAccess::Allowed),
        );
        assert!(!changed);
    }

    #[test]
    fn apply_event_access_leaves_the_deck_alone() {
        let mut deck = Deck::new();
        deck.push(app_toast("a", None));
        let changed = apply_event(&mut deck, Event::Access(CaptureAccess::Denied), |_| {
            Ok(CaptureAccess::Allowed)
        });
        assert!(!changed);
        assert_eq!(ids(&deck), ["a"]);
    }

    #[test]
    fn apply_action_dismiss_all_keeps_sticky_cards() {
        let mut deck = Deck::new();
        deck.push(app_toast("a", None));
        deck.push(Toast::status("s", "toastdeck", "Sticky", true));
        deck.push(app_toast("b", None));
        assert!(apply_action(&mut deck, &Action::DismissAll));
        assert_eq!(ids(&deck), ["s"]);
        assert!(!apply_action(&mut deck, &Action::DismissAll));
    }

    #[test]
    fn demo_toasts_have_distinct_ids() {
        let toasts = demo_toasts();
        assert_eq!(toasts.len(), 3);
        let mut unique: Vec<&str> = toasts.iter().map(|t| t.id.as_str()).collect();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), 3);
        assert!(toasts
            .iter()
            .all(|t| t.app_id.is_none() && t.app_name.is_some()));
        assert!(toasts.iter().any(|t| t.body.len() > 150));
    }
}
