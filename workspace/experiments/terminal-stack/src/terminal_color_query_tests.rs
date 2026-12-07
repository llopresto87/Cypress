use super::*;
use alacritty_terminal::vte::ansi::NamedColor;

fn expected_color(code: &str, rgb: (u8, u8, u8)) -> String {
    let (r, g, b) = rgb;
    format!("\x1b]{code};rgb:{r:02x}{r:02x}/{g:02x}{g:02x}/{b:02x}{b:02x}\x07")
}

fn replies(sink: &EventSink) -> Vec<String> {
    sink.0
        .lock()
        .unwrap()
        .events
        .drain(..)
        .map(|event| match event {
            TerminalEvent::PtyWrite(reply) => reply,
            other => panic!("unresolved reply: {other:?}"),
        })
        .collect()
}

#[test]
fn color_queries_resolve_at_exact_stream_position_with_both_terminators() {
    let sink = EventSink::default();
    let mut term = Term::new(Config::default(), &TermSize::new(80, 24), sink.clone());
    let mut parser = session_processor();
    let palette = &terminal_palette::current();
    let mut query = |term: &Term<EventSink>| sink.resolve_color_query(term, palette);
    let feed = b"\x1b]4;1;#123456;1;?;1;#fedcba;1;?\x07\x1b[c\x1b]10;?;?;?\x1b\\\
                 \x1b]11;#0a1b2c\x07\x1b]11;?\x07\x1b]111\x07\x1b]11;?\x07\
                 \x1b]104;1\x07\x1b]4;1;?\x07";
    for byte in feed {
        parser
            .advance_guarded_with_color_queries(
                &mut term,
                std::slice::from_ref(byte),
                allow_terminal_character,
                &mut query,
            )
            .unwrap();
    }
    let st = |code, rgb| expected_color(code, rgb).replace('\x07', "\x1b\\");
    assert_eq!(
        replies(&sink),
        [
            expected_color("4;1", (0x12, 0x34, 0x56)),
            expected_color("4;1", (0xfe, 0xdc, 0xba)),
            "\x1b[?6c".to_owned(),
            st("10", palette.foreground),
            st("11", palette.background),
            st("12", palette.cursor),
            expected_color("11", (0x0a, 0x1b, 0x2c)),
            expected_color("11", palette.background),
            expected_color("4;1", palette.ansi[1]),
        ]
    );
    assert_eq!(term.colors()[NamedColor::Background], None);
    assert_eq!(term.colors()[1], None);
}

#[test]
fn color_queries_resolve_in_order_during_synchronized_end_or_expiry() {
    for expire in [false, true] {
        let sink = EventSink::default();
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), sink.clone());
        let mut parser = session_processor();
        let palette = terminal_palette::current();
        let mut query = |term: &Term<EventSink>| sink.resolve_color_query(term, &palette);
        parser
            .advance_guarded_with_color_queries(
                &mut term,
                b"\x1b[?2026h\x1b]12;#123456\x07\x1b]12;?\x07\x1b[c\x1b]12;#332211\x07\x1b]12;?\x07",
                allow_terminal_character,
                &mut query,
            )
            .unwrap();
        assert!(replies(&sink).is_empty());
        assert_eq!(term.colors()[NamedColor::Cursor], None);
        if expire {
            let deadline = parser.sync_timeout().sync_timeout().unwrap();
            assert!(
                expire_synchronized_output(&mut parser, &mut term, deadline, &mut query).unwrap()
            );
        } else {
            parser
                .advance_guarded_with_color_queries(
                    &mut term,
                    b"\x1b[?2026l",
                    allow_terminal_character,
                    &mut query,
                )
                .unwrap();
        }
        assert_eq!(
            replies(&sink),
            [
                expected_color("12", (0x12, 0x34, 0x56)),
                "\x1b[?6c".to_owned(),
                expected_color("12", (0x33, 0x22, 0x11)),
            ]
        );
    }
}

