//! Encode one explicitly requested clipboard paste before queuing any of it.

use std::fmt;

/// Keep the toolkit as owner of the clipboard, including for native inputs.
/// True when `text` was handed to the toolkit; false when it was refused and
/// the clipboard is unchanged (SPEC-0002 COPY_REFUSES_NUL_AT_THE_TOOLKIT_BOUNDARY):
/// `fltk::app::copy` cuts its C string at a NUL but passes the full length,
/// and FLTK would copy the bytes past it.
pub(crate) fn copy(text: &str) -> bool {
    if text.contains('\0') {
        return false;
    }
    prepare_copy();
    fltk::app::copy(text);
    true
}

/// Moved by every CLIPBOARD write of the app (`prepare_copy`); a deferred
/// program copy held at another epoch is cancelled (SPEC-0002 §6.6 `copy_epoch`).
static COPY_EPOCH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The copy epoch a user copy moves (SPEC-0002 §6.6 `copy_epoch`), which
/// cancels a deferred program copy.
pub(crate) fn copy_epoch() -> u64 {
    COPY_EPOCH.load(std::sync::atomic::Ordering::Acquire)
}

/// A text display's own Copy, which FLTK's `Fl_Text_Display` serves itself
/// (Ctrl+C, Cmd+C on macOS, and the right-button menu's Copy): move the copy
/// epoch before FLTK writes CLIPBOARD (SPEC-0002 USER_COPY_CANCELS_A_DEFERRED_PROGRAM_COPY).
/// Call it from the display's handler, which runs before FLTK's.
pub(crate) fn prepare_display_copy(event: fltk::enums::Event) {
    use fltk::{app, enums::{Event, Key, Shortcut}};
    let copy_key = event == Event::KeyDown
        && app::event_state().intersects(Shortcut::Ctrl | Shortcut::Command)
        && app::event_key() == Key::from_char('c');
    let menu = event == Event::Push && app::event_mouse_button() == app::MouseButton::Right;
    if copy_key || menu {
        prepare_copy();
    }
}

/// The copy keys FLTK's own text fields serve themselves (`Fl_Input_`): Ctrl,
/// or Command on macOS, with C, X or Insert, and Shift+Delete. A field's
/// handler, run before FLTK's, moves the copy epoch on them
/// (SPEC-0002 USER_COPY_OUTSIDE_THE_COPY_EPOCH).
pub(crate) fn is_field_copy_key(event: fltk::enums::Event) -> bool {
    use fltk::{app, enums::{Event, Key, Shortcut}};
    let key = app::event_key();
    let state = app::event_state();
    event == Event::KeyDown
        && ((state.intersects(Shortcut::Ctrl | Shortcut::Command)
            && [Key::from_char('c'), Key::from_char('x'), Key::Insert].contains(&key))
            || (state.contains(Shortcut::Shift) && key == Key::Delete))
}

/// Share a console selection as the X11 PRIMARY selection (SPEC-0002
/// CONSOLE_SELECTION_SETS_PRIMARY_ON_X11), so other programs' middle click
/// pastes it. Only on X11: FLTK 1.5.23 hands nothing but the clipboard to a
/// Wayland compositor (`fl_wayland_clipboard_dnd.cxx:676-686`), and macOS and
/// Windows have no PRIMARY. Text with NUL never reaches the toolkit, whose
/// copy would cut it there.
pub(crate) fn share_primary(text: &str) {
    #[cfg(target_os = "linux")]
    if !wayland::active() && !text.contains('\0') {
        fltk::app::copy2(text);
        SHARED_PRIMARY.set(Some(text.to_owned()));
    }
    #[cfg(not(target_os = "linux"))]
    let _ = text;
}

/// FLTK bundled with fltk-sys 1.5.23 sends keyboard_enter_serial in
/// fl_wayland_clipboard_dnd.cxx::copy. A different client can have replaced
/// the selection since focus arrived. In that case wlroots ignores the old
/// serial even though FLTK has already switched to its private copy.
///
/// Use the seat's latest actual input serial for the offer, on the UI thread
/// only. No clipboard helper, extra connection, polling or background owner.
///
/// Every CLIPBOARD writer of the app calls this first, so it also moves the
/// copy epoch (SPEC-0002 §6.6 `copy_epoch`).
pub(crate) fn prepare_copy() {
    COPY_EPOCH.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    #[cfg(target_os = "linux")]
    wayland::prepare_copy();
}

#[cfg(target_os = "linux")]
mod wayland {
    use std::ffi::c_void;

    // Prefix of Fl_Wayland_Screen_Driver::seat. The driver installs the
    // record as wl_seat listener data in Fl_Wayland_Screen_Driver.cxx.
    #[repr(C)]
    struct Seat {
        seat: *mut c_void,
        pointer: *mut c_void,
        keyboard: *mut c_void,
        keyboard_enter_serial: u32,
        keyboard_surface: *mut c_void,
    }

