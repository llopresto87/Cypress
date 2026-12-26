"""SPEC-0003 SSH user flows on the Workspace driver's private X display."""
from __future__ import annotations

import json
import time
import unittest

from driver import wait_for
from ssh_fixture import SshSession, replay, session_id
from test_keyboard import FIRST_ROW_OF_ONE, double_click, field_text

PROJECTS, BOOKMARKS = "ctrl+shift+p", "ctrl+shift+b"
# The first Bookmarks row under Recent or Pinned, on the 1440x900 display.
PIN, MORE, BELOW = (1046, 304), (1078, 304), (855, 204)
HARNESSES = {"claude": "claude", "opencode": "opencode", "codex": "codex", "prime": "prime-agent"}
SHELL = ["shell"]
LS = ["screen", "-ls"]


def saved(session):
    return json.loads(session.workspace_json())


def row(session, kind):
    return next((r for r in saved(session).get("ssh_folders", []) if r["kind"] == kind), {})


def add(session, kind):
    session.key("shift+Tab")  # search -> last footer action
    session.key("Return")
    title = f"Add SSH {kind}"
    wait_for(lambda: title in session.windows(), timeout=2, what=title)


def bookmark_menu(session, choice):
    session.click(*MORE)
    # A pointer-opened menu has no initial keyboard selection.
    for _ in range(choice + 1):
        session.key("Down")
    session.key("Return")


def tmux(name):
    return ["tmux", "-L", "cypress-workspace", "-f", "/dev/null", "new-session", "-A", "-s", name]


def create_screen(name):
    return ["screen", "-c", "/dev/null", "-m", "-S", name]


