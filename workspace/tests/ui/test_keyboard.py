"""Keyboard ownership, the right bar and exited-pane copy (SPEC-0002 §4.1,
§4.2's copy pair and §4.6's right-bar and empty-workspace contracts), black
box on the shared driver (§6.11). Every keyboard outcome is read by the
driver's keyboard oracle: exact nonce content in one shell's marker (or the
exact byte log of a probe pane), and no byte anywhere else. A visual outcome
is a differential frame: the same window region in two states the contract
says are equal, each captured settled.

Coordinates are window-relative points of the release layout at 1440x900,
read from screenshots of the running app; the layout each holds for is named
beside it. A project console runs the host's login shell, so `project_console`
`exec`s the fixture shell in it, for a known PID and no network.
"""
from __future__ import annotations

import base64
import json
import subprocess
import time
import unittest

import driver
from driver import POINTS, REGIONS, Session, wait_for

# Top bar, one workspace.
OVERFLOW = (1208, 29)            # the "..." overflow button
RENAME_WORKSPACE = (1193, 279)   # its "Rename workspace" item
# Its other items, at the same x: one row, 24 px, each.
NEXT_CONSOLE, NEXT_ATTENTION, ARRANGE_PANES, TERMINAL_REFERENCES = (
    (1193, y) for y in (135, 159, 183, 207))
# One console filling the work area, a plain terminal or a project console.
PANE_MENU = (1278, 90)           # its header's "..." button
PANE_MENU_RENAME = (1299, 238)   # that menu's "Rename" item
PANE_TITLE = (290, 72, 870, 34)  # its header left of the harness label: the title
RIGHT_BAR = (1409, 29)           # the Document inspector's top-bar button
BOOKMARKS = (488, 29)            # the top bar's Bookmarks button
NEW_WORKSPACE = (675, 29)        # "+" beside a single chip
CHIP = (570, 29)                 # the single chip, "Workspace 1"
CHIP_FACE = (551, 14, 190, 30)   # its whole face
# Top bar, two workspaces, the first shown (the search field folds to an icon).
CHIP_2_FROM_1 = (674, 29)
CHIP_1_FROM_2 = (562, 29)
SEARCH_ICON_OF_2 = (800, 29)
NEW_CONSOLE = (1129, 29)         # the "+" right of the console count
SIDEBAR_BUTTON = (1368, 29)
# Bars, cards and panels.
DONE_ARRANGING = (1372, 79)
INSPECTOR_COLLAPSE = (1413, 89)          # the inspector header's own control, no document
INSPECTOR_COLLAPSE_WITH_DOCUMENT = (1413, 96)
DOCUMENT_CLOSE = (1403, 208)             # the document chip's x
BACK_TO_CONSOLE = (1370, 141)            # the list of terminal references' own button
SOURCE_TAB = (1125, 372)
SIDEBAR_TOGGLE = (253, 85)               # the sidebar's own collapse button
SIDEBAR_OVERVIEW = (82, 238)             # the sidebar's first destination
SIDEBAR_ALL_DOCUMENTS = (97, 668)        # its last destination: Document list and Search project
SEARCH_PROJECT_ROW = (94, 237)           # that page's own Search project row
SIDEBAR_SPECIFICATIONS = (96, 324)
FILTER_BY_PATH = (99, 239)               # a drill page's filter field, Specifications
FIRST_RECORD = (127, 269)                # that page's first record
PAGE_REFRESH = (253, 207)
NEXT_PAGE = (251, 711)                   # below a full first page of records
CLOSE_CONSOLE_CONFIRM = (874, 479)       # the Close console card's confirm button, and Close workspace's
KEEP_WORKSPACE = (740, 479)              # the Close workspace card's Keep
RESTORE_ALL = (697, 468)                 # the empty-workspace card's first button, minimized form
RESTORE_ALL_BESIDE_INSPECTOR = (473, 468)  # the same button, the inspector open
# Regions (x, y, width, height).
SIDEBAR = (0, 63, 280, 775)
STATUS_PROJECT = (0, 841, 280, 30)       # the status bar's project name, left of the dock
INSPECTOR = (990, 63, 446, 775)          # the inspector column, when open
PROJECTS_PANEL = (288, 63, 700, 383)
BOOKMARKS_PANEL = (420, 190, 698, 235)   # below its find field, above the empty card's buttons
# Each panel's title strip, above its field (no caret blinks in it), and the
# chord that opens it from a console.
PANELS = (("Projects", "ctrl+shift+p", (300, 70, 680, 50)),
          ("Bookmarks", "ctrl+shift+b", (430, 70, 680, 50)),
          ("Settings", "ctrl+shift+s", (860, 70, 560, 50)))
# Panes: one console fills the work area; two sit side by side; with the
# inspector open, two sit left of it.
ONE = (860, 400)
LEFT = (560, 400)
RIGHT = (1150, 400)
LEFT_BESIDE_INSPECTOR = (457, 450)
RIGHT_BESIDE_INSPECTOR = (811, 450)
BELOW_PANELS = (500, 600)                # in the one console, clear of an open panel
FIRST_ROW_OF_ONE = (330, 127)            # the first grid row's first word, one console
# Fields a click can claim.
QUERY = (99, 341)                        # the sidebar's Search project query
OUTLINE_TAB = (1197, 372)                # the reader's tabs, a Markdown document open
OUTLINE_FILTER = (1365, 414)
READER_FIND = (1414, 372)                # the reader's find button, Source tab
READER_FIND_FIELD = (1090, 422)
GO_TO_BYTE = (1299, 386)                 # Source of a non-Markdown file
# Settings, Shortcuts page.
SETTINGS_SHORTCUTS = (1234, 90)
SETTINGS_BODY = (1100, 600)
RESET_ALL_SHORTCUTS = (976, 774)         # the page scrolled to its end


def with_records(session: Session) -> Session:
    """The session's plant given twelve specs, two pages of the sidebar's
    list; "orchard" is in the first one's path only. Before the app starts."""
    specs = session.plants[0] / "docs" / "graph" / "specs"
    for number in range(2, 13):
        (specs / f"SPEC-{number:04}-furrow.md").write_text(f"# SPEC-{number:04}: furrow {number}\n")
    return session


def new_workspace(count: int) -> tuple[int, int]:
    """The "+" beside `count` chips, the first shown."""
    return 643 + 32 * count, 29


def close_workspace(count: int) -> tuple[int, int]:
    """The close-workspace x beside `count` chips, the first shown."""
    return 690 + 32 * count, 29


def project_console(session: Session) -> int:
    """Open the first registered project and replace its login shell with the
    fixture shell; returns that shell's PID."""
    session.open_project_console()
    before = session.prompts()
    session.type_line(f"exec {session.dirs['bin'] / 'fixture-shell'} -i")
    return wait_for(lambda: session.prompts() - before, timeout=10,
                    what="the fixture shell in the project console").pop()


def typed(session: Session, marker: str, *, console: int | None = None, others=(),
          fields=None) -> tuple[int, int]:
    """The keyboard oracle in its size form: the nonce and the grid size come
    from one typed line. Returns the console's (rows, columns)."""
    oracle = session.keyboard_oracle(marker, console=console, others=others, fields=fields)
    session.type_line(f"{oracle.command}; stty size > ~/{marker}-size")
    oracle.verify()
    size = wait_for(lambda: session.marker(f"{marker}-size"), what="the grid size")
    rows, columns = size.split()
    return int(rows), int(columns)


def reaches(session: Session, marker: str, **oracle) -> None:
    """The keyboard oracle: the next typed command reaches exactly its console."""
    check = session.keyboard_oracle(marker, **oracle)
    session.type_line(check.command)
    check.verify()


def probe_receives(test: unittest.TestCase, session: Session, log, text: str) -> None:
    """The keyboard oracle in a probe pane: its byte log gains exactly `text`."""
    before = log.read_bytes()
    session.type(text)
    time.sleep(0.5)
    test.assertEqual(log.read_bytes()[len(before):], text.encode(),
                     f"the probe pane did not receive exactly {text!r}")


def gains(logs, act) -> dict[str, bytes]:
    """What each probe received while `act` ran, the silent ones left out."""
    before = [log.read_bytes() for log in logs]
    act()
    time.sleep(0.5)
    return {log.stem: log.read_bytes()[len(old):] for log, old in zip(logs, before)
            if log.read_bytes() != old}


def more(session: Session, row: tuple[int, int]) -> None:
    """Choose the overflow menu's item at `row`."""
    session.click(*OVERFLOW)
    time.sleep(0.4)
    session.click(*row)


def two_probes(session: Session) -> list:
    """Two project consoles side by side, each a probe `prints` can write
    through, the right one selected."""
    logs = []
    for name in ("left", "right"):
        project_console(session)
        logs.append(session.start_probe(name, "--emit", str(session.home / f"{name}.emit")))
    return logs


def prints(session: Session, name: str, text: str) -> None:
    """The probe `name` of `two_probes` writes `text` to its console."""
    plan = session.home / f"{name}.plan"
    step = [0, base64.b64encode(text.encode()).decode()]
    plan.write_text(json.dumps({"on": "now", "steps": [step]}))
    plan.rename(session.home / f"{name}.emit")
    time.sleep(1)


def own_selection(session: Session, text: str, which: str = "clipboard") -> None:
    """Make `xsel` the owner of CLIPBOARD (or PRIMARY) holding `text`. It stays
    in the foreground, so the driver records its PID and stops it by that PID;
    it exits by itself when another client takes the selection."""
    source = session.root / f"selection-{time.monotonic_ns()}"
    source.write_text(text)
    flag = {"clipboard": "-b", "primary": "-p"}[which]
    session.processes.start(["sh", "-c", f'exec xsel --nodetach {flag} -i < "$0"', str(source)],
                            session.env, session.dirs["logs"] / "xsel.log")
    wait_for(lambda: session.selection(which) == text, what=f"{which} to hold the text")


def double_click(session: Session, point: tuple[int, int]) -> None:
    session.xdotool("mousemove", *session.at(*point), "click", "--repeat", "2",
                    "--delay", "80", "1", settle=0.3)


def menu_item(session: Session, pressed: tuple[int, int], row: int) -> None:
    """Click row `row` (0-based) of the terminal right-click menu opened at `pressed`."""
    x, y = session.at(*pressed)
    session.xdotool("mousemove", x + 12, y + 11 + 24 * row, "click", "1", settle=0.4)


def field_text(session: Session) -> str:
    """The text of the field holding the keyboard: Ctrl+A, Ctrl+C, `xsel -b`.
    CLIPBOARD is first replaced by a sentinel, because Ctrl+C in an empty
    field copies nothing and would leave an earlier read standing."""
    own_selection(session, "FIELD-NOT-COPIED")
    session.key("ctrl+a")
    session.key("ctrl+c")
    time.sleep(0.3)
    return session.selection()