    extern "C" {
        fn Fl_using_wayland() -> i32;
        #[link_name = "_ZN2Fl13screen_driverEv"]
        fn screen_driver() -> *mut c_void;
        #[link_name = "_ZN24Fl_Wayland_Screen_Driver11get_wl_seatEv"]
        fn wl_seat(driver: *mut c_void) -> *mut c_void;
        #[link_name = "_ZN24Fl_Wayland_Screen_Driver10get_serialEv"]
        fn serial(driver: *mut c_void) -> u32;
        fn wl_proxy_get_user_data(proxy: *mut c_void) -> *mut Seat;
    }

    fn newer(current: u32, previous: u32) -> bool {
        (current.wrapping_sub(previous) as i32) > 0
    }

    /// Whether FLTK runs on its Wayland backend.
    pub(super) fn active() -> bool {
        // SAFETY: a read of FLTK's backend choice, made once FLTK is open.
        unsafe { Fl_using_wayland() != 0 }
    }

    pub(super) fn prepare_copy() {
        // SAFETY: called on the FLTK thread from every app CLIPBOARD writer
        // (`prepare_copy`): an explicit copy or cut, and also a right-button
        // press in the reader body, a copy key with nothing selected and the
        // opening of the folder chooser. Where nothing is then copied the only
        // effect is that the stored keyboard-enter serial is raised to the
        // seat's latest input serial, which is benign: it is only read to
        // publish a selection. No event dispatch or retained pointers. Check backend, seat identity
        // and keyboard focus before accessing the pinned driver field. In
        // this version it is only read to publish a clipboard selection.
        unsafe {
            if Fl_using_wayland() == 0 {
                return;
            }
            let driver = screen_driver();
            let seat = wl_seat(driver);
            if seat.is_null() {
                return;
            }
            let data = wl_proxy_get_user_data(seat);
            if data.is_null()
                || (*data).seat != seat
                || (*data).keyboard.is_null()
                || (*data).keyboard_surface.is_null()
            {
                return;
            }
            let latest = serial(driver);
            if newer(latest, (*data).keyboard_enter_serial) {
                (*data).keyboard_enter_serial = latest;
            }
        }
    }

    #[test]
    fn recheck_the_wayland_seat_and_copy_implementation_on_toolkit_update() {
        assert!(include_str!("../Cargo.lock").contains("name = \"fltk-sys\"\nversion = \"1.5.23\""));
    }

    #[test]
    fn only_a_later_input_supersedes_the_focus_serial() {
        assert!(newer(95, 5));
        assert!(!newer(5, 95));
        assert!(!newer(5, 5));
        assert!(newer(1, u32::MAX));
        assert!(!newer(u32::MAX, 1));
    }
}

pub const CHUNK_BYTES: usize = 4096;
pub const MAX_PASTE_BYTES: usize = 64 * 1024;
const PASTE_START: &[u8] = b"\x1b[200~";
const PASTE_END: &[u8] = b"\x1b[201~";

#[derive(Debug, PartialEq, Eq)]
pub enum PasteError {
    TooLarge,
    InvalidText,
    UnsupportedControl,
    QueueFull,
    /// The clipboard owner did not answer before the read deadline
    /// (SPEC-0002 §6.5 `read_outcome`).
    TimedOut,
}

impl fmt::Display for PasteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => write!(f, "Paste exceeds the {MAX_PASTE_BYTES}-byte limit"),
            Self::InvalidText => f.write_str("Paste contains invalid UTF-8 or NUL"),
            Self::UnsupportedControl => {
                f.write_str("Paste contains unsupported control characters")
            }
            Self::QueueFull => {
                f.write_str("Paste exceeds the available terminal input queue space")
            }
            Self::TimedOut => {
                f.write_str("The clipboard did not answer in time. Try the paste again.")
            }
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn clipboard_utf8(bytes: &[u8]) -> Result<&str, PasteError> {
    if bytes.len() > MAX_PASTE_BYTES {
        return Err(PasteError::TooLarge);
    }
    if bytes.contains(&0) {
        return Err(PasteError::InvalidText);
    }
    std::str::from_utf8(bytes).map_err(|_| PasteError::InvalidText)
}

#[cfg(target_os = "macos")]
pub fn clipboard_text() -> Result<Option<String>, PasteError> {
    use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};

    objc2::rc::autoreleasepool(|_| {
        // This runs on the main app thread. Retain the NSData while
        // checking its exact extent and copying validated UTF-8 bytes.
        let data = unsafe { NSPasteboard::generalPasteboard().dataForType(NSPasteboardTypeString) };
        let Some(data) = data else {
            return Ok(None);
        };
        if data.length() > MAX_PASTE_BYTES {
            return Err(PasteError::TooLarge);
        }
        clipboard_utf8(data.bytes()).map(|text| Some(text.to_owned()))
    })
}

/// How long a paste waits for the clipboard owner (SPEC-0002 §5 Performance):
/// a local owner serves the 65 536-byte limit in well under a millisecond.
#[cfg(not(target_os = "macos"))]
const READ_DEADLINE: std::time::Duration = std::time::Duration::from_millis(750);

