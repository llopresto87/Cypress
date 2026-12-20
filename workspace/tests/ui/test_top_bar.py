"""The top bar at half height (SPEC-0002 §4.6's top-bar contracts; design leaf
`docs/graph/design/workspace-top-bar-half-height.md`), black box on the
shared driver (§6.11).

Most cases are a differential between two launches on one display: the
fresh profile (Full, 58 logical px) and the same profile with
`appearance.top_bar_height: "half"` saved (Half, 29). What the bar leaves
below it is the same at both heights, 29 logical px (58 device px at 2x)
higher at Half; a console gains the rows that fit in the freed height; and
a click on a control at the leaf's Half centre (y 14) does what the click at
its Full centre (y 29) does, judged where the leaf anchors its effect. One
case stays in one launch: the Settings row switches the height at once, and
a running console receives one resize for each switch.
"""
from __future__ import annotations

import json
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
# menu), by their x at the Full layout of the opened 1438 px window, how each
# is undone before the next (a panel or menu by Escape, a toggle by a second
# click), and where its effect is judged (`effect`). The chip is clicked
# after New workspace, so it is the shown chip of two and opens its name
# editor.
CONTROLS = (("Projects", 349, "escape", "under"), ("Bookmarks", 487, "escape", "under"),
            ("Search", 819, "escape", "under"), ("More", 1208, "escape", "menu"),
            ("Settings", 1288, "escape", "under"), ("Theme", 1328, "again", "under"),
            ("Sidebar", 1368, "again", "under"), ("Document inspector", 1408, "again", "under"),
            ("New workspace", 675, "none", "under"), ("Workspace chip", 607, "none", "chips"))
MENU_TOP = {FULL_HEIGHT: 52, HALF_HEIGHT: 28}   # a bar menu's top (the leaf's Decisions 7)
UNDER = 300     # rows under the bar: above an empty workspace's vertically centred card
# Settings › Interface › Top bar height, the opened window: the Full segment
# while Half is in effect, and the Half segment while Full is.
TO_FULL, TO_HALF = (1309, 696), (1373, 725)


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


def until(read, done, timeout: float = 5.0):
    """`read()` once `done` holds of it, or its last value after `timeout`
    seconds, for the assertion to report."""
    deadline = time.monotonic() + timeout
    while not done(value := read()) and time.monotonic() < deadline:
        time.sleep(0.1)
    return value


def effect(session: Session, judged: str, height: int, centre: int) -> bytes:
    """Where a control's click shows, anchored where the leaf anchors it, so
    the Full and Half frames are equal when the click did the same thing.
    `under`: the work area's top UNDER rows, from the first row under the
    bar, which ends above anything centred in the work area (an empty workspace's card sits 14 or
    15 rows higher at Half, not 29). `menu`: the inside of the More menu,
    from its top, which the leaf puts at y 52 at Full and 28 at Half.
    `chips`: the band of the workspace chips around the bar's centre row,
    where the name editor opens inside the chip."""
    if judged == "menu":
        return settled(session, (1130, MENU_TOP[height] + 2, 296, 248))
    if judged == "chips":
        return settled(session, (545, centre - 5, 315, 11))
    return settled(session, (0, height, 1400, UNDER))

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

    def test_switching_the_top_bar_height_resizes_a_console_once_at_once(self):
        # TOP_BAR_HALF_HEIGHT_GIVES_THE_WORK_AREA_ITS_ROWS (applied at once, AC-57
        # "one resize"): a console started at Half records `stty size` on each
        # SIGWINCH; Settings' Top bar height row switched to Full sends it one
        # resize, one or two rows fewer (29 px over a 17 px cell), the same
        # columns, and the saved profile drops the key; switched back to Half,
        # one more resize to the starting size, and the key is written again.
        with Session() as session:
            launch(session, HALF)
            session.open_console()
            session.type_line("trap 'stty size >> ~/W' WINCH; stty size > ~/S")
            rows, cols = map(int, wait_for(lambda: session.marker("S"), what="the console's size").split())
            session.key("ctrl+shift+s")
            time.sleep(0.8)
            saved = session.dirs["config"] / "workspace.json"
            resizes = lambda: [tuple(map(int, line.split())) for line in (session.marker("W") or "").splitlines()]
            saved_height = lambda: (json.loads(saved.read_text()).get("appearance") or {}).get("top_bar_height")
            for choice, at, count, key in (("Full", TO_FULL, 1, None), ("Half", TO_HALF, 2, "half")):
                session.click(*at)
                sizes = until(resizes, lambda got: len(got) >= count)
                time.sleep(1.0)
                sizes = resizes()
                self.assertEqual(len(sizes), count, f"switching to {choice} sent {len(sizes)} resizes in all, not {count}")
                self.assertEqual(sizes[-1][1], cols, f"switching to {choice} changed the console's columns")
                if choice == "Full":
                    self.assertIn(rows - sizes[-1][0], (1, 2), f"{rows} rows at Half, {sizes[-1][0]} at once at Full")
                else:
                    self.assertEqual(sizes[-1][0], rows, f"back at Half the console has {sizes[-1][0]} rows, not {rows}")
                self.assertEqual(until(saved_height, lambda got: got == key), key,
                                 f"the saved profile's top_bar_height after switching to {choice}")

    def test_each_top_bar_control_does_at_half_what_it_does_at_full(self):
        # TOP_BAR_CONTROLS_ACT_THE_SAME_AT_HALF_HEIGHT (d), 1x, the opened
        # window: with a console open, each control clicked at its Full centre
        # (y 29) and at its Half centre (y 14, the leaf), then its effect where
        # the leaf anchors it (`effect`); the Half frame equals the Full one.
        # Nothing moves to the overflow menu at Half (the leaf), so its half is
        # this same list. At 2x the opened window folds the bar (its logical
        # width is half), so the x of each control is not the 1x one: that
        # case is increment 74's screenshots until the RED reads the folded
        # layout.
        with Session() as session:
            results = []
            for saved, height, centre in (({}, FULL_HEIGHT, 29), (HALF, HALF_HEIGHT, 14)):
                launch(session, saved)
                session.open_console()
                shown = {}
                for name, x, undo, judged in CONTROLS:
                    session.click(x, centre)
                    time.sleep(0.8)
                    shown[name] = effect(session, judged, height, centre)
                    if undo == "escape":
                        session.key("Escape")
                        session.key("Escape")
                    elif undo == "again":
                        session.click(x, centre)
                    time.sleep(0.5)
                results.append(shown)
            differ = [name for name, *_ in CONTROLS if results[1][name] != results[0][name]]
            self.assertEqual(differ, [], f"these controls did something else at Half: {differ}")

if __name__ == "__main__":
    unittest.main()
