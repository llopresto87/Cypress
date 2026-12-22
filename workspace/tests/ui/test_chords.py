"""Chords in panes, stopped panes, the reader, editors and fields
(SPEC-0002 §4.3), black box on the shared driver (§6.11).

A stopped pane is what a restart restores: the app is closed with its window
(which saves the layout) and started again on the same configuration, and
each console comes back stopped. `restart` does that.
"""
from __future__ import annotations

import json
import time
import unittest

from driver import POINTS, Session, wait_for
from test_keyboard import (CHIP_1_FROM_2, FIRST_ROW_OF_ONE, LEFT, NEW_WORKSPACE, ONE, RIGHT,
                           RIGHT_BAR, SIDEBAR, gains, open_reference, own_selection, prints,
                           project_console, settled)

WINDOW = (0, 0, 1438, 873)
SETTINGS_PANEL = (288, 63, 1150, 780)
CHIPS = (540, 10, 300, 40)                  # the top bar's workspace chips
SIDEBAR_BACK = (23, 87)                     # a drill page's back arrow
QUERY = (99, 341)                           # the Search project query
READER_BODY = (1150, 520)                   # the inspector's rendered document
SPEC_ROW = (127, 269)                       # the first record of the Specifications page
SIDEBAR_SPECIFICATIONS = (96, 324)
READER = (990, 63, 446, 775)                # the inspector column, when open
PROJECTS_TITLE = (300, 70, 680, 50)         # the Projects panel's title strip
GRID_OF_ONE = (298, 119, 700, 400)          # the upper grid of one console


def restart(session: Session) -> None:
    """Close the window (saving the layout) and start the app again on the
    same configuration: its consoles come back stopped."""
    session.key("alt+F4")
    wait_for(lambda: session.app.poll() is not None, what="the app to close")
    session._start_app()
    time.sleep(1)


