"""Middle-click, edge autoscroll, Shift+click and triple-click (SPEC-0002
§4.4's middle-click contracts and §4.5's selection contracts), black box on
the shared driver (§6.11).

One console fills the work area; two sit side by side, the first on the left.
Either way the left console's grid starts at the window-relative point
GRID_ORIGIN; a cell is CELL wide and high (read from screenshots of the
release build at 1440x900).
"""
from __future__ import annotations

import time
import unittest

from driver import Session, wait_for
from test_keyboard import ONE, RIGHT, own_selection, settled
from test_paste import grows

GRID_ORIGIN = (298, 119)        # the top-left corner of the first cell
CELL = (8.97, 17)
PANE_HEADER = (860, 90)         # above the grid's top edge, inside the pane
PANE_NOTICE = (560, 80, 700, 22)  # one console's header, where its input notice shows
LEFT_HEADER = (450, 90)         # an empty spot of the left console's header, two consoles


def cell(column: int, row: int) -> tuple[int, int]:
    """The window-relative centre of a 1-based grid cell."""
    return (round(GRID_ORIGIN[0] + (column - 0.5) * CELL[0]),
            round(GRID_ORIGIN[1] + (row - 0.5) * CELL[1]))


def click(session: Session, point, *, repeat: int = 1, button: int = 1, shift: bool = False) -> None:
    x, y = session.at(*point)
    argv = ["mousemove", x, y]
    if shift:
        argv += ["keydown", "shift"]
    argv += ["click", "--repeat", repeat, "--delay", 80, button]
    if shift:
        argv += ["keyup", "shift"]
    session.xdotool(*argv, settle=0.3)


def copied(session: Session) -> str:
    own_selection(session, "BEFORE-COPY")
    session.key("ctrl+shift+c")
    time.sleep(0.3)
    return session.selection()


def clipboard_empty_notice(session: Session) -> bytes:
    """The pane header once Shift+Insert, with CLIPBOARD cleared, has said "The
    clipboard has no text to paste" in the console holding the keyboard."""
    session._x(["xsel", "-b", "-c"], check=False)
    session.key("shift+Insert")
    time.sleep(0.5)
    return settled(session, PANE_NOTICE)


def close_selected_console(session: Session) -> None:
    session.key("ctrl+shift+w")
    time.sleep(0.5)
    session.key("Tab")                          # the Close console card's confirm
    session.key("Return")
    time.sleep(0.6)


