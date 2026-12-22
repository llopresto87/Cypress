"""Stop terminal and Clear history (SPEC-0002 §4.2), black box on the shared
driver (§6.11).

The confirmation is the inline strip of `dynamic_panes/stop_terminal.rs`
(`Confirmation`): a 32 px row of the window's outer column, directly above
the status bar while no notice shows, with its two 112 px buttons at the
right edge, Keep first. Its points below are derived from that layout, not
read from a screenshot, because no build shows it yet (UIB-002, UIB-003).
"""
from __future__ import annotations

import time
import unittest
from pathlib import Path

from driver import Session, wait_for
from test_keyboard import away_and_back, reaches, settled

ONE = (860, 400)                    # the single console's grid
PANE_MENU = (1278, 90)              # the single console's header "..." button
MENU_ITEM_X = 1299                  # inside the pane menu, however it is shifted to fit
STOP_ITEM_Y, CLEAR_ITEM_Y = 118, 166
STRIP = (1205, 810, 215, 16)        # where the strip's buttons draw, clear of the cursor and borders
KEEP = (-181, -48)                  # the strip's Keep button (from the right and bottom edges)
GRID = (295, 120, 1130, 600)        # grid rows above the prompt row, one console
FIVE_ROWS = (295, 120, 1130, 80)    # the grid's rows 1 to 5, above the prompt row and its cursor block


def alive(pid: int) -> bool:
    try:
        state = Path(f"/proc/{pid}/stat").read_text().rpartition(")")[2].split()[0]
    except OSError:
        return False
    return state != "Z"


def choose(session: Session, control: str, opener: str) -> None:
    """Choose Stop terminal or Clear history... from the pane menu, opened by
    its chord (then the keyboard) or by its header button (then the pointer).
    The chord highlights the first active item, Stop terminal; the inactive
    ones (Review terminal screen, with accessibility off) are skipped by the
    arrow keys."""
    if opener == "Ctrl+Shift+M":
        session.key("ctrl+shift+m")
        time.sleep(0.4)
        if control != "Stop":
            session.key("Down")
        session.key("Return")
    else:
        session.click(*PANE_MENU)
        time.sleep(0.4)
        session.click(MENU_ITEM_X, STOP_ITEM_Y if control == "Stop" else CLEAR_ITEM_Y)
    time.sleep(0.5)


def history(session: Session) -> bytes:
    """The grid one page up into the history, then back to live output."""
    session.key("shift+Page_Up")
    time.sleep(0.3)
    frame = settled(session, GRID)
    session.key("shift+Page_Down")
    time.sleep(0.3)
    return frame