def typed_into_field(session: Session, log, text: str, settle: float = 0.5) -> tuple[str, bytes]:
    """Type `text`, after `settle` seconds of the ticking probe's output turns;
    returns the field's text and what the probe received meanwhile."""
    time.sleep(settle)
    before = log.read_bytes()
    session.type(text)
    time.sleep(0.5)
    received = log.read_bytes()[len(before):]
    return field_text(session), received


def away_and_back(session: Session) -> None:
    """Another X client's window takes the focus (an `xmessage` decoy over
    the status bar, started and stopped by the driver by its PID), then the
    app's window is activated again."""
    title = f"decoy-{time.monotonic_ns()}"
    session.processes.start(["xmessage", "-geometry", "+1300+862", "-title", title, title],
                            session.env, session.dirs["logs"] / "xmessage.log")

    def decoy():
        try:
            return session.xdotool("search", "--onlyvisible", "--name", title, settle=0).split()
        except subprocess.CalledProcessError:
            return None
    session.xdotool("windowactivate", "--sync", wait_for(decoy, what="the decoy window")[-1],
                    settle=1.0)
    session.xdotool("windowactivate", "--sync", session.window, settle=1.0)


def settled(session: Session, region) -> bytes:
    """The region captured twice 200 ms apart and equal (§10 flakiness
    controls), with the pointer parked on the window's title bar."""
    session.xdotool("mousemove", *session.at(720, -880), settle=0.1)
    deadline = time.monotonic() + 3
    while True:
        first = session.frame(region)
        time.sleep(0.2)
        if session.frame(region) == first:
            return first
        if time.monotonic() > deadline:
            raise driver.Timeout(f"the region {region} never settled")


def open_reference(session: Session, at: tuple[int, int]) -> None:
    """Print SPEC-0001 in the console holding the keyboard and click it: the
    inspector opens on the plant's spec."""
    session.type_line("clear; echo SPEC-0001")
    time.sleep(0.4)
    session.click(*at)
    time.sleep(0.8)


def document_opened(test: unittest.TestCase, session: Session) -> None:
    """With the inspector open on the console's hint, SPEC-0001 printed in the
    project console beside it and clicked: the inspector shows a document."""
    hint = settled(session, INSPECTOR)
    session.click(*LEFT_BESIDE_INSPECTOR)
    open_reference(session, (338, 128))
    test.assertNotEqual(settled(session, INSPECTOR), hint, "no document opened")


def filtered(test: unittest.TestCase, session: Session, text: str, console) -> bytes:
    """On the Specifications drill page, its filter set to `text` and read
    back, then the console at `console` selected: the sidebar, settled."""
    session.click(*FILTER_BY_PATH)
    session.key("ctrl+a")
    session.key("BackSpace")
    session.type(text)
    time.sleep(0.8)
    test.assertEqual(field_text(session), text, "the field did not take the text")
    session.click(*console)
    time.sleep(0.4)
    return settled(session, SIDEBAR)


class KeyboardHandBack(unittest.TestCase):
    """KEYBOARD_RETURNS_TO_THE_CONSOLE_THAT_HAD_IT, HB-1 to HB-8 (§6.2), and
    the close of CLOSING_A_CONSOLE_HANDS_THE_KEYBOARD_TO_A_SURVIVOR."""

    longMessage = False     # a frame is megabytes: a failure prints its message only

    def test_closing_arrange_returns_the_keyboard(self):
        # Two consoles: Arrange opens only over more than one shown console, and
        # with one the Escape would go to the shell. The project console is the
        # left one.
        with Session(projects=("orchard-demo",)) as session:
            console = project_console(session)
            session.open_console()
            for page in ("main page", "Search project"):
                if page == "Search project":
                    session.key("ctrl+shift+k")
                    time.sleep(0.5)
                for close in ("Escape", "Done arranging"):
                    with self.subTest(page=page, close=close):
                        session.click(*LEFT)
                        session.key("ctrl+shift+F6")
                        time.sleep(0.4)
                        if close == "Escape":
                            session.key("Escape")
                        else:
                            session.click(*DONE_ARRANGING)
                        time.sleep(0.4)
                        fields = ({"sidebar query": REGIONS["sidebar query"]}
                                  if page == "Search project" else None)
                        reaches(session, f"A{page[0]}{close[0]}", console=console, fields=fields)

    def test_inspector_button_returns_the_keyboard(self):
        with Session(projects=("orchard-demo",)) as session:
            console = project_console(session)
            _, closed = typed(session, "IB0", console=console)
            session.click(*RIGHT_BAR)
            _, opened = typed(session, "IB1", console=console)
            self.assertLess(opened, closed, "the inspector did not open")
            session.click(*RIGHT_BAR)
            _, again = typed(session, "IB2", console=console)
            self.assertEqual(again, closed, "the inspector did not collapse")

    def test_leaving_the_sidebar_beside_an_open_document_returns_the_keyboard(self):
        # LEAVING_A_SURFACE_RETURNS_THE_KEYBOARD_TO_ITS_CONSOLE, a document
        # open in the inspector: it never takes the keyboard on the way back.
        with Session(projects=("orchard-demo",)) as session:
            console = project_console(session)
            session.click(*RIGHT_BAR)
            time.sleep(0.4)
            document_opened(self, session)
            for name, keys, marker in (("Escape from Search project", ("ctrl+shift+k", "Escape"), "DS"),
                                       ("hiding the left sidebar", ("ctrl+shift+F9",), "DH"),
                                       ("showing the left sidebar", ("ctrl+shift+F9",), "DW")):
                with self.subTest(leave=name):
                    session.click(*LEFT_BESIDE_INSPECTOR)
                    for key in keys:
                        session.key(key)
                        time.sleep(0.6)
                    reaches(session, marker, console=console)
            with self.subTest(keyboard="in the document"):
                open_reference(session, (338, 128))
                session.key("ctrl+shift+F9")
                time.sleep(0.6)
                session.type_line("touch ~/DD")
                time.sleep(0.6)
                self.assertIsNone(session.marker("DD"), "hiding the sidebar took the keyboard from the document")

    def test_plain_terminal_inspector_button_toggles_and_returns_the_keyboard(self):
        # PLAIN_TERMINAL_RIGHT_BAR_BUTTON_TOGGLES_THE_INSPECTOR as well.
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            console = session.open_console()
            _, closed = typed(session, "PB0", console=console)
            session.click(*RIGHT_BAR)
            _, opened = typed(session, "PB1", console=console)
            self.assertLess(opened, closed, "the right-bar button did not open the inspector")
            session.click(*INSPECTOR_COLLAPSE)
            _, collapsed = typed(session, "PB2", console=console)
            self.assertEqual(collapsed, closed, "the inspector's collapse control did not close it")
            session.click(*RIGHT_BAR)
            _, reopened = typed(session, "PB3", console=console)
            self.assertEqual(reopened, opened, "the right-bar button did not open it again")

    def test_refused_command_returns_the_keyboard(self):
        # Two panes: with one, today's reprojection hands the keyboard back.
        # The workspace cap is not reached: at nine workspaces the app disables
        # New workspace and hides "+", so no gesture asks for a tenth.
        with Session() as session:
            session.open_console()
            console = session.open_console()
            session.key("ctrl+shift+q")
            time.sleep(0.5)
            reaches(session, "RQ", console=console)

    def test_notice_strip_returns_the_keyboard(self):
        # Ctrl+Shift+F8 in a plain terminal shows "This terminal is not in a
        # project ..."; two panes, as above. The strip hides after about 7 s.
        with Session() as session:
            session.open_console()
            console = session.open_console()
            for before in ("no notice showing", "a notice already showing"):
                with self.subTest(before=before):
                    session.click(*RIGHT)
                    if before == "no notice showing":
                        time.sleep(8)
                    else:
                        session.key("ctrl+shift+F8")
                        time.sleep(1)
                        session.click(*RIGHT)
                    session.key("ctrl+shift+F8")
                    time.sleep(0.5)
                    reaches(session, f"NS{before[0]}", console=console)

    def test_search_chord_with_nothing_to_open_returns_the_keyboard(self):
        with Session() as session:
            console = session.open_console()
            session.key("ctrl+shift+k")
            time.sleep(0.5)
            reaches(session, "SK", console=console)

    def test_plain_terminal_sidebar_session_takes_and_returns_the_keyboard(self):
        # AN_ACTION_THAT_ASKS_FOR_TYPING_TAKES_THE_KEYBOARD and
        # LEAVING_A_SURFACE_RETURNS_THE_KEYBOARD_TO_ITS_CONSOLE as well.
        with Session(projects=("orchard-demo",)) as session:
            session.open_console()              # "No project": no project console yet
            log = session.start_probe("plain")
            with self.subTest(sidebar="No project"):
                session.key("ctrl+shift+e")
                session.type("zq")
                time.sleep(0.4)
                self.assertEqual(log.read_bytes(), b"",
                                 "keys typed in the sidebar session reached the terminal")
                session.key("Escape")
                probe_receives(self, session, log, "N7Q2")
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            session.open_console()              # carries orchard-demo
            log = session.start_probe("carried")
            idle = settled(session, SIDEBAR)
            with self.subTest(sidebar="a drill page of the carried project"):
                session.key("ctrl+shift+e")
                session.key("Return")           # drill into the first destination
                time.sleep(0.4)
                # Escape until the session ends, at most twice: once for a Back
                # that acts, once to leave. It has ended when the sidebar is
                # drawn as before the session (its main page, no focus ring).
                for _ in range(2):
                    session.key("Escape")
                    time.sleep(0.4)
                    if settled(session, SIDEBAR) == idle:
                        break
                self.assertEqual(settled(session, SIDEBAR), idle,
                                 "two Escapes did not end the sidebar session")
                self.assertEqual(log.read_bytes(), b"", "the session's keys reached the terminal")
                probe_receives(self, session, log, "K4M8")

    def test_closing_the_terminal_menu_returns_the_keyboard(self):
        with Session() as session:
            console = session.open_console()
            session.type_line("clear; echo MENUWORD")
            for close in ("Escape", "Copy"):
                with self.subTest(close=close):
                    session.click(*ONE)
                    if close == "Copy":
                        double_click(session, FIRST_ROW_OF_ONE)
                    session.click(*ONE, button=3)
                    if close == "Escape":
                        session.key("Escape")
                    else:
                        menu_item(session, ONE, 0)
                        self.assertEqual(session.selection(), "MENUWORD")
                    time.sleep(0.3)
                    reaches(session, f"TM{close[0]}", console=console)

    def test_closing_a_nested_console_hands_the_keyboard_to_a_survivor(self):
        # CLOSING_A_CONSOLE_HANDS_THE_KEYBOARD_TO_A_SURVIVOR. Split below, not
        # split right: Ctrl+Shift+V becomes paste on Linux (§6.4).
        for confirm in ("keyboard", "pointer"):
            with self.subTest(confirm=confirm), Session() as session:
                session.open_console()
                session.open_console()                      # beside the first
                session.open_console("ctrl+shift+h")        # below the second: a nested split
                session.key("ctrl+shift+w")
                time.sleep(0.5)
                if confirm == "keyboard":
                    session.key("Tab")
                    session.key("Return")
                else:
                    session.click(*CLOSE_CONSOLE_CONFIRM)
                time.sleep(0.6)
                reaches(session, f"NC{confirm[0]}")         # whichever survivor is selected


