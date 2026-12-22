#!/usr/bin/env python3
"""The bounded click crawl of SPEC-0002 §4.7 (increment 37), on the shared Xvfb
driver of §6.11.

    workspace/tests/ui/crawl.py --binary /abs/cypress-workspace --shard G04
        [--part K/N] [--size 1440x900|730x400] [--max-clicks N]
        [--max-seconds S] [--seed N] [--plant all|exclusion|two-panels|...]
        [--tree-walk]

A shard whose whole run passes the budget runs as slices (`SLICES`, SPEC-0002
§5 Cost), each count the smallest that brings the shard's slowest measured
part within 3060 s (85% of the 3600 s budget, the margin for a host running
every slice at once); the command line refuses one of them without a
`--part K/N` naming that many slices. Every part of a shard takes the same
`--seed`: a part is every Nth point of the seed's permutation, so parts of
different seeds overlap and leave points unclicked. The command line refuses a
part of several without `--seed`, in every mode; a whole shard draws its own.

Run from `Cypress/` with DISPLAY and WAYLAND_DISPLAY unset. The command line
writes a request into a new run directory under `workspace/.build/crawl/`
(untracked) and runs it as the scenario `crawl.run_<id>` through
`workspace/scripts/test-ui-linux.sh`, so the crawl gets the driver's whole
isolation (refused desktop variables, `env -i`, the 0700 scratch, teardown by
recorded PID, the reaper) and adds none of its own. The run directory keeps
the report (`report.json`, `report.txt`) and the screenshot of every finding
after the scratch is gone. A hard wall-clock budget holds twice: the crawl
stops planning clicks at `--max-seconds`, and the command line sends SIGTERM to
the script's recorded PID if the whole run outlives that budget by the setup
margin, which the script's own trap turns into the driver's teardown. A run
cut by a failure, that SIGTERM or an interrupt still writes its report, marked
INTERRUPTED where a signal or an exit cut it.

The app's client at `WINDOW` is the harness's precondition (§6.11
`crawl_placement`, R82.3): a client placed elsewhere at a setup (a smaller one
puts clicks on the Openbox frame, whose root menu starts programs outside the
driver's ledger) is first recorded (a screenshot, `xprop` of
`_NET_WM_STATE`, `_NET_FRAME_EXTENTS` and `WM_NORMAL_HINTS` on the app window
and its frame, and the click before the reset), then repaired: the maximized
states removed, the window sized and moved to the expected client, the
frame's offset measured, within 15 s. Each repair is counted in
`placement_repairs` with its reading, never a finding and never folded into a
pass; past the 15 s the run stops (§7.7 CRAWL_WINDOW_PLACED_ELSEWHERE). The
opt-in plant `placement` moves the crawl's own window to (0, 5) at width 1440
before the first setup reads it, to show the repair. The setup also stops the
run when a console's PID is not among the sessions the crawl reads from
`/proc` (the driver's private helpers it relies on have changed).

No click starts a host program (R84.3, §6.11 `openers`): the driver's own
`xdg-open` answers both ways the app asks the system to open something and
starts nothing; what each click asked it is listed as informational `opener`
and counted. As a second line every reading lists the managed windows
(`_NET_CLIENT_LIST`); one whose `_NET_WM_PID` is not the app's, or that has
none, stops the shard at that reading, incomplete and non-zero, with its title,
its PID and a screenshot (§7.7 APP_STARTS_A_PROGRAM_OUTSIDE_THE_LEDGER). The
opt-in plant `foreign-program` shows a managed `xmessage` of the driver's own
over the state, to show the stop fires.

What one shard does (inventory §8.2, bounded):

- (b) grid sweep: every point of the shard's pitch over the window (20 px with
  `L` only in G04, G06, G12 and G13; 60 px with L, R, M, double and wheel
  elsewhere), in a seeded permutation, so a budget cut or a `--part` leaves a
  uniform sample, not the top rows. Wherever an `L` goes (grid and token
  clicks), its Shift, Ctrl and Alt twins go too (§6.11 `crawl_modifiers`):
  the modifier is pressed before the button and released after it, in one
  `xdotool` process (the server releases a key whose XTEST client exits), and
  after each modified click the keyboard state is read (XQueryKeymap); a
  modifier still down stops the shard, incomplete and non-zero (§7.7
  CRAWL_MODIFIER_LEFT_HELD), and so does a keyboard state it cannot read.
- (c) the pixel finders: before each `L` click the pointer hovers and the
  region under it is compared with the parked frame (hover diff), and the
  press is captured before the release (press diff); points that react are
  listed as found targets. Terminal cells: the console prints a synthetic grid
  of reference tokens, located by a calibration block printed in a pure
  colour, and the crawl clicks each token's first, middle and last cell and the
  cell past its end (the wrapped token's both rows and its cell before too).
  The token cells are the ones the state shows (§6.11 `crawl_tokens`): at a
  variant's first entry, after its steps, the first console's block and the
  one-cell mark before the wrapped token are read in the entered frame; shown,
  they place the tokens; covered by a surface (the block or the mark shows
  nowhere), the variant plans no token clicks. The wrapped token's line
  reflows when a step narrows or widens the console (R84.2): its columns are
  read from its terminal when the line is printed and in each entered frame,
  every cell is placed by its place in the line, and a mark that shows
  anywhere else stops the shard. Every later entry that reached the state
  must read the same placement from its own frame, or the shard stops too,
  incomplete and non-zero (§7.7 CRAWL_TOKENS_DISAGREE_WITH_THE_STATE). The
  report names each variant's placement, with its columns.
- the per-click invariant probe. After the click: I1 (the process lives and
  repaints an Expose within 2 s: an override-redirect `xmessage` the driver
  started is mapped over a chrome pixel and unmapped), I3 (each panel's title
  strip, learned at setup inside the panel's own body, below the top bar all
  panels share), I8 (the inspector toggle's face), I6's session PIDs and the
  surface the click opened, with no key typed (§7.7
  CRAWL_PROBE_KEY_CHANGES_A_LATER_READING: a probe key typed before a later
  reading can change it, as the GTK file chooser's type-ahead ate an Escape).
  Then two Escapes, and I4 (the app's visible window count is no
  more than the state's without its own surface), I5 (the Escapes ended no
  session and kept the window), I6's sentinel lines (read with every surface
  closed, so a panel over a pane is no loss, and found above their calibration
  block wherever a reflow moved it) and `workspace.json` (after the click or
  the Escapes, since the app saves after the event) and, every tenth click, I2
  (a one-character sentinel lands in exactly one place: a probe log or a
  repainted field). Then, when the click opened a surface, I7 on a replay
  (R82.1): from a state whose reading is the state's (after the Escapes, or
  after the re-entry or reset the drift path runs), the same click with the
  same modifier again; the same surface must read open, a printable key is
  typed and must reach no probe log, then two Escapes and the drift path as
  for any click. A replay that opens no surface or another one leaves I7
  undecided with that reason. The replay judges I7, and I1 (R84.6: the expose
  probe right after its click, the process and the main window after its
  Escapes; a failure is a finding labelled "replay", its count in `replay_i1`,
  outside the clicks' totals). It is not counted in `clicks` and is reported
  as `replays`; its time is in the shard's seconds.
  I9, for a Shift click in a console grid only: no byte
  reached any console's probe between the Shift's press and its release. A
  point is in a grid when it is a printed token's cell or, below the top bar,
  shows in the state's parked frame the consoles' background colour learned
  at setup; elsewhere I9 is undecided with that reason. Under a confirmation
  card the scrim dims that frame, so the rest reading's, taken over the same
  layout, is read instead, and a point in the card's own window is undecided
  (R84.1). A tree walk reads the
  grid from the dump instead (below). A Ctrl or Alt click's
  effects (bytes to a program, a new window, a panel, the inspector's state)
  are listed as informational under `modifier`, never a pass or a finding
  (the guide is silent on them, inventory U-031).
- I6's loss (R37.1) is an ended session or a sentinel line gone from a pane
  that still shows. A line that reads lost may be a selected word: it is kept,
  and counted as `highlighted`, only when a plain click on the blank row under
  the pane's block brings the baseline's strip back exactly and a double-click
  on the word brings back exactly the strip that read lost (R84.4). Those
  clicks give the pane the keyboard, so I2 is undecided on that click. A session the click adds, ending none, is counted per
  click as informational, never a violation and never a pass. In a grid
  sweep a changed `workspace.json` key is undecided with its key path and old
  and new value, since without the dumper the crawl cannot tell the keys the
  clicked control saves (a tree walk judges it, below); so is a sentinel line
  hidden with its pane while every session runs
  (no more lines missing than panes whose calibration block shows nowhere: a
  minimize, a new empty workspace).
- states and drift: each state is its consoles at rest (`rest`) plus its own
  steps (`state`). After the Escapes a reading equal to `state` goes on; one
  equal to `rest` (the Escapes closed the state's panel, card or reader)
  re-enters the state by its steps, complete when its reading equals the
  state's, re-read for up to 3 s; one that never does is listed in
  `failed_reentries` with its click, the keys that differ and a screenshot
  (§7.7 CRAWL_REENTRY_MISSES_THE_STATE), and resets the app. Anything else is
  drift, recorded with its keys, and resets the app from the config dir saved
  before setup (stop by recorded PIDs, restore, start, set up again), to
  which the first setup adds the `appearance.reader` the app wrote while the
  inspector's faces were learned, so that a reader closed by the Escapes
  reads as `rest` after a reset as before it (R84.2). No reading shows which
  widget holds the keyboard, so an I2 finding (a plant's excepted) is drift
  too, `keyboard`: the app is reset and no later click is judged from a
  stranded keyboard (R92.3, §7.7 CRAWL_STRANDED_KEYBOARD_CARRIED_INTO_LATER_CLICKS).
- what a finding followed (R92.3): every finding lists in `report.json` the
  clicks sent since the state was last entered, replays included, its own the
  last (`clicks_since_entry`), and an I2 finding also those since the last I2
  pass, entry or reset (`suspects`): any of them may have stranded the
  keyboard. `report.txt` prints the count and the last ten.
- not applicable (R72.2): `EXCLUDED` declares per shard the invariants whose
  Given the state itself excludes (I2 and I9 in G01, G02 and G03: no console
  shown).
  The state's reading must agree at each entry (no calibration block shows),
  or the shard stops (§7.7 CRAWL_EXCLUSION_DISAGREES_WITH_THE_STATE); such an
  invariant is reported not applicable with its reason beside its undecided
  count and does not fail a complete run for judging no click. `--plant
  exclusion` applies G01's declaration to the shard asked: the planted
  disagreement, which must stop a shard that shows a console.
- I9 in a tree-walk part (R78.4): with `--tree-walk --part K/N`, N > 1, I9 is
  not applicable in this part when the plan, before any click, says so: the
  part's slice of `tree_plan`'s points (and its token clicks) holds no Shift
  click on a `console:N` target while the shard's whole plan holds some; the
  report gives the reason and the shard's planned count. A part whose slice
  holds one keeps the zero-judged rule, and so does a part with a Shift click
  on a point no dumped control holds (an unreadable reading: the decision
  stays undecided and a complete part judging none fails). A shard whose plan
  holds none while a console's calibration block shows at rest is a finding
  (SPEC-0002 §6.11 `crawl_verdicts`). A not-applicable I9 claimed while the
  slice holds a console Shift click fails the run whatever claimed it.
- I3 tells one panel from two by two non-overlapping title strips learned at
  setup; with fewer, every I3 click is undecided with that reason, never a
  pass.
- accounting: per state variant (G12's four panels each on their own) and per
  invariant, every click is judged (passed or violated), undecided,
  informational or not judged, and the four add up to the clicks. Undecided is
  a check the reading cannot settle, never a pass, and each such click is
  listed in `report.json` with its state and reason: I1 when the expose probe
  did not cover its pixel, I8 under the card's scrim, on an unreadable toggle
  face, and for clicks on the inspector's own toggle, in its open column or on
  a printed reference (an inspector control by design; without the dumper the
  column is the bound), and in a grid sweep for a double-click in the
  sidebar's column while the reading before the click shows another sidebar
  page than the state's (a record there opens its document by design; the
  fingerprint does not hold the page, R84.5), I6 for a changed config key, a hidden sentinel line,
  an inspector state matching neither baseline and every click inside the
  confirmation card's own window (a destructive target; a click on its scrim
  is judged), I2 while no console shows (the
  keyboard's home is then a card button, where a typed key shows nowhere), I7
  when its replay opened no surface or another one. Not
  judged means the invariant does not apply to the click: I2 off the tenth
  click and on destructive targets, I7 when no surface opened, every check
  after the app exited. An invariant judged on no click fails a complete run
  (the spec's "checked" is the judged count: pass plus finding).
- plants (the planted gate, `--plant all`, on G04; §6.11 `crawl_plants`): each
  plant is one click whose Escapes are skipped, and the run passes only if
  every plant is reported by its own invariant (`PLANTS`): I1 a stopped app,
  I2 the keyboard off the app, I3 two panels, I4 a context menu (one window
  more than the state's, which a checker allowing one extra window misses)
  and the Close console card, I6 an ended session and a sentinel line erased
  from its console while the block still shows, I9 a planted reading (a
  Shift click on a printed token, with one byte appended to the first
  console's probe log between the Shift's press and release). The app shows one panel at
  a time (a second chord replaces the first), so the I3 plant is a planted
  reading, said so in the report: Bookmarks' title strip is shown over the
  open Projects panel by an override-redirect image window the driver started
  (ImageMagick `display`, the package of the `import` the crawl reads pixels
  with). I5, I7 and I8 have no plant (the owner's answer to §7.8 Q13).
- cost, measured on the 1440x900 driver display: about 0.6 to 0.9 s a click
  (the process-per-call X tools), a reset 10 to 85 s by the number of
  consoles. With the modifier twins a 20 px shard is about four times its
  plain clicks; `--part K/N` with one `--seed` splits it into disjoint slices
  (`SLICES`) that run at once on separate private displays. Each report prints
  its counts per invariant and per modifier.

- (a) the tree walk, `--tree-walk`, replaces the grid on a binary built with
  `--features geometry-dump` into its own target directory (never a release
  path): the session's 0700 scratch gets a dump directory, named to the app by
  `CYPRESS_WORKSPACE_GEOMETRY_DUMP`, and once a state is set up the crawl
  asks the app's geometry dumper (SPEC-0002 §6.11 `geometry_dumper`) for its
  controls: the top bar's items, the sidebar's targets, the Settings and
  Projects rows from their modules' own layout functions, and every other
  FLTK widget by its path (the inspector's under `inspector`, a console pane
  as `console:N`). It clicks 9 points (corners, edge middles, centre) of one
  representative and one seeded random member of each control class, with the
  shard's buttons and the modifier twins; `--part K/N` slices those points.
  I6 judges a changed key against `SAVED_KEYS` of the named control, and I8
  knows the inspector's controls by name, not by its column. A click is in a
  console's grid when its point lies inside the `grid` rectangle of any shown
  `console:N` entry (the app's own `grid_rect`), whatever its target; the plan
  marks it so, and I9 judges every Shift click so marked from the probe logs
  and does not judge an unmarked one (its point is outside I9's Given). A
  tree-walk part whose slice holds no grid Shift click reports I9 not
  applicable in this part, decided from the plan; a grid Shift click sent or
  an I9 click judged beside that claim makes the part incomplete (the opt-in
  plant `part-exemption` forces the claim to show it does). At the shard's
  first setup the dump is also read with Settings open, which must list its
  rows (kept as `dump-settings-open.json` beside `dump-state-0.json`).
  A binary without the dumper, a dump not answered within 2 s, one
  answering another request or a shown `console:N` with no `grid` stops the shard at setup, incomplete and
  non-zero (§7.7 CRAWL_TREE_WALK_WITHOUT_THE_DUMP), never a grid sweep under
  the tree walk's name.

What is not here, and fails closed rather than passing:

- The hover and press maps are reported as found points for review, never
  matched to catalog rows (CLK-*) or read as "no missing target", and the
  destructive targets of §6.11 are masked by the card's own window (R82.2):
  in G13 a click inside the confirmation card's window is destructive and
  undecided for I6, its buttons not told apart without the dumper; a click on
  the scrim, the child window covering the main window's client, is judged as
  any click. The state's entry reading must show exactly one scrim and one
  card window, or the shard stops, incomplete and non-zero (§7.7
  CRAWL_CARD_STATE_UNREAD); the opt-in plant `card-gone` sends the card's
  Escape before that reading to show the stop fires. In a card state a click
  that leaves the card open gets I7 on a replay every tenth click
  (`SENTINEL_EVERY`), the surface being the card.
- Hover diff sees pixels only: a cursor-shape change (no XFixes from the
  stdlib) and a tooltip slower than the hover settle are not seen.
- I3 knows the three panels it learned by their title strips: a panel opened
  under another panel's title is not seen, and no other in-window surface is a
  panel to it. A foreign program is known by a managed window: one that shows
  none is not seen, and the reading after its click is the first to see one
  that does. I7 recognises a surface only as a new app window or a learned
  panel: an in-window surface (a popover, an inline menu or card drawn inside
  the main window) is not recognised, and no key is typed on it.
- Coverage (§6.11 `crawl_coverage`, printed in every report as `COVERAGE`):
  the crawl checks the invariants after the clicks it sends, not after "every
  possible click".

Python 3 stdlib only; the X work goes through the driver's `Session`.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import random
import re
import secrets
import shutil
import signal
import subprocess
import sys
import time
import unittest
from contextlib import contextmanager
from dataclasses import dataclass, field
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import driver  # noqa: E402
from driver import Session, wait_for  # noqa: E402
from test_keyboard import project_console  # noqa: E402

RUNS = HERE.parents[1] / ".build" / "crawl"
SCRIPT = HERE.parents[1] / "scripts" / "test-ui-linux.sh"
PROJECT = "crawl-orchard"                   # synthetic plant name

# Buttons of inventory §8.1: xdotool click arguments per catalog letter.
BUTTONS = {"L": ("1",), "R": ("3",), "M": ("2",), "2": ("--repeat", "2", "--delay", "80", "1"),
           "W": ("4", "click", "5")}
ALL_BUTTONS = ("L", "R", "M", "2", "W")
FINE_STATES = {"G04", "G06", "G12", "G13"}  # 20 px, L only (§8.2 bounding 3)
SLICES = {"G04": 4, "G04S": 2, "G06": 12, "G12": 12, "G13": 9, "G21": 2,
          "G30": 2}                         # §5 Cost: slowest slice within 3060 s
# The Shift, Ctrl and Alt twins of every L click (§6.11 crawl_modifiers): xdotool key names.
MODIFIERS = ("shift", "ctrl", "alt")
HELD_MODIFIERS = ("shift", "control", "mod1")   # xmodmap rows whose keys must be up after a click
# The keycodes down on the session's display, by XQueryKeymap (the X tools
# have no query of the core keyboard's state), printed as a JSON list.
KEYMAP = ("import ctypes, ctypes.util, json\n"
          "x = ctypes.CDLL(ctypes.util.find_library('X11'))\n"
          "x.XOpenDisplay.restype = ctypes.c_void_p\n"
          "d = x.XOpenDisplay(None)\n"
          "assert d, 'no display'\n"
          "keys = (ctypes.c_char * 32)()\n"
          "x.XQueryKeymap(ctypes.c_void_p(d), keys)\n"
          "print(json.dumps([i * 8 + b for i, c in enumerate(keys.raw) for b in range(8) if c >> b & 1]))\n")
SIZES = {"1440x900": None, "730x400": (730, 400)}
WINDOW = (1, 22, 1438, 873)         # the app's client (x, y, w, h) on the 1440x900 display, in Openbox's frame

# Window-relative points and regions of the release layout at 1x on the
# driver's display (the scenarios' own, test_keyboard.py).
PARK_ABOVE = 7                      # the pointer rests on the title bar, this far above the client
EXPOSE_AT = (6, 6)                  # top-bar chrome the expose probe covers
INSPECTOR_BUTTON = (-29, 29)        # the top bar's Document inspector toggle (from the right)
INSPECTOR_TOGGLE = (-41, 17, 24, 24)    # that button's face: it shows the inspector's state
INSPECTOR_COLUMN = (-448, 60, 448, 780)  # the inspector, when open: every click there is its own
SIDEBAR_COLUMN = (0, 60, 279, 772)  # the left sidebar at its default width, above the status bar
SIDEBAR_RAIL = 64                   # its width when collapsed
PROBE_RGB = (0x12, 0x34, 0x57)      # the expose window's colour
BLOCK_RGB = (0xFF, 0x00, 0xFF)      # the calibration block's colour
BLOCK_CELLS = 8
HOVER_BOX = 24
SETTLE = 0.12
EXPOSE_LIMIT = 2.0
REENTRY_LIMIT = 3.0                 # seconds a re-entry has to read as the state (R84.2)
SENTINEL_EVERY = 10
SETUP_MARGIN = 240                  # seconds the command line allows beyond the crawl budget
MAX_SHOTS = 120

TOP_BAR = 60                        # the top bar every panel shares; a panel's own body is below it
TITLE = (16, 12, 112, 32)           # a panel's title strip, from its body's top-left corner

PANELS = {"Projects": "ctrl+shift+p", "Bookmarks": "ctrl+shift+b", "Settings": "ctrl+shift+s"}
COVERAGE = ("buttons sent: L, R, M, double, wheel (4 then 5) at 60 px; L only at 20 px (G04, G06, "
            "G12, G13); at every point an L is sent, Shift+L, Ctrl+L and Alt+L too. Never sent: "
            "triple, drag, side buttons, hover-only targets, file drop. States: G01 G02 G03 G04 G05 G04S G06 G08 G12 G13 G21 G30 only "
            "(not G14 to G20, G23 to G29, the drill, the launch card; not macOS, Windows or the "
            "accessibility mode). The tree walk (--tree-walk, a --features geometry-dump build) "
            "clicks 9 points of one representative and one seeded member of each dumped control "
            "class instead of the grid; in a tree-walk part whose slice holds no Shift click in a "
            "dumped console grid, I9 is not applicable in that part and the other parts judge it. "
            "A shard past the budget runs as disjoint slices ("
            + ", ".join(f"{shard} {n}" for shard, n in SLICES.items()) + "); token clicks "
            "only where the entered state shows the token grid. "
            "\"Every possible click\" is not claimed.")

# The planted gate (§6.11 crawl_plants): plant -> (the invariant that must report it, what it does).
PLANTS = {
    "hang": ("I1", "the app is stopped (SIGSTOP by its recorded PID) over the expose probe, then "
                   "continued"),
    "no-widget": ("I2", "the keyboard is moved onto the driver's own expose window before I2's "
                        "typed sentinel"),
    "two-panels": ("I3", "PLANTED READING: Projects opened by its chord, Bookmarks' title strip "
                         "shown at its place by an override-redirect image window, since the "
                         "app shows one panel at a time"),
    "menu": ("I4", "the terminal's context menu, right-clicked at the window's centre, its "
                   "Escapes skipped: one window more than the state's"),
    "stray-window": ("I4", "the Close console card opened, its Escapes skipped"),
    "lost-session": ("I6", "the first console's process stopped by its recorded PID"),
    "sentinel-gone": ("I6", "the last console's sentinel line erased through its own terminal, "
                            "its calibration block untouched"),
    "shift-byte": ("I9", "PLANTED READING: a Shift click on the first printed token, one byte "
                         "appended to the first console's probe log between the Shift's press "
                         "and release"),
}
# Not in `all`: G01's declaration applied to the shard asked, which must stop a
# shard that shows a console (§7.7 CRAWL_EXCLUSION_DISAGREES_WITH_THE_STATE).
EXCLUSION_PLANT = "exclusion"
# Not in `all` either: the Close console card answered by its Escape before
# G13's entry reading, which must stop the shard (§7.7 CRAWL_CARD_STATE_UNREAD).
CARD_GONE_PLANT = "card-gone"
# Nor: the crawl's own window placed elsewhere before the first setup reads
# it, which the placement repair must put back and report (§6.11 crawl_plants).
PLACEMENT_PLANT = "placement"
PLACED_AT = (0, 5, 1440)            # the plant's place: x, y and width on the root
# Nor: I9's "not applicable in this part" claimed whatever the
# plan holds, which the report's guard must refuse (§6.11 crawl_plants).
PART_EXEMPTION_PLANT = "part-exemption"
# Nor: a managed window of the driver's own over the state, which must stop the
# shard (§7.7 APP_STARTS_A_PROGRAM_OUTSIDE_THE_LEDGER).
FOREIGN_PLANT = "foreign-program"
# R72.2: per shard, the invariants whose Given the state itself excludes, with
# the reason; the state's reading must agree at every entry.
# Each reason here is "no console shows", the reading `entered` checks.
NO_CONSOLE = {"I2": "no console shows in the state: the keyboard's home is a card's button",
              "I9": "no console shows in the state: no click lies in a console's grid"}
EXCLUDED: dict[str, dict[str, str]] = {"G01": NO_CONSOLE, "G02": NO_CONSOLE, "G03": NO_CONSOLE}
# The tree walk (inventory §8.2 (a); SPEC-0002 §6.11 geometry_dumper).
DUMP_VARIABLE = "CYPRESS_WORKSPACE_GEOMETRY_DUMP"
DUMP_LIMIT = 2.0                    # seconds the app has to answer a dump request
# Widgets whose controls the dump lists by their module: the widget itself is
# no target, its controls are.
DUMP_HOSTS = {"top_bar", "sidebar", "settings", "launcher"}
# §6.11 saved_keys: the `workspace.json` keys a named control may save, as
# `config_diff` path prefixes, from the guide's keys list (terminal-stack
# README, "Files and settings"). A control class is its id without arguments;
# a key here ending in "/", ":" or "::" names every class under it. A named
# control with no entry leaves a changed key undecided with that reason. The
# table is the crawl's, never the app's.
SAVED_KEYS: dict[str, tuple[str, ...]] = {
    "top_bar::Item::RightInspector": (".appearance.reader",),
    "top_bar::Item::LeftSidebar": (".appearance.sidebar",),
    "top_bar::Item::Battery": (".appearance.power_saving",),
    "top_bar::Item::Theme": (".appearance.theme",),
    "top_bar::Item::Workspace": (".layout",),
    "top_bar::Item::Space": (".layout",),
    "top_bar::Item::AddSpace": (".layout",),
    "top_bar::Item::CloseSpace": (".layout",),
    "sidebar::Hit::Toggle": (".appearance.sidebar",),
    "sidebar::Hit::Grip": (".appearance.sidebar",),
    "launcher::Hit::Pin": (".projects",),
    "inspector/": (".appearance.reader",),     # the inspector's collapse and width
    "console:": (".layout", ".appearance.reader"),  # the selection; a reference opens the reader
    "settings::": (".appearance",),
}
TOKENS = ("SPEC-0001", "ADR-0001", "src/irrigation.py", "src/irrigation.py:1")
WRAPPED = "docs/graph/specs/SPEC-0001-orchard-irrigation.md"


# ------------------------------------------------------------------ states

@dataclass(frozen=True)
class Variant:
    """One way into a state: the consoles it opens and the keys or clicks after."""
    name: str
    consoles: tuple[str, ...]               # "project", or the chord that opens the console
    steps: tuple                            # ("key", chord) | ("click", (x, y)) | ("token", text)
    projects: tuple[str, ...] = (PROJECT,)
    card: bool = False                      # a confirmation card is the state
    workspace: dict | None = None           # the session's settings (`Session(workspace=...)`)


SPLIT_RIGHT = "ctrl+shift+j"                # G06's session binds console.split-vertical to it


def _v(name, consoles=("project",), steps=(), **kw) -> Variant:
    return Variant(name, tuple(consoles), tuple(steps), **kw)


# The twelve top-level states of inventory §8.2 (G04S is "G04 split"). G12
# counts once: its four panels share the shard's points round-robin.
SHARDS: dict[str, tuple[Variant, ...]] = {
    "G01": (_v("fresh, no project", consoles=(), projects=()),),
    # With no saved layout the app starts on the empty workspace: G01 with no
    # project registered, G02 with one.
    "G02": (_v("empty workspace", consoles=()),),
    "G03": (_v("all minimized", consoles=("project", "ctrl+shift+t"),
               steps=(("key", "ctrl+shift+d"), ("key", "ctrl+shift+d"))),),
    "G04": (_v("one project console"),),
    "G05": (_v("one plain terminal", consoles=("ctrl+shift+t",), projects=()),),
    "G04S": (_v("project console split", consoles=("project", "ctrl+shift+h")),),
    # Split right has no Linux chord (Ctrl+Shift+V pastes there, `shortcuts.rs`
    # SPECS): the session binds it to Ctrl+Shift+J, which no default binds,
    # and the command is the one the pane's Split and move menu sends.
    "G06": (_v("six panes nested", consoles=("project", "ctrl+shift+h", SPLIT_RIGHT,
                                             "ctrl+shift+h", SPLIT_RIGHT, "ctrl+shift+h"),
               workspace={"shortcuts": {"console.split-vertical": "Ctrl+Shift+J"}}),),
    "G08": (_v("zoomed pane", consoles=("project", "ctrl+shift+h"),
               steps=(("key", "ctrl+shift+z"),)),),
    "G12": tuple(_v(f"{panel} open", steps=(("key", chord),)) for panel, chord in
                 (("Projects", "ctrl+shift+p"), ("Bookmarks", "ctrl+shift+b"),
                  ("Settings General", "ctrl+shift+s"))) + (
        _v("Settings Shortcuts open", steps=(("key", "ctrl+shift+s"), ("click", (1234, 90)))),),
    "G13": (_v("Close console card", steps=(("key", "ctrl+shift+w"),), card=True),),
    "G21": (_v("reader open on SPEC-0001", steps=(("token", "SPEC-0001"),)),),
    "G30": (_v("sidebar rail", steps=(("click", (253, 85)),)),),
}


# ------------------------------------------------------------------ pixels

def console_shift(click: Click) -> bool:
    """A Shift click marked in a console's grid (I9's tree-walk plan)."""
    return click.modifier == "shift" and click.grid


def blocks(frame: bytes, width: int, colour: tuple[int, int, int]) -> list[tuple[int, int, int, int]]:
    """Bounding boxes (x, y, w, h) of the solid runs of `colour`, grouped by
    overlapping columns on consecutive rows."""
    needle = bytes(colour)
    runs: dict[int, list[tuple[int, int]]] = {}
    start = frame.find(needle)
    while start != -1:
        if start % 3:
            start = frame.find(needle, start + 1)
            continue
        pixel = start // 3
        y, x0 = divmod(pixel, width)
        x = x0
        while x < width and frame[(y * width + x) * 3:(y * width + x) * 3 + 3] == needle:
            x += 1
        runs.setdefault(y, []).append((x0, x))
        start = frame.find(needle, (y * width + x) * 3)
    boxes: list[list[int]] = []         # [x0, y0, x1, y1], inclusive-exclusive
    for y in sorted(runs):
        for x0, x1 in runs[y]:
            for box in boxes:
                if box[3] == y and x0 < box[2] and x1 > box[0]:
                    box[0], box[2], box[3] = min(box[0], x0), max(box[2], x1), y + 1
                    break
            else:
                boxes.append([x0, y, x1, y + 1])
    return [(b[0], b[1], b[2] - b[0], b[3] - b[1]) for b in boxes if b[2] - b[0] > 2]


def token_mark(found: list[tuple[int, int, int, int]], printed: int,
               columns: int) -> tuple | None:
    """Where the first console's token grid shows in a frame's calibration
    blocks: its block (8 cells wide, row 2), the one-cell mark before the
    wrapped token, which starts row 8, and the wrapped token's place in that
    line. The line was printed `printed` columns wide with the mark 7 cells
    before its end, and the console now shows it reflowed to `columns`: the
    mark must show where that puts it. None when no block or no mark shows (a
    surface covers it, or no console prints it)."""
    wide = sorted((b for b in found if b[2] > b[3]), key=lambda b: (b[1], b[0]))
    marks = [b for b in found if b[2] <= b[3]]     # only the first console prints one
    if not wide or not marks:
        return None
    down, across = divmod(printed - 7, columns)
    for block in wide:
        x, y, w, h = block
        for mark in marks:
            if abs(mark[1] - (y + (6 + down) * h)) <= 2 \
                    and abs(mark[0] - (x + across * w / BLOCK_CELLS)) <= 2:
                return block, mark, printed - 6, columns
    raise AssertionError(
        f"the wrapped token's mark shows at {marks} and the calibration blocks at {wide}, but a "
        f"line printed at {printed} columns and shown at {columns} puts it {6 + down} rows under "
        f"its block, at column {across} (CRAWL_TOKENS_DISAGREE_WITH_THE_STATE); stopping")


def token_cells(block: tuple[int, int, int, int], mark: tuple[int, int, int, int], start: int,
                columns: int) -> tuple[
        list[tuple[str, list[tuple[int, int]]]], list[tuple[int, int, int, int]]]:
    """Click points of the printed tokens, and the boxes they cover: each
    token's first, middle and last cell and the cell past its end. Tokens sit
    at column 0 of rows 4 to 7 (the block is row 2), so the cell before them is
    the grid margin; the wrapped one starts at place `start` of the line that
    begins on row 8, after the mark, which is its cell before, and shows
    `columns` cells a row, so its cells on both sides of each wrap are clicked
    too."""
    x0, y0, w, cell_h = block
    cell_w = w / BLOCK_CELLS
    tokens, boxes = [], []

    def at(col: int, row: int) -> tuple[int, int]:
        return int(x0 + (col + 0.5) * cell_w), int(y0 + (row - 2) * cell_h + cell_h / 2)
    for row, token in enumerate(TOKENS, start=4):
        n = len(token)
        tokens.append((token, [at(c, row) for c in (0, n // 2, n - 1, n)]))
        boxes.append((x0, y0 + (row - 2) * cell_h, int(n * cell_w), cell_h))
    n = len(WRAPPED)

    def cell(i: int) -> tuple[int, int]:           # (column, row) of the token's i-th cell
        return (start + i) % columns, 8 + (start + i) // columns
    breaks = [i for i in range(1, n) if cell(i)[0] == 0]
    clicked = sorted({0, n // 2, n - 1, n, *breaks, *(i - 1 for i in breaks)})
    tokens.append((WRAPPED, [(mark[0] + mark[2] // 2, mark[1] + mark[3] // 2)]
                   + [at(*cell(i)) for i in clicked]))
    for first, end in zip([0, *breaks], [*breaks, n]):
        col, row = cell(first)
        boxes.append((int(x0 + col * cell_w), y0 + (row - 2) * cell_h,
                      int((end - first) * cell_w), cell_h))
    return tokens, boxes


def changed_box(a: bytes, b: bytes, width: int) -> tuple[int, int, int, int] | None:
    """The bounding box of the pixels that differ between two frames of one size."""
    row = width * 3
    rows = [y for y in range(len(a) // row) if a[y * row:(y + 1) * row] != b[y * row:(y + 1) * row]]
    if not rows:
        return None
    left, right = width, 0
    for y in rows:
        ra, rb = a[y * row:(y + 1) * row], b[y * row:(y + 1) * row]
        x = 0
        while ra[x * 3:x * 3 + 3] == rb[x * 3:x * 3 + 3]:
            x += 1
        left = min(left, x)
        x = width - 1
        while ra[x * 3:x * 3 + 3] == rb[x * 3:x * 3 + 3]:
            x -= 1
        right = max(right, x + 1)
    return left, rows[0], right - left, rows[-1] + 1 - rows[0]


def panel_corner(a: bytes, b: bytes, width: int) -> tuple[int, int] | None:
    """The top-left corner of a panel that opened between two frames: its
    top is the first changed row below the top bar, its left the first
    column changed on at least half of the changed rows there (a pane header
    the panel reflows changes on a few rows only)."""
    row = width * 3
    rows = [y for y in range(TOP_BAR, len(a) // row)
            if a[y * row:(y + 1) * row] != b[y * row:(y + 1) * row]]
    if not rows:
        return None
    counts = [0] * width
    for y in rows:
        ra, rb = a[y * row:(y + 1) * row], b[y * row:(y + 1) * row]
        for x in range(width):
            if ra[x * 3:x * 3 + 3] != rb[x * 3:x * 3 + 3]:
                counts[x] += 1
    left = next((x for x, n in enumerate(counts) if n * 2 >= len(rows)), None)
    return None if left is None else (left, rows[0])


def config_diff(old: str, new: str, depth: int = 3) -> list[str]:
    """Where two `workspace.json` texts differ, to `depth`: each dotted path
    with its old and new value, shortened."""
    def short(value) -> str:
        text = json.dumps(value)
        return text if len(text) <= 60 else text[:57] + "..."

    def walk(a, b, path: str, level: int) -> list[str]:
        if a == b:
            return []
        if level < depth and isinstance(a, dict) and isinstance(b, dict):
            return [p for key in sorted(set(a) | set(b), key=str)
                    for p in walk(a.get(key), b.get(key), f"{path}.{key}", level + 1)]
        if level < depth and isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
            return [p for i, (x, y) in enumerate(zip(a, b))
                    for p in walk(x, y, f"{path}[{i}]", level + 1)]
        return [f"{path or '(document)'} {short(a)} -> {short(b)}"]
    try:
        return walk(json.loads(old or "null"), json.loads(new or "null"), "", 0)
    except ValueError:
        return ["(not JSON)"]


def control_class(control_id: str) -> str:
    """A dumped control's class: its id without arguments, path indexes as #."""
    head = control_id.split("(", 1)[0]
    return "/".join("#" if part.isdigit() else part for part in head.split("/"))


