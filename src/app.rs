//! The application: the deck, the overlay and capture, wired together on the UI thread.

use std::cell::RefCell;
use std::iter::once;
use std::rc::Rc;
use std::sync::Arc;
use std::time::SystemTime;

use windows::core::{w, PCWSTR};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

use crate::autostart;
use crate::bus::Mailbox;
use crate::capture::listener::{read_or_request_access, Capture};
use crate::deck::Deck;
use crate::instance;
use crate::logfile;
use crate::model::{CaptureAccess, Event, Toast};
use crate::overlay::layout::{Corner, Hit};
use crate::overlay::window::{self, Overlay, UiMessage};
use crate::settings::{self, CardDuration, Settings};
use crate::sound::{self, Tone};
use crate::theme::{self, ThemeChoice};
use crate::tray::menu::{MenuState, TrayCommand};
use crate::tray::window::Tray;

/// Title of the test notification sent from the tray menu.
const TEST_TITLE: &str = "Test notification";

/// Body of the test notification sent from the tray menu.
const TEST_BODY: &str = "If you can read this on a toastdeck card, notifications are working.";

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
    /// Capture access as last reported by the capture thread; unspecified until the first report.
    access: CaptureAccess,
    /// The notification-area icon; `None` when the tray could not be created.
    tray: Option<Tray>,
    /// The settings as last applied; saved after every change made in the tray menu.
    settings: Settings,
    /// The `--corner` value in use instead of the saved corner; `None` once the menu chose one.
    corner_override: Option<Corner>,
    /// The last capture access error that was logged; `None` after a successful answer.
    last_access_error: Option<String>,
}

/// What a settings command changed. The caller carries out the side effect of the change.
#[derive(Debug, PartialEq)]
pub enum Change {
    /// Nothing changed.
    None,
    /// Start with Windows is now this value.
    StartWithWindows(bool),
    /// High priority is now this value.
    HighPriority(bool),
    /// Sound is now this value.
    Sound(bool),
    /// The card duration is now this choice.
    Duration(CardDuration),
    /// The screen corner is now this corner.
    Corner(Corner),
    /// The sound tone is now this tone; the caller plays it as a preview.
    Tone(Tone),
    /// The colour theme is now this choice.
    Theme(ThemeChoice),
}

/// Applies a settings command to `settings` and says what changed. Other commands change nothing.
pub fn apply_setting(settings: &mut Settings, command: TrayCommand) -> Change {
    match command {
        TrayCommand::ToggleStartWithWindows => {
            settings.start_with_windows = !settings.start_with_windows;
            Change::StartWithWindows(settings.start_with_windows)
        }
        // High priority needs start with Windows, so the choice is ignored while that is off.
        TrayCommand::ToggleHighPriority => {
            if !settings.start_with_windows {
                return Change::None;
            }
            settings.high_priority = !settings.high_priority;
            Change::HighPriority(settings.high_priority)
        }
        TrayCommand::ToggleSound => {
            settings.sound = !settings.sound;
            Change::Sound(settings.sound)
        }
        TrayCommand::SetDuration(duration) => {
            if settings.card_duration == duration {
                Change::None
            } else {
                settings.card_duration = duration;
                Change::Duration(duration)
            }
        }
        TrayCommand::SetCorner(corner) => {
            if settings.corner == corner {
                Change::None
            } else {
                settings.corner = corner;
                Change::Corner(corner)
            }
        }
        // Choosing the current tone still previews it, so it always counts as a change.
        TrayCommand::SetTone(tone) => {
            settings.tone = tone;
            Change::Tone(tone)
        }
        TrayCommand::SetTheme(theme) => {
            if settings.theme == theme {
                Change::None
            } else {
                settings.theme = theme;
                Change::Theme(theme)
            }
        }
        TrayCommand::RetryAccess
        | TrayCommand::ClearAll
        | TrayCommand::SendTest
        | TrayCommand::Quit => Change::None,
    }
}

/// Whether high priority is in effect: it only applies together with start with Windows.
pub fn high_priority_in_effect(settings: &Settings) -> bool {
    settings.start_with_windows && settings.high_priority
}