/// Read the clipboard for one explicitly requested paste.
///
/// macOS reads the pasteboard directly. On X11 the read has a connection of
/// its own (`x11`), except while the Workspace itself owns CLIPBOARD; then,
/// and on the other backends, FLTK's paste delivers to a stable widget of its
/// own, separate from file drops (for its own copy, synchronously from its
/// buffer). The caller checks the initiating pane's focus before and after
/// the read.
#[cfg(not(target_os = "macos"))]
pub fn clipboard_text() -> Result<Option<String>, PasteError> {
    #[cfg(target_os = "linux")]
    if let Some(result) = x11::selection_text(x11::Selection::Clipboard, READ_DEADLINE) {
        return result;
    }
    toolkit_selection_text()
}

/// Read the selection a middle click pastes (SPEC-0002 §6.5
/// `middle_click_read`). `workspace` is the Workspace selection's text. On X11
/// PRIMARY is read by the same reader, deadline and outcomes as
/// `clipboard_text`, unless the Workspace owns PRIMARY: then a newer selection
/// in one of its documents or fields is the answer, else the Workspace
/// selection (`owned_primary_text`). On Wayland, macOS and Windows the
/// Workspace selection is the answer, at once. FLTK's paste is never asked for
/// the primary selection: on Wayland it drops the request
/// (`fl_wayland_clipboard_dnd.cxx:618`), and its own buffer would still hold a
/// selection whose pane has closed.
pub fn primary_text(workspace: Option<&str>) -> Result<Option<String>, PasteError> {
    #[cfg(target_os = "linux")]
    if let Some(result) = x11::selection_text(x11::Selection::Primary, READ_DEADLINE) {
        return result;
    }
    #[cfg(target_os = "linux")]
    if let Some(held) = x11::owned_primary() {
        return SHARED_PRIMARY
            .with_borrow(|shared| owned_primary_text(&held, shared.as_deref(), workspace));
    }
    Ok(workspace.map(str::to_owned))
}

/// What a middle click pastes while the Workspace's own toolkit owns PRIMARY on
/// X11: `held` is the toolkit's selection, `shared` the console selection last
/// shared through it, `workspace` the console selection still remembered.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn owned_primary_text(
    held: &[u8],
    shared: Option<&str>,
    workspace: Option<&str>,
) -> Result<Option<String>, PasteError> {
    // Not what was shared: a document or a field has taken PRIMARY since.
    if shared.map(str::as_bytes) != Some(held) {
        return clipboard_utf8(held).map(|text| (!text.is_empty()).then(|| text.to_owned()));
    }
    Ok(workspace.map(str::to_owned))
}

#[cfg(target_os = "linux")]
thread_local! {
    /// The console selection last handed to the toolkit as PRIMARY.
    static SHARED_PRIMARY: std::cell::RefCell<Option<String>> =
        const { std::cell::RefCell::new(None) };
}

/// Settle a toolkit read once FLTK's paste has returned (SPEC-0002 §6.5
/// `reader.toolkit`): `Some` ends the read with that result, `None` waits on.
/// A delivery ends the read as it is. Nothing delivered waits only where the
/// owner can still answer later (`waits`, FLTK on X11); FLTK's Wayland paste
/// delivers inside the call or never (fltk-sys 1.5.23,
/// `fl_wayland_clipboard_dnd.cxx:617-650`), so there nothing delivered is an
/// empty selection at once.
#[cfg(not(target_os = "macos"))]
pub(crate) fn toolkit_outcome(
    delivered: Option<Result<Option<String>, PasteError>>,
    waits: bool,
) -> Option<Result<Option<String>, PasteError>> {
    match delivered {
        None if !waits => Some(Ok(None)),
        delivered => delivered,
    }
}

/// FLTK's paste of the clipboard.
#[cfg(not(target_os = "macos"))]
fn toolkit_selection_text() -> Result<Option<String>, PasteError> {
    use std::time::Instant;

    toolkit::DELIVERED.with(|slot| slot.borrow_mut().take());
    toolkit::RECEIVER.with(|receiver| fltk::app::paste_text(receiver));
    #[cfg(target_os = "linux")]
    let waits = !wayland::active();
    #[cfg(not(target_os = "linux"))]
    let waits = false;
    let deadline = Instant::now() + READ_DEADLINE;
    loop {
        let delivered = toolkit::DELIVERED.with(|slot| slot.borrow_mut().take());
        if let Some(result) = toolkit_outcome(delivered, waits) {
            return result;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            // The selection owner never answered: nothing was pasted.
            return Err(PasteError::TimedOut);
        }
        // The reply itself wakes FLTK. An unresponsive clipboard owner
        // needs just the deadline, not 75 polling wakeups.
        let _ = fltk::app::wait_for(remaining.as_secs_f64());
    }
}