def saved_keys(control_id: str) -> tuple[str, ...] | None:
    """The key prefixes a named control may save (`SAVED_KEYS`), or None."""
    name = control_class(control_id)
    if name in SAVED_KEYS:
        return SAVED_KEYS[name]
    found = [k for k in SAVED_KEYS if k.endswith(("/", ":")) and (name + "/").startswith(k)]
    return SAVED_KEYS[max(found, key=len)] if found else None


def saves(prefixes: tuple[str, ...], change: str) -> bool:
    """A `config_diff` line under one of the key prefixes."""
    return any(change == p or change.startswith((p + ".", p + " ", p + "["))
               for p in prefixes)


class DumpSession(Session):
    """The driver's session with the dump directory a tree walk reads: 0700
    in the session's scratch, named to the app by DUMP_VARIABLE (the app
    takes it out of its environment, so no console inherits it)."""

    def _start_app(self) -> None:
        self.dump_dir = self.root / "geometry-dump"
        self.dump_dir.mkdir(mode=0o700, exist_ok=True)
        self.env[DUMP_VARIABLE] = str(self.dump_dir)
        super()._start_app()


def crop(frame: bytes, width: int, box: tuple[int, int, int, int]) -> bytes:
    x, y, w, h = box
    return b"".join(frame[((y + r) * width + x) * 3:((y + r) * width + x + w) * 3] for r in range(h))


