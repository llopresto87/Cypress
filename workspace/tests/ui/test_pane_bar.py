"""The terminal bar height (SPEC-0002 §4.6's pane-bar contracts), black box on
the shared driver (§6.11): Settings' "Terminal bar height" row switches the
header bar of every terminal pane at once.
"""
from __future__ import annotations

import json
import time
import unittest

import fixtures
from driver import Session, wait_for

HALF = {"appearance": {"pane_bar_height": "half"}}
# Settings › Interface › Terminal bar height, the opened window: the segments.
TO_FULL, TO_HALF = (1309, 725), (1373, 725)


def until(read, done, timeout: float = 5.0):
    """`read()` once `done` holds of it, or its last value after `timeout`
    seconds, for the assertion to report."""
    deadline = time.monotonic() + timeout
    while not done(value := read()) and time.monotonic() < deadline:
        time.sleep(0.1)
    return value


class PaneBar(unittest.TestCase):

    def test_switching_the_terminal_bar_height_resizes_every_console_once_at_once(self):
        # PANE_BAR_HALF_HEIGHT_GIVES_EVERY_CONSOLE_ITS_ROWS and
        # PANE_BAR_HEIGHT_CHOICE_IS_KEPT_ACROSS_A_RESTART: two consoles started
        # at Half record `stty size` on each SIGWINCH; the row switched to Full
        # sends each one resize, one or two rows fewer (21 px over a 17 px
        # cell), the same columns, and the saved profile drops the key; back at
        # Half, one more resize to the starting size, and the key is written.
        with Session() as session:
            session.key("alt+F4")
            wait_for(lambda: session.app.poll() is not None, timeout=10, what="the app to exit")
            fixtures.workspace_json(session.dirs["config"], **HALF)
            session._start_app()
            for name in "AB":
                session.open_console()
                session.type_line(f"trap 'stty size >> ~/{name}' WINCH; stty size > ~/{name}")
                wait_for(lambda: session.marker(name), what="the console's size")
            time.sleep(1.0)
            session.key("ctrl+shift+s")
            time.sleep(0.8)
            saved = session.dirs["config"] / "workspace.json"
            sizes = lambda: [[tuple(map(int, line.split())) for line in session.marker(name).splitlines()]
                             for name in "AB"]
            saved_height = lambda: (json.loads(saved.read_text()).get("appearance") or {}).get("pane_bar_height")
            before = sizes()
            for choice, at, count, key in (("Full", TO_FULL, 1, None), ("Half", TO_HALF, 2, "half")):
                session.click(*at)
                until(sizes, lambda got: all(len(g) >= len(b) + count for g, b in zip(got, before)))
                time.sleep(1.0)
                for name, got, start in zip("AB", sizes(), before):
                    self.assertEqual(len(got) - len(start), count, f"{choice}: console {name}'s resizes in all")
                    (rows, cols), (was_rows, was_cols) = got[-1], start[-1]
                    self.assertEqual(cols, was_cols, f"{choice}: console {name}'s columns changed")
                    self.assertIn(was_rows - rows, (1, 2) if choice == "Full" else (0,),
                                  f"{choice}: console {name} has {rows} rows, {was_rows} at the start")
                self.assertEqual(until(saved_height, lambda got: got == key), key,
                                 f"the saved profile's pane_bar_height after switching to {choice}")


if __name__ == "__main__":
    unittest.main()