class Surfaces(unittest.TestCase):
    """AN_ACTION_THAT_ASKS_FOR_TYPING_TAKES_THE_KEYBOARD,
    LEAVING_A_SURFACE_RETURNS_THE_KEYBOARD_TO_ITS_CONSOLE,
    CLICKING_INTO_AN_OPEN_FIELD_KEEPS_THE_KEYBOARD_THERE,
    WINDOW_DEACTIVATION_KEEPS_A_CLAIMED_FIELD,
    RENAME_WORKSPACE_FROM_THE_MENU_EDITS_THE_CHIP,
    RENAME_CONSOLE_FROM_THE_PANE_MENU_EDITS_THE_TITLE,
    SEARCH_OVER_AN_OPEN_PANEL_CLOSES_THE_PANEL and
    RENAME_OVER_AN_OPEN_PANEL_CLOSES_THE_PANEL."""

    SENTINEL = "zq"
    longMessage = False

    def test_every_surface_takes_the_keyboard_and_gives_it_back(self):
        # Layout: the project console left, a plain probe right (carrying the
        # project), selected. Each surface: open, a sentinel that must reach
        # no program, its leave key, then exactly the nonce in the probe.
        # Not here, with the reason: Restart terminal (needs a stopped pane:
        # test_console_controls), Reset all shortcuts and Lower scrollback
        # (Settings' inner pages), the launch card and the reader fields (a
        # document's own controls, increment 36's rows), the folder chooser
        # (a system dialog). The multiline-paste warning is saved on, as in
        # test_paste.WARNING_ON, so the paste question opens (§6.5 rule W).
        with Session(projects=("orchard-demo",),
                     workspace={"appearance": {"confirm_multiline_paste": True}}) as session:
            project_console(session)
            project = session.start_probe("project")
            session.open_console()
            plain = session.start_probe("surfaces")
            session.click(*OVERFLOW)                        # a second workspace for its card
            session.click(1182, 255)
            session.key("ctrl+shift+1")
            time.sleep(0.5)
            session.click(*RIGHT)
            surfaces = [
                ("Close console card", ["ctrl+shift+w"], "Escape"),
                ("Close workspace card", ["ctrl+shift+q"], "Escape"),
                ("pane title editor", ["ctrl+shift+r"], "Escape"),
                ("Projects", ["ctrl+shift+p"], "Escape"),
                ("Bookmarks", ["ctrl+shift+b"], "Escape"),
                ("Settings", ["ctrl+shift+s"], "Escape"),
                ("sidebar keyboard session", ["ctrl+shift+e"], "Escape"),
                ("Search project query", ["search field"], "Escape"),
                ("terminal find bar", ["ctrl+shift+F11"], "Escape"),
                ("pane menu", ["ctrl+shift+m"], "Escape"),
                ("Stop terminal confirmation", ["ctrl+shift+m", "Down", "Return"], "Escape"),
                ("paste question", ["paste"], "Escape"),
            ]
            for name, opens, leave in surfaces:
                with self.subTest(surface=name):
                    # Search project opens for the project's own console; from
                    # the plain terminal the search field opens Overview today
                    # (increment 33's search-chord row).
                    pane, log = (LEFT, project) if opens == ["search field"] else (RIGHT, plain)
                    session.click(*pane)
                    before = log.read_bytes()
                    for key in opens:
                        if key == "search field":
                            session.click(*SEARCH_ICON_OF_2)
                        elif key == "paste":
                            own_selection(session, "pa\nste\n")
                            session.key("shift+Insert")
                        else:
                            session.key(key)
                    time.sleep(0.5)
                    session.type(self.SENTINEL)
                    time.sleep(0.3)
                    self.assertEqual(log.read_bytes()[len(before):], b"",
                                     f"keys typed on the {name} reached the program")
                    session.key(leave)
                    time.sleep(0.4)
                    probe_receives(self, session, log, "N" + name[:3].upper().replace(" ", "X"))
            log = plain
            with self.subTest(surface="workspace name editor"):
                session.click(*RIGHT)
                session.click(602, 29)                      # the shown chip of two
                time.sleep(0.4)
                before = log.read_bytes()
                session.type(self.SENTINEL)
                self.assertEqual(log.read_bytes()[len(before):], b"")
                session.key("Escape")
                time.sleep(0.4)
                probe_receives(self, session, log, "NWSN")

        # The row's empty-workspace half: every console minimized, so the
        # card's first button is Restore all; two surfaces, the Projects panel
        # left by Escape and the workspace name editor left by Enter. Space
        # (FLTK's key for the focused button) then restores every console (the oracle's grid width is the two-pane
        # width again).
        with Session() as session:
            session.open_console()
            session.open_console()
            _, shown = typed(session, "ES0")
            for name, opens, leave, marker in (("Projects", "ctrl+shift+p", "Escape", "ESP"),
                                               ("workspace name editor", "chip", "Return", "ESW")):
                with self.subTest(surface=name, workspace="every console minimized"):
                    session.click(*LEFT)
                    session.key("ctrl+shift+d")
                    session.key("ctrl+shift+d")
                    time.sleep(0.5)
                    if opens == "chip":
                        session.click(603, 29)
                    else:
                        session.key(opens)
                    time.sleep(0.4)
                    session.key(leave)
                    time.sleep(0.4)
                    session.key("space")                    # the focused button: Restore all
                    time.sleep(0.6)
                    _, columns = typed(session, marker)
                    self.assertEqual(columns, shown, f"the card's first button did not restore every console ({columns} columns, not {shown})")
                    session.click(*RESTORE_ALL)             # whatever Return did, all shown again
                    time.sleep(0.4)

    def test_a_click_into_an_open_field_keeps_the_keyboard_there(self):
        # The fields of the Given that stay shown while a console holds the
        # keyboard: the Search project query and the reader's outline filter,
        # find field and Go to byte. A name editor and a Settings field close
        # when the console is clicked (measured on 3f02e87 and 87cf699: the
        # pane title editor commits and Settings closes), so they are outside
        # the Given. A ticking probe selected beside the field keeps PTY output
        # turns coming. The field subtests pass before increment 42 (a click
        # sets no hand-back stamp) and guard it; the last inverse subtest is
        # red until increment 42 (UIB-010's fallback onto the query).
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            session.open_console()
            log = session.start_probe("ticking", "--tick", "0.1")
            session.click(*LEFT)
            session.click(*POINTS["search"])                # Search project for the project
            time.sleep(0.5)
            between = {
                "output only": lambda: None,
                "a notice strip appears": lambda: session.key("ctrl+shift+F8"),
                "Ctrl+Shift+Q refused on the last workspace": lambda: session.key("ctrl+shift+q"),
            }
            for name, disturb in between.items():
                with self.subTest(field="Search project query", between=name):
                    session.click(*RIGHT)
                    time.sleep(8 if name != "output only" else 0)   # no strip already showing
                    session.click(*QUERY)
                    session.key("ctrl+a")
                    session.key("BackSpace")
                    disturb()
                    text, received = typed_into_field(session, log, "F1X")
                    self.assertEqual(text, "F1X")
                    self.assertNotIn(b"F1X", received.replace(b"\r", b""))
            with self.subTest(field="Search project query", reached="Tab from the field before it"):
                session.click(*QUERY)
                session.key("ctrl+a")
                session.key("BackSpace")
                session.key("shift+Tab")
                session.key("Tab")
                text, received = typed_into_field(session, log, "F2X")
                self.assertEqual(text, "F2X")
                self.assertNotIn(b"F2X", received)
            with self.subTest(inverse="a dropped claim is never revived"):
                session.click(*QUERY)
                session.click(*RIGHT)
                session.key("ctrl+shift+F6")
                time.sleep(0.4)
                session.key("Escape")
                time.sleep(0.4)
                before = log.read_bytes()
                session.type("F3X")
                time.sleep(0.5)
                self.assertEqual(log.read_bytes()[len(before):], b"F3X")

        # The reader's fields: the project console prints two references and
        # opens them (its own selection drives the reader's tabs); the ticking
        # probe beside it is clicked before each field.
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            session.open_console()
            log = session.start_probe("ticking", "--tick", "0.1")
            session.click(*LEFT)
            session.click(*RIGHT_BAR)
            time.sleep(0.6)
            session.click(*LEFT_BESIDE_INSPECTOR)
            session.type_line("clear; printf 'SPEC-0001\\nsrc/irrigation.py\\n'")
            time.sleep(0.4)
            fields = (
                ("outline filter", (338, 128), [OUTLINE_TAB], OUTLINE_FILTER, "F4X"),
                ("reader find field", (338, 128), [SOURCE_TAB, READER_FIND], READER_FIND_FIELD, "F5X"),
                ("Go to byte", (338, 145), [], GO_TO_BYTE, "37"),
            )
            for name, reference, shows, field, text in fields:
                with self.subTest(field=name):
                    session.click(*LEFT_BESIDE_INSPECTOR)
                    session.click(*reference)
                    time.sleep(0.8)
                    for control in shows:
                        session.click(*control)
                        time.sleep(0.5)
                    session.click(*RIGHT_BESIDE_INSPECTOR)  # the probe holds the keyboard
                    session.click(*field)
                    session.key("ctrl+a")
                    session.key("BackSpace")
                    got, received = typed_into_field(session, log, text)
                    self.assertEqual(got, text, f"the {name} holds {got!r}, not {text!r}")
                    self.assertNotIn(text.encode(), received, f"keys typed in the {name} reached the program")

    def test_window_deactivation_keeps_a_claimed_field(self):
        # WINDOW_DEACTIVATION_KEEPS_A_CLAIMED_FIELD. A field claimed by a click
        # (the Search project query) or by its opener (the terminal find bar),
        # the ticking probe selected; another X window takes the focus and the
        # app's window is activated again; the typed text is in the field and
        # the probe received none of it. Then Settings, its Reset all
        # shortcuts answered Keep (Escape), whose nested loop is modal: the
        # typed text reaches no program. Regressions of 87cf699 (3f02e87 passes).
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            session.open_console()
            log = session.start_probe("ticking", "--tick", "0.1")
            session.click(*LEFT)
            session.click(*POINTS["search"])                # Search project for the project
            time.sleep(0.5)
            claims = {
                "Search project query, clicked": lambda: session.click(*QUERY),
                "terminal find bar, opened": lambda: session.key("ctrl+shift+F11"),
            }
            for (name, claim), text in zip(claims.items(), ("A1X", "A2X")):
                with self.subTest(field=name):
                    session.click(*RIGHT)
                    claim()
                    time.sleep(0.5)
                    session.key("ctrl+a")
                    session.key("BackSpace")
                    away_and_back(session)
                    got, received = typed_into_field(session, log, text)
                    self.assertNotIn(text.encode(), received,
                                     f"keys typed after the window came back reached the program "
                                     f"({name}: it received {received!r})")
                    self.assertEqual(got, text, f"the field holds {got!r}, not {text!r} ({name})")
                    session.key("Escape")
                    time.sleep(0.4)
            with self.subTest(surface="Settings", answered="Keep on Reset all shortcuts"):
                session.click(*RIGHT)
                session.key("ctrl+shift+s")
                time.sleep(0.8)
                session.click(*SETTINGS_SHORTCUTS)
                time.sleep(0.5)
                session.xdotool("mousemove", *session.at(*SETTINGS_BODY))
                session.xdotool("click", "--repeat", "80", "--delay", "10", "5", settle=0.5)
                session.click(*RESET_ALL_SHORTCUTS)
                time.sleep(0.8)
                session.key("Escape")                       # Keep my shortcuts
                time.sleep(0.6)
                before = log.read_bytes()
                session.type("K1X")
                time.sleep(0.5)
                self.assertEqual(log.read_bytes()[len(before):], b"",
                                 "keys typed after Keep on Reset all shortcuts reached the program")

    def test_search_over_an_open_panel_closes_the_panel(self):
        # SEARCH_OVER_AN_OPEN_PANEL_CLOSES_THE_PANEL, its Escape
        # LEAVING_A_SURFACE_RETURNS_THE_KEYBOARD_TO_ITS_CONSOLE. Each panel
        # opened by its chord from a project console turned probe, then search
        # asked for by each of its three ways; one fresh start per case, so no
        # query text or claim carries over. Measured at Cypress 543777c: the
        # search field opens Search project beside the panel and the Escape
        # strands the keyboard; Ctrl+Shift+K never reaches the search (the
        # panel keeps the keyboard and stays open); the click on the Search
        # project row only closes the panel, Search project does not open and
        # the letters reach the program.
        for panel, chord, strip in PANELS:
            for way in ("search field", "Ctrl+Shift+K", "Search project row"):
                with Session(projects=("orchard-demo",)) as session:
                    project_console(session)
                    log = session.start_probe("searched")
                    if way == "Search project row":
                        session.click(*SIDEBAR_ALL_DOCUMENTS)
                        time.sleep(0.6)
                        session.click(*ONE)
                    session.key(chord)
                    time.sleep(0.8)
                    shown = settled(session, strip)
                    if way == "search field":
                        session.click(*POINTS["search"])
                    elif way == "Ctrl+Shift+K":
                        session.key("ctrl+shift+k")
                    else:
                        session.click(*SEARCH_PROJECT_ROW)
                    time.sleep(0.8)
                    with self.subTest(panel=panel, asked_by=way, outcome="the panel closed"):
                        self.assertNotEqual(settled(session, strip), shown,
                                            f"{panel} is still open after search was asked for")
                    query = session.frame(REGIONS["sidebar query"])
                    text, received = typed_into_field(session, log, "qz", settle=0)
                    with self.subTest(panel=panel, asked_by=way, outcome="the letters in the query"):
                        self.assertEqual(received, b"", f"the letters typed reached the program: {received!r}")
                        self.assertNotEqual(session.frame(REGIONS["sidebar query"]), query,
                                            "the Search project query did not change as the letters were typed")
                        self.assertEqual(text, "qz", f"the field holding the keyboard has {text!r}, not 'qz'")
                    session.key("Escape")
                    time.sleep(0.4)
                    with self.subTest(panel=panel, asked_by=way, outcome="Escape, then the console"):
                        probe_receives(self, session, log, "NSRCH")

        # Nothing to search, a plain terminal carrying no project (no project
        # console opened before it): the request does nothing, so the panel
        # stays open, the sidebar is drawn as before (no page, no focus ring)
        # and the letters act on the panel: Projects' and Bookmarks' find
        # field, nowhere on Settings, which has no field focused; then its
        # Escape returns the keyboard to the terminal. Measured at 433914f:
        # Ctrl+Shift+K does all of it; the search field closes the panel,
        # opens no page and moves the keyboard to the sidebar's first row,
        # where the letters land nowhere.
        for panel, chord, strip in PANELS:
            for way in ("search field", "Ctrl+Shift+K"):
                with Session(projects=("orchard-demo",)) as session:
                    session.open_console()
                    log = session.start_probe("unsearched")
                    session.key(chord)
                    time.sleep(0.8)
                    shown = settled(session, strip)
                    sidebar = settled(session, SIDEBAR)
                    if way == "search field":
                        session.click(*POINTS["search"])
                    else:
                        session.key("ctrl+shift+k")
                    time.sleep(0.8)
                    case = {"panel": panel, "asked_by": way, "terminal": "no project"}
                    with self.subTest(**case, outcome="the panel stayed open"):
                        self.assertEqual(settled(session, strip), shown,
                                         f"{panel} closed though there is nothing to search")
                    with self.subTest(**case, outcome="the sidebar as before"):
                        self.assertEqual(settled(session, SIDEBAR), sidebar,
                                         "the sidebar changed: a page opened or the keyboard moved to it")
                    text, received = typed_into_field(session, log, "qz", settle=0)
                    with self.subTest(**case, outcome="the letters on the panel"):
                        self.assertEqual(received, b"", f"the letters typed reached the program: {received!r}")
                        if panel != "Settings":
                            self.assertEqual(text, "qz", f"the {panel} field does not hold the letters: {text!r}")
                    session.key("Escape")
                    time.sleep(0.4)
                    with self.subTest(**case, outcome="Escape, then the terminal"):
                        probe_receives(self, session, log, "NSRCH")

        # No console shown: the request does nothing and Projects, opened from
        # the empty-workspace card, keeps the keyboard. Correct at 543777c.
        panel, _, strip = PANELS[0]
        with Session(projects=("orchard-demo",)) as session:
            session.key("space")                            # the card's first button: Projects
            time.sleep(0.8)
            shown = settled(session, strip)
            for way, ask in (("search field", lambda: session.click(*POINTS["search"])),
                             ("Ctrl+Shift+K", lambda: session.key("ctrl+shift+k"))):
                ask()
                time.sleep(0.8)
                with self.subTest(workspace="empty", asked_by=way):
                    self.assertEqual(settled(session, strip), shown, "Projects did not stay open")
            with self.subTest(workspace="empty", outcome="Projects keeps the keyboard"):
                session.type("qz")
                time.sleep(0.4)
                self.assertEqual(field_text(session), "qz", "the letters did not reach Projects' field")

    def test_rename_over_an_open_panel_closes_the_panel(self):
        # RENAME_OVER_AN_OPEN_PANEL_CLOSES_THE_PANEL, its Escape and Enter
        # LEAVING_A_SURFACE_RETURNS_THE_KEYBOARD_TO_ITS_CONSOLE. Each panel
        # opened by its chord from a project console turned probe, then the
        # shown workspace renamed by its chip (plain, Shift or Ctrl held, one
        # each) and by the overflow menu; one start per pair, left by Escape
        # first, so the Enter round starts from the first name. No Alt: the
        # window manager takes that click. "Closed" is the panel's strip drawn
        # as before the panel opened.
        def rename(session, way):
            if way == "overflow menu":
                session.click(*OVERFLOW)
                session.click(*RENAME_WORKSPACE)
            elif way == "chip":
                session.click(*CHIP)
            else:
                held = way.partition("+")[0]
                session.xdotool("mousemove", *session.at(*CHIP), "keydown", held,
                                "click", "1", "keyup", held, settle=0.25)
            time.sleep(0.6)

        for (panel, chord, strip), chip in zip(PANELS, ("chip", "shift+chip", "ctrl+chip")):
            for way in (chip, "overflow menu"):
                with Session(projects=("orchard-demo",)) as session:
                    project_console(session)
                    log = session.start_probe("renamed")
                    closed, name = settled(session, strip), settled(session, CHIP_FACE)
                    for leave in ("Escape", "Return"):
                        case = {"panel": panel, "asked_by": way, "left_by": leave}
                        session.click(*BELOW_PANELS)    # closes a panel the last round left open
                        time.sleep(0.4)
                        session.key(chord)
                        time.sleep(0.8)
                        self.assertNotEqual(settled(session, strip), closed, f"{panel} did not open")
                        rename(session, way)
                        with self.subTest(**case, outcome="the panel closed"):
                            self.assertEqual(settled(session, strip), closed,
                                             f"{panel} is still open after the rename was asked for")
                        text, received = typed_into_field(session, log, "qz", settle=0)
                        with self.subTest(**case, outcome="the letters are the name"):
                            self.assertEqual(received, b"", f"the letters typed reached the program: {received!r}")
                            self.assertEqual(text, "qz", f"the name editor has {text!r}, not 'qz'")
                        session.key(leave)
                        time.sleep(0.4)
                        with self.subTest(**case, outcome="the name on the chip"):
                            self.assertEqual(settled(session, CHIP_FACE) == name, leave == "Escape",
                                             f"the chip after {leave} does not show the "
                                             f"{'old' if leave == 'Escape' else 'new'} name")
                        with self.subTest(**case, outcome="then the console"):
                            probe_receives(self, session, log, "NRENM")

        # No console shown (the one console minimized): the keyboard goes to
        # the card's first button, Restore all, which Space presses, and the
        # restored console takes the next command.
        panel, chord, strip = PANELS[0]
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            log = session.start_probe("minimized")
            session.key("ctrl+shift+d")
            time.sleep(0.5)
            closed = settled(session, strip)
            session.key(chord)
            time.sleep(0.8)
            self.assertNotEqual(settled(session, strip), closed, f"{panel} did not open")
            rename(session, "chip")
            with self.subTest(workspace="empty", outcome="the panel closed"):
                self.assertEqual(settled(session, strip), closed,
                                 f"{panel} is still open after the rename was asked for")
            session.type("qz")
            session.key("Return")
            time.sleep(0.4)
            with self.subTest(workspace="empty", outcome="then the card's first button"):
                session.key("space")
                time.sleep(0.6)
                probe_receives(self, session, log, "NRENM")

    def test_top_bar_controls_over_an_open_panel(self):
        # SHOWING_A_WORKSPACE_OR_CONSOLE_CLOSES_THE_PANEL (`closes`),
        # ARRANGE_OR_REFERENCES_OVER_AN_OPEN_PANEL_CLOSES_THE_PANEL (its two
        # sessions) and A_PANEL_LEFT_OPEN_KEEPS_THE_KEYBOARD (`stays`): only
        # the ways measured failing at Cypress b429500; the ways that passed
        # are a run in the §10 row. Each panel is opened by its chord from a
        # console turned probe. "Closed" is the panel's strip no longer drawn
        # as it was with the panel open.
        panels = {name: (chord, strip) for name, chord, strip in PANELS}

        def asked(session, panel, ask) -> bytes:
            """Open `panel`, then `ask`; returns the open panel's strip."""
            chord, strip = panels[panel]
            closed = settled(session, strip)
            session.key(chord)
            time.sleep(0.8)
            opened = settled(session, strip)
            self.assertNotEqual(opened, closed, f"{panel} did not open")
            ask()
            time.sleep(0.8)
            return opened

        def closed_now(session, panel, way, opened):
            with self.subTest(panel=panel, asked_by=way, outcome="the panel closed"):
                self.assertNotEqual(settled(session, panels[panel][1]), opened,
                                    f"{panel} is still open after {way}")

        def closes(session, logs, panel, way, ask, console):
            closed_now(session, panel, way, asked(session, panel, ask))
            with self.subTest(panel=panel, asked_by=way, outcome="the keys in the console"):
                self.assertEqual(gains(logs, lambda: session.type("qz")), {console: b"qz"})

        def stays(session, logs, panel, way, ask, console):
            opened = asked(session, panel, ask)
            strip = panels[panel][1]
            with self.subTest(panel=panel, asked_by=way, outcome="the panel keeps the keyboard"):
                self.assertEqual(settled(session, strip), opened, f"{panel} closed after {way}")
                self.assertEqual(gains(logs, lambda: session.type("qz")), {},
                                 "the letters typed reached a program")
                if panel != "Settings":     # it has no field focused
                    self.assertEqual(field_text(session), "qz", f"the {panel} field does not hold the letters")
            with self.subTest(panel=panel, asked_by=way, outcome="Escape, then the console"):
                self.assertEqual(gains(logs, lambda: session.key("Escape")), {})
                self.assertNotEqual(settled(session, strip), opened, f"Escape did not close {panel}")
                self.assertEqual(gains(logs, lambda: session.type("NTOPB")), {console: b"NTOPB"})

        # Two workspaces, the first shown.
        with Session(projects=("orchard-demo",)) as session:
            logs = two_probes(session)
            session.click(*NEW_WORKSPACE)
            time.sleep(0.6)
            session.key("ctrl+shift+1")
            time.sleep(0.6)

            def keep():
                session.click(*close_workspace(2))
                time.sleep(0.8)
                session.click(*KEEP_WORKSPACE)

            def left_selected():        # closes a panel a failed way left open
                session.click(*BELOW_PANELS)
                time.sleep(0.4)

            def right_selected():
                left_selected()
                session.click(*RIGHT)
                time.sleep(0.4)

            for panel in panels:
                stays(session, logs, panel, "Keep workspace", keep, "right")
                right_selected()
            stays(session, logs, "Projects", "the sidebar button",
                  lambda: session.click(*SIDEBAR_BUTTON), "right")
            right_selected()
            closes(session, logs, "Projects", "Next console", lambda: more(session, NEXT_CONSOLE), "left")
            right_selected()
            prints(session, "left", "\a")
            closes(session, logs, "Bookmarks", "Next console needing attention",
                   lambda: more(session, NEXT_ATTENTION), "left")
            left_selected()
            session.key("ctrl+shift+d")
            time.sleep(0.6)
            prints(session, "left", "\a")
            closes(session, logs, "Settings", "Next console needing attention, minimized",
                   lambda: more(session, NEXT_ATTENTION), "left")

        # The Arrange bar takes the keys (Escape is its own), then gives them back.
        with Session(projects=("orchard-demo",)) as session:
            logs = two_probes(session)
            strip = panels["Settings"][1]
            plain = settled(session, strip)
            way = "Arrange panes"
            closed_now(session, "Settings", way,
                       asked(session, "Settings", lambda: more(session, ARRANGE_PANES)))
            with self.subTest(asked_by=way, outcome="the keys on the bar"):
                self.assertNotEqual(settled(session, strip), plain, "no Arrange bar")
                self.assertEqual(gains(logs, lambda: (session.type("qz"), session.key("Escape"))), {})
                self.assertEqual(settled(session, strip), plain, "Escape did not close the bar")
            with self.subTest(asked_by=way, outcome="Escape, then the console"):
                self.assertEqual(gains(logs, lambda: session.type("NTOPB")), {"right": b"NTOPB"})
        with Session(projects=("orchard-demo",)) as session:
            logs = two_probes(session)
            session.key("ctrl+shift+F6")
            time.sleep(0.5)
            closes(session, logs, "Bookmarks", "Arrange panes, its bar open",
                   lambda: more(session, ARRANGE_PANES), "right")

        # The list of references, in the inspector's column, shown before the
        # panel opens (hidden: the next scenario).
        with Session(projects=("orchard-demo",)) as session:
            logs = two_probes(session)
            session.click(*RIGHT_BAR)
            time.sleep(0.8)
            way = "Terminal references"
            closed_now(session, "Projects", way,
                       asked(session, "Projects", lambda: more(session, TERMINAL_REFERENCES)))
            listed = settled(session, INSPECTOR)
            with self.subTest(asked_by=way, outcome="the keys in the list"):
                self.assertEqual(gains(logs, lambda: (session.type("qz"), session.key("Escape"))), {})
                self.assertNotEqual(settled(session, INSPECTOR), listed, "Escape did not close the list")
            with self.subTest(asked_by=way, outcome="Escape, then the console"):
                self.assertEqual(gains(logs, lambda: session.type("NTOPB")), {"right": b"NTOPB"})

        # New console from a project console: refused, its folder gone, the
        # panel stays; then opened, the panel closes and the new console, the
        # host's login shell, runs the command. The first is Projects' alone:
        # the other two panels stayed, and Projects closes when it opens.
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            logs = [session.start_probe("first")]
            folder = session.plants[0]
            away = folder.with_name("away")
            folder.rename(away)
            stays(session, logs, "Projects", "New console, refused",
                  lambda: session.click(*NEW_CONSOLE), "first")
            away.rename(folder)
            for panel in ("Bookmarks", "Settings"):
                session.click(*BELOW_PANELS)
                time.sleep(0.4)

                def new_console():
                    session.click(*NEW_CONSOLE)
                    time.sleep(2)
                closed_now(session, panel, "New console", asked(session, panel, new_console))
                with self.subTest(panel=panel, asked_by="New console", outcome="the keys in the console"):
                    reaches(session, f"NEWC{panel}", others=tuple(logs))

        # The shown workspace closed, the next one shown, three times; the
        # last is empty, where Space presses the card's first button: Projects.
        with Session() as session:
            logs = []
            for name in ("one", "two", "three"):
                session.open_console()
                logs.append(session.start_probe(name))
                session.key("ctrl+shift+1")
                session.click(*new_workspace(len(logs)))
                time.sleep(0.6)
            session.key("ctrl+shift+1")
            time.sleep(0.6)
            for count, panel, shown in ((4, "Projects", "two"), (3, "Bookmarks", "three"),
                                        (2, "Settings", None)):
                def close():
                    session.click(*close_workspace(count))
                    time.sleep(0.8)
                    session.click(*CLOSE_CONSOLE_CONFIRM)
                if shown:
                    closes(session, logs, panel, "Close workspace", close, shown)
                    session.click(*BELOW_PANELS)
                    time.sleep(0.4)
                    continue
                closed_now(session, panel, "Close workspace", asked(session, panel, close))
                with self.subTest(panel=panel, asked_by="Close workspace", outcome="the keys on the empty card"):
                    strip = panels["Projects"][1]
                    card = settled(session, strip)
                    session.key("space")
                    time.sleep(0.8)
                    self.assertNotEqual(settled(session, strip), card, "Space did not press Open a project")

    def test_terminal_references_shows_its_list_with_the_inspector_hidden(self):
        # TERMINAL_REFERENCES_SHOWS_ITS_LIST_WITH_THE_INSPECTOR_HIDDEN, and
        # its panel form in ARRANGE_OR_REFERENCES_OVER_AN_OPEN_PANEL_CLOSES_THE_PANEL.
        # Each way starts the app, so the inspector was never shown. Down
        # moving the list's mark is what tells a list with the keyboard from
        # one drawn while the keys go nowhere.
        _, projects_chord, projects_strip = PANELS[0]

        def menu(session):
            more(session, TERMINAL_REFERENCES)

        def chord(session):
            session.key("ctrl+shift+F8")

        def escape(session):
            session.key("Escape")

        def back(session):          # hides only an inspector the request showed
            session.click(*BACK_TO_CONSOLE)

        for way, over_projects, ask, leave in (("the menu entry", False, menu, escape),
                                               ("the chord", False, chord, back),
                                               ("the menu entry over Projects", True, menu, escape)):
            with Session(projects=("orchard-demo",)) as session:
                logs = two_probes(session)
                prints(session, "right", "\r\nSPEC-0001 ADR-0001\r\n")
                hidden = settled(session, INSPECTOR)
                if over_projects:
                    closed = settled(session, projects_strip)
                    session.key(projects_chord)
                    time.sleep(0.8)
                    opened = settled(session, projects_strip)
                    self.assertNotEqual(opened, closed, "Projects did not open")
                with self.subTest(asked_by=way, outcome="no program gets the letters"):
                    self.assertEqual(gains(logs, lambda: (ask(session), session.type("qz"))), {})
                if over_projects:
                    with self.subTest(asked_by=way, outcome="the panel closed"):
                        self.assertTrue(settled(session, projects_strip) != opened, "Projects is still open")
                listed = settled(session, INSPECTOR)
                with self.subTest(asked_by=way, outcome="the list holds the keyboard"):
                    self.assertTrue(listed != hidden, "the inspector did not show")
                    self.assertEqual(gains(logs, lambda: session.key("Down")), {})
                    self.assertTrue(settled(session, INSPECTOR) != listed, "Down did not move in the list")
                with self.subTest(asked_by=way, outcome="left, the inspector hides, then the console"):
                    self.assertEqual(gains(logs, lambda: leave(session)), {})
                    self.assertTrue(settled(session, INSPECTOR) == hidden, "the inspector did not hide again")
                    self.assertEqual(gains(logs, lambda: session.type("NTOPB")), {"right": b"NTOPB"})

    def test_leaving_the_references_list_for_another_console_hides_the_inspector(self):
        # TERMINAL_REFERENCES_SHOWS_ITS_LIST_WITH_THE_INSPECTOR_HIDDEN, left by
        # a change of console: a click on the project's other console, and a
        # chord to a workspace whose console is a plain terminal.
        with Session(projects=("orchard-demo",)) as session:
            logs = two_probes(session)
            session.click(*LEFT)
            hidden = {"left": settled(session, INSPECTOR)}
            session.click(*NEW_WORKSPACE)
            time.sleep(0.5)
            session.open_console()
            logs.append(session.start_probe("plain"))
            hidden["plain"] = settled(session, INSPECTOR)
            session.key("ctrl+shift+1")
            time.sleep(0.5)
            for way, leave, console in (
                    ("a click", lambda: session.click(*LEFT_BESIDE_INSPECTOR), "left"),
                    ("a chord", lambda: session.key("ctrl+shift+2"), "plain")):
                with self.subTest(way=way):
                    session.click(*RIGHT)
                    before = settled(session, INSPECTOR)
                    session.key("ctrl+shift+F8")
                    self.assertTrue(settled(session, INSPECTOR) != before, "the list did not show")
                    leave()
                    time.sleep(0.5)
                    self.assertTrue(settled(session, INSPECTOR) == hidden[console],
                                    "the inspector did not hide with the list")
                    self.assertEqual(gains(logs, lambda: session.type("N4")), {console: b"N4"})

    def test_rename_workspace_from_the_menu_edits_the_chip(self):
        with Session() as session:
            session.open_console()
            session.click(*OVERFLOW)
            session.click(*RENAME_WORKSPACE)
            time.sleep(0.4)
            session.type("touch ~/RENAMED")
            session.key("Return")
            time.sleep(0.6)
            self.assertIsNone(session.marker("RENAMED"), "the typed name ran as a shell command")
            session.key("alt+F4")                           # window close saves the layout
            wait_for(lambda: session.app.poll() is not None, what="the app to close")
            self.assertIn("touch ~/RENAMED", json.dumps(json.loads(session.workspace_json())),
                          "the workspace name is not the typed text")

    def test_rename_console_from_the_pane_menu_edits_the_title(self):
        # One session per console kind and opener, because the title is saved
        # only when the window closes: Escape first, then Return, then Alt+F4.
        for kind in ("terminal", "project"):
            for opener in ("pointer", "keyboard"):
                tag = f"PM{kind[0]}{opener[0]}".upper()
                with Session(projects=("orchard-demo",)) as session:
                    console = (session.open_console() if kind == "terminal"
                               else project_console(session))
                    for leave in ("Escape", "Return"):
                        with self.subTest(kind=kind, opener=opener, leave=leave):
                            title = settled(session, PANE_TITLE)
                            if opener == "pointer":
                                session.click(*PANE_MENU)
                                time.sleep(0.3)
                                session.click(*PANE_MENU_RENAME)
                            else:
                                session.key("ctrl+shift+m")
                                for key in ("Down", "Down", "Return"):  # past the inactive items
                                    session.key(key)
                            time.sleep(0.4)
                            session.type(f"touch ~/{tag}{leave[0]}")
                            session.key(leave)
                            time.sleep(0.6)
                            self.assertIsNone(session.marker(f"{tag}{leave[0]}"),
                                              "the typed name ran as a shell command")
                            if leave == "Escape":
                                self.assertEqual(settled(session, PANE_TITLE), title,
                                                 "Escape changed the console's title")
                            reaches(session, f"{tag}{leave[0]}K", console=console)
                    session.key("alt+F4")                   # window close saves the layout
                    wait_for(lambda: session.app.poll() is not None, what="the app to close")
                    with self.subTest(kind=kind, opener=opener, saved="title"):
                        self.assertEqual(json.loads(session.workspace_json())["layout"].get("titles"),
                                         [[0, f"touch ~/{tag}R"]],
                                         "the console's saved title is not the typed text")


