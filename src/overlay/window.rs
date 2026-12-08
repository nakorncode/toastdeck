//! The overlay window: a transparent topmost window that draws the stacked cards.
//!
//! The window knows nothing about the deck or the mailbox. It draws the toasts it is given,
//! reports what the pointer and the system did as [`UiMessage`] values, and leaves the rest to
//! the handler installed with [`set_handler`].

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::Once;
use std::time::Instant;

use windows::core::{w, BOOL};
use windows::Win32::Foundation::{
    COLORREF, HMODULE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1DCRenderTarget, ID2D1Factory, ID2D1SolidColorBrush, ID2D1StrokeStyle,
    D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE,
    D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT,
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_MEASURING_MODE_NATURAL,
    DWRITE_PARAGRAPH_ALIGNMENT, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_METRICS, DWRITE_TRIMMING,
    DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
    AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS,
    HBITMAP, HDC, HGDIOBJ, RGBQUAD,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
    GetSystemMetrics, KillTimer, LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassExW,
    SetCursor, SetTimer, ShowWindow, SystemParametersInfoW, TranslateMessage, UpdateLayeredWindow,
    HCURSOR, HTCLIENT, IDC_ARROW, IDC_HAND, MA_NOACTIVATE, MSG, SM_CXSCREEN, SM_CYSCREEN,
    SPI_GETCLIENTAREAANIMATION, SPI_GETWORKAREA, SW_HIDE, SW_SHOWNOACTIVATE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, ULW_ALPHA, WM_APP, WM_DESTROY, WM_DISPLAYCHANGE,
    WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_SETCURSOR, WM_SETTINGCHANGE, WM_TIMER,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use super::layout::{self, line_height, CardSize, Corner, Hit};
use crate::anim::{self, Appear};
use crate::model::Toast;
use crate::theme::{self, Palette};

/// Corner radius of a card in DIPs.
const CARD_RADIUS: f32 = 12.0;
/// Width of the accent bar on the left edge of a card in DIPs.
const ACCENT_WIDTH: i32 = 3;
/// Distance of the accent bar from the card's left edge in DIPs.
const ACCENT_INSET: i32 = 4;
/// Distance of the accent bar from the card's top and bottom edges in DIPs.
const ACCENT_MARGIN: i32 = 12;
/// Space on each side of the label in the header count chip, in DIPs.
const CHIP_PAD: i32 = 12;
/// Number of shadow layers under a card or a header chip.
const SHADOW_LAYERS: i32 = 4;
/// Growth of each shadow layer on every side, per layer, in DIPs.
const SHADOW_STEP: f32 = 1.5;
/// Downward offset of a shadow in DIPs.
const SHADOW_OFFSET: f32 = 2.0;
/// Share of the palette shadow's alpha that each shadow layer uses.
const SHADOW_LAYER_ALPHA: f32 = 0.25;
/// Width of the card border in DIPs.
const BORDER_WIDTH: f32 = 1.0;
/// Font size of the "Clear all" label in points.
const BUTTON_FONT: f32 = 12.0;
/// Font size of the close glyph in points.
const CLOSE_FONT: f32 = 16.0;
/// Text of the "Clear all" button.
const CLEAR_LABEL: &str = "Clear all";
/// Text of the close button.
const CLOSE_GLYPH: &str = "\u{00D7}";
/// Font family of every text in the overlay.
const FONT_FAMILY: windows::core::PCWSTR = w!("Segoe UI");

/// WM_MOUSELEAVE (0x02A3). It lives in the controls module, which this crate does not import.
const WM_MOUSELEAVE: u32 = 0x02A3;

/// Id of the one-second timer that delivers [`UiMessage::Tick`].
const TIMER_ID: usize = 1;

/// Interval of the timer in milliseconds.
const TIMER_INTERVAL_MS: u32 = 1000;

/// Id of the frame timer that delivers [`UiMessage::Frame`] while a card is appearing.
const FRAME_TIMER_ID: usize = 2;

/// Interval of the frame timer in milliseconds.
const FRAME_INTERVAL_MS: u32 = 15;

/// The look of a card that has finished appearing: opaque, in its place.
const FINISHED: anim::Frame = anim::Frame {
    opacity: 1.0,
    offset_x: 0.0,
};

/// Something the window reported to the handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiMessage {
    /// Another thread asked the UI thread to look at its queues.
    Wake,
    /// The pointer moved over the window; coordinates are client pixels.
    MouseMove {
        /// Client x in pixels.
        x: i32,
        /// Client y in pixels.
        y: i32,
    },
    /// The pointer left the window.
    MouseLeave,
    /// The left button was released over the window; coordinates are client pixels.
    Click {
        /// Client x in pixels.
        x: i32,
        /// Client y in pixels.
        y: i32,
    },
    /// The display or a system setting changed, so the layout may need measuring again.
    DisplayChanged,
    /// The one-second timer started by [`Overlay::set_timer`] fired.
    Tick,
    /// The frame timer that a render started while a card was appearing fired; the handler
    /// should render again, which moves the card on or stops the timer.
    Frame,
}

/// A handle that lets another thread wake the UI thread that owns the overlay.
#[derive(Clone, Copy)]
pub struct WakeHandle {
    /// The window handle as a plain number, so the handle is `Send` and `Sync`.
    hwnd: isize,
}

impl WakeHandle {
    /// Posts a wake message to the window. A failure is ignored: the next message wakes it anyway.
    pub fn wake(&self) {
        let hwnd = HWND(self.hwnd as *mut c_void);
        // SAFETY: PostMessageW only queues a message; the handle is checked by Windows.
        let _ = unsafe { PostMessageW(Some(hwnd), WM_APP, WPARAM(0), LPARAM(0)) };
    }
}

/// The overlay window and everything needed to draw it.
pub struct Overlay {
    /// The window handle; the window is destroyed when the overlay is dropped.
    hwnd: HWND,
    /// The screen corner the window sits in.
    corner: Corner,
    /// The DPI scale of the window: pixels per DIP.
    scale: f32,
    /// The picture of the last render, or `None` when nothing is shown.
    layout: Option<layout::Layout>,
    /// The drawing objects; they do not depend on the window.
    drawing: Drawing,
    /// The palette the next render draws with.
    palette: &'static Palette,
    /// Whether the tick timer is running.
    timer: bool,
    /// The cards that are on screen and when each one started to appear.
    appear: Appear,
    /// Whether the frame timer is running; it runs only while a card is appearing.
    frame_timer: bool,
}