/// Whether a drained event should make a new card chime.
///
/// Only a sounded push of a card whose id is not already on the deck chimes. Call this before
/// the event is applied, because the deck is checked as it was.
pub fn chime_wanted(deck: &Deck, event: &Event) -> bool {
    match event {
        Event::Push { toast, sound: true } => deck.get(&toast.id).is_none(),
        _ => false,
    }
}

/// The tone to play after one wake-up: the saved tone when a card wanted a chime and sound is on.
///
/// The answer is one tone however many cards arrived.
pub fn chime_tone(settings: &Settings, wanted: bool) -> Option<Tone> {
    (wanted && settings.sound).then_some(settings.tone)
}

/// Applies a choice made in the tray menu.
///
/// A corner choice ends the `--corner` override, so it counts as a change even when it names the
/// saved corner. Every other command goes to [`apply_setting`].
pub fn apply_menu_choice(
    settings: &mut Settings,
    corner_override: &mut Option<Corner>,
    command: TrayCommand,
) -> Change {
    if let TrayCommand::SetCorner(corner) = command {
        if corner_override.take().is_some() {
            settings.corner = corner;
            return Change::Corner(corner);
        }
    }
    apply_setting(settings, command)
}

/// The settings the tray menu shows: the saved ones, with the corner in use for this run.
pub fn shown_settings(settings: Settings, corner_override: Option<Corner>) -> Settings {
    Settings {
        corner: corner_override.unwrap_or(settings.corner),
        ..settings
    }
}

/// Removes the cards that have stayed longer than the card duration in `settings`, at `now`.
///
/// Returns true when at least one card was removed. Nothing happens when the duration is
/// until dismissed.
pub fn expire_cards(deck: &mut Deck, settings: &Settings, now: SystemTime) -> bool {
    match settings.card_duration.limit() {
        Some(limit) => deck.expire(now, limit) > 0,
        None => false,
    }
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

/// Reports a message on standard error and in the log file.
fn report(message: &str) {
    eprintln!("toastdeck: {message}");
    logfile::write(message);
}

/// The name of a capture access state, as written to the log.
pub fn access_name(access: CaptureAccess) -> &'static str {
    match access {
        CaptureAccess::Disabled => "disabled",
        CaptureAccess::Allowed => "allowed",
        CaptureAccess::Denied => "denied",
        CaptureAccess::Unspecified => "unspecified",
        CaptureAccess::Unavailable => "unavailable",
    }
}

/// Whether `answer` is an error that differs from the last one logged, and stores it in `last`.
///
/// The capture thread asks again every 1.5 s, so the same error would otherwise be logged over
/// and over. A successful answer clears `last` and is never new.
pub fn is_new_error(last: &mut Option<String>, answer: &Result<CaptureAccess, String>) -> bool {
    match answer {
        Ok(_) => {
            *last = None;
            false
        }
        Err(text) => {
            if last.as_deref() == Some(text.as_str()) {
                false
            } else {
                *last = Some(text.clone());
                true
            }
        }
    }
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

/// What a tray command asks the application to do after it is applied to the deck.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// The command was applied; true when the deck changed.
    Changed(bool),
    /// Capture access should be requested again.
    RetryAccess,
    /// The application should end.
    Quit,
    /// A settings command, to be applied with [`apply_setting`]; the deck is not touched.
    Setting(TrayCommand),
    /// A test notification should be sent from the tray icon.
    SendTest,
}

/// Applies a tray command to the deck and returns what else it asks for.
pub fn apply_command(deck: &mut Deck, command: TrayCommand) -> Outcome {
    match command {
        TrayCommand::ClearAll => Outcome::Changed(deck.dismiss_all() > 0),
        TrayCommand::RetryAccess => Outcome::RetryAccess,
        TrayCommand::SendTest => Outcome::SendTest,
        TrayCommand::Quit => Outcome::Quit,
        TrayCommand::ToggleStartWithWindows
        | TrayCommand::ToggleHighPriority
        | TrayCommand::ToggleSound
        | TrayCommand::SetDuration(_)
        | TrayCommand::SetCorner(_)
        | TrayCommand::SetTone(_)
        | TrayCommand::SetTheme(_) => Outcome::Setting(command),
    }
}

/// The tray state for the current capture access and deck.
pub fn menu_state(access: CaptureAccess, deck: &Deck, settings: Settings) -> MenuState {
    MenuState {
        access,
        cards: deck.len(),
        settings,
    }
}

