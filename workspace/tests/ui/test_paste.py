"""Paste chords, the multiline paste warning and its question, and the
clipboard read (SPEC-0002 §4.3's paste chord and §4.4), black box on the
shared driver (§6.11).

The multiline-paste warning is a setting, off in a fresh profile (§6.5 W):
a scenario that exercises the question pre-seeds it on (`WARNING_ON`, the
saved `appearance.confirm_multiline_paste: true`); every other scenario runs
with it off, as the owner's default. Shell modes (§6.11
`fixtures.shell_modes`): the probe reads raw and sets bracketed paste only
when asked; `ordinary` is bash with bracketed paste off through INPUTRC. The
question takes the window's foot row (the status bar's row) with its text on
the left; whether it shows is read as a differential of that slot.
"""
from __future__ import annotations

import time
import unittest

from driver import Session, wait_for
from test_keyboard import LEFT, ONE, RIGHT, away_and_back, menu_item, own_selection, settled

SLOT = (0, 844, 700, 26)            # the foot row's left half: the question's text, the status otherwise
CANCEL = (-181, -17)                # the question's first button (from the right and bottom edges)
BUTTONS = (1205, 841, 215, 16)      # where the question's two buttons draw (the stop strip's, one row lower)
TEXT = "S1\nS2\n"
WARNING_ON = {"appearance": {"confirm_multiline_paste": True}}
BRACKETED = (b"\x1b[200~", b"\x1b[201~")


def prose() -> str:
    """The owner's case (§8): 600 lines of prose, 40 000 bytes, LF line ends."""
    words = "the orchard valve opens at dawn and the pump waits for the evening tide ".split()
    lines = []
    for number in range(600):
        width = 66 if number < 400 else 65
        line, index = f"Line {number + 1:03d}:", number
        while len(line) < width:
            line += " " + words[index % len(words)]
            index += 1
        lines.append(line[:width] + "\n")
    text = "".join(lines)
    assert len(text.encode()) == 40000
    return text


def paste_by(session: Session, gesture: str) -> None:
    """Paste by one of the four gestures a black box can drive (a text drop
    has no XDND source on the private display, §10 class 2)."""
    if gesture == "Shift+Insert":
        session.key("shift+Insert")
    elif gesture == "Ctrl+Shift+V":
        session.key("ctrl+shift+v")
    elif gesture == "the menu's Paste":
        session.click(*ONE, button=3)
        menu_item(session, ONE, 1)
    else:                                   # a middle click, PRIMARY
        session.click(*ONE, button=2)


def grows(log, before: bytes, timeout: float = 3.0) -> bytes:
    """What the probe logged after `before`, once it has stopped growing."""
    deadline = time.monotonic() + timeout
    seen = log.read_bytes()
    while time.monotonic() < deadline:
        time.sleep(0.3)
        now = log.read_bytes()
        if now == seen and len(now) > len(before):
            break
        seen = now
    return log.read_bytes()[len(before):]


def without_focus_reports(data: bytes) -> bytes:
    return data.replace(b"\x1b[I", b"").replace(b"\x1b[O", b"")