class ExitedConsoleCopy(unittest.TestCase):
    """EXITED_CONSOLE_MENU_COPY_COPIES_THE_SELECTION and
    EXITED_CONSOLE_COPY_CHORD_WORKS_AFTER_THE_MENU."""

    def exited_with_selection(self, session: Session) -> None:
        session.open_console()
        session.type_line("clear; echo EXITWORD; exit")
        time.sleep(1)
        own_selection(session, "BEFORE")
        double_click(session, FIRST_ROW_OF_ONE)

    def test_exited_console_menu_copy_copies_the_selection(self):
        with Session() as session:
            self.exited_with_selection(session)
            session.click(*ONE, button=3)
            menu_item(session, ONE, 0)
            self.assertEqual(session.selection(), "EXITWORD")

    def test_exited_console_copy_chord_works_after_the_menu(self):
        # The menu closes by a choice or by Escape (R45.1). The register's
        # measured form (UIB-014) is Copy chosen, then the chord; CLIPBOARD is
        # replaced between the two, so only the chord can put the word back.
        closings = {
            "Copy chosen": lambda session: menu_item(session, ONE, 0),
            "Escape": lambda session: session.key("Escape"),
        }
        for closing, close in closings.items():
            with self.subTest(menu_closed_by=closing), Session() as session:
                self.exited_with_selection(session)
                session.click(*ONE, button=3)
                close(session)
                time.sleep(0.3)
                own_selection(session, "REPLACED")
                session.key("ctrl+shift+c")
                time.sleep(0.3)
                self.assertEqual(session.selection(), "EXITWORD",
                                 f"Ctrl+Shift+C after the menu closed by {closing} did not copy the selection")