/// The capture access carried by `event`; `None` for every other event.
pub fn access_of(event: &Event) -> Option<CaptureAccess> {
    match event {
        Event::Access(access) => Some(*access),
        _ => None,
    }
}

/// Whether a start rewrites the Run value with the path of the running executable.
///
/// A `--demo` run never does: it runs beside the real application, often from a build folder,
/// and must not repoint the sign-in start at itself.
pub fn refreshes_autostart(settings: &Settings, demo: bool) -> bool {
    settings.start_with_windows && !demo
}

/// Runs the application until the overlay closes and returns the exit code.
///
/// Returns 1 when the overlay window cannot be created, and 0 without starting anything when
/// another normal start is already running. The capture thread stops when this function
/// returns. `demo` runs skip the single-instance check.
pub fn run(corner: Option<Corner>, demo: bool) -> i32 {
    // The guard lives until this function returns, so the name stays taken while the app runs.
    let _guard = if demo {
        None
    } else {
        match instance::acquire(instance::MUTEX_NAME) {
            Some(guard) => Some(guard),
            None => return 0,
        }
    };

    logfile::log_panics();
    let start_note = if demo { " (demo)" } else { "" };
    logfile::write(&format!("started, version {}{start_note}", crate::VERSION));

    let loaded = settings::load();
    // The flag is for this run only and is not saved; the saved corner is the default.
    let start_corner = corner.unwrap_or(loaded.corner);
    autostart::apply_priority(high_priority_in_effect(&loaded));
    if refreshes_autostart(&loaded, demo) {
        // Refreshes the Run value, in case the program moved since it was written.
        if let Err(error) = autostart::set_enabled(true) {
            report(&format!("could not refresh start with Windows: {error}"));
        }
    }

    let mut overlay = match Overlay::new(start_corner) {
        Ok(overlay) => overlay,
        Err(error) => {
            report(&format!("could not create the overlay window: {error}"));
            logfile::write("stopped");
            return 1;
        }
    };
    overlay.set_timer(loaded.card_duration.limit().is_some());
    overlay.set_palette(theme::resolve(loaded.theme, theme::system_is_light()));

    let mailbox: Arc<Mailbox<Event>> = Arc::new(Mailbox::new());
    let wake = overlay.wake_handle();
    mailbox.set_waker(move || wake.wake());
    // Shared with the tray callback, which retries the capture access.
    let capture = Arc::new(Capture::start(Arc::clone(&mailbox)));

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
        access: CaptureAccess::Unspecified,
        tray: None,
        settings: loaded,
        corner_override: corner,
        last_access_error: None,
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

    let tray_state = Rc::clone(&state);
    let tray_capture = Arc::clone(&capture);
    let on_command = Box::new(move |command: TrayCommand| {
        // A command that arrives while the state is busy is ignored, as the overlay does.
        if let Ok(mut app) = tray_state.try_borrow_mut() {
            handle_command(&mut app, command, &tray_capture);
        }
    });
    match Tray::new(on_command) {
        Ok(tray) => {
            if let Ok(mut app) = state.try_borrow_mut() {
                app.tray = Some(tray);
                sync_tray(&mut app);
            }
        }
        Err(error) => {
            report(&format!(
                "could not create the tray icon, running without it: {error}"
            ));
        }
    }

    let code = window::run_message_loop();

    // The tray goes first: its icon is removed and its callback, which holds the state, is released.
    if let Ok(mut app) = state.try_borrow_mut() {
        app.tray = None;
    }
    // Dropping the handler releases the overlay, which destroys its window.
    window::set_handler(Box::new(|_| {}));
    logfile::write("stopped");
    code
}

/// Tells the tray the card count and capture access, so its tooltip and menu match the app.
fn sync_tray(app: &mut App) {
    let settings = shown_settings(app.settings, app.corner_override);
    let state = menu_state(app.access, &app.deck, settings);
    if let Some(tray) = app.tray.as_mut() {
        tray.set_state(state);
    }
}

