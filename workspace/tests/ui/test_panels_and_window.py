"""SPEC-0002 §4.6 black box: Search project, the carried sidebar, refresh and
window placement (UIB-004, 006, 008, 032, 037).

Each scenario but the window one is differential: it compares a region of the
window with the same region in a state the contract says it must equal, so no
pixel value is pinned here. Points and regions are window-relative positions
of the release layout at 1x on the driver's 1440x900 display, read from
screenshots of the running app; `NEUTRAL` is where the pointer rests before a
region is read, inside a console and outside every region, so no hover or
tooltip lands in a compared frame.
"""
from __future__ import annotations

import json
import os
import signal
import subprocess
import time
import unittest

import driver
import fixtures
from driver import Session, wait_for

SIDEBAR = (0, 60, 282, 778)
STATUS_BAR = (0, 840, 1438, 33)
INSPECTOR = (990, 60, 448, 778)
SEARCH_RESULTS = (12, 361, 258, 270)    # the result rows, pager and status, below the query
NEUTRAL = (630, 750)
SPECIFICATIONS = (95, 324)              # sidebar main page: Specifications
FIRST_RECORD = (120, 269)               # a records page: its first row
SIDEBAR_BACK = (20, 88)                 # a drill page: Back (on the main page, a label)
SIDEBAR_REFRESH = (253, 207)            # a records page: Refresh
FIRST_TERMINAL_LINE = (330, 128)        # the first line of a console's screen
NEW_WORKSPACE = (675, 29)               # top bar with one workspace: +
# The top bar with two workspaces: the shown chip is wide, the other narrow.
CHIP_1 = (562, 29)
CHIP_2_NARROW = (674, 29)
SEARCH_BUTTON = (802, 29)               # the search field, narrowed to a button
CLOSE_WORKSPACE = (415, 151)            # on the Close workspace card window

TWO_X = "Xft.dpi: 192\n"
SAVED_WINDOW = {"width": 1438, "height": 873}
TOP_BAR_AT_2X = 2 * 58                  # the top bar is 58 px tall at 1x


def irrigation_schedule(plant) -> None:
    """The §8 fixture: one Markdown file with 30 matches of `valve`."""
    (plant / "docs/graph/specs/SPEC-0002-irrigation-schedule.md").write_text(
        "---\nstatus: draft\n---\n\n# SPEC-0002: irrigation schedule\n\n"
        + "".join(f"- step {n}: the valve opens for zone {n}\n" for n in range(1, 31)))


def settled(session: Session, region) -> bytes:
    """The region once two reads 0.4 s apart agree, the pointer at rest."""
    session.xdotool("mousemove", *session.at(*NEUTRAL), settle=0.3)
    last = session.frame(region)

    def same():
        nonlocal last
        time.sleep(0.4)
        now, last = last, session.frame(region)
        return now == last
    wait_for(same, timeout=10, what="a still frame")
    return last


def card(session: Session) -> tuple[int, int]:
    """The root origin of the one confirmation card window now shown."""
    def find():
        for window in session.xdotool("search", "--onlyvisible", "--pid", session.app.pid,
                                      settle=0).split():
            values = dict(line.split("=", 1) for line in session.xdotool(
                "getwindowgeometry", "--shell", window, settle=0).split())
            if int(values["WIDTH"]) < 1000:
                return int(values["X"]), int(values["Y"])
        return None
    return wait_for(find, what="the confirmation card")