class ConsoleControls(unittest.TestCase):

    longMessage = False     # a frame is megabytes: a failure prints its message only

    def test_stop_and_clear_ask_with_keep_focused_and_keep_changes_nothing(self):
        # CONSOLE_CONTROL_ASKS_WITH_KEEP_FOCUSED and KEEP_LEAVES_THE_CONSOLE_AS_IT_WAS.
        with Session() as session:
            console = session.open_console()
            session.type_line("clear; seq 1 120")
            time.sleep(0.5)
            for control in ("Stop", "Clear"):
                for opener in ("Ctrl+Shift+M", "pane menu by pointer"):
                    for keep in ("Enter", "Escape", "Keep by pointer"):
                        with self.subTest(control=control, opener=opener, keep=keep):
                            session.click(*ONE)
                            time.sleep(0.3)
                            quiet = settled(session, STRIP)
                            scrolled = history(session)
                            choose(session, control, opener)
                            self.assertNotEqual(settled(session, STRIP), quiet,
                                                f"{control} showed no confirmation")
                            if keep == "Keep by pointer":
                                session.click(*KEEP)
                            else:
                                session.key("Return" if keep == "Enter" else "Escape")
                            time.sleep(0.5)
                            self.assertTrue(alive(console), "Keep stopped the program")
                            self.assertEqual(history(session), scrolled, "Keep changed the history")
                            reaches(session, f"K{control[0]}{opener[0]}{keep[:2]}", console=console)

    def test_confirmed_stop_ends_the_program_and_keeps_the_screen(self):
        with Session() as session:
            console = session.open_console()
            session.type_line("clear; seq 1 5")
            time.sleep(0.5)
            # Rows 1 to 5 only: an ended session draws no cursor block, and the
            # cursor is not part of the screen the tile keeps.
            screen = settled(session, FIVE_ROWS)
            choose(session, "Stop", "Ctrl+Shift+M")
            session.key("Tab")                              # from Keep to Stop terminal
            session.key("Return")
            try:
                wait_for(lambda: not alive(console), timeout=3, what="the shell to end")
            except AssertionError:
                self.fail("confirmed Stop left the program running")
            self.assertEqual(settled(session, FIVE_ROWS), screen, "the tile lost the screen it had")

    def test_confirmed_clear_drops_history_and_keeps_the_screen(self):
        with Session() as session:
            session.open_console()
            session.type_line("clear; seq 1 120")
            time.sleep(0.5)
            screen = settled(session, GRID)
            choose(session, "Clear", "Ctrl+Shift+M")
            session.key("Tab")                              # from Keep to Clear history
            session.key("Return")
            time.sleep(0.5)
            self.assertEqual(history(session), settled(session, GRID),
                             "Shift+Page Up still scrolls into the saved history")
            self.assertEqual(settled(session, GRID), screen, "Clear changed the screen")

    def test_strip_keys_wrap_back_to_keep_and_ring_the_focused_button(self):
        # STRIP_KEYS_MOVE_ACROSS_ITS_BUTTONS_AND_KEEP_A_RING, the Stop and Clear
        # strip (R70.4): asked by Ctrl+Shift+M over history (`seq 1 120`, so
        # Clear history... is offered), the keyboard on Keep. An even number
        # of navigation keys, a turn apart, returns to Keep, so the press
        # keeps; and Shift+Tab from Keep rings Clear history as Tab does (the
        # strip region equals its frame after Tab). One start per case: a
        # failing case leaves the strip up or the history gone. Up and Down
        # move nowhere on the one-row strip (R72.1), so Up or Down then Return
        # keeps. That Tab, Return still clears is
        # test_confirmed_clear_drops_history_and_keeps_the_screen.
        def asked(session: Session, control: str) -> tuple[int, bytes, bytes]:
            console = session.open_console()
            session.type_line("clear; seq 1 120")
            time.sleep(0.5)
            quiet = settled(session, STRIP)
            scrolled = history(session)
            choose(session, control, "Ctrl+Shift+M")
            return console, quiet, scrolled

        def press(session: Session, keys: list[str]) -> None:
            for key in keys:
                session.key(key)
                time.sleep(0.3)
            time.sleep(0.2)

        with self.subTest(case="Clear history: Shift+Tab rings Clear history"), Session() as session:
            asked(session, "Clear")
            on_keep = settled(session, STRIP)
            press(session, ["Tab"])
            on_clear = settled(session, STRIP)
            self.assertNotEqual(on_clear, on_keep, "the strip region shows no ring move (a test defect)")
            session.key("Escape")
            time.sleep(0.5)
            choose(session, "Clear", "Ctrl+Shift+M")
            press(session, ["shift+Tab"])
            self.assertEqual(settled(session, STRIP), on_clear,
                             "Shift+Tab from Keep did not ring Clear history")
        for control, keys, last in (("Clear", ["Tab", "Tab"], "Return"),
                                    ("Clear", ["shift+Tab", "shift+Tab"], "Return"),
                                    ("Stop", ["Right", "Right"], "space"),
                                    ("Clear", ["Up"], "Return"),
                                    ("Clear", ["Down"], "Return")):
            with self.subTest(case=f"{control}: {', '.join(keys)}, {last}"), Session() as session:
                console, quiet, scrolled = asked(session, control)
                press(session, keys)
                session.key(last)
                time.sleep(0.5)
                self.assertTrue(alive(console), f"{', '.join(keys)}, {last} stopped the program")
                self.assertEqual(history(session), scrolled, f"{', '.join(keys)}, {last} changed the history")
                self.assertEqual(settled(session, STRIP), quiet, f"{', '.join(keys)}, {last} left the strip up")
                reaches(session, f"W{control[0]}{keys[0][0]}", console=console)

    def test_inline_confirmation_keeps_the_keyboard_across_a_window_deactivation(self):
        # INLINE_QUESTION_KEEPS_THE_KEYBOARD_ACROSS_A_WINDOW_DEACTIVATION, Stop and
        # Clear: the question up with the keyboard on Keep over a probe, another
        # window takes the focus and the app's window is activated again, then
        # Enter: Keep runs (the strip goes, the program runs on) and the probe
        # receives no byte. The console gets history first: without it Clear
        # history... is inactive and the menu's arrow keys skip it.
        with Session() as session:
            console = session.open_console()
            session.type_line("seq 1 120")
            time.sleep(0.5)
            log = session.start_probe("held")
            for control in ("Stop", "Clear"):
                with self.subTest(control=control):
                    session.click(*ONE)
                    time.sleep(0.3)
                    quiet = settled(session, STRIP)
                    choose(session, control, "Ctrl+Shift+M")
                    self.assertNotEqual(settled(session, STRIP), quiet,
                                        f"{control} showed no confirmation")
                    before = log.read_bytes()
                    away_and_back(session)
                    session.key("Return")
                    time.sleep(0.5)
                    received = log.read_bytes()[len(before):]
                    self.assertEqual(received, b"", f"Enter after the window came back reached the "
                                                    f"program ({received!r})")
                    self.assertTrue(alive(console), "the program was stopped")
                    self.assertEqual(settled(session, STRIP), quiet, "Enter on Keep left the confirmation up")


if __name__ == "__main__":
    unittest.main()
