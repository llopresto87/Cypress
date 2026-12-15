"""Middle-click, edge autoscroll, Shift+click and triple-click (SPEC-0002
§4.4's MIDDLE_CLICK_PASTES_PRIMARY and §4.5's selection contracts), black
box on the shared driver (§6.11).

One console fills the work area. Its grid starts at the window-relative
point GRID_ORIGIN; a cell is CELL wide and high (read from screenshots of the
release build at 1440x900).
"""
from __future__ import annotations

import time
import unittest

from driver import Session, wait_for
from test_keyboard import own_selection, settled
from test_paste import SLOT, grows

GRID_ORIGIN = (298, 119)        # the top-left corner of the first cell
CELL = (8.97, 17)
PANE_HEADER = (860, 90)         # above the grid's top edge, inside the pane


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


class Selection(unittest.TestCase):

    longMessage = False     # a frame is megabytes: a failure prints its message only

    def test_middle_click_pastes_primary(self):
        # MIDDLE_CLICK_PASTES_PRIMARY, and BRACKETED_PASTE_INTO_A_LINE_READER_ASKS_FIRST
        # for this gesture.
        with Session() as session:
            session.open_console()
            log = session.start_probe("primary")
            with self.subTest(reader="probe without tracking"):
                own_selection(session, "primary-text")
                before = log.read_bytes()
                session.key("shift+Insert")
                by_insert = grows(log, before)
                own_selection(session, "primary-text", which="primary")
                own_selection(session, "not-this", which="clipboard")
                before = log.read_bytes()
                click(session, cell(10, 10), button=2)
                self.assertEqual(grows(log, before), by_insert, "middle-click did not paste PRIMARY")
        with Session(shell_mode="line_reader") as session:
            session.open_console()
            session.type_line("printf '\\033[?2004h'")
            time.sleep(0.4)
            with self.subTest(reader="line reader with bracketed paste printed on"):
                own_selection(session, "touch ~/M1\ntouch ~/M2\n", which="primary")
                quiet = settled(session, SLOT)
                click(session, cell(10, 10), button=2)
                time.sleep(0.5)
                self.assertNotEqual(settled(session, SLOT), quiet, "middle-click showed no paste question")
                self.assertEqual((session.marker("M1"), session.marker("M2")), (None, None))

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