/// The X11 read of CLIPBOARD or PRIMARY (SPEC-0002 §6.5 `reader`,
/// `read_rule`): one reader, the selection its one parameter.
///
/// FLTK's own X11 paste (fltk-sys 1.5.23, `Fl_x.cxx`) cannot be trusted with
/// large text: its INCR loop (`getIncrData`) takes any PropertyNotify, of any
/// window or property, as the next chunk and an empty read as the end, so a
/// selection sent incrementally (xsel: above 4 000 bytes) races to an empty
/// paste; and its request carries the last event time, which an owner that
/// took the selection later refuses, also as an empty paste. Here the reads
/// share a connection of their own; each has a fresh window, stamps its
/// request with a server time and follows INCR on that window and property
/// only, so a reply to an earlier read can never reach a later one. The FLTK
/// thread waits for the owner at most `deadline` in all;
/// the server round-trips (opening the display, interning atoms, creating
/// the window, reading properties) are not bounded by it, and a failed wait
/// on the connection is reported as `TimedOut` too.
///
/// While the Workspace itself owns the selection this read is not made: the
/// FLTK thread is the owner and cannot answer while blocked here, so FLTK's
/// own buffer is served instead. Ownership is the server's answer, not FLTK's
/// flag alone, so a copy another program made after the app's, whose
/// SelectionClear FLTK has not handled yet, is read from that program. The
/// server is asked on FLTK's own connection: FLTK's copy buffers its
/// XSetSelectionOwner unflushed, and one connection's requests are handled
/// in order, so the answer already reflects a copy made just before.
///
/// A window is never destroyed while the app runs: its owner may still write
/// to it (xsel sends one more SelectionNotify after the zero-length chunk, and
/// an owner that answers after the deadline sends everything late), and Xlib
/// ends a program whose write meets a destroyed window (BadWindow), taking the
/// clipboard with it. A read costs the server one unmapped 1x1 window, and an
/// abandoned one at most the one value its owner still writes there.
///
/// A legacy owner that refuses UTF8_STRING is asked for STRING. Only ASCII
/// STRING is read, as itself; any other byte (Latin-1) is refused as invalid
/// text, never converted.
#[cfg(target_os = "linux")]
mod x11 {
    use super::{clipboard_utf8, PasteError, MAX_PASTE_BYTES};
    use std::{
        cell::Cell,
        ffi::{c_char, c_int, c_long, c_uchar, c_uint, c_ulong, c_void, CStr, CString},
        ptr,
        time::{Duration, Instant},
    };

    enum Display {}
    type Window = c_ulong;
    type Atom = c_ulong;
    type Time = c_ulong;

    const PROPERTY_NOTIFY: c_int = 28;
    const SELECTION_NOTIFY: c_int = 31;
    const PROPERTY_NEW_VALUE: c_int = 0;
    const PROPERTY_CHANGE_MASK: c_long = 1 << 22;
    const PROP_MODE_APPEND: c_int = 2;
    const ANY_PROPERTY_TYPE: Atom = 0;
    const NONE: Atom = 0;