/// Applies a command from the tray menu. Every change ends with a redraw.
fn handle_command(app: &mut App, command: TrayCommand, capture: &Capture) {
    match apply_command(&mut app.deck, command) {
        Outcome::Changed(true) => {
            sync_tray(app);
            redraw_after_change(app);
        }
        Outcome::Changed(false) => {}
        Outcome::RetryAccess => capture.retry(),
        Outcome::Quit => window::quit(),
        Outcome::Setting(command) => apply_settings_command(app, command),
        Outcome::SendTest => {
            let sent = app
                .tray
                .as_ref()
                .is_some_and(|tray| tray.show_notification(TEST_TITLE, TEST_BODY));
            if !sent {
                report("could not send the test notification");
            }
        }
    }
}

/// Applies a settings command, carries out its side effect, saves the settings and redraws
/// when the cards or the corner changed. A failed save or autostart change is reported on
/// stderr and the application goes on.
fn apply_settings_command(app: &mut App, command: TrayCommand) {
    let change = apply_menu_choice(&mut app.settings, &mut app.corner_override, command);
    let mut redraw = false;
    match change {
        Change::None => return,
        Change::StartWithWindows(on) => {
            if let Err(error) = autostart::set_enabled(on) {
                // The change did not happen, so the setting goes back to its old value.
                app.settings.start_with_windows = !on;
                report(&format!("could not change start with Windows: {error}"));
            }
            autostart::apply_priority(high_priority_in_effect(&app.settings));
        }
        Change::HighPriority(_) => {
            autostart::apply_priority(high_priority_in_effect(&app.settings));
        }
        Change::Sound(_) => {}
        Change::Tone(tone) => sound::play(tone),
        Change::Theme(_) => {
            apply_theme(app);
            redraw = true;
        }
        Change::Duration(duration) => {
            app.overlay.set_timer(duration.limit().is_some());
            redraw = expire_cards(&mut app.deck, &app.settings, SystemTime::now());
        }
        Change::Corner(corner) => {
            app.overlay.set_corner(corner);
            redraw = true;
        }
    }
    if let Err(error) = settings::save(&app.settings) {
        report(&format!("could not save the settings: {error}"));
    }
    sync_tray(app);
    if redraw {
        redraw_after_change(app);
    }
}

