//! The tray window: a message-only window that owns the notification-area icon and its popup menu.
//!
//! The window reports each chosen [`TrayCommand`] to the callback given to [`Tray::new`]. It does
//! not know what the commands do. While the menu is open, the window also previews a tone when its
//! highlight rests on that tone for a moment. One tray is supported per thread.

use std::cell::{Cell, RefCell};
use std::mem::size_of;
use std::sync::Once;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIIF_NOSOUND, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NOTIFYICONDATAW, NOTIFYICON_VERSION_4,
    NOTIFY_ICON_DATA_FLAGS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    GetCursorPos, GetSystemMetrics, KillTimer, LoadIconW, LoadImageW, PostMessageW,
    RegisterClassExW, RegisterWindowMessageW, SetForegroundWindow, SetTimer, TrackPopupMenu, HICON,
    HMENU, HWND_MESSAGE, IDI_APPLICATION, IMAGE_ICON, LR_SHARED, MENU_ITEM_FLAGS, MF_CHECKED,
    MF_GRAYED, MF_MENUBARBREAK, MF_POPUP, MF_SEPARATOR, MF_STRING, SM_CXSMICON, SM_CYSMICON,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, WINDOW_STYLE, WM_APP, WM_COMMAND, WM_CONTEXTMENU, WM_DESTROY,
    WM_LBUTTONUP, WM_MENUSELECT, WM_NULL, WM_RBUTTONUP, WM_TIMER, WNDCLASSEXW,
};

use super::menu::{self, MenuItem, MenuState, TrayCommand};
use crate::model::CaptureAccess;
use crate::settings::Settings;
use crate::sound::Tone;

/// The class name of the tray window; the end-to-end script finds the window by it.
pub const TRAY_CLASS: &str = "ToastdeckTray";

/// The `uID` of the notification icon.
pub const ICON_ID: u32 = 1;

/// The callback message the shell sends for icon events.
const CALLBACK_MESSAGE: u32 = WM_APP + 1;

/// The resource id of the icon in this executable.
const ICON_RESOURCE: usize = 1;

/// The timer that plays the previewed tone once the menu highlight has rested on it.
const PREVIEW_TIMER: usize = 1;

/// How long the highlight must rest on a tone before the tone plays, in milliseconds.
const PREVIEW_DELAY_MS: u32 = 200;

/// The callback that receives the commands of this thread's tray.
type CommandHandler = Box<dyn FnMut(TrayCommand)>;

thread_local! {
    /// The callback of this thread's tray.
    static HANDLER: RefCell<Option<CommandHandler>> = const { RefCell::new(None) };
    /// The tone the highlight rests on, waiting for the preview timer.
    static PENDING_PREVIEW: Cell<Option<Tone>> = const { Cell::new(None) };
    /// The state the next menu and the tooltip are built from.
    static STATE: Cell<MenuState> = Cell::new(initial_state());
    /// The message id of `TaskbarCreated`; zero until the tray is created.
    static TASKBAR_MESSAGE: Cell<u32> = const { Cell::new(0) };
    /// True while the popup menu is open, so a second click message queued by the shell during
    /// the menu's own message loop does not open a nested menu.
    static MENU_OPEN: Cell<bool> = const { Cell::new(false) };
}

/// The notification-area icon and the message-only window that receives its messages.
pub struct Tray {
    /// The message-only window; destroyed when the tray is dropped.
    hwnd: HWND,
}