    /// CRLF becomes LF below, so the owner may send up to twice the limit of
    /// text that still fits; the limit itself is checked after conversion.
    const RAW_BYTES: usize = 2 * MAX_PASTE_BYTES;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct SelectionEvent {
        kind: c_int,
        serial: c_ulong,
        send_event: c_int,
        display: *mut Display,
        requestor: Window,
        selection: Atom,
        target: Atom,
        property: Atom,
        time: Time,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct PropertyEvent {
        kind: c_int,
        serial: c_ulong,
        send_event: c_int,
        display: *mut Display,
        window: Window,
        atom: Atom,
        time: Time,
        state: c_int,
    }

    #[repr(C)]
    union Event {
        kind: c_int,
        selection: SelectionEvent,
        property: PropertyEvent,
        pad: [c_long; 24],
    }

    extern "C" {
        // FLTK writes these at run time (`Fl_x.cxx`), so they are mutable
        // here and read by value, never through a reference.
        static mut fl_display: *mut Display;
        static mut fl_message_window: Window;
        /// FLTK's flags for owning PRIMARY and CLIPBOARD (`Fl_x.cxx`), set by
        /// its copy and cleared on SelectionClear.
        static mut fl_i_own_selection: [c_char; 2];
        /// FLTK's copies of what it owns as PRIMARY and CLIPBOARD, and their
        /// lengths (`Fl_x.cxx`).
        static mut fl_selection_buffer: [*mut c_char; 2];
        static mut fl_selection_length: [c_int; 2];
        fn XGetSelectionOwner(display: *mut Display, selection: Atom) -> Window;
        fn Fl_using_wayland() -> c_int;
        fn XDisplayString(display: *mut Display) -> *mut c_char;
        fn XOpenDisplay(name: *const c_char) -> *mut Display;
        fn XConnectionNumber(display: *mut Display) -> c_int;
        fn XDefaultRootWindow(display: *mut Display) -> Window;
        fn XCreateSimpleWindow(
            display: *mut Display,
            parent: Window,
            x: c_int,
            y: c_int,
            width: c_uint,
            height: c_uint,
            border_width: c_uint,
            border: c_ulong,
            background: c_ulong,
        ) -> Window;
        fn XSelectInput(display: *mut Display, window: Window, mask: c_long) -> c_int;
        fn XInternAtom(display: *mut Display, name: *const c_char, only_if_exists: c_int) -> Atom;
        fn XChangeProperty(
            display: *mut Display,
            window: Window,
            property: Atom,
            kind: Atom,
            format: c_int,
            mode: c_int,
            data: *const c_uchar,
            elements: c_int,
        ) -> c_int;
        fn XDeleteProperty(display: *mut Display, window: Window, property: Atom) -> c_int;
        fn XConvertSelection(
            display: *mut Display,
            selection: Atom,
            target: Atom,
            property: Atom,
            requestor: Window,
            time: Time,
        ) -> c_int;
        fn XFlush(display: *mut Display) -> c_int;
        fn XPending(display: *mut Display) -> c_int;
        fn XNextEvent(display: *mut Display, event: *mut Event) -> c_int;
        fn XGetWindowProperty(
            display: *mut Display,
            window: Window,
            property: Atom,
            offset: c_long,
            length: c_long,
            delete: c_int,
            requested: Atom,
            actual: *mut Atom,
            format: *mut c_int,
            items: *mut c_ulong,
            bytes_after: *mut c_ulong,
            data: *mut *mut c_uchar,
        ) -> c_int;
        fn XFree(data: *mut c_void) -> c_int;
    }

    thread_local! {
        /// The reads' connection, opened by the first one and left open: closing
        /// it would destroy the windows owners may still write to.
        static CONNECTION: Cell<*mut Display> = const { Cell::new(ptr::null_mut()) };
    }

    /// A property's value as it was read (and deleted) from the window.
    struct Value {
        kind: Atom,
        format: c_int,
        bytes: Vec<u8>,
        more: bool,
    }

    /// The selection a paste reads: FLTK's index for it (its `fl_i_own_selection`
    /// slot and paste source) and its atom.
    #[derive(Clone, Copy)]
    pub(super) enum Selection {
        Primary,
        Clipboard,
    }

    impl Selection {
        fn index(self) -> usize {
            match self {
                Self::Primary => 0,
                Self::Clipboard => 1,
            }
        }

        fn name(self) -> &'static CStr {
            match self {
                Self::Primary => c"PRIMARY",
                Self::Clipboard => c"CLIPBOARD",
            }
        }
    }

    /// What FLTK holds as PRIMARY while it owns it: the newest selection made
    /// in the app, in a console, a document or a field.
    pub(super) fn owned_primary() -> Option<Vec<u8>> {
        // SAFETY: on the FLTK thread; FLTK's globals are read by value and the
        // buffer, which holds `length` bytes, is copied before FLTK runs again.
        unsafe {
            if Fl_using_wayland() != 0 || (&raw const fl_i_own_selection).read()[0] == 0 {
                return None;
            }
            let buffer = (&raw const fl_selection_buffer).read()[0];
            let length = (&raw const fl_selection_length).read()[0];
            (!buffer.is_null() && length >= 0)
                .then(|| std::slice::from_raw_parts(buffer.cast::<u8>(), length as usize).to_vec())
        }
    }

    /// The read on FLTK's X11 display, or `None` when FLTK is not on X11, the
    /// display does not take another connection, or FLTK itself owns
    /// `selection` (FLTK's paste then reads).
    pub(super) fn selection_text(
        selection: Selection,
        deadline: Duration,
    ) -> Option<Result<Option<String>, PasteError>> {
        let deadline = Instant::now() + deadline;
        // SAFETY: on the FLTK thread, after FLTK opened its display; FLTK's
        // globals are read by value on its own thread, and its connection is
        // used for the owner query only, a round trip that also sends any
        // XSetSelectionOwner its copy left buffered.
        let display = unsafe {
            let fltk = (&raw const fl_display).read();
            if Fl_using_wayland() != 0 || fltk.is_null() {
                return None;
            }
            let window = (&raw const fl_message_window).read();
            if (&raw const fl_i_own_selection).read()[selection.index()] != 0
                && window != 0
                && XGetSelectionOwner(fltk, XInternAtom(fltk, selection.name().as_ptr(), 0))
                    == window
            {
                return None;
            }
            if CONNECTION.get().is_null() {
                CONNECTION.set(XOpenDisplay(XDisplayString(fltk)));
            }
            CONNECTION.get()
        };
        if display.is_null() {
            return None;
        }
        Some(read(display, selection, deadline).and_then(|bytes| match bytes {
            None => Ok(None),
            Some(bytes) => text(bytes),
        }))
    }

    /// The owner's bytes with CRLF as LF, as FLTK's paste delivers them,
    /// checked against the limit and for exact UTF-8 without NUL.
    fn text(mut bytes: Vec<u8>) -> Result<Option<String>, PasteError> {
        let mut kept = 0;
        for index in 0..bytes.len() {
            if !(bytes[index] == b'\r' && bytes.get(index + 1) == Some(&b'\n')) {
                bytes[kept] = bytes[index];
                kept += 1;
            }
        }
        bytes.truncate(kept);
        let text = clipboard_utf8(&bytes)?;
        Ok((!text.is_empty()).then(|| text.to_owned()))
    }

