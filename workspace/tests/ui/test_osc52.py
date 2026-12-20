"""A program's OSC 52 copy (SPEC-0002 §4.5, §6.6; trust path), black box on
the shared driver (§6.11).

The program is the byte-logging probe, armed through its emitter (`--emit`,
probe.py): the scenario writes the OSC 52 bytes the probe then prints, on a
delay, as a pair or as a flood, and the probe logs each write's monotonic
time. CLIPBOARD starts owned by an `xsel` holding BEFORE on the private
display; `xsel -b` is the oracle. A pane's notice is drawn in its header
(PANE_NOTICE regions, read from screenshots of the release build): a notice is
asserted as a differential of that region, and its wording only by comparing
regions with each other (the words themselves are the Declared values review).
The notice text is right-aligned and elided in a narrow header, so wording
comparisons run with one console filling the 1440x900 window. All text is
synthetic; the hostile block of §5 AC-15 only ever touches a marker inside the
scenario's own HOME.

A step whose timing the scenario does not meet raises ScenarioError: an error
of the scenario, never a pass or a fail.
"""
from __future__ import annotations

import base64
import json
import os
import time
import unittest

from driver import POINTS, Session, wait_for
from test_keyboard import menu_item, own_selection, project_console, open_reference, settled, \
    FIRST_ROW_OF_ONE, ONE
from test_relocate import relocate_session, relocate_to

PANE_NOTICE = (560, 80, 700, 22)        # one console in the 1440x900 window: its header's notice
LEFT_NOTICE = (380, 80, 300, 22)        # two consoles: the left header's notice
RIGHT_NOTICE = (960, 80, 300, 22)       # two consoles: the right header's notice
NARROW_NOTICE = (170, 80, 550, 22)      # one console in the 990x700 window
NARROW_LEFT_NOTICE = (160, 80, 100, 22)     # two consoles in the 990x700 window
NARROW_RIGHT_NOTICE = (620, 80, 100, 22)
GRID_OF_ONE = (298, 160, 700, 300)      # one console's grid, below the probe's command line
NARROW = (990, 700)                     # the document inspector covers the work area below 1000 px
NEW_WORKSPACE = (675, 29)               # the top bar's "+" with one workspace: makes and shows workspace 2
READER_WORD = (1189, 471)               # the open document's "VALVE_OPENS_AT_DAWN" (one console beside it)
COPY_PATH = (1381, 96)                  # the document inspector's copy-path button
OPEN_DOCUMENT = "docs/graph/specs/SPEC-0001-orchard-irrigation.md"     # the path it copies
BESIDE_THE_READER = (630, 500)          # the console's grid beside the open document
QUERY = (99, 341)                       # the Search project query
CWD = (1015, 173)                       # the Launch console card's working-directory Output, open over
                                        # one console (measured on the release build of 1834316)
LIMIT = 49_149                          # decoded bytes the OSC limit admits (Declared values)
DUE = 0.25                              # the program-copy bound (Declared values)
RECEIVED = 0.03                         # a probe write to its offer at the drain, with margin: measured
                                        # 2 to 6 ms from a write to `xsel -b` reading it (15 copies, release
                                        # build of 2652b31, idle private display)


class ScenarioError(RuntimeError):
    """The scenario did not set up what it asserts about."""


def osc52(text: str | bytes, selector: str = "c", end: bytes = b"\x07") -> bytes:
    data = text.encode() if isinstance(text, str) else text
    return b"\x1b]52;" + selector.encode() + b";" + base64.b64encode(data) + end


def start_emitter(session: Session, name: str) -> str:
    """Turn the console holding the keyboard into an armed-on-demand probe."""
    armed = str(session.home / f"{name}.emit")
    session.start_probe(name, "--emit", armed)
    return armed


def arm(armed: str, *steps: tuple[float, bytes], on: str = "now") -> None:
    """Make the probe write each step's bytes at its offset (seconds)."""
    plan = {"on": on, "steps": [[delay, base64.b64encode(data).decode()] for delay, data in steps]}
    with open(armed + ".tmp", "w") as out:
        json.dump(plan, out)
    os.replace(armed + ".tmp", armed)


