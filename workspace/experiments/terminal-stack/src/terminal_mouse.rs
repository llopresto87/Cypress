//! Mouse reporting for the FLTK terminal experiment.
//!
//! The caller owns gesture routing and provides a point in the active terminal
//! grid. Encoding follows the Alacritty frontend paired with the pinned engine
//! (12082407d9cb3384a2bd83c578e556ec3faa2c4d, alacritty/src/input/mod.rs).

use alacritty_terminal::{index::Point, term::TermMode};

use crate::terminal_input::Modifiers;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left = 0,
    Middle = 1,
    Right = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WheelDirection {
    Up = 64,
    Down = 65,
    Left = 66,
    Right = 67,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseEvent {
    Press(Button),
    Release(Button),
    Motion(Option<Button>),
    Wheel(WheelDirection),
}

pub fn encode(
    mode: TermMode,
    point: Point,
    event: MouseEvent,
    modifiers: Modifiers,
) -> Option<Vec<u8>> {
    if !mode.intersects(TermMode::MOUSE_MODE) {
        return None;
    }

    let line = usize::try_from(point.line.0).ok()?;
    let column = point.column.0;
    let release = matches!(event, MouseEvent::Release(_));
    let button = match event {
        MouseEvent::Press(button) | MouseEvent::Release(button) => button as u8,
        MouseEvent::Motion(Some(button)) => {
            if !mode.intersects(TermMode::MOUSE_DRAG | TermMode::MOUSE_MOTION) {
                return None;
            }
            32 + button as u8
        }
        MouseEvent::Motion(None) if mode.contains(TermMode::MOUSE_MOTION) => 35,
        MouseEvent::Motion(_) => return None,
        MouseEvent::Wheel(direction) => direction as u8,
    };
    let modifier_bits = 4 * u8::from(modifiers.shift)
        + 8 * u8::from(modifiers.alt)
        + 16 * u8::from(modifiers.control);

    if mode.contains(TermMode::SGR_MOUSE) {
        let code = button + modifier_bits;
        let x = column.checked_add(1)?;
        let y = line + 1;
        let suffix = if release { 'm' } else { 'M' };
        return Some(format!("\x1b[<{code};{x};{y}{suffix}").into_bytes());
    }

    let utf8 = mode.contains(TermMode::UTF8_MOUSE);
    let limit = if utf8 { 2015 } else { 223 };
    if column >= limit || line >= limit {
        return None;
    }

    let code = if release { 3 } else { button };
    let mut bytes = vec![b'\x1b', b'[', b'M', 32 + code + modifier_bits];
    for position in [column, line] {
        let value = 33 + position;
        if utf8 && value >= 128 {
            // The limit keeps the coordinate in the two-byte UTF-8 range.
            bytes.extend([(0xc0 | (value >> 6)) as u8, (0x80 | (value & 63)) as u8]);
        } else {
            bytes.push(value as u8);
        }
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alacritty_terminal::{
        event::VoidListener,
        index::{Column, Line},
        term::{test::TermSize, Config, Term},
        vte::ansi::Processor,
    };

    fn report(mode: TermMode, x: usize, y: i32, event: MouseEvent) -> Option<Vec<u8>> {
        encode(
            mode,
            Point::new(Line(y), Column(x)),
            event,
            Modifiers::default(),
        )
    }

    #[test]
    fn sgr_reports_button_coordinates_and_modifiers_on_press_and_release() {
        let mode = TermMode::MOUSE_REPORT_CLICK | TermMode::SGR_MOUSE;
        let point = Point::new(Line(12), Column(4));
        let modifiers = Modifiers {
            shift: true,
            alt: true,
            control: true,
            meta: true,
        };
        assert_eq!(
            encode(mode, point, MouseEvent::Press(Button::Right), modifiers).as_deref(),
            Some(b"\x1b[<30;5;13M".as_slice())
        );
        assert_eq!(
            encode(mode, point, MouseEvent::Release(Button::Right), modifiers).as_deref(),
            Some(b"\x1b[<30;5;13m".as_slice())
        );
        let meta = Modifiers {
            meta: true,
            ..Modifiers::default()
        };
        assert_eq!(
            encode(mode, point, MouseEvent::Press(Button::Middle), meta).as_deref(),
            Some(b"\x1b[<1;5;13M".as_slice())
        );
    }

    #[test]
    fn legacy_uses_raw_bytes_and_releases_use_the_generic_button_code() {
        let mode = TermMode::MOUSE_REPORT_CLICK;
        assert_eq!(
            report(mode, 222, 0, MouseEvent::Press(Button::Left)).as_deref(),
            Some(b"\x1b[M \xff!".as_slice())
        );
        assert_eq!(
            report(mode, 0, 0, MouseEvent::Release(Button::Middle)).as_deref(),
            Some(b"\x1b[M#!!".as_slice())
        );
        for (x, y) in [(223, 0), (0, 223), (0, -1)] {
            assert_eq!(report(mode, x, y, MouseEvent::Press(Button::Left)), None);
        }
    }

    #[test]
    fn utf8_legacy_encodes_large_coordinates_and_rejects_overflow() {
        let mode = TermMode::MOUSE_REPORT_CLICK | TermMode::UTF8_MOUSE;
        let event = MouseEvent::Press(Button::Left);
        assert_eq!(
            report(mode, 94, 95, event).as_deref(),
            Some(b"\x1b[M \x7f\xc2\x80".as_slice())
        );
        assert_eq!(
            report(mode, 2014, 0, event).as_deref(),
            Some(b"\x1b[M \xdf\xbf!".as_slice())
        );
        assert_eq!(report(mode, 2015, 0, event), None);
        assert_eq!(report(mode, 0, 2015, event), None);
    }

    #[test]
    fn tracking_modes_restrict_motion_and_inactive_modes_report_nothing() {
        let drag = MouseEvent::Motion(Some(Button::Middle));
        let hover = MouseEvent::Motion(None);
        let sgr = TermMode::SGR_MOUSE;
        assert_eq!(report(sgr, 0, 0, MouseEvent::Press(Button::Left)), None);
        assert_eq!(report(sgr | TermMode::MOUSE_REPORT_CLICK, 0, 0, drag), None);
        assert_eq!(report(sgr | TermMode::MOUSE_DRAG, 0, 0, hover), None);
        assert_eq!(
            report(sgr | TermMode::MOUSE_DRAG, 0, 0, drag).as_deref(),
            Some(b"\x1b[<33;1;1M".as_slice())
        );
        assert_eq!(
            report(sgr | TermMode::MOUSE_MOTION, 0, 0, hover).as_deref(),
            Some(b"\x1b[<35;1;1M".as_slice())
        );
    }

    #[test]
    fn wheels_report_in_all_directions_without_legacy_coordinate_limits_in_sgr() {
        let mode = TermMode::MOUSE_REPORT_CLICK | TermMode::SGR_MOUSE;
        for (direction, expected) in [
            (WheelDirection::Up, "\x1b[<64;501;301M"),
            (WheelDirection::Down, "\x1b[<65;501;301M"),
            (WheelDirection::Left, "\x1b[<66;501;301M"),
            (WheelDirection::Right, "\x1b[<67;501;301M"),
        ] {
            assert_eq!(
                report(mode, 500, 300, MouseEvent::Wheel(direction)).as_deref(),
                Some(expected.as_bytes())
            );
        }
    }

    #[test]
    fn terminal_sequences_negotiate_tracking_and_encoding_separately() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut processor: Processor = Processor::new();
        let press = MouseEvent::Press(Button::Left);
        let drag = MouseEvent::Motion(Some(Button::Left));
        processor.advance(&mut term, b"\x1b[?9h\x1b[?1006h");
        assert_eq!(report(*term.mode(), 0, 0, press), None);

        processor.advance(&mut term, b"\x1b[?1002h");
        assert_eq!(
            report(*term.mode(), 0, 0, drag).as_deref(),
            Some(b"\x1b[<32;1;1M".as_slice())
        );

        processor.advance(&mut term, b"\x1b[?1005h\x1b[?1000h");
        assert_eq!(report(*term.mode(), 0, 0, drag), None);
        assert_eq!(
            report(*term.mode(), 0, 0, press).as_deref(),
            Some(b"\x1b[M !!".as_slice())
        );

        processor.advance(&mut term, b"\x1b[?1000l");
        assert_eq!(report(*term.mode(), 0, 0, press), None);
    }
}