#[test]
fn color_requests_share_the_existing_reply_budget() {
    let sink = EventSink::default();
    let mut term = Term::new(Config::default(), &TermSize::new(80, 24), sink.clone());
    let mut parser = session_processor();
    let palette = terminal_palette::current();
    let mut query = |term: &Term<EventSink>| sink.resolve_color_query(term, &palette);
    let mut feed = b"\x1b]11;?\x07".repeat(MAX_REPLY_EVENTS - 1);
    feed.extend_from_slice(b"\x1b[c\x1b]10;?\x07");
    parser
        .advance_guarded_with_color_queries(&mut term, &feed, allow_terminal_character, &mut query)
        .unwrap();
    assert!(sink.0.lock().unwrap().overflow);
    let replies = replies(&sink);
    assert_eq!(replies.len(), MAX_REPLY_EVENTS);
    assert_eq!(replies.last().map(String::as_str), Some("\x1b[?6c"));
}

#[test]
fn guarded_osc_four_accepts_sixteen_pairs_and_rejects_an_oversized_operation_atomically() {
    let sink = EventSink::default();
    let mut term = Term::new(Config::default(), &TermSize::new(80, 24), sink.clone());
    let mut parser = session_processor();
    let palette = &terminal_palette::current();
    let mut query = |term: &Term<EventSink>| sink.resolve_color_query(term, palette);
    let mut request = String::from("\x1b]4");
    for index in 0..16 {
        request.push_str(&format!(";{index};?"));
    }
    request.push('\x07');
    parser
        .advance_guarded_with_color_queries(
            &mut term,
            request.as_bytes(),
            allow_terminal_character,
            &mut query,
        )
        .unwrap();
    let expected = (0..16)
        .map(|index| expected_color(&format!("4;{index}"), palette.ansi[index]))
        .collect::<Vec<_>>();
    assert_eq!(replies(&sink), expected);

    let oversized = format!("\x1b]4;1;#ff0000{}\x07\x1b[c", ";1;?".repeat(16));
    let failure = OutputLimitExceeded::OscColorParameters { maximum_pairs: 16 };
    assert_eq!(
        parser.advance_guarded_with_color_queries(
            &mut term,
            oversized.as_bytes(),
            allow_terminal_character,
            &mut query,
        ),
        Err(failure)
    );
    assert_eq!(term.colors()[1], None);
    assert!(replies(&sink).is_empty());
    assert_eq!(
        parser.advance_guarded_with_color_queries(
            &mut term,
            b"\x1b[c",
            allow_terminal_character,
            &mut query
        ),
        Err(failure)
    );
}

/// The terminal palette is its own setting: a query reports the colours the
/// terminal actually draws with, not the interface theme's, and a colour the
/// program set itself still wins over both.
#[test]
fn color_queries_report_the_selected_palette_and_program_colors_still_win() {
    use terminal_palette::{Mode, Overrides, Token};
    let mut overrides = Overrides::NONE;
    overrides.set(Token::Ansi(1), Some((1, 2, 3)));
    overrides.set(Token::Cursor, Some((200, 100, 50)));
    // The light terminal palette with two edits, whatever the interface theme.
    terminal_palette::with_test_state(Mode::Light, overrides, || {
        let sink = EventSink::default();
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), sink.clone());
        let mut parser = session_processor();
        let palette = terminal_palette::current();
        assert_eq!(palette.background, terminal_palette::LIGHT.background);
        let mut query = |term: &Term<EventSink>| sink.resolve_color_query(term, &palette);
        let feed = b"\x1b]10;?\x07\x1b]11;?\x07\x1b]12;?\x07\x1b]4;1;?\x07\x1b]4;2;?\x07\
                     \x1b]4;2;#445566\x07\x1b]4;2;?\x07\x1b]11;#778899\x07\x1b]11;?\x07";
        parser
            .advance_guarded_with_color_queries(
                &mut term,
                feed,
                allow_terminal_character,
                &mut query,
            )
            .unwrap();
        assert_eq!(
            replies(&sink),
            [
                expected_color("10", terminal_palette::LIGHT.foreground),
                expected_color("11", terminal_palette::LIGHT.background),
                expected_color("12", (200, 100, 50)),
                expected_color("4;1", (1, 2, 3)),
                expected_color("4;2", terminal_palette::LIGHT.ansi[2]),
                expected_color("4;2", (0x44, 0x55, 0x66)),
                expected_color("11", (0x77, 0x88, 0x99)),
            ]
        );
    });
}