class EmptyWorkspace(unittest.TestCase):
    """EMPTY_WORKSPACE_HANDS_THE_KEYBOARD_TO_ITS_CARD, the card's own keys
    (EMPTY_CARD_ENTER_ACTIVATES_THE_FOCUSED_BUTTON,
    EMPTY_CARD_KEYS_MOVE_ACROSS_ITS_BUTTONS), §4.6's empty workspace and
    plain-terminal inspector contracts, and the drill filter a document open
    keeps (OPENING_A_DOCUMENT_KEEPS_THE_DRILL_FILTER), the same watch as the
    carried query's."""

    longMessage = False

    def test_a_default_button_rings_after_a_pointer_action(self):
        # EMPTY_WORKSPACE_HANDS_THE_KEYBOARD_TO_ITS_CARD and
        # CONSOLE_CONTROL_ASKS_WITH_KEEP_FOCUSED (design leaf
        # workspace-paste-and-empty-states, "Focus ring, always"): the app puts
        # the keyboard on the default button, so what Enter presses is ringed
        # however it was reached. The frame on arrival equals the one after a
        # full round of Tab, a key, which always draws the ring.
        def ringed(region, buttons, way):
            on_arrival = settled(session, region)
            for _ in range(buttons):
                session.key("Tab")
                time.sleep(0.2)
            with self.subTest(way=way):
                self.assertEqual(settled(session, region), on_arrival, "no ring on arrival")

        with Session() as session:
            session.open_console()
            session.click(*PANE_MENU)
            time.sleep(0.4)
            session.click(1299, 118)                       # Stop terminal
            time.sleep(0.5)
            ringed((1205, 810, 215, 16), 2, "Stop, the strip's Keep")
            session.key("Escape")
            time.sleep(0.4)
            session.click(1406, 90)                        # the console's x
            time.sleep(0.6)
            ringed((640, 455, 340, 50), 2, "Close console, the card's Keep")
            session.key("Escape")
            time.sleep(0.4)
            session.click(*NEW_WORKSPACE)
            time.sleep(0.6)
            ringed((610, 445, 510, 50), 3, "+, the empty card's first button")

    def test_empty_workspace_card_holds_the_keyboard(self):
        # Minimized form, reached by a chip and by a chord, and after each
        # rebuild: the card's first button restores every console and the
        # oracle passes. Emptied form, reached at start, by "+" and by closing
        # the last console: it opens Projects as its top-bar button does. The
        # button is pressed with Space, FLTK's key for the focused button
        # (Return activates no plain button today, even with its ring drawn). "At
        # start" is the emptied form here: a restart restores its consoles
        # stopped, where no oracle can type.
        with Session() as session:
            def projects_by_return():
                session.key("space")
                time.sleep(0.6)
                opened = settled(session, PROJECTS_PANEL)
                session.key("Escape")
                time.sleep(0.4)
                return opened
            session.click(*POINTS["projects"])
            time.sleep(0.6)
            reference = settled(session, PROJECTS_PANEL)
            session.key("Escape")
            time.sleep(0.4)
            with self.subTest(form="emptied", reached="at start"):
                self.assertEqual(projects_by_return(), reference,
                                 "Space did not open Projects: the card's first button lacks the keyboard")
            session.open_console()
            session.open_console()
            _, shown = typed(session, "EC0")
            session.click(*NEW_WORKSPACE)
            time.sleep(0.6)
            with self.subTest(form="emptied", reached="+"):
                self.assertEqual(projects_by_return(), reference,
                                 "Space did not open Projects: the card's first button lacks the keyboard")
            session.open_console()                          # workspace 2 has one console
            session.key("ctrl+shift+1")
            time.sleep(0.4)

            def minimized_there():
                session.key("ctrl+shift+d")
                session.key("ctrl+shift+d")
                time.sleep(0.5)

            def restores(marker):
                session.key("space")
                time.sleep(0.6)
                _, columns = typed(session, marker)
                self.assertEqual(columns, shown, f"the card's first button did not restore every console ({columns} columns, not {shown})")

            minimized_there()
            session.key("ctrl+shift+2")
            time.sleep(0.4)
            arrivals = {
                "a chip": lambda: session.click(*CHIP_1_FROM_2),
                "a chord": lambda: session.key("ctrl+shift+1"),
            }
            for name, arrive in arrivals.items():
                with self.subTest(form="minimized", reached=name):
                    arrive()
                    time.sleep(0.6)
                    restores({"a chip": "ECI", "a chord": "ECO"}[name])
                session.click(*RESTORE_ALL)
                time.sleep(0.4)
                session.click(*LEFT)
                minimized_there()
                session.key("ctrl+shift+2")
                time.sleep(0.4)
            session.key("ctrl+shift+1")
            time.sleep(0.6)
            session.click(*RESTORE_ALL)
            time.sleep(0.4)
            session.click(*LEFT)
            minimized_there()
            rebuilds = {
                "Ctrl+Shift+F9": lambda: session.key("ctrl+shift+F9"),
                "the sidebar's own button": lambda: session.click(*SIDEBAR_TOGGLE),
                "a window resize": lambda: session.xdotool("windowsize", session.window, 1200, 800,
                                                           settle=0.6),
            }
            for name, rebuild in rebuilds.items():
                with self.subTest(form="minimized", rebuilt_by=name):
                    session.click(*RESTORE_ALL)
                    time.sleep(0.4)
                    session.click(*LEFT)
                    minimized_there()
                    session.click(*RESTORE_ALL)               # Restore all by pointer, then
                    time.sleep(0.4)
                    session.click(*LEFT)
                    minimized_there()                         # minimized: the card is fresh
                    rebuild()
                    time.sleep(0.6)
                    session.key("space")
                    time.sleep(0.6)
                    if name == "a window resize":
                        session.xdotool("windowsize", session.window, 1438, 873, settle=0.6)
                    if name in ("Ctrl+Shift+F9", "the sidebar's own button"):
                        session.key("ctrl+shift+F9")      # the sidebar back, as `shown` was read
                    _, columns = typed(session, {"Ctrl+Shift+F9": "ERF", "the sidebar's own button": "ERS",
                                                 "a window resize": "ERW"}[name])
                    self.assertEqual(columns, shown, f"the card's first button did not restore every console ({columns} columns, not {shown})")
            session.key("ctrl+shift+2")
            time.sleep(0.4)
            with self.subTest(form="emptied", reached="closing the last console"):
                session.click(*ONE)
                session.key("ctrl+shift+w")
                time.sleep(0.4)
                session.key("Tab")
                session.key("Return")
                time.sleep(0.6)
                self.assertEqual(projects_by_return(), reference,
                                 "Space did not open Projects: the card's first button lacks the keyboard")

    def card_action(self, keys: list[str], press: str) -> str:
        """On a fresh start, where the card's first button holds the keyboard,
        press `keys` a turn apart, then `press`: which of the card's three
        actions ran, read by its outcome, or "nothing". Projects and Bookmarks
        are told by their panel region against the one their top-bar button
        opens (differential), taken after the outcome so the Given is untouched."""
        with Session() as session:
            before = session.prompts()
            for key in keys:
                session.key(key)
                time.sleep(0.3)
            session.key(press)
            time.sleep(0.8)
            if session.prompts() - before:
                return "New terminal"
            panels = (("Open a project", POINTS["projects"], PROJECTS_PANEL),
                      ("Bookmarks", BOOKMARKS, BOOKMARKS_PANEL))
            shown = {name: settled(session, region) for name, _, region in panels}
            session.key("Escape")
            time.sleep(0.4)
            for name, button, region in panels:
                session.click(*button)
                time.sleep(0.6)
                opened = settled(session, region) == shown[name]
                session.key("Escape")
                time.sleep(0.4)
                if opened:
                    return name
            return "nothing"

    def test_enter_on_the_empty_card_activates_the_focused_button(self):
        # EMPTY_CARD_ENTER_ACTIVATES_THE_FOCUSED_BUTTON. The card at start
        # (emptied form): Enter on its first button opens Projects, and Enter
        # on New terminal, reached by Tab, opens a console, as clicks would.
        for button, keys in (("Open a project", []), ("New terminal", ["Tab"])):
            with self.subTest(button=button):
                acted = self.card_action(keys, "Return")
                self.assertEqual(acted, button, f"Enter on {button} did not act ({acted} did)")

    def test_keys_move_across_the_empty_card_buttons(self):
        # EMPTY_CARD_KEYS_MOVE_ACROSS_ITS_BUTTONS. The card at start, its first
        # button holding the keyboard; a navigation key, later turns, then
        # Space: the button the key moved to acts, and the buttons wrap
        # (design leaf Part 3). One start per case: the keyboard's place after
        # a panel closes is not this contract's Given.
        for name, keys, button in (("Tab", ["Tab"], "New terminal"),
                                   ("Right", ["Right"], "New terminal"),
                                   ("Shift+Tab", ["shift+Tab"], "Bookmarks"),
                                   ("Left", ["Left"], "Bookmarks"),
                                   ("Tab three times", ["Tab", "Tab", "Tab"], "Open a project")):
            with self.subTest(keys=name):
                acted = self.card_action(keys, "space")
                self.assertEqual(acted, button,
                                 f"{name} then Space did not reach {button} ({acted} acted)")

    def test_empty_workspace_shows_no_foreign_document(self):
        # EMPTY_WORKSPACE_SHOWS_NO_FOREIGN_DOCUMENT (R43.2, R43.5). The
        # reference is the start: a workspace with no console that never had a
        # document, its right bar opened, so it draws the design leaf's
        # empty-workspace hint (Part 3) as an empty workspace must. That hint is
        # told from the one a selected console keeps ("Click a SPEC or ADR
        # reference ...") by the inspector of the project console before its
        # document opens. Two ways reach no console shown: every console of
        # workspace 1 minimized, where the document is left and comes back
        # when its console is restored and selected (red until increment 68:
        # the document stays), and a new workspace (passes on 4c3c092). The
        # hint half is red until increment 68.
        with Session(projects=("orchard-demo",)) as session:
            session.click(*RIGHT_BAR)
            time.sleep(0.4)
            never = settled(session, INSPECTOR)
            project_console(session)
            console_hint = settled(session, INSPECTOR)
            session.click(*LEFT_BESIDE_INSPECTOR)
            open_reference(session, (338, 128))
            document = settled(session, INSPECTOR)
            self.assertNotEqual(document, console_hint, "no document opened")
            session.click(*LEFT_BESIDE_INSPECTOR)
            session.key("ctrl+shift+d")
            time.sleep(0.5)
            with self.subTest(half="no foreign document", way="every console minimized"):
                self.assertEqual(settled(session, INSPECTOR), never,
                                 "workspace 1 with every console minimized shows the document")
            session.click(*RESTORE_ALL_BESIDE_INSPECTOR)
            time.sleep(0.6)
            session.click(*LEFT_BESIDE_INSPECTOR)
            time.sleep(0.4)
            with self.subTest(half="the document comes back", way="every console minimized"):
                self.assertEqual(settled(session, INSPECTOR), document,
                                 "the document did not come back with its restored console")
            session.click(*NEW_WORKSPACE)
            time.sleep(0.6)
            with self.subTest(half="no foreign document", way="a new workspace"):
                self.assertEqual(settled(session, INSPECTOR), never,
                                 "the new workspace shows another workspace's document")
            with self.subTest(half="the empty-workspace hint"):
                self.assertNotEqual(never, console_hint,
                                    "a workspace with no console shows the console's hint, "
                                    "not the design leaf's empty-workspace hint")

    def test_empty_workspace_inspector_controls_open_and_close_it(self):
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            session.click(*NEW_WORKSPACE)
            time.sleep(0.6)
            closed = settled(session, INSPECTOR)
            session.click(*RIGHT_BAR)
            time.sleep(0.4)
            opened = settled(session, INSPECTOR)
            self.assertNotEqual(opened, closed, "the right-bar button did not open the inspector")
            session.click(*RIGHT_BAR)
            time.sleep(0.4)
            self.assertEqual(settled(session, INSPECTOR), closed,
                             "the right-bar button did not close it")
            session.click(*RIGHT_BAR)
            time.sleep(0.4)
            session.click(*INSPECTOR_COLLAPSE)
            time.sleep(0.4)
            self.assertEqual(settled(session, INSPECTOR), closed,
                             "the inspector's own collapse control did not close it")

    def test_an_empty_workspace_shows_the_no_console_card_and_hands_back_the_carried_page(self):
        # EMPTY_WORKSPACE_SIDEBAR_SHOWS_THE_NO_CONSOLE_CARD and
        # CARRIED_PROJECT_RETURNS_UNCHANGED_AFTER_AN_EMPTY_WORKSPACE. The
        # reference is the start, before any project context. For the way
        # "every console minimized" the status bar shows the minimized
        # console's dock chip, which the design leaf requires (Part 3), so its
        # status-bar reference is a plain terminal minimized at start, still
        # with no project, then restored and closed (R43.1).
        ways = ("+", "a chip", "a chord", "closing the last console of a second workspace",
                "every console minimized")
        for index, way in enumerate(ways):
            selection = "plain terminal" if index % 2 == 0 else "the project's console"
            with self.subTest(way=way, selection=selection), \
                    Session(projects=("orchard-demo",)) as session:
                no_context = (settled(session, SIDEBAR), settled(session, STATUS_PROJECT))
                if way == "every console minimized":
                    session.open_console()
                    session.key("ctrl+shift+d")
                    time.sleep(0.5)
                    no_context = (no_context[0], settled(session, STATUS_PROJECT))
                    session.click(*RESTORE_ALL)
                    time.sleep(0.4)
                    session.click(*ONE)
                    session.key("ctrl+shift+w")
                    time.sleep(0.4)
                    session.key("Tab")
                    session.key("Return")
                    time.sleep(0.6)
                project_console(session)
                session.open_console()                      # plain, carrying the project
                session.click(*SIDEBAR_SPECIFICATIONS)      # a drill page
                time.sleep(0.4)
                session.click(*(RIGHT if selection == "plain terminal" else LEFT))
                session.click(*RIGHT_BAR)
                time.sleep(0.4)
                carried = (settled(session, SIDEBAR), settled(session, STATUS_PROJECT),
                           settled(session, INSPECTOR))
                if way == "+":
                    session.click(*NEW_WORKSPACE)
                else:
                    session.click(*NEW_WORKSPACE)           # an empty workspace 2 to reach
                    time.sleep(0.4)
                    if way in ("closing the last console of a second workspace",
                               "every console minimized"):
                        session.open_console()
                    session.key("ctrl+shift+1")
                    time.sleep(0.4)
                    if way == "a chip":
                        session.click(*CHIP_2_FROM_1)
                    elif way == "a chord":
                        session.key("ctrl+shift+2")
                    elif way == "every console minimized":
                        session.key("ctrl+shift+2")
                        time.sleep(0.4)
                        session.key("ctrl+shift+d")
                    else:
                        session.key("ctrl+shift+2")
                        time.sleep(0.4)
                        session.key("ctrl+shift+w")
                        time.sleep(0.4)
                        session.key("Tab")
                        session.key("Return")
                time.sleep(0.6)
                with self.subTest(half="the empty workspace shows no project"):
                    self.assertEqual(settled(session, SIDEBAR), no_context[0],
                                     "the empty workspace's sidebar shows a project")
                    self.assertEqual(settled(session, STATUS_PROJECT), no_context[1],
                                     "the empty workspace's status bar names a project")
                    session.click(*SIDEBAR_OVERVIEW)
                    time.sleep(0.4)
                    self.assertEqual((settled(session, SIDEBAR), settled(session, STATUS_PROJECT)),
                                     no_context, "a sidebar destination acted in the empty workspace")
                with self.subTest(half="the carried page comes back"):
                    session.click(*CHIP_1_FROM_2)
                    time.sleep(0.6)
                    self.assertEqual((settled(session, SIDEBAR), settled(session, STATUS_PROJECT),
                                      settled(session, INSPECTOR)), carried,
                                     "the carried page did not come back unchanged")

    def test_an_empty_workspace_hands_back_the_carried_query_as_left(self):
        # CARRIED_PROJECT_QUERY_RETURNS_AS_LEFT_AFTER_AN_EMPTY_WORKSPACE (red on
        # 4c3c092: `Inspector::set_context` empties the query on the change to
        # the empty workspace's context). Workspace A shows orchard-demo beside
        # its console in one session and beside a plain terminal in the other.
        # Each text is set with the project console selected (the plain
        # terminal's carried page is inert, Q11) and read back before the
        # switch; then the case's pane is selected and the sidebar captured.
        # "valve" matches no path, so a lost filter lists SPEC-0001 again.
        for selection, pane in (("the project's console", LEFT), ("plain terminal", RIGHT)):
            with Session(projects=("orchard-demo",)) as session:
                project_console(session)
                session.open_console()
                cases = (
                    ("a drill page's filter", FILTER_BY_PATH, "valve",
                     lambda: session.click(*SIDEBAR_SPECIFICATIONS), (), "+"),
                    ("a submitted Search project query", QUERY, "orchard",
                     lambda: session.key("ctrl+shift+k"), ("Return",), "a chord"),
                )
                for case, field, query, page, submit, way in cases:
                    with self.subTest(selection=selection, case=case):
                        session.click(*LEFT)
                        page()
                        time.sleep(0.5)
                        session.click(*field)
                        session.key("ctrl+a")
                        session.key("BackSpace")
                        session.type(query)
                        for key in submit:
                            session.key(key)
                        time.sleep(0.8)
                        self.assertEqual(field_text(session), query, "the field did not take the text")
                        session.click(*pane)
                        time.sleep(0.4)
                        left = settled(session, SIDEBAR)
                        if way == "+":
                            session.click(*NEW_WORKSPACE)
                        else:
                            session.key("ctrl+shift+2")
                        time.sleep(0.6)
                        session.key("ctrl+shift+1")
                        time.sleep(0.6)
                        self.assertEqual(settled(session, SIDEBAR), left,
                                         f"{case} did not come back as left")
                        session.click(*field)
                        got = field_text(session)
                        self.assertEqual(got, query, f"the field holds {got!r}, not {query!r}")
        # With a document open (R68.1 extended): a SPEC reference printed in
        # P's console opened, then the filter set; both ways into an empty
        # workspace and back (red on 37f1a3c: the watch key holds the document,
        # so the return re-arms the watch and the catalog refresh drops the
        # filter). The return waits 1.5 s, past the watch's first poll.
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            session.click(*RIGHT_BAR)
            time.sleep(0.4)
            document_opened(self, session)
            session.click(*SIDEBAR_SPECIFICATIONS)
            time.sleep(0.5)
            ways = {
                "+, then Ctrl+Shift+1": (lambda: session.click(*NEW_WORKSPACE),
                                         lambda: session.key("ctrl+shift+1")),
                "every console minimized, then Restore all and a console click": (
                    lambda: session.key("ctrl+shift+d"),
                    lambda: (session.click(*RESTORE_ALL_BESIDE_INSPECTOR), time.sleep(0.6),
                             session.click(*LEFT_BESIDE_INSPECTOR))),
            }
            for way, (away, back) in ways.items():
                with self.subTest(selection="the project's console", case="a drill page's filter",
                                  document="open", way=way):
                    left = filtered(self, session, "valve", LEFT_BESIDE_INSPECTOR)
                    away()
                    time.sleep(0.6)
                    back()
                    time.sleep(1.5)
                    self.assertEqual(settled(session, SIDEBAR), left,
                                     "the drill page's filter did not come back as left with a document open")
                    session.click(*FILTER_BY_PATH)
                    got = field_text(session)
                    self.assertEqual(got, "valve", f"the field holds {got!r}, not 'valve'")

    def test_opening_a_document_keeps_the_drill_filter(self):
        # OPENING_A_DOCUMENT_KEEPS_THE_DRILL_FILTER (UIB-039, red on ee9fe38
        # and 37f1a3c: the document is part of the watch key, the re-armed
        # watch reports the catalog attached and the refresh resets the
        # filter). No workspace change. "valve" matches no path, so opening
        # SPEC-0001 moves no row highlight, and a lost filter lists it again.
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            session.click(*RIGHT_BAR)
            time.sleep(0.4)
            session.click(*SIDEBAR_SPECIFICATIONS)
            time.sleep(0.5)
            left = filtered(self, session, "valve", LEFT_BESIDE_INSPECTOR)
            document_opened(self, session)
            self.assertEqual(settled(session, SIDEBAR), left,
                             "opening a document changed the filtered drill page")
            session.click(*FILTER_BY_PATH)
            got = field_text(session)
            self.assertEqual(got, "valve", f"the field holds {got!r}, not 'valve'")

    def test_plain_terminal_inspector_document_controls_act(self):
        # PLAIN_TERMINAL_INSPECTOR_DOCUMENT_CONTROLS_ACT: Source and then x,
        # with the project's console selected (the reference) and with a plain
        # terminal selected, give the same inspector regions.
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            session.open_console()
            session.click(*RIGHT_BAR)
            time.sleep(0.4)
            results = {}
            for selection, pane in (("project console", LEFT_BESIDE_INSPECTOR),
                                    ("plain terminal", RIGHT_BESIDE_INSPECTOR)):
                session.click(*LEFT_BESIDE_INSPECTOR)
                open_reference(session, (338, 128))
                session.click(*pane)
                session.click(*SOURCE_TAB)
                time.sleep(0.4)
                source = settled(session, INSPECTOR)
                session.click(*DOCUMENT_CLOSE)
                time.sleep(0.4)
                results[selection] = (source, settled(session, INSPECTOR))
            reference, plain = results["project console"], results["plain terminal"]
            self.assertEqual(plain[0], reference[0], "Source did not show the source")
            self.assertEqual(plain[1], reference[1], "the chip's x did not close the document")

    def test_sidebar_page_keys_reach_its_controls_and_open_a_record(self):
        # SIDEBAR_PAGE_KEYS_REACH_AND_WORK_ITS_CONTROLS, no pointer on the
        # page. Each step's frame tells where the keyboard is by its ring.
        with with_records(Session(projects=("orchard-demo",))) as session:
            project_console(session)
            logs = [session.start_probe("project")]
            session.open_console()
            logs.append(session.start_probe("plain"))

            def after(*keys, wait=0.4) -> bytes:
                for key in keys:
                    session.key(key)
                time.sleep(wait)
                return settled(session, SIDEBAR)

            # Specifications becomes the sidebar's destination.
            after("ctrl+shift+e", "Down", "Down", "Return", "Escape", "Escape")
            for selected, pane in (("plain", RIGHT), ("project", LEFT)):
                session.click(*pane)
                hidden = settled(session, INSPECTOR)
                silent = [log.read_bytes() for log in logs]
                destinations = after("ctrl+shift+e")
                section = after("Return", wait=1.5)
                refresh = after("Tab")
                with self.subTest(selected=selected, control="Refresh"):
                    self.assertTrue(len({destinations, section, refresh}) == 3, "Tab moved nothing")
                    self.assertTrue(after("Return", wait=1.5) == refresh, "Refresh lost the keyboard")
                with self.subTest(selected=selected, control="the wrap"):
                    self.assertTrue(after("shift+Tab") == section, "Shift+Tab did not go back")
                    self.assertTrue(after("shift+Tab") != section, "Shift+Tab did not wrap")
                    self.assertTrue(after("Tab") == section, "Tab did not wrap")
                with self.subTest(selected=selected, control="a record of the second page"):
                    first = after("Tab", "Tab", "Tab")
                    self.assertTrue(after("Down") != first, "Down did not move in the list")
                    second = after("Tab", "Return")
                    self.assertTrue(after("Return", wait=1) != second, "the list did not get the keyboard")
                    self.assertTrue(settled(session, INSPECTOR) != hidden, "no document opened")
                with self.subTest(selected=selected, control="the keyboard is in the document"):
                    session.type("q")
                    session.key("Escape")
                    time.sleep(0.4)
                    self.assertTrue(settled(session, INSPECTOR) == hidden, "Escape did not leave the document")
                with self.subTest(selected=selected, control="Escape"):
                    after("ctrl+shift+e", "Tab", "Tab", "Tab")
                    self.assertTrue(after("Escape") == destinations, "Escape did not go to the destinations")
                    self.assertEqual([log.read_bytes() for log in logs], silent, "a program got a key")
                    session.key("Escape")
                    self.assertEqual(gains(logs, lambda: session.type("N7")), {selected: b"N7"})
            session.open_project_console()     # the page's records are per project console
            with self.subTest(control="a click on another console"):
                after("ctrl+shift+e", "Return", wait=1.5)
                after("Tab", "Tab", "Tab")
                session.click(*LEFT)
                time.sleep(1)
                self.assertEqual(gains(logs, lambda: session.type("R4")), {"project": b"R4"})
                after("ctrl+shift+e", "Escape", "Escape")
            with self.subTest(selected="project", control="the section, on a page of several"):
                pages = [after("ctrl+shift+e", "End", "Up", "Return", wait=1), after("Down")]
                session.type("valve")          # Search project opens in its query
                self.assertEqual(field_text(session), "valve")
                self.assertTrue(after("shift+Tab", "shift+Tab", "shift+Tab", "Up") == pages[0],
                                "Up on the section did not go back to the first")

    def test_the_last_projects_page_works_beside_a_plain_terminal(self):
        # CARRIED_PROJECT_PAGE_WORKS_BESIDE_A_PLAIN_TERMINAL: with the
        # project's console still open, then closed, the page gives the frames
        # it gives with that console selected, and opens a record in the
        # hidden inspector.
        with with_records(Session(projects=("orchard-demo",))) as session:
            project_console(session)
            session.open_console()
            log = session.start_probe("plain")
            session.click(*LEFT)
            session.click(*SIDEBAR_SPECIFICATIONS)
            time.sleep(1)
            whole = settled(session, SIDEBAR)
            narrowed = filtered(self, session, "orchard", LEFT)
            session.click(*PAGE_REFRESH)
            time.sleep(1)
            session.click(*NEXT_PAGE)
            session.click(*LEFT)
            second = settled(session, SIDEBAR)
            self.assertTrue(len({whole, narrowed, second}) == 3, "the reference page did not act")
            for source, plain in (("open", RIGHT), ("closed", ONE)):
                if source == "closed":
                    session.click(*LEFT)
                    session.key("ctrl+shift+w")
                    time.sleep(0.5)
                    session.click(*CLOSE_CONSOLE_CONFIRM)
                    time.sleep(0.8)
                session.click(*plain)
                session.click(*PAGE_REFRESH)
                time.sleep(1)
                with self.subTest(source=source, act="filter"):
                    self.assertTrue(filtered(self, session, "orchard", plain) == narrowed)
                with self.subTest(source=source, act="Refresh, then the next page"):
                    session.click(*PAGE_REFRESH)
                    time.sleep(1)
                    session.click(*NEXT_PAGE)
                    session.click(*plain)
                    self.assertTrue(settled(session, SIDEBAR) == second)
                with self.subTest(source=source, act="open a record"):
                    hidden = settled(session, INSPECTOR)
                    double_click(session, FIRST_RECORD)
                    time.sleep(1)
                    self.assertTrue(settled(session, INSPECTOR) != hidden, "no document opened")
                    session.click(*RIGHT_BAR)
                    self.assertTrue(settled(session, INSPECTOR) == hidden)
                self.assertEqual(log.read_bytes(), b"", "the page's keys reached the terminal")
                probe_receives(self, session, log, "K4")
                log.write_bytes(b"")


if __name__ == "__main__":
    unittest.main()