impl Overlay {
    /// Creates the hidden overlay window and its drawing resources, drawing with the dark palette.
    pub fn new(corner: Corner) -> windows::core::Result<Overlay> {
        // The drawing objects come first: if one fails, no window has been created yet.
        let drawing = Drawing::new(&theme::DARK)?;
        // SAFETY: GetModuleHandleW with no name returns the handle of this executable.
        let instance = unsafe { GetModuleHandleW(None)? };
        register_class(instance);
        // SAFETY: every string is a static wide literal and no pointer outlives the call.
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("ToastdeckOverlay"),
                w!("toastdeck overlay"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(instance.into()),
                None,
            )?
        };
        Ok(Overlay {
            hwnd,
            corner,
            scale: 1.0,
            layout: None,
            drawing,
            palette: &theme::DARK,
            timer: false,
            appear: Appear::default(),
            frame_timer: false,
        })
    }

    /// Returns a handle that other threads use to wake this window.
    pub fn wake_handle(&self) -> WakeHandle {
        WakeHandle {
            hwnd: self.hwnd.0 as isize,
        }
    }

    /// Returns the screen corner the window sits in.
    pub fn corner(&self) -> Corner {
        self.corner
    }

    /// Draws `toasts` (oldest first) with `hover` highlighted, and shows the window; with no
    /// toasts the window is hidden. A card that was not drawn before fades and slides in, unless
    /// Windows turns client-area animations off. A failed draw is skipped and the previous picture
    /// stays.
    pub fn render(&mut self, toasts: &[Toast], hover: Option<Hit>) {
        // The cursor the next WM_SETCURSOR or WM_MOUSEMOVE sets follows this hover.
        HAND_WANTED.with(|wanted| wanted.set(wants_hand(hover)));
        let now = Instant::now();
        let ids: Vec<&str> = toasts.iter().map(|toast| toast.id.as_str()).collect();
        self.appear.sync(&ids, now, animations_enabled());
        if toasts.is_empty() {
            self.layout = None;
            // SAFETY: the window handle belongs to this overlay for its whole life.
            let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
        } else if self.paint(toasts, hover, now).is_err() {
            // The picture on screen no longer matches the deck, so clicks must not act on it.
            self.layout = None;
        }
        // The timer stops only in a render that sees no card appearing, and that render draws
        // every card in its final place. A frame that the handler dropped is covered by the next one.
        self.set_frame_timer(self.appear.is_active(now));
    }

    /// Starts or stops the one-second timer that delivers [`UiMessage::Tick`]. Calling it with
    /// the state the timer is already in does nothing; a failure is ignored.
    pub fn set_timer(&mut self, on: bool) {
        if on == self.timer {
            return;
        }
        // SAFETY: the handle belongs to this overlay; the timer takes no pointers.
        let done = if on {
            unsafe { SetTimer(Some(self.hwnd), TIMER_ID, TIMER_INTERVAL_MS, None) != 0 }
        } else {
            // SAFETY: as above.
            unsafe { KillTimer(Some(self.hwnd), TIMER_ID).is_ok() }
        };
        // A failure leaves the flag unchanged, so a later call tries again.
        if done {
            self.timer = on;
        }
    }

    /// Starts or stops the frame timer that delivers [`UiMessage::Frame`]. Calling it with the
    /// state the timer is already in does nothing; a failure is ignored and tried again later.
    fn set_frame_timer(&mut self, on: bool) {
        if on == self.frame_timer {
            return;
        }
        // SAFETY: the handle belongs to this overlay; the timer takes no pointers.
        let done = if on {
            unsafe { SetTimer(Some(self.hwnd), FRAME_TIMER_ID, FRAME_INTERVAL_MS, None) != 0 }
        } else {
            // SAFETY: as above.
            unsafe { KillTimer(Some(self.hwnd), FRAME_TIMER_ID).is_ok() }
        };
        if done {
            self.frame_timer = on;
        }
    }

    /// Sets the corner the next [`Overlay::render`] places the window in. It does not redraw.
    pub fn set_corner(&mut self, corner: Corner) {
        self.corner = corner;
    }

    /// Sets the palette the next [`Overlay::render`] draws with. It does not redraw.
    pub fn set_palette(&mut self, palette: &'static Palette) {
        self.palette = palette;
    }

    /// Finds what is at the client pixel (`x`, `y`) of the last render.
    pub fn hit_test(&self, x: i32, y: i32) -> Option<Hit> {
        // Pixels to DIPs; the flooring keeps a point on the same DIP it was drawn on.
        let dip_x = (x as f32 / self.scale).floor() as i32;
        let dip_y = (y as f32 / self.scale).floor() as i32;
        self.layout.as_ref()?.hit_test(dip_x, dip_y)
    }

    /// Measures, lays out, draws and shows the cards for `toasts`.
    fn paint(
        &mut self,
        toasts: &[Toast],
        hover: Option<Hit>,
        now: Instant,
    ) -> windows::core::Result<()> {
        // SAFETY: GetDpiForWindow only reads the window's DPI.
        let scale = dpi_scale(unsafe { GetDpiForWindow(self.hwnd) });
        let work = work_area();
        // The work area is in pixels; the layout works in DIPs, so convert before subtracting.
        let max_height = (work.height as f32 / scale) as i32 - 2 * layout::MARGIN;

        let texts = toasts
            .iter()
            .map(|toast| self.drawing.card_text(toast))
            .collect::<windows::core::Result<Vec<CardText>>>()?;
        let sizes: Vec<CardSize> = texts.iter().map(|text| text.size).collect();
        let picture = layout::stack(&sizes, self.corner, max_height);
        // Cards slide in from the screen edge of the corner, so the left corners come from the left.
        let from_left = matches!(self.corner, Corner::TopLeft | Corner::BottomLeft);
        let frames: Vec<anim::Frame> = toasts
            .iter()
            .map(|toast| self.appear.frame(&toast.id, now, from_left))
            .collect();

        let width = layout::scaled(picture.width, scale);
        let height = layout::scaled(picture.height, scale);
        let margin = layout::scaled(layout::MARGIN, scale);
        let (x, y) = layout::window_origin(self.corner, work, width, height, margin);

        self.drawing.apply_palette(self.palette)?;
        let canvas = Canvas::new(width, height)?;
        // SAFETY: the target is a DC render target created by this overlay; its DPI is set
        // before the bind and the calls below are paired with BeginDraw and EndDraw.
        unsafe {
            self.drawing.target.SetDpi(96.0 * scale, 96.0 * scale);
            self.drawing.target.BindDC(
                canvas.memory,
                &RECT {
                    left: 0,
                    top: 0,
                    right: width,
                    bottom: height,
                },
            )?;
            self.drawing.target.BeginDraw();
        }
        self.drawing.draw(&picture, &texts, hover, &frames);
        // EndDraw is always called after BeginDraw, even when the drawing reported nothing.
        // SAFETY: EndDraw pairs with the BeginDraw above and takes no tags.
        unsafe { self.drawing.target.EndDraw(None, None)? };

        canvas.present(self.hwnd, x, y, width, height)?;
        self.scale = scale;
        self.layout = Some(picture);
        Ok(())
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        if self.timer {
            // SAFETY: the handle belongs to this overlay; a failure is ignored because the window
            // is destroyed right after and takes its timers with it.
            let _ = unsafe { KillTimer(Some(self.hwnd), TIMER_ID) };
        }
        if self.frame_timer {
            // SAFETY: the handle belongs to this overlay; a failure is ignored because the window
            // is destroyed right after and takes its timers with it.
            let _ = unsafe { KillTimer(Some(self.hwnd), FRAME_TIMER_ID) };
        }
        // SAFETY: the window was created by this overlay on this thread and is destroyed once.
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

/// Installs the handler that receives [`UiMessage`] values on this thread.
///
/// The handler is ignored when it is set from inside a message, because the slot is busy then.
pub fn set_handler(handler: Box<dyn FnMut(UiMessage)>) {
    HANDLER.with(|slot| {
        if let Ok(mut slot) = slot.try_borrow_mut() {
            *slot = Some(handler);
        }
    });
}

/// Runs the message loop until `WM_QUIT` and returns its exit code.
pub fn run_message_loop() -> i32 {
    let mut message = MSG::default();
    loop {
        // SAFETY: GetMessageW writes only into the local MSG.
        let got = unsafe { GetMessageW(&mut message, None, 0, 0) }.0;
        match got {
            // WM_QUIT: wParam carries the exit code given to PostQuitMessage.
            0 => return message.wParam.0 as i32,
            // GetMessageW failed.
            -1 => return -1,
            _ => {
                // SAFETY: the message was just returned by GetMessageW on this thread.
                unsafe {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
    }
}

/// Asks the message loop of this thread to stop.
pub fn quit() {
    // SAFETY: PostQuitMessage takes no pointers.
    unsafe { PostQuitMessage(0) };
}

/// The DPI scale for a window DPI: `dpi / 96`, where 0 (unknown) counts as 96.
pub fn dpi_scale(dpi: u32) -> f32 {
    if dpi == 0 {
        1.0
    } else {
        dpi as f32 / 96.0
    }
}

/// The client pixel (x, y) carried in a mouse message's `lparam`, with signed 16-bit halves.
pub fn point_from_lparam(lparam: isize) -> (i32, i32) {
    let x = (lparam & 0xFFFF) as u16 as i16 as i32;
    let y = ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

/// The callback that receives the messages of one thread's window.
type Handler = Box<dyn FnMut(UiMessage)>;

thread_local! {
    /// The handler of this thread's window messages.
    static HANDLER: RefCell<Option<Handler>> = const { RefCell::new(None) };
    /// Whether the last render wants the hand cursor; otherwise the arrow.
    static HAND_WANTED: Cell<bool> = const { Cell::new(false) };
}

/// Whether a pointer over `hover` wants the hand cursor: the "Clear all" button and the close
/// buttons do. A card body and the empty space keep the arrow.
fn wants_hand(hover: Option<Hit>) -> bool {
    matches!(hover, Some(Hit::ClearAll) | Some(Hit::Close(_)))
}

/// Sets the cursor that the last render wanted, the hand or the arrow. Call it only from the
/// window procedure.
fn apply_wanted_cursor() {
    let name = if HAND_WANTED.with(Cell::get) {
        IDC_HAND
    } else {
        IDC_ARROW
    };
    // SAFETY: the name is a system cursor constant; no instance is given and no pointer is kept.
    if let Ok(cursor) = unsafe { LoadCursorW(None, name) } {
        // SAFETY: SetCursor takes a cursor handle and changes only the cursor of this thread.
        unsafe { SetCursor(Some(cursor)) };
    }
}

/// Passes a message to the handler on this thread, unless the handler is already running.
fn deliver(message: UiMessage) {
    HANDLER.with(|slot| {
        // A message that arrives while the handler runs finds the slot busy and is ignored.
        if let Ok(mut slot) = slot.try_borrow_mut() {
            if let Some(handler) = slot.as_mut() {
                handler(message);
            }
        }
    });
}

/// The window procedure: turns the messages the overlay cares about into [`UiMessage`] values.
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let message = match msg {
        WM_APP => UiMessage::Wake,
        WM_MOUSEMOVE => {
            // Ask for WM_MOUSELEAVE; a failure only loses the leave message.
            let mut tracking = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            // SAFETY: the tracking struct is a local that lives for the call.
            let _ = unsafe { TrackMouseEvent(&mut tracking) };
            let (x, y) = point_from_lparam(lparam.0);
            UiMessage::MouseMove { x, y }
        }
        WM_MOUSELEAVE => UiMessage::MouseLeave,
        WM_LBUTTONUP => {
            let (x, y) = point_from_lparam(lparam.0);
            UiMessage::Click { x, y }
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => UiMessage::DisplayChanged,
        WM_TIMER if wparam.0 == TIMER_ID => UiMessage::Tick,
        WM_TIMER if wparam.0 == FRAME_TIMER_ID => UiMessage::Frame,
        // The window was closed from outside (WM_CLOSE reaches here through DefWindowProcW),
        // so end the message loop and let the process exit.
        WM_DESTROY => {
            quit();
            return LRESULT(0);
        }
        // The overlay must never take focus when the pointer clicks it.
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        // Over the client area the overlay chooses the cursor; other hit areas keep the default.
        WM_SETCURSOR if (lparam.0 & 0xFFFF) as u32 == HTCLIENT => {
            apply_wanted_cursor();
            return LRESULT(1);
        }
        // SAFETY: the arguments are the ones Windows passed to this procedure.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    };
    deliver(message);
    if matches!(msg, WM_MOUSEMOVE | WM_LBUTTONUP) {
        // The handler's render has chosen the cursor for this pointer position, so set it now. A
        // click can move the cards under a still pointer, which sends no WM_SETCURSOR.
        apply_wanted_cursor();
    }
    LRESULT(0)
}

/// Whether Windows allows animations in client areas (`SPI_GETCLIENTAREAANIMATION`). The flag
/// starts as allowed, so a failed read keeps the Windows default.
fn animations_enabled() -> bool {
    let mut enabled = BOOL(1);
    // SAFETY: the buffer is a BOOL that lives for the call, which is the size this action expects.
    let _ = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut enabled as *mut BOOL as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    enabled.as_bool()
}

/// Registers the window class once per process.
fn register_class(instance: HMODULE) {
    static REGISTER: Once = Once::new();
    REGISTER.call_once(|| {
        // SAFETY: IDC_ARROW is a system cursor named by a constant; no instance is given.
        // A failed load leaves the class without a cursor, which Windows accepts.
        let arrow =
            unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or(HCURSOR(std::ptr::null_mut()));
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            hCursor: arrow,
            lpszClassName: w!("ToastdeckOverlay"),
            ..Default::default()
        };
        // SAFETY: the class holds a static procedure and a static name. A failure makes
        // CreateWindowExW fail, which reports the error to the caller.
        unsafe { RegisterClassExW(&class) };
    });
}

/// The work area of the primary monitor in pixels, excluding the taskbar.
fn work_area() -> layout::Rect {
    let mut area = RECT::default();
    // SAFETY: the buffer is a RECT that lives for the call and has the size SPI_GETWORKAREA expects.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut area as *mut RECT as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if read.is_ok() {
        layout::Rect {
            left: area.left,
            top: area.top,
            width: area.right - area.left,
            height: area.bottom - area.top,
        }
    } else {
        // SAFETY: GetSystemMetrics only reads a number.
        let (width, height) =
            unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        layout::Rect {
            left: 0,
            top: 0,
            width,
            height,
        }
    }
}

/// Converts a layout rectangle to the Direct2D form.
fn d2d(rect: layout::Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: rect.left as f32,
        top: rect.top as f32,
        right: (rect.left + rect.width) as f32,
        bottom: (rect.top + rect.height) as f32,
    }
}

/// Text of a card, already converted for drawing, with the heights its lines take.
struct CardText {
    /// The sender line, as UTF-16; empty when absent.
    caption: Vec<u16>,
    /// The title line, as UTF-16; empty when absent.
    title: Vec<u16>,
    /// The body text, as UTF-16; empty when absent.
    body: Vec<u16>,
    /// The measured heights of the three lines.
    size: CardSize,
}

/// The solid brushes the overlay draws with, made from one palette.
struct Brushes {
    /// Fill of a card.
    card: ID2D1SolidColorBrush,
    /// Fill of a card under the pointer.
    card_hover: ID2D1SolidColorBrush,
    /// Border of a card.
    border: ID2D1SolidColorBrush,
    /// Accent bar on the left edge of a card.
    accent: ID2D1SolidColorBrush,
    /// Main text.
    text: ID2D1SolidColorBrush,
    /// Sender line.
    muted: ID2D1SolidColorBrush,
    /// Fill of the "Clear all" button under the pointer.
    button_hover: ID2D1SolidColorBrush,
    /// Disc behind a close glyph under the pointer.
    close_hover: ID2D1SolidColorBrush,
    /// One shadow layer: the palette shadow at `SHADOW_LAYER_ALPHA` of its alpha.
    shadow: ID2D1SolidColorBrush,
}

impl Brushes {
    /// Creates every brush from `palette`.
    fn new(target: &ID2D1DCRenderTarget, palette: &Palette) -> windows::core::Result<Brushes> {
        let [red, green, blue, alpha] = palette.shadow;
        Ok(Brushes {
            card: solid(target, palette.card)?,
            card_hover: solid(target, palette.card_hover)?,
            border: solid(target, palette.border)?,
            accent: solid(target, palette.accent)?,
            text: solid(target, palette.text)?,
            muted: solid(target, palette.muted)?,
            button_hover: solid(target, palette.button_hover)?,
            close_hover: solid(target, palette.close_hover)?,
            shadow: solid(target, [red, green, blue, alpha * SHADOW_LAYER_ALPHA])?,
        })
    }
}

impl Brushes {
    /// Sets the opacity of every brush; a brush paints with its colour's alpha times this value.
    fn set_opacity(&self, opacity: f32) {
        let brushes = [
            &self.card,
            &self.card_hover,
            &self.border,
            &self.accent,
            &self.text,
            &self.muted,
            &self.button_hover,
            &self.close_hover,
            &self.shadow,
        ];
        for brush in brushes {
            // SAFETY: the brush belongs to this drawing and the value is a plain number.
            unsafe { brush.SetOpacity(opacity) };
        }
    }
}

/// The Direct2D and DirectWrite objects that draw the window.
struct Drawing {
    /// The render target that draws into a memory DC.
    target: ID2D1DCRenderTarget,
    /// The DirectWrite factory used for measuring and trimming text.
    dwrite: IDWriteFactory,
    /// The palette the brushes were made from.
    palette: &'static Palette,
    /// The brushes.
    brushes: Brushes,
    /// Horizontal shift in DIPs applied to every rectangle and text box drawn; zero except while a
    /// card is appearing.
    shift: Cell<f32>,
    /// Sender line format.
    caption: IDWriteTextFormat,
    /// Title format: bold, one line.
    title: IDWriteTextFormat,
    /// Body format: wrapped, trimmed.
    body: IDWriteTextFormat,
    /// Button label format: centred.
    button: IDWriteTextFormat,
    /// Close glyph format: centred.
    close: IDWriteTextFormat,
}

impl Drawing {
    /// Creates the render target, the brushes made from `palette`, and the text formats.
    fn new(palette: &'static Palette) -> windows::core::Result<Drawing> {
        let factory: ID2D1Factory =
            // SAFETY: no pointers are passed; the factory is single threaded and stays here.
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
        let props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            usage: D2D1_RENDER_TARGET_USAGE_NONE,
            minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
        };
        // SAFETY: the properties are a local struct that lives for the call.
        let target = unsafe { factory.CreateDCRenderTarget(&props)? };
        // SAFETY: the factory request takes no pointers.
        let dwrite: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? };

        let brushes = Brushes::new(&target, palette)?;

        let caption = text_format(&dwrite, layout::CAPTION_FONT, DWRITE_FONT_WEIGHT_NORMAL)?;
        single_line(&dwrite, &caption)?;
        let title = text_format(&dwrite, layout::TITLE_FONT, DWRITE_FONT_WEIGHT_BOLD)?;
        single_line(&dwrite, &title)?;
        let body = text_format(&dwrite, layout::BODY_FONT, DWRITE_FONT_WEIGHT_NORMAL)?;
        ellipsis(&dwrite, &body)?;
        let button = text_format(&dwrite, BUTTON_FONT, DWRITE_FONT_WEIGHT_NORMAL)?;
        align(
            &button,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        )?;
        single_line(&dwrite, &button)?;
        let close = text_format(&dwrite, CLOSE_FONT, DWRITE_FONT_WEIGHT_NORMAL)?;
        align(
            &close,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        )?;
        single_line(&dwrite, &close)?;

        Ok(Drawing {
            target,
            shift: Cell::new(0.0),
            dwrite,
            palette,
            brushes,
            caption,
            title,
            body,
            button,
            close,
        })
    }

    /// Rebuilds the brushes when `palette` is not the one they were made from.
    fn apply_palette(&mut self, palette: &'static Palette) -> windows::core::Result<()> {
        if self.palette == palette {
            return Ok(());
        }
        self.brushes = Brushes::new(&self.target, palette)?;
        self.palette = palette;
        Ok(())
    }

    /// Converts a toast to card text and measures its lines.
    fn card_text(&self, toast: &Toast) -> windows::core::Result<CardText> {
        let width = layout::text_width() as f32;
        let caption = one_line(toast.app_name.as_deref().unwrap_or(""));
        let title = one_line(&toast.title);
        let body = toast.body.trim();
        let caption_height = self.measure(
            &wide(&caption),
            &self.caption,
            width,
            line_height(layout::CAPTION_FONT),
        )?;
        let title_height = self.measure(
            &wide(&title),
            &self.title,
            width,
            line_height(layout::TITLE_FONT),
        )?;
        let body_height = self.measure(
            &wide(body),
            &self.body,
            width,
            line_height(layout::BODY_FONT) * layout::BODY_LINES,
        )?;
        Ok(CardText {
            caption: wide(&caption),
            title: wide(&title),
            body: wide(body),
            size: CardSize {
                caption: caption_height,
                title: title_height,
                body: body_height,
            },
        })
    }

    /// The height of `text` in DIPs, capped at `max_height`; zero for empty text.
    fn measure(
        &self,
        text: &[u16],
        format: &IDWriteTextFormat,
        width: f32,
        max_height: f32,
    ) -> windows::core::Result<f32> {
        if text.is_empty() {
            return Ok(0.0);
        }
        // SAFETY: the text slice and the format are valid for the call.
        let text_layout = unsafe {
            self.dwrite
                .CreateTextLayout(text, format, width, max_height)?
        };
        let mut metrics = DWRITE_TEXT_METRICS::default();
        // SAFETY: the metrics struct is a local that lives for the call.
        unsafe { text_layout.GetMetrics(&mut metrics)? };
        Ok(metrics.height.min(max_height))
    }

    /// Draws the header, the "Clear all" button and every visible card.
    fn draw(
        &self,
        picture: &layout::Layout,
        texts: &[CardText],
        hover: Option<Hit>,
        frames: &[anim::Frame],
    ) {
        // SAFETY: called between BeginDraw and EndDraw; the colour is a local value.
        unsafe {
            self.target.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));
        }

        if let (Some(header), Some(clear)) = (picture.header, picture.clear) {
            let label = wide(&header_text(texts.len()));
            // The count chip hugs its text; the row between the two chips stays transparent.
            let room = clear.left - header.left - layout::GAP;
            let width = self
                .label_width(&label, room as f32)
                .map_or(room, |width| width.ceil() as i32 + 2 * CHIP_PAD);
            let count = layout::Rect {
                width: width.min(room),
                ..header
            };
            self.chip(count, &label, &self.brushes.card, &self.brushes.muted);
            let fill = if hover == Some(Hit::ClearAll) {
                &self.brushes.button_hover
            } else {
                &self.brushes.card
            };
            self.chip(clear, &wide(CLEAR_LABEL), fill, &self.brushes.text);
        }

        let glyph = wide(CLOSE_GLYPH);
        for &(index, rect) in &picture.cards {
            let Some(text) = texts.get(index) else {
                continue;
            };
            self.set_card_frame(frames.get(index).copied().unwrap_or(FINISHED));
            let hovered = matches!(hover, Some(Hit::Card(i)) | Some(Hit::Close(i)) if i == index);
            let fill = if hovered {
                &self.brushes.card_hover
            } else {
                &self.brushes.card
            };
            self.shadow(rect, CARD_RADIUS);
            self.fill(rect, CARD_RADIUS, fill);
            self.outline(rect, CARD_RADIUS, &self.brushes.border);
            self.accent(rect);

            let left = (rect.left + layout::CARD_PAD + layout::ACCENT_ROOM) as f32;
            let mut top = (rect.top + layout::CARD_PAD) as f32;
            let width = layout::text_width() as f32;
            let lines = [
                (
                    &text.caption,
                    &self.caption,
                    &self.brushes.muted,
                    line_height(layout::CAPTION_FONT),
                    text.size.caption,
                ),
                (
                    &text.title,
                    &self.title,
                    &self.brushes.text,
                    line_height(layout::TITLE_FONT),
                    text.size.title,
                ),
                (
                    &text.body,
                    &self.body,
                    &self.brushes.text,
                    line_height(layout::BODY_FONT) * layout::BODY_LINES,
                    text.size.body,
                ),
            ];
            for (line, format, brush, box_height, height) in lines {
                if height <= 0.0 {
                    continue;
                }
                // The box is as tall as the largest allowed lines, so trimming happens inside
                // the box; the card advances by the measured height.
                let bounds = D2D_RECT_F {
                    left,
                    top,
                    right: left + width,
                    bottom: top + box_height,
                };
                self.text(line, format, bounds, brush);
                top += height + layout::LINE_GAP as f32;
            }

            let close = layout::close_rect(rect);
            if hover == Some(Hit::Close(index)) {
                let radius = layout::CLOSE_SIZE as f32 / 2.0;
                self.fill(close, radius, &self.brushes.close_hover);
            }
            self.text(&glyph, &self.close, d2d(close), &self.brushes.text);
            self.set_card_frame(FINISHED);
        }
    }

    /// Moves and fades what is drawn after this call, until the next call: the horizontal offset
    /// shifts every rectangle and text box, and the opacity applies to every brush.
    fn set_card_frame(&self, frame: anim::Frame) {
        self.shift.set(frame.offset_x);
        self.brushes.set_opacity(frame.opacity);
    }

    /// Moves a rectangle by the current horizontal shift.
    fn shifted(&self, mut bounds: D2D_RECT_F) -> D2D_RECT_F {
        bounds.left += self.shift.get();
        bounds.right += self.shift.get();
        bounds
    }

    /// Draws a soft shadow under a rounded rectangle: `SHADOW_LAYERS` rounded rectangles, each
    /// growing by `SHADOW_STEP` per layer and sitting `SHADOW_OFFSET` lower, drawn smallest first.
    fn shadow(&self, rect: layout::Rect, radius: f32) {
        for layer in 1..=SHADOW_LAYERS {
            let grow = SHADOW_STEP * layer as f32;
            let mut bounds = self.shifted(d2d(rect));
            bounds.left -= grow;
            bounds.right += grow;
            bounds.top += SHADOW_OFFSET - grow;
            bounds.bottom += SHADOW_OFFSET + grow;
            let rounded = D2D1_ROUNDED_RECT {
                rect: bounds,
                radiusX: radius + grow,
                radiusY: radius + grow,
            };
            // SAFETY: called between BeginDraw and EndDraw; the rounded rectangle is a local.
            unsafe {
                self.target
                    .FillRoundedRectangle(&rounded, &self.brushes.shadow)
            };
        }
    }

    /// Draws a pill-shaped chip of the header row with its label centred in it.
    fn chip(
        &self,
        rect: layout::Rect,
        label: &[u16],
        fill: &ID2D1SolidColorBrush,
        ink: &ID2D1SolidColorBrush,
    ) {
        let radius = rect.height as f32 / 2.0;
        self.shadow(rect, radius);
        self.fill(rect, radius, fill);
        self.outline(rect, radius, &self.brushes.border);
        self.text(label, &self.button, d2d(rect), ink);
    }

    /// The width in DIPs of `label` in the chip format, at most `max_width`.
    fn label_width(&self, label: &[u16], max_width: f32) -> windows::core::Result<f32> {
        // SAFETY: the text slice and the format are valid for the call.
        let text_layout = unsafe {
            self.dwrite.CreateTextLayout(
                label,
                &self.button,
                max_width,
                layout::HEADER_HEIGHT as f32,
            )?
        };
        let mut metrics = DWRITE_TEXT_METRICS::default();
        // SAFETY: the metrics struct is a local that lives for the call.
        unsafe { text_layout.GetMetrics(&mut metrics)? };
        Ok(metrics.width.min(max_width))
    }

    /// Draws the accent bar inside the left edge of a card, with rounded ends.
    fn accent(&self, card: layout::Rect) {
        let bar = layout::Rect {
            left: card.left + ACCENT_INSET,
            top: card.top + ACCENT_MARGIN,
            width: ACCENT_WIDTH,
            height: card.height - 2 * ACCENT_MARGIN,
        };
        self.fill(bar, ACCENT_WIDTH as f32 / 2.0, &self.brushes.accent);
    }

    /// Fills a rounded rectangle.
    fn fill(&self, rect: layout::Rect, radius: f32, brush: &ID2D1SolidColorBrush) {
        let rounded = D2D1_ROUNDED_RECT {
            rect: self.shifted(d2d(rect)),
            radiusX: radius,
            radiusY: radius,
        };
        // SAFETY: called between BeginDraw and EndDraw; the rounded rectangle is a local.
        unsafe { self.target.FillRoundedRectangle(&rounded, brush) };
    }

    /// Draws the outline of a rounded rectangle, kept inside the rectangle's bounds.
    fn outline(&self, rect: layout::Rect, radius: f32, brush: &ID2D1SolidColorBrush) {
        let inset = BORDER_WIDTH / 2.0;
        let mut bounds = self.shifted(d2d(rect));
        bounds.left += inset;
        bounds.top += inset;
        bounds.right -= inset;
        bounds.bottom -= inset;
        let rounded = D2D1_ROUNDED_RECT {
            rect: bounds,
            radiusX: radius - inset,
            radiusY: radius - inset,
        };
        // SAFETY: called between BeginDraw and EndDraw; no stroke style is used.
        unsafe {
            self.target.DrawRoundedRectangle(
                &rounded,
                brush,
                BORDER_WIDTH,
                None::<&ID2D1StrokeStyle>,
            )
        };
    }

    /// Draws one text run inside `bounds`.
    fn text(
        &self,
        text: &[u16],
        format: &IDWriteTextFormat,
        bounds: D2D_RECT_F,
        brush: &ID2D1SolidColorBrush,
    ) {
        let bounds = self.shifted(bounds);
        // SAFETY: called between BeginDraw and EndDraw; the text and the rectangle are valid
        // for the call. Grayscale text is used because the target is a transparent bitmap.
        unsafe {
            self.target.DrawText(
                text,
                format,
                &bounds,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            )
        };
    }
}