    fn read(
        display: *mut Display,
        selection: Selection,
        deadline: Instant,
    ) -> Result<Option<Vec<u8>>, PasteError> {
        // SAFETY: `display` is the reads' open connection; every call below
        // names only windows and atoms created on it.
        unsafe {
            let atom = |name: &CStr| XInternAtom(display, name.as_ptr(), 0);
            let selection = atom(selection.name());
            let utf8 = atom(c"UTF8_STRING");
            let string = atom(c"STRING");
            let incr = atom(c"INCR");
            // One name per process: xsel tells its transfers apart by property
            // only, so two processes reading it at once under one name would
            // each get part of the text as the whole.
            let property = CString::new(format!("CYPRESS_PASTE_{}", std::process::id()))
                .expect("a process id has no NUL");
            let property = atom(&property);
            let window =
                XCreateSimpleWindow(display, XDefaultRootWindow(display), 0, 0, 1, 1, 0, 0, 0);
            XSelectInput(display, window, PROPERTY_CHANGE_MASK);
            let new_value = |event: &Event| {
                event.kind == PROPERTY_NOTIFY
                    && event.property.window == window
                    && event.property.atom == property
                    && event.property.state == PROPERTY_NEW_VALUE
            };

            // A server time for the request (ICCCM 2.4): an empty append.
            XChangeProperty(
                display,
                window,
                property,
                utf8,
                8,
                PROP_MODE_APPEND,
                ptr::null(),
                0,
            );
            let time = next_event(display, deadline, new_value)?.property.time;
            // An owner that answers on another property then finds nothing
            // here, which reads as invalid text rather than an empty paste.
            XDeleteProperty(display, window, property);
            let mut answered = None;
            for target in [utf8, string] {
                XConvertSelection(display, selection, target, property, window, time);
                // The answer to this request: a late refusal of the previous
                // target is not it.
                let reply = next_event(display, deadline, |event| {
                    event.kind == SELECTION_NOTIFY
                        && event.selection.requestor == window
                        && event.selection.selection == selection
                        && event.selection.target == target
                })?;
                if reply.selection.property != NONE {
                    answered = Some(target);
                    break;
                }
            }
            let Some(target) = answered else {
                // No owner, or one with no text in either form: nothing to paste.
                return Ok(None);
            };
            let ascii = |bytes: Vec<u8>| {
                if target == string && !bytes.is_ascii() {
                    Err(PasteError::InvalidText)
                } else {
                    Ok(Some(bytes))
                }
            };
            let value = take(display, window, property);
            if value.kind != incr {
                return match value {
                    Value { more: true, .. } => Err(PasteError::TooLarge),
                    Value {
                        format: 8, bytes, ..
                    } => ascii(bytes),
                    _ => Err(PasteError::InvalidText),
                };
            }
            // INCR: the owner writes each chunk after the previous one was
            // deleted; a zero-length chunk ends the text (ICCCM 2.7.2). A
            // property already gone is no chunk: an owner that appended
            // twice before the delete left one notification with nothing
            // behind it, which must not end the text early.
            let mut bytes = Vec::new();
            loop {
                next_event(display, deadline, new_value)?;
                let chunk = take(display, window, property);
                if chunk.kind == NONE {
                    continue;
                }
                if chunk.bytes.is_empty() {
                    return ascii(bytes);
                }
                if chunk.format != 8 {
                    return Err(PasteError::InvalidText);
                }
                bytes.extend_from_slice(&chunk.bytes);
                if bytes.len() > RAW_BYTES {
                    return Err(PasteError::TooLarge);
                }
            }
        }
    }

    /// Read and delete `property`, at most `RAW_BYTES + 4` bytes of it: the
    /// request counts 32-bit units, and one past the limit shows a longer
    /// value as `more`. The server deletes only a value read to its end, so a
    /// longer one is deleted here rather than kept with the window.
    ///
    /// SAFETY: `display` is open and `window` was created on it.
    unsafe fn take(display: *mut Display, window: Window, property: Atom) -> Value {
        let mut kind = NONE;
        let mut format = 0;
        let mut items = 0;
        let mut after = 0;
        let mut data = ptr::null_mut();
        let status = XGetWindowProperty(
            display,
            window,
            property,
            0,
            (RAW_BYTES / 4 + 1) as c_long,
            1,
            ANY_PROPERTY_TYPE,
            &mut kind,
            &mut format,
            &mut items,
            &mut after,
            &mut data,
        );
        let length = match format {
            8 => items as usize,
            16 => items as usize * 2,
            32 => items as usize * std::mem::size_of::<c_long>(),
            _ => 0,
        };
        let bytes = if status == 0 && !data.is_null() {
            std::slice::from_raw_parts(data, length).to_vec()
        } else {
            Vec::new()
        };
        if !data.is_null() {
            XFree(data.cast());
        }
        if status != 0 || after != 0 {
            XDeleteProperty(display, window, property);
        }
        Value {
            kind,
            format,
            bytes,
            more: after != 0,
        }
    }