# ------------------------------------------------------------------- crawl

@dataclass
class Click:
    index: int
    variant: str
    x: int
    y: int
    button: str
    kind: str = "grid"                  # grid | token | planted
    plant: str | None = None            # a key of PLANTS, for a planted click
    modifier: str | None = None         # one of MODIFIERS, held around an L click
    target: str | None = None           # tree walk: the dumped control the click names
    grid: bool = False                  # tree walk: the point lies in a shown console's grid

    def label(self) -> str:
        button = f"{self.modifier}+{self.button}" if self.modifier else self.button
        what = f"planted {self.plant}" if self.plant else f"{self.kind} {button}"
        on = f" on {self.target}" if self.target else ""
        return f"#{self.index} {self.variant} {what} at ({self.x}, {self.y}){on}"


@dataclass(frozen=True)
class Undecided:
    """A check's verdict when the reading cannot settle it: never a pass."""
    reason: str


@dataclass
class Console:
    pid: int
    log: Path
    printed: int                        # its columns when its lines were printed
    sentinel: tuple[int, int, int, int] | None = None   # window-relative strip of grid row 1


@dataclass
class Learned:
    """What a variant's setup measured once: signatures and the token cells."""
    inspector: dict[str, bytes] = field(default_factory=dict)      # "now"/"toggled" -> button face
    panels: dict[str, tuple[tuple[int, int, int, int], bytes]] = field(default_factory=dict)
    # The token cells as the entered state shows them (`placement`, read at
    # the variant's first entry: None when covered), and as they show at rest,
    # where a state's own step clicks one.
    tokens: list[tuple[str, list[tuple[int, int]]]] = field(default_factory=list)
    token_boxes: list[tuple[int, int, int, int]] = field(default_factory=list)
    rest_tokens: dict[str, list[tuple[int, int]]] = field(default_factory=dict)
    placed: bool = False
    placement: tuple | None = None
    grid_rgb: bytes | None = None       # the consoles' background colour (I9's "in a grid")
    i3_readable: str | None = None      # None when two non-overlapping title strips were learned
    notes: list[str] = field(default_factory=list)


