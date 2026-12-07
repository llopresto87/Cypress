//! Encode one explicitly requested clipboard paste before queuing any of it.

use std::fmt;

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
fn clipboard_text() -> Result<Option<String>, PasteError> {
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
/// macOS reads the pasteboard directly and ignores `receiver`. Linux (Wayland
/// first, X11 fallback) and Windows go through FLTK, which delivers clipboard
/// text as an `Event::Paste` to a shown widget: asynchronously on X11, so this
/// pumps the toolkit for a short bounded time. `receiver` must be the focused
/// terminal frame, and its event handler must call [`deliver_paste_event`].
#[cfg(target_os = "macos")]
pub fn clipboard_text_for<W: fltk::prelude::WidgetExt>(
    _receiver: &W,
) -> Result<Option<String>, PasteError> {
    clipboard_text()
}

#[cfg(not(target_os = "macos"))]
pub fn clipboard_text_for<W: fltk::prelude::WidgetExt>(
    receiver: &W,
) -> Result<Option<String>, PasteError> {
    use std::time::{Duration, Instant};

    const WAIT: Duration = Duration::from_millis(750);
    toolkit::DELIVERED.with(|slot| slot.borrow_mut().take());
    fltk::app::paste_text(receiver);
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(result) = toolkit::DELIVERED.with(|slot| slot.borrow_mut().take()) {
            return result;
        }
        if Instant::now() >= deadline {
            // The selection owner never answered: nothing was pasted.
            return Ok(None);
        }
        let _ = fltk::app::wait_for(0.01);
    }
}

/// Record the text of the `Event::Paste` being handled (non-macOS).
#[cfg(not(target_os = "macos"))]
pub fn deliver_paste_event() {
    let length = fltk::app::event_length();
    let text = fltk::app::event_text();
    let result = paste_event_text(length, text);
    toolkit::DELIVERED.with(|slot| *slot.borrow_mut() = Some(result));
}

#[cfg(not(target_os = "macos"))]
mod toolkit {
    use super::PasteError;
    use std::cell::RefCell;

    thread_local! {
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