def written(armed: str, count: int, timeout: float = 5.0) -> list[float]:
    """The monotonic times of the probe's first `count` writes, once made."""
    def times():
        try:
            lines = open(armed + ".times").read().split("\n")
        except OSError:
            return None
        found = [float(line.split()[0]) for line in lines if line]
        return found if len(found) >= count else None
    return wait_for(times, timeout=timeout, interval=0.005, what="the probe's writes")


def reset_times(armed: str) -> None:
    try:
        os.unlink(armed + ".times")
    except FileNotFoundError:
        pass


def lands(session: Session, text: str, timeout: float = 3.0) -> bool:
    try:
        wait_for(lambda: session.selection() == text, timeout=timeout, interval=0.02,
                 what="the clipboard")
        return True
    except AssertionError:
        return False


def never_reads(session: Session, text: str, seconds: float = 0.6) -> str:
    """Poll `xsel -b` for `seconds`; returns its last read, failing on `text`."""
    deadline = time.monotonic() + seconds
    last = session.selection()
    while time.monotonic() < deadline:
        last = session.selection()
        if last == text:
            raise AssertionError(f"the deferred program copy {text!r} reached the clipboard")
        time.sleep(0.02)
    return last


def deferred_pair(armed: str, n: int, delay: float = 0.3) -> tuple[float, float]:
    """The probe writes A<n> after `delay` s and B<n> 50 ms later, which the
    250 ms bound defers; returns the two writes' monotonic times."""
    reset_times(armed)
    arm(armed, (delay, osc52(f"A{n}")), (delay + 0.05, osc52(f"B{n}")))
    a, b = written(armed, 2, timeout=delay + 4)[:2]
    return a, b


def after_received(a: float, b: float, act, what: str) -> None:
    """R64.1's order: `act` starts once B is received and deferred (its write
    plus RECEIVED) and has ended before B can fall due (A's write + 250 ms;
    the window opens at A's offer, later still). A menu path's `act` is the
    press that opens its popup: no copy is decided while a popup is open."""
    time.sleep(max(0.0, b + RECEIVED - time.monotonic()))
    started = time.monotonic()
    act()
    ended = time.monotonic()
    if started < b + RECEIVED or ended > a + DUE:
        raise ScenarioError(f"{what} ran {(started - b) * 1000:.0f} to {(ended - b) * 1000:.0f} ms after B's "
                            f"write, outside {RECEIVED * 1000:.0f} to {(a + DUE - b) * 1000:.0f} ms")


def quick(session: Session, *args) -> None:
    session.xdotool(*args, settle=0)


def two_probes(session: Session) -> tuple[str, str]:
    """Two consoles side by side, each an emitter; the right one selected."""
    session.open_console()
    left = start_emitter(session, "left")
    session.open_console()
    right = start_emitter(session, "right")
    return left, right


def decoy(session: Session) -> str:
    """An `xmessage` window over the status bar, started by the driver (its PID
    recorded); returns its X id. The app's window is active again after."""
    title = f"decoy-{time.monotonic_ns()}"
    session.processes.start(["xmessage", "-geometry", "+1300+862", "-title", title, title],
                            session.env, session.dirs["logs"] / "xmessage.log")
    found = wait_for(lambda: session._x(["xdotool", "search", "--onlyvisible", "--name", title],
                                        check=False).stdout.split(), what="the decoy window")
    window = found[-1].decode()
    session.xdotool("windowactivate", "--sync", session.window, settle=0.5)
    return window


def narrow(session: Session) -> None:
    session.xdotool("windowsize", session.window, *NARROW, settle=1.0)


def toggle_inspector(session: Session, settle: float = 0.8) -> None:
    """The document inspector's top-bar button, read from the window's width."""
    width = session.origin()[2]
    x, y = session.at(width - 29, 29)
    session.xdotool("mousemove", x, y, "click", 1, settle=settle)


