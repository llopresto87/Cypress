"""The top bar at half height (SPEC-0002 §4.6's top-bar contracts; design leaf
`docs/graph/design/workspace-top-bar-half-height.md`), black box on the
shared driver (§6.11).

Every case is a differential between two launches on one display: the
fresh profile (Full, 58 logical px) and the same profile with
`appearance.top_bar_height: "half"` saved (Half, 29). What the bar leaves
below it is the same at both heights, 29 logical px (58 device px at 2x)
higher at Half; a console gains the rows that fit in the freed height; and
a click on a control at the leaf's Half centre (y 14) does what the click at
its Full centre (y 29) does.
"""
from __future__ import annotations

import subprocess
import time
import unittest

import fixtures
from driver import Session, wait_for
from test_keyboard import settled

HALF = {"appearance": {"top_bar_height": "half"}}
FULL_HEIGHT, HALF_HEIGHT = 58, 29       # logical px (top_bar.rs:21; the leaf)
TWO_X = "Xft.dpi: 192\n"
BELOW = 40                              # logical rows compared below the bar's border row
# The controls the leaf keeps in the bar (it moves none to the overflow
# menu), by their x at the Full layout of the opened 1438 px window, and how
# each is undone before the next: a panel or menu by Escape, a toggle by a
# second click.
CONTROLS = (("Projects", 349, "escape"), ("Bookmarks", 487, "escape"), ("Search", 819, "escape"),
            ("More", 1208, "escape"), ("Settings", 1288, "escape"), ("Theme", 1328, "again"),
            ("Sidebar", 1368, "again"), ("Document inspector", 1408, "again"),
            ("New workspace", 675, "none"), ("Workspace chip", 607, "none"))


def launch(session: Session, saved: dict) -> None:
    """Close the app (Alt+F4), save `saved` as the whole profile, start it."""
    if session.app.poll() is None:
        session.key("alt+F4")
        wait_for(lambda: session.app.poll() is not None, timeout=10, what="the app to exit")
    fixtures.workspace_json(session.dirs["config"], **saved)
    session._start_app()


def two_x(session: Session) -> None:
    subprocess.run(["xrdb", "-merge"], input=TWO_X.encode(), env=session.env, check=True, timeout=10)


def below_the_bar(session: Session, height: int, scale: int) -> bytes:
    """The bar's border row and the rows under it, the whole window wide."""
    width = session.origin()[2]
    return settled(session, (0, (height - 1) * scale, width, BELOW * scale))


class TopBar(unittest.TestCase):

    longMessage = False     # a frame is megabytes: a failure prints its message only

    def test_half_top_bar_lifts_everything_below_it_by_29_px(self):
        # TOP_BAR_HALF_HEIGHT_GIVES_THE_WORK_AREA_ITS_ROWS (a, c) and
        # TOP_BAR_HEIGHT_CHOICE_IS_KEPT_ACROSS_A_RESTART (the bar opens at the
        # saved height): the Full frame from the bar's border row down equals
        # the Half frame 29 rows (58 at 2x) higher, at the opened window and at
        # the 730x400 minimum (1x; at 2x the minimum is wider than the screen).
        for scale, sizes in ((1, (None, (730, 400))), (2, (None,))):
            with Session() as session:
                if scale == 2:
                    two_x(session)
                for size in sizes:
                    with self.subTest(scale=f"{scale}x", window=size or "as opened"):
                        frames = []
                        for saved, height in (({}, FULL_HEIGHT), (HALF, HALF_HEIGHT)):
                            launch(session, saved)
                            if size:
                                session.xdotool("windowsize", session.window, *size, settle=1.0)
                            frames.append(below_the_bar(session, height, scale))
                        self.assertEqual(frames[1], frames[0],
                                         f"at Half, {scale}x, the bar's border and what lies under it "
                                         f"are not {HALF_HEIGHT * scale} px higher than at Full")

    def test_half_top_bar_gives_a_console_the_rows_of_the_freed_height(self):
        # TOP_BAR_HALF_HEIGHT_GIVES_THE_WORK_AREA_ITS_ROWS (b): one console at
        # each height reports its size; at Half it has the rows 29 more px give
        # (a 17 px cell at 1x, 34 at 2x: one or two more), the same columns.
        for scale in (1, 2):
            with self.subTest(scale=f"{scale}x"), Session() as session:
                if scale == 2:
                    two_x(session)
                sizes = []
                for saved in ({}, HALF):
                    launch(session, saved)
                    session.open_console()
                    session.type_line(f"stty size > ~/S{len(sizes)}")
                    sizes.append(tuple(map(int, wait_for(lambda: session.marker(f"S{len(sizes)}"),
                                                         what="the console's size").split())))
                (full_rows, full_cols), (half_rows, half_cols) = sizes
                self.assertEqual(half_cols, full_cols, "the console's columns changed with the bar")
                self.assertIn(half_rows - full_rows, (1, 2),
                              f"{scale}x: {full_rows} rows at Full, {half_rows} at Half")

    def test_each_top_bar_control_does_at_half_what_it_does_at_full(self):
        # TOP_BAR_CONTROLS_ACT_THE_SAME_AT_HALF_HEIGHT (d), 1x, the opened
        # window: with a console open, each control clicked at its Full centre
        # (y 29) and at its Half centre (y 14, the leaf), then the frame under
        # the bar; the Half frame equals the Full one, 29 rows higher. Nothing
        # moves to the overflow menu at Half (the leaf), so its half is this
        # same list. At 2x the opened window folds the bar (its logical width
        # is half), so the x of each control is not the 1x one: that case is
        # increment 74's screenshots until the RED reads the folded layout.
        with Session() as session:
            results = []
            for saved, height, centre in (({}, FULL_HEIGHT, 29), (HALF, HALF_HEIGHT, 14)):
                launch(session, saved)
                session.open_console()
                shown = {}
                for name, x, undo in CONTROLS:
                    session.click(x, centre)
                    time.sleep(0.8)
                    shown[name] = settled(session, (0, height, 1400, 500))
                    if undo == "escape":
                        session.key("Escape")
                        session.key("Escape")
                    elif undo == "again":
                        session.click(x, centre)
                    time.sleep(0.5)
                results.append(shown)
            differ = [name for name, _, _ in CONTROLS if results[1][name] != results[0][name]]
            self.assertEqual(differ, [], f"these controls did something else at Half: {differ}")


if __name__ == "__main__":
    unittest.main()