/// A memory DC with a 32-bit top-down bitmap selected into it. Dropping it releases every GDI
/// object it holds, on every path.
struct Canvas {
    /// The screen DC, used to present the bitmap.
    screen: HDC,
    /// The memory DC the render target draws into.
    memory: HDC,
    /// The bitmap selected into the memory DC, once created.
    bitmap: Option<HBITMAP>,
    /// The object the memory DC held before the bitmap was selected, once selected.
    previous: Option<HGDIOBJ>,
}

impl Canvas {
    /// Creates a `width` by `height` pixel canvas with an alpha channel.
    fn new(width: i32, height: i32) -> windows::core::Result<Canvas> {
        // SAFETY: GetDC(None) returns the screen DC, released by Drop.
        let screen = unsafe { GetDC(None) };
        let mut canvas = Canvas {
            screen,
            memory: HDC::default(),
            bitmap: None,
            previous: None,
        };
        if screen.0.is_null() {
            return Err(windows::core::Error::from_win32());
        }
        // SAFETY: the screen DC is valid; the memory DC is released by Drop.
        canvas.memory = unsafe { CreateCompatibleDC(Some(screen)) };
        if canvas.memory.0.is_null() {
            return Err(windows::core::Error::from_win32());
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // A negative height makes the rows run top-down.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            bmiColors: [RGBQUAD::default(); 1],
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        // SAFETY: Windows allocates the pixels and writes their address into `bits`; the
        // bitmap is deleted by Drop after the memory DC lets go of it.
        let bitmap = unsafe {
            CreateDIBSection(
                Some(canvas.memory),
                &info,
                DIB_RGB_COLORS,
                &mut bits,
                None,
                0,
            )?
        };
        canvas.bitmap = Some(bitmap);
        // SAFETY: the memory DC and the bitmap are both valid here.
        let previous = unsafe { SelectObject(canvas.memory, bitmap.into()) };
        if previous.0.is_null() {
            return Err(windows::core::Error::from_win32());
        }
        canvas.previous = Some(previous);
        Ok(canvas)
    }

    /// Places the bitmap on screen at (`x`, `y`) with per-pixel alpha, and shows the window
    /// without taking focus.
    fn present(
        &self,
        hwnd: HWND,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> windows::core::Result<()> {
        let destination = POINT { x, y };
        let size = SIZE {
            cx: width,
            cy: height,
        };
        let source = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        // SAFETY: every pointer is a local that lives for the call; the DCs are this canvas's.
        unsafe {
            UpdateLayeredWindow(
                hwnd,
                Some(self.screen),
                Some(&destination),
                Some(&size),
                Some(self.memory),
                Some(&source),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )?
        };
        // SAFETY: the handle belongs to the overlay; the result only says whether it was visible.
        let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
        Ok(())
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: each handle is released once, in the order GDI requires: the bitmap leaves the
        // memory DC first, then the bitmap is deleted, then both DCs are released.
        unsafe {
            if let Some(previous) = self.previous.take() {
                let _ = SelectObject(self.memory, previous);
            }
            if let Some(bitmap) = self.bitmap.take() {
                let _ = DeleteObject(bitmap.into());
            }
            if !self.memory.0.is_null() {
                let _ = DeleteDC(self.memory);
            }
            if !self.screen.0.is_null() {
                let _ = ReleaseDC(None, self.screen);
            }
        }
    }
}

/// Creates a solid brush from RGBA channels.
fn solid(
    target: &ID2D1DCRenderTarget,
    colour: [f32; 4],
) -> windows::core::Result<ID2D1SolidColorBrush> {
    let color = D2D1_COLOR_F {
        r: colour[0],
        g: colour[1],
        b: colour[2],
        a: colour[3],
    };
    // SAFETY: the colour is a local value that lives for the call.
    unsafe { target.CreateSolidColorBrush(&color, None) }
}

/// Creates a text format in the overlay's font family.
fn text_format(
    dwrite: &IDWriteFactory,
    size: f32,
    weight: DWRITE_FONT_WEIGHT,
) -> windows::core::Result<IDWriteTextFormat> {
    // SAFETY: the family and locale are static strings; no pointer outlives the call.
    unsafe {
        dwrite.CreateTextFormat(
            FONT_FAMILY,
            None,
            weight,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            w!(""),
        )
    }
}

/// Sets the alignment of a text format.
fn align(
    format: &IDWriteTextFormat,
    horizontal: DWRITE_TEXT_ALIGNMENT,
    vertical: DWRITE_PARAGRAPH_ALIGNMENT,
) -> windows::core::Result<()> {
    // SAFETY: the format is a valid object owned by the caller.
    unsafe {
        format.SetTextAlignment(horizontal)?;
        format.SetParagraphAlignment(vertical)
    }
}

/// Stops a format from wrapping, so text stays on one line.
fn single_line(dwrite: &IDWriteFactory, format: &IDWriteTextFormat) -> windows::core::Result<()> {
    // SAFETY: the format is a valid object owned by the caller.
    unsafe { format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)? };
    ellipsis(dwrite, format)
}

/// Makes a format end the last visible line with an ellipsis when the text does not fit.
fn ellipsis(dwrite: &IDWriteFactory, format: &IDWriteTextFormat) -> windows::core::Result<()> {
    // SAFETY: the format is valid; the sign and the trimming struct are locals.
    unsafe {
        let sign = dwrite.CreateEllipsisTrimmingSign(format)?;
        let trimming = DWRITE_TRIMMING {
            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
            delimiter: 0,
            delimiterCount: 0,
        };
        format.SetTrimming(&trimming, &sign)
    }
}

/// Encodes text as UTF-16 for DirectWrite.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

/// Joins the words of `text` with single spaces, so a line has no line breaks.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The header text for `count` notifications.
fn header_text(count: usize) -> String {
    if count == 1 {
        "1 notification".to_string()
    } else {
        format!("{count} notifications")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::{Duration, Instant};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetCursor, GetWindowRect, IsWindowVisible, PeekMessageW, SendMessageW, PM_REMOVE,
    };

    /// Packs a signed client point into an `lparam` the way Windows does.
    fn lparam_of(x: i16, y: i16) -> isize {
        ((y as u16 as isize) << 16) | (x as u16 as isize)
    }

    fn sample_toasts() -> Vec<Toast> {
        vec![
            Toast::captured("a", "First", "The first body."),
            Toast::captured("b", "Second", "The second body."),
        ]
    }

    fn is_visible(overlay: &Overlay) -> bool {
        unsafe { IsWindowVisible(overlay.hwnd) }.as_bool()
    }

    /// Dispatches every message waiting on this thread, without blocking.
    fn pump_once() {
        let mut message = MSG::default();
        unsafe {
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }

    #[test]
    fn dpi_scale_at_96_is_one() {
        assert_eq!(dpi_scale(96), 1.0);
    }

    #[test]
    fn dpi_scale_at_144_is_one_and_a_half() {
        assert_eq!(dpi_scale(144), 1.5);
    }

    #[test]
    fn dpi_scale_of_zero_is_one() {
        assert_eq!(dpi_scale(0), 1.0);
    }

    #[test]
    fn signed_lparam_coordinates_decode_negative_values() {
        assert_eq!(point_from_lparam(lparam_of(-1, -2)), (-1, -2));
        assert_eq!(point_from_lparam(lparam_of(100, 200)), (100, 200));
        assert_eq!(point_from_lparam(lparam_of(-32768, 32767)), (-32768, 32767));
        assert_eq!(point_from_lparam(lparam_of(0, -40)), (0, -40));
    }

    #[test]
    #[ignore = "needs a desktop session"]
    fn overlay_shows_and_hides() {
        let mut overlay = Overlay::new(Corner::BottomRight).expect("overlay created");
        overlay.render(&sample_toasts(), None);
        assert!(is_visible(&overlay));
        overlay.render(&[], None);
        assert!(!is_visible(&overlay));
    }

    #[test]
    fn hand_is_wanted_for_the_buttons_only() {
        assert!(wants_hand(Some(Hit::ClearAll)));
        assert!(wants_hand(Some(Hit::Close(0))));
        assert!(wants_hand(Some(Hit::Close(3))));
        assert!(!wants_hand(Some(Hit::Card(0))));
        assert!(!wants_hand(None));
    }

    #[test]
    #[ignore = "needs a desktop session"]
    fn setcursor_shows_the_hand_over_a_close_button() {
        let mut overlay = Overlay::new(Corner::BottomRight).expect("overlay created");
        overlay.render(&sample_toasts(), Some(Hit::Close(0)));
        // SAFETY: the handle belongs to the overlay; the message carries plain values and the
        // window procedure answers it on this thread before the call returns.
        unsafe {
            SendMessageW(
                overlay.hwnd,
                WM_SETCURSOR,
                Some(WPARAM(overlay.hwnd.0 as usize)),
                Some(LPARAM(HTCLIENT as isize)),
            )
        };
        // SAFETY: GetCursor takes no arguments.
        let current = unsafe { GetCursor() };
        // SAFETY: IDC_HAND is a system cursor named by a constant; no instance is given.
        let hand = unsafe { LoadCursorW(None, IDC_HAND) }.expect("hand cursor loaded");
        assert_eq!(current.0, hand.0);
    }

    #[test]
    #[ignore = "needs a desktop session"]
    fn hit_test_finds_the_close_button() {
        let mut overlay = Overlay::new(Corner::BottomRight).expect("overlay created");
        overlay.render(&sample_toasts(), None);
        let (index, card) = overlay.layout.as_ref().expect("layout kept").cards[0];
        let close = layout::close_rect(card);
        let x = layout::scaled(close.left + close.width / 2, overlay.scale);
        let y = layout::scaled(close.top + close.height / 2, overlay.scale);
        assert_eq!(overlay.hit_test(x, y), Some(Hit::Close(index)));
    }

    /// The screen rectangle of the overlay window.
    fn window_rect(overlay: &Overlay) -> RECT {
        let mut rect = RECT::default();
        // SAFETY: the rectangle is a local that lives for the call.
        unsafe { GetWindowRect(overlay.hwnd, &mut rect) }.expect("window rect read");
        rect
    }

    #[test]
    #[ignore = "needs a desktop session"]
    fn timer_delivers_ticks() {
        let ticks = Rc::new(RefCell::new(0u32));
        let sink = Rc::clone(&ticks);
        set_handler(Box::new(move |message| {
            if message == UiMessage::Tick {
                *sink.borrow_mut() += 1;
            }
        }));
        let mut overlay = Overlay::new(Corner::BottomRight).expect("overlay created");
        overlay.set_timer(true);
        let started = Instant::now();
        while *ticks.borrow() < 2 {
            assert!(
                started.elapsed() < Duration::from_secs(3),
                "two ticks did not arrive within 3 s"
            );
            pump_once();
            std::thread::sleep(Duration::from_millis(5));
        }
        overlay.set_timer(false);
        let stopped_at = *ticks.borrow();
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(1500) {
            pump_once();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            *ticks.borrow(),
            stopped_at,
            "ticks kept arriving after set_timer(false)"
        );
    }

    #[test]
    #[ignore = "needs a desktop session"]
    fn set_corner_moves_the_window_on_the_next_render() {
        let mut overlay = Overlay::new(Corner::BottomRight).expect("overlay created");
        overlay.render(&sample_toasts(), None);
        let before = window_rect(&overlay);
        overlay.set_corner(Corner::BottomLeft);
        overlay.render(&sample_toasts(), None);
        let after = window_rect(&overlay);
        assert_ne!(after.left, before.left, "the left edge did not move");
    }

    #[test]
    #[ignore = "needs a desktop session"]
    fn animation_timer_stops_when_cards_are_still() {
        let frames = Rc::new(RefCell::new(0u32));
        let sink = Rc::clone(&frames);
        set_handler(Box::new(move |message| {
            if message == UiMessage::Frame {
                *sink.borrow_mut() += 1;
            }
        }));
        let mut overlay = Overlay::new(Corner::BottomRight).expect("overlay created");
        overlay.render(&sample_toasts(), None);
        // Redraw on every frame while the card is appearing, as the app does.
        let mut seen = 0;
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(400) {
            pump_once();
            let now_seen = *frames.borrow();
            if now_seen > seen {
                seen = now_seen;
                overlay.render(&sample_toasts(), None);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(seen > 0, "no Frame arrived while the card was appearing");
        let settled = *frames.borrow();
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(600) {
            pump_once();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            *frames.borrow(),
            settled,
            "Frame kept arriving after the cards settled"
        );
    }

    #[test]
    #[ignore = "needs a desktop session"]
    fn wake_handle_reaches_the_handler() {
        let seen: Rc<RefCell<Vec<UiMessage>>> = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        set_handler(Box::new(move |message| sink.borrow_mut().push(message)));
        let overlay = Overlay::new(Corner::BottomRight).expect("overlay created");
        overlay.wake_handle().wake();
        let started = Instant::now();
        while !seen.borrow().contains(&UiMessage::Wake) {
            assert!(
                started.elapsed() < Duration::from_secs(2),
                "the wake message did not arrive within 2 s"
            );
            pump_once();
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