impl Tray {
    /// Creates the tray window and adds the icon. `on_command` receives each command the menu sends.
    ///
    /// Fails only when the window cannot be created. A missing icon is not an error.
    pub fn new(on_command: Box<dyn FnMut(TrayCommand)>) -> windows::core::Result<Tray> {
        // SAFETY: GetModuleHandleW with no name returns the handle of this executable.
        let instance = unsafe { GetModuleHandleW(None)? };
        register_class(instance);
        // SAFETY: the class name is a buffer that lives for the call; RegisterWindowMessageW
        // copies the static name it is given.
        let taskbar = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
        TASKBAR_MESSAGE.with(|cell| cell.set(taskbar));
        // SAFETY: every string is a static wide literal; a message-only window has no visible part
        // and no owner.
        let hwnd = unsafe {
            CreateWindowExW(
                Default::default(),
                w!("ToastdeckTray"),
                w!("toastdeck tray"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(instance.into()),
                None,
            )?
        };
        set_handler(on_command);
        STATE.with(|cell| cell.set(initial_state()));
        add_icon(hwnd, &menu::tooltip(0));
        Ok(Tray { hwnd })
    }

    /// Stores `state` for the next time the menu opens and updates the tooltip when its text changed.
    pub fn set_state(&mut self, state: MenuState) {
        let before = STATE.with(|cell| cell.replace(state));
        let old_tip = menu::tooltip(before.cards);
        let new_tip = menu::tooltip(state.cards);
        if old_tip != new_tip {
            let data = icon_data(self.hwnd, NIF_TIP, &new_tip);
            // SAFETY: the data is a local struct that lives for the call. A failed update leaves
            // the old tooltip, which the app tolerates.
            let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
        }
    }

    /// Shows a balloon notification with `title` and `body` on the icon of this tray, without a
    /// sound. Returns true when the shell accepted the request.
    pub fn show_notification(&self, title: &str, body: &str) -> bool {
        let data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: ICON_ID,
            uFlags: NIF_INFO,
            szInfoTitle: info_units::<64>(title),
            szInfo: info_units::<256>(body),
            dwInfoFlags: NIIF_INFO | NIIF_NOSOUND,
            ..Default::default()
        };
        // SAFETY: the data is a local struct that lives for the call; NIM_MODIFY only changes the
        // notification of the icon this tray owns, and a refused request is reported by the result.
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) }.as_bool()
    }

    /// The window handle as a plain number, for tests and scripts.
    pub fn hwnd_value(&self) -> isize {
        self.hwnd.0 as isize
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        let data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: ICON_ID,
            ..Default::default()
        };
        // SAFETY: the data is a local struct that lives for the call; a failed removal only
        // leaves a stale icon until the shell refreshes its area.
        let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &data) };
        HANDLER.with(|slot| {
            if let Ok(mut slot) = slot.try_borrow_mut() {
                *slot = None;
            }
        });
        // SAFETY: the window was created by this tray on this thread and is destroyed once.
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

/// The tooltip as UTF-16 units, NUL-terminated and cut at 127 units.
pub fn tip_units(text: &str) -> [u16; 128] {
    let mut units = [0u16; 128];
    // The last slot stays zero, so the tooltip is always terminated.
    for (slot, unit) in units.iter_mut().take(127).zip(text.encode_utf16()) {
        *slot = unit;
    }
    units
}

/// The text as UTF-16 units of a fixed buffer of `N` units, NUL-terminated and cut before the last
/// slot, so the buffer is always terminated.
fn info_units<const N: usize>(text: &str) -> [u16; N] {
    let mut units = [0u16; N];
    for (slot, unit) in units.iter_mut().take(N - 1).zip(text.encode_utf16()) {
        *slot = unit;
    }
    units
}

/// The state before the app reports anything: access unknown, no cards, default settings.
fn initial_state() -> MenuState {
    MenuState {
        access: CaptureAccess::Unspecified,
        cards: 0,
        settings: Settings::default(),
    }
}

/// Encodes `text` as a NUL-terminated UTF-16 buffer.
fn wide_nul(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Stores the callback of this thread's tray. A slot busy inside a message is left unchanged.
fn set_handler(handler: CommandHandler) {
    HANDLER.with(|slot| {
        if let Ok(mut slot) = slot.try_borrow_mut() {
            *slot = Some(handler);
        }
    });
}

/// Passes a command to the callback on this thread, unless the callback is already running.
fn dispatch_id(id: u32) {
    let Some(command) = menu::command_for_id(id) else {
        return;
    };
    HANDLER.with(|slot| {
        // A command that arrives while the callback runs finds the slot busy and is ignored.
        if let Ok(mut slot) = slot.try_borrow_mut() {
            if let Some(handler) = slot.as_mut() {
                handler(command);
            }
        }
    });
}

/// The icon: the executable's icon 1 at the small-icon size, or the system application icon.
/// Returns a null icon only when both fail, and the tray still works without one.
fn load_icon() -> HICON {
    // SAFETY: GetModuleHandleW with no name returns the handle of this executable.
    if let Ok(instance) = unsafe { GetModuleHandleW(None) } {
        // SAFETY: GetSystemMetrics only reads numbers.
        let (width, height) =
            unsafe { (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON)) };
        // SAFETY: the resource id is passed as an integer resource name, not a pointer to a string.
        // LR_SHARED keeps the icon owned by the system, so it is never destroyed here.
        let loaded = unsafe {
            LoadImageW(
                Some(instance.into()),
                PCWSTR(ICON_RESOURCE as *const u16),
                IMAGE_ICON,
                width,
                height,
                LR_SHARED,
            )
        };
        if let Ok(handle) = loaded {
            return HICON(handle.0);
        }
    }
    // SAFETY: IDI_APPLICATION is a system icon identifier; no pointer is passed.
    unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap_or(HICON(std::ptr::null_mut()))
}