class SshFolders(unittest.TestCase):
    def test_ssh_lists_open_and_restore(self):
        with SshSession() as s:
            s.key(PROJECTS)
            add(s, "project")
            s.type("dev@@box")
            s.key("Tab")
            s.type_line("relative")
            self.assertEqual(field_text(s), "dev@@box")
            s.type_line("oak.invalid")
            self.assertEqual(field_text(s), "relative")
            self.assertFalse(row(s, "project"))
            s.type_line("/srv/grove")
            wait_for(lambda: row(s, "project"), what="saved SSH project")
            self.assertEqual(row(s, "project")["program"], "shell")
            s.key("Escape")
            s.key(BOOKMARKS)
            add(s, "bookmark")
            s.type("cancel.invalid")
            s.key("Tab")
            s.type("/cancel")
            s.key("Escape")
            self.assertFalse(row(s, "bookmark"))
            add(s, "bookmark")
            s.type("elm.invalid")
            s.key("Tab")
            s.type("/srv/fern")
            s.key("Tab")
            for _ in range(3):  # Shell -> Claude Code -> OpenCode -> Codex
                s.key("Down")
            s.key("shift+Tab")
            s.key("Return")
            wait_for(lambda: row(s, "bookmark"), what="saved SSH bookmark")
            s.key("Escape")
            s.relaunch()
            self.assertEqual(s.launches(), [], "saving or restoring connected to a host")
            self.assertEqual(saved(s)["version"], 9)
            self.assertCountEqual([(r["kind"], r["destination"], r["folder"], r["program"])
                                   for r in saved(s)["ssh_folders"]],
                                  [("project", "oak.invalid", "/srv/grove", "shell"),
                                   ("bookmark", "elm.invalid", "/srv/fern", "codex")])

            s.key(PROJECTS)
            s.type_line("oak.invalid")
            self.assertIn("/srv/grove", s.launch(1, "oak.invalid"))
            s.key(BOOKMARKS)
            s.click(*PIN)
            wait_for(lambda: row(s, "bookmark").get("pinned"), what="bookmark pin")
            bookmark_menu(s, 0)
            s.key("ctrl+a")
            s.type_line("Garden")
            wait_for(lambda: row(s, "bookmark").get("name") == "Garden", what="bookmark name")
            s.click(*BELOW)
            s.type_line("/srv/fern")
            self.assertIn("/srv/fern", s.launch(2, "elm.invalid"))
            s.key(BOOKMARKS)
            bookmark_menu(s, 3)
            wait_for(lambda: not row(s, "bookmark"), what="bookmark removal")
            s.key("Escape")
            s.relaunch()
            self.assertEqual(len(s.launches()), 2, "restoring panes started a client")
            layout = saved(s)["layout"]
            self.assertEqual(layout["nodes"][0]["split"], "horizontal")
            leaves = [node["ssh"] for node in layout["nodes"] if "ssh" in node]
            self.assertEqual([p["destination"] for p in leaves], ["oak.invalid", "elm.invalid"])
            self.assertEqual(leaves[1]["program"], "codex")
            self.assertEqual(len({p["session"] for p in leaves}), 2)
            s.start()
            self.assertIn("/srv/fern", s.launch(3, "elm.invalid"))
            self.assertFalse(s.prompts(), "an SSH pane started a local shell")

    def test_ssh_start_retry_new_and_split(self):
        with SshSession(["codex"]) as s:
            s.fail.touch()
            s.click(860, 500)  # Start console on the single restored pane
            command = s.launch(1, "acorn.invalid")
            time.sleep(0.8)  # let the failed client exit and its PTY retire
            s.fail.unlink()
            s.start()
            self.assertEqual(s.launch(2, "acorn.invalid"), command)
            replay(self, s, command, [["codex", "resume", "--last"]])

            for index, chord in enumerate(("ctrl+shift+n", "ctrl+shift+h"), 3):
                s.key(chord)  # New console, then Split below
                replay(self, s, s.launch(index, "acorn.invalid"), [["codex"]])
            self.assertFalse(s.prompts(), "an SSH pane started a local shell")
            s.open_console()  # New terminal must still produce a local prompt
            s.relaunch()
            self.assertEqual(len(s.launches()), 4)
            nodes = saved(s)["layout"]["nodes"]
            self.assertEqual(sum(node.get("terminal", False) for node in nodes), 1)
            ids = [node["ssh"]["session"] for node in nodes if "ssh" in node]
            self.assertIn(session_id(1), ids)
            self.assertEqual(len(ids), 3)
            self.assertEqual(len(set(ids)), 3)

    def test_ssh_resume_and_retry(self):
        # One pane per workspace, including two pairs with distinct session IDs.
        programs = ["shell", *HARNESSES, "tmux", "tmux", "screen", "screen"]
        with SshSession(programs) as s:
            self.assertFalse(s.launches())
            s.fail.touch()
            s.start()
            command = s.launch(1, "acorn.invalid")
            time.sleep(0.8)  # let the exited PTY retire
            double_click(s, FIRST_ROW_OF_ONE)
            s.key("ctrl+shift+c")
            self.assertEqual(s.selection(), "KEYREFUSED", "client diagnostic was lost")
            self.assertEqual(len(s.launches()), 1, "failure automatically retried")
            self.assertFalse(s.prompts())
            s.fail.unlink()
            s.start()
            self.assertEqual(s.launch(2, "acorn.invalid"), command)
            replay(self, s, command, [SHELL])
            for i, program in enumerate(programs[1:], 2):
                with self.subTest(program=program, workspace=i):
                    s.start(i)
                    command = s.launch(i + 1, "acorn.invalid")
                    name = session_id(i)
                    if program in HARNESSES:
                        binary = HARNESSES[program]
                        latest = ["resume", "--last"] if program == "codex" else ["--continue"]
                        replay(self, s, command, [[binary, *latest]])
                        replay(self, s, command, [[binary, *latest], SHELL], fail=binary)
                        replay(self, s, command, [SHELL], missing=binary)
                    elif program == "tmux":
                        replay(self, s, command, [tmux(name)])
                        replay(self, s, command, [SHELL], missing="tmux")
                    else:
                        self.screen_cases(s, command, name)
            self.assertFalse(s.prompts())

        with SshSession(["codex", "codex", "shell", "shell"], rows=HARNESSES) as s:
            for i in (1, 2):
                s.start(i)
                replay(self, s, s.launch(i, "acorn.invalid"), [["codex"]])
            # Opening from the list always starts fresh, even when unique.
            for i, (program, binary) in enumerate(HARNESSES.items(), 1):
                s.key(f"ctrl+shift+{i}")
                s.key(PROJECTS)
                s.type_line(f"{program}.invalid")
                replay(self, s, s.launch(i + 2, f"{program}.invalid"), [[binary]])

        with SshSession([*HARNESSES, "tmux", "screen"], resume=False) as s:
            rotated = []
            for i, program in enumerate([*HARNESSES, "tmux", "screen"], 1):
                s.start(i)
                command = s.launch(i, "acorn.invalid")
                if program in HARNESSES:
                    replay(self, s, command, [[HARNESSES[program]]])
                else:
                    # Session names are random. Read only the identity, then
                    # require both the actual invocation and saved leaf to agree.
                    import re
                    name, = set(re.findall(r"cw-[0-9a-f]{32}", command))
                    self.assertNotEqual(name, session_id(i))
                    rotated.append(name)
                    replay(self, s, command, [(tmux if program == "tmux" else create_screen)(name)])
            s.relaunch()
            spaces = saved(s)["layout"]["workspaces"]
            self.assertEqual([w["nodes"][0]["ssh"]["session"] for w in spaces[-2:]], rotated)
            self.assertEqual(len(s.launches()), 6)

    def screen_cases(self, s, command, name):
        attach = ["screen", "-x", "42." + name]
        prefix = f"\t73.{name}extra\t(Detached)\n"
        for state in ("Attached", "Detached"):
            listing = f"There are screens on:\n{prefix}\t42.{name}\t({state})\n2 Sockets in /run/demo."
            replay(self, s, command, [LS, attach], listing=listing)
        replay(self, s, command, [LS, attach, SHELL], listing=listing, fail="screen")
        replay(self, s, command, [LS, create_screen(name)],
               listing=f"There is a screen on:\n{prefix}1 Socket in /run/demo.")
        with self.subTest(screen="space in a different session's name"):
            replay(self, s, command, [LS, create_screen(name)],
                   listing=f"There is a screen on:\r\n\t42.{name} more\t(Detached)\n1 Socket in /run/demo.\r")
        replay(self, s, command, [LS, create_screen(name)],
               listing="No Sockets found in /run/demo.", status=1)
        with self.subTest(screen="no sockets contradicted by a session"):
            replay(self, s, command, [LS, SHELL],
                   listing=f"No Sockets found in /run/demo.\n\t42.{name}\t(Detached)", status=1)
        replay(self, s, command, [LS, SHELL], listing=listing + f"\n\t51.{name}\t(Detached)")
        replay(self, s, command, [LS, SHELL], listing="Cannot open socket directory", status=2)
        replay(self, s, command, [SHELL], missing="screen")