class ProgramCopy(unittest.TestCase):

    longMessage = False     # a frame is megabytes: a failure prints its message only

    def test_program_copy_reaches_the_clipboard_with_a_notice(self):
        # PROGRAM_COPY_REACHES_THE_CLIPBOARD, PROGRAM_COPY_SHOWS_A_PANE_NOTICE:
        # the selected probe's copy reaches CLIPBOARD and changes its header,
        # never its grid; a second copy's notice is the first's (no text in
        # it); a copy answering a paste keeps its notice over the paste.
        with Session() as session:
            session.open_console()
            armed = start_emitter(session, "copier")
            own_selection(session, "BEFORE")
            quiet, grid = settled(session, PANE_NOTICE), settled(session, GRID_OF_ONE)
            arm(armed, (0, osc52("OSC52_X")))
            self.assertTrue(lands(session, "OSC52_X"), "the program copy never reached the clipboard")
            notice = settled(session, PANE_NOTICE)
            self.assertNotEqual(notice, quiet, "the program copy showed no notice in the header")
            self.assertEqual(settled(session, GRID_OF_ONE), grid, "the program copy drew in the grid")

            arm(armed, (0, osc52("A LONGER SECOND COPY")))
            self.assertTrue(lands(session, "A LONGER SECOND COPY"), "a second program copy never landed")
            self.assertEqual(settled(session, PANE_NOTICE), notice,
                             "the notice of a second copy differs: it holds copied text")

            arm(armed, (0, osc52("COPIED IN ANSWER")), on="input")
            own_selection(session, "one pasted line")
            session.key("shift+Insert")
            self.assertTrue(lands(session, "COPIED IN ANSWER"), "the copy answering a paste never landed")
            self.assertEqual(settled(session, PANE_NOTICE), notice,
                             "the paste in the copy's turn replaced the program-copy notice")

            # §5 AC-15, the owner's accepted risk as documented behaviour: a
            # shell console prints a hostile block; it passes every remaining
            # control, so the clipboard holds both lines, and nothing runs
            # until a user pastes them.
            session.open_console()
            hostile = "echo ok\ntouch ~/AC15_RAN\n"
            block = base64.b64encode(hostile.encode()).decode()
            session.type_line(f"printf '\\033]52;c;{block}\\a'")
            self.assertTrue(lands(session, hostile), "the AC-15 block's copy never landed")
            time.sleep(1.0)
            self.assertIsNone(session.marker("AC15_RAN"), "a copied line ran without a paste")

    def test_refused_program_copies_leave_the_clipboard_and_name_their_reason(self):
        # PROGRAM_COPY_FROM_A_PANE_NOT_IN_USE_IS_REFUSED,
        # PROGRAM_COPY_WITH_CONTROL_CHARACTERS_IS_REFUSED,
        # PROGRAM_COPY_REFUSAL_IS_NAMED_ON_ITS_PANE: one path per subtest,
        # each in a fresh session. A refused copy leaves BEFORE (today
        # vacuously: no copy is taken at all) and changes the refusing pane's
        # notice (red today); each subtest ends with its positive control, a
        # copy from the console in use that lands (red today).
        with self.subTest(path="a background pane of the shown workspace"), Session() as session:
            left, right = two_probes(session)
            own_selection(session, "BEFORE")
            quiet_left, quiet_right = settled(session, LEFT_NOTICE), settled(session, RIGHT_NOTICE)
            arm(left, (0, osc52("FROM THE BACKGROUND")))
            written(left, 1)
            time.sleep(0.6)
            self.assertEqual(session.selection(), "BEFORE", "a background pane's copy reached the clipboard")
            self.assertNotEqual(settled(session, LEFT_NOTICE), quiet_left, "the refusing pane named nothing")
            self.assertEqual(settled(session, RIGHT_NOTICE), quiet_right, "the selected pane showed a notice")
            arm(right, (0, osc52("POSITIVE")))
            self.assertTrue(lands(session, "POSITIVE"), "the selected pane's copy did not land")

        with self.subTest(path="a pane of a workspace not shown"), Session() as session:
            session.open_console()
            armed = start_emitter(session, "hidden")
            own_selection(session, "BEFORE")
            quiet = settled(session, PANE_NOTICE)
            session.click(*NEW_WORKSPACE)
            time.sleep(0.6)
            arm(armed, (0, osc52("FROM WORKSPACE 1")))
            written(armed, 1)
            time.sleep(0.6)
            self.assertEqual(session.selection(), "BEFORE", "a copy from a workspace not shown landed")
            session.key("ctrl+shift+1")
            time.sleep(0.6)
            self.assertNotEqual(settled(session, PANE_NOTICE), quiet,
                                "the pane refused while not shown named nothing once shown")
            arm(armed, (0, osc52("POSITIVE")))
            self.assertTrue(lands(session, "POSITIVE"), "the selected pane's copy did not land")

        with self.subTest(path="the selected pane under the document inspector"), Session() as session:
            narrow(session)
            session.open_console()
            armed = start_emitter(session, "covered")
            own_selection(session, "BEFORE")
            quiet = settled(session, NARROW_NOTICE)
            toggle_inspector(session)
            arm(armed, (0, osc52("UNDER THE INSPECTOR")))
            written(armed, 1)
            time.sleep(0.6)
            self.assertEqual(session.selection(), "BEFORE", "a copy from a covered pane landed")
            toggle_inspector(session)
            self.assertEqual(session.selection(), "BEFORE", "the covered pane's copy landed on its reveal")
            self.assertNotEqual(settled(session, NARROW_NOTICE), quiet,
                                "the pane refused while covered named nothing once shown")
            arm(armed, (0, osc52("POSITIVE")))
            self.assertTrue(lands(session, "POSITIVE"), "the selected pane's copy did not land")

        # The not-in-use wording at 990x700, for the reveal below: refused
        # while another X client holds the focus, read once the window is
        # active again (a window activation writes no notice).
        with self.subTest(path="the window inactive, 990x700"), Session() as session:
            narrow(session)
            session.open_console()
            armed = start_emitter(session, "inactive")
            own_selection(session, "BEFORE")
            quiet = settled(session, NARROW_NOTICE)
            thief = decoy(session)
            session.xdotool("windowactivate", "--sync", thief, settle=0.5)
            arm(armed, (0, osc52("WHILE INACTIVE")))
            written(armed, 1)
            time.sleep(0.6)
            self.assertEqual(session.selection(), "BEFORE", "a copy while the window was inactive landed")
            session.xdotool("windowactivate", "--sync", session.window, settle=0.5)
            not_in_use = settled(session, NARROW_NOTICE)
            self.assertNotEqual(not_in_use, quiet, "the pane refused while inactive named nothing")

        # The reveal (§7.5 PROGRAM_COPY_WRITTEN_WHILE_HIDDEN_PASSES_ON_REVEAL,
        # R64.1): the hidden pane's line wakes the loop at once, so its copy
        # 50 ms later is held back by the hidden-output throttle; the reader
        # closes after the copy's write and before the held wake-up (the
        # line's write + 250 ms), so the copy is received in the turn that
        # shows the pane. Only `seen` refuses it: the pane is on screen by the
        # drain. A copy written alone would be received while hidden, and
        # refused by `visible_r()` as well.
        with self.subTest(path="the reveal: held back under the inspector, shown before its wake-up"), \
                Session() as session:
            narrow(session)
            session.open_console()
            armed = start_emitter(session, "reveal")
            own_selection(session, "BEFORE")
            toggle_inspector(session)
            arm(armed, (0.3, b"a line while hidden\r\n"), (0.35, osc52("WRITTEN UNSEEN")))
            line, copy = written(armed, 2)[:2]
            started = time.monotonic()
            toggle_inspector(session, settle=0)
            if started < copy or time.monotonic() > line + DUE:
                raise ScenarioError("the reader did not close between the copy's write and the held wake-up")
            time.sleep(0.8)
            self.assertEqual(session.selection(), "BEFORE", "a copy written unseen landed on its reveal")
            self.assertEqual(settled(session, NARROW_NOTICE), not_in_use,
                             "the revealed pane does not name the not-in-use refusal")

        with self.subTest(path="controls and size from the console in use"), Session() as session:
            session.open_console()
            armed = start_emitter(session, "content")
            own_selection(session, "BEFORE")
            quiet = settled(session, PANE_NOTICE)
            thief = decoy(session)
            session.xdotool("windowactivate", "--sync", thief, settle=0.5)
            arm(armed, (0, osc52("NOT IN USE")))
            written(armed, 1)
            time.sleep(0.6)
            session.xdotool("windowactivate", "--sync", session.window, settle=0.5)
            regions = {"not in use": settled(session, PANE_NOTICE)}
            for name, text in (("controls", "x\x1b[201~y"), ("controls", "A\x00B"),
                               ("controls", "x\u009b201~"), ("controls", "a\x7fb"), ("controls", "a\x0bb"),
                               ("too large", "a" * (LIMIT + 1))):
                reset_times(armed)
                arm(armed, (0, osc52(text)))
                written(armed, 1)
                time.sleep(0.6)
                self.assertEqual(session.selection(), "BEFORE", f"a copy refused for {name} landed")
                region = settled(session, PANE_NOTICE)
                self.assertNotEqual(region, quiet, f"a copy refused for {name} named nothing")
                if name in regions:
                    self.assertEqual(region, regions[name], f"two {name} refusals read differently")
                regions.setdefault(name, region)
            self.assertEqual(len(set(regions.values())), 3,
                             "the not-in-use, controls and too-large refusals do not read differently")
            log = session.home / "content.log"
            before = log.read_bytes()
            session.type_line("ok")
            time.sleep(0.5)
            self.assertEqual(log.read_bytes()[len(before):], b"ok\r",
                             "the session took no keys after the over-limit copy")
            arm(armed, (0, osc52("POSITIVE")))
            self.assertTrue(lands(session, "POSITIVE"), "the console in use's copy did not land")

    def test_a_flood_of_program_copies_keeps_input_open_and_lands_the_newest(self):
        # PROGRAM_COPY_FLOOD_LEAVES_THE_PANE_INPUT_OPEN,
        # PROGRAM_COPY_WRITES_THE_CLIPBOARD_AT_MOST_ONCE_PER_250_MS: C0000,
        # then 50 ms later C0001 to C1000 in one write, inside C0000's window,
        # and no input at all after them: only the window's own timeout can
        # land C1000. The clipboard is read once, after 1.5 s, because each
        # read while the app owns CLIPBOARD is an event that wakes its loop.
        with Session() as session:
            session.open_console()
            armed = start_emitter(session, "flood")
            own_selection(session, "BEFORE")
            flood = b"".join(osc52(f"C{n:04d}") for n in range(1, 1001))
            arm(armed, (0, osc52("C0000")), (0.05, flood))
            written(armed, 2)
            time.sleep(1.5)
            self.assertEqual(session.selection(), "C1000",
                             "the newest copy of the flood never landed without input")
            log = session.home / "flood.log"
            before = log.read_bytes()
            session.type_line("ok")
            time.sleep(0.5)
            self.assertEqual(log.read_bytes()[len(before):], b"ok\r", "the flood closed the pane's input")

    def test_a_later_refusal_never_hides_an_accepted_copy_notice(self):
        # PROGRAM_COPY_NOTICE_IS_REPLACED_ONLY_BY_A_COPY_OR_A_USER_ACTION
        # (A11), at 990x700 so the inspector can cover the work area: P (the
        # right console, selected) copies OSC52_X; each refusal after it, with
        # no user action in P, leaves P's notice and the clipboard as they
        # were. P is selected again by Ctrl+Shift+Right, which is no action in
        # P, before its region is compared (a selected header draws apart).
        with Session() as session:
            narrow(session)
            _q, p = two_probes(session)
            arm(p, (0, osc52("OSC52_X")))
            self.assertTrue(lands(session, "OSC52_X"), "P's first copy never landed")
            accepted = settled(session, NARROW_RIGHT_NOTICE)
            refusals = (
                ("controls", lambda: arm(p, (0, osc52("x\x1b[201~y")))),
                ("too large", lambda: arm(p, (0, osc52("a" * (LIMIT + 1))))),
                ("covered, refused on its reveal", lambda: (
                    toggle_inspector(session), arm(p, (0, osc52("UNDER THE INSPECTOR"))),
                    time.sleep(0.6), toggle_inspector(session))),
                ("another pane selected and typed into", lambda: (
                    session.click(*LEFT_OF_NARROW), session.type("q"),
                    arm(p, (0, osc52("NOT SELECTED"))), time.sleep(0.6),
                    session.key("ctrl+shift+Right"))),
            )
            for name, refuse in refusals:
                with self.subTest(refusal=name):
                    reset_times(p)
                    refuse()
                    written(p, 1)
                    time.sleep(0.6)
                    self.assertEqual(session.selection(), "OSC52_X", f"the {name} copy replaced the clipboard")
                    self.assertEqual(settled(session, NARROW_RIGHT_NOTICE), accepted,
                                     f"the {name} refusal replaced the program-copy notice")

    def test_a_deferred_program_copy_is_refused_when_its_console_left_use(self):
        # DEFERRED_PROGRAM_COPY_IS_DECIDED_AGAIN_WHEN_WRITTEN (A12), in R64.1's
        # order: C (right, selected) writes A<n> and 50 ms later B<n>, which
        # the bound defers; C leaves use only once B<n> is received, and
        # before it falls due (`after_received`, else ScenarioError), so the
        # due write's second decision is the one that refuses it: B<n> never
        # lands. A way out taken before B<n> is received refuses it when it is
        # offered instead, and proves nothing about the due write. The reader
        # way out is the only evidence for the `visible_r()` term on its own:
        # the due write reads `in_use` without `seen`.
        # First F2's notice half (§7.5 PROGRAM_COPY_RECORD_OR_NOTICE_SET_BEFORE_THE_WRITE,
        # with PROGRAM_COPY_SHOWS_A_PANE_NOTICE): D's copy opens the window,
        # C (no notice yet) copies inside it and leaves use before it is due.
        # C's notice is then the not-in-use refusal, never a program-copy
        # notice for a write that never happened, and the clipboard keeps D's
        # text. Panes are selected by Ctrl+Shift+Left/Right, no action in C,
        # and C's header is compared only while C is selected.
        with self.subTest(path="another console's copy opened the window (F2)"), Session() as session:
            c, d = two_probes(session)                  # C left, D right and selected
            session.key("ctrl+shift+Left")
            quiet_c = settled(session, LEFT_NOTICE)
            session.key("ctrl+shift+Right")
            own_selection(session, "BEFORE")
            reset_times(d)
            arm(d, (0, osc52("a\nb\n")))
            opened = written(d, 1)[0]
            self.assertTrue(lands(session, "a\nb\n"), "D's copy never landed")
            quick(session, "key", "--clearmodifiers", "ctrl+shift+Left")    # C selected: no action in C
            arm(c, (0, osc52("harmless\nevil\n")))
            after_received(opened, written(c, 1)[0],                        # C leaves use before it is due
                           lambda: quick(session, "key", "--clearmodifiers", "ctrl+shift+Right"),
                           "C's way out inside D's window")
            self.assertEqual(never_reads(session, "harmless\nevil\n"), "a\nb\n",
                             "the clipboard does not keep D's copy")
            session.key("ctrl+shift+Left")
            time.sleep(0.4)
            refused = settled(session, LEFT_NOTICE)
            reset_times(c)
            arm(c, (0, osc52("C IN USE")))
            self.assertTrue(lands(session, "C IN USE"), "C's own copy did not land")
            self.assertNotEqual(refused, quiet_c, "C named nothing after its deferred copy was refused")
            self.assertNotEqual(refused, settled(session, LEFT_NOTICE),
                                "C showed a program-copy notice for a write that never happened")

        with Session() as session:
            d, c = two_probes(session)                  # D left, C right and selected
            session.click(*NEW_WORKSPACE)               # workspace 2, then back to 1
            time.sleep(0.5)
            session.key("ctrl+shift+1")
            time.sleep(0.5)
            narrow(session)
            thief = decoy(session)
            ways_out = (
                ("a click on D", lambda: quick(session, "mousemove", *session.at(*LEFT_OF_NARROW), "click", 1),
                 lambda: session.click(*RIGHT_OF_NARROW)),
                ("Ctrl+Shift+2 to workspace 2", lambda: quick(session, "key", "--clearmodifiers", "ctrl+shift+2"),
                 lambda: session.key("ctrl+shift+1")),
                ("another X client takes the focus", lambda: quick(session, "windowactivate", thief),
                 lambda: session.xdotool("windowactivate", "--sync", session.window, settle=0.5)),
                ("the document inspector covers the work area", lambda: toggle_inspector(session, settle=0),
                 lambda: toggle_inspector(session)),
                ("C closed by its card", lambda: (quick(session, "key", "--clearmodifiers", "ctrl+shift+w"),
                                                  time.sleep(0.05), quick(session, "key", "Tab", "Return")),
                 lambda: None),
            )
            for n, (name, leave, back) in enumerate(ways_out):
                with self.subTest(way_out=name):
                    a, b = deferred_pair(c, n)
                    try:
                        after_received(a, b, leave, f"taking C out of use by {name}")
                        self.assertEqual(never_reads(session, f"B{n}"), f"A{n}",
                                         f"the clipboard moved off A{n} after {name}")
                    finally:                            # C back in use for the next way out
                        back()
                        time.sleep(0.5)

    def test_a_user_copy_cancels_a_deferred_program_copy(self):
        # USER_COPY_CANCELS_A_DEFERRED_PROGRAM_COPY (A12), one path to the
        # copy epoch per subtest, in R64.1's order: the copy's set-up comes
        # first, then the probe writes A<n> and 50 ms later B<n>, which the
        # bound defers; the user's first act starts only once B<n> is
        # received and has ended before it can fall due (`after_received`,
        # else ScenarioError). A menu path's act is the press that opens its
        # popup, and the choice follows: no copy is decided while a popup is
        # open. After B<n>'s due time the clipboard holds the user's text,
        # never B<n>.
        def attempt(session, armed, n, set_up, copy, expected, choose=lambda: None):
            set_up()
            a, b = deferred_pair(armed, n)
            after_received(a, b, copy, "the user's copy")
            choose()
            last = never_reads(session, f"B{n}")
            self.assertEqual(last, expected, f"the clipboard holds {last!r}, not the user's {expected!r}")

        with Session() as session:
            session.open_console()
            armed = start_emitter(session, "terminal")
            word = (310, 127)                           # "fixture$" on the probe's command line
            select = lambda: (session.xdotool("mousemove", *session.at(*word), "click", "--repeat", "2",
                                              "--delay", "80", "1", settle=0.3))
            with self.subTest(path="Ctrl+Shift+C on the terminal selection"):
                attempt(session, armed, 0, select,
                        lambda: quick(session, "key", "--clearmodifiers", "ctrl+shift+c"), "fixture$")
            with self.subTest(path="the terminal menu's Copy"):
                attempt(session, armed, 1, select,
                        lambda: quick(session, "mousemove", *session.at(*ONE), "click", 3), "fixture$",
                        choose=lambda: menu_item(session, ONE, 0))

        with Session(projects=("orchard-demo",)) as session:
            project_console(session)
            open_reference(session, FIRST_ROW_OF_ONE)
            session.click(*COPY_PATH)
            if not lands(session, OPEN_DOCUMENT):
                raise ScenarioError("the document reader is not open where the scenario reads it")
            session.click(*BESIDE_THE_READER)           # the keyboard back in the console
            armed = start_emitter(session, "reader")
            reader_word = lambda: (session.xdotool("mousemove", *session.at(*READER_WORD), "click",
                                                   "--repeat", "2", "--delay", "80", "1", settle=0.3))
            with self.subTest(path="the document inspector's path copy"):
                attempt(session, armed, 2, lambda: None,
                        lambda: quick(session, "mousemove", *session.at(*COPY_PATH), "click", 1), OPEN_DOCUMENT)
            with self.subTest(path="Ctrl+C in the document reader's body"):
                attempt(session, armed, 3, reader_word,
                        lambda: quick(session, "key", "--clearmodifiers", "ctrl+c"), "VALVE_OPENS_AT_DAWN")
            # Red at 2652b31: `reader.rs`'s `surface.display` handler runs
            # after FLTK's own (super_handle_first), which pops the menu and
            # copies inside the press, so `prepare_display_copy` then reads the
            # choice's event, not the right press, and the epoch stays.
            with self.subTest(path="the document reader body's menu Copy"):
                attempt(session, armed, 4, reader_word,
                        lambda: quick(session, "mousemove", *session.at(*READER_WORD), "click", 3),
                        "VALVE_OPENS_AT_DAWN", choose=lambda: quick(session, "key", "Down", "Return"))
            session.click(*POINTS["search"])
            time.sleep(0.6)

            def query_uu():
                session.click(*QUERY)
                session.key("ctrl+a")
                session.type("uu")
                session.key("ctrl+a")
            with self.subTest(path="Ctrl+X in the Search project query"):
                attempt(session, armed, 5, query_uu,
                        lambda: quick(session, "key", "--clearmodifiers", "ctrl+x"), "uu")
            with self.subTest(path="the Search project query's menu Copy"):
                attempt(session, armed, 6, query_uu,
                        lambda: quick(session, "mousemove", *session.at(*QUERY), "click", 3), "uu",
                        choose=lambda: menu_item(session, QUERY, 1))
            # F-64.2: Ctrl+C reaches the field's handler by the `C` arm of
            # `is_field_copy_key`, which Ctrl+X does not drive.
            with self.subTest(path="Ctrl+C in the Search project query"):
                attempt(session, armed, 7, query_uu,
                        lambda: quick(session, "key", "--clearmodifiers", "ctrl+c"), "uu")

        # F-64.2: the Launch console card's working-directory Output, its keys
        # and its menu. The card opens over the console, which stays selected
        # and on screen, so the console's deferred copy is still in use; the
        # card is reached by Relocate… on a project whose folder went missing.
        with relocate_session() as session:
            session.open_console()
            armed = start_emitter(session, "card")
            moved = session.plants[0].with_name("orchard-moved")
            session.plants[0].rename(moved)
            session.click(*POINTS["projects"])
            time.sleep(1)
            relocate_to(session, moved)
            select_cwd = lambda: (session.click(*CWD), session.key("ctrl+a"))
            with self.subTest(path="Ctrl+C on the Launch console card's working directory"):
                attempt(session, armed, 8, select_cwd,
                        lambda: quick(session, "key", "--clearmodifiers", "ctrl+c"), str(moved))
            with self.subTest(path="the Launch console card's working directory menu Copy"):
                attempt(session, armed, 9, select_cwd,
                        lambda: quick(session, "mousemove", *session.at(*CWD), "click", 3), str(moved),
                        choose=lambda: menu_item(session, CWD, 1))


LEFT_OF_NARROW = (300, 400)     # two consoles in the 990x700 window: the left grid
RIGHT_OF_NARROW = (760, 400)    # and the right one


if __name__ == "__main__":
    unittest.main()
