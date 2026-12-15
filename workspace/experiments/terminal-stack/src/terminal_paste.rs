//! Encode one explicitly requested clipboard paste before queuing any of it.

use std::fmt;

/// Keep the toolkit as owner of the clipboard, including for native inputs.
pub(crate) fn copy(text: &str) {
    prepare_copy();
    fltk::app::copy(text);
}

/// FLTK bundled with fltk-sys 1.5.23 sends keyboard_enter_serial in
/// fl_wayland_clipboard_dnd.cxx::copy. A different client can have replaced
/// the selection since focus arrived. In that case wlroots ignores the old
/// serial even though FLTK has already switched to its private copy.
///
/// Use the seat's latest actual input serial for the offer, on the UI thread
/// only. No clipboard helper, extra connection, polling or background owner.
pub(crate) fn prepare_copy() {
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

    pub(super) fn prepare_copy() {
        // SAFETY: only called from an explicit copy/cut on the FLTK thread.
        // No event dispatch or retained pointers. Check backend, seat identity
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
    /// (SPEC-0002 §6.5); no read reports it yet.
    #[cfg_attr(not(test), allow(dead_code))]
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
            Self::TimedOut => f.write_str("The clipboard owner did not answer in time"),
        }
    }
}

#[cfg(any(target_os = "macos", test))]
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

/// Read the clipboard for one explicitly requested paste.
///
/// macOS reads the pasteboard directly. On the other backends give
/// clipboard replies their own stable widget, separate from file drops.
/// The caller checks the initiating pane's focus before and after the read.
#[cfg(not(target_os = "macos"))]
pub fn clipboard_text() -> Result<Option<String>, PasteError> {
    use std::time::{Duration, Instant};

    const WAIT: Duration = Duration::from_millis(750);
    toolkit::DELIVERED.with(|slot| slot.borrow_mut().take());
    toolkit::RECEIVER.with(fltk::app::paste_text);
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(result) = toolkit::DELIVERED.with(|slot| slot.borrow_mut().take()) {
            return result;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            // The selection owner never answered: nothing was pasted.
            return Ok(None);
        }
        // The reply itself wakes FLTK. An unresponsive clipboard owner
        // needs just the deadline, not 75 polling wakeups.
        let _ = fltk::app::wait_for(remaining.as_secs_f64());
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