    /// The next event `wanted` takes, waiting on the connection until the
    /// deadline; every other event is dropped. The deadline is checked before
    /// each event, so an owner that keeps events pending cannot outlast it.
    /// A late value on an earlier read's window stays there: deleting it makes
    /// `xsel` go on with that transfer, and this read then gets 4 000 bytes as
    /// the whole text.
    ///
    /// SAFETY: `display` is open.
    unsafe fn next_event(
        display: *mut Display,
        deadline: Instant,
        wanted: impl Fn(&Event) -> bool,
    ) -> Result<Event, PasteError> {
        XFlush(display);
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(PasteError::TimedOut);
            }
            if XPending(display) > 0 {
                let mut event = Event { pad: [0; 24] };
                XNextEvent(display, &mut event);
                if wanted(&event) {
                    return Ok(event);
                }
                continue;
            }
            let mut connection = libc::pollfd {
                fd: XConnectionNumber(display),
                events: libc::POLLIN,
                revents: 0,
            };
            let milliseconds = remaining.as_millis().clamp(1, c_int::MAX as u128) as c_int;
            if libc::poll(&mut connection, 1, milliseconds) < 0
                && std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted
            {
                return Err(PasteError::TimedOut);
            }
        }
    }
}

/// Record the text of the `Event::Paste` being handled (non-macOS).
#[cfg(not(target_os = "macos"))]
fn deliver_paste_event() {
    let length = fltk::app::event_length();
    let result = if length as usize > MAX_PASTE_BYTES {
        Err(PasteError::TooLarge)
    } else {
        paste_event_text(length, fltk::app::event_text())
    };
    toolkit::DELIVERED.with(|slot| *slot.borrow_mut() = Some(result));
}

#[cfg(not(target_os = "macos"))]
mod toolkit {
    use super::PasteError;
    use fltk::{enums::Event, prelude::*, widget::Widget};
    use std::cell::RefCell;

    thread_local! {
        pub(super) static RECEIVER: Widget = {
            let mut receiver = Widget::default();
            receiver.handle(|_, event| {
                if event != Event::Paste {
                    return false;
                }
                super::deliver_paste_event();
                true
            });
            receiver
        };
        pub(super) static DELIVERED: RefCell<Option<Result<Option<String>, PasteError>>> =
            const { RefCell::new(None) };
    }
}

/// Validate FLTK's paste text: `length` is the byte length FLTK reports and
/// `text` is what the binding returned after a lossy UTF-8 conversion that
/// also stops at the first NUL, so any length difference means invalid text.
#[cfg(any(not(target_os = "macos"), test))]
fn paste_event_text(length: i32, text: String) -> Result<Option<String>, PasteError> {
    let length = usize::try_from(length).unwrap_or(0);
    if length > MAX_PASTE_BYTES {
        return Err(PasteError::TooLarge);
    }
    if text.len() != length {
        return Err(PasteError::InvalidText);
    }
    Ok((length != 0).then_some(text))
}

fn validate_text(text: &str, overhead: usize) -> Result<(), PasteError> {
    if text.len() > MAX_PASTE_BYTES - overhead {
        return Err(PasteError::TooLarge);
    }
    if text
        .chars()
        .any(|character| character.is_control() && !matches!(character, '\r' | '\n' | '\t'))
    {
        return Err(PasteError::UnsupportedControl);
    }
    Ok(())
}

pub fn plain_line_breaks(text: &str) -> Result<usize, PasteError> {
    validate_text(text, 0)?;
    let bytes = text.as_bytes();
    Ok(bytes
        .iter()
        .enumerate()
        .filter(|(index, byte)| {
            **byte == b'\n' || (**byte == b'\r' && bytes.get(index + 1) != Some(&b'\n'))
        })
        .count())
}

/// Return every chunk for one paste, or an error before any chunks are queued.
///
/// The caller checks focus and paste intent, reads bracketed mode from the
/// destination terminal, and appends the returned chunks together before
/// flushing the input queue. Chunks can split UTF-8 sequences because the
/// writer sends bytes in order.
pub fn encode(
    text: &str,
    bracketed: bool,
    available_chunks: usize,
) -> Result<Vec<Vec<u8>>, PasteError> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let overhead = if bracketed {
        PASTE_START.len() + PASTE_END.len()
    } else {
        0
    };
    validate_text(text, overhead)?;

    let mut bytes = Vec::with_capacity(text.len() + overhead);
    if bracketed {
        bytes.extend_from_slice(PASTE_START);
        bytes.extend_from_slice(text.as_bytes());
        bytes.extend_from_slice(PASTE_END);
    } else {
        // Match the Enter key for every actual line break. CRLF counts once.
        let mut text = text.bytes().peekable();
        while let Some(byte) = text.next() {
            match byte {
                b'\r' if text.peek() == Some(&b'\n') => {}
                b'\n' => bytes.push(b'\r'),
                byte => bytes.push(byte),
            }
        }
    }
    if bytes.len().div_ceil(CHUNK_BYTES) > available_chunks {
        return Err(PasteError::QueueFull);
    }
    Ok(bytes.chunks(CHUNK_BYTES).map(<[u8]>::to_vec).collect())
}