class Crawl:
    INVARIANTS = ("I1", "I2", "I3", "I4", "I5", "I6", "I7", "I8", "I9")
    VERDICTS = ("judged", "violated", "undecided", "informational")    # judged = passed + violated

    def __init__(self, request: dict, out: Path):
        self.request, self.out = request, out
        self.shard = request["shard"]
        self.variants = SHARDS[self.shard]
        self.size = SIZES[request["size"]]
        self.started = time.monotonic()
        self.deadline = self.started + request["max_seconds"]
        self.rng = random.Random(request["seed"])
        # Per variant and per modifier ("none" for an unmodified click): its
        # clicks and, per verdict, the count per invariant.
        def tally() -> dict:
            return {"clicks": 0, **{verdict: dict.fromkeys(self.INVARIANTS, 0)
                                    for verdict in self.VERDICTS}}
        self.counts = {v.name: tally() for v in self.variants}
        self.by_modifier = {m: tally() for m in ("none", *MODIFIERS)}
        self.effects = dict.fromkeys(MODIFIERS, 0)  # Ctrl and Alt clicks with an effect listed
        # Declared not applicable (R72.2), or G01's declaration as the planted disagreement.
        self.excluded = EXCLUDED["G01"] if EXCLUSION_PLANT in request["plants"] else \
            EXCLUDED.get(self.shard, {})
        self.agreed = False                     # every state entry agreed with self.excluded
        self.modifier_keys: set[int] | None = None
        self.findings: list[dict] = []
        self.reported: list[dict] = []          # undecided and informational clicks, with detail
        self.hover: list[tuple[int, int]] = []
        self.press_only: list[tuple[int, int]] = []
        self.clicks = 0
        self.resets = 0
        self.reentries = 0
        self.replays = 0                        # I7's replays (R82.1), outside `clicks`
        self.replay_i1 = {"judged": 0, "violated": 0, "undecided": 0}   # I1 on them (R84.6)
        self.highlighted: list[str] = []        # clicks whose lost line was proved selected (R84.4)
        self.stranded = False                   # an I2 finding no reset has followed yet (R92.3)
        self.since_entry: list[str] = []        # clicks and replays since the state was entered
        self.since_keyboard: list[str] = []     # and since the keyboard was last known good
        self.latest: dict = {}                  # the last reading: what the next click meets
        self.drifts: list[dict] = []
        self.failed_reentries: list[dict] = []  # R84.2: each with its click, keys and screenshot
        self.placement_repairs: list[dict] = []     # R82.3: each with its reading
        self.last_click = "none: the variant's first setup"     # the click before a reset
        self.opener_requests = 0                # what the driver's `xdg-open` was asked, in all
        self.opener_read = 0                    # lines of this session's opened.log accounted for
        self.setup_seconds = 0.0
        self.shots = 0
        self.planned = 0
        self.stopped_by = None
        self.interrupted: str | None = None
        self.errors: list[str] = []
        self.session: Session | None = None
        self.consoles: list[Console] = []
        self.expose_window: str | None = None
        self.overlay: str | None = None         # the two-panels plant's window, while mapped
        self.tree_walk = bool(request.get("tree_walk"))
        self.dump: dict | None = None           # the state's geometry dump (tree walk)
        self.dumps = 0                          # requests sent this session
        # I9's plan-side decision in a tree-walk part: Shift clicks marked in
        # a console's grid in the shard's whole plan and in this part's slice,
        # and whether a console showed. `grid_shifts_sent` counts those the
        # part actually sent, apart from the plan, for the report's guard.
        self.console_shifts = {"shard": 0, "part": 0}
        self.grid_shifts_sent = 0
        self.console_shown = False
        self.placements: dict[str, str] = {}    # per variant: where its token clicks land
        # A card state's card, read at each entry (R82.2): its window and its
        # window-relative rectangle, the destructive mask.
        self.card_window: str | None = None
        self.card: tuple[int, int, int, int] | None = None

    # -- the plan

    def plan(self) -> dict[str, list[Click]]:
        """The shard's clicks per variant: the grid at its pitch and buttons,
        permuted by the seed, then this part's slice, round-robin over the
        variants; the token clicks of the console's printed grid are added
        when the setup has located them. A tree walk plans each variant from
        its state's geometry dump instead (`tree_plan`), once set up."""
        if self.tree_walk:
            return {v.name: [] for v in self.variants}
        width, height = self.size or WINDOW[2:]
        fine = self.shard in FINE_STATES and self.size is None
        pitch = 20 if fine else 60
        buttons = ("L",) if fine else ALL_BUTTONS
        points = [(x, y) for y in range(pitch // 2, height, pitch)
                  for x in range(pitch // 2, width, pitch)]
        self.rng.shuffle(points)
        part, parts = self.request["part"]
        points = points[part - 1::parts]
        per_variant: dict[str, list[Click]] = {v.name: [] for v in self.variants}
        n = 0
        for i, (x, y) in enumerate(points):
            variant = self.variants[i % len(self.variants)].name
            for click in self.twins(variant, x, y, buttons):
                n += 1
                click.index = n
                per_variant[variant].append(click)
        return per_variant

    @staticmethod
    def twins(variant: str, x: int, y: int, buttons: tuple[str, ...], kind: str = "grid",
              target: str | None = None, grid: bool = False) -> list[Click]:
        """The clicks at one point: each button, and after an L its Shift,
        Ctrl and Alt twins (§6.11 crawl_modifiers); indexes are the caller's."""
        return [Click(0, variant, x, y, button, kind, modifier=modifier, target=target, grid=grid)
                for button in buttons
                for modifier in ((None, *MODIFIERS) if button == "L" else (None,))]

    # -- the run

    def run(self) -> dict:
        # §6.11 crawl_driver_coupling: the four private driver names the crawl
        # calls must still be there (R37.3), or the run stops before a click.
        missing = [name for owner, name in ((Session, "_x"), (Session, "_start_app"),
                                            (driver, "_stat"), (driver, "_terminate"))
                   if not callable(getattr(owner, name, None))]
        if missing:
            raise AssertionError(f"the driver no longer has {missing}, which the crawl calls "
                                 "(CRAWL_DRIVER_INTERNAL_CHANGED); stopping")
        plan = self.plan()
        self.planned = sum(map(len, plan.values()))
        for variant in self.variants:
            if self.stopped_by:
                break
            clicks = plan[variant.name]
            if variant is self.variants[0]:
                width, height = self.size or WINDOW[2:]
                at = {"menu": (width // 2, height // 2)}    # the right click's point
                clicks = [Click(0, variant.name, *at.get(plant, (0, 0)),
                                "L" if plant == "shift-byte" else "-", "planted", plant,
                                "shift" if plant == "shift-byte" else None)
                          for plant in self.request["plants"] if plant in PLANTS] + clicks
            self.crawl_variant(variant, clicks)
        if self.tree_walk and self.console_shown and not self.console_shifts["shard"]:
            self.findings.append({
                "invariant": "I9", "click": "the shard's plan", "state": self.shard,
                "variant": None, "plant": None, "consoles": [c.pid for c in self.consoles],
                "detail": "a console shows at rest but the shard's tree plan holds no Shift "
                          "click in a console's grid (SPEC-0002 §6.11 crawl_verdicts)"})
        return self.report()

    def i9_in_part(self) -> dict[str, str]:
        """I9 not applicable in this tree-walk part, decided from the plan
        before any click: the part's slice holds no Shift click in a console's
        grid and the shard's plan holds some. The `part-exemption` plant
        claims it whatever the plan holds, for the report's guard to refuse."""
        n = self.console_shifts
        if PART_EXEMPTION_PLANT in self.request["plants"] or (
                self.tree_walk and self.request["part"][1] > 1 and n["shard"] and not n["part"]):
            return {"I9": f"not applicable in this part: its slice of the tree plan holds no "
                          f"Shift click in a console's grid; the shard's plan holds "
                          f"{n['shard']}, in the other parts"}
        return {}

    def tree_plan(self, variant: str) -> list[Click]:
        """Inventory §8.2 (a): 9 points (corners, edge middles, centre) of
        each target rectangle the dump lists, with the shard's buttons and the
        modifier twins, for one representative per control class plus one
        seeded random member; then this part's slice. A target is a visible
        control with no children, clipped to the window; a module's widget is
        none, its controls are. A click is marked `grid` when its point lies in
        the `grid` of any shown console, whatever its target; a shown console
        with no `grid` is a dumper without it (CRAWL_TREE_WALK_WITHOUT_THE_DUMP)."""
        width, height = self.size or WINDOW[2:]
        consoles = [c for c in self.dump["controls"]
                    if c["id"].startswith("console:") and c["visible"]]
        if any("grid" not in c for c in consoles):
            raise AssertionError("tree walk: the geometry dump lists a shown console:N with no "
                                 "grid rectangle; the binary's dumper predates it "
                                 "(CRAWL_TREE_WALK_WITHOUT_THE_DUMP); stopping")
        grids = [c["grid"] for c in consoles]

        def in_a_grid(px: int, py: int) -> bool:
            return any(x <= px < x + w and y <= py < y + h for x, y, w, h in grids)

        classes: dict[str, list[tuple[str, tuple[int, int, int, int]]]] = {}
        for control in self.dump["controls"]:
            x, y, w, h = control["rect"]
            x0, y0 = max(x, 0), max(y, 0)
            x1, y1 = min(x + w, width), min(y + h, height)
            if (not control["visible"] or control["kind"] == "fltk-group"
                    or control["id"] in DUMP_HOSTS or x1 - x0 < 3 or y1 - y0 < 3):
                continue
            classes.setdefault(control_class(control["id"]), []).append(
                (control["id"], (x0, y0, x1 - x0, y1 - y0)))
        chosen = []
        for name in sorted(classes):
            members = sorted(classes[name])
            chosen.append(members[0])
            if len(members) > 1:
                chosen.append(self.rng.choice(members[1:]))
        points = [(target, px, py) for target, (x, y, w, h) in chosen
                  for py in (y, y + h // 2, y + h - 1) for px in (x, x + w // 2, x + w - 1)]
        part, parts = self.request["part"]
        buttons = ("L",) if self.shard in FINE_STATES and self.size is None else ALL_BUTTONS
        self.learned.notes.append(f"tree walk of {variant}: {len(chosen)} targets of "
                                  f"{len(classes)} classes, {len(points)} points before the "
                                  f"part's slice")
        whole = [self.twins(variant, x, y, buttons, "tree", target, in_a_grid(x, y))
                 for target, x, y in points]
        self.console_shifts["shard"] += sum(map(console_shift, (c for p in whole for c in p)))
        return [click for point in whole[part - 1::parts] for click in point]

    def geometry_dump(self, name: str) -> dict:
        """One answer of the app's geometry dumper, kept in the run directory
        as `dump-<name>.json`. No request FIFO, no answer within DUMP_LIMIT
        or an answer to another request stops the shard (§7.7
        CRAWL_TREE_WALK_WITHOUT_THE_DUMP): never a grid sweep under the tree
        walk's name."""
        directory = self.session.dump_dir
        self.dumps += 1
        n = self.dumps
        try:
            fifo = os.open(directory / "request", os.O_WRONLY | os.O_NONBLOCK)
        except OSError as missing:
            raise AssertionError(
                f"tree walk: no geometry dump: the app made no request FIFO in {directory} "
                f"({missing.strerror}); the binary was built without --features geometry-dump "
                "or refused the directory (CRAWL_TREE_WALK_WITHOUT_THE_DUMP); stopping") from None
        try:
            os.write(fifo, f"{n}\n".encode())
        finally:
            os.close(fifo)
        answer = directory / f"geometry-{n}.json"
        deadline = time.monotonic() + DUMP_LIMIT
        while not answer.exists() and time.monotonic() < deadline:
            time.sleep(0.05)
        if not answer.exists():
            raise AssertionError(f"tree walk: the geometry dump did not answer request {n} within "
                                 f"{DUMP_LIMIT} s (CRAWL_TREE_WALK_WITHOUT_THE_DUMP); stopping")
        dump = json.loads(answer.read_text())
        if dump.get("request") != n:
            raise AssertionError(f"tree walk: the geometry dump answered request "
                                 f"{dump.get('request')} to request {n} "
                                 "(CRAWL_TREE_WALK_WITHOUT_THE_DUMP); stopping")
        (self.out / f"dump-{name}.json").write_text(json.dumps(dump, indent=1) + "\n")
        return dump

    def control_at(self, x: int, y: int) -> str | None:
        """The smallest visible dumped control holding a window point."""
        hits = [(c["rect"][2] * c["rect"][3], c["id"]) for c in self.dump["controls"]
                if c["visible"] and c["kind"] != "fltk-group" and c["id"] not in DUMP_HOSTS
                and c["rect"][0] <= x < c["rect"][0] + c["rect"][2]
                and c["rect"][1] <= y < c["rect"][1] + c["rect"][3]]
        return min(hits)[1] if hits else None

    def settings_dump(self) -> None:
        """The tree walk's check of the Settings accessor: with Settings open
        the dump lists its rows; closed again, none."""
        s = self.session
        s.key(PANELS["Settings"])
        time.sleep(0.6)
        rows = [c["id"] for c in self.geometry_dump("settings-open")["controls"]
                if c["id"].startswith("settings::Item::")]
        s.xdotool("key", "--clearmodifiers", "Escape", settle=0.4)
        if not rows:
            raise AssertionError("tree walk: with Settings open the geometry dump lists no "
                                 "Settings row; stopping")
        self.learned.notes.append(f"Settings open: the dump lists {len(rows)} rows")

    def crawl_variant(self, variant: Variant, clicks: list[Click]) -> None:
        self.variant = variant
        self.session = (DumpSession if self.tree_walk else Session)(
            projects=variant.projects, workspace=variant.workspace)
        self.opener_read = 0
        with self.session:
            self.saved = self.session.root / "config-saved"
            shutil.copytree(self.session.dirs["config"], self.saved)
            self.start_expose_probe()
            learned = Learned()
            setup = time.monotonic()
            self.set_up(variant, learned, first=True)
            self.setup_seconds += time.monotonic() - setup
            self.session.screenshot(self.out / f"setup-{self.variants.index(variant)}.png")
            if self.tree_walk:
                self.dump = self.geometry_dump(f"state-{self.variants.index(variant)}")
                if variant is self.variants[0]:
                    self.settings_dump()
                    self.dump = self.geometry_dump(f"state-{self.variants.index(variant)}")
                tree = self.tree_plan(variant.name)
                for n, click in enumerate(tree, self.planned + 1):
                    click.index = n
                self.planned += len(tree)
                clicks += tree
            state = self.entered()      # places the token cells the state shows
            # The token clicks join part 1 only, so the parts of a shard stay disjoint.
            if self.request["part"][0] == 1 and variant.consoles[:1] == ("project",):
                for token, cells in learned.tokens:
                    for x, y in cells:
                        target = self.control_at(x, y) if self.tree_walk else None
                        for click in self.twins(variant.name, x, y, ("L",), "token", target,
                                                self.tree_walk):
                            self.planned += 1
                            click.index = self.planned
                            clicks.append(click)
            if self.tree_walk:
                self.console_shifts["part"] += sum(map(console_shift, clicks))
            self.console_shown |= bool(blocks(state["frame"], self.geometry[2], BLOCK_RGB))
            for click in clicks:
                if self.clicks >= self.request["max_clicks"]:
                    self.stopped_by = f"click budget {self.request['max_clicks']}"
                    return
                if time.monotonic() >= self.deadline:
                    self.stopped_by = f"wall-clock budget {self.request['max_seconds']} s"
                    return
                after, opened = self.one_click(variant, click, state)
                self.opener(click)
                state = self.back_to(variant, click, after, state)
                if opened:
                    # I7 on a replay from the state's own reading (R82.1 step 3).
                    after = self.replay(click, state, opened)
                    self.opener(click, "on the replay: ")
                    state = self.back_to(variant, click, after, state)

    def back_to(self, variant: Variant, click: Click, after: dict, state: dict) -> dict:
        """The drift path after a click or its replay: a reading equal to the
        state's goes on; one equal to `rest` re-enters the state by its steps,
        and an entry that never reads as the state is listed and resets the
        app; anything else is drift, a stranded keyboard included, recorded,
        and resets it. Returns the state's reading to go on from."""
        drift = self.drifted(after, state) + (["keyboard"] if self.stranded else [])
        if not drift:
            return state
        if variant.steps and not self.stranded and not self.drifted(after, self.rest):
            # The Escapes closed the state's own surface: enter it again.
            self.reentries += 1
            self.enter(variant)
            missed = self.reentered(state)
            if not missed:
                return state
            shot = self.out / f"reentry-{len(self.failed_reentries)}.png"
            self.session.screenshot(shot)
            self.failed_reentries.append({"click": click.label(), "keys": missed,
                                          "screenshot": str(shot)})
        else:
            self.drifts.append({"click": click.label(), "keys": drift, "config": config_diff(
                state["config"], after["config"]) if "config_sha256" in drift else []})
        self.last_click = click.label()
        self.reset(variant)
        return self.entered()

    def reentered(self, state: dict) -> list[str]:
        """Read a re-entry until it equals the state's reading, for up to
        REENTRY_LIMIT; the keys that still differ then, or none. The entry's
        own checks (`agree`) run only on one that reached the state."""
        deadline = time.monotonic() + REENTRY_LIMIT
        while missed := self.drifted(reading := self.reading(), state):
            if time.monotonic() >= deadline:
                return missed
            time.sleep(0.1)
        self.agree(reading)
        return []

    def entered(self) -> dict:
        """The state's reading at a first entry or after a reset, checked by
        `agree`."""
        if self.variant.card and CARD_GONE_PLANT in self.request["plants"]:
            self.session.key("Escape")      # the plant: the card answered before the reading
            time.sleep(0.6)
        if FOREIGN_PLANT in self.request["plants"]:
            self.show_foreign_program()
        state = self.reading()
        self.agree(state)
        return state

    def agree(self, state: dict) -> None:
        """An entry's reading checked against the shard's declared exclusions
        (R72.2): their "no console shows" must hold, or the shard stops
        before a click is judged on it. In a card state the card is read
        (`read_card`). The frame places the token cells (`place_tokens`)."""
        if self.variant.card:
            self.read_card()
        found = blocks(state["frame"], self.geometry[2], BLOCK_RGB)
        self.agreed = not (self.excluded and found)
        if not self.agreed:
            raise AssertionError(
                f"{self.shard}: {sorted(self.excluded)} are declared not applicable "
                f"({'; '.join(self.excluded.values())}), but a console's calibration block "
                "shows in the state's reading (CRAWL_EXCLUSION_DISAGREES_WITH_THE_STATE); "
                "stopping")
        self.place_tokens(found)

    def read_card(self) -> None:
        """A card state shows exactly one scrim, the app window whose
        geometry is the main window's client, and one card, the other app
        window (`confirm.rs` opens both), or the shard stops: the destructive
        mask never rests on a reading that did not find the card."""
        s = self.session
        scrims, cards = [], []
        for window in self.app_windows():
            if window == s.window:
                continue
            v = dict(line.split("=", 1) for line in
                     s.xdotool("getwindowgeometry", "--shell", window, settle=0).split())
            rect = (int(v["X"]), int(v["Y"]), int(v["WIDTH"]), int(v["HEIGHT"]))
            (scrims if rect == self.geometry else cards).append((window, rect))
        if len(scrims) != 1 or len(cards) != 1:
            raise AssertionError(
                f"{self.variant.name}: the entry reading shows {len(scrims)} scrim(s) and "
                f"{len(cards)} card window(s) {[r for _, r in cards]}, not one of each "
                "(CRAWL_CARD_STATE_UNREAD); stopping")
        (self.card_window, (x, y, w, h)), = cards
        ox, oy, _, _ = self.geometry
        self.card = (x - ox, y - oy, w, h)

    def place_tokens(self, found: list[tuple[int, int, int, int]]) -> None:
        """The token cells are the cells the state shows (R82.6): the first
        entry of a variant places them from the first console's block and mark
        in the entered frame, at the columns its terminal has there, or plans
        none where a surface covers them; every later entry that reached the
        state must read the same, or the shard stops."""
        if not self.consoles:
            return
        learned, variant = self.learned, self.variant
        first = self.consoles[0]
        mark = token_mark(found, first.printed, self.columns(first.pid))
        if not learned.placed:
            learned.placed, learned.placement = True, mark
            if mark is None:
                self.placements[variant.name] = "covered: none planned"
                return
            (x, y, _, _), _, _, columns = mark
            learned.tokens, learned.token_boxes = token_cells(*mark)
            self.placements[variant.name] = (f"after entry at ({x}, {y}), {columns} columns "
                                             f"(printed at {first.printed})")
            return
        if mark != learned.placement:
            raise AssertionError(
                f"{variant.name}: the first console's token mark reads {mark or 'covered'} at "
                f"this entry and {learned.placement or 'covered'} at the variant's first entry "
                "(CRAWL_TOKENS_DISAGREE_WITH_THE_STATE); stopping")

    # -- setup

    def set_up(self, variant: Variant, learned: Learned | None, first: bool = False) -> None:
        """Consoles (each turned into a probe pane with a sentinel line and,
        in the first, the token grid), then on the first setup the
        signatures, then the state's own steps."""
        s = self.session
        if self.size:
            s.xdotool("windowsize", "--sync", s.window, *self.size, settle=0.5)
        if first and PLACEMENT_PLANT in self.request["plants"]:
            x, y, width = PLACED_AT
            s.xdotool("windowmove", s.window, x, y, settle=0.3)
            s.xdotool("windowsize", s.window, width, s.origin()[3], settle=0.5)
        self.locate()
        self.consoles = []
        for i, how in enumerate(variant.consoles):
            pid = project_console(s) if how == "project" else self.new_console(how)
            self.consoles.append(self.prepare_console(pid, i, tokens=(i == 0)))
        # I5 and I6 read sessions through the driver's private `_stat` and the
        # app's /proc children: a console they cannot see stops the run.
        unseen = {c.pid for c in self.consoles} - self.session_pids()
        if unseen:
            raise AssertionError(f"setup of {variant.name}: the consoles {sorted(unseen)} are not "
                                 "among the app's session PIDs the crawl reads (session_pids, "
                                 "driver._stat): I5 and I6 would read nothing; stopping")
        time.sleep(0.6)
        self.locate_sentinels(learned if first else None)
        if first:
            self.learn(learned)
            self.learned = learned
            self.keep_reader()
        self.rest = self.reading()
        self.enter(variant)

    def keep_reader(self) -> None:
        """Give the config a reset restores the `appearance.reader` the app
        wrote while `learn` toggled the inspector (R84.2): without it a reader
        the Escapes close would read as a changed key after every reset."""
        def written():
            return (json.loads(self.config() or "{}").get("appearance") or {}).get("reader")
        try:
            reader = wait_for(written, what="appearance.reader")
        except driver.Timeout:
            self.learned.notes.append("the app wrote no appearance.reader while the inspector's "
                                      "faces were learned: a reset restores none")
            return
        path = self.saved / "workspace.json"
        document = json.loads(path.read_text())
        document["appearance"] = {**(document.get("appearance") or {}), "reader": reader}
        path.write_text(json.dumps(document))

    def enter(self, variant: Variant) -> None:
        """The state's own steps, from the consoles' rest state."""
        s = self.session
        self.stranded, self.since_entry, self.since_keyboard = False, [], []
        for kind, value in variant.steps:
            if kind == "key":
                s.key(value)
            elif kind == "click":
                s.click(*value)
            elif kind == "token":
                cells = self.learned.rest_tokens
                if value not in cells:
                    raise AssertionError(f"setup of {variant.name}: token {value} not located")
                s.click(*cells[value][0])
            time.sleep(0.6)
        self.park()

    def new_console(self, chord: str) -> int:
        """A console by its chord. A split of a project console opens the
        project's login shell, which shows no fixture prompt: it is replaced
        by the fixture shell as `project_console` does."""
        s = self.session
        try:
            return s.open_console(chord)
        except driver.Timeout:
            before = s.prompts()
            s.type_line(f"exec {s.dirs['bin'] / 'fixture-shell'} -i")
            return wait_for(lambda: s.prompts() - before, timeout=10,
                            what=f"the fixture shell in the console {chord} opened").pop()

    def prepare_console(self, pid: int, i: int, tokens: bool) -> Console:
        """Clear the console, print its sentinel line and the calibration
        block (and in the first console the token grid), then exec the probe,
        which logs every byte the console receives and echoes nothing."""
        s = self.session
        block = "\\e[48;2;%d;%d;%dm%*s\\e[0m" % (*BLOCK_RGB, BLOCK_CELLS, "")
        lines = [f"CRAWL{i}", block]
        if tokens:
            lines += ["", *TOKENS]
        body = "\\n".join(line.replace("%", "%%") for line in lines)
        # The wrapped token starts 6 cells before the right edge, behind a
        # one-cell calibration mark that places it (`token_mark`).
        mark = "\\e[48;2;%d;%d;%dm \\e[0m" % BLOCK_RGB
        wrapped = (f"; printf '%*s{mark}%s\\n' $(( $(tput cols) - 7 )) '' {WRAPPED}"
                   if tokens else "")
        log = s.home / f"crawl-{i}.log"
        printed = self.columns(pid)
        s.type_line(f"clear; printf '{body}\\n'{wrapped}; exec {s.dirs['bin'] / 'probe'} {log}")
        wait_for(log.exists, what=f"probe in console {i}")
        return Console(pid, log, printed)

    def locate_sentinels(self, learned: Learned | None) -> None:
        """Find each console's calibration block (8 cells, row 2): the strip
        above it is its sentinel line. On the first setup, the token cells at
        rest, which a state's own step may click (the clicked cells are placed
        in the entered state, `place_tokens`)."""
        frame, width = self.window_frame()
        found = blocks(frame, width, BLOCK_RGB)
        wide = sorted((b for b in found if b[2] > b[3]), key=lambda b: (b[1], b[0]))
        if len(wide) < len(self.consoles) and learned is not None:
            # A minimized or hidden pane shows no block: its sentinel is not checked.
            learned.notes.append(f"{len(wide)} of {len(self.consoles)} calibration blocks "
                                 "visible: the hidden panes' sentinel lines are not checked")
        # Blocks come in screen order, which need not be the consoles' order:
        # the sentinel strips are compared as a whole, so any changed one is I6.
        for console, (x, y, w, h) in zip(self.consoles, wide):
            console.sentinel = (x, y - h, int(w / BLOCK_CELLS * 6), h)
        if learned is None or not self.consoles:
            return
        if wide:
            # Two cells right of the first block, on its row: the consoles' background.
            x, y, w, h = wide[0]
            learned.grid_rgb = crop(frame, width, (x + w + 2 * w // BLOCK_CELLS, y + h // 2, 1, 1))
        else:
            learned.notes.append("no calibration block shows: the console background is not "
                                 "learned, so I9 judges token clicks only")
        rest = token_mark(found, self.consoles[0].printed, self.columns(self.consoles[0].pid))
        if rest is None:
            learned.notes.append("the token grid was not located at rest: no state step can "
                                 "click a token")
        else:
            learned.rest_tokens = dict(token_cells(*rest)[0])

    def learn(self, learned: Learned) -> None:
        """The inspector toggle's face in both states (toggled by that button,
        twice) and each panel's signature (opened by its chord, closed by
        Escape): its title strip, inside its own body below the top bar the
        panels share, where no other panel's pixels can match it."""
        s = self.session
        base, width = self.parked_frame_with_width()
        learned.inspector["now"] = crop(base, width, self.box(INSPECTOR_TOGGLE))
        s.click(*INSPECTOR_BUTTON)
        time.sleep(0.6)
        other, _ = self.parked_frame_with_width()
        learned.inspector["toggled"] = crop(other, width, self.box(INSPECTOR_TOGGLE))
        s.click(*INSPECTOR_BUTTON)
        time.sleep(0.6)
        back, _ = self.parked_frame_with_width()
        if crop(back, width, self.box(INSPECTOR_TOGGLE)) != learned.inspector["now"]:
            learned.notes.append("inspector toggle did not return: I8 undecidable")
            learned.inspector.clear()
        elif learned.inspector["toggled"] == learned.inspector["now"]:
            learned.notes.append("the inspector toggle's face does not change: I8 undecidable")
            learned.inspector.clear()
        for panel, chord in PANELS.items():
            s.key(chord)
            time.sleep(0.6)
            shown, _ = self.parked_frame_with_width()
            s.key("Escape")
            time.sleep(0.4)
            corner = panel_corner(back, shown, width)
            if corner is None:
                learned.notes.append(f"{panel} did not open by {chord}: I3 blind to it")
                continue
            strip = (corner[0] + TITLE[0], corner[1] + TITLE[1], *TITLE[2:])
            signature = crop(shown, width, strip)
            if signature == crop(back, width, strip):
                learned.notes.append(f"{panel}'s title strip {strip} shows nothing new: "
                                     "I3 blind to it")
                continue
            learned.panels[panel] = (strip, signature)
        names = list(learned.panels)
        apart = 0
        for i, a in enumerate(names):
            for b in names[i + 1:]:
                (ax, ay, aw, ah), _ = learned.panels[a]
                (bx, by, bw, bh), _ = learned.panels[b]
                if ax < bx + bw and bx < ax + aw and ay < by + bh and by < ay + ah:
                    learned.notes.append(f"the title strips of {a} and {b} overlap: I3 cannot "
                                         "see the two open together")
                else:
                    apart += 1
        if not apart:
            # S1 (R72.2): one signature, or overlapping ones, cannot tell one panel from two.
            learned.i3_readable = (f"fewer than two non-overlapping panel signatures learned at "
                                   f"setup ({names}): one panel cannot be told from two")
            learned.notes.append(f"I3 undecided on every click: {learned.i3_readable}")

    # -- probes

    def locate(self) -> None:
        """Read the window's root origin and size once per setup: every
        capture and click of the state is relative to it. A client other than
        `WINDOW` (at `--size`) would put the grid and the layout points on the
        Openbox frame, whose root menu starts programs outside the driver's
        ledger, so it is repaired (R82.3): the reading recorded first, then
        the maximized states removed and the window sized and moved to the
        expected client, the frame's offset measured from where each move
        lands, and read again, for up to 15 s; the repair is counted in
        `placement_repairs` with its reading. Past the 15 s the run stops."""
        s = self.session
        expected = (*WINDOW[:2], *(self.size or WINDOW[2:]))
        self.geometry = s.origin()
        if self.geometry == expected:
            return
        found = self.geometry
        shot = self.out / f"locate-{len(self.placement_repairs)}-{self.resets}.png"
        s.screenshot(shot)
        reading = {"found": found, "expected": expected, "click": self.last_click,
                   "screenshot": str(shot), "xprop": self.placement_reading()}
        deadline = time.monotonic() + 15
        target = list(expected[:2])     # where the move is asked, the frame's offset taken off
        while self.geometry != expected and time.monotonic() < deadline:
            s.xdotool("windowstate", "--remove", "MAXIMIZED_VERT", "--remove", "MAXIMIZED_HORZ",
                      s.window, settle=0.3)
            s.xdotool("windowsize", s.window, *expected[2:], settle=0.3)
            s.xdotool("windowmove", s.window, *target, settle=0.5)
            self.geometry = s.origin()
            target = [t - (g - e) for t, g, e in zip(target, self.geometry[:2], expected[:2])]
        if self.geometry != expected:
            raise AssertionError(f"the app's client is at {self.geometry}, not {expected} "
                                 "(x, y, width, height), and the placement repair did not put "
                                 f"it back within 15 s (CRAWL_WINDOW_PLACED_ELSEWHERE; reading "
                                 f"{reading}): the crawl's points would miss it; stopping")
        self.placement_repairs.append(reading)

    def placement_reading(self) -> dict[str, str]:
        """`xprop` of the states, frame extents and size hints on the app
        window and on its frame, the root's child that holds it: the reading
        that can tell the cause of a misplaced window."""
        s, out = self.session, {}
        window, frame = s.window, s.window
        while True:
            tree = s._x(["xwininfo", "-tree", "-id", frame], check=False).stdout.decode(
                errors="replace")
            parent = next((line.split()[3] for line in tree.splitlines()
                           if line.strip().startswith("Parent window id:")), None)
            if parent is None or "(the root window)" in tree.split("Parent window id:")[1] \
                    .splitlines()[0]:
                break
            frame = parent
        for name, wid in (("window", window), ("frame", frame)):
            got = s._x(["xprop", "-id", str(wid), "_NET_WM_STATE", "_NET_FRAME_EXTENTS",
                        "WM_NORMAL_HINTS"], check=False)
            out[f"{name} {wid}"] = (got.stdout + got.stderr).decode(errors="replace").strip()
        return out

    def capture(self, box: tuple[int, int, int, int]) -> bytes:
        """8-bit RGB of a window-relative (x, y, width, height) region."""
        ox, oy, _, _ = self.geometry
        x, y, w, h = box
        return self.session._x(["import", "-silent", "-window", "root", "-crop",
                                f"{w}x{h}+{ox + x}+{oy + y}", "-depth", "8", "rgb:-"]).stdout

    def window_frame(self) -> tuple[bytes, int]:
        _, _, width, height = self.geometry
        return self.capture((0, 0, width, height)), width

    def parked_frame_with_width(self) -> tuple[bytes, int]:
        self.park()
        return self.window_frame()

    def root(self, x: int, y: int) -> tuple[int, int]:
        """A root point from window-relative coordinates (negative from the far edge)."""
        ox, oy, width, height = self.geometry
        return ox + (x if x >= 0 else width + x), oy + (y if y >= 0 else height + y)

    def box(self, region: tuple[int, int, int, int]) -> tuple[int, int, int, int]:
        """A window-relative region whose x or y may count from the far edge."""
        x, y, w, h = region
        _, _, width, height = self.geometry
        return (x if x >= 0 else width + x), (y if y >= 0 else height + y), w, h

    def park(self) -> None:
        ox, oy, width, _ = self.geometry
        self.session.xdotool("mousemove", ox + width // 2, oy - PARK_ABOVE, settle=0.06)

    def app_windows(self) -> list[str]:
        out = self.session._x(["xdotool", "search", "--onlyvisible", "--pid",
                               str(self.session.app.pid)], check=False).stdout
        return out.decode().split()

    def managed_clients(self) -> list[str]:
        """The windows Openbox manages, as the decimal ids xdotool prints."""
        out = self.session._x(["xprop", "-root", "_NET_CLIENT_LIST"]).stdout.decode()
        if "window id #" not in out:
            raise AssertionError(f"the managed windows cannot be read ({out.strip()!r}): a foreign "
                                 "program would not be seen "
                                 "(APP_STARTS_A_PROGRAM_OUTSIDE_THE_LEDGER); stopping")
        return [str(int(wid, 16)) for wid in re.findall(r"0x[0-9a-f]+", out)]

    def refuse_foreign_program(self, own: list[str]) -> None:
        """Stop the shard when a managed window is not the app's: neither one
        of `own` (its visible windows, found by its PID) nor one whose
        `_NET_WM_PID` is the app's. A window that cannot be read is passed
        over only when it has left the list (it shows no more, so it covers
        nothing); one still managed and unreadable for 1 s stops the shard."""
        s = self.session
        for window in self.managed_clients():
            if window in own:
                continue
            query = ["xprop", "-notype", "-id", window, "_NET_WM_PID", "WM_NAME", "WM_CLASS"]
            got = s._x(query, check=False)
            deadline = time.monotonic() + 1
            while got.returncode and window in self.managed_clients() \
                    and time.monotonic() < deadline:
                time.sleep(0.05)
                got = s._x(query, check=False)
            if got.returncode:
                if window not in self.managed_clients():
                    continue
                pid, names = "its PID cannot be read", [got.stderr.decode(errors="replace").strip()]
            else:
                pid, *names = got.stdout.decode(errors="replace").splitlines()
            if pid == f"_NET_WM_PID = {s.app.pid}":
                continue
            shot = self.out / f"foreign-{self.clicks}.png"
            s.screenshot(shot)
            raise AssertionError(
                f"after {self.clicks} clicks a window that is not the app's (PID {s.app.pid}) is "
                f"managed on the display: {pid}; {'; '.join(names)}; screenshot {shot} "
                "(APP_STARTS_A_PROGRAM_OUTSIDE_THE_LEDGER); stopping")

    def show_foreign_program(self) -> None:
        """The `foreign-program` plant: a managed `xmessage`, on the ledger."""
        s = self.session
        before = self.managed_clients()
        s.processes.start(["xmessage", "-title", "crawl plant foreign-program", "planted"],
                          s.env, s.dirs["logs"] / "foreign.log")
        wait_for(lambda: set(self.managed_clients()) - set(before), timeout=10,
                 what="the planted foreign window")

    @staticmethod
    @contextmanager
    def terminal(pid: int):
        """A console's own terminal, the pts its process reads, never made
        this process's controlling one."""
        fd = os.open(f"/proc/{pid}/fd/0", os.O_RDWR | os.O_NOCTTY)
        try:
            yield fd
        finally:
            os.close(fd)

    def columns(self, pid: int) -> int:
        """A console's columns, from its terminal."""
        with self.terminal(pid) as fd:
            return os.get_terminal_size(fd).columns

    def session_pids(self) -> set[int]:
        """The app's children that lead a session on a terminal: its consoles."""
        app = self.session.app.pid
        found = set()
        for task in Path(f"/proc/{app}/task").glob("*"):
            try:
                children = (task / "children").read_text().split()
            except OSError:
                continue
            for pid in map(int, children):
                stat = driver._stat(pid)
                if stat and int(stat[3]) == pid and int(stat[4]) != 0:  # sid, tty_nr
                    found.add(pid)
        return found

    def config(self) -> str:
        path = self.session.dirs["config"] / "workspace.json"
        return path.read_text(errors="replace") if path.exists() else ""

    def reading(self) -> dict:
        """One look at the state, the pointer parked: SPEC-0002 §6.11
        `crawl_fingerprint` (pane count, session PIDs, the app's window count,
        each pane's sentinel line, the config hash) plus the I3 and I8
        readings, the crops taken from one capture of the window. A managed
        window of another program stops the shard here
        (`refuse_foreign_program`)."""
        self.park()
        windows = self.app_windows()
        self.refuse_foreign_program(windows)
        frame, width = self.window_frame()
        pids = self.session_pids()
        learned = self.learned
        inspector = "undecidable"
        if learned.inspector:
            face = crop(frame, width, self.box(INSPECTOR_TOGGLE))
            inspector = next((name for name, sig in learned.inspector.items() if face == sig),
                             "neither")
        self.latest = {
            "pane_count": len(pids), "session_pids": pids,
            "windows": windows,
            "sentinel_lines": [crop(frame, width, c.sentinel) if c.sentinel else None
                               for c in self.consoles],
            "config_sha256": hashlib.sha256(self.config().encode()).hexdigest(),
            "panels": [name for name, (strip, sig) in learned.panels.items()
                       if crop(frame, width, strip) == sig],
            "inspector": inspector, "frame": frame, "config": self.config()}
        return self.latest

    @staticmethod
    def drifted(now: dict, baseline: dict) -> list[str]:
        """The fingerprint keys that differ; the window list counts by size,
        the frame not at all (a hover or a sidebar page is no drift)."""
        keys = ("pane_count", "session_pids", "sentinel_lines", "config_sha256", "panels",
                "inspector")
        out = [key for key in keys if now[key] != baseline[key]]
        if len(now["windows"]) != len(baseline["windows"]):
            out.append("child_window_count")
        return out

    def start_expose_probe(self) -> None:
        """An override-redirect `xmessage` in the probe colour, started and
        stopped by the driver by its PID, kept unmapped between probes. It has
        no name and no `_NET_WM_PID`: it is the root's one new 8x8 child."""
        s = self.session
        colour = "#%02x%02x%02x" % PROBE_RGB

        def children() -> dict[str, str]:
            out = s._x(["xwininfo", "-root", "-children"]).stdout.decode(errors="replace")
            return {line.split()[0]: line for line in out.splitlines()
                    if line.strip().startswith("0x")}
        before = children()
        s.processes.start(["xmessage", "-geometry", "8x8+0+0", "-bg", colour, "-fg", colour,
                           "-xrm", "*overrideRedirect: True", "-xrm", f"*background: {colour}",
                           " "], s.env, s.dirs["logs"] / "expose.log")

        def window():
            new = [w for w, line in children().items() if w not in before and " 8x8+" in line]
            return new[0] if len(new) == 1 else None
        self.expose_window = wait_for(window, what="the expose probe window")
        s.xdotool("windowunmap", "--sync", self.expose_window, settle=0)

    def hang(self) -> str | Undecided | None:
        """I1: None when the app lives and repaints an exposed chrome pixel
        within 2 s; undecided when the probe window did not cover it."""
        s = self.session
        if s.app.poll() is not None or not Path(f"/proc/{s.app.pid}").exists():
            return f"the app exited ({s.app.returncode})"
        pixel = (EXPOSE_AT[0] + 2, EXPOSE_AT[1] + 2, 1, 1)
        s.xdotool("windowmove", self.expose_window, *self.root(*EXPOSE_AT), settle=0)
        s.xdotool("windowmap", "--sync", self.expose_window, settle=0.02)
        covered = self.capture(pixel)
        s.xdotool("windowunmap", "--sync", self.expose_window, settle=0)
        if covered != bytes(PROBE_RGB):
            return Undecided("the expose probe did not cover the chrome pixel: no Expose was "
                             "caused to answer")
        try:
            wait_for(lambda: self.capture(pixel) != bytes(PROBE_RGB), timeout=EXPOSE_LIMIT,
                     interval=0.05, what="the exposed pixel to repaint")
        except driver.Timeout:
            return "the exposed chrome pixel was not repainted within 2 s"
        return None

    def logs(self) -> list[bytes]:
        return [c.log.read_bytes() if c.log.exists() else b"" for c in self.consoles]

    # -- one click

    def press(self, click: Click, frame: bytes, inside=None, mapped: bool = True) -> None:
        """The click itself; an L click is split into hover, press and
        release, with a frame of the region under the pointer after the
        hover and after the press (inventory §8.2 (c)). A modified L holds
        its modifier from before the press to after the release, then the
        keyboard state must show every modifier up (`modifiers_up`);
        `inside` runs while the modifier is held (the I9 plant's byte). A
        replay (`mapped` false) adds nothing to the hover and press maps."""
        s = self.session
        x, y = self.root(click.x, click.y)
        if click.button != "L":
            s.xdotool("mousemove", x, y, "click", *BUTTONS[click.button], settle=SETTLE)
            return
        half = HOVER_BOX // 2
        width = self.geometry[2]
        box = (min(max(0, click.x - half), width - HOVER_BOX),
               min(max(0, click.y - half), self.geometry[3] - HOVER_BOX), HOVER_BOX, HOVER_BOX)
        if click.modifier:
            # The plain L at this point maps hover and press; the twin only
            # clicks. One xdotool process holds the modifier around the
            # button: the server releases a key whose XTEST client exits, so
            # a keydown sent by its own call would end before the press.
            driver.refuse_wayland(s.env)
            hold = "0.3" if inside else "0.03"
            held = subprocess.Popen(["xdotool", "mousemove", str(x), str(y), "sleep", "0.05",
                                     "keydown", click.modifier, "sleep", "0.02",
                                     "mousedown", "1", "sleep", hold, "mouseup", "1",
                                     "keyup", click.modifier],
                                    env=s.env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
            try:
                if inside:
                    time.sleep(0.2)
                    inside()
                _, err = held.communicate(timeout=10)
            finally:
                if held.poll() is None:
                    held.kill()
                    held.wait()
            if held.returncode:
                raise AssertionError(f"{click.label()}: xdotool exited {held.returncode} inside "
                                     f"the modified click ({err.decode(errors='replace')[-200:]}); "
                                     "stopping (CRAWL_MODIFIER_LEFT_HELD)")
            time.sleep(SETTLE)
            self.modifiers_up(click)
            return
        s.xdotool("mousemove", x, y, settle=0.08)
        hovered = self.capture(box)
        s.xdotool("mousedown", "1", settle=0.05)
        pressed = self.capture(box)
        s.xdotool("mouseup", "1", settle=SETTLE)
        if not mapped:
            return
        if hovered != crop(frame, width, box):
            self.hover.append((click.x, click.y))
        elif pressed != hovered:
            self.press_only.append((click.x, click.y))

    def modifiers_up(self, click: Click) -> None:
        """§7.7 CRAWL_MODIFIER_LEFT_HELD: after a modified click no Shift,
        Control or Alt key is down on the display, or the shard stops; a
        keyboard state that cannot be read stops it too (never a pass)."""
        s = self.session
        if self.modifier_keys is None:
            rows = s._x(["xmodmap", "-pm"]).stdout.decode()
            self.modifier_keys = {int(code, 16) for line in rows.splitlines()
                                  if line.split()[:1] and line.split()[0] in HELD_MODIFIERS
                                  for code in line.replace(",", " ").replace("(", " ")
                                  .replace(")", " ").split() if code.startswith("0x")}
            if not self.modifier_keys:
                raise AssertionError(f"xmodmap -pm names no Shift, Control or Alt key: {rows!r}; "
                                     "the modifier state cannot be read (CRAWL_MODIFIER_LEFT_HELD)")
        state = s._x([sys.executable, "-I", "-c", KEYMAP], check=False)
        try:
            down = set(json.loads(state.stdout))
        except ValueError:
            raise AssertionError(f"after {click.label()} the keyboard state could not be read "
                                 f"(exit {state.returncode}: "
                                 f"{state.stderr.decode(errors='replace')[-200:]}); stopping "
                                 "(CRAWL_MODIFIER_LEFT_HELD)") from None
        held = sorted(down & self.modifier_keys)
        if held:
            raise AssertionError(f"after {click.label()} the modifier keycodes {held} are still "
                                 "down; every later click would be modified "
                                 "(CRAWL_MODIFIER_LEFT_HELD); stopping")

    def one_click(self, variant: Variant, click: Click, state: dict) -> tuple[dict, str | None]:
        """Click, probe, two Escapes, probe, with no key typed before the
        Escapes (R82.1: I4 reads the click and its Escapes alone); returns the
        reading after the Escapes and the surface the click opened, which I7
        judges on a replay (`replay`). `state` is the reading of the state set
        up; `self.rest` the reading before its own steps (the same where it
        has none), which is what the Escapes may legitimately return to."""
        s, rest, met = self.session, self.rest, self.latest
        if click.plant == "shift-byte":     # its point, before the click is listed
            if not self.learned.tokens or not self.consoles:
                raise AssertionError("the shift-byte plant needs a located token grid; setup "
                                     f"noted {self.learned.notes}")
            click.x, click.y = self.learned.tokens[0][1][1]
        self.clicks += 1
        self.sent(click.label())
        self.grid_shifts_sent += console_shift(click)
        for counts in self.tallies(click):
            counts["clicks"] += 1
        destructive = variant.card and self.inside_card(click)
        before = self.logs()
        if click.plant:
            self.plant(click, state["frame"])
        else:
            self.press(click, state["frame"])
        bytes_in = [len(a) - len(b) for b, a in zip(before, self.logs())]
        # After the click: I1, I3, I8, I6 (sessions), and the surface it opened.
        try:
            verdict = self.hang()
        finally:
            if click.plant == "hang":
                s.app.send_signal(signal.SIGCONT)
                time.sleep(0.5)
        self.check("I1", click, verdict)
        if s.app.poll() is not None:
            return {**state, "session_pids": set(), "windows": []}, None
        now = self.reading()
        self.modified(click, state, now, bytes_in, destructive)
        self.check("I3", click, Undecided(self.learned.i3_readable) if self.learned.i3_readable
                   else f"{len(now['panels'])} panels open: {now['panels']}"
                   if len(now["panels"]) > 1 else None)
        if self.overlay:                # the two-panels plant has been read: take it away
            s.xdotool("windowunmap", "--sync", self.overlay, settle=0.1)
            self.overlay = None
        self.check("I8", click, self.inspector_verdict(click, state, met, now))
        opened = None if click.plant else self.opened(click, now, state)
        if not click.plant:             # a plant skips its Escapes
            s.xdotool("key", "--clearmodifiers", "Escape", "Escape", settle=0.2)
        # After the Escapes: I4, I5, I6 (config, sentinel lines), I2.
        after = self.reading()
        self.check("I4", click, None if len(after["windows"]) <= len(rest["windows"]) else
                   f"{len(after['windows'])} app windows after the Escapes; the state has "
                   f"{len(rest['windows'])} without its own surface")
        ended = []
        if after["session_pids"] < now["session_pids"]:
            ended.append(f"the Escapes ended sessions "
                         f"{sorted(now['session_pids'] - after['session_pids'])}")
        if s.window not in after["windows"]:
            ended.append("the main window is gone")
        self.check("I5", click, "; ".join(ended) or None)
        proved = self.data_check(click, state, now, after, destructive)
        if click.plant == "no-widget" or (not click.plant and click.index % SENTINEL_EVERY == 0
                                          and not destructive):
            # With no console showing (an empty or all-minimized workspace) the
            # keyboard's home is a card's button, where a typed key shows
            # nowhere, and the proxy cannot tell it from no widget.
            if not blocks(after["frame"], self.geometry[2], BLOCK_RGB):
                self.check("I2", click, Undecided("no console shows: a key typed on the card's "
                                                  "button shows nowhere"))
            elif proved:
                self.check("I2", click, Undecided("the proof of a selected sentinel word clicked "
                                                  "its console and gave it the keyboard"))
            elif click.plant == "no-widget":
                # The plant: the keyboard on the driver's own window, then back.
                s.xdotool("windowmap", "--sync", self.expose_window, settle=0.05)
                s.xdotool("windowfocus", "--sync", self.expose_window, settle=0.1)
                try:
                    self.check("I2", click, self.sentinel_key())
                finally:
                    s.xdotool("windowunmap", "--sync", self.expose_window, settle=0.05)
                    s.xdotool("windowactivate", "--sync", s.window, settle=0.2)
            else:
                stray = self.sentinel_key()
                self.check("I2", click, stray)
                self.stranded = stray is not None
                if not self.stranded:
                    self.since_keyboard = []
        return after, opened

    def sent(self, label: str) -> None:
        """A click or a replay about to go out, for the findings it may lead to."""
        self.since_entry.append(label)
        self.since_keyboard.append(label)

    def opened(self, click: Click, now: dict, state: dict) -> str | None:
        """The surface the click left open, as I7 recognises one: new app
        windows or learned panels not in the state, and in a card state, on
        every tenth click, the state's own card still open (R82.2); None when
        there is none."""
        new = len(now["windows"]) - len(state["windows"])
        panels = [p for p in now["panels"] if p not in state["panels"]]
        card = (self.variant.card and click.index % SENTINEL_EVERY == 0
                and self.card_window in now["windows"])
        found = ([f"{new} new app window(s)"] if new > 0 else []) + \
            ([f"panel(s) {panels}"] if panels else []) + (["the confirmation card"] if card else [])
        return " and ".join(found) or None

    def replay(self, click: Click, state: dict, opened: str) -> dict:
        """I7 on a replay of the click (R82.1 step 3), from a state whose
        reading is the state's: the same click with the same modifier, the
        same surface read open, a printable key typed, I7 judged, then the two
        Escapes; returns the reading after them for the drift path. The
        replay is no click of the plan: it judges I7, and I1 apart from the
        clicks' totals (`replay_alive`), and is counted in `replays`."""
        s = self.session
        self.replays += 1
        self.sent(f"replay of {click.label()}")
        self.press(click, state["frame"], mapped=False)
        alive = self.hang()
        if s.app.poll() is not None:
            self.replay_alive(click, alive or f"the app exited ({s.app.returncode})")
            self.check("I7", click, Undecided("the app exited on the replay"))
            return {**state, "session_pids": set(), "windows": []}
        again = self.opened(click, self.reading(), state)
        if again != opened:
            self.check("I7", click, Undecided(f"the replay opened {again or 'nothing'}, not the "
                                              f"surface the click opened ({opened})"))
        else:
            before = self.logs()
            s.type("k")
            time.sleep(0.25)
            reached = [c.pid for c, b, a in zip(self.consoles, before, self.logs()) if a != b]
            self.check("I7", click, f"a key typed on the open surface ({opened}) reached "
                                    f"console(s) {reached}" if reached else None)
        s.xdotool("key", "--clearmodifiers", "Escape", "Escape", settle=0.2)
        after = self.reading()
        if alive is None or isinstance(alive, Undecided):
            if s.app.poll() is not None:
                alive = f"the app exited ({s.app.returncode}) after the Escapes"
            elif s.window not in after["windows"]:
                alive = "the main window is gone after the Escapes"
        self.replay_alive(click, alive)
        return after

    def replay_alive(self, click: Click, verdict: str | Undecided | None) -> None:
        """I1 on a replay (R84.6), one verdict each, counted in `replay_i1`
        and never in the clicks' totals; a failure is a finding that says it
        was read on the replay."""
        if isinstance(verdict, Undecided):
            self.replay_i1["undecided"] += 1
            self.reported.append({"invariant": "I1", "verdict": "undecided", "click": click.label(),
                                  "state": self.shard, "variant": click.variant,
                                  "detail": f"replay: {verdict.reason}"})
            return
        self.replay_i1["judged"] += 1
        if verdict is not None:
            self.replay_i1["violated"] += 1
            self.finding("I1", click, f"replay: {verdict}")

    def modified(self, click: Click, state: dict, now: dict, bytes_in: list[int],
                 destructive: bool) -> None:
        """I9 for a Shift click: no byte reached a console's program while it
        was held, judged in a console grid only, and undecided inside a
        confirmation card, where the click may end the console by design. In a
        tree walk a Shift click off the dumped grids is outside the Given and
        not judged. A Ctrl or Alt click's effects are listed as informational,
        never judged (U-031)."""
        if click.modifier == "shift":
            in_grid = self.in_grid(click, state)
            if destructive and (in_grid or not self.tree_walk):
                self.check("I9", click, Undecided("inside the confirmation card"))
            elif in_grid:
                reached = [(c.pid, n) for c, n in zip(self.consoles, bytes_in) if n]
                self.check("I9", click, f"the Shift click sent bytes to console(s) (pid, bytes) "
                                        f"{reached}" if reached else None)
            elif not self.tree_walk:
                self.check("I9", click, Undecided("the point is not known to lie in a console's "
                                                  "grid"))
        elif click.modifier:
            effects = [f"{n} byte(s) to console {c.pid}" for c, n in zip(self.consoles, bytes_in) if n]
            if len(now["windows"]) != len(state["windows"]):
                effects.append(f"app windows {len(state['windows'])} -> {len(now['windows'])}")
            if now["panels"] != state["panels"]:
                effects.append(f"panels {state['panels']} -> {now['panels']}")
            if now["inspector"] != state["inspector"]:
                effects.append(f"inspector {state['inspector']} -> {now['inspector']}")
            if effects:
                self.effects[click.modifier] += 1
                self.reported.append({"invariant": "modifier", "verdict": "informational",
                                      "click": click.label(), "state": self.shard,
                                      "variant": click.variant, "detail": "; ".join(effects)})

    def opener(self, click: Click, when: str = "") -> None:
        """What the driver's `xdg-open` was asked since the last look, one
        line a request, listed as informational under `opener`. The app waits
        for no opener, so the look comes after the click's last reading."""
        log = self.session.dirs["logs"] / "opened.log"
        lines = log.read_text(errors="replace").splitlines() if log.exists() else []
        asked = lines[self.opener_read:]
        self.opener_read = len(lines)
        self.opener_requests += len(asked)
        for request in asked:
            self.reported.append({"invariant": "opener", "verdict": "informational",
                                  "click": click.label(), "state": self.shard,
                                  "variant": click.variant,
                                  "detail": f"{when}xdg-open {request} (recorded, nothing started)"})

    def in_grid(self, click: Click, state: dict) -> bool:
        """A printed token's cell, a point the tree walk's plan marked in a
        dumped grid, or in a grid sweep a point below the top bar showing the
        consoles' learned background colour in the state's parked frame, or in
        a card state, whose scrim dims it, in the rest reading's (R84.1)."""
        if click.kind == "token" or click.plant == "shift-byte" or click.grid:
            return True
        if self.tree_walk:
            return False
        if self.on_token(click):
            return True
        rgb = self.learned.grid_rgb
        shown = self.rest if self.variant.card else state
        return (rgb is not None and click.y >= TOP_BAR
                and crop(shown["frame"], self.geometry[2], (click.x, click.y, 1, 1)) == rgb)

    def plant(self, click: Click, frame: bytes) -> None:
        """A planted click of the gate (PLANTS): what its invariant must
        report, its Escapes skipped. `hang` stops the app, which `one_click`
        continues after I1; `no-widget` acts at I2's typed sentinel, in
        `one_click`; `lost-session` stops the first console by its recorded
        PID; `sentinel-gone` erases the last console's row 1 by writing to
        that console's own terminal; `shift-byte` Shift-clicks the first
        printed token (`one_click` set its point) and appends one byte to the
        first console's probe log while the Shift is held; `stray-window`
        opens the Close console card;
        `menu` right-clicks the window's centre (G04's console: its context menu, one window more
        than the state's); `two-panels` opens Projects and shows Bookmarks'
        title strip at its place in an override-redirect image window, since
        the app shows one panel at a time (a second chord replaces the
        first)."""
        s = self.session
        if click.plant == "hang":
            s.app.send_signal(signal.SIGSTOP)
        elif click.plant == "no-widget":
            pass
        elif click.plant == "lost-session":
            if not self.consoles:
                raise AssertionError("the lost-session plant needs a console; the state has none")
            pid = self.consoles[0].pid
            driver._terminate([(pid, driver.start_time(pid))], lambda: None)
        elif click.plant == "sentinel-gone":
            if not self.consoles:
                raise AssertionError("the sentinel-gone plant needs a console; the state has none")
            with self.terminal(self.consoles[-1].pid) as fd:
                os.write(fd, b"\x1b7\x1b[1;1H\x1b[2K\x1b8")
        elif click.plant == "stray-window":
            s.key("ctrl+shift+w")
        elif click.plant == "menu":
            s.xdotool("mousemove", *self.root(click.x, click.y), "click", "3", settle=0.1)
        elif click.plant == "shift-byte":
            log = self.consoles[0].log

            def byte() -> None:
                with log.open("ab") as f:
                    f.write(b"x")
            self.press(click, frame, inside=byte)
        else:
            if not {"Projects", "Bookmarks"} <= set(self.learned.panels):
                raise AssertionError("the two-panels plant needs the Projects and Bookmarks "
                                     f"signatures; setup learned {list(self.learned.panels)}")
            overlay = self.overlay_window(*self.learned.panels["Bookmarks"])
            s.xdotool("windowactivate", "--sync", s.window, settle=0.2)
            s.key(PANELS["Projects"])
            time.sleep(0.6)
            s.xdotool("windowmap", "--sync", overlay, settle=0.1)
            self.overlay = overlay
        time.sleep(0.6)

    def overlay_window(self, strip: tuple[int, int, int, int], image: bytes) -> str:
        """An unmapped override-redirect window showing `image` at the
        window-relative `strip`: ImageMagick's `display`, started by the
        driver by PID, its window unmanaged before it is shown again."""
        s = self.session
        x, y, w, h = strip
        rx, ry = self.root(x, y)
        path = s.root / "plant-panel.ppm"
        path.write_bytes(b"P6\n%d %d\n255\n" % (w, h) + image)
        title = f"crawl-plant-{secrets.token_hex(3)}"
        s.processes.start(["display", "-borderwidth", "0", "-title", title,
                           "-geometry", f"+{rx}+{ry}", str(path)], s.env, s.dirs["logs"] / "plant.log")
        window = wait_for(lambda: s._x(["xdotool", "search", "--name", f"^{title}$"],
                                       check=False).stdout.split() or None,
                          timeout=10, what="the planted panel's window")[-1].decode()
        s.xdotool("windowunmap", "--sync", window, settle=0.2)
        s.xdotool("set_window", "--overrideredirect", "1", window, settle=0)
        s.xdotool("windowmove", "--sync", window, rx, ry, settle=0)
        return window

    def data_check(self, click: Click, state: dict, now: dict, after: dict,
                   destructive: bool) -> bool:
        """I6 (R37.1): a loss is a session of the state that ended or a
        sentinel line lost, unless the line is proved selected (`selected`;
        returns whether that proof clicked). A session the click adds is reported per click as
        informational; a sentinel line hidden with its pane and a reading the
        inspector state leaves unjudged are reported as undecided. A changed
        `workspace.json` key is undecided in a grid sweep, where the clicked
        control, and so the keys it saves, is unknown; in a tree walk it is
        judged against `saved_keys` of the control the dump names: a key it
        saves passes, any other is a finding, and a control with no entry
        leaves it undecided with that reason. Session PIDs are read right after
        the click, the sentinel lines after the Escapes, and the config at
        either (the app saves after the event, so a click's write may land
        only after the Escapes)."""
        rest = self.rest
        ended = state["session_pids"] - now["session_pids"]
        added = now["session_pids"] - state["session_pids"]
        same = [b["sentinel_lines"] for b in (state, rest) if b["inspector"] == after["inspector"]]
        sentinel = self.sentinel_verdict(after, same) if same else "unjudged"
        proof = self.selected(after, same) if sentinel == "lost" and not destructive else None
        if proof:
            self.highlighted.append(click.label())
            sentinel = None
        keys = next((config_diff(state["config"], r["config"]) for r in (after, now)
                     if r["config_sha256"] != state["config_sha256"]), [])
        details = []
        if ended or added:
            details.append(f"session PIDs {sorted(state['session_pids'])} -> "
                           f"{sorted(now['session_pids'])}")
        details += {"lost": ["a pane's sentinel line changed"],
                    "hidden": ["sentinel hidden by the clicked control (minimize/new workspace): "
                               "its calibration block shows nowhere and every session runs"],
                    "unjudged": ["the inspector state matches neither baseline: the sentinel "
                                 "lines are not judged"]}.get(sentinel, [])
        allowed = saved_keys(click.target) if keys and click.target else None
        stray = [k for k in keys if not saves(allowed, k)] if allowed is not None else []
        if stray:
            details.append(f"workspace.json changed at {', '.join(stray)}, which "
                           f"{click.target} does not save (saved_keys)")
        elif keys and allowed is None:
            details.append("workspace.json changed at " + ", ".join(keys) + (
                f" (the named control {click.target} has no saved_keys entry)"
                if click.target else ""))
        detail = "; ".join(details)
        if destructive:
            # Masked by the card's window: a confirm button may end a session by design.
            self.check("I6", click, Undecided("inside the confirmation card (its buttons are not "
                                              "told apart without the dumper)"
                                              + (": " + detail if detail else "")))
        elif ended or (sentinel == "lost" and not added) or stray:
            self.check("I6", click, detail)
        elif added:
            self.unjudged("I6", "informational", click,
                          "the click added a session and ended none: " + detail)
        elif detail:
            self.check("I6", click, Undecided(detail))
        else:
            self.check("I6", click, None)
        return proof is not None

    def selected(self, after: dict, baselines: list[list]) -> bool | None:
        """Whether the sentinel lines that read lost show a selected word
        (R84.4); None, with no click sent, when they cannot be paired with the
        baseline's missing lines. For each pane whose strip is no baseline's:
        a plain click on the blank row under its calibration block must bring
        a missing baseline strip back, and then a double-click on the word
        must bring back the strip that read lost, both exactly. The first
        alone would pass a line hidden by something the click closes. The lost lines are
        drift in every case, so the reset that follows clears the selection."""
        s, width = self.session, self.geometry[2]

        def strips(frame: bytes) -> dict[tuple[int, int, int, int], bytes]:
            wide = [b for b in blocks(frame, width, BLOCK_RGB) if b[2] > b[3] and b[1] >= b[3]]
            return {(x, y, w, h): crop(frame, width, (x, y - h, int(w / BLOCK_CELLS * 6), h))
                    for x, y, w, h in wide}
        shown = strips(after["frame"])
        lines = min(([line for line in b if line is not None and line not in shown.values()]
                     for b in baselines), key=len)
        lost = {block: strip for block, strip in shown.items()
                if not any(strip in b for b in baselines)}
        if not lost or len(lost) != len(lines):
            return None
        for block, strip in lost.items():
            x, y, w, h = block
            s.xdotool("mousemove", *self.root(x + w // 2, y + h + h // 2), "click", "1", settle=0.3)
            cleared = strips(self.parked_frame_with_width()[0]).get(block)
            if cleared not in lines:
                return False
            s.xdotool("mousemove", *self.root(x + w // 4, y - h // 2), "click", *BUTTONS["2"],
                      settle=0.3)
            if strips(self.parked_frame_with_width()[0]).get(block) != strip:
                return False
        return True

    def sentinel_verdict(self, after: dict, baselines: list[list]) -> str | None:
        """The sentinel lines after the Escapes against the baselines with the
        same inspector state: None when every line shows, at its place or
        above its calibration block wherever a reflow moved it (the sidebar,
        a split); "hidden" when no more lines are missing than panes whose
        block shows nowhere (a minimize, a new empty workspace); "lost"
        otherwise, a line gone from a pane that still shows."""
        if after["sentinel_lines"] in baselines:
            return None
        frame, width = after["frame"], self.geometry[2]
        wide = [b for b in blocks(frame, width, BLOCK_RGB) if b[2] > b[3]]
        shown = {crop(frame, width, (x, y - h, int(w / BLOCK_CELLS * 6), h))
                 for x, y, w, h in wide if y >= h}
        verdict = "lost"
        for lines in baselines:
            expected = [line for line in lines if line is not None]
            missing = sum(1 for line in expected if line not in shown)
            if not missing:
                return None
            if missing <= len(expected) - len(wide):
                verdict = "hidden"
        return verdict

    def another_page(self, click: Click, state: dict, met: dict) -> bool:
        """A double-click of a grid sweep in the sidebar's column while the
        reading before the click (`met`) shows other pixels there than the
        state's: a page an earlier click opened, which the fingerprint does
        not hold (R84.5)."""
        if self.tree_walk or click.button != "2":
            return False
        saved = (json.loads(state["config"] or "{}").get("appearance") or {}).get("sidebar") or {}
        x, y, w, h = SIDEBAR_COLUMN
        column = (x, y, SIDEBAR_RAIL if saved.get("collapsed") else w,
                  min(h, self.geometry[3] - y))
        width = self.geometry[2]
        return (click.x < column[2] and y <= click.y < y + column[3]
                and crop(met["frame"], width, column) != crop(state["frame"], width, column))

    def inspector_verdict(self, click: Click, state: dict, met: dict,
                          now: dict) -> str | Undecided | None:
        """I8 from the toggle's face after the click. Undecided where the face
        cannot be read (no two faces learned, or a scrim, the card's, reads
        "neither"; the state's own reading falls back to the rest's) and for
        an inspector control by design: a printed reference (it opens the
        inspector), the toggle itself, or, with the inspector open, one of
        its controls. A tree walk knows those by the dump's names (the top
        bar's RightInspector, the controls under `inspector`); a grid sweep
        has no dumper, so the column is the bound and I8 in G21 judges only
        clicks outside it. A double-click on another sidebar page than the
        state's is undecided too (`another_page`), before the outcome is
        read."""
        if not self.learned.inspector:
            return Undecided("the inspector toggle's face is not readable in this state "
                             "(see the setup notes)")
        x, y, w, h = self.box(INSPECTOR_TOGGLE)
        cx, cy, cw, ch = self.box(INSPECTOR_COLUMN)
        named = click.target or ""
        control = ("a printed reference" if click.kind == "token" or self.on_token(click) else
                   "the inspector's toggle" if named == "top_bar::Item::RightInspector" or (
                       not self.tree_walk and x <= click.x < x + w and y <= click.y < y + h) else
                   f"the inspector's {named}" if named.startswith("inspector") else
                   "the open inspector's column" if not self.tree_walk
                   and state["inspector"] == "toggled"
                   and cx <= click.x < cx + cw and cy <= click.y < cy + ch else None)
        if control:
            return Undecided(f"a click on {control}, an inspector control by design")
        if self.another_page(click, state, met):
            return Undecided("the sidebar shows another page; a record there opens its document "
                             "by design")
        decided = ("now", "toggled")
        was = next((b["inspector"] for b in (state, self.rest) if b["inspector"] in decided), None)
        if was is None or now["inspector"] not in decided:
            return Undecided(f"the toggle's face reads {now['inspector']} after the click and "
                             f"{state['inspector']} in the state: covered, not readable")
        return None if now["inspector"] == was else \
            f"the inspector changed from {was} to {now['inspector']}"

    def on_token(self, click: Click) -> bool:
        """A grid click on a printed reference token's cells."""
        return any(x <= click.x < x + w and y <= click.y < y + h
                   for x, y, w, h in self.learned.token_boxes)

    def sentinel_key(self) -> str | None:
        """I2 proxy: a typed `z` lands in exactly one place, a probe log or a
        repainted window region; a field that took it gets a BackSpace."""
        before_logs = self.logs()
        before, width = self.window_frame()
        self.session.type("z")
        time.sleep(0.3)
        after, _ = self.window_frame()
        consoles = sum(1 for b, a in zip(before_logs, self.logs()) if a != b)
        field = changed_box(before, after, width)
        if field is not None:
            self.session.key("BackSpace")
        places = consoles + (1 if field else 0)
        if places == 1:
            return None
        if places == 0:
            return "a typed sentinel landed nowhere: the keyboard is on no widget"
        return (f"a typed sentinel landed in {places} places "
                f"({consoles} console(s), window region {field})")

    def inside_card(self, click: Click) -> bool:
        """The destructive mask: the click lies in the card's own window, as
        the state's entry reading found it (`read_card`), never its scrim."""
        x, y, w, h = self.card
        return x <= click.x < x + w and y <= click.y < y + h

    # -- results

    def check(self, invariant: str, click: Click, verdict: str | Undecided | None) -> None:
        """One invariant's verdict on a click: None passes, a text is a
        violation (a finding with its screenshot), Undecided is reported."""
        if isinstance(verdict, Undecided):
            self.unjudged(invariant, "undecided", click, verdict.reason)
            return
        for counts in self.tallies(click):
            counts["judged"][invariant] += 1
        if verdict is None:
            return
        for counts in self.tallies(click):
            counts["violated"][invariant] += 1
        self.finding(invariant, click, verdict)

    def finding(self, invariant: str, click: Click, verdict: str) -> None:
        """A violation, listed with its click, its screenshot and the clicks it
        followed (R92.3)."""
        finding = {"invariant": invariant, "click": click.label(), "detail": verdict,
                   "state": self.shard, "variant": click.variant, "plant": click.plant,
                   "consoles": [c.pid for c in self.consoles],
                   "clicks_since_entry": list(self.since_entry)}
        if invariant == "I2":
            finding["suspects"] = list(self.since_keyboard)
        if self.shots < MAX_SHOTS:
            self.shots += 1
            path = self.out / f"{len(self.findings) + 1:04d}-{invariant}-{click.index}.png"
            try:
                self.session.screenshot(path)
                finding["screenshot"] = str(path)
            except (subprocess.SubprocessError, OSError) as failed:
                finding["screenshot"] = f"failed: {failed}"
        else:
            finding["screenshot"] = f"not taken: the run's {MAX_SHOTS} screenshots are used"
        self.findings.append(finding)

    def unjudged(self, invariant: str, verdict: str, click: Click, detail: str) -> None:
        """A click an invariant reports without judging it: `undecided` (never
        a pass) or `informational` (an effect the contract does not count as
        a loss), counted per invariant and listed with its click, state and
        reason, every one (the register classifies them one by one)."""
        for counts in self.tallies(click):
            counts[verdict][invariant] += 1
        self.reported.append({"invariant": invariant, "verdict": verdict, "click": click.label(),
                              "state": self.shard, "variant": click.variant, "detail": detail})

    def tallies(self, click: Click) -> tuple[dict, dict]:
        """The click's variant row and its modifier row."""
        return self.counts[click.variant], self.by_modifier[click.modifier or "none"]

    def reset(self, variant: Variant) -> None:
        """Drift: stop the app and its consoles by their recorded PIDs, put
        the config dir saved before setup back, start the app, set up again."""
        s = self.session
        self.resets += 1
        began = time.monotonic()
        shells = [(pid, driver.start_time(pid)) for pid in self.session_pids()]
        record = next((r for r in s.processes.children if r[0] is s.app), None)
        if record is None:
            raise AssertionError("reset: the app is not in the driver's process ledger "
                                 "(Processes.children): it cannot be stopped by its recorded PID; "
                                 "stopping")
        driver._terminate([(record[0].pid, record[1])], record[0].poll)
        driver._terminate([(pid, t) for pid, t in shells if t], lambda: None)
        config = s.dirs["config"]
        shutil.rmtree(config)
        shutil.copytree(self.saved, config)
        config.chmod(0o700)
        for log in s.home.glob("crawl-*.log"):
            log.unlink()
        s._start_app()
        self.set_up(variant, None)
        self.setup_seconds += time.monotonic() - began

    def report(self) -> dict:
        """The run's report. `counts` per variant and `totals` hold, per
        invariant, the clicks judged (passed + violated), violated,
        undecided, informational and not judged (the invariant did not apply
        to the click); the four besides `violated` add up to the clicks."""
        def table(rows: list[dict]) -> dict:
            out = {"clicks": sum(r["clicks"] for r in rows)}
            for verdict in self.VERDICTS:
                out[verdict] = {i: sum(r[verdict][i] for r in rows) for i in self.INVARIANTS}
            out["not_judged"] = {i: out["clicks"] - sum(out[v][i] for v in self.VERDICTS
                                                        if v != "violated")
                                 for i in self.INVARIANTS}
            return out
        totals = table(list(self.counts.values()))
        plants = {name: {"invariant": PLANTS[name][0], "how": PLANTS[name][1], "reported": any(
            f["plant"] == name and f["invariant"] == PLANTS[name][0] for f in self.findings)}
            for name in self.request["plants"] if name in PLANTS}
        part_claim = self.i9_in_part()
        na = self.excluded if self.agreed else {}   # never on a reading that disagreed (§7.7)
        na = {**na, **part_claim}
        # The part's own claim (R78.4), counted apart from the plan it was
        # decided on; a shard's R72.2 exclusion still counts what it judges.
        claimed_wrongly = ["I9: claimed not applicable in this part while it sent "
                           f"{self.grid_shifts_sent} Shift click(s) in a console's grid and "
                           f"judged {totals['judged']['I9']} I9 click(s)"]\
            if part_claim and (self.grid_shifts_sent or totals["judged"]["I9"]) else []
        complete = self.stopped_by is None and not self.errors and not claimed_wrongly
        return {
            "shard": self.shard, "variants": [v.name for v in self.variants],
            "size": self.request["size"], "part": "%d/%d" % tuple(self.request["part"]),
            "seed": self.request["seed"], "binary": self.request["binary"],
            "mode": "tree walk" if self.tree_walk else "grid sweep",
            "clicks": self.clicks, "planned": self.planned, "complete": complete,
            "interrupted": self.interrupted,
            "stopped_by": self.stopped_by, "resets": self.resets, "reentries": self.reentries,
            "replays": self.replays, "replay_i1": self.replay_i1,
            "highlighted": self.highlighted,
            "failed_reentries": self.failed_reentries,
            "placement_repairs": self.placement_repairs,
            "seconds": round(time.monotonic() - self.started, 1),
            "setup_seconds": round(self.setup_seconds, 1),
            "counts": {name: table([c]) for name, c in self.counts.items()}, "totals": totals,
            "by_modifier": {m: table([c]) for m, c in self.by_modifier.items()},
            "modifier_effects": self.effects,
            "opener_requests": self.opener_requests,
            "not_applicable": na,
            "token_placement": self.placements,
            "judged_on_no_click": [i for i in self.INVARIANTS
                                   if not totals["judged"][i] and i not in na],
            "findings": self.findings,
            "reported": self.reported, "drifts": self.drifts, "hover_points": self.hover,
            "press_only_points": self.press_only,
            "learned": getattr(self, "learned", Learned()).notes,
            "plants": plants,
            "absent": [
                *(["(b) grid sweep: a tree walk clicks the dumped rectangles instead"]
                  if self.tree_walk else
                  ["(a) tree walk: run with --tree-walk on a --features geometry-dump build"]),
                *(["I9 (grid sweep): a console grid is known by a printed token or the "
                   "consoles' background colour at the point; a grid point showing other "
                   "pixels is undecided"] if not self.tree_walk else []),
                "hover/press maps not matched to catalog rows: needs the dumper's rectangles",
                "destructive targets masked by the card's window, not its buttons' rectangles",
                "cursor-shape hover changes and slow tooltips: not observable by pixels",
                "I3: only the three learned panels, by their title strips; a panel under "
                "another's title is not seen",
                "I7: in-window surfaces (a popover, an inline menu or card drawn in the main "
                "window) are not recognised; only a new app window or a learned panel is",
                "what the system's opener would show: the driver's xdg-open records the request "
                "and starts nothing",
                "a program started some other way that shows no managed window",
                "the GTK file chooser's 'Open With File Manager' and 'Visit File' context-menu "
                "entries: they start a program without xdg-open, past the driver's stub, and "
                "nothing in the harness clicks them",
            ],
            "coverage": COVERAGE,
            "console_shift_clicks": self.console_shifts,
            "errors": self.errors + claimed_wrongly,
        }


def write_report(out: Path, report: dict) -> None:
    (out / "report.json").write_text(json.dumps(report, indent=2, default=list) + "\n")
    status = ("complete" if report["complete"] else report["interrupted"] or
              "INCOMPLETE: " + str(report["stopped_by"] or report["errors"]))
    lines = [f"crawl {report['shard']} {report['mode']} ({', '.join(report['variants'])}) size {report['size']} "
             f"part {report['part']} seed {report['seed']}",
             f"binary {report['binary']}",
             f"clicks {report['clicks']} of {report['planned']} planned; {status}; "
             f"{report['resets']} drift resets, {report['reentries']} state re-entries, "
             f"{report['replays']} I7 replays, {len(report['placement_repairs'])} "
             "placement repairs; "
             f"{report['seconds']} s, of which setup and "
             f"resets {report['setup_seconds']} s",
             "judged = passed + violated; not judged = the invariant did not apply to the click"]
    tables = [("all variants", report["totals"])]
    if len(report["counts"]) > 1:
        tables = [*report["counts"].items(), *tables]
    tables += [(f"modifier {m}", t) for m, t in report["by_modifier"].items()]
    for title, t in tables:
        lines += [f"{title}: {t['clicks']} clicks",
                  "invariant  judged  violated  undecided  informational  not-judged"]
        for name in Crawl.INVARIANTS:
            na = "  NOT APPLICABLE" if name in report["not_applicable"] else ""
            lines.append(f"{name:9}  {t['judged'][name]:6}  {t['violated'][name]:8}  "
                         f"{t['undecided'][name]:9}  {t['informational'][name]:13}  "
                         f"{t['not_judged'][name]:10}{na}")
    for name, reason in report["not_applicable"].items():
        lines.append(f"not applicable: {name} in {report['shard']}: {reason} "
                     f"({report['totals']['undecided'][name]} undecided clicks listed)")
    lines.append("Ctrl and Alt clicks with an effect, listed as informational under `modifier`: "
                 + ", ".join(f"{m} {n}" for m, n in report["modifier_effects"].items() if m != "shift"))
    lines.append("requests to the system's opener, recorded by the driver's xdg-open and listed as "
                 f"informational under `opener`: {report['opener_requests']}")
    lines.append("I1 on the replays, outside the totals: " + ", ".join(
        f"{name} {n}" for name, n in report["replay_i1"].items()))
    lines.append(f"sentinel lines proved selected, not lost: highlighted {len(report['highlighted'])}"
                 + "".join(f"; {label}" for label in report["highlighted"]))
    if report["judged_on_no_click"]:
        lines.append(f"JUDGED ON NO CLICK: {', '.join(report['judged_on_no_click'])} "
                     "(a complete run fails on it)")
    for name, plant in report["plants"].items():
        lines.append(f"plant {name} reported by {plant['invariant']}: {plant['reported']} "
                     f"({plant['how']})")
    lines.append(f"hover-reactive points {len(report['hover_points'])}; "
                 f"press-only points {len(report['press_only_points'])}")
    for repair in report["placement_repairs"]:
        lines.append(f"placement repaired: client at {tuple(repair['found'])}, put back to "
                     f"{tuple(repair['expected'])}; the click before the reset: "
                     f"{repair['click']}; {repair['screenshot']}; xprop {repair['xprop']}")
    lines.append("re-entries that did not reach the state (CRAWL_REENTRY_MISSES_THE_STATE), each "
                 f"reset: {len(report['failed_reentries'])}")
    for missed in report["failed_reentries"]:
        lines.append(f"failed re-entry after {missed['click']}: {missed['keys']} differ "
                     f"[{missed['screenshot']}]")
    for name, placement in report["token_placement"].items():
        lines.append(f"token clicks of {name}: {placement}")
    for note in report["learned"]:
        lines.append(f"setup: {note}")
    for f in report["findings"]:
        lines.append(f"{f['invariant']}: {f['click']}: {f['detail']}"
                     + (f" [{f['screenshot']}]" if f.get("screenshot") else ""))
        for key, since in (("suspects", "the keyboard was last known good"),
                           ("clicks_since_entry", "the state was last entered")):
            if key in f:
                lines.append(f"  {len(f[key])} click(s) since {since}, the last ten: "
                             + "; ".join(f[key][-10:]))
    for r in report["reported"]:
        lines.append(f"{r['invariant']} {r['verdict']}: {r['click']}: {r['detail']}")
    for item in report["absent"]:
        lines.append(f"absent: {item}")
    lines.append(f"COVERAGE: {report['coverage']}")
    (out / "report.txt").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))


# ---------------------------------------------------------------- scenario

class CrawlCase(unittest.TestCase):
    """One crawl request, run as a scenario of the driver. It fails on any
    invariant violation, on a budget cut (an incomplete shard is not a pass),
    on an invariant a complete run judged on no click, and, for a planted
    run, unless every plant was reported by its invariant (`placement`: by a
    placement repair)."""

    request: dict = {}
    longMessage = False

    def test_crawl(self):
        if not self.request:    # loaded as `crawl` itself, not as `crawl.run_<id>`
            self.fail("start the crawl with crawl.py --binary ... --shard ...; it writes the "
                      "request this scenario runs")
        out = RUNS / self.request["run"]
        crawl = Crawl(self.request, out)
        try:
            report = crawl.run()
        except BaseException as failed:
            # A failure, the driver's SIGTERM or SIGINT (a KeyboardInterrupt:
            # the command line's timeout, an operator) or an exit: the partial
            # report is written, marked, and the run ends as it would have.
            crawl.errors.append(f"{type(failed).__name__}: {failed}")
            if not isinstance(failed, Exception):
                crawl.interrupted = f"INTERRUPTED by {type(failed).__name__}: {failed}"
            write_report(out, crawl.report())
            raise
        write_report(out, report)
        # A plant of PLANTS passes when its invariant reports it; the opt-in
        # plants (`exclusion`, `part-exemption`, `card-gone`, `foreign-program`) must fail
        # the shard as below.
        if report["plants"]:
            missed = [name for name, plant in report["plants"].items() if not plant["reported"]]
            self.assertEqual(missed, [], f"plants not reported by their invariant; see "
                                         f"{out / 'report.txt'}")
            return
        problems = []
        if PLACEMENT_PLANT in self.request["plants"] and not report["placement_repairs"]:
            problems.append(f"the plant {PLACEMENT_PLANT} is reported by no placement repair")
        if sum(report["totals"]["violated"].values()) or report["findings"]:
            problems.append(f"invariant violations {report['totals']['violated']}; "
                            f"{len(report['findings'])} findings")
        if not report["complete"]:
            problems.append(f"the shard is incomplete: {report['stopped_by']}")
        elif report["judged_on_no_click"]:
            problems.append(f"judged on no click: {report['judged_on_no_click']}")
        self.assertEqual(problems, [], f"see {out / 'report.txt'}")


def __getattr__(name: str):
    """`crawl.run_<id>`: the scenario the command line wrote a request for."""
    if name.startswith("run_"):
        request = json.loads((RUNS / name[4:] / "request.json").read_text())
        return type(name, (CrawlCase,), {"request": request})
    raise AttributeError(name)


# ------------------------------------------------------------ command line

def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="crawl.py", description=__doc__.split("\n\n")[0])
    parser.add_argument("--binary", required=True)
    parser.add_argument("--shard", required=True, choices=sorted(SHARDS))
    parser.add_argument("--size", default="1440x900", choices=sorted(SIZES))
    parser.add_argument("--part", default=None)
    parser.add_argument("--max-clicks", type=int, default=5000)
    parser.add_argument("--max-seconds", type=int, default=3600)
    parser.add_argument("--seed", type=int, default=None)
    parser.add_argument("--plant", choices=("all", EXCLUSION_PLANT, PART_EXEMPTION_PLANT,
                                            CARD_GONE_PLANT, PLACEMENT_PLANT, FOREIGN_PLANT,
                                            *PLANTS),
                        default=None,
                        help="the planted gate: `all` runs every plant, in order; "
                             f"`{EXCLUSION_PLANT}` the planted exclusion disagreement; "
                             f"`{PART_EXEMPTION_PLANT}` I9 claimed not applicable in the part; "
                             f"`{CARD_GONE_PLANT}` the card answered before a card state's "
                             f"entry reading; `{PLACEMENT_PLANT}` the window placed elsewhere "
                             f"before the first setup; `{FOREIGN_PLANT}` another program's "
                             "window over the state")
    parser.add_argument("--tree-walk", action="store_true")
    args = parser.parse_args(argv)
    driver.refuse_desktop(os.environ)
    slices = (SLICES.get(args.shard) if args.size == "1440x900" and not args.plant
              and not args.tree_walk else None)
    if slices and args.part is None:
        parser.error(f"{args.shard} runs as {slices} slices (SPEC-0002 §5 Cost): give "
                     f"--part K/{slices}")
    part, _, parts = (args.part or "1/1").partition("/")
    if not (part.isdigit() and parts.isdigit() and 1 <= int(part) <= int(parts)):
        parser.error("--part takes K/N with 1 <= K <= N")
    if slices and int(parts) != slices:
        parser.error(f"{args.shard} runs as {slices} slices (SPEC-0002 §5 Cost), not {parts}")
    if not os.path.isabs(args.binary):
        parser.error("--binary takes an absolute path")
    if int(parts) > 1 and args.seed is None:
        parser.error(f"--part {part}/{parts} needs --seed: every part of a shard takes the same "
                     "seed, or the parts overlap and leave points unclicked")
    seed = args.seed if args.seed is not None else secrets.randbelow(2 ** 31)
    run = (f"{args.shard}_{time.strftime('%Y%m%dT%H%M%SZ', time.gmtime())}_"
           f"{secrets.token_hex(2)}")
    out = RUNS / run
    out.mkdir(parents=True, mode=0o700)
    plants = list(PLANTS) if args.plant == "all" else [args.plant] if args.plant else []
    request = {"run": run, "shard": args.shard, "size": args.size,
               "part": [int(part), int(parts)], "max_clicks": args.max_clicks,
               "max_seconds": args.max_seconds, "seed": seed, "plants": plants,
               "binary": args.binary, "tree_walk": args.tree_walk}
    (out / "request.json").write_text(json.dumps(request, indent=2) + "\n")
    print(f"crawl: run {run}, seed {seed}, output {out}", file=sys.stderr)
    child = subprocess.Popen([str(SCRIPT), args.binary, f"crawl.run_{run}"])

    def interrupted(signum, frame):
        raise KeyboardInterrupt(f"signal {signum}")
    for sig in (signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, interrupted)
    try:
        return child.wait(timeout=args.max_seconds + SETUP_MARGIN)
    except subprocess.TimeoutExpired:
        print(f"crawl: the run outlived {args.max_seconds + SETUP_MARGIN} s; stopping the "
              f"driver script by its PID {child.pid}", file=sys.stderr)
        child.send_signal(signal.SIGTERM)
        try:
            child.wait(timeout=60)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait()
        return 124
    except KeyboardInterrupt:
        # The script's trap turns its SIGTERM into the driver's teardown.
        child.send_signal(signal.SIGTERM)
        child.wait()
        return 130


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