class Paste(unittest.TestCase):

    longMessage = False     # a frame is megabytes: a failure prints its message only

    def asks(self, session: Session, quiet: bytes, gesture: str) -> None:
        self.assertNotEqual(settled(session, SLOT), quiet, f"{gesture} showed no paste question")

    def test_ctrl_shift_v_pastes_what_shift_insert_pastes(self):
        # CTRL_SHIFT_V_PASTES_ON_LINUX: the same clipboard and mode give the
        # same bytes by either key (the warning off, the default).
        with Session() as session:
            session.open_console()
            log = session.start_probe("chord")
            own_selection(session, "pasted-once")
            before = log.read_bytes()
            session.key("shift+Insert")
            by_insert = grows(log, before)
            before = log.read_bytes()
            session.key("ctrl+shift+v")
            by_chord = grows(log, before)
            self.assertEqual(by_chord, by_insert, f"Ctrl+Shift+V gave {by_chord!r}")

    def test_multiline_paste_runs_at_once_in_a_shell_while_the_warning_is_off(self):
        # MULTILINE_PASTE_IS_SENT_AT_ONCE_WHILE_THE_WARNING_IS_OFF, fresh
        # profile: no question, the text whole and at once, and the line
        # typed next and its Enter reach the shell.
        with self.subTest(shell="bash pinned ordinary: each line runs as it arrives"), \
                Session(shell_mode="ordinary") as session:
            session.open_console()
            own_selection(session, "touch ~/OFF1\ntouch ~/OFF2\n")
            quiet = settled(session, SLOT)
            session.key("shift+Insert")
            time.sleep(0.8)
            self.assertEqual(settled(session, SLOT), quiet, "a question was shown with the warning off")
            wait_for(lambda: session.marker("OFF2") is not None, timeout=3, what="both pasted lines to run")
            self.assertEqual(session.marker("OFF1"), "", "the first pasted line did not run")
            session.type_line("touch ~/NEXT")
            wait_for(lambda: session.marker("NEXT") is not None, timeout=3, what="the line typed after the paste")
        with self.subTest(shell="bash as is (bracketed): the block waits for Enter"), Session() as session:
            session.open_console()
            own_selection(session, "touch ~/BR1\ntouch ~/BR2\n")
            quiet = settled(session, SLOT)
            session.key("shift+Insert")
            time.sleep(0.8)
            self.assertEqual(settled(session, SLOT), quiet, "a question was shown with the warning off")
            self.assertEqual((session.marker("BR1"), session.marker("BR2")), (None, None),
                             "a bracketed line ran before Enter")
            session.key("Return")
            wait_for(lambda: session.marker("BR2") is not None, timeout=3,
                     what="the pasted block to run on Enter")
            self.assertEqual(session.marker("BR1"), "", "the bracketed block lost its first line")

    def test_long_prose_reaches_a_ticking_agent_whole_ten_times_while_the_warning_is_off(self):
        # MULTILINE_PASTE_IS_SENT_AT_ONCE_WHILE_THE_WARNING_IS_OFF, the owner's
        # case (§8, AC-15): 600 lines, 40 000 bytes, into a raw reader with
        # 2004 and 1004 on printing every 100 ms (Codex, Claude Code, OpenCode),
        # ten times by each paste key; each paste is the whole bracketed text,
        # once, and the `ok` and Return typed after it follow it. A paste lost
        # to another check (§7.4 PASTE_REFUSED_BETWEEN_THE_GESTURE_AND_THE_TEXT)
        # fails here with the bytes that arrived.
        text = prose()
        expected = BRACKETED[0] + text.encode() + BRACKETED[1]
        for gesture in ("Shift+Insert", "Ctrl+Shift+V"):
            with self.subTest(gesture=gesture), Session() as session:
                session.open_console()
                log = session.start_probe("agent", "--modes", "2004,1004", "--tick", "0.1")
                own_selection(session, text)
                quiet = settled(session, SLOT)
                for attempt in range(1, 11):
                    before = log.read_bytes()
                    paste_by(session, gesture)
                    deadline = time.monotonic() + 6
                    while (len(without_focus_reports(log.read_bytes()[len(before):])) < len(expected)
                           and time.monotonic() < deadline):
                        time.sleep(0.1)
                    pasted = without_focus_reports(grows(log, before))
                    self.assertEqual(settled(session, SLOT), quiet,
                                     f"paste {attempt} by {gesture} showed a question with the warning off")
                    self.assertTrue(pasted == expected,
                                    f"paste {attempt} by {gesture} delivered {len(pasted)} bytes "
                                    f"(head {pasted[:24]!r}, tail {pasted[-24:]!r}), "
                                    f"not the {len(expected)}-byte bracketed text")
                    before = log.read_bytes()
                    session.type("ok")
                    session.key("Return")
                    self.assertEqual(without_focus_reports(grows(log, before)), b"ok\r",
                                     f"the line typed after paste {attempt} by {gesture} did not follow it")

    def test_a_paste_with_the_warning_off_still_passes_the_text_check(self):
        # §7.4 WARNING_OFF_PASTE_SKIPS_THE_TEXT_CHECKS, security's negative
        # controls at the send path, once per gesture a black box can drive:
        # the probe reads raw with bracketed paste off (ordinary), the warning
        # off. Refused text writes no byte; text that only looks like a
        # control (class 4) and U+2028/U+2029 arrive as text; CR, CRLF and LF
        # are each one break, sent as CR (class 5). A text drop is GREEN 51's
        # review (no XDND source on the private display).
        cases = (
            ("a backslash-e lookalike of the end marker", "\\e[201~", "\\e[201~".encode()),
            ("a full-width lookalike of the end marker", "\uff3b201~", "\uff3b201~".encode()),
            ("U+2028 and U+2029", "a\u2028b\u2029c", "a\u2028b\u2029c".encode()),
            ("a lone CR", "a\rb", b"a\rb"),
            ("CRLF", "a\r\nb", b"a\rb"),
            ("LF", "a\nb", b"a\rb"),
            ("an ESC that ends bracketing", "a\n\x1b[201~b\n", b""),
            ("NEL", "a\u0085b", b""),
            ("65 537 bytes, over the limit", "a" * 65537, b""),
        )
        for gesture in ("Shift+Insert", "Ctrl+Shift+V", "the menu's Paste", "a middle click"):
            with self.subTest(gesture=gesture), Session() as session:
                session.open_console()
                log = session.start_probe("checked")
                quiet = settled(session, SLOT)
                for name, text, sent in cases:
                    with self.subTest(gesture=gesture, text=name):
                        own_selection(session, text, "primary" if gesture == "a middle click" else "clipboard")
                        before = log.read_bytes()
                        paste_by(session, gesture)
                        got = grows(log, before, timeout=2.0)
                        if settled(session, SLOT) != quiet:
                            session.key("Escape")   # a question or a notice: clear it for the next case
                            time.sleep(0.5)
                        self.assertEqual(got, sent, f"{name} by {gesture} wrote {got[:40]!r}")

    def test_bracketed_multiline_paste_is_sent_at_once(self):
        # BRACKETED_MULTILINE_PASTE_IS_SENT_WITHOUT_ASKING, the warning on (P1).
        with Session(workspace=WARNING_ON) as session:
            session.open_console()
            log = session.start_probe("agent", "--modes", "2004,1004", "--tick", "0.1")
            own_selection(session, "A\nB\n")
            quiet = settled(session, SLOT)
            before = log.read_bytes()
            session.key("shift+Insert")
            time.sleep(0.5)
            self.assertEqual(settled(session, SLOT), quiet, "a raw bracketed reader was asked")
            self.assertEqual(grows(log, before), b"\x1b[200~A\nB\n\x1b[201~")

    def test_question_holds_the_keyboard_on_cancel_and_enter_or_space_acts(self):
        # ORDINARY_MULTILINE_PASTE_ASKS_FIRST and PASTE_QUESTION_ENTER_ACTIVATES_THE_FOCUSED_BUTTON,
        # the warning on.
        with Session(shell_mode="ordinary", workspace=WARNING_ON) as session:
            session.open_console()
            own_selection(session, "touch ~/QA\ntouch ~/QB\n")
            quiet = settled(session, SLOT)
            session.key("shift+Insert")
            time.sleep(1)
            self.asks(session, quiet, "Shift+Insert")
            self.assertIsNone(session.marker("QA"), "the paste was written while asking")
            session.key("Return")                   # on Cancel, the default
            time.sleep(0.5)
            self.assertEqual(settled(session, SLOT), quiet, "Enter on Cancel left the question up")
            self.assertIsNone(session.marker("QA"), "Enter on Cancel pasted")
            session.key("shift+Insert")
            time.sleep(0.5)
            session.key("Tab")                      # to Paste anyway
            session.key("space")
            wait_for(lambda: session.marker("QB") is not None, timeout=3, what="the pasted commands")
            self.assertEqual((session.marker("QA"), session.marker("QB")), ("", ""))

    def test_question_keys_wrap_back_to_cancel_and_ring_the_focused_button(self):
        # STRIP_KEYS_MOVE_ACROSS_ITS_BUTTONS_AND_KEEP_A_RING, the paste strip
        # (R70.4, increment 51): bash pinned ordinary, the warning on, the
        # question on Cancel. An even number of navigation keys, a turn apart,
        # returns to Cancel, and Up moves nowhere on the one-row strip (R72.1),
        # so the press writes nothing and answers the question; Shift+Tab from
        # Cancel rings Paste anyway as Tab does (the buttons' region equals its
        # frame after Tab). One start per case: a failing case pastes.
        def press(session: Session, keys: list[str]) -> None:
            for key in keys:
                session.key(key)
                time.sleep(0.3)
            time.sleep(0.2)

        with self.subTest(case="Shift+Tab rings Paste anyway"), \
                Session(shell_mode="ordinary", workspace=WARNING_ON) as session:
            session.open_console()
            own_selection(session, "touch ~/R1\ntouch ~/R2\n")
            session.key("shift+Insert")
            time.sleep(0.5)
            on_cancel = settled(session, BUTTONS)
            press(session, ["Tab"])
            on_paste = settled(session, BUTTONS)
            self.assertNotEqual(on_paste, on_cancel, "the buttons' region shows no ring move (a test defect)")
            session.key("Escape")
            time.sleep(0.5)
            session.key("shift+Insert")
            time.sleep(0.5)
            press(session, ["shift+Tab"])
            self.assertEqual(settled(session, BUTTONS), on_paste, "Shift+Tab from Cancel did not ring Paste anyway")
        for keys, last in ((["Tab", "Tab"], "Return"),
                           (["shift+Tab", "shift+Tab"], "Return"),
                           (["Right", "Right"], "space"),
                           (["Up"], "Return")):
            case = f"{', '.join(keys)}, {last}"
            with self.subTest(case=case), Session(shell_mode="ordinary", workspace=WARNING_ON) as session:
                session.open_console()
                own_selection(session, "touch ~/K1\ntouch ~/K2\n")
                quiet = settled(session, SLOT)
                session.key("shift+Insert")
                time.sleep(0.5)
                self.asks(session, quiet, "Shift+Insert")
                press(session, keys)
                session.key(last)
                time.sleep(1)
                self.assertEqual((session.marker("K1"), session.marker("K2")), (None, None), f"{case} pasted")
                self.assertEqual(settled(session, SLOT), quiet, f"{case} left the question up")

    def test_question_survives_output_modes_focus_reports_and_resize(self):
        # PASTE_QUESTION_STAYS_UNTIL_ANSWERED and PASTE_ANYWAY_SENDS_EXACTLY_THE_CAPTURED_TEXT:
        # one disturbance per subtest, each ended by Paste anyway (Tab, Space);
        # the warning on.
        disturbances = {
            "a ticking program": (("--tick", "0.1"), lambda s: time.sleep(1.5)),
            "focus reports (1004)": (("--modes", "1004"), lambda s: time.sleep(1.5)),
            "a window resize": ((), lambda s: (s.xdotool("windowsize", s.window, 1200, 800, settle=1.0),
                                               s.xdotool("windowsize", s.window, 1438, 873, settle=1.0))),
        }
        for name, (options, disturb) in disturbances.items():
            with self.subTest(disturbance=name), Session(workspace=WARNING_ON) as session:
                session.open_console()
                log = session.start_probe("asked", *options)
                own_selection(session, TEXT)
                quiet = settled(session, SLOT)
                before = log.read_bytes()
                session.key("shift+Insert")
                time.sleep(0.5)
                self.asks(session, quiet, "Shift+Insert")
                disturb(session)
                self.asks(session, quiet, f"the question, after {name},")
                session.key("Tab")
                session.key("space")
                self.assertEqual(without_focus_reports(grows(log, before)), b"S1\rS2\r")
        with self.subTest(disturbance="bracketed paste turned on while asking"), \
                Session(shell_mode="ordinary", workspace=WARNING_ON) as session:
            session.open_console()
            own_selection(session, TEXT)
            log = session.home / "late.log"
            quiet = settled(session, SLOT)
            session.type_line(f"sleep 2; exec {session.dirs['bin'] / 'probe'} {log} --modes 2004")
            session.key("shift+Insert")             # while sleep reads nothing
            time.sleep(0.5)
            self.asks(session, quiet, "Shift+Insert")
            wait_for(log.exists, timeout=5, what="the probe with bracketed paste on")
            time.sleep(0.5)
            self.asks(session, quiet, "the question, after the mode change,")
            session.key("Tab")
            session.key("space")
            self.assertEqual(grows(log, b""), b"\x1b[200~S1\nS2\n\x1b[201~")

    def test_question_is_withdrawn_only_by_another_pane_or_the_pane_ending(self):
        # PASTE_QUESTION_IS_WITHDRAWN_ONLY_BY_A_PANE_CHANGE_OR_END, the warning on.
        with Session(workspace=WARNING_ON) as session:
            session.open_console()
            other = session.start_probe("other")
            session.open_console()
            asked = session.start_probe("asked")
            own_selection(session, "touch ~/W1\ntouch ~/W2\n")
            with self.subTest(withdrawn_by="another pane selected"):
                session.click(*RIGHT)
                quiet = settled(session, SLOT)
                session.key("shift+Insert")
                time.sleep(0.5)
                self.asks(session, quiet, "Shift+Insert")
                session.click(*LEFT)
                time.sleep(0.5)
                self.assertEqual(settled(session, SLOT), quiet, "the question outlived the pane change")
                time.sleep(1)
                self.assertEqual((other.read_bytes(), asked.read_bytes()), (b"", b""))
        with Session(shell_mode="ordinary", workspace=WARNING_ON) as session:
            session.open_console()
            other = session.start_probe("other")
            session.open_console()
            own_selection(session, "touch ~/W1\ntouch ~/W2\n")
            with self.subTest(withdrawn_by="the pane's program ending"):
                quiet = settled(session, SLOT)
                session.type_line("sleep 2; exit")
                session.key("shift+Insert")
                time.sleep(0.5)
                self.asks(session, quiet, "Shift+Insert")
                time.sleep(3)
                self.assertEqual(settled(session, SLOT), quiet, "the question outlived its pane's program")
                self.assertEqual(other.read_bytes(), b"")
                self.assertEqual((session.marker("W1"), session.marker("W2")), (None, None))

    def test_a_click_in_the_asking_pane_keeps_the_question(self):
        # PASTE_QUESTION_IS_WITHDRAWN_ONLY_BY_A_PANE_CHANGE_OR_END (R73.1, §7.4
        # PASTE_QUESTION_WITHDRAWN_BY_ITS_OWN_PANE): a click in the asking pane's
        # own grid is no pane change, so the question stays as it was drawn and
        # keeps the keyboard on Cancel; Enter then closes it and the probe
        # receives no byte, neither the text nor the Enter. The warning on.
        with Session(workspace=WARNING_ON) as session:
            session.open_console()
            log = session.start_probe("clicked")
            own_selection(session, TEXT)
            quiet = settled(session, SLOT)
            session.key("shift+Insert")
            time.sleep(0.5)
            self.asks(session, quiet, "Shift+Insert")
            question = settled(session, SLOT)
            session.click(*ONE)
            time.sleep(0.5)
            self.assertEqual(settled(session, SLOT), question,
                             "a click in the asking pane withdrew or changed the question")
            session.key("Return")                   # on Cancel
            time.sleep(0.8)
            self.assertEqual(log.read_bytes(), b"", "Enter after a click in the asking pane reached the program")
            self.assertEqual(settled(session, SLOT), quiet, "Enter on Cancel left the question up")

    def test_paste_anyway_sends_the_captured_text_after_the_clipboard_changes(self):
        # PASTE_ANYWAY_SENDS_EXACTLY_THE_CAPTURED_TEXT, security's class-2 path
        # (the re-check of GREEN 51): the clipboard changes while the question
        # shows, so a Paste anyway that read the clipboard again would send the
        # new text. The captured text, and only it, arrives. The warning on.
        with Session(workspace=WARNING_ON) as session:
            session.open_console()
            log = session.start_probe("asked")
            own_selection(session, TEXT)
            quiet = settled(session, SLOT)
            before = log.read_bytes()
            session.key("shift+Insert")
            time.sleep(0.5)
            self.asks(session, quiet, "Shift+Insert")
            own_selection(session, "SWAPPED1\nSWAPPED2\n")
            time.sleep(0.3)
            session.key("Tab")                      # to Paste anyway
            session.key("space")
            got = grows(log, before)
            self.assertEqual(got, b"S1\rS2\r", f"Paste anyway wrote {got[:60]!r}, not the captured text")

    def test_paste_question_keeps_the_keyboard_across_a_window_deactivation(self):
        # INLINE_QUESTION_KEEPS_THE_KEYBOARD_ACROSS_A_WINDOW_DEACTIVATION, the
        # paste question: asked over a probe with the keyboard on Cancel, another
        # window takes the focus and the app's window is activated again, then
        # Enter: the paste is cancelled (the question goes) and the probe
        # receives no byte, neither the text nor the Enter. The warning on.
        with Session(workspace=WARNING_ON) as session:
            session.open_console()
            log = session.start_probe("held")
            own_selection(session, TEXT)
            quiet = settled(session, SLOT)
            session.key("shift+Insert")
            time.sleep(0.5)
            self.asks(session, quiet, "Shift+Insert")
            away_and_back(session)
            self.asks(session, quiet, "the question, after the window came back,")
            session.key("Return")                   # on Cancel
            time.sleep(0.8)
            self.assertEqual(log.read_bytes(), b"", "Enter after the window came back reached the program")
            self.assertEqual(settled(session, SLOT), quiet, "Enter on Cancel left the question up")

    def test_enter_works_after_cancel_or_withdrawal(self):
        # CANCEL_OR_WITHDRAWAL_NEVER_BLOCKS_ENTER: the probe in ordinary mode
        # (2004 off), the warning on; after each way out, `ok` and Return log
        # exactly `ok\r`.
        with Session(workspace=WARNING_ON) as session:
            session.open_console()
            other = session.start_probe("other")
            session.open_console()
            log = session.start_probe("asked")
            own_selection(session, TEXT)
            for way in ("Cancel", "Escape", "another pane selected and back"):
                with self.subTest(way_out=way):
                    session.click(*RIGHT)
                    session.key("shift+Insert")
                    time.sleep(0.5)
                    if way == "Cancel":
                        session.click(*CANCEL)
                    elif way == "Escape":
                        session.key("Escape")
                    else:
                        session.click(*LEFT)
                        time.sleep(0.4)
                        session.click(*RIGHT)
                    time.sleep(0.5)
                    before = log.read_bytes()
                    session.type("ok")
                    session.key("Return")
                    self.assertEqual(grows(log, before), b"ok\r")
            self.assertEqual(other.read_bytes(), b"")

    def test_a_40000_byte_clipboard_pastes_whole_ten_times(self):
        # CLIPBOARD_WITHIN_THE_LIMIT_PASTES_EVERY_TIME (§8: ": " and 39 998 "a"),
        # the warning off, the default.
        text = ": " + "a" * 39998
        with Session() as session:
            session.open_console()
            log = session.start_probe("large")
            own_selection(session, text)
            for attempt in range(1, 11):
                with self.subTest(paste=attempt):
                    before = log.read_bytes()
                    session.key("shift+Insert")
                    deadline = time.monotonic() + 5
                    while len(log.read_bytes()) - len(before) < 40000 and time.monotonic() < deadline:
                        time.sleep(0.1)
                    time.sleep(0.3)
                    self.assertEqual(len(log.read_bytes()) - len(before), 40000)

    def test_paste_question_does_not_resize_the_pty(self):
        # PASTE_QUESTION_LEAVES_THE_PTY_SIZE_UNCHANGED: a regression guard; it
        # passes today (UIB-023's cause escaped once, 84c58e5). The warning on.
        with Session(shell_mode="ordinary", workspace=WARNING_ON) as session:
            session.open_console()
            session.type_line("trap 'echo WINCH >> ~/W' WINCH")
            time.sleep(0.4)
            own_selection(session, "echo one\necho two\n")
            quiet = settled(session, SLOT)
            session.key("shift+Insert")
            time.sleep(0.8)
            self.asks(session, quiet, "Shift+Insert")
            session.key("Escape")
            time.sleep(0.8)
            self.assertIsNone(session.marker("W"), "showing the question resized the PTY")


if __name__ == "__main__":
    unittest.main()