#[cfg(test)]
#[path = "terminal_paste_tests.rs"]
mod terminal_paste_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_line_breaks_matches_enter_normalization_and_rejects_bad_text() {
        assert_eq!(plain_line_breaks("first\r\nsecond\rthird\n"), Ok(3));
        assert_eq!(plain_line_breaks("\tno break"), Ok(0));
        assert_eq!(
            plain_line_breaks("not\x1bvalid\n"),
            Err(PasteError::UnsupportedControl)
        );
        assert_eq!(
            plain_line_breaks(&"\n".repeat(MAX_PASTE_BYTES + 1)),
            Err(PasteError::TooLarge)
        );
    }

    #[test]
    fn toolkit_paste_text_is_bounded_and_must_be_exact_utf8() {
        let text = "é\r\n界\rline\n".to_owned();
        let length = i32::try_from(text.len()).unwrap();
        assert_eq!(paste_event_text(length, text.clone()), Ok(Some(text)));
        // An empty clipboard is nothing to paste, not an error.
        assert_eq!(paste_event_text(0, String::new()), Ok(None));
        assert_eq!(paste_event_text(-1, String::new()), Ok(None));
        // Over the limit is refused before the text is looked at.
        let over = i32::try_from(MAX_PASTE_BYTES + 1).unwrap();
        assert_eq!(
            paste_event_text(over, "x".repeat(MAX_PASTE_BYTES + 1)),
            Err(PasteError::TooLarge)
        );
        // Lossy conversion (invalid UTF-8 became U+FFFD) or a NUL that cut the
        // C string short changes the byte length, which is refused.
        assert_eq!(
            paste_event_text(4, "a\u{fffd}b".to_owned()),
            Err(PasteError::InvalidText)
        );
        assert_eq!(
            paste_event_text(3, "a".to_owned()),
            Err(PasteError::InvalidText)
        );
    }

    #[test]
    fn clipboard_text_uses_exact_utf8_bytes_and_rejects_malformed_input() {
        let text = "é\r\n界\rline\n";
        assert_eq!(clipboard_utf8(text.as_bytes()), Ok(text));
        assert_eq!(clipboard_utf8(b"a\0b"), Err(PasteError::InvalidText));
        assert_eq!(
            clipboard_utf8(b"\xf1\x80\x80b"),
            Err(PasteError::InvalidText),
        );
        assert_eq!(
            clipboard_utf8(&vec![0; MAX_PASTE_BYTES + 1]),
            Err(PasteError::TooLarge),
        );
    }

    #[test]
    fn preserves_bracketed_text_and_normalizes_plain_line_breaks() {
        let text = "é\r\n界\n\t2\rline";
        assert_eq!(
            encode(text, true, 1).unwrap().concat(),
            format!("\x1b[200~{text}\x1b[201~").as_bytes(),
        );
        assert_eq!(
            encode(text, false, 1).unwrap().concat(),
            "é\r界\r\t2\rline".as_bytes(),
        );
        assert_eq!(encode("line", false, 1).unwrap().concat(), b"line");
        assert!(encode("", true, 0).unwrap().is_empty());
    }

    #[test]
    fn refuses_controls_that_can_escape_paste_or_invoke_terminal_actions() {
        for text in ["\x1b[201~suffix", "\u{009b}201~", "\x03", "\0", "\x7f"] {
            for bracketed in [false, true] {
                assert_eq!(
                    encode(text, bracketed, 1),
                    Err(PasteError::UnsupportedControl),
                );
            }
        }
    }

    #[test]
    fn admits_all_chunks_together_and_preserves_utf8_across_chunk_boundary() {
        let text = format!("{}界", "a".repeat(CHUNK_BYTES - PASTE_START.len() - 1));
        assert_eq!(encode(&text, true, 1), Err(PasteError::QueueFull));
        let chunks = encode(&text, true, 2).unwrap();
        assert_eq!(chunks[0].len(), CHUNK_BYTES);
        assert_eq!(
            chunks.concat(),
            format!("\x1b[200~{text}\x1b[201~").as_bytes(),
        );
    }

    #[test]
    fn applies_byte_limit_to_complete_paste_including_wrappers() {
        let max_payload = MAX_PASTE_BYTES - PASTE_START.len() - PASTE_END.len();
        let mut text = "a".repeat(max_payload);
        assert_eq!(
            encode(&text, true, 16).unwrap().concat().len(),
            MAX_PASTE_BYTES
        );
        text.push('a');
        assert_eq!(encode(&text, true, 64), Err(PasteError::TooLarge));
        assert_eq!(
            encode(&"a".repeat(MAX_PASTE_BYTES + 1), false, 64),
            Err(PasteError::TooLarge),
        );
    }
}