/// Gives the overlay the palette of the saved theme. A System choice follows the Windows app theme,
/// which is read again on every call. The caller redraws.
fn apply_theme(app: &mut App) {
    let palette = theme::resolve(app.settings.theme, theme::system_is_light());
    app.overlay.set_palette(palette);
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
            let mut access_seen = false;
            let mut chime = false;
            for event in mailbox.drain() {
                if let Some(access) = access_of(&event) {
                    if access != app.access {
                        logfile::write(&format!("notification access: {}", access_name(access)));
                    }
                    app.access = access;
                    access_seen = true;
                }
                // Checked before the event is applied, so the deck still lacks the new card.
                chime |= chime_wanted(&app.deck, &event);
                let last_error = &mut app.last_access_error;
                changed |= apply_event(&mut app.deck, event, |force| {
                    let answer = read_or_request_access(force);
                    if is_new_error(last_error, &answer) {
                        if let Err(error) = &answer {
                            report(&format!("notification access error: {error}"));
                        }
                    }
                    answer
                });
            }
            if changed || access_seen {
                sync_tray(app);
            }
            if changed {
                redraw_after_change(app);
            }
            // One chime per wake-up, however many cards arrived.
            if let Some(tone) = chime_tone(&app.settings, chime) {
                sound::play(tone);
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
                sync_tray(app);
                redraw_after_change(app);
            }
        }
        UiMessage::DisplayChanged => {
            // A Windows theme change arrives as a settings change, so the System choice is looked up again.
            apply_theme(app);
            redraw_after_change(app);
        }
        UiMessage::Frame => {
            app.overlay.render(app.deck.toasts(), app.hover);
        }
        UiMessage::Tick => {
            if expire_cards(&mut app.deck, &app.settings, SystemTime::now()) {
                sync_tray(app);
                redraw_after_change(app);
            }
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
    fn clear_all_command_dismisses_non_sticky_cards() {
        let mut deck = Deck::new();
        deck.push(app_toast("a", None));
        deck.push(Toast::status("s", "toastdeck", "Sticky", true));
        deck.push(app_toast("b", None));
        assert_eq!(
            apply_command(&mut deck, TrayCommand::ClearAll),
            Outcome::Changed(true)
        );
        assert_eq!(ids(&deck), ["s"]);
    }

    #[test]
    fn clear_all_command_with_only_sticky_cards_changes_nothing() {
        let mut deck = Deck::new();
        deck.push(Toast::status("s", "toastdeck", "Sticky", true));
        assert_eq!(
            apply_command(&mut deck, TrayCommand::ClearAll),
            Outcome::Changed(false)
        );
        assert_eq!(ids(&deck), ["s"]);
    }

    #[test]
    fn retry_command_asks_for_retry() {
        let mut deck = Deck::new();
        assert_eq!(
            apply_command(&mut deck, TrayCommand::RetryAccess),
            Outcome::RetryAccess
        );
    }

    #[test]
    fn quit_command_asks_to_quit() {
        let mut deck = Deck::new();
        assert_eq!(apply_command(&mut deck, TrayCommand::Quit), Outcome::Quit);
    }

    #[test]
    fn access_names_are_the_logged_words() {
        assert_eq!(access_name(CaptureAccess::Disabled), "disabled");
        assert_eq!(access_name(CaptureAccess::Allowed), "allowed");
        assert_eq!(access_name(CaptureAccess::Denied), "denied");
        assert_eq!(access_name(CaptureAccess::Unspecified), "unspecified");
        assert_eq!(access_name(CaptureAccess::Unavailable), "unavailable");
    }

    #[test]
    fn only_a_changed_access_error_is_new() {
        let mut last = None;
        let failure = Err("first".to_string());
        assert!(is_new_error(&mut last, &failure));
        assert_eq!(last.as_deref(), Some("first"));
        assert!(!is_new_error(&mut last, &failure));
        assert!(is_new_error(&mut last, &Err("second".to_string())));
        assert!(!is_new_error(&mut last, &Ok(CaptureAccess::Allowed)));
        assert_eq!(last, None);
        assert!(is_new_error(&mut last, &failure));
    }

    #[test]
    fn access_event_is_read() {
        assert_eq!(
            access_of(&Event::Access(CaptureAccess::Denied)),
            Some(CaptureAccess::Denied)
        );
    }

    #[test]
    fn other_events_have_no_access() {
        let (reply, _answer) = mpsc::channel();
        assert_eq!(
            access_of(&Event::Push {
                toast: app_toast("a", None),
                sound: false,
            }),
            None
        );
        assert_eq!(access_of(&Event::Remove("a".to_string())), None);
        assert_eq!(
            access_of(&Event::AccessRequest {
                force: false,
                reply,
            }),
            None
        );
    }

    #[test]
    fn menu_state_counts_the_cards() {
        let mut deck = Deck::new();
        assert_eq!(
            menu_state(CaptureAccess::Allowed, &deck, Settings::default()),
            MenuState {
                access: CaptureAccess::Allowed,
                cards: 0,
                settings: Settings::default(),
            }
        );
        deck.push(app_toast("a", None));
        deck.push(app_toast("b", None));
        assert_eq!(
            menu_state(CaptureAccess::Denied, &deck, Settings::default()),
            MenuState {
                access: CaptureAccess::Denied,
                cards: 2,
                settings: Settings::default(),
            }
        );
    }

    #[test]
    fn menu_state_carries_the_settings() {
        let deck = Deck::new();
        let settings = Settings {
            sound: false,
            ..Settings::default()
        };
        assert_eq!(
            menu_state(CaptureAccess::Allowed, &deck, settings).settings,
            settings
        );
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

    /// A captured toast received `secs` seconds after the Unix epoch, so no test reads the clock.
    fn received_at(id: &str, secs: u64) -> Toast {
        let mut toast = app_toast(id, None);
        toast.received = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs);
        toast
    }

    /// The fixed "now" of the expiry tests, `secs` seconds after the Unix epoch.
    fn now_at(secs: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs)
    }

    #[test]
    fn toggle_start_with_windows_flips_and_reports() {
        let mut settings = Settings::default();
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::ToggleStartWithWindows),
            Change::StartWithWindows(true)
        );
        assert!(settings.start_with_windows);
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::ToggleStartWithWindows),
            Change::StartWithWindows(false)
        );
        assert!(!settings.start_with_windows);
    }

    #[test]
    fn toggle_high_priority_flips_and_reports() {
        let mut settings = Settings {
            start_with_windows: true,
            ..Settings::default()
        };
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::ToggleHighPriority),
            Change::HighPriority(true)
        );
        assert!(settings.high_priority);
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::ToggleHighPriority),
            Change::HighPriority(false)
        );
        assert!(!settings.high_priority);
    }

    #[test]
    fn toggle_high_priority_is_ignored_without_start_with_windows() {
        for high in [false, true] {
            let mut settings = Settings {
                start_with_windows: false,
                high_priority: high,
                ..Settings::default()
            };
            assert_eq!(
                apply_setting(&mut settings, TrayCommand::ToggleHighPriority),
                Change::None
            );
            assert_eq!(settings.high_priority, high);
            assert!(!settings.start_with_windows);
        }
    }

    #[test]
    fn high_priority_is_in_effect_only_with_start_with_windows() {
        for (start, high, expected) in [
            (false, false, false),
            (false, true, false),
            (true, false, false),
            (true, true, true),
        ] {
            let settings = Settings {
                start_with_windows: start,
                high_priority: high,
                ..Settings::default()
            };
            assert_eq!(
                high_priority_in_effect(&settings),
                expected,
                "start {start}, high {high}"
            );
        }
    }

    #[test]
    fn send_test_command_asks_for_a_notification() {
        let mut deck = Deck::new();
        assert_eq!(
            apply_command(&mut deck, TrayCommand::SendTest),
            Outcome::SendTest
        );
    }

    #[test]
    fn toggle_sound_flips_and_reports() {
        let mut settings = Settings::default();
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::ToggleSound),
            Change::Sound(false)
        );
        assert!(!settings.sound);
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::ToggleSound),
            Change::Sound(true)
        );
        assert!(settings.sound);
    }

    #[test]
    fn set_duration_to_the_same_value_is_none() {
        let mut settings = Settings::default();
        assert_eq!(
            apply_setting(
                &mut settings,
                TrayCommand::SetDuration(CardDuration::UntilDismissed)
            ),
            Change::None
        );
        assert_eq!(settings.card_duration, CardDuration::UntilDismissed);
    }

    #[test]
    fn set_duration_changes_and_reports() {
        let mut settings = Settings::default();
        assert_eq!(
            apply_setting(
                &mut settings,
                TrayCommand::SetDuration(CardDuration::Minute)
            ),
            Change::Duration(CardDuration::Minute)
        );
        assert_eq!(settings.card_duration, CardDuration::Minute);
    }

    #[test]
    fn set_corner_changes_and_reports() {
        let mut settings = Settings::default();
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::SetCorner(Corner::TopLeft)),
            Change::Corner(Corner::TopLeft)
        );
        assert_eq!(settings.corner, Corner::TopLeft);
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::SetCorner(Corner::TopLeft)),
            Change::None
        );
    }

    #[test]
    fn choosing_the_saved_corner_ends_the_flag_override() {
        let mut settings = Settings::default();
        let mut corner_override = Some(Corner::TopLeft);
        assert_eq!(
            shown_settings(settings, corner_override).corner,
            Corner::TopLeft
        );
        assert_eq!(
            apply_menu_choice(
                &mut settings,
                &mut corner_override,
                TrayCommand::SetCorner(Corner::BottomRight)
            ),
            Change::Corner(Corner::BottomRight)
        );
        assert_eq!(corner_override, None);
        assert_eq!(settings.corner, Corner::BottomRight);
    }

    #[test]
    fn other_choices_keep_the_flag_override_unsaved() {
        let mut settings = Settings::default();
        let mut corner_override = Some(Corner::TopLeft);
        apply_menu_choice(
            &mut settings,
            &mut corner_override,
            TrayCommand::ToggleSound,
        );
        assert_eq!(corner_override, Some(Corner::TopLeft));
        assert_eq!(settings.corner, Corner::BottomRight);
    }

    #[test]
    fn a_demo_run_does_not_refresh_the_run_value() {
        let on = Settings {
            start_with_windows: true,
            ..Settings::default()
        };
        assert!(refreshes_autostart(&on, false));
        assert!(!refreshes_autostart(&on, true));
        assert!(!refreshes_autostart(&Settings::default(), false));
    }

    #[test]
    fn non_settings_commands_change_nothing() {
        let mut settings = Settings::default();
        for command in [
            TrayCommand::RetryAccess,
            TrayCommand::ClearAll,
            TrayCommand::SendTest,
            TrayCommand::Quit,
        ] {
            assert_eq!(apply_setting(&mut settings, command), Change::None);
        }
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn set_tone_changes_and_reports() {
        let mut settings = Settings::default();
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::SetTone(Tone::Capella)),
            Change::Tone(Tone::Capella)
        );
        assert_eq!(settings.tone, Tone::Capella);
    }

    #[test]
    fn set_same_tone_still_reports() {
        let mut settings = Settings::default();
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::SetTone(Tone::Argon)),
            Change::Tone(Tone::Argon)
        );
        assert_eq!(settings.tone, Tone::Argon);
    }

    #[test]
    fn set_theme_changes_and_reports() {
        let mut settings = Settings::default();
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::SetTheme(ThemeChoice::Dark)),
            Change::Theme(ThemeChoice::Dark)
        );
        assert_eq!(settings.theme, ThemeChoice::Dark);
    }

    #[test]
    fn set_same_theme_is_none() {
        let mut settings = Settings::default();
        assert_eq!(
            apply_setting(&mut settings, TrayCommand::SetTheme(ThemeChoice::System)),
            Change::None
        );
        assert_eq!(settings.theme, ThemeChoice::System);
    }

    #[test]
    fn new_captured_card_wants_a_chime() {
        let deck = Deck::new();
        let event = Event::Push {
            toast: app_toast("a", None),
            sound: true,
        };
        assert!(chime_wanted(&deck, &event));
    }

    #[test]
    fn repeated_card_does_not_chime() {
        let mut deck = Deck::new();
        deck.push(app_toast("a", None));
        let event = Event::Push {
            toast: app_toast("a", None),
            sound: true,
        };
        assert!(!chime_wanted(&deck, &event));
    }

    #[test]
    fn silent_push_does_not_chime() {
        let deck = Deck::new();
        let event = Event::Push {
            toast: app_toast("a", None),
            sound: false,
        };
        assert!(!chime_wanted(&deck, &event));
    }

    #[test]
    fn other_events_do_not_chime() {
        let deck = Deck::new();
        let (reply, _answer) = mpsc::channel();
        assert!(!chime_wanted(&deck, &Event::Remove("a".to_string())));
        assert!(!chime_wanted(&deck, &Event::Access(CaptureAccess::Allowed)));
        assert!(!chime_wanted(
            &deck,
            &Event::AccessRequest {
                force: false,
                reply,
            }
        ));
    }

    #[test]
    fn chime_plays_the_saved_tone_only_when_wanted_and_sound_is_on() {
        let mut settings = Settings {
            tone: Tone::Vega,
            ..Settings::default()
        };
        assert_eq!(chime_tone(&settings, true), Some(Tone::Vega));
        assert_eq!(chime_tone(&settings, false), None);
        settings.sound = false;
        assert_eq!(chime_tone(&settings, true), None);
    }

    #[test]
    fn expire_cards_with_no_limit_keeps_everything() {
        let mut deck = Deck::new();
        deck.push(received_at("a", 0));
        let settings = Settings::default();
        assert!(!expire_cards(&mut deck, &settings, now_at(1000)));
        assert_eq!(ids(&deck), ["a"]);
    }

    #[test]
    fn expire_cards_removes_old_cards() {
        let mut deck = Deck::new();
        deck.push(received_at("old", 0));
        deck.push(received_at("new", 95));
        let settings = Settings {
            card_duration: CardDuration::Seconds10,
            ..Settings::default()
        };
        assert!(expire_cards(&mut deck, &settings, now_at(100)));
        assert_eq!(ids(&deck), ["new"]);
    }

    #[test]
    fn expire_cards_reports_no_change_when_nothing_expired() {
        let mut deck = Deck::new();
        deck.push(received_at("a", 95));
        let settings = Settings {
            card_duration: CardDuration::Seconds10,
            ..Settings::default()
        };
        assert!(!expire_cards(&mut deck, &settings, now_at(100)));
        assert_eq!(ids(&deck), ["a"]);
    }
}