class Chords(unittest.TestCase):

    longMessage = False     # a frame is megabytes: a failure prints its message only

    def test_unavailable_registered_chords_write_no_bytes(self):
        # UNAVAILABLE_REGISTERED_CHORD_REACHES_NO_PROGRAM: one running probe
        # pane, one workspace, no console needing attention, not arranging.
        unavailable = [
            "ctrl+shift+F5", "ctrl+shift+F7", "ctrl+shift+bracketleft", "ctrl+shift+bracketright",
            "ctrl+shift+period", "ctrl+shift+comma",                     # one workspace
            *(f"ctrl+shift+{digit}" for digit in "23456789"),           # absent workspaces
            "ctrl+shift+Left", "ctrl+shift+Right", "ctrl+shift+Up", "ctrl+shift+Down",
            "ctrl+shift+Prior", "ctrl+shift+Next",                       # one console
            "ctrl+shift+c",                                              # nothing selected
        ]
        with Session() as session:
            session.open_console()
            log = session.start_probe("chords")
            for chord in unavailable:
                with self.subTest(chord=chord):
                    before = log.read_bytes()
                    session.key(chord)
                    time.sleep(0.3)
                    self.assertEqual(log.read_bytes()[len(before):], b"",
                                     f"{chord} wrote bytes to the program")

    def test_shift_page_keys_reach_a_program_in_the_alternate_screen(self):
        # UNAVAILABLE_REGISTERED_CHORD_REACHES_NO_PROGRAM, its alternate-screen
        # exemption (R72.4, confirmed by the owner on 2026-12-18): the console
        # has no history there, so Shift+Page Up and Shift+Page Down are the
        # full-screen program's keys.
        with Session() as session:
            session.open_console()
            log = session.start_probe("alternate", "--modes", "1049")
            for key, sent in (("shift+Prior", b"\x1b[5;2~"), ("shift+Next", b"\x1b[6;2~")):
                with self.subTest(screen="alternate", key=key):
                    before = log.read_bytes()
                    session.key(key)
                    time.sleep(0.3)
                    self.assertEqual(log.read_bytes()[len(before):], sent,
                                     f"{key} did not reach the program in the alternate screen")
        # Guard: on the primary screen, with history above, the keys page the
        # history and the program receives nothing.
        with Session() as session:
            session.open_console()
            session.type_line("seq 1 200")
            time.sleep(0.5)
            log = session.start_probe("primary")
            live = settled(session, GRID_OF_ONE)
            session.key("shift+Prior")
            time.sleep(0.3)
            with self.subTest(screen="primary"):
                self.assertNotEqual(settled(session, GRID_OF_ONE), live,
                                    "Shift+Page Up did not page the history")
                session.key("shift+Next")
                time.sleep(0.3)
                self.assertEqual(log.read_bytes(), b"",
                                 "Shift+Page Up or Down on the primary screen wrote bytes to the program")

    def test_search_chord_equals_a_click_on_the_search_field(self):
        # SEARCH_CHORD_EQUALS_THE_SEARCH_FIELD and STOPPED_PANE_ANSWERS_BUILT_IN_CHORDS:
        # the sidebar after the chord and a typed query equals the sidebar
        # after a click on the search field and the same query, from the same
        # state. The project console is left, a plain terminal carrying its
        # project right.
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            session.open_console()

            def searched(pane, by):
                session.click(*pane)
                session.key("ctrl+u")                   # an empty command line
                if by == "chord":
                    session.key("ctrl+shift+k")
                else:
                    session.click(*POINTS["search"])
                time.sleep(0.5)
                session.type("pump")
                time.sleep(0.3)
                frame = settled(session, SIDEBAR)
                self.reset(session, pane)
                return frame

            for state in ("running", "stopped"):
                if state == "stopped":
                    restart(session)
                # The reference: the click with the project's own console
                # selected opens Search project with the query holding the
                # keys (§3.3; its status dot is drawn per state, hence per state).
                search_project = searched(LEFT, "click")
                for pane, kind in ((LEFT, "project console"), (RIGHT, "plain terminal")):
                    with self.subTest(state=state, selected=kind):
                        if kind == "plain terminal":
                            session.click(*LEFT)        # the project the plain terminal carries
                            session.click(*RIGHT)
                            self.assertEqual(searched(pane, "click"), search_project,
                                             "the search field did not open Search project for the carried project")
                        self.assertEqual(searched(pane, "chord"), search_project,
                                         "Ctrl+Shift+K differs from a click on the search field")

    def reset(self, session: Session, pane) -> None:
        """Back to the sidebar's main page with an empty query, the pane selected."""
        session.click(*QUERY)
        session.key("ctrl+a")
        session.key("BackSpace")
        session.click(*SIDEBAR_BACK)
        time.sleep(0.3)
        session.click(*SIDEBAR_BACK)
        time.sleep(0.3)
        session.click(*pane)

    def test_stopped_pane_builtin_chords_act_or_say_why(self):
        # STOPPED_PANE_ANSWERS_BUILT_IN_CHORDS: on a stopped plain terminal,
        # Ctrl+Shift+F10 equals Ctrl+Shift+S, and every built-in whose running
        # result is visible (references, find, paste, the plant navigation)
        # shows that result or a notice.
        with Session() as session:
            session.open_console()
            restart(session)
            session.click(*ONE)
            session.key("ctrl+shift+s")
            time.sleep(0.6)
            settings = settled(session, SETTINGS_PANEL)
            session.key("Escape")
            time.sleep(0.4)
            session.click(*ONE)
            with self.subTest(chord="ctrl+shift+F10"):
                session.key("ctrl+shift+F10")
                time.sleep(0.6)
                self.assertEqual(settled(session, SETTINGS_PANEL), settings,
                                 "Ctrl+Shift+F10 did not open Settings")
                session.key("Escape")
                time.sleep(0.4)
            own_selection(session, "stopped paste")
            for chord in ("ctrl+shift+F8", "ctrl+shift+F11", "shift+Insert", "ctrl+shift+F9"):
                with self.subTest(chord=chord):
                    session.click(*ONE)
                    time.sleep(8)                       # any earlier notice has gone
                    before = settled(session, WINDOW)
                    session.key(chord)
                    time.sleep(0.6)
                    self.assertNotEqual(settled(session, WINDOW), before,
                                        f"{chord} did nothing on a stopped pane and said nothing")
                    if chord == "ctrl+shift+F9":
                        session.key("ctrl+shift+F9")
                    else:
                        session.key("Escape")
                    time.sleep(0.4)

    def test_stopped_pane_notice_only_for_a_chord_that_needs_a_session(self):
        # STOPPED_PANE_ANSWERS_BUILT_IN_CHORDS, the notice's scope: on a
        # stopped plain terminal with accessibility off (no terminal review),
        # Ctrl+Shift+F7 is swallowed silently, as on a running pane, since a
        # "needs a running console" notice would state a false why; F11 (find)
        # does need the session and shows the notice, which also shows the
        # frame can change after the pause.
        with Session() as session:
            session.open_console()
            restart(session)
            session.click(*ONE)
            time.sleep(8)                               # any earlier notice has gone
            before = settled(session, WINDOW)
            session.key("ctrl+shift+F7")
            time.sleep(0.6)
            self.assertEqual(settled(session, WINDOW), before,
                             "Ctrl+Shift+F7 without the terminal review changed the window (a notice)")
            session.key("ctrl+shift+F11")
            time.sleep(0.6)
            self.assertNotEqual(settled(session, WINDOW), before,
                                "Ctrl+Shift+F11 on a stopped pane showed no notice")

    def test_workspace_chords_switch_from_the_reader_and_the_sidebar(self):
        # WORKSPACE_CHORD_SWITCHES_FROM_THE_READER_AND_THE_SIDEBAR: from each
        # place the keyboard can be, the chips after the chord equal the chips
        # after a click on workspace 2's chip.
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            session.click(*NEW_WORKSPACE)
            time.sleep(0.5)
            session.key("ctrl+shift+1")
            time.sleep(0.5)
            session.click(*ONE)
            session.click(674, 29)                      # workspace 2's chip, from workspace 1
            time.sleep(0.5)
            shown_2 = settled(session, CHIPS)
            session.click(*CHIP_1_FROM_2)
            time.sleep(0.5)
            open_reference(session, FIRST_ROW_OF_ONE)
            places = {
                "the reader body": lambda: session.click(*READER_BODY),
                "the sidebar list": lambda: (session.click(*SIDEBAR_SPECIFICATIONS),
                                             time.sleep(0.4), session.click(*SPEC_ROW)),
                "the sidebar keyboard session": lambda: (session.click(*LEFT_OF_READER),
                                                         session.key("ctrl+shift+e")),
            }
            for place, put in places.items():
                for chord in ("ctrl+shift+2", "ctrl+shift+period"):
                    with self.subTest(keyboard=place, chord=chord):
                        put()
                        time.sleep(0.4)
                        session.key(chord)
                        time.sleep(0.5)
                        self.assertEqual(settled(session, CHIPS), shown_2,
                                         f"{chord} did not switch to workspace 2")
                        session.click(*CHIP_1_FROM_2)
                        time.sleep(0.5)
                        session.click(*SIDEBAR_BACK)
                        time.sleep(0.3)

    def test_the_inspector_chord_does_what_its_button_does(self):
        # INSPECTOR_CHORD_EQUALS_THE_RIGHT_BAR_BUTTON: from each place the
        # window after Ctrl+Shift+F12 is the window after a click on the
        # button, shown and hidden (the ring says where the keyboard is).
        chord = "ctrl+shift+F12"

        def equals_the_button(session):
            hidden = settled(session, WINDOW)
            session.click(*RIGHT_BAR)
            shown = settled(session, WINDOW)
            session.click(*RIGHT_BAR)
            self.assertTrue(shown != hidden, "the button did nothing")
            for expected in (shown, hidden):
                session.key(chord)
                time.sleep(0.4)
                self.assertTrue(settled(session, WINDOW) == expected, "the chord differs from the button")

        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            logs = [session.start_probe("left", "--emit", str(session.home / "left.emit"))]
            with self.subTest(keyboard="a running project console"):
                self.assertEqual(gains(logs, lambda: equals_the_button(session)), {})
            with self.subTest(keyboard="the document in the inspector"):
                prints(session, "left", "\x1b[2J\x1b[HSPEC-0001\r\n")
                hidden = settled(session, READER)
                session.click(*FIRST_ROW_OF_ONE)
                time.sleep(0.8)
                self.assertTrue(settled(session, READER) != hidden, "no document opened")
                session.click(*READER_BODY)
                self.assertEqual(gains(logs, lambda: session.key(chord)), {})
                self.assertTrue(settled(session, READER) == hidden, "the inspector did not hide")
                self.assertEqual(gains(logs, lambda: session.type("N5")), {"left": b"N5"})
            session.open_console()
            logs.append(session.start_probe("plain"))
            with self.subTest(keyboard="a running plain terminal"):
                self.assertEqual(gains(logs, lambda: equals_the_button(session)), {})
            session.click(*NEW_WORKSPACE)
            time.sleep(0.5)
            with self.subTest(keyboard="the empty-workspace card"):
                equals_the_button(session)
        with Session() as session:
            session.open_console()
            restart(session)
            session.click(*ONE)
            with self.subTest(keyboard="a stopped console"):
                equals_the_button(session)
        # SAVED_CHORD_KEEPS_ITS_COMMAND_OVER_THE_NEW_ROW.
        with Session(workspace={"shortcuts": {"panel.projects": "Ctrl+Shift+F12"}}) as session:
            session.open_console()
            hidden = settled(session, WINDOW)
            session.click(*POINTS["projects"])
            projects = settled(session, PROJECTS_TITLE)
            session.key("Escape")
            time.sleep(0.4)
            with self.subTest(keyboard="a console", saved="Ctrl+Shift+F12 is Projects"):
                self.assertTrue(settled(session, WINDOW) == hidden)
                session.key(chord)
                time.sleep(0.6)
                self.assertTrue(settled(session, PROJECTS_TITLE) == projects, "the saved chord lost its command")
                session.key("Escape")
                time.sleep(0.4)
                self.assertTrue(settled(session, WINDOW) == hidden, "the chord also showed the inspector")

    def test_workspace_chord_ends_a_title_edit_keeping_its_text(self):
        with Session() as session:
            session.open_console()
            session.click(*NEW_WORKSPACE)
            time.sleep(0.5)
            session.key("ctrl+shift+1")
            time.sleep(0.5)
            session.click(674, 29)
            time.sleep(0.5)
            shown_2 = settled(session, CHIPS)
            session.click(*CHIP_1_FROM_2)
            time.sleep(0.5)
            session.click(*ONE)
            session.key("ctrl+shift+r")
            time.sleep(0.4)
            session.key("ctrl+a")
            session.type("TITLEX")
            session.key("ctrl+shift+2")
            time.sleep(0.5)
            self.assertEqual(settled(session, CHIPS), shown_2, "the chord did not switch workspaces")
            session.key("alt+F4")
            wait_for(lambda: session.app.poll() is not None, what="the app to close")
            titles = [node.get("title") for node in
                      json.loads(session.workspace_json())["layout"].get("nodes", [])
                      if isinstance(node, dict)]
            self.assertIn("TITLEX", json.dumps(json.loads(session.workspace_json())),
                          f"the pane title is not the typed text: {titles}")

    def test_chord_for_a_missing_workspace_keeps_the_title_edit(self):
        # WORKSPACE_CHORD_ENDS_A_TITLE_EDIT_KEEPING_ITS_TEXT, its unavailable
        # side (§6.4: an unavailable chord has no side effect): with two
        # workspaces, Ctrl+Shift+5 neither switches nor ends the edit, so a
        # letter typed after it joins the title that Enter saves.
        with Session() as session:
            session.open_console()
            session.click(*NEW_WORKSPACE)
            time.sleep(0.5)
            session.key("ctrl+shift+1")
            time.sleep(0.5)
            shown_1 = settled(session, CHIPS)
            session.click(*ONE)
            session.key("ctrl+shift+r")
            time.sleep(0.4)
            session.key("ctrl+a")
            session.type("TITLEX")
            session.key("ctrl+shift+5")
            time.sleep(0.5)
            self.assertEqual(settled(session, CHIPS), shown_1, "Ctrl+Shift+5 changed the chips")
            session.type("Y")
            session.key("Return")
            time.sleep(0.4)
            session.key("alt+F4")
            wait_for(lambda: session.app.poll() is not None, what="the app to close")
            self.assertIn("TITLEXY", session.workspace_json(),
                          "the title edit ended at Ctrl+Shift+5 (the typed letter is not in the title)")

    def test_chords_insert_nothing_in_single_line_fields(self):
        # CHORD_INSERTS_NOTHING_IN_A_SINGLE_LINE_FIELD.
        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            fields = {
                "Projects find": lambda: session.key("ctrl+shift+p"),
                "Bookmarks find": lambda: session.key("ctrl+shift+b"),
                "Search project query": lambda: session.click(*POINTS["search"]),
            }
            for name, open_field in fields.items():
                with self.subTest(field=name):
                    session.click(*ONE)
                    open_field()
                    time.sleep(0.5)
                    session.type("ab")
                    session.key("ctrl+shift+m")
                    session.key("ctrl+a")
                    session.key("ctrl+c")
                    time.sleep(0.3)
                    self.assertEqual(session.selection(), "ab", f"Ctrl+Shift+M changed the {name} field")
                    session.key("ctrl+a")
                    session.key("BackSpace")
                    session.key("Escape")
                    time.sleep(0.4)


LEFT_OF_READER = (457, 450)


if __name__ == "__main__":
    unittest.main()