class Selection(unittest.TestCase):

    longMessage = False     # a frame is megabytes: a failure prints its message only

    def test_middle_click_pastes_primary(self):
        # MIDDLE_CLICK_PASTES_PRIMARY: a probe without tracking receives by a
        # middle click on PRIMARY what Shift+Insert gives for the same text.
        with Session() as session:
            session.open_console()
            log = session.start_probe("primary")
            own_selection(session, "primary-text")
            before = log.read_bytes()
            session.key("shift+Insert")
            by_insert = grows(log, before)
            own_selection(session, "primary-text", which="primary")
            own_selection(session, "not-this", which="clipboard")
            before = log.read_bytes()
            click(session, cell(10, 10), button=2)
            self.assertEqual(grows(log, before), by_insert, "middle-click did not paste PRIMARY")

    def test_a_console_selection_is_what_middle_click_pastes_and_sets_primary(self):
        # CONSOLE_SELECTION_IS_WHAT_MIDDLE_CLICK_PASTES and
        # CONSOLE_SELECTION_SETS_PRIMARY_ON_X11: a word selected in the left
        # console is what a middle click pastes into the probe on the right,
        # and what another X client reads from PRIMARY; a newer selection
        # replaces it.
        with Session() as session:
            session.open_console()
            session.type_line("clear; echo PICKED NEWER")
            time.sleep(0.5)
            session.open_console()                      # beside the first
            log = session.start_probe("middle")         # no tracking, no bracketing
            click(session, cell(3, 1), repeat=2)        # PICKED
            click(session, RIGHT, button=2)
            self.assertEqual(grows(log, b""), b"PICKED",
                             "a middle click did not paste the console selection")
            self.assertEqual(session.selection("primary"), "PICKED",
                             "the console selection is not PRIMARY")
            click(session, cell(10, 1), repeat=2)       # NEWER
            before = log.read_bytes()
            click(session, RIGHT, button=2)
            self.assertEqual(grows(log, before), b"NEWER",
                             "a newer selection did not replace the older one")

    def test_closing_the_pane_forgets_its_selection_for_middle_click(self):
        # CLOSING_THE_PANE_FORGETS_ITS_SELECTION_FOR_MIDDLE_CLICK: once the
        # console the selection came from is closed, a middle click in the
        # probe writes nothing and says there is no selected text.
        with Session() as session:
            session.open_console()
            session.type_line("clear; echo PICKED")
            time.sleep(0.5)
            session.open_console()
            log = session.start_probe("forgets")
            click(session, cell(3, 1), repeat=2)        # PICKED
            click(session, RIGHT, button=2)             # selects the probe's console too
            self.assertEqual(grows(log, b""), b"PICKED",
                             "the selection did not paste while its console was open")
            session.click(*LEFT_HEADER)
            close_selected_console(session)             # the probe fills the work area
            before = log.read_bytes()
            click(session, ONE, button=2)
            said = settled(session, PANE_NOTICE)
            self.assertEqual(grows(log, before), b"",
                             "a middle click pasted the selection of a closed console")
            self.assertNotEqual(said, clipboard_empty_notice(session),
                                "the middle click used the clipboard wording, not the selection-empty notice")

    def test_middle_click_with_no_selected_text_says_so_at_once(self):
        # MIDDLE_CLICK_WITH_NO_SELECTED_TEXT_SAYS_SO_AT_ONCE: no Workspace
        # selection and PRIMARY cleared: nothing is written and the pane
        # header shows a notice well inside the 750 ms read deadline, worded unlike
        # the clipboard-empty notice Shift+Insert gives.
        with Session() as session:
            session.open_console()
            log = session.start_probe("nothing")
            session._x(["xsel", "-p", "-c"], check=False)
            quiet = settled(session, PANE_NOTICE)
            x, y = session.at(*cell(10, 10))
            start = time.monotonic()
            session.xdotool("mousemove", x, y, "click", 2, settle=0)
            wait_for(lambda: session.frame(PANE_NOTICE) != quiet, timeout=3,
                     interval=0.02, what="a notice after the middle click")
            took = time.monotonic() - start
            self.assertLess(took, 0.5, f"the notice took {took:.2f} s: the click waited on a reader")
            said = settled(session, PANE_NOTICE)
            self.assertEqual(log.read_bytes(), b"", "a middle click with nothing selected wrote bytes")
            self.assertNotEqual(said, clipboard_empty_notice(session),
                                "the middle click used the clipboard wording, not the selection-empty notice")

    def test_drag_past_the_top_edge_scrolls_and_extends_the_selection(self):
        with Session() as session:
            session.open_console()
            session.type_line("clear; seq -f 'ROW%03g' 1 200; stty size > ~/ROWS")
            rows = int(wait_for(lambda: session.marker("ROWS"), what="the grid size").split()[0])
            time.sleep(0.5)
            x, y = session.at(*cell(3, rows - 2))
            top_x, top_y = session.at(*PANE_HEADER)
            session.xdotool("mousemove", x, y, "mousedown", 1, settle=0.1)
            session.xdotool("mousemove", top_x, top_y, settle=1.0)     # held above the top edge
            session.xdotool("mouseup", 1, settle=0.3)
            lines = [line for line in copied(session).splitlines() if line.startswith("ROW")]
            self.assertGreater(len(lines), rows,
                               f"the copy holds {len(lines)} ROW lines, the grid {rows} rows")

    def test_shift_click_extends_the_selection(self):
        with Session() as session:
            session.open_console()
            session.type_line("clear; seq -f 'ROW%03g' 1 20")
            time.sleep(0.5)
            click(session, cell(2, 10), repeat=2)          # ROW010
            click(session, cell(6, 14), shift=True)       # the last cell of ROW014
            self.assertEqual([line.rstrip() for line in copied(session).splitlines()],
                             [f"ROW{n:03d}" for n in range(10, 15)])

    def test_triple_click_selects_the_whole_wrapped_line(self):
        with Session() as session:
            session.open_console()
            line = "TRI " + " ".join(f"w{n:03d}" for n in range(1, 61))   # wider than the grid
            session.type_line("clear; echo TRI $(seq -f 'w%03g' 1 60)")
            time.sleep(0.5)
            click(session, cell(2, 1), repeat=3)
            self.assertEqual(copied(session).rstrip("\n"), line)


if __name__ == "__main__":
    unittest.main()