/// The notification data for the icon with `flags`, the tooltip `tip` and the current icon.
fn icon_data(hwnd: HWND, flags: NOTIFY_ICON_DATA_FLAGS, tip: &str) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: ICON_ID,
        uFlags: flags,
        uCallbackMessage: CALLBACK_MESSAGE,
        hIcon: load_icon(),
        szTip: tip_units(tip),
        ..Default::default()
    }
}

/// Adds the icon with the tooltip `tip` and asks for version 4 callbacks. Failures are ignored:
/// the icon is a convenience.
fn add_icon(hwnd: HWND, tip: &str) {
    let mut data = icon_data(hwnd, NIF_MESSAGE | NIF_ICON | NIF_TIP, tip);
    // SAFETY: the data is a local struct that lives for the call.
    let _ = unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
    data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
    // SAFETY: the data is a local struct that lives for the call.
    let _ = unsafe { Shell_NotifyIconW(NIM_SETVERSION, &data) };
}

/// Opens the popup menu at the cursor and runs the chosen command.
fn show_menu(hwnd: HWND) {
    if MENU_OPEN.with(|open| open.replace(true)) {
        return;
    }
    show_menu_once(hwnd);
    MENU_OPEN.with(|open| open.set(false));
}

/// Appends `items` to `menu`. Each submenu is built recursively and owned by its parent menu, so
/// destroying the top menu releases it too; a submenu that cannot be appended is destroyed here.
fn append_items(menu: HMENU, items: &[MenuItem]) {
    // Set by a ColumnBreak; the item appended next gets MF_MENUBARBREAK and is then cleared.
    let mut column_break = false;
    for item in items {
        let column = if std::mem::take(&mut column_break) {
            MF_MENUBARBREAK
        } else {
            MENU_ITEM_FLAGS(0)
        };
        match item {
            MenuItem::Command { id, label, enabled } => {
                let flags = if *enabled {
                    MF_STRING
                } else {
                    MF_STRING | MF_GRAYED
                };
                let text = wide_nul(label);
                // SAFETY: the label buffer is NUL-terminated and lives for the call.
                let _ = unsafe {
                    AppendMenuW(menu, flags | column, *id as usize, PCWSTR(text.as_ptr()))
                };
            }
            MenuItem::Check {
                id,
                label,
                checked,
                enabled,
            } => {
                let checked_flags = if *checked {
                    MF_STRING | MF_CHECKED
                } else {
                    MF_STRING
                };
                let flags = if *enabled {
                    checked_flags
                } else {
                    checked_flags | MF_GRAYED
                };
                let text = wide_nul(label);
                // SAFETY: the label buffer is NUL-terminated and lives for the call.
                let _ = unsafe {
                    AppendMenuW(menu, flags | column, *id as usize, PCWSTR(text.as_ptr()))
                };
            }
            MenuItem::Radio {
                id,
                label,
                selected,
            } => {
                let flags = if *selected {
                    MF_STRING | MF_CHECKED
                } else {
                    MF_STRING
                };
                let text = wide_nul(label);
                // SAFETY: the label buffer is NUL-terminated and lives for the call.
                let _ = unsafe {
                    AppendMenuW(menu, flags | column, *id as usize, PCWSTR(text.as_ptr()))
                };
            }
            MenuItem::Submenu { label, items } => {
                // SAFETY: CreatePopupMenu takes no pointers; the handle is owned by `menu` once appended.
                let Ok(submenu) = (unsafe { CreatePopupMenu() }) else {
                    continue;
                };
                append_items(submenu, items);
                let text = wide_nul(label);
                // SAFETY: the label buffer is NUL-terminated and lives for the call; on failure the
                // submenu is not owned by `menu`, so it is destroyed here.
                let appended = unsafe {
                    AppendMenuW(
                        menu,
                        MF_POPUP | column,
                        submenu.0 as usize,
                        PCWSTR(text.as_ptr()),
                    )
                };
                if appended.is_err() {
                    // SAFETY: the submenu was created above and is not attached to any menu.
                    let _ = unsafe { DestroyMenu(submenu) };
                }
            }
            MenuItem::Separator => {
                // SAFETY: a separator takes no text, so the null pointer is never read.
                let _ = unsafe { AppendMenuW(menu, MF_SEPARATOR | column, 0, PCWSTR::null()) };
            }
            MenuItem::Info { label } => {
                let text = wide_nul(label);
                // SAFETY: the label buffer is NUL-terminated and lives for the call; id 0 is never
                // sent because the item is greyed out.
                let _ = unsafe {
                    AppendMenuW(
                        menu,
                        MF_STRING | MF_GRAYED | column,
                        0,
                        PCWSTR(text.as_ptr()),
                    )
                };
            }
            MenuItem::ColumnBreak => column_break = true,
        }
    }
}

