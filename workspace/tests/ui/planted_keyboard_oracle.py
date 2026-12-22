"""The planted-defect run of the keyboard oracle (SPEC-0002 §10,
KEYBOARD_ORACLE_FAILS_ON_A_LOST_OR_STRAY_KEY).

Not a test of the app: it shows the oracle every keyboard scenario relies on
fails when a key goes elsewhere. Its name is outside unittest's `test*.py`
discovery, so a whole-suite run never executes a planted defect; it runs only
when named:

    workspace/scripts/test-ui-linux.sh <binary> planted_keyboard_oracle

On the trigger-free start state (a running bash console holding the keyboard,
no HB trigger), four cases, each with its own nonce and marker, and each must
fail by the finding that names its plant, not merely fail:
(a) the command's first character typed into the sidebar query after a click
    there, the rest after a click back on the console: FAIL by content (the
    marker is not exactly the nonce) and by the query's region;
(b) the whole command typed into the console and one character also into a
    second console: FAIL by that console's probe log;
(c) nothing planted: PASS, no finding;
(d) the whole command typed into the console and also into a second plain
    console, which shares its HOME: FAIL by the marker another shell wrote.
    Run first, while the second console is still a plain shell.
A checker that passes "the marker exists" (refutation #4) fails (a); one that
skips the field regions fails (a); one that ignores which shell wrote the
marker fails (d).
"""
from __future__ import annotations

import time
import unittest

from driver import POINTS, REGIONS, Session

# Window-relative points of the start state's three panes and the query.
PROJECT_CONSOLE = (560, 378)
SECOND_CONSOLE = (1000, 378)
CONSOLE = (1290, 378)
QUERY = (99, 341)


class PlantedKeyboardOracle(unittest.TestCase):

    def test_the_oracle_fails_a_lost_first_key_and_a_stray_key_and_passes_a_clean_run(self):
        with Session(projects=("orchard-demo",)) as session:
            # Setup, before any oracle: a project console keeps the bars on
            # the plant, its Search project page shows the sidebar query, a
            # plain terminal is the second console, and a second plain
            # terminal, the console under test, takes the keyboard.
            session.open_project_console()
            session.open_console()
            console = session.open_console()
            session.click(*PROJECT_CONSOLE)
            session.click(*POINTS["search"])
            time.sleep(0.5)
            session.click(*CONSOLE)

            def oracle(marker, others=()):
                return session.keyboard_oracle(
                    marker, console=console, others=others,
                    fields={"sidebar query": REGIONS["sidebar query"]})

            findings = {}

            # (d) the whole command also run by the second, plain console
            twice = oracle("KD")
            session.type_line(twice.command)
            session.click(*SECOND_CONSOLE)
            session.type_line(twice.command)
            session.click(*CONSOLE)
            findings["d"] = twice.findings()

            # The second console becomes the probed one for (a) to (c).
            session.click(*SECOND_CONSOLE)
            second = session.start_probe("second")
            session.click(*CONSOLE)

            # (a) the first key lost to the sidebar query
            lost = oracle("KA", (second,))
            session.click(*QUERY)
            session.type(lost.command[0])
            session.click(*CONSOLE)
            session.type_line(lost.command[1:])
            findings["a"] = lost.findings()
            session.click(*QUERY)             # restore the query for the next cases
            session.key("BackSpace")
            session.click(*CONSOLE)

            # (b) one key also typed into the second console
            stray = oracle("KB", (second,))
            session.type_line(stray.command)
            session.click(*SECOND_CONSOLE)
            session.type(stray.command[0])
            session.click(*CONSOLE)
            findings["b"] = stray.findings()

            # (c) nothing planted
            clean = oracle("KC", (second,))
            session.type_line(clean.command)
            findings["c"] = clean.findings()

            def has(case, *parts):
                return any(all(part in found for part in parts) for found in findings[case])
            verdicts = {
                "a": has("a", "marker ~/KA.", "not exactly") and has("a", "the sidebar query region changed"),
                "b": has("b", "console second also received"),
                "c": findings["c"] == [],
                "d": has("d", "marker ~/KD also written by"),
            }
            for case in "abcd":
                print(f"planted case ({case}): {'FAIL' if findings[case] else 'PASS'}, "
                      f"{'as planted' if verdicts[case] else 'NOT as planted'}"
                      + (f" — {'; '.join(findings[case])}" if findings[case] else ""))
            self.assertTrue(all(verdicts.values()), findings)