class SearchAndSidebars(unittest.TestCase):

    def test_reopened_search_shows_its_kept_results_whole(self):
        """REOPENED_SEARCH_SHOWS_ITS_KEPT_RESULTS_WHOLE (UIB-008)."""
        with Session(projects=("orchard-demo",)) as session:
            irrigation_schedule(session.plants[0])
            session.open_project_console()
            session.key("ctrl+shift+k")
            empty = settled(session, SEARCH_RESULTS)
            session.type_line("valve")
            wait_for(lambda: session.frame(SEARCH_RESULTS) != empty, what="the results")
            shown = settled(session, SEARCH_RESULTS)
            session.key("Escape")
            session.key("ctrl+shift+k")
            self.assertTrue(settled(session, SEARCH_RESULTS) == shown,
                            "Search project reopened by Ctrl+Shift+K does not show the "
                            "result rows it showed before Escape")

    def test_closing_a_workspace_keeps_what_a_switch_keeps(self):
        """CLOSING_A_WORKSPACE_KEEPS_THE_SIDEBAR_A_SWITCH_KEEPS (UIB-032)."""
        regions = {"sidebar": SIDEBAR, "status bar": STATUS_BAR, "inspector": INSPECTOR}
        with Session(projects=("orchard-demo",)) as session:
            session.open_console()                  # V: a plain terminal, selected
            session.click(*NEW_WORKSPACE)           # W, shown beside it
            session.open_project_console()
            session.click(*SPECIFICATIONS)          # the sidebar on a drill page
            session.click(*FIRST_RECORD)
            session.key("Return")                   # its record in the inspector
            session.click(*CHIP_1)                  # a plain switch from W to V
            switched = {name: settled(session, region) for name, region in regions.items()}
            session.click(*CHIP_2_NARROW)
            session.key("ctrl+shift+q")
            x, y = card(session)
            session.xdotool("mousemove", x + CLOSE_WORKSPACE[0], y + CLOSE_WORKSPACE[1],
                            "click", 1, settle=1)   # W closes, V is shown in its place
            closed = {name: settled(session, region) for name, region in regions.items()}
            self.assertEqual([name for name in regions if closed[name] != switched[name]], [],
                             "after closing W these regions differ from a plain switch to V")

    def test_unchanged_refresh_keeps_the_document_current(self):
        """UNCHANGED_REFRESH_KEEPS_THE_DOCUMENT_CURRENT (UIB-004)."""
        with Session(projects=("orchard-demo",)) as session:
            session.open_project_console()
            session.click(*SPECIFICATIONS)          # a records page with Refresh
            session.click(*NEUTRAL)                 # the keyboard back in the console
            session.type_line("clear; printf 'src/irrigation.py\\n'")
            session.click(*FIRST_TERMINAL_LINE)     # opens Source, with Go to byte and paging
            current = settled(session, INSPECTOR)
            session.click(*SIDEBAR_REFRESH)
            time.sleep(2)                           # the refresh of a one-file plant ends
            try:
                wait_for(lambda: session.frame(INSPECTOR) == current, timeout=5,
                         what="the inspector as it was")
            except driver.Timeout:
                self.fail("a Refresh that changed no byte left the open document's reader "
                          "status, Go to byte or paging different from before it")

    def test_search_with_no_project_never_opens_a_page_later(self):
        """SEARCH_WITH_NO_PROJECT_NEVER_OPENS_A_PAGE_LATER (UIB-037), in its
        start form: the app starts on an empty workspace beside A."""
        with Session(projects=("orchard-demo",)) as session:
            session.open_project_console()          # A, on its main page
            session.click(*NEW_WORKSPACE)           # an empty workspace, shown
            session.relaunch()
            session.click(*SEARCH_BUTTON)           # no project in context
            session.click(*CHIP_1)                  # A is shown
            first = settled(session, SIDEBAR)
            session.click(*SIDEBAR_BACK)
            self.assertTrue(first == settled(session, SIDEBAR),
                            "A's sidebar shows a page the earlier search opened, not its "
                            "main page")


class Window(unittest.TestCase):

    def test_a_terminated_app_saves_its_layout(self):
        """UIB-S03: a logout's or `kill`'s SIGTERM and SIGHUP save what the
        window close saves, also with a confirmation card open."""
        for name, signum, keys in (("SIGTERM", signal.SIGTERM, ()), ("SIGHUP", signal.SIGHUP, ()),
                                   ("SIGTERM, a card open", signal.SIGTERM, ("ctrl+shift+w",))):
            with self.subTest(ended_by=name), Session() as session:
                session.open_console()
                session.open_console()
                for key in keys:
                    session.key(key)
                    time.sleep(0.5)
                os.kill(session.app.pid, signum)
                wait_for(lambda: session.app.poll() is not None, timeout=10, what="the app to exit")
                nodes = json.loads(session.workspace_json()).get("layout", {}).get("nodes", [])
                self.assertEqual(len(nodes), 3, "a split of two consoles is not in the saved layout")

    def test_window_opens_with_its_top_bar_on_screen_at_2x(self):
        """WINDOW_OPENS_WITH_ITS_TOP_BAR_ON_SCREEN (UIB-006): Xft.dpi 192, a
        saved 1438x873 window, five launches at each top bar height; the bound
        reads the height in effect (58 logical px at Full, 29 at Half)."""
        with Session() as session:
            subprocess.run(["xrdb", "-merge"], input=TWO_X.encode(), env=session.env,
                           check=True, timeout=10)
            height = driver.GEOMETRY[1]
            off = []
            for bar, appearance, top_bar in (("Full", {}, TOP_BAR_AT_2X),
                                             ("Half", {"top_bar_height": "half"}, TOP_BAR_AT_2X // 2)):
                for launch in range(1, 6):
                    # Closed first: the closing app saves its own profile, so the
                    # saved window and height are written after it exits.
                    session.key("alt+F4")
                    wait_for(lambda: session.app.poll() is not None, timeout=10, what="the app to exit")
                    fixtures.workspace_json(session.dirs["config"], window=SAVED_WINDOW,
                                            **({"appearance": appearance} if appearance else {}))
                    session._start_app()
                    info = session._x(["xwininfo", "-id", session.window]).stdout.decode()
                    top = int(next(line.split(":")[1] for line in info.splitlines()
                                   if "Absolute upper-left Y" in line))
                    title = int(session._x(["xprop", "-id", session.window, "_NET_FRAME_EXTENTS"])
                                .stdout.decode().split("=")[1].split(",")[2])
                    if top - title < 0 or top + top_bar > height:
                        off.append(f"{bar}, launch {launch}: client top y={top}, title bar {title} px")
            self.assertEqual(off, [], "the title bar or the top bar is off the 900 px screen")

if __name__ == "__main__":
    unittest.main()