/// Builds and tracks one popup menu, then runs the chosen command.
fn show_menu_once(hwnd: HWND) {
    let state = STATE.with(|cell| cell.get());
    // SAFETY: CreatePopupMenu takes no pointers; the menu is destroyed below.
    let Ok(menu) = (unsafe { CreatePopupMenu() }) else {
        return;
    };
    append_items(menu, &menu::menu_items(state));

    let mut cursor = POINT::default();
    // SAFETY: the point is a local that lives for the call.
    let _ = unsafe { GetCursorPos(&mut cursor) };
    // SAFETY: the window belongs to this tray. Making it foreground lets the menu close when the
    // user clicks elsewhere; a failure only leaves the menu open until the next click.
    let _ = unsafe { SetForegroundWindow(hwnd) };
    // SAFETY: the menu was created above and is destroyed below; TPM_RETURNCMD returns the chosen
    // identifier instead of posting WM_COMMAND, so nothing is sent to the window twice. Without
    // TPM_NONOTIFY the owner receives WM_MENUSELECT for each highlight, which previews a tone.
    let chosen = unsafe {
        TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            cursor.x,
            cursor.y,
            None,
            hwnd,
            None,
        )
    };
    // The menu is closed, so no preview may play after this point.
    PENDING_PREVIEW.with(|cell| cell.set(None));
    // SAFETY: the timer belongs to this window; KillTimer fails harmlessly when no timer runs.
    let _ = unsafe { KillTimer(Some(hwnd), PREVIEW_TIMER) };
    // SAFETY: the menu is destroyed exactly once, here.
    let _ = unsafe { DestroyMenu(menu) };
    // SAFETY: WM_NULL has no effect; posting it makes the menu close properly on the next click.
    let _ = unsafe { PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0)) };
    // Zero means no item was chosen, which dispatch_id ignores.
    dispatch_id(chosen.0 as u32);
}

/// The tone a menu highlight rests on, read from the `WM_MENUSELECT` word `wparam`: the low word is
/// the item identifier and the high word its flags. Returns `None` when the menu closed (flags
/// `0xFFFF`), when the item opens a submenu, is a separator or is greyed out, and when the item is
/// not a tone choice.
fn previewed_tone(wparam: usize) -> Option<Tone> {
    let id = (wparam & 0xFFFF) as u32;
    let flags = ((wparam >> 16) & 0xFFFF) as u32;
    if flags == 0xFFFF {
        return None;
    }
    if flags & (MF_POPUP.0 | MF_SEPARATOR.0 | MF_GRAYED.0) != 0 {
        return None;
    }
    match menu::command_for_id(id)? {
        TrayCommand::SetTone(tone) => Some(tone),
        _ => None,
    }
}

