"""Relocate… in Projects (SPEC-0002 §4.6's Relocate contracts), black box on
the shared driver (§6.11).

The owner's answer to Q2 (2026-12-17, "Refuse with a notice"): Relocate… on a
project whose folder is still there changes nothing and says so on the
Projects panel; on a project whose folder is missing it relocates as today.
The folder chooser is the system's (GTK on the private display), driven by
its location entry: Ctrl+L, the folder's path, Return, then Open. Records are read from
`workspace.json` by path, so a file the app rewrote in its own format
compares equal when nothing in it changed.
"""
from __future__ import annotations

import json
import time
import unittest
from pathlib import Path

from driver import POINTS, Session, wait_for
from test_keyboard import PROJECTS_PANEL, settled

ROW_MORE = (945, 304)               # the first Projects row's "..." button
PANEL_TITLE = (300, 75, 380, 50)    # the Projects panel's title and subtitle
RECORD = {"name": "Orchard demo", "harness": "shell", "pinned": False,
          "last_opened": 1_700_000_000, "hidden": False}


def records(session: Session) -> tuple[dict, dict]:
    """The saved `projects` paths and `launcher` records, keyed by path."""
    saved = json.loads(session.workspace_json())
    projects = {entry["path"] for entry in saved.get("projects", [])}
    launcher = {entry["path"]: {key: entry.get(key, False if key in ("pinned", "hidden") else None)
                                for key in RECORD}
                for entry in saved.get("launcher", [])}
    return projects, launcher


def relocate_session() -> Session:
    """A session whose launcher already holds orchard-demo's record, as a
    project used before (so its Projects row offers Relocate…)."""
    session = Session(projects=("orchard-demo",))
    orchard = str(session.plants[0])
    saved = json.loads((session.dirs["config"] / "workspace.json").read_text())
    saved["launcher"] = [{"path": orchard, **RECORD}]
    (session.dirs["config"] / "workspace.json").write_text(json.dumps(saved))
    return session


def relocate_to(session: Session, folder: Path) -> None:
    """Projects, the first row's "...", Relocate…, and `folder` named in the
    chooser's location entry."""
    session.click(*ROW_MORE)
    time.sleep(0.6)
    session.key("Down")
    session.key("Down")
    session.key("Return")

    def chooser():
        found = session._x(["xdotool", "search", "--onlyvisible", "--name", "Choose a project folder"],
                           check=False).stdout.split()
        return found or None
    wait_for(chooser, timeout=10, what="the folder chooser")
    time.sleep(0.8)
    # The path with a trailing slash shows that folder (whatever the entry's
    # completion offers); Open (Alt+O) then chooses the folder shown.
    session.key("ctrl+l")
    time.sleep(0.3)
    session.type(f"{folder}/")
    time.sleep(0.3)
    session.key("Return")
    time.sleep(1.0)
    session.key("alt+o")
    wait_for(lambda: chooser() is None, timeout=10, what="the chooser to close")
    time.sleep(1.5)


class Relocate(unittest.TestCase):

    longMessage = False     # a frame is megabytes: a failure prints its message only

    def test_relocate_keeps_the_present_project_and_its_record(self):
        # RELOCATE_KEEPS_A_PRESENT_PROJECT_LISTED, RELOCATE_NEVER_MOVES_HISTORY_TO_ANOTHER_FOLDER
        # and RELOCATE_OF_A_PRESENT_PROJECT_SAYS_IT_CHANGED_NOTHING: orchard-demo
        # is available; whichever folder is chosen, Projects and the saved
        # records stay as they were, no Launch console card opens and the
        # panel stays open with its refusal banner.
        for chosen in ("an unrelated folder", "the project's own folder"):
            with self.subTest(chosen=chosen), relocate_session() as session:
                orchard = session.plants[0]
                folder = orchard
                if chosen == "an unrelated folder":
                    folder = session.dirs["plants"] / "plain-folder"
                    folder.mkdir()
                before = records(session)
                session.click(*POINTS["projects"])
                time.sleep(1)
                title, panel = settled(session, PANEL_TITLE), settled(session, PROJECTS_PANEL)
                relocate_to(session, folder)
                self.assertEqual(records(session), before,
                                 f"Relocate to {chosen} changed the saved projects or launcher records")
                self.assertEqual(settled(session, PANEL_TITLE), title,
                                 f"Relocate to {chosen} left the Projects panel (a Launch console card opened)")
                self.assertNotEqual(settled(session, PROJECTS_PANEL), panel,
                                    f"Relocate to {chosen} showed no notice on the Projects panel")

    def test_relocate_of_a_missing_project_moves_its_record_as_today(self):
        # The guard the refusal must keep (RELOCATE_KEEPS_A_PRESENT_PROJECT_LISTED's
        # Note, AC-26's last sentence): orchard-demo's folder is moved away
        # while the app runs, so its row is unavailable; Relocate… to its new
        # place hides the old record and gives the new one its name, harness,
        # pin and date.
        with relocate_session() as session:
            orchard = session.plants[0]
            moved = orchard.with_name("orchard-moved")
            orchard.rename(moved)
            session.click(*POINTS["projects"])
            time.sleep(1)
            relocate_to(session, moved)
            _, launcher = records(session)
            self.assertEqual(launcher.get(str(moved)), RECORD,
                             f"the relocated record is {launcher.get(str(moved))}")
            self.assertTrue(launcher.get(str(orchard), {}).get("hidden"),
                            "the missing folder's record was not hidden")


if __name__ == "__main__":
    unittest.main()