/// The window procedure: opens the menu on a tray click, previews a tone the highlight rests on and
/// runs commands from the menu.
unsafe extern "system" fn tray_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == CALLBACK_MESSAGE {
        // With version 4 callbacks the event is in the low word of lparam.
        let event = (lparam.0 as usize & 0xFFFF) as u32;
        if matches!(event, WM_LBUTTONUP | WM_RBUTTONUP | WM_CONTEXTMENU) {
            show_menu(hwnd);
        }
        return LRESULT(0);
    }
    let taskbar = TASKBAR_MESSAGE.with(|cell| cell.get());
    // Zero means no id was registered; WM_NULL is also zero and must not match.
    if taskbar != 0 && msg == taskbar {
        // Explorer was restarted and the icon is gone; add it again.
        let state = STATE.with(|cell| cell.get());
        add_icon(hwnd, &menu::tooltip(state.cards));
        return LRESULT(0);
    }
    match msg {
        WM_COMMAND => {
            dispatch_id((wparam.0 & 0xFFFF) as u32);
            LRESULT(0)
        }
        WM_MENUSELECT => {
            match previewed_tone(wparam.0) {
                Some(tone) => {
                    PENDING_PREVIEW.with(|cell| cell.set(Some(tone)));
                    // SAFETY: the window belongs to this tray; SetTimer restarts a timer that runs.
                    // A failed timer only means no preview plays.
                    let _ = unsafe { SetTimer(Some(hwnd), PREVIEW_TIMER, PREVIEW_DELAY_MS, None) };
                }
                None => {
                    PENDING_PREVIEW.with(|cell| cell.set(None));
                    // SAFETY: the timer belongs to this window; KillTimer fails harmlessly when none runs.
                    let _ = unsafe { KillTimer(Some(hwnd), PREVIEW_TIMER) };
                }
            }
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == PREVIEW_TIMER => {
            // SAFETY: the timer belongs to this window; it runs once per highlight.
            let _ = unsafe { KillTimer(Some(hwnd), PREVIEW_TIMER) };
            if let Some(tone) = PENDING_PREVIEW.with(|cell| cell.take()) {
                crate::sound::play(tone);
            }
            LRESULT(0)
        }
        WM_DESTROY => LRESULT(0),
        // SAFETY: the arguments are the ones Windows passed to this procedure.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// Registers the window class once per process.
fn register_class(instance: HMODULE) {
    static REGISTER: Once = Once::new();
    REGISTER.call_once(|| {
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(tray_proc),
            hInstance: instance.into(),
            lpszClassName: w!("ToastdeckTray"),
            ..Default::default()
        };
        // SAFETY: the class holds a static procedure and a static name. A failure makes
        // CreateWindowExW fail, which reports the error to the caller.
        unsafe { RegisterClassExW(&class) };
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::rc::Rc;
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::Shell::{Shell_NotifyIconGetRect, NOTIFYICONIDENTIFIER};
    use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_COMMAND};

    use crate::model::CaptureAccess;
    use crate::overlay::layout::Corner;
    use crate::settings::{CardDuration, Settings};
    use crate::tray::menu::{self, MenuState, TrayCommand};

    #[test]
    fn tip_units_is_nul_terminated_and_cut() {
        let text = "a".repeat(300);
        let units = tip_units(&text);
        assert!(units[..127].iter().all(|&unit| unit == u16::from(b'a')));
        assert_eq!(units[127], 0);
    }

    #[test]
    fn tip_units_copies_short_text() {
        let units = tip_units("toastdeck - 2 notifications");
        let text = String::from_utf16(&units[..27]).expect("valid UTF-16");
        assert_eq!(text, "toastdeck - 2 notifications");
        assert!(units[27..].iter().all(|&unit| unit == 0));
    }

    /// The `wparam` of a `WM_MENUSELECT` for item `id` with `flags` in the high word.
    fn select(id: u32, flags: u32) -> usize {
        ((flags as usize) << 16) | id as usize
    }

    #[test]
    fn previewed_tone_is_the_tone_under_an_ordinary_highlight() {
        assert_eq!(
            previewed_tone(select(menu::ID_TONE_BASE, 0)),
            Some(Tone::ALL[0])
        );
    }

    #[test]
    fn previewed_tone_ignores_the_checked_flag() {
        assert_eq!(
            previewed_tone(select(menu::ID_TONE_BASE, MF_CHECKED.0)),
            Some(Tone::ALL[0])
        );
    }

    #[test]
    fn previewed_tone_is_none_when_the_menu_closed() {
        assert_eq!(previewed_tone(select(menu::ID_TONE_BASE, 0xFFFF)), None);
    }

    #[test]
    fn previewed_tone_is_none_for_a_popup_item() {
        assert_eq!(previewed_tone(select(menu::ID_TONE_BASE, MF_POPUP.0)), None);
    }

    #[test]
    fn previewed_tone_is_none_for_a_greyed_item() {
        assert_eq!(
            previewed_tone(select(menu::ID_TONE_BASE, MF_GRAYED.0)),
            None
        );
    }

    #[test]
    fn previewed_tone_is_none_for_a_non_tone_id() {
        assert_eq!(previewed_tone(select(menu::ID_CLEAR_ALL, 0)), None);
    }

    #[test]
    #[ignore = "needs a desktop session"]
    fn tray_adds_and_removes_its_icon() {
        let tray = Tray::new(Box::new(|_| {})).expect("tray created");
        let identifier = NOTIFYICONIDENTIFIER {
            cbSize: std::mem::size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hWnd: HWND(tray.hwnd_value() as *mut c_void),
            uID: ICON_ID,
            ..Default::default()
        };
        // SAFETY: the identifier is a local that lives for the call.
        let rect = unsafe { Shell_NotifyIconGetRect(&identifier) }.expect("icon has a rectangle");
        assert!(rect.right > rect.left && rect.bottom > rect.top);

        drop(tray);
        // SAFETY: the identifier is a local that lives for the call.
        let gone = unsafe { Shell_NotifyIconGetRect(&identifier) };
        assert!(
            gone.is_err(),
            "the icon is removed when the tray is dropped"
        );
    }

    #[test]
    #[ignore = "needs a desktop session"]
    fn wm_command_reaches_the_callback() {
        let seen: Rc<RefCell<Vec<TrayCommand>>> = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        let tray = Tray::new(Box::new(move |command| sink.borrow_mut().push(command)))
            .expect("tray created");
        let hwnd = HWND(tray.hwnd_value() as *mut c_void);

        // SAFETY: the window belongs to the tray, which lives until the end of the test.
        unsafe {
            SendMessageW(
                hwnd,
                WM_COMMAND,
                Some(WPARAM(menu::ID_CLEAR_ALL as usize)),
                Some(LPARAM(0)),
            )
        };
        assert_eq!(*seen.borrow(), vec![TrayCommand::ClearAll]);

        // SAFETY: as above; an identifier the menu does not own must do nothing.
        unsafe { SendMessageW(hwnd, WM_COMMAND, Some(WPARAM(9999)), Some(LPARAM(0))) };
        assert_eq!(*seen.borrow(), vec![TrayCommand::ClearAll]);
    }

    #[test]
    #[ignore = "needs a desktop session"]
    fn set_state_updates_the_tooltip_without_error() {
        let mut tray = Tray::new(Box::new(|_| {})).expect("tray created");
        tray.set_state(MenuState {
            access: CaptureAccess::Allowed,
            cards: 0,
            settings: Settings::default(),
        });
        tray.set_state(MenuState {
            access: CaptureAccess::Allowed,
            cards: 3,
            settings: Settings::default(),
        });
    }

    #[test]
    #[ignore = "needs a desktop session"]
    fn wm_command_reaches_the_callback_for_a_setting() {
        let seen: Rc<RefCell<Vec<TrayCommand>>> = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        let tray = Tray::new(Box::new(move |command| sink.borrow_mut().push(command)))
            .expect("tray created");
        let hwnd = HWND(tray.hwnd_value() as *mut c_void);

        for (id, expected) in [
            (menu::ID_SOUND, TrayCommand::ToggleSound),
            (
                menu::ID_DURATION_BASE + 1,
                TrayCommand::SetDuration(CardDuration::Seconds30),
            ),
            (menu::ID_CORNER_BASE, TrayCommand::SetCorner(Corner::ALL[0])),
        ] {
            // SAFETY: the window belongs to the tray, which lives until the end of the test.
            unsafe { SendMessageW(hwnd, WM_COMMAND, Some(WPARAM(id as usize)), Some(LPARAM(0))) };
            assert_eq!(seen.borrow().last(), Some(&expected), "id {id}");
        }
    }
}
