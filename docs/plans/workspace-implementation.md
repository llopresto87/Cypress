# CYPRESS Workspace implementation record

## Resume handoff — current as of 2026-12-08

**State: working, experimental, not release-accepted.** The native application
runs on Linux, macOS and Windows and ships as committed binaries for five
targets. Interactive use of a launched window has been seen on macOS and, from a
source build, on Linux (X11 through Xwayland). This seed checkout has no
`docs/graph/`; this record is the continuity home. No plant graph was created
and this is not a completed canonize or release.

- Start here: read this handoff, its "Known gaps and open items" list, the dated
  entries at the end of this record,
  [the native guide](../../workspace/experiments/terminal-stack/README.md),
  [development instructions](../../workspace/DEVELOPMENT.md), and
  [the seed instructions](../../CLAUDE.md). The full original product request
  is not in this repository; obtain it from the owner if its detailed
  acceptance clauses are needed. Do not equate this record with the complete
  request.
- Where the work lives: branch `gui_beta`, through the head named in the session baton
  (the baton also says what is pending). Its paths are `workspace/`, this record,
  `docs/specs/SPEC-0027-cycle-export.md`, `docs/decisions/adr-0038-*`,
  `docs/plans/grill-cycle-export.md`, `tools/cycle-export.py` and
  `.github/workflows/workspace-native.yml`. The untracked
  `docs/plans/grill-7.30.0-release-documentation.md` and
  `docs/specs/SPEC-0006-release-documentation.md` belong to other work;
  preserve them. Other listed Git worktrees are not part of this task. Do not
  run blanket clean/reset operations or delete user files.
- The owner said: “use the sibling plants to test that the UI
  actually reads the plant surfaces correctly, but STRICT READONLY access to
  those folders”. The actual sibling roots are
  `<home>/<first-plant>` and `<home>/<second-plant>`
  (called the first plant and the second plant in this record).
  Treat both as strictly read-only: no project scripts or shells there, no
  writes, private-content logs or captures. Use disposable synthetic roots and
  private HOME for processes and interface tests.
- The owner said “do larger implementation batches before testing” and
  “deprioritize accessibility and defer it to after completing any and all
  other items”. On 2026-12-07 the owner made accessibility the last job and
  gated it behind an explicit go; nothing on it starts without that go.
  Preserve existing accessibility meanwhile. The owner permits guarded mouse
  and keyboard tests but also uses the host: verify the owned window is
  foreground and stop on interference. The owner requested consistent
  window/button themes, adaptive high-DPI layouts including 1080p, 3440×1440 and
  an M2 13-inch host, and direct terminal identifier clicks that open the
  actual owning record in the right reader without a second interaction or seed
  modification.
- Owner decisions of 2026-12-07 (each recorded with its evidence in the dated
  entries below): the project is OS agnostic; it is a drop-in tenant, so a
  clone runs a committed binary with nothing installed; committed binaries per
  target (Linux x86_64 and aarch64, macOS Apple Silicon, Windows x86_64; the
  owner does not care about macOS Intel, which was built anyway); the Linux
  floor is Debian 12 and Ubuntu 24.04, Wayland first with X11 fallback, Pango
  and Cairo expected on a desktop; pushing and subagents are authorized.
- Product code is `workspace/experiments/terminal-stack/` (Rust, FLTK
  1.5.23, Alacritty terminal 0.25.1, portable-pty 0.9.0); the Iced root
  workspace is a separate fixture. Registered projects, independent PTYs,
  recursive panes, contextual inspection, bounded source reading and search,
  authored projections, a live project watcher (kqueue-style on macOS, inotify
  on Linux, `ReadDirectoryChangesW` on Windows), paste and copy, and a Cycle
  readiness view over the seed's data-only export are implemented. Read the
  guide and the dated entries for exact behavior and limits. Neither Quick nor
  Casa was modified by this work.
- Tests and binaries: the current counts, the CI state and the run the five
  committed binaries came from are in the session baton below, which is the
  single home for them (a count or a run id in two places goes stale in one). The
  CI workflow builds and tests Linux x86_64 and aarch64, Windows (cross-built, run
  on a Windows runner), macOS Apple Silicon and macOS Intel. The committed
  binaries live in `workspace/bin/<os>-<cpu>/` (SHA-256 file and `NOTICES.md`
  beside each; Linux also `lib/`), launched by `workspace/cypress-workspace`
  (`.cmd` on Windows); a binary is stale whenever the source or one of the three
  embedded seed files changes after it was built. The full seed gate
  `bash tests/run.sh` has not been run for this work as a whole; its only known
  failure is `seed-lint` on the untracked `SPEC-0006` draft, which is not part
  of it. An older local archive named in earlier entries is a snapshot of an
  earlier source, not a release.
- First resume action: `git status --short`, then read this handoff and the
  newest entries; inspect current source before editing. Verify CI for the head
  commit before rebuilding the binaries. Preserve the seed/plant boundary. Use
  disposable plants and a private HOME for any run; report inconclusive results
  honestly.

### Session baton — state at 2026-12-08 (read this first)

State at 2026-12-08 (after the host reboot; `main` and `gui_beta` carry the same work,
`main` possibly one bot commit ahead, then `git merge --ff-only origin/main` on
`gui_beta`): `cargo test --offline --locked` in `workspace/experiments/terminal-stack/`
gives 884 passed, 54 ignored (the ignored tests need a display, a PTY outside the macOS
sandbox, or real plants; run display tests only on a private Xvfb with `WAYLAND_DISPLAY`
unset); CI was green on all six workspace jobs. The five committed binaries under
`workspace/bin/` are refreshed by CI on `main`, one bot commit per refresh, and
`workspace/bin/BUILT-FROM.txt` is the single home of which source commit and which run
they came from (a run id written here would go stale). The seed gate fails locally only
on the untracked `SPEC-0006` draft, which is not this work's; in CI a push runs the
quick gate (`tests/run.sh --changed`, Linux) and the full sharded gate on Linux and
macOS runs nightly and on demand (`gate.yml`), because GitHub often has no macOS runner
to give. On 2026-12-08 `main` was fast-forwarded to `gui_beta` by the owner's go; every
finished agent worktree was audited first and none held unpushed work.

What exists now, by area (details are in the dated entries and in
`workspace/DEVELOPMENT.md`):

- Interface: the owner's visual reference (`workspace/design/visual-reference-v2/`)
  is implemented across the top bar, status bar, pane cards and headers, sidebar
  (nav, drill pages with file-name-only rows, rail, drag-resizable edge, persisted
  page), document inspector (Rendered, Source, Outline, Tables, find, resume,
  per-project document tracking), Projects launcher, launch card, Settings, popup
  menus, tooltips and confirmation cards. Six Opus reviews found nothing major
  after four fix passes; the owner confirmed the interface "is behaving as
  expected" on 2026-12-08.
- Themes: Dark, Light and High contrast (absolute black, white text, cyan
  selection) cycle from the sun button and are chosen in Settings. Any colour of
  the interface (surface, text, accent, link) and of the terminal palette
  (background, foreground, cursor, selection, link, 16 ANSI) can be set freely:
  contrast is advisory only and never refuses; `CYPRESS_WORKSPACE_RESET_COLORS=1`
  clears saved colours at start. The terminal palette is separate; "Cypress
  default" is the reference palette. The terminal paints true black correctly
  (FLTK colour 0 is the foreground, so black goes through `theme::color`).
- Terminals and panes: plain terminals (home folder, no project, no number in the
  title, no reference detection at all), project consoles (numbered), Split that
  follows the console kind, rename by clicking the title (`01  text project`;
  persisted as `layout.titles`), minimize to the status bar dock (Ctrl+Shift+D;
  `layout.minimized`), move panes by header drag with drop zones, by the layout
  menu's Move entries, and by the Arrange bar (F6). The bars keep the last project
  when a plain terminal is selected; the right bar never hides on a terminal click
  by default; selecting a console of another project switches the inspector to
  that project's own last document (or blank).
- References in terminals: ADR/SPEC references, owner-record paths and now plain
  project file paths (existing regular files inside the project, `file:line`,
  wrapped across rows) open in the inspector; plain click opens and still reaches
  the program, Shift+click opens alone.
- Performance: the Pi 4 passes added the row-buffer painter, row signatures and
  partial repaint, scroll blitting, the repaint throttle, the `--bench` suite with
  committed budgets, and dropped the glyph tile cache after measuring. There is
  no GPU path: drawing is CPU Cairo/Pango. A deep CPU-and-wakeup pass on the Pi is
  running (Opus, fluidity must not regress).
- Platforms: Windows is a GUI-subsystem exe with no console window (command-line
  modes attach to the parent console); Linux binaries bundle the three X11 client
  libraries beside them for minimal Wayland desktops; macOS tests that build
  widgets are ignored on worker threads (Cocoa forbids it).
- Library corpus: the research for this work lives in `library-corpus/`
  (`language/rust`, `crates/*`, `platform/*`); `tools/corpus-match.py` now reads
  `Cargo.toml` and `Cargo.lock`.

- Shells and starting: consoles default to bash (PATH, then the usual places; `sh` only
  as a last resort) on Linux and macOS and to PowerShell (`pwsh`, then Windows PowerShell,
  then `cmd`) on Windows; a plain terminal still honours `SHELL`. Start console on a
  restored stopped project pane starts the shell directly in the project's folder (no
  launch card); a restored plain terminal restarts in its saved folder or home.
- Bookmarks (Ctrl+Shift+B): reopen plain terminals in folders that have no plant; added
  with a chooser, from a terminal's current folder, or recorded when one closes
  (`bookmarks` in `workspace.json`, `layout.cwds` for restored terminals).
- The owner's own commit `81bb936` brought row repaint to macOS and Windows (measured on an
  Apple M2) and a cheaper pane-header drawing path; its Linux fixtures and the Pi run are
  recorded below. A stray Escape no longer closes the window.
- Binaries and CI: the refresh job (`publish-binaries` in `workspace-native.yml`) is live;
  its first run made commit `1986b1c`. A `publish-dry-run` runs on every `gui_beta` push.

Owner rules and decisions (in the owner's words where quoted), consolidated:

- Follow the visual reference and adapt the UI to it, but keep the mechanisms
  that work and reattach them ("what can be edited instead of rewritten should
  be"); where the new UI exists, delete the old UI. Never add or remove interface
  scaling: the app follows what the OS gives it.
- Theming means changing main palette colours, with the interface theme and the
  terminal palette as separate settings and no theme files; the owner asked for
  no limits on the colours that can be chosen. High contrast is a colour theme
  only: it does not copy another product's look.
- The sidebar page changes only when Back is clicked and stays through a
  collapse; the bars keep their last project until another project is opened;
  the right bar must not appear or disappear on its own, because it resizes the
  terminals ("sudden terminal resizing"). Clicking a reference in terminal output
  must open it ("it's the whole point"). Plain terminals show no number and run
  no plant file detection.
- Accessibility is the last job and starts only on the owner's explicit go; keep
  what exists compiling and passing.
- Real plants of the owner are tested read-only, with an explicit read-only
  instruction in every prompt typed into an agent program; they are private and
  are not named here.
- Never open a window on the owner's desktop on the assistant's own initiative
  ("don't open a window"); private virtual displays are fine; offer screenshots
  or artifacts instead.
- Use Sonnet agents by default; Opus only when the owner asks or the problem is
  really hard. Pushing and subagents are authorized. No AI attribution lines in
  commits (identity `l.lopresto.87@gmail.com`).
- Reference corpora are brought in whole; relevance is an instruction to the
  reading agent, never a filter on what lands on disk (a seed-level rule that is
  not yet written into a seed node: see the pending list).

- Defaults chosen by the owner on 2026-12-08: bash on Linux and macOS, PowerShell on Windows;
  plain terminals show no number; Cypress default is the name of the reference palette; the
  full two-platform gate runs at night, pushes get the quick gate ("right now I care that the
  bugfixes are upstream and that it passes the basic test"). Installing packages on the Pi
  for X11 testing was allowed once (`sudo -n` only; the list is in `DEVELOPMENT.md`).
- Binary refresh commits are made by `github-actions[bot]`, deliberately, so history shows
  they are automatic; no AI attribution in any commit.

Working agreements for agents (also in `workspace/DEVELOPMENT.md`): fresh agents
for narrow tasks (a fork inherits the whole conversation and one ran out of
room); one writer per file, each brief lists the files the agent owns and must
not touch, and says other agents are editing the tree; test windows only on the
agent's own Xvfb with `WAYLAND_DISPLAY` unset and verified empty; kill your own
processes by PID, never `pkill -f` a pattern; spawning an agent with worktree
isolation needs the shell inside a git repository; builds go in each worktree's
`.build` (the 32 GB `/tmp` tmpfs filled with per-agent caches) and are deleted
afterwards; invented names only in tests, fixtures and docs, never names from
the owner's real plants; the Raspberry Pi is used only under `/tmp/cw`, without
sudo, and its own compositor is left alone (address and keys are private and
kept out of this repository); the app refuses a preferences folder that is not
mode 0700 and `CYPRESS_WORKSPACE_CONFIG_DIR` overrides it.

Pending, in order:

1. The CI job that refreshes the committed binaries is live and proven: its first run
   on `main` made the bot commit `1986b1c` (source `719e8a0`, provenance in
   `workspace/bin/BUILT-FROM.txt`). Operating rule: develop on `gui_beta`, fast-forward
   `main` (owner go), CI makes one bot commit, then `git merge --ff-only origin/main` back
   into `gui_beta`; no more refreshes by hand; `gh workflow run workspace-native.yml
   --ref main` forces one. Each refresh adds about 50 MB to the history, and the macOS
   jobs depend on GitHub having a macOS runner (a missing runner delays the refresh
   until the jobs are re-run).
1a. Closed on 2026-12-08: the owner saw the left sidebar's items always land on Overview
   in an older committed Linux binary; the current committed build (source `719e8a0`
   and later, see `workspace/bin/BUILT-FROM.txt`) does not show it, and a private-display
   run against the owner's own project (read-only test plant, private, not named here)
   opened Development and Decisions correctly. If it returns, suspect a stale binary
   first (compare the binary with `BUILT-FROM.txt`), then the inspector's context resets.
1d. Open, reported by the owner from the live binary on 2026-12-08: (a) setting a colour to
   pure black in Dark was still rejected (no restriction on colours is wanted; an option
   to disable one would do), (b) the terminal palette's Light mode does not apply while
   the interface theme is Dark (the two settings must not depend on each other). An agent
   is fixing both; check that its commits landed.
1c. The two workspace guides (`workspace/README.md` and the native guide
   `workspace/experiments/terminal-stack/README.md`) predate the redesign; an agent is
   bringing them up to date (themes, panes, dock, Bookmarks, shortcuts, shells, binaries
   and CI refresh). Check its commit landed before relying on them.
1b. Done on 2026-12-08: the Raspberry Pi benchmark of head `719e8a0` (the owner's
   repaint/header commit `81bb936` plus the Start console fix). Wayland and X11, the
   whole 40-configuration matrix (3 runs of 10 s each) and the baseline `8dc670d`
   against head on `typing`, `stream`, `mixed` and `alt-redraw` at 1 and 4 panes are
   recorded in `workspace/DEVELOPMENT.md`'s Pi tables: `repaint_mismatch_px` 0 in all
   240 matrix runs, the three fixture families identical on both backends, no
   regression on Wayland beyond run-to-run noise (`mixed@4` draw p95 +12 % is the
   same on both builds), and under X11 only the `blink` wake-up goal (6.1 to 6.5 a
   second against 6, as before this build) and one `typing@8` run at 2.61 ms against
   2.6. Open from it: X11 `stream@4` saturates a core now (CPU 90.5 to 102 %) for
   about 50 % more paints a second, and X11 `stream@1` draw p95 may be 0.3 ms
   worse (3 runs cannot settle it); the X11 budget file holds no rows for the 6 and
   16 pane counts, `links`, `resize`, `trickle` and `mixed@6/8/16`. The 12 locked
   agent worktrees of the reboot are to be unlocked or removed
   (`git worktree unlock`, or `git worktree remove --force` once nothing unpushed is
   verified).
1c. Done on 2026-12-09: fewer wake-ups on Wayland (`workspace/DEVELOPMENT.md`, "Fewer
   wake-ups"): one UI wake at a time, and streaming output left for the frame-callback
   pass. On the Pi, UI wake-ups of `stream@1/4/8` and `alt-redraw@4` fall by a fifth
   to a half at equal paints and slightly lower CPU. The owner accepted two
   regressions on 2026-12-09: `stream@1` echo p95 about 20 to 27-32 ms, and
   `alt-redraw@1` reader wake-ups up about 27 a second (one run over its wake-up
   budget, left as is). Open: the cause of the echo tail; X11 on the Pi and power
   saving mode on were not re-measured.
2. The same performance work on macOS and Windows (owner todo): the painter, row
   signatures, scroll blit, throttle and the Wayland frame-callback pacing are
   Linux-only today (the fallback is `draw_image` and full repaints), the `--bench`
   process metrics read `/proc`, and the wakeup inventory, a Cocoa/GDI painter
   decision, Retina behaviour without scaling logic and per-platform budgets need
   a real Mac and a real Windows machine.
3. X11 is the costlier path on the Pi (FLTK has no MIT-SHM there: about 72 paints
   per second at four streaming panes against about 207 on Wayland); no X11-specific
   optimisation was tried (candidates: `XShmPutImage`, fewer row uploads, frame
   pacing). The Pi has 66 packages installed for it (`openbox xvfb xdotool
   x11-utils x11-apps` plus dependencies; remove with `apt-get remove` of those five
   and `autoremove`). A test once connected to the Pi's own compositor and the app
   crashed with "creating a buffer file for -96 B failed": a negative shared-memory
   size on a compositor without a monitor is worth a look as a startup robustness
   bug.
4. The owner confirms on real hardware what could not be checked here: no console
   window when double-clicking the Windows exe and `.cmd`; drag, minimize, rename,
   Bookmarks and the PowerShell default on native Wayland, macOS and Windows; real
   Claude Code, OpenCode and Codex clicking plain file paths; the codex resize
   overflow (one real size mismatch was fixed, the report could not be reproduced).
5. Small leftovers: the old stop-confirmation strip, the confirmation card's
   shadow on dark, garbage pixels once seen above the stopped-console removal
   dialog under High contrast, the folder chooser title still saying "project",
   focus not returning to the terminal after the pane menu's Bookmark entry, flat
   fallback for very wide tables, no code block surface in High contrast.
6. Owner go needed: the accessibility phase; the seed release pass
   (`docs/skills/seed-release.md`; manifest 9.2.1, proposed 9.3.0; needs the
   gitignored forbid list this checkout lacks, and the owner's go before any tag
   or push of a tag); rewriting history to remove two real file names that landed
   in the public repository in commits `f6518a0` and `b607ed6`; re-pointing the
   release tags `v7.29.0` to `v8.0.0`, which sit on pre-rewrite commits and are not
   ancestors of `main` (contents are identical; our rule is never to move a tag).
7. Seed work: write the corpus-imported-whole rule into the ingest path
   (`skills/research-and-ingest` or `protocols/ingest-library.md`; it is a doctrine
   change, so it goes through the release pass); make the graft-tools gate cases
   self-contained so the gate can shard them (the slowest shard is about 66 s); the
   remaining seed-lint finding is the untracked `SPEC-0006` draft.

### Known gaps and open items

Open, in rough priority:

- No window has been launched from a committed binary on any system. Nothing
  has run on Debian 12, Ubuntu 24.04, a Raspberry Pi, an interactive Windows
  desktop, macOS Gatekeeper with a cloned binary, or Windows SmartScreen; the
  `.cmd` launcher has never run on Windows.
- Redistribution clearance of the committed binaries in a public repository is
  an owner decision and is unmade. Five crates ship no license text and borrow a
  sibling crate's. Nothing is signed or notarized.
- Foreground native checks are owed for the late reader and inspector controls
  (Back and Forward, Find, Tables, Stop and Retry, attention marks, plan
  dependencies, decision references, scrollback confirmation, Cycle readiness).
- There are no fresh release performance numbers; the only baseline is an old
  macOS build. Visual checks across themes, a real 2× display and ultrawide are
  owed.
- Wayland-native launch and paste are unverified (X11 through Xwayland and a
  private X server were used); a launch on Windows has not been seen.
- Descendant and detached-job containment on Unix is not guaranteed;
  interactive OpenCode compatibility is unverified.
- No populated recorded-evidence ledger and no plant older than 9.2.0 has been
  seen.
- Windows: no ACL check on the preferences folder, and the gap between resolving
  a parent and opening a child is not closed the way a Unix descriptor-relative
  open closes it. Python discovery for readiness (`py -3`) is unexercised there.
- The native window theme is macOS-only on purpose: FLTK offers no supported way
  to color window decorations on Wayland or X11.
- Unavailable by design: working-tree status, and readiness items that need git
  (landed, ready, in flight, waits, expected RED, acceptance) and computed usage.
  ADR-0038 says a later round needs a confined, non-executing git reader.
- The workspace has no spec, plan of record or ADR of its own for the toolkit
  choice or the committed-binaries decision; the owner decisions are recorded in
  the dated entries of this record. Only the export has a spec (SPEC-0027).
- Gated: accessibility (VoiceOver is macOS-only today; Linux AT-SPI and Windows
  UIA are unverified), on the owner's explicit go.
- The seed-side release pass for the cycle export (version bump, CHANGELOG, one
  documentation pass) is owed under `docs/skills/seed-release.md`; no tag is
  pushed without the owner's go-ahead.

Status: **experimental native application on three operating systems, committed
binaries from the last green CI run, full initial-release acceptance open.**
Project registration, explicitly launched terminals, layout and stopped
restoration, and read-only authored inspection are implemented; later entries
record actual evidence and limitations.

## Boundary and discovery at the start of the effort

- Verified: this checkout is the seed, not a grown plant. `CLAUDE.md` says its
  own records live under `docs/`, and that it has no `docs/graph/`. Installed
  plants use a graph under `docs/graph/`; `install.sh` references its plans,
  nodes and other collections. A seed checkout must not be presented as a
  valid plant merely because it has a `docs/` directory.
- Verified: the seed's manifest identifies version 9.2.1; that is not proof
  of the version of any other project. Plant detection and version sources
  still need inspection against real installations and older versions.
- Verified: the current execution host reports Darwin arm64; neither `cargo`
  nor `rustc` was found on PATH. Linux runtime verification, toolkit and
  terminal dependency availability, and clean distribution remain unverified.
- Existing release workflows include `gate.yml` and `release.yml`; an
  independent workspace release path has not been established.

## Interface contract to validate

The window contains a header, collapsible project inspector, recursive pane
area, document reader and status strip. A selected console owns an immutable
project association; selecting it changes inspector context. Keyboard focus,
selected console, inspection project and selected document are distinct state.
Leaving a terminal for navigation must not route input to another terminal.
Document selection and per-project navigation survive context switches. Pane
splits, resize, reorder and temporary zoom preserve running sessions; narrow
windows offer navigation or zoom rather than closing sessions.

| Journey | Surface and states | Required supporting capability after gate |
| --- | --- | --- |
| W01, W02 | Registration and consoles: empty, invalid, inaccessible, non-plant, starting, running, failed, exited | Explicit project identity, user-launched PTYs and independent sessions |
| W03, W05 | Reader and search: outline, source, match, missing reference, malformed document | Bounded local discovery, safe relative references, source-preserving rendering |
| W04 | Development: increment table, dependencies, held and unavailable states | Canonical read-only plan and readiness projections; no inferred acceptance |
| W06, W07 | Pane controls and recovery: split, resize, zoom, close confirmation and errors | Lifecycle ownership, input routing and bounded cleanup |
| W08 | Restore: registrations and layout, with stopped session placeholders | Local preferences; no automatic command replay |
| W09 | Keyboard navigation, visible focus, named controls and accessible dialogs | Toolkit accessibility and shortcut routing verified by interaction |
| W10 | Large documents and active consoles remain responsive | Bounded processing, event-driven updates and measured resource behavior |

The inspector groups overview, specifications, development, decisions, design,
verification, graph and other collections. Structured views link to their
authoritative source and expose unavailable or stale results without treating
them as zero or successful. Ordinary Markdown remains readable if a structured
projection fails. Opening records never executes project scripts or tests.
Light and dark palettes, keyboard focus, readable terminal and document sizes,
and non-color status labels are required in fixture validation.

## Gate and next actions

1. Inspect real installed plant fixtures, canonical parsers and output contracts;
   distinguish verified behavior from documentation and version assumptions.
2. Define detailed fixture states and keyboard interactions, then build and
   inspect an interactive native UI at representative sizes. Label all fixture
   terminals and records as simulated. Record actual interaction results here.
3. Only after the applicable interface gate, compare Iced/iced_term against a
   viable lightweight alternative using the specified terminal workload. Record
   actual versions, licenses, feature graphs, platform constraints and measured
   results before selecting the production stack.
4. Integrate real terminals and documents in slices, then verify lifecycle,
   security, performance and independent distribution. The full seed gate is
   `bash tests/run.sh`; it has not been run for this record.

At initial discovery, no application, interactive fixture, benchmark,
dependency selection or release artifact existed, and W01–W10 integrated
acceptance had not been exercised. Later entries record the implemented slices,
read-only plant checks, native interaction, independent build path, and the
checks that remain unavailable or incomplete.

## Interface fixture in progress

The seed's `tests/fixtures/spec-convert/plant` provides a synthetic example:
its specification has frontmatter, named functional contracts, failure modes,
acceptance criteria and a test mapping; its plan records increments and
relationships in Markdown. These are representative fixtures, not a basis for
claiming universal schema compatibility or inferring acceptance.

An Iced UI fixture now lives in `workspace/`. It uses simulated project data,
not plant records or terminal processes. Its initial surfaces cover pane
selection, split, drag, resize, zoom, inspector navigation, representative
specification and development views, registration, search and theme controls.
Iced is an experiment rather than a production decision. Compilation and
rendered interaction verification are pending; the interface gate remains open.
The current host's local Rust 1.100.1 archive matched the SHA-256 from the
official release manifest and was installed under `workspace/.build/`.

On 2026-12-05, `cargo check`, `cargo build --locked` and the fixture's
project-switching state test passed on Darwin arm64 using the local toolchain.
The debug fixture process started and was stopped explicitly. A screenshot
attempt returned `could not create image from display`; no rendered layout or
interactive behavior was observed. The interface-definition gate therefore
remains **not passed**. Keyboard shortcuts and pane controls are implemented in
the fixture but have not been exercised through a window. The fixture has no
PTY, plant reader, persisted preferences or production accessibility evidence.
The lockfile contains 294 resolved packages across targets; this is dependency
resolution evidence, not a runtime footprint measurement. The seed gate and
Linux checks have not been run. Next: exercise the fixture in a graphical session,
fix findings, and complete the remaining UI states before supporting mechanisms.

A subsequent off-screen Iced/Tiny Skia render on the same host generated and
inspected 1440×900 workspace and specification images and a 900×650 layout.
The first compact render exposed a zero-height quad assertion; replacing the
unbounded sidebar spacer and adapting the compact layout eliminated that
failure in the repeated render. The original theme appeared too light; explicit
charcoal surfaces were applied. At compact widths, the inspector toggle
alternates access to sidebar and reader. A synthetic pointer press and release
on the specification control produced its expected UI message; the project
switching state test also passed. `cargo test --locked` with
`CYPRESS_FIXTURE_RENDER_DIR=/tmp/cypress-fixture-review` passed three tests.
These are off-screen fixture checks, not window-system interaction, keyboard,
accessibility or integrated terminal verification. The UI gate remains open:
registration failure variants, document navigation, focus transitions, resize,
drag, zoom, light theme and narrow sizes still need interaction review.

The fixture now models explicit project and program selection before a simulated
console launch, a simulated missing-executable state, and a shared-files warning.
It also includes overview, simulated source/find and contract controls, search
result navigation, and registration error examples. No actual processes or
project files are touched. Off-screen renders of the launch, registration and
light-theme states were added; review exposed black terminal text on dark panes
in light mode, corrected by an explicit terminal foreground. Some secondary
light-theme labels remain low contrast and need refinement. Four fixture tests
passed, including a state check that a simulated failed launch retains its chosen
project and closing it preserves another pane. This does not establish keyboard,
native accessibility, true modal focus containment, real terminal behavior or
live plant integration. The interface-definition gate remains open.

The fixture's launch, registration and search surfaces now suppress workspace
shortcut actions while open; Escape dismisses them. State transitions also
ignore pane selection and layout actions behind an open surface. A test covers
those state boundaries, though actual focus containment and event routing in a
native window are not established. The launch surface includes a simulated
custom-executable field. Light-theme secondary text now uses a darker color.
Off-screen review at 700×600 exposed unreadably narrow panes and clipped reader
text. In that case the reader now occupies the workspace until closed, without
removing pane state, and its text is constrained to its available width. The
revised narrow, compact launch, light and large views rendered; five fixture
tests passed on Darwin arm64. Modal focus trapping, accessibility, interactive
resize/drag, realistic empty states and live-window review remain open; the
interface gate is not passed.

The fixture includes an empty-workspace preview reachable from registration;
creating a simulated console from it produces one pane associated with the
chosen fixture project. Empty-state split and search controls are disabled.
Off-screen pointer events were exercised against the actual Iced widget tree:
clicking the Backend pane emitted its selection, dragging a divider emitted a
resize, and clicking Zoom emitted the expected pane. Separate state checks
confirm resize and zoom/restore preserve pane associations. Ten fixture tests,
including off-screen renders, passed on Darwin arm64. These synthetic events
are not operating-system input or a substitute for live accessibility and focus
verification. The UI gate remains open, especially for native interaction,
keyboard navigation, full document workflows and real terminal integration.

### Accessibility finding and keyboard fixture

Inspection of the pinned `iced_widget 0.13.4` source found that `button.rs`
forwards widget operations to its child but does not register its own
focusable state, and its activation handling is pointer based. The resolved
fixture lockfile contains no AccessKit package. The upstream [keyboard
navigation issue](https://github.com/iced-rs/iced/issues/489) and
[accessibility issue](https://github.com/iced-rs/iced/issues/552) identify the
broader limitations. These observations concern this fixture and do not prove
that every Iced fork or future release has the same behavior. They make stock
Iced 0.13 a material risk against keyboard and platform accessibility; no
production toolkit decision has been made.

As a fixture interaction experiment, Control-Shift-I enters a visibly marked
inspector navigation mode; arrows choose a section, Enter opens it, and Escape
leaves the mode. A state test checks that this preserves the selected project;
an off-screen render was inspected. This is not general button focus, a screen
reader integration, or native keyboard verification. FLTK's
[accessibility documentation](https://fltk-rs.github.io/fltk-book/Accessibility.html)
describes built-in keyboard navigation and a separate AccessKit adapter, but
this is documented capability rather than integration evidence. Compare it and
other viable alternatives against the same interface and actual terminal needs;
no candidate passes on documentation alone. Eleven fixture tests passed with
the off-screen renders enabled. The interface-definition gate remains open.

### FLTK accessibility interface experiment

On 2026-12-05, a focused UI-only experiment was built at
`workspace/experiments/fltk-accessibility/` with FLTK 1.5.23 and
fltk-accesskit 0.2.1, Rust 1.100.1, Xcode's C++ compiler and project-local
CMake 4.1.3. The CMake archive matched the SHA-256 published alongside its
release. The locked native debug build passed on Darwin arm64 and the process
started; a capture attempt again returned `could not create image from
display`, so no live keyboard, VoiceOver or visual verification is claimed.
The debug binary's `otool -L` listed macOS system frameworks and libraries;
this is neither a clean-machine distribution test nor a Linux result.

Source inspection: FLTK's default Rust features are empty, its normal native
build requires CMake and a C++ toolchain, and its bundled feature downloads a
`latest` archive by default without a pinned checksum; that default is not an
acceptable reproducible provisioning strategy. The MIT-licensed AccessKit
adapter includes platform-specific macOS, Windows and Unix dependencies and
supports roles and actions for selected widgets. Its convenience event loop
updates the tree on key-up; dynamic state changes, removal of widgets, and
pointer-triggered changes need explicit synchronization and lifecycle review.
Custom terminal accessibility would also need investigation. The experiment is
UI-only and does not compare pane tiling, rendering, PTYs, terminal emulation,
performance, or release builds. It therefore neither selects FLTK nor proves
it satisfies the interface contract. Compare accessible interaction and the
full terminal stack after the relevant fixture gate; remove or reconcile this
experiment after selection. The gate remains open.

### Display and inspection fixture update

The user established 1920×1080 at Windows 100% scaling as the minimum design
baseline, with adaptation at larger sizes, specifically 3440×1440 and the host's
13-inch M2 MacBook Pro. `system_profiler SPDisplaysDataType` reports the host's
built-in Retina display as 2560×1600; [Apple's specifications](https://support.apple.com/en-us/111869)
state the same native resolution. A 2× backing scale is a representative test,
not a claim about the host's active logical resolution or current display mode.

The fixture grows the document area with available width within readable bounds,
retains dynamic pane sizing, and provides 100–200% interface scaling in 25%
steps. Off-screen Iced renders were exercised at 1920×1080 (100% and 150%
fixture scale), 2560×1440, 3440×1440 (100% and 150%), 3840×2160, and
2560×1600 (native pixels at 1× and a representative 2× backing scale).
Selected renders were inspected, including 3440×1440 at 150% and 2560×1600 at
2×; these are not Windows runtime or physical-screen tests. Thirteen fixture
tests passed with rendering enabled. Scaling preference persistence, actual
platform scaling changes, live terminal typography, accessibility and native
interaction remain unverified.

The fixture inspector now includes simulated specification sections, increment
rows and details, decision, design, verification, graph and document-collection
states. Reader subsection, source toggle and find text are held separately per
fixture project. A widget-level synthetic click opens an increment detail. None
of these records comes from a plant, and no acceptance state is inferred. The
interface gate and the production implementation remain open.

The fixture's All documents surface now has selectable, filterable simulated
records, including an incomplete-metadata example presented as raw text. A
back action returns to the list, and selected fixture documents remain scoped to
their project. Off-screen 1920×1080 list and raw-source views were inspected.
An initial pointer check failed after a layout change shifted an increment row;
its click position was adjusted against the rendered layout and it passed. The
full fixture suite then passed 14 checks with rendering enabled; a subsequent
widget-level document-row click check also passed. This is still a static
fixture: it does not discover or parse plant documents and does not implement a
complete Markdown reader. Live focus, accessibility, terminal integration and
the interface gate remain open.

Keyboard fixture progress: Control-Shift-P opens registration and
Control-Shift-N opens simulated console creation. The UI requests focus for
registration, global search and the custom executable field; Enter on the
first two submits only their respective fixture actions. The launch surface
accepts arrows to select project/program and Enter to create a simulated pane.
While these surfaces are displayed, the workspace widgets are removed from the
fixture's view and their pane/navigation actions remain blocked. Source
inspection exposed that Iced text inputs capture Escape, so the dialog listener
now handles Escape even when the input captures it. A synthetic event check
covers that case, and a widget-operation check focuses the registration field
and sends Enter. The locked suite passed 18 checks with off-screen renders;
the compact launch render was inspected. These are fixture-level checks, not
native-window or screen-reader verification, and they do not prove complete
keyboard coverage, focus restoration or terminal input routing. The stock Iced
accessibility issue and UI gate remain open.

The fixture now presents a close-console confirmation before removing a pane;
Enter confirms and Escape cancels. Closing the final simulated pane returns to
the empty workspace. State checks cover cancellation, final-pane closure and
preservation of another pane's project association. Control-Shift-W requests
closure of the selected fixture pane and Control-Shift-Z toggles zoom. The
confirmation was rendered off-screen at 1920×1080; all 18 fixture tests passed
with the render suite enabled. These checks cover no real process or cleanup;
terminal lifecycle, actual keyboard focus, accessibility and the UI gate remain
unverified.

The fixture now distinguishes simulated running, launch-failed and exited pane
states. Its explicit Retry action reopens program selection for the same pane
and locks that pane's project association; no process is launched. The state
check covers exit, failed retry, successful simulated retry, stable pane count
and project identity. Launch-failure and retry views were rendered and
inspected at 1920×1080; their final button and keyboard labels were corrected
after review. Nineteen fixture checks passed with rendering enabled, followed
by the retry state check after the label correction. Starting, terminating,
real exit detection, process cleanup and real harness behavior remain absent;
this is not terminal integration or evidence that the interface gate passed.

### Pane interaction and terminal dependency inspection

A widget-level drag test initially failed: the pane title included a
fill-width row, leaving no draggable header area. Separating the title and
controls exposed the intended drag region. The same synthetic press/move/release
then emitted a drop on the intended second pane; a separate state check
confirms rearrangement preserves pane identities and selection. The full
fixture suite passed 21 checks with the resolution renders enabled. This is
widget-level evidence, not a native-window drag or a real terminal test.

Read-only inspection of the published `iced_term` 0.8.0 crate found that it
requires Iced 0.14, whereas this fixture uses 0.13. Its dependency declaration
leaves Iced defaults enabled (including both wgpu and Tiny Skia) and requests
Tokio's `full` feature. Its backend creates an Alacritty PTY and uses a bounded
100-event channel, but `internal_sync` clones the terminal grid, whose storage
includes scrollback, into a second renderable copy; the settings exposed by
this release do not offer a scrollback limit, and the engine's default is
10,000 lines. These are source observations, not runtime measurements or a
complete compatibility audit. They materially conflict with the prompt's
requirements to avoid duplicate terminal history and make scrollback bounded
and configurable; the crate as-is is not an established production choice.
The subscription loop also warrants investigation when its event receiver
closes after exit, and its hyperlink path invokes an external opener on a
binding and panics if opening fails. The alternative stack and any possible
upstream-supported configuration still need focused comparison. No PTY was
launched by this inspection, no toolkit has been selected, and the interface
gate remains open.

Visual review after the drag fix showed Iced hid the moved Zoom and Close
controls until pointer hover. The fixture now requests permanently visible
controls; the 21-check suite passed again. This later run omitted the optional
render environment variable, so it did not regenerate screenshots; native
visibility and keyboard access still require live verification.

The fixture's search now matches simulated document titles, paths and bodies,
shows multiple selectable results and an empty-result state, and opens the
selected fixture record in the currently selected project's context. Enter on
the focused search input opens the first match. A widget-level synthetic key
check and project-context state check passed; the result and no-result views
were rendered at 1920×1080, and the result view was inspected. The full suite
passed 23 checks with rendering enabled. This remains a five-record fixture,
without real filesystem search, result-location highlighting, cancellation or
integrated keyboard/accessibility verification. The UI gate remains open.

The reader fixture now presents one hand-built representative document with
headings, a list, a table, a quote, a code block, a simulated local reference
and an external-reference action that does not navigate. Source mode preserves
the fixture Markdown text. This is a static layout, not a Markdown parser or
real document renderer. Adding a local reference caused a search for the ADR
identifier to match both the referring spec and the decision; two tests that
incorrectly expected a single result were corrected to expect both. The
rendered and source views were inspected off-screen, and the full fixture suite
passed.

Each simulated running pane can now expose an explicitly focused, non-executing
text field. Selecting a different pane changes its target; navigation, layout
changes and modal surfaces remove the simulated input field. Checks verify that
messages for a nonselected or unfocused pane are ignored and that a focused
fixture text input emits its own pane identity. A 1920×1080 focused-pane render
was inspected; 26 checks passed with the render suite enabled. This does not
establish PTY input routing, actual terminal focus, control keys, clipboard,
native accessibility or live interactions. In particular, inspection of Iced's
text-input handler shows it can capture key presses before `on_key_press`
subscriptions receive them, so application shortcut routing with a real focused
terminal remains an unresolved interface/technology risk. The interface gate
remains open.

### Native fixture interaction and read-only plant preview

The fixture window was exercised in the macOS Aqua session. Selecting a
specification and switching simulated project panes restored the associated
fixture inspection context. A live check revealed that a focused fixture text
input captured Control-Shift-I before the workspace shortcut; a small Iced
widget guard was added. A subsequent live check showed the shortcut opened the
inspector and preserved the fixture text. A synthetic widget check also passed.
This establishes neither real PTY routing nor platform accessibility; the
cross-surface interface gate remains open.

Following explicit user authorization, a bounded source-preview slice reads the
actual first and second plants strictly as data. Both identify
as CYPRESS 9.2.0. No project script is run or project file written. The UI can
list and preview original Markdown from specifications, plans, decisions and
nodes, with a 8 KiB preview limit and visible truncation; it does not yet
interpret canonical semantics. A separately invoked test selected records via
the UI message model for both plants and compared their preview against the
original bytes. Twenty-two sampled files had matching SHA-256 fingerprints
before and after; this is a sample, not a whole-plant audit. Missing verification
projection is explicitly unavailable rather than mapped to unrelated records.

This is a partial integration, not the complete reader or product: records
larger than the preview limit cannot yet be read in full, navigation is path
filtering rather than full search, structured interpretation is absent, live
filesystem synchronization is absent, and console/project management remains a
fixture. Canonicalization checks are not race-safe against concurrent symlink
replacement; harden before treating this as a secure inspection boundary.
Actual plant previews have not yet been visually inspected in a native window;
the test constructs the real UI and renders in memory without saving plant data.

Rendering two real specification previews off-screen in a debug test took
30.20 seconds with a 64 KiB text limit on this host. Reducing the preview to
8 KiB reduced that combined test to 5.22 seconds; this is a diagnostic test,
not a release-build responsiveness benchmark. The result remains too slow to
establish responsive large-document reading. Incremental or virtualized layout
and full-source navigation remain required before acceptance.

### Large-source navigation interface slice — definition

The existing source reader needs bounded, sequential access beyond the first
preview. In the source surface, provide Previous and Next controls adjacent to
a byte-position label. Disable Previous at the beginning and Next at the end;
retain the collection return action. A changed, removed or unreadable source
must produce an explicit error and must not silently join content from different
file versions. Navigation affects the document reader only; it sends no input
to the selected console. The source remains identified as raw Markdown, not a
structured or rendered projection. Controls need accessible labels and keyboard
activation consistent with the toolkit's button behavior. A fixture-level
control test precedes the reader mechanism; native accessibility and complete
keyboard interaction remain unverified across the interface gate.

The source navigation fixture was laid out for beginning, middle, end and empty
states before connecting the mechanism. The integrated reader now traverses raw
source in bounded segments in both directions, avoids splitting valid UTF-8
characters, and reports a change in size or modification time between reads.
A temporary synthetic plant verified multibyte boundaries and a changed file.
For each authorized real plant, a read-only test traversed its complete large
plan forward and backward through UI messages, comparing every segment with
its original file; the test passed. The same test rendered a specification in
memory and took 48.04 seconds in debug on this host. This remains a serious
unresolved rendering/responsiveness issue, not a production benchmark. Source
segments are not a substitute for the required formatted Markdown reader,
outline, direct navigation, or live filesystem synchronization. Metadata-based
change detection is not a robust identity guarantee against replacement with
matching metadata. The new controls have not been visually inspected or tested
with native accessibility; the interface gate remains open.

A rendered, simulated source-control strip was inspected at 700 logical pixels.
The default toolkit button color conflicted with the approved palette and the
long labels consumed unnecessary width; controls were changed to the existing
secondary style and shorter labels, then re-rendered and inspected. This is
fixture evidence only, not a native accessibility or integrated visual pass.

### Consistent visual language

The user requires consistent UI language, design and theme across all windows,
dialogs, controls and buttons. Production surfaces must share the same visual
styles, spacing, typography, focus treatment and status semantics in both light
and dark themes, including secondary windows where present. Operating-system
window chrome must harmonize with the selected theme where the platform allows.
Toolkit comparison fixtures are intentionally temporary and are not evidence
of final visual consistency. Cross-window, cross-theme and high-DPI visual
inspection remains required before acceptance.

### Native FLTK accessibility action experiment

On the host's macOS Aqua session, the FLTK fixture's AccessKit tree exposed
named buttons and a labeled text field. Keyboard Tab followed by Space
activated the Backend fixture button; a synthetic operating-system pointer
click also activated it. The adapter's convenience `builder(...).attach()`
reported AXPress but did not activate that same button. Its source schedules
one `awake_callback` at initialization while later action requests only call
`awake`, which is consistent with the observed failure but has not been proven
as the sole cause. Initial accessibility bounds were stale until keyboard input
triggered an update.

A separate UI-only `action_probe` uses the adapter's public custom action
handler and a blocking FLTK event loop. On this host, macOS AXPress activated
the intended fixture button and the updated status appeared in the accessibility
tree. The first implementation used two typed FLTK channels; source inspection
showed that they share one global queue and a receiver discards messages of
other types, and the changed label did not propagate. A single event enum fixed
the observed delivery failure. This establishes only the tested control/action
path. Focus restoration, dynamic removal, resizing, text, menus, screen readers,
terminal accessibility, other platforms and full interface fidelity remain
unverified. Neither graphical toolkit nor terminal engine is selected yet.

The Iced fixture now derives default control styling from shared dark and light
Cypress palettes. The terminal fixture surface uses a corresponding readable
light palette instead of light-theme text on a dark background. Off-screen
renders of the workspace, console-creation and registration surfaces were
inspected in both themes; fixture renders were also generated at 1920×1080,
3440×1440, and a 2560×1600, 2× Retina model. A full-size 3440×1440 render and
the Retina render were inspected. These are fixture images, not proof of OS
window-chrome theming, native high-DPI behavior, final accessibility, or
consistent styling in a production application. The earlier unfiltered render
run was stopped when its inputs changed; the targeted run passed after the
changes. The application still has no real consoles or production toolkit
selection.

### Identifier navigation from terminal output — interface contract

The user requests that identifiers such as ADR-034 printed by a terminal can
be clicked to open the corresponding plant record at its relevant location.
The console's explicit plant association controls lookup; a click on output
from a different console selects that console and its plant before opening the
reader. Output stays untrusted presentation data, and inspection does not run
commands or modify the seed or plant. A link needs a visible hover affordance
and an accessible keyboard equivalent. Dragging to select text and terminal
mouse-reporting behavior must be preserved; exact gesture precedence needs
verification with the selected terminal engine. An unresolved identifier
should offer a clear not-found state; multiple matches must offer a choice,
not silently choose a source. Valid identifiers and locations must be obtained
from the actual plant's records and canonical interfaces where appropriate,
with bounded, demand-driven lookup and explicit stale/error states. A source
location means the actual heading or identifier occurrence, not merely the
start of a file. Start with a clearly simulated link in the existing UI
fixture; this is not evidence that real terminal output is interactive.

A terminal fixture now presents an explicitly simulated `ADR-001` reference.
A synthetic pointer test verifies that clicking the Backend pane's reference
emits that pane's identity; a state test verifies selection of that pane,
opening its fixture document, removal of terminal input focus and preservation
of another pane's input. The fixture screenshot was inspected. Real terminal
link detection, hit testing, plant resolution, ambiguity handling and exact
source positioning remain unimplemented and unverified.

### Additional terminal candidate source inspection

FLTK 1.5.23's `Fl_Terminal` describes itself as output-only, and its own
header explicitly lists programmable scrolling regions as unsupported; its
Rust wrapper describes a logging/debug display. It cannot alone satisfy the
required full interactive terminal behavior. This does not reject FLTK as a
graphical toolkit with a separate established terminal engine.

Read-only source inspection of `egui_tty` 0.2.0 and `libghostty-vt-sys`
0.2.2 found useful capabilities including configurable scrollback and an
established Ghostty VT engine, but material unresolved integration problems.
The widget schedules recurring repaint/polling while a program runs, exposes
no apparent hook for identifying arbitrary plant IDs under the pointer, and
routes detected URL clicks to egui's external URL action. Its documentation
claims mouse reporting; inspection of the widget's pointer-handling path found
selection and URL handling but no visible encoding or forwarding of terminal
mouse events. This discrepancy must be resolved by a discriminating integration
check before considering it a compliant terminal; documentation alone is not
evidence. The pinned sys crate invokes Zig and, unless supplied a source
checkout, runs a Git clone during build. Eframe 0.36.0 offers AccessKit but its
published rendering options are GPU-backed Glow/WGPU; actual software fallback,
resource use and distribution costs remain unmeasured. These are source
observations, not runtime tests or a production selection.

A limited literal identifier lookup is now connected to the read-only source
preview. An explicit search runs on Iced's thread-pool executor; it produces
source path, line and byte offset candidates, labels headings, and requires a
selection when there are multiple occurrences. The raw reader opens at the
selected line and requests a scroll to its top. Results contain no source text;
they do not claim canonical ownership. Queries and scans are bounded to 128
bytes per identifier, 2,000 catalog paths, 32 MiB total, 4 MiB per file, 32 KiB
per line and 64 hits. Limits, unreadable files and invalid UTF-8 make results
explicitly incomplete. A changed size or modification time prevents opening a
stale result; metadata equality does not prove file identity. Search results
for a query edited during a running lookup are discarded. Search cancellation,
exhaustive coverage of arbitrary plant layouts, robust traversal under concurrent
symlink replacement and fully formatted reader navigation remain open.

A synthetic test checked exact token boundaries and a match across an 8 KiB
segment boundary. A separately invoked read-only integration test selected an
actual decision identifier in each user-authorized plant, executed the UI task,
selected a heading occurrence and compared the opened segment with the source
file. It passed for both. Synthetic searching, empty and multiple-result UI
states were rendered and inspected. No real terminal output is linked yet;
terminal hit testing and an actual native UI interaction remain unverified.
The Iced executor was enabled to avoid running bounded filesystem scans directly
on the UI thread; its complete process/thread and idle cost has not been measured.

On 2026-12-06, a comparison with the previous day's 22-file sample found three
changed files: the plan in each plant and the second plant's decision README. Their
modification times were later than that earlier sample; other plant-associated
processes were present, but this does not establish who changed the files. A
fresh 22-file sample immediately before and after the read-only identifier test
matched for all sampled files. The check is limited to those samples and cannot
prove that an entire plant was unchanged. Workspace inspection code opens plant
files for reading and does not execute plant scripts or write plant files.

### Terminal stack discriminating experiment

The relevant fixture contract has been exercised: four independently labeled
pane representations, explicit project selection, resize/drag/zoom controls,
focus changes and a contextual inspector were rendered and tested at the
widget boundary; native project switching and shortcut interception were also
observed. These are simulated sessions. The outstanding native accessibility,
terminal input-routing and integrated interaction checks keep the complete UI
gate open. A bounded candidate experiment may test the unresolved integration
risk behind that defined terminal surface; it must remain explicitly labeled as
an experiment and cannot establish the production gate by itself.

Evaluate FLTK with the established Alacritty terminal engine and real PTYs,
using temporary working directories and deterministic shell traffic. The initial
experiment is limited to identifying whether separate sessions, rendering,
focus and resizing can be joined without the duplication and dependency issues
observed in iced_term. It must not be presented as complete terminal behavior:
colors, keyboard protocols, mouse reporting, selection, clipboard, accessibility,
process ownership and harness compatibility require separate evidence.

The FLTK/Alacritty/portable-pty experiment at
`workspace/experiments/terminal-stack/` now opens four real independent
`/bin/sh` PTYs in the system temporary directory, with bounded output channels
and 1,000 lines of engine scrollback. No plant directory or harness was opened.
Its deterministic self-check passed four separate PTY outputs, alternate-screen
entry and primary-screen restoration, and continued operation of one session
after another was closed. A native macOS interaction showed distinct input and
output in two panes, a sidebar following their fixture project identities, and
a representative fixture document beside them. A pointer drag moved a divider;
`stty size` in the affected shell changed from 20×37 to 20×29. A separate
window resize and a basic Control-C interaction were observed in an earlier
version of the experiment. After a normal window close, none of its four
recorded shell PIDs remained. These checks do not prove descendant cleanup,
bounded shutdown, harness behavior, or comprehensive terminal compatibility.

The first release probe, before the later pane-header and document/tile changes,
was measured on an Apple M2, macOS 27.2.1, Rust 1.100.1. A warm-cache release
build took 31.03 seconds wall time; the shared FLTK target directory grew from
516,208 to 710,128 KiB, and the executable was about 1.8 MiB. This is not a
clean build, a packaged artifact, or a full-feature application. With four idle
shells, two successive two-second `top` samples reported 0.3% and 0.0% CPU;
`vmmap` reported 31.5 MiB physical footprint and 50.7 MiB peak for the GUI
process. Separately, `ps` reported 110,880 KiB RSS for that process and about
2,640–2,656 KiB RSS per shell. These metrics have different accounting boundaries;
the OS compositor, other shared costs and longer-run variation were not measured.
The resource observations do not establish product performance or portability.

The candidate is not a complete terminal widget: it lacks correct color and
cursor rendering, selection, clipboard, mouse reporting, complete key encoding,
terminal-originated replies, real plant association, identifier hit testing,
accessibility, dynamic pane creation and reliable descendant cleanup. Output
writes currently occur on the UI thread, and the sample's normal close uses a
blocking wait. Those are material issues to resolve before any production use.
The toolkit and terminal engine remain provisional; the existing Iced fixture
and this technical experiment are not competing release implementations.

The candidate was extended to draw Alacritty's visible grid with preliminary
ANSI/indexed/true-color handling, cursor outlines and wide/combining character
support. A native fixture displayed red text, a wide character on a colored
background, a combining accent and a cursor. Backgrounds are drawn before
glyphs so a wide character's trailing cell does not paint over the glyph. The
self-check still passed, and normal close left none of its four managed shell
PIDs. This single visual observation does not establish terminal color, Unicode,
font fallback, shaping, text selection or cursor correctness across applications.
The current renderer draws individual occupied cells and its throughput and
active CPU have not yet been measured; the earlier footprint sample predates
this change. No project records or harnesses were opened.

### Read-only inspection boundary hardening

On Unix the preview now holds directory handles for the selected plant and its
graph. Metadata and document components are opened relative to those handles
with no-follow flags, and directory enumeration uses handle-relative metadata
queries. It rejects symlink components, detects a replaced plant or graph, and
reports missing collections rather than returning a fabricated empty result.
Traversal is additionally capped at 2,000 directories and 20,000 entries.
File versions include device, inode, length and modification time, so a normal
atomic replacement with the same length and timestamp no longer reuses a stale
source location. These checks do not make a project an OS sandbox, exclude hard
links or mount points, or prove that content could not be changed in place with
metadata restored. A directory moved immediately after an identity check can
still be represented by an already-held handle; further synchronization and
freshness work remain necessary. Safe plant inspection is explicitly unavailable
on non-Unix targets; Linux has not been runtime-verified.

Synthetic tests covered final and intermediate symlinks, symlinked plant
metadata and graph directories, graph replacement, 1,000 reads during concurrent
symlink swaps, and replacement with matching length and timestamp. The two
read-only integration checks passed against both authorized plants after the
handle change. Twenty-two sampled plant files had matching fingerprints before
and after these checks; this sample is not a whole-plant audit. The regular suite
passed 35 checks, with the two plant checks invoked separately. No plant scripts
were executed and no plant files were written.

### Terminal reply and shutdown investigation

The candidate no longer uses portable-pty's Unix writer wrapper: inspection of
version 0.9.0 showed its destructor can write a newline and EOF. With an
unsubmitted synthetic command visible in a native pane, closing the test window
did not create its temporary marker, and all four recorded shell PIDs had exited.
An automated self-check also exercises unsubmitted-input safety. This does not
establish all shell or platform behavior.

Input now uses bounded queues and nonblocking Unix PTY descriptors with
poll-driven worker threads. A private socket pair signals both workers to stop;
no listener or service is created. The engine's cursor-position and text-area
size requests are routed back to the PTY, and the self-check verified a real
cursor-position response. A saturated-input test confirmed that the caller did
not block and that the limit was reported rather than silently ignored. Other
terminal responses and error recovery remain incomplete.

Unexpected PTY read or readiness errors now reach the experimental pane as an
output failure; EOF and the Unix PTY EIO closure convention end the reader
without that message. The release self-check still passes after this change;
it does not inject a read failure or establish process-exit reporting.

The first saturated-close check exposed an unbounded wait in the earlier code;
its disposable test processes were explicitly terminated. A later bounded-close
implementation returned after its UI deadline but its initial timed reaper
stopped before the child was reaped. The reaper now keeps ownership until wait
finishes, while the UI wait remains bounded. In the repeated saturation test,
the UI deadline was exceeded, the condition was reported, and eventual reaping
was confirmed before the test passed. If the application exits while reaping is
still pending, or a descendant outlives the managed shell, cleanup is not yet
guaranteed. The candidate must not be used as a production terminal until that
lifecycle boundary is resolved.

On 2026-12-06, the experiment was changed to drop its remaining PTY master
after stopping its I/O workers and before waiting for the owned child. This
removes a plausible circular wait in which a shell is blocked on its terminal
while the application waits with that terminal still open. Four repeated
release self-checks passed without the earlier cleanup-deadline warning. An
additional self-check waited until a disposable shell had actually filled the
bounded output queue, then closed the session; worker shutdown and owned-child
reaping completed within the three-second test bound. The unsubmitted-command
test still passed. This is macOS experiment evidence, not proof of descendant
cleanup, sudden-application-exit handling, or behavior on other platforms.
The fallback reaper can still outlive the UI deadline; production shutdown must
keep the application alive or otherwise handle that state explicitly.

The experiment now detects PTY output-channel closure without a recurring
timer, drains queued output first, prevents new input, and reports either the
owned child's observed exit status or that exit has not been established. A
release self-check observed a final marker after a 128 KiB output burst, then
observed terminal closure and rejected further input. A native macOS check
showed `exit 7` and the exit code in the affected pane while three other shells
remained present; the window was then closed. A subsequent cosmetic adjustment
removes a duplicated word and hides the cursor for a closed connection; that
adjustment passed the self-check but has not been re-inspected in the window.
Closing the terminal connection does not prove that descendants have exited,
and if the child has not yet been reaped when the connection closes the pane
currently retains the honest unknown state rather than observing a later exit.

### Release-mode terminal experiment profile

On the Apple M2 macOS host, the revised four-PTY fixture was sampled in a
release build. Two 2-second idle samples showed 0.3% and 0.0% application CPU;
`vmmap` reported a 31.6 MiB physical footprint and 50.3 MiB peak. The process
had 19 threads. Shells and the operating-system compositor were outside those
figures. This short sample does not establish extended-idle behavior or a
production acceptance threshold.

During a synthetic 4 MiB ASCII output burst in one disposable shell, six 1-second
samples reported 30.6–53.2% application CPU and approximately 62–70 MiB in
`top`'s memory column. The completion marker and shell prompt appeared; this
observation alone does not establish byte-for-byte correctness or throughput.
A separate active sampling trace attributed substantial main-thread time to
per-cell FLTK/CoreText drawing. The current Courier 14 measurement was 8 pixels
per ASCII character on this host, while the experiment allocates 9 pixels per
terminal cell. Batching ordinary text runs without accounting for that gap
would move subsequent glyphs away from their terminal columns, so no such
optimization was applied. A production renderer needs measured font metrics,
positioned glyphs or another verified approach, along with before/after visual
and high-volume correctness checks. The experiment is not a finished toolkit
comparison, and neither its CPU samples nor its font metrics generalize to
other devices or display scales. Its four managed shell PIDs exited after the
sample window was closed normally.

### Find within source — interface slice

The simulated document reader now presents a case-sensitive query, match count,
short excerpt and Next match action. Activating Next shows simulated source
starting at the chosen match, explicitly labels omitted preceding text, and
leaves the full source available through its source control. A changed query
clears the selection; a modal blocks the action. Populated and no-match states
were rendered and inspected at 1920×1080; a fixture state check covers reset
and modal isolation. The first rendering clipped its excerpt; the layout was
changed and inspected again. Two pre-existing pointer checks required updated
positions after the reader layout changed and passed at the newly inspected
positions. This validates only the simulated interaction. Native keyboard,
accessibility, a long source and real-file find remain unverified; the overall
interface-definition gate is still open. A supporting implementation must use
bounded, cancellable read-only scanning, preserve file identity and disclose
incomplete scans; it must not treat a failed scan as an empty result.

The read-only source preview now connects Find and Next match to a bounded
case-sensitive UTF-8 search of the selected document. It retains up to 64
non-overlapping source offsets, scans up to 32 MiB, marks a truncated result,
checks the existing file version on every segment and again when opening a
match, and reports invalid UTF-8 or read errors rather than an empty result.
The search runs on demand, checks cancellation between segments, and allows one
outstanding search per workspace fixture. Query or context changes invalidate
old results. Synthetic checks covered segment-spanning and multibyte matches,
non-overlapping boundary matches, cancellation, stale files, the hit limit and
stale UI messages. The explicitly enabled read-only UI-task check found and
opened a source match in each authorized plant; neither plant's scripts were
run or files written by the test. A rendered synthetic-plant preview was
inspected after integration. The standard fixture suite passed 38 checks with
three real-plant checks ignored by default. This is a raw-source preview, not
formatted Markdown, full-project search, a production terminal or evidence of
native accessibility. Source offsets rely on the documented filesystem identity
and freshness limits of the existing plant reader.

### Project-document scope — interface slice

The All documents fixture now includes and opens a simulated `docs/README.md`
outside `docs/graph`, alongside graph records. Its 1920×1080 list was rendered
and inspected, and a fixture state check verified selection and return. The
surface describes project Markdown; the supporting discovery must exclude
version-control, dependency and generated-build directories, retain existing
bounded traversal and no-follow checks, and report limits and unreadable content.
This fixture interaction does not establish keyboard accessibility or actual
plant discovery; the cross-surface gate remains open.

The read-only All documents preview now traverses the plant root as well as
`docs/graph`, using the existing handle-relative, no-follow reader. It excludes
version-control, dependency, generated-build and recognized graft-backup
folders, prioritizes `docs`, and preserves explicit traversal limits and
incomplete status. A first real-plant check failed because a large backup tree
exhausted the catalog before `docs` was reached; prioritizing documentation
and excluding recognized backup and virtual-environment directories resolved
that case. The repeated read-only UI check listed and opened `docs/README.md`
in the second plant and `docs/security-model.md` in the first plant, comparing each
preview with its source. The identifier lookup check also passed on both plants
after expanding its catalog. Synthetic checks covered outside-graph project
files, excluded directories, symlink escape and traversal. The standard fixture
suite passed 39 checks, with four plant-dependent checks ignored by default.
No plant scripts were executed or files written by these checks. Catalog
collection is still synchronous and has no continuation beyond 2,000 paths or
other traversal limits, so the complete-document-explorer and responsiveness
requirements remain open; the omitted directories are disclosed in the UI.

### Collection loading — interface slice

The read-only explorer fixture now distinguishes a loading state from a
collection failure, with an explicit Retry action. Both states were rendered
and inspected at 1920×1080 with a synthetic plant before changing discovery.
Existing populated, empty and incomplete states remain available. Discovery
must leave terminal input routing unchanged, cancel obsolete requests and
prevent a late result from replacing a newer project or collection. This is
fixture-level evidence; native accessibility and the cross-surface gate remain
open.

Read-only identifier investigation: both authorized plants contain compatible
specification slice commands that report contract source locations, and graph
tools that expose node IDs and paths. These were inspected as source, not
executed. The specification slice reader keeps the first same-slug declaration
within a file, and graph lookups need uniqueness checks, so neither result is
yet sufficient to claim fail-closed ownership for every identifier. Increment
IDs are plan-scoped and can recur across records. No seed or plant tooling was
changed; any future integration must preserve those boundaries and report
ambiguous or unavailable ownership.

Collection discovery now runs on the fixture's background executor rather than
inside the UI update. The UI shows the previously inspected loading and error
states. One scan can run at a time; subsequent navigation cancels it and keeps
only the latest pending collection. Cancellation is checked between directory
entries, and generation checks reject stale or duplicate completion messages.
Project switches and closing the inspector cancel obsolete discovery. A
synthetic UI-task test exercised rapid section changes and a late duplicate
result; the read-only UI-task check again opened outside-graph documents from
both authorized plants. No plant scripts were executed or files written by the
check. A blocking operating-system filesystem call cannot be interrupted until
it returns; this change does not establish responsiveness on slow or failing
filesystems. Catalog continuation, full native interaction and accessibility
remain unresolved.

### Terminal identifier hit-testing experiment

A bounded, read-only hit-test now extracts a candidate token from the
Alacritty visible cell grid, preserving wide and combining characters and
internal punctuation. It refuses tokens touching a row edge because the
visible fragment may be incomplete, and limits candidates to 128 UTF-8 bytes.
Tests covered punctuation, wide-cell clicks, combining characters, clipping
and length limits. A disposable PTY emitted an identifier and the release
self-check extracted it from the real terminal grid.

An optional `plant-link-check` experiment reuses the workspace's existing
read-only plant and identifier code. With both plant paths explicitly supplied,
a temporary-directory shell emitted an actual decision identifier for each
plant; the experiment extracted the PTY token, searched the corresponding
plant and opened the recorded heading at its source offset. This passed on the
macOS host. No shell was launched inside either plant, no plant script ran and
no plant file was written. An initial attempt to execute this as a Rust test
failed because FLTK initialization occurred on a test worker instead of the
macOS main thread; the explicitly invoked main-thread experiment passed after
that correction. The optional JSON dependency is not enabled in the ordinary
terminal experiment.

This establishes a candidate data path, not clickable production links. It
does not handle wrapped or clipped identifiers, pointer gesture precedence,
terminal mouse reporting, selection, hover affordances, keyboard access,
ambiguous result selection, or live project association. The raw token rules
are not a complete plant identifier grammar. No change was made to the seed.

The native terminal experiment now has a deliberately narrow pointer fixture:
`ADR-034` printed by a disposable PTY can be clicked to show a simulated
record for that pane's fixture project. A hand cursor identifies this fixture
link. A press must release on the same token without dragging; link activation
is disabled when the engine reports terminal mouse mode. The experiment blocks
terminal keystrokes while its fixture reader is active and resumes them after
a pane click. A native macOS check observed opening the simulated record,
blocked input, resumed input, no activation after a drag, and no link activation
while mouse-reporting mode was set. Switching fixture projects initially left
the previous project's record visible; the reader now clears to the newly
selected fixture context, and that correction was observed in the native
window. The four recorded shell PIDs were gone after normal window close. Five
release-mode unit checks and the terminal self-check passed.

This does not implement terminal mouse-event forwarding, text selection, a
keyboard link action, accessibility, actual project association or a clickable
real-source lookup. The mouse-mode observation proves only that this fixture
link did not activate; it does not prove that the terminal program received a
mouse event. The real-plant token-to-source check remains a separate explicit
main-thread experiment, so it is not integrated pointer evidence. No plant or
seed files were opened or changed by the native pointer check.

### Integrated pointer-to-source candidate — interface contract

The next bounded experiment combines the already inspected terminal pointer
fixture with the earlier identifier-result fixture. A click searches only the
explicit project associated with that pane; a pending scan is visible, no hit
is distinct from a failed or incomplete scan, and multiple source occurrences
require an explicit choice before showing a bounded original-source excerpt.
Changing panes cancels obsolete work and prevents its result from replacing the
new context. Reader interaction never sends input to a shell. The experiment's
shells remain in the temporary directory and supplied plants remain read-only.
The earlier fixture checks cover the surfaces separately; the integrated native
interaction, keyboard selection and all accessibility claims remain unverified.

### Direct document opening — user clarification

The user clarified that clicking an identifier should immediately show the
file's content in the right column; choosing a search occurrence first is not
acceptable. They also clarified that ADR mentions throughout a plant are not
separate ADR records: an ADR's decision is stored in its decision file. The
interface must therefore prefer an unambiguous identifier-matching decision
file and present its contents on the initial click. Ambiguous or unrecognized
ownership must remain explicit rather than silently presenting a mention as the
authoritative decision. A scrollable source surface is required so the user can
read beyond an excerpt. The previously inspected native pointer fixture showed
a source surface immediately on click; the forthcoming real-source and scrolling
behavior requires a new integrated inspection. This clarification supersedes
the earlier requirement to select a result before opening any content.

### Direct, readable record view — user clarification and experiment

The user asked for a single click to show the file's contents on the right,
without first choosing among incidental mentions, and confirmed the same
behavior for specifications and other identifiers. They also approved a
readable Markdown view with a persistent file title and original-source access.
The optional native experiment now opens an identifier-matching ADR decision
file or specification file directly when the observed matching filename is
unambiguous. Other uniquely observed headings are labeled as candidates rather
than authoritative ownership. A genuinely ambiguous owner remains explicit;
a truncated search is labeled incomplete. The source loader reads on the
background worker, checks the recorded file version on each segment and keeps
resolved files bounded to the search's 4 MiB per-file limit. The reader starts
at the matched source position and allows scrolling through the loaded file.

The formatted view uses pulldown-cmark 0.13.6 (MIT, default features disabled)
with a bounded native text/style projection. It presents headings, paragraphs,
numbered and bulleted lists, tables, code, quotes and link destinations; source
mode preserves the original Markdown. Images are represented as references and
are not rendered; links are not yet navigable, mathematics and diagrams remain
source text, and the renderer is not a complete Markdown reader. It does not
fetch remote resources or execute HTML. A persistent title and Source/Formatted
control were inspected in the native window using synthetic records. A synthetic
200-line source was scrolled to its final marker. A main-thread check using
actual PTY output resolved both an ADR and a specification in each authorized
plant, loaded their source and produced formatted text. The final formatted view
has not yet been visually inspected against private plant contents; earlier raw
native checks did open an actual ADR and specification read-only. No shell ran
inside either plant, no plant script ran and no plant file was written.

The experimental capture mechanism was also hardened after review: capture is
explicitly enabled with an absolute output directory, uses no-follow directory
handles, exclusive creation and owner-only permissions, and is absent by
default. The former fixed `/tmp` overwrite path was removed. Three capture tests
passed, including symlink rejection; a native synthetic capture was confirmed
mode 0600. The formatted-reader feature suite passed 15 checks, and the normal
workspace fixture suite passed 40 with four plant-dependent checks ignored by
default. These results do not establish terminal mouse forwarding, selection,
accessibility, complete Markdown, large-document performance, production
process cleanup or release readiness. The new reader is still in the explicitly
invoked comparison experiment, not a finished workspace application.

Follow-up verification: the reader now keeps the document visible when input
returns to a terminal associated with the same project. A native interaction
with synthetic records demonstrated this alongside the persistent title and
formatted presentation. Source mode now contains the document text alone;
its completeness remains indicated in the header. Ordered-list numbering,
strikethrough source markers, later-match scrolling and exact source-copy
behavior have regression coverage. The updated experiment passed 16 release
tests and its explicit PTY-to-source check resolved a recorded heading in each
of the two authorized plants. The check used disposable shells outside the
plants, with inherited shell startup hooks and history paths suppressed; both
plants remained strictly read-only. A later native visual check opened an
actual second-plant ADR directly in the formatted reader and showed readable
content; a second native visual check opened a first-plant specification in
the same manner. Both bounded lookups were labeled incomplete. The ADR's long filename was
clipped in the header, so the complete status is additionally available as a
tooltip; adaptive long-title layout remains unfinished. The temporary capture
of private content was removed after inspection. This is not a complete
harness compatibility test.

The separate local Markdown-reference resolver is an unintegrated experiment:
it performs lexical validation only, rejects encoded links, and requires the
existing no-follow plant reader for any subsequent file access. No document
link navigation is claimed on its account.

Development helper: `workspace/scripts/dev.sh` supports explicitly selected
local Rust, offline locked fixture checks and project-local cache locations on
the tested Apple Silicon host. Fixture doctor, check and 40 tests passed; four
plant-dependent tests remained ignored. An attempted terminal rebuild with an
old FLTK CMake cache tried to install `/usr/local/lib/libfltk_z.a` and was
denied; that file was absent afterward. The helper now refuses terminal builds
until a fresh isolated FLTK build has been verified. A portable toolchain
bootstrap and end-user release are not established.

Subsequent terminal build work: on this macOS host the development helper now
uses a fresh local target and a build-only `sandbox-exec` profile. A deliberate
CMake install aimed at `/usr/local` was denied; an offline build, eight
terminal tests and the PTY self-check passed in the isolated target. The helper
launches the experiment outside that sandbox with the caller's environment
restored. This replaces the earlier disabled-helper state, but depends on a
deprecated macOS facility, rejects custom terminal cache paths and does not
establish clean-machine provisioning or release portability.

The identifier experiment now searches the ADR or specification collection
for matching owner filenames before searching general occurrences. Complete,
unique observed owners open directly; missing, duplicate or incomplete owner
scans fall back to explicitly labeled occurrences. Explicitly choosing an
occurrence loads the full bounded formatted document asynchronously instead of
an excerpt. Synthetic tests cover duplicate filenames including a file without
the token. A native read-only second-plant ADR check showed the scoped result
without the earlier unrelated whole-project incomplete warning; the explicit
PTY check also resolved ADR and specification records in both authorized
plants. Temporary captures of plant contents were removed.

The terminal experiment now maps common control keys, modified navigation and
application-cursor mode through the selected session. On macOS, a native
synthetic-shell check confirmed Ctrl+C interrupted `sleep 60` without the
extra Ctrl+A produced by an FLTK modifier transition, and subsequent shell
input worked. Unit tests cover the observed modifier tuple, ISO backslash,
keypad digits, Ctrl+Space and cursor sequences. This does not establish full
keyboard, paste, mouse, accessibility or coding-harness compatibility.

Terminal lifecycle follow-up: the experimental managed child now has an
event-driven exit observer independent of PTY EOF. Reaping and close signals
are synchronized to avoid signaling a reused child PID. The disposable PTY
self-check observed exit code 7 after a large final output burst, a separate
case where PTY EOF preceded child exit, and reaping; a post-run process check
found no matching fixture processes. Shutdown still guarantees neither cleanup
of arbitrary descendants nor completion of detached cleanup after application
exit. The isolated helper's optional `--plant-links` build passed 23 tests
with one explicitly supplied plant test ignored, and its real-plant PTY check
passed against both authorized plants using only read access.

An independent lifecycle review identified input still queued after shell
exit. The experiment now cancels the writer separately on child exit or PTY
EOF while allowing output to drain, and shows lifecycle state alongside I/O
failures. A synthetic backpressure check and disposable PTY self-check passed,
including forced termination and reaping of a HUP-ignoring child. Bytes already
written to the kernel cannot be recalled. The feature suite passed 24 checks
with one explicitly supplied plant test ignored; descendant cleanup and full
application shutdown remain unverified.

The two FLTK trials now share dark and light palette roles for window surfaces,
buttons, reader text, terminal defaults and pane focus. Light is selected at
startup via `CYPRESS_WORKSPACE_THEME=light`; a persisted product preference is
not implemented. Synthetic native checks of the dynamic trial inspected both
palettes, enabled and disabled controls, visible keyboard focus, shell prompts
and pane borders. They did not inspect the reader, ANSI output, window chrome
or native high-DPI behavior. Contrast calculations and these checks do not
establish accessibility compliance.

During this follow-up, an agent inadvertently rebuilt the old unsandboxed
FLTK target and again attempted to copy `/usr/local/lib/libfltk_z.a`; the OS
denied the operation and the file was absent afterward. Further terminal
checks use the isolated development helper. The old target is not a verified
safe build path.

A later failure-path review replaced infallible cleanup-thread creation with
a bounded fallback. A disposable self-check injected cleanup-worker startup
failure for a HUP-ignoring shell and observed termination and reaping; the
normal self-check also passed. This does not establish cleanup of arbitrary
descendants or guarantee cleanup after the application process itself exits.

Interface fixture follow-up: a simulated console reference now opens its
project's fixture ADR directly in the reader, by pointer or Ctrl+Shift+O,
with a persistent identifier/path and a source toggle. Opening the reader
releases simulated input focus. The navigation sidebar stays visible at
1920×1080; at compact widths it is temporarily hidden while the reader is
open without changing the saved sidebar preference. Off-screen synthetic
renders at 1920×1080 and 700×600 were inspected, and 42 fixture checks passed
with five real-plant checks ignored. These are fixture interactions, not real
terminal links, and the native keyboard/accessibility interface gate remains
open.

A follow-up compact interaction review found that hiding the sidebar also hid
its keyboard navigation and made Inspector toggling appear inert. The fixture
now switches explicitly between compact navigation and the reader, preserves
the wide sidebar preference, and scrolls the active keyboard row into view.
Focused Find and simulated console inputs route workspace shortcuts without
consuming ordinary text. The 1920×1080 and 700×600 synthetic states were
visually inspected; 44 fixture tests passed with five plant tests ignored.
At compact sizes the keyboard-help heading can scroll out of view, and native
focus, screen-reader support and integrated terminal behavior remain open.

The same simulated direct-reader scenario was rendered and inspected at
1920×1080 at 100% and 150% application zoom, 3440×1440 at 100% and 150%,
2560×1600 with 2× backing scale at 100% and 125% zoom, and 3840×2160 at
100%. At the representative 1024×640 logical viewport (2× backing plus 125%
zoom), pane contents now scroll so the simulated identifier remains reachable;
a pointer test exercised scrolling and selecting the correct pane's reference.
The synthetic fixture suite passed 45 tests with five plant tests ignored.
These are off-screen renders, not evidence of native scaling, live terminal
geometry or Windows behavior.

A synthetic specification now exposes its related fixture ADR as a reader
action and Ctrl+Shift+L shortcut, preserving the selected project and terminal
draft while resetting reader search and scroll. Pointer, keyboard and modal
fixture checks passed; this is not yet general Markdown-link navigation.
Separately, a native read-only second-plant ADR check verified the reader's
long filename is visibly abbreviated; the full filename is supplied to the
tooltip, whose native display was not inspected. The temporary private capture
was removed.

Plan integration investigation used only the reviewed seed parser against
the authorized plants as read-only data, with Python bytecode disabled. It
observed 565 canonical increment rows in the first plant and no canonical §9
increment rows in the second plant's default legacy plan. Authored status wording
must be presented as such, not reclassified into readiness or acceptance. The
canonical plan parser's path-based file access can follow symlinks, and the
cycle command can import or execute plant-local tooling, so neither is yet a
safe automatic live projection for arbitrary plants under the current no-follow
trust boundary. No seed or plant tooling was changed.

A standalone FLTK comparison model now represents recursive mixed-axis splits,
stable console/divider IDs, resize ratios, close collapse and zoom/restore.
It has no fixed console-count limit, uses checked ID allocation and fallible
capacity growth, and passed synthetic deep-layout tests. The native FLTK
experiment is still fixed at four panes: native widget ownership, divider
dragging, focus, compact layout and active PTY preservation have not yet been
integrated or verified. The model is comparison evidence, not a production
toolkit selection.

The model has since been connected to an opt-in FLTK dynamic-layout
experiment with disposable shells. On the host, native checks exercised five
independent PTYs, mixed-axis splits and divider resizing, and zoom/restore of
one shell with its PID, variable and prior terminal dimensions preserved. A
compact view switched between live shells; closing the window reaped the five
observed direct children. The expansion back from compact was not verified
with a subsequent terminal-size/PID sample. Shell startup now uses fallible
worker creation and the PTY self-check covered failure to launch an executable
without disrupting existing sessions. This mode has no registered project
association, and native deep nesting, hidden-pane rendering, full terminal
input and arbitrary descendant cleanup remain unverified. It is not the product
or the final toolkit selection.

The dynamic trial now starts without a shell and requires an explicit choice
between two synthetic project directories for each console or split. A native
check verified that opening or cancelling the chooser launched nothing, and
that a Beta shell was created without changing the existing Alpha shell's PID
or directory. The empty test root was removed after both direct shells exited.
The test shells intentionally receive a child-only synthetic HOME; that is not
an environment policy for future real harness launches. Real project
registration, user-configured harnesses and document integration remain absent.

A separate presentation-only Markdown table extractor uses pulldown-cmark and
returns authored source ranges without classifying plan states or acceptance.
It limits input to 4 MiB, columns to 64 and parsed cells including padding to 65,536, with an
explicit incomplete flag; cancellation is checked between parser events.
Synthetic checks cover a 565-row table after 2.5 MB, escaped pipes and Unicode,
fences and limits. It is not connected to the reader or an increment table yet.
An explicitly enabled check subsequently read the first plant's default plan
through version-checked no-follow plant handles, located an authored table of
more than 500 rows and reopened a cell at its recorded byte offset. It executed
no plant code, made no status interpretation and wrote no plant files.

The read-only Iced source preview now has an explicit authored Tables mode.
It loads a bounded, version-checked document on a cancellable background task,
shows eight rows per page and returns to the original raw-source segment. It
labels the result as a snapshot and never converts cell text into readiness or
acceptance. Synthetic loading, error, empty, incomplete, pagination and focus
states were rendered and exercised before live integration. An opt-in
headless reader check opened the first plant's default plan and found a table
with at least 500 authored rows using no-follow plant handles. This is generic
GFM table presentation, not yet a structured canonical increment view; native
OS focus and the remaining inspection surfaces remain unverified.

Independent review found that console launch or close could retain a table
from another inspection project. The fixture now cancels and clears table state
on actual project changes and when the reader closes, including pending-worker
results. The extractor also counts parser-synthesized padded cells against its
work limit, and marks a retained valid prefix incomplete when invalid UTF-8 is
encountered across the scan boundary. An opt-in headless first-plant plan
reader test passed again after these changes using only version-checked,
no-follow reads.

The separate native reader experiment now supports pointer activation of
bounded project-relative Markdown links and same-document anchors. Synthetic
native checks covered navigation, selection dragging, inert external links,
missing-file recovery and preserving terminal input focus. Linked documents
load through no-follow, version-checked plant reads; the interface labels
loaded content as a snapshot. Keyboard activation, screen-reader link roles,
general Markdown fidelity and integration with the Iced workspace remain open.
The feature-enabled terminal experiment passed 36 tests with one explicit
real-plant test ignored.

An opt-in accessibility trial for the dynamic window now exposes named toolbar
and chooser controls through AccessKit. PID-scoped macOS AX actions opened and
cancelled the chooser, launched and split synthetic consoles, toggled zoom and
switched panes; labels, roles, enabled states and tree changes were observed.
Keyboard activation and chooser focus return also worked in the tested window.
The adapter still reported `AXFocused` as false despite that keyboard behavior.
Source review found that the pinned wrapper does not forward native host focus
to the macOS and Unix AccessKit adapters. Unix initial screen bounds and a
resize-callback retention issue are also unresolved. Terminal contents,
VoiceOver, other platforms and full accessibility remain unverified; this is
not a compliance claim.

The opt-in dynamic trial subsequently added individually named accessible
console nodes with stable identities. A macOS native check focused Synthetic
Alpha and Beta independently, verified selection/focus metadata, rejected a
stale hidden pane while zoomed, and observed separate shell exit codes after
targeted input. Terminal text, caret, selection and output announcements are
not exposed yet; VoiceOver and other platforms remain unverified.

A subsequent macOS-only adapter experiment uses the pinned direct AccessKit
adapter and synchronizes key-window focus on existing FLTK event-loop wakes;
it adds no idle timer. PID-scoped native checks observed focused state for the
chooser and its origin, and true → false → true when two synthetic trial
windows exchanged focus. Attachment still occurs after FLTK shows the native
window, and VoiceOver, terminal-grid accessibility and other platforms remain
unverified. Unix bounds and wrapper-retention findings remain open.

Terminal color follow-up: the shared palettes now drive default terminal
colors in both native trials, and explicit terminal RGB and indexed overrides
remain authoritative. The experimental cursor respects OSC 12 and resets via
OSC 112. Color queries are not answered: the pinned terminal engine's queued
event lacks the color snapshot needed to preserve query ordering when later
mutations arrive in the same parser batch. The current feature suite passed 43
tests with one opt-in real-plant test ignored.

Resource review identified two reachable allocations in the pinned terminal
dependencies outside the trial's bounded PTY queues and scrollback: an
unterminated OSC payload can grow VTE's internal buffer, and repeated
zero-width characters can grow one Alacritty cell. No supported configuration
caps either path. They remain unresolved; the trial must not be described as
fully memory-bounded. Any mitigation must preserve accepted terminal data or
surface a clear overload failure, rather than silently truncating it. VTE's
synchronized-output timeout also needs an event-driven deadline in the trial.

The trial subsequently gained one shared one-shot deadline for synchronized
output across visible and hidden sessions. Synthetic checks covered timeout
release, deferred replies and explicit synchronized-update completion. The
timer is removed on exit; native timing and sustained-load performance remain
unverified. The two dependency allocation risks above remain open.

A later terminal comparison patch addresses those two per-item allocation
paths. The trial uses a documented local patch of pinned VTE 0.15.0 to stop
before retaining more than 64 KiB of OSC payload or adding more than 64
zero-width characters to one cell. The pane reports the limit, keeps the
accepted grid prefix and closes the affected PTY; later output and queued
replies are discarded explicitly. Both defaults can be tightened by
environment settings. Synthetic ordinary, split, repeated-character and
synchronized-output checks passed, as did the vendored upstream tests. The
patch carries upstream licenses and checksum; its engine-targeting assumptions
must be rechecked on dependency updates. This limits individual allocations,
not total memory or processing across panes, grids and all engine features.
An independent review checked upstream provenance, licenses, accepted-prefix
ordering and zero-width targeting. A fixed-buffer `no_std` edge found in that
review was corrected and exercised separately. The current feature suite
passed 49 tests with two explicitly skipped checks; the synthetic PTY check was
run outside the build sandbox, and the explicit real-plant identifier check
passed after integration using read-only plant access.

A subsequent security review tightened the shared reader's excluded-directory
check for ASCII case variants on case-insensitive filesystems. It also disabled
link and anchor activation for incomplete or lossy document snapshots, where
a clipped definition could otherwise name the wrong target. The feature suite
passed 38 tests with one opt-in real-plant test ignored; the new checks used
synthetic files only.

Terminal interaction follow-up remains confined to the FLTK comparison, not a
selected production stack. It now routes supported mouse reports to the
terminal application and provides local selection and scrollback when reporting
is inactive. A synthetic PTY check observed ordered mouse press, drag, release
and wheel bytes; selection copying was exercised with an injected destination,
not the system clipboard. A macOS paste implementation uses the native
pasteboard's length-delimited UTF-8 data, rejects malformed or oversized input,
and queues input against the intended console. Focus changes cancel pending
paste. Synthetic checks cover the encoder and input ordering; live clipboard
behavior and native pointer interaction still require verification. The latest
feature suite passed 71 tests with three explicitly skipped checks. These
results do not establish full terminal compatibility or bounded total memory.
An independent follow-up found that a copy event in the same native event
batch could change the clipboard before a preceding deferred paste read it.
Copy and paste now share the ordered input queue, with native clipboard calls
outside widget callbacks; synthetic tests cover that sequence and cancellation
while a read is in flight. External applications can still change the clipboard
before the deferred read. The feature suite passed 75 tests with three ignored;
live clipboard behavior remains unverified.

A held terminal mouse gesture now queues a release to its original console on
focus loss when the reporting mode is unchanged, and reports a queue refusal.
The feature suite passed 76 tests with three ignored; the relevant synthetic
PTY test also passed outside the build sandbox. A PID-scoped native keyboard
test reached the disposable shell, but injected pointer events produced no
terminal bytes, so native mouse delivery and selection remain inconclusive.

A separate opt-in dynamic-layout fixture now combines synthetic consoles with
a synthetic right-hand ADR reader. It exercises direct identifier activation,
formatted and source views, a compact full-width reader, focus restoration and
discarding results from an obsolete console/request. A focused test run passed
52 tests with two PTY checks excluded by the build sandbox. This fixture reads
no real plants; rendered native interaction and integration of the existing
read-only plant reader into dynamic panes remain outstanding.

Native fixture inspection subsequently used the trial's own opt-in capture
because macOS Screen Recording permission was unavailable. At 1150×675 the
synthetic title, project path and readable reader appeared beside a shell; at
900 pixels wide the reader occupied the work area and scrolled. Keyboard Tab
and Space opened the reader, input was not sent to the hidden terminal while
the reader held focus, and Escape returned focus to the same shell. The injected
shortcut for opening the reader did not activate it in that test. These are
fixture observations, not verification of real plant content or pointer input.

The opt-in dynamic trial now connects the existing read-only identifier
resolver and formatted/source reader to a console's explicit plant mapping.
Its shells use separate private temporary directories, and real-plant modes
disable fixture capture and reject a scratch base within either plant. Focus
and request epochs guard against same-batch input and stale results, including
switching away and back. The default suite passed 56 tests with two ignored;
the plant-links suite passed 80 with three ignored, and the synthetic PTY
self-check passed outside the build sandbox. A separate read-only owner lookup
passed against both authorized sibling plants. Native pointer-to-reader
interaction against those plants remains unverified. Temporary-directory
ancestry is checked at startup, not held as a filesystem sandbox against
concurrent same-user pathname replacement.

An independent review identified a held-mouse edge during synchronous reader
focus handoff. The handoff now blocks new input immediately and sends the held
gesture's release to its original console through the ordered input queue.
The plant-links suite passed 81 tests with three skipped, and its focused
synthetic PTY check passed separately. Native pointer behavior remains
inconclusive.

The dynamic trial now offers a keyboard reference picker (Control+Shift+F8)
for identifiers in the selected terminal's visible grid. It bounds candidates,
excludes concealed or effectively invisible cells, checks wrap boundaries, and
rechecks the selected exact token after processing pending output. Console and
native-window focus changes invalidate stale actions. Synthetic native checks
opened a selected SPEC and exercised empty, compact, focus-return and title
fitting states. PID-scoped keyboard tests also used a recorded identifier from
each authorized sibling plant while shells remained in private temporary
directories. Accessibility inspection did not expose the real reader text,
so these checks establish interaction and focus, not visual correctness of
the real contents. The feature suite passed 89 tests with three opt-in checks
ignored. Mouse activation and full screen-reader accessibility remain open.

The opt-in accessibility trial now exposes the reader heading, status and
bounded 4 KiB text sections with navigation, Source and Back controls. Native
synthetic checks exercised paging, stale accessibility actions, focus and
source navigation. A PID-scoped native check opened Casa ADR-0036 and Quick
SPEC-0007 using read-only plant access; for each, the non-editable accessibility
text for Source exactly matched the first 4,093 bytes of the resolved canonical
file, and formatted text was nonempty and distinct. No plant content was saved
or logged. The plant-links suite passed 92 tests with three opt-in checks
ignored; the default-feature check passed. Full documents, formatted fidelity,
VoiceOver speech and native pointer activation were not established by these
checks. Paging uses bounded byte extraction rather than the pinned toolkit's
leaking text-range wrapper, and action revisions are rechecked on application.

An opt-in synthetic contextual inspector now exercises grouped engineering
navigation, explicit unavailable states and per-project selection. Native
macOS fixture checks covered separate Alpha/Beta navigation, accessible options,
focus transfer during compact resizing, and restoring an open reader or the
same terminal. A 730×200 content capture showed positive-sized navigation;
the subsequent removal of a clipped duplicate toolbar status was compiled but
not captured again. The plant-links suite passed 98 tests with three opt-in
checks ignored. This is still a fixture: it does not yet load real project
overview or engineering collections, and it cannot be enabled simultaneously
with the real-reader trial.

A subsequent integrated native batch connects the contextual inspector to
read-only specification, development, decision, design, graph, architecture,
runbook and general document catalogs. Overview shows recorded version metadata;
verification status remains unavailable. Listed paths carry a file version,
excluded directories are consistently skipped, and scans report incomplete
results at their cap. PID-scoped native keyboard/AX checks exercised all eight
routes on each authorized plant; a Casa decision and Quick specification
Source view each matched the first 4,093 bytes of the listed canonical file.
Shells used private temporary directories, and no plant content was logged or
captured. The feature suite passed 102 tests with three opt-in checks ignored;
native mouse activation remains unverified.

The separate Iced inspection trial gained bounded local literal Markdown
search, versioned hits and cancellable background result opening. A synthetic
APFS regression verified change-time detection after a same-size rewrite with
restored modification time. The Iced search remains experimental and requires
native integrated interaction checks.

The dynamic native trial now also exposes bounded project Markdown search and
opens verified results at their source byte offset. PID-scoped keyboard/AX
checks searched both authorized plants and independently confirmed the query
bytes at the reported offsets; shells remained in private temporary folders.
The shared reader gained width-aware table formatting, clearer list and code
presentation, and dynamic local-link navigation with keyboard/AX controls.
Synthetic native checks covered anchors, missing and relative links, focus,
stale link actions and a 730×200 content area. AX jumps use actual UTF-8 section
boundaries; multi-page anchor jumps have automated coverage but were not
exercised natively. The terminal suite passed 113 tests with three opt-in
checks ignored. Native pointer activation and spoken VoiceOver remain untested.
The Iced search follow-up also moved document-local next-match opens off the UI
thread and preserves valid matches when surrounding preview bytes are lossy;
its synthetic suite passed 81 tests with seven opt-in checks skipped.

The dynamic trial now includes session-local registration and explicit launch
for user-selected projects, with stable identities, alias handling and recovery
of a moved directory. The launcher checks the selected directory identity,
uses it as the child's working directory, and preserves the user's environment.
It performs launch preparation on one background worker and uses authenticated
local startup signaling with UI-owned execution authorization. Cancellation,
stale form actions and focus changes are checked before authorization. Native
tests used disposable directories, including names with `|` and `&`, and
verified two distinct working directories, inherited HOME and environment,
failed-interpreter reporting, stale actions and direct-child cleanup. The
authorized sibling plants were not used for those launch tests. A startup EOF
cannot perfectly distinguish a helper dying immediately before exec from a
target exiting immediately afterward; the interface reports that uncertainty.
Registration is session-local and has not become a release-ready product.

Individual console close and shared-deadline window shutdown were added. A
disposable PTY check reaped two uncooperative direct children while a third
remained usable. Cleanup does not guarantee containment of arbitrary
descendants, detached jobs or forced process termination. PTY resize error
handling and retry remain open. The release test suite passed 125 tests with
four opt-in checks skipped; the focus/authorization ordering also has a
deterministic regression. Cross-platform behavior and real harness execution
remain unverified.

The registered-console trial now uses the selected console's stable project
identity for read-only inspector, search and reader context. Native checks with
two disposable CYPRESS folders verified project-specific results and restored
navigation; a non-CYPRESS folder showed records unavailable. Private local
preferences now retain validated folder registrations and window dimensions,
with no automatic process restart. An integration check verified restart,
rejection and explicit removal of a replaced folder, and zero reopened
consoles. The preference and metadata
workers are bounded; a filesystem call stuck in the operating system cannot be
cancelled and can exhaust the available worker slots. The latest release suite
passed 138 tests with five opt-in checks skipped.

PTY launch and resize now use the projected pane dimensions, including logical
pixel size. Failed resize preserves the last applied grid, reports the error,
and retries a bounded number of times. A disposable PTY observed 31×102 at
startup and 29×90 after resize with corresponding kernel pixel sizes. Whole
console retry and containment of arbitrary descendants remain unresolved.

The native reader now offers a filterable authored outline of Markdown
headings and table rows, with Source jumps. It does not interpret readiness,
acceptance or schedule semantics. PID-scoped read-only checks followed an
outline entry to the exact Source line in a specification and a development
plan from each authorized sibling plant, with disposable shell roots. The
outline is unavailable for incomplete or lossy snapshots; the full formatted
snapshot limit is 4 MiB. The release suite passed 146 tests with seven opt-in
checks skipped.

Terminal interaction gained application-keypad encoding, alternate-screen
wheel handling and primary-screen history navigation. A disposable PTY check
covered ordered keypad, wheel and bracketed-paste bytes. The local scroll
ordering after a queued paste still has a known edge when already in history;
the subsequent FIFO changes addressed it in disposable PTY checks. Native
GUI mouse and live clipboard behavior remain unverified.

Large files and smaller files whose decoded content exceeds the full-snapshot
limit now use bounded, version-pinned Source pages with Previous, Next and Go
to byte. Recent page ranges are restored exactly, UTF-8 boundaries are
preserved, and a changed file leaves the last loaded page visible with a stale
indication. A native disposable-file check covered content beyond 4 MiB,
malformed text and modification during paging. Whole-file formatting and
Outline remain unavailable for paged or lossy content. The latest release
suite passed 154 tests with seven opt-in checks skipped; the four earlier
real-plant specification and plan Source journeys were rerun read-only.

An experimental Apple Silicon trial archive was built from a frozen earlier
snapshot, with an offline build, dependency material and checksums; the unpacked
binary passed a local disposable-PTY smoke check. It predates subsequent layout
work and is not a supported release. Independent review identified source and
metadata staging boundaries that need hardening before its provenance or
redistribution can be relied upon. Clean-host execution, signing, notarization
and complete license review remain unverified.

The subsequent stopped-pane fixture restores split directions, ratios and
selection without starting processes. A native disposable restart check
verified a valid stopped pane, an unavailable replacement directory and one
explicitly started child. Revision-conflict, damaged-layout recovery and
numeric-revision exhaustion have automated coverage, including a versioned
upgrade that older preference writers reject before modifying the layout.
The experimental packager was hardened after review, but its earlier archive
predates those changes. Thirteen included dependency archives lacked detected
standalone or embedded full license texts; redistribution clearance remains
unverified.

The optional local Apple Silicon workspace now uses the integrated FLTK path
as its default entry point, with the existing macOS accessibility adapter.
The default opens registered workspace state and leaves restores stopped.
The Iced interface fixture and fixed terminal trial remain explicit modes.
On macOS arm64, a PID-scoped accessibility probe observed zero children
in a fresh workspace and on two restores with disposable preferences. The
restored layout retained pane proportions and selection, exposed a replaced
folder as unavailable, and started one child only after explicit confirmation.
Conflicting fixture selectors in the environment did not change normal
startup. Unknown, extra and non-UTF-8 options failed before opening a window.
The locked helper suite passed 162 tests with seven opt-in checks skipped.
This launch choice does not close the interface gate or establish a
production toolkit or distribution decision.

### Default native workspace performance baseline

Measured the current no-argument integrated workspace in a locked, offline
release build on Apple M2 (Mac14,7; 16 GiB; macOS 27.2.1, build 26B131).
The single-job build took 2m10s, including its initial native FLTK build.
The measured binary SHA-256 was
`61857085d83bff052254175d67f9d2804ad795f4be4da214039f64f44685a3a5`.
It includes the default registered workspace and macOS accessibility adapter.
It predates the subsequent terminal accessibility review surface.

The benchmark used private preferences, a 1180×800 window, disposable
projects and the default registered-console launch path. Stopped panes
were seeded into preferences and started explicitly. Direct PTY children
were small native test executables. They waited when idle and, when signaled,
wrote 8 KiB blocks of short ASCII lines to the PTY for about eight seconds.
Each active writer offered about 0.57–0.59 MiB/s before PTY newline processing.
This measures one controlled output workload, without project scripts,
external services or real plant access.

| Scenario | Workspace CPU | Workspace median RSS | Direct children CPU | Direct children median RSS |
| --- | ---: | ---: | ---: | ---: |
| Empty, idle | 0.15% | 98.91 MiB | — | — |
| One console, idle | below resolution | 99.95 MiB | below resolution | 1.59 MiB |
| Four consoles, idle | below resolution | 99.95 MiB | below resolution | 6.38 MiB |
| One of four consoles writing | 40.49% | 101.81 MiB | 0.46% | 6.38 MiB |
| Four consoles writing | 96.62% | 108.94 MiB | 1.70% | 6.38 MiB |

CPU is the change in process CPU time per wall time, with 100% equivalent to
one core. Each sample window was about 6.5 seconds. RSS is the median of six
roughly one-second samples and includes resident shared mappings. Child figures
sum the direct processes' RSS and CPU separately. The four-writer workspace
peak sampled RSS was 109.00 MiB.

In the consolidated run, spawn to first accessible window took 242–269 ms
and the New console control appeared at 315–346 ms. A preliminary first start
took about 454 ms to the window. Four explicit launch workflows took 61 ms
median and up to 74 ms from Start console through the scripted form to an
accessible terminal node. Normal close from the empty, one-console, four-console
and reader cases took 38–57 ms and reaped every test child.

Sixteen AX Next console actions while idle took 3.6 ms median and up to 8.3 ms
from activation to the changed selected-project label. A separate four-writer
episode took 18.6 ms median and up to 346 ms for the same action. That traversal
lasted 8.22 seconds and extended slightly past the writer window. A preliminary
run also observed a loaded switch above 280 ms. The high-load tail is visible
in these observations even though most individual AX switches were faster.

Opening the first Source page of a 7,680,035-byte synthetic UTF-8 Markdown
document took 64 ms from the verified catalog row. Twelve Next chunk actions
took 53 ms median and up to 65 ms to expose the changed byte range. These are
paged Source timings. They do not measure formatting an entire large document.

These are short local observations on one machine, with wall times observed
through polling and AX queries. They do not measure rendered frame rate,
end-to-end keyboard latency, compositor cost, maximum lossless terminal
throughput, arbitrary shell workloads, cold-system startup or another OS.

A separate four-writer diagnostic used the same binary and a three-second
`sample` at a requested 10 ms interval. Of 224 captured main-thread stacks,
192 passed through terminal grid drawing, largely FLTK text drawing through
Quartz and CoreText. Eight had PTY receive and VTE processing on the stack.
These are wall-stack observations rather than CPU accounting. They identify
terminal glyph drawing as the first place to investigate the loaded tail.

In the same diagnostic, `vmmap -summary` reported a workspace physical
footprint of 50.2 MiB with four idle consoles and 64.5 MiB during output,
with a reported peak of 73.5 MiB. Default malloc zone resident size rose
from 13.1 to 18.8 MiB. The CG Image region's resident size rose from 32 to
1,712 KiB. Region totals identify categories, not individual allocations
or evidence of a leak. The footprint and process RSS use different
accounting and should not be added. No rendering or memory optimization
was applied from this diagnostic.

A follow-up A/B test evaluated a direct FLTK draw path for single-cell ASCII.
It retained the same baseline and cell clip and left wide and combining glyphs
on the existing path. Unadjusted multi-character drawing would use the font's
natural advances and change the grid positions, so it was not tested as a
replacement. The two renderer versions produced identical RGB output in
115,498-pixel Quartz offscreen captures and native-window captures with both
palettes. The fixture included ANSI colors, inverse, underline, selection,
a cursor, wide and combining text, and clipped cells.

Separate release builds were tested in control/candidate/candidate/control
order with the same four-writer workload. Workspace CPU samples were 97.7%
and 96.3% for the existing renderer and 96.1% and 96.3% for the candidate.
The eight-switch medians under load were 288–305 ms for the control and
275–277 ms for the candidate. Maximums overlapped at 304–325 ms and
310–319 ms, respectively. These short runs did not establish a meaningful
CPU or latency improvement. The candidate was removed; the renderer keeps
the existing draw path.

The macOS workspace now provides an explicitly requested, bounded terminal
screen review for accessibility. It freezes visible text until refresh, masks
cells that are not rendered, and exposes caret or selection when available.
Native synthetic checks covered opening, refresh, masking, caret removal on
exit and dismissal; spoken VoiceOver and native mouse-selection exposure remain
unverified. Input-order hardening keeps paste, scrolling and selection in FIFO
order and prevents Enter from submitting a line after a rejected paste until
an ordered retry or Ctrl+C recovery. Disposable PTY checks covered those
sequences; the system clipboard was not used. The integrated suite passed 173
tests with eleven opt-in checks skipped.

### Live workspace appearance

The registered native workspace footer exposes Dark and Light themes and
terminal text sizes from 12 to 20 points in two-point steps. Ctrl+Shift+F10
moves keyboard focus from a running console to the appearance controls.
Changing a palette redraws existing FLTK widgets and the terminal palette and
sets the appearance of the workspace's native macOS window. Registered
project, pane, reader and process state are retained. The size control affects
terminal text only. Its logical cell dimensions are used by rendering,
pointer hit testing and the PTY; failed resize retains the last applied
geometry. A hidden console adopts the current size when it is shown.

Theme and terminal size are optional fields in the private preference file.
They are written independently through the existing worker with the same
no-follow path, lock and atomic replacement rules. Older configurations
restore with default appearance until the user selects a preference.
A saved appearance is recorded in schema v5 to prevent older writers from
discarding it. If the worker disconnects, outstanding appearance changes
are reported as unsaved.

Native synthetic captures were inspected at 730×540, 1180×680 and
1920×1080 with both palettes. A separate PID-scoped test of the registered
workspace exercised keyboard focus, palette switching, the size limit,
reader access and reopen with private preferences. On the 1920×1080 run,
one disposable shell-free child reported 183×56 cells and 1647×952
logical PTY pixels at 14 pt, then 127×40 and 1651×960 at 20 pt without
relaunch. Restoring the saved Light theme and 20 pt did not reopen the
child. The available screen had a 1× backing scale. External screenshots
of the integrated window were unavailable, so the visual observations
come from the native synthetic fixture. A native 2× display remains untested.

### Authored engineering collections in the native inspector

The native inspector groups engineering records, evidence and handoff,
architecture and operations, and discovery. Overview shows the recorded
CYPRESS version and opens the plant's authored `docs/graph/index.md`.
Verification opens `docs/graph/runbooks/verification.md`. Evaluations,
Sessions, API, Data and Runbooks use their authored graph locations. Sessions
omits the shipped blank session form by basename, with case-insensitive
matching. The form remains available from All documents and Development
documents. These collection views report document availability, using the
plant-authored source for plans, procedures and handoff records. They do
not compute readiness, acceptance or test outcomes, or execute commands.

The same descriptor-relative no-follow path traversal serves catalog/search
discovery and reader opens. Its scope matches the foreign directory markers
in `tools/plant_walk.py`: a descendant seed stamp or all three seed-checkout
markers put that subtree outside the current plant. Catalog publication
rechecks the scope and version of each listed row; a read checks its path
and file version again after reading. Detected changes are rejected or
reported as incomplete. This is snapshot validation, and filesystem changes
can still occur between a final check and publication.

A native synthetic compact-window check verified Sessions pagination,
incomplete Evaluations, empty API, unavailable Data and the Verification
record. A PID-scoped native read-only check then opened Source through
all seven authored views in both authorized sibling plants. The console
children's working directories were verified under private temporary
scratch. No plant scripts, Git commands or captures were used in those
checks.

### Selected-project filesystem synchronization

The registered macOS workspace uses one blocking Darwin kqueue worker for the
selected project, the active collection and the open document. It watches a
bounded set of no-follow ancestor and file descriptors and coalesces vnode
notices. Changing the selected target retires the previous subscriptions
and discards stale updates. Directory changes re-resolve missing or replaced
children, and the worker verifies registered root, graph and seed-marker
identity around setup. Window shutdown signals the worker without waiting
for a filesystem call that may be stalled in the OS.

An observed catalog change schedules a bounded latest-only rescan. The
inspector's Refresh action rechecks metadata and the selected collection
when a change falls outside live coverage. An open document retains its last
visible snapshot when its source may have changed. Source navigation pauses
until Refresh opens a verified current snapshot. A failed refresh leaves
the prior text available. Explicit refresh reopens the document at its
beginning because old link and search offsets may refer to a different
version.

The watches are nonrecursive and vnode notes are coalescible hints. They can
miss changes outside the watched parents, and they provide neither an
ordered filesystem log nor evidence that a writer has finished an edit.
Late concurrent changes can occur after a version check. Manual refresh
remains available when watch attachment fails or a scope is unavailable.

Darwin watcher regressions verified atomic file replacement, deletion,
inactive target isolation, missing collection rearming, and graph-ancestor
replacement. A process-free native accessibility probe on a disposable
registered folder verified last-snapshot retention, explicit reload,
deleted-file recovery, automatic catalog addition, seed-marker replacement
and an atomic whole-`.cypress` directory swap. The locked suites passed
190 native tests and 89 Iced tests, with 16 and seven opt-in checks skipped.
No sibling plant was used in this verification.

### Frozen macOS arm64 package and dependency notices

A local experimental archive was built from frozen application sources with a
locked, offline, single-job release build. Its SHA-256 is
`2b4ee9fa01e3a64bea3478cfeb5c70009cdcc8b77d3fd25bdc3ba93ee4bb96c3`.
The archive includes source checksums, build metadata, the locked registry
archives and notice sets for all 73 Cargo registry dependencies. Thirteen
dependencies use supplemental notices whose contents were checked against
pinned upstream Git blobs at intake. The offline packager verifies the text,
crate and upstream manifest digests against the reviewed provenance records.
The objc2-encode upstream statement retains its Apple SDK licensing caveat.

A local verifier checked the archive and source checksums, then extracted the
arm64 executable and verified its ad-hoc signature. Both disposable PTY
self-checks passed with a fresh HOME, a private temporary directory and a
system-only PATH. A PID-scoped accessibility check opened the no-argument
registered workspace with no child process and closed it. This archive
predates the native terminal resize focus fix. Clean-host execution,
distribution signing, notarization and redistribution clearance remain
unverified.

### Authored structure for specifications and plans

The native reader outline now separates headings from tables and applies the
text query within the selected view. Table rows expose compact authored
labels, an accessibility list announces the active row, and activation opens
the original Source location. The filter indexes up to 1,024 UTF-8 bytes per
entry. It marks results incomplete when an entry exceeds that bound.
Formatted view retains navigation for supported local Markdown links.

The inspector offers **Default plan file** as an exact, versioned read of
`docs/graph/plans/grill.md`. This opens the seed's default plan path directly
even when hundreds of ledger files precede it in Development. The other
Development records remain available. File presence and authored table cells
carry no inference about which plan is active, whether it was accepted,
contract coverage, or the execution schedule. The packaged workspace has
no bounded data-only canonical linter interface and does not execute
plant-local copies of the linters.

The locked native suite passed 194 tests, with 16 opt-in checks skipped.
A PID-scoped disposable fixture verified keyboard selection announcements,
opening source at a contract and increment, and following a local evidence
link. Read-only native checks opened an authored contract and increment in
both authorized sibling plants. Their disposable consoles ran from private
scratch directories. No project scripts were run.

### Recorded Git HEAD and changelog in Overview

Overview opens the authored graph index and changelog separately using the
versioned reader. Its metadata card includes the recorded CYPRESS version and
the local HEAD branch or detached object when readable. The selected catalog
worker reads at most 1,024 bytes from a regular `.git/HEAD` after no-follow
directory traversal, then checks the file and plant identity again. Git-file
pointers to linked worktrees and unsupported HEAD contents show unavailable.
The workspace reads no Git configuration or index and runs no Git process.
Working tree status remains unavailable.

The registered macOS overview watches the selected checkout's Git directory
and HEAD when the descriptors can be attached. A changed HEAD version requests
another bounded snapshot. Unrelated Git-directory changes leave catalog rows
available without reloading them. When only HEAD or watcher health changes,
the status updates independently of the records. A changed catalog preserves
the focused record by path when that record remains available. Watch
attachment failure has a separate status, and Refresh remains available.
Visual metadata elides per line with
the full description accessible by tooltip and accessibility. An incomplete
overview catalog has its own status line.

The locked terminal suite passed 202 tests, with 18 opt-in tests skipped.
The native synthetic fixture verified metadata placement and project changes.
A process-free registered fixture observed HEAD creation and atomic
replacement. Both sibling plant probes verified HEAD against a separate
descriptor read and opened the authored changelog Source. The disposable
console working directories were outside the plants.

### Scoped terminal references

The native terminal picker and pointer gesture recognize qualified spec
contracts, ordinary dotted node identifiers and explicit plan or increment
Markdown paths. They accept complete visible tokens from the selected
console. Distinct case-sensitive scoped paths remain distinct choices.

Qualified contracts use the existing versioned specifications catalog and
the reader's CommonMark outline to find an authored Contract or Failure
heading in the named specification. Fenced examples and unrelated
specifications do not establish a match. Multiple declarations require a
choice, and scan limits are explicit. Dotted node identifiers resolve to
candidate filenames under the ordinary node directory. Exact plan and
increment paths use the same project-confined reader. Legacy ADR and
specification filename matches open automatically only when the record has
a matching authored title. The workspace runs no plant linter or script
for these lookups.

Native keyboard checks verified all three new forms in a disposable fixture
before connecting the resolver. Read-only PID-scoped checks then opened a
qualified contract, node candidate and exact plan path in both sibling
plants. The Quick check used an actual increment ledger file. Console
working directories were verified outside both plants.

### Native workspace visual polish

Dark and Light now use coordinated slate surfaces, a cypress accent for
primary actions and selected project identity, and inset toolbar and footer
controls. Each stopped and running pane shows its project name. The full
registered path and unshortened terminal diagnostic remain in the pane
tooltip. Important workspace notices move to a wrapping footer when they
cannot fit in the toolbar. Input focus uses a stronger outline than selection. Launch,
Arrange, Reader, Inspector and terminal Review use the same typography and
controls. The compact toolbar still fits the 730-pixel logical window.

Window-only captures compared the actual default app before and after the
changes using disposable registered projects. The final probe exercised
stopped and running panes, theme switching, reader and inspector views,
terminal Review, Arrange and launch-form feedback at the minimum window.
Captured content ranged from 730×200 to 1920×1048. The host exposed a 1×
backing scale, so native 2× rendering remains unverified. A temporary capture
hook was removed from the source and build after inspection. The locked
terminal suite passed 215 tests, with 18 opt-in tests skipped.

### Project-local tool bootstrap

The native macOS arm64 helper can provision pinned official Rust/Cargo
1.100.1 and CMake 4.1.3 archives into the checkout. The default bootstrap
uses only a local cache. Archive network access requires the explicit
`--online bootstrap` invocation, and normal builds still default to locked,
offline Cargo. Existing installations are preserved. Xcode and Apple's SDK
remain host prerequisites. The tracked development guide describes the
artifact pins and the checked Rust and Kitware release signatures.

Twelve disposable tests passed for malformed/partial archives, filesystem
escapes, bounded extraction and exclusive publication. The official cached
CMake archive passed fresh local staging and strict signed-bundle and version
verification. The complete Rust archive was signature-verified and audited
read-only for projection and limits. The existing Rust installation passed
the version and target probes, and was not reinstalled. The default local
`doctor` and locked offline `check` passed. No large archive was downloaded
again, and no global tools or plant paths were modified.

Bootstrap review added offline, non-writing tool probes with bounded time
and output, no child forks, strict exit checks and redirected-path rejection.
The archive reader bounds XZ decoder memory, decompressed bytes, and tar
control records. It rejects global PAX metadata and discards processed member
metadata. Downloaded archives are published to the shared cache after
verification on a different inode from the extraction snapshot. Nineteen
bootstrap tests passed.

The bootstrap extractor also rejects GNU sparse metadata in local PAX
headers before the standard-library sparse decoder can start. The
oversized sparse-map regression passes in the 20-test bootstrap suite.

The existing `tests/test-install-kernel-modes.sh` passed with Python 3.14 on
PATH and no Rust or Cargo on PATH, using its own disposable seed and plant
copies. An initial run with only system paths failed because macOS's system
Python is below the existing CYPRESS 3.14 floor; that run does not establish a
workspace dependency. This check covers the installer modes it exercises,
not the entire CYPRESS regression suite.

Canonical readiness, acceptance and recorded usage projections remain
unavailable. The current cycle tool can execute adjacent project Python, run
Git and follow record-supplied paths; it is not safe to invoke against an
untrusted plant without a confined data-only adapter. The canonical session
metrics tool can read two supplied files without project code, but an isolated
synthetic 6 KiB input produced approximately 275 KiB of JSON assembled before
output. On this host the tested Python rejected RLIMIT_AS, RLIMIT_DATA and
RLIMIT_RSS limits, so a hard worker-memory bound was not established. The
workspace continues to expose authored records without inventing computed
readiness, acceptance or token usage.

### Native toolkit comparison and implementation choice

On 2026-12-07 the [crates.io index for iced_term](https://index.crates.io/ic/ed/iced_term)
listed 0.8.0 as the newest release and 0.6.0 as the newest supporting the
fixture's Iced 0.13.1. The source review matched the published crate
checksums for both versions. The 0.6.0 archive was read in memory and
0.8.0 was already in the isolated dependency cache. Its published source
identifies upstream commit `e0e90be2c160bd68f1bf544a51bf772d75b98ffc`.
[Iced 0.14.0](https://docs.rs/crate/iced/0.14.0/source/Cargo.toml) requires
Rust 1.88. Iced and iced_term declare MIT. The native stack pins FLTK's
Rust binding 1.5.23 (MIT), Alacritty Terminal 0.25.1 (Apache-2.0) and
portable-pty 0.9.0 (MIT). The package's existing dependency notices cover
the separate bundled FLTK toolkit and other native dependencies.

The existing Iced fixture covers pane interaction. Iced 0.14
[PaneGrid state](https://docs.rs/iced_widget/0.14.2/iced_widget/pane_grid/state/struct.State.html)
provides split, drop, resize, close, maximize, restore and adjacent-pane
operations. Those APIs can support pane geometry. Independent PTY ownership,
stable project identity, resize signaling and focus routing still belong
to the application.

| Required behavior | Stock iced_term finding |
| --- | --- |
| Explicit session launch in a selected working directory | 0.8.0 passes program, arguments, working directory and environment overrides to Alacritty's PTY. 0.6.0 has no working-directory field. 0.8.0 creates a PTY at a fixed initial terminal size and resizes from widget layout afterward. |
| Configurable bounded scrollback with one history | Both versions use the engine's default configuration and retain a cloned terminal grid including scrollback. In 0.8.0 each handled command calls sync and redraw, and sync clones the grid while holding the terminal lock. The 0.8.0 settings have no history limit. |
| Project-scoped identifier clicks | Built-in URL detection and external opening have no corresponding application-owned token-click callback. The backend calls the platform opener on the link gesture and can panic on opener failure. A replacement hit-testing surface and link policy would be necessary. |
| Full-screen mouse and input ownership | 0.8.0 implements selection and normal/UTF-8/SGR mouse encoders. Its view only emits press/release for the left button, handles motion reporting only while dragging, and ignores releases outside the pane layout. These paths do not cover the existing application mouse contract. |
| Bounded retirement | 0.8.0 backend drop sends shutdown and does not retain the spawned event-loop join handle. The subscription loop has no break on closed channel after Exit. If the subscription stays registered it can loop on the closed receiver. The stock widget provides no equivalent to the workspace's bounded owned-process retirement contract. |

Locked offline Cargo metadata for the exact 0.8.0 candidate resolved 210
packages for `aarch64-apple-darwin`, versus 84 for the default native
workspace. These are resolved package counts, including the respective
root, and do not measure storage or build size. The candidate resolved
Iced 0.14.0, Alacritty Terminal 0.25.1, Tiny Skia, wgpu with Metal support,
and Tokio with `full`. The widget enables Iced defaults transitively.
Disabling defaults on an application's direct Iced dependency would not
remove those features. Native software rendering behavior and other
platforms remain unverified for the candidate.

The historical integrated FLTK release baseline above provides the
disposable-project workload reference. On that exact build, four idle
terminals used 99.95 MiB median workspace RSS and 50.2 MiB physical
footprint in separate runs. Four writers measured 96.62% of one core
and 108.94 MiB median RSS. The same-run child processes were accounted
for separately. No Iced-terminal release executable was built or run
for this comparison. The host volume was 97% used, and a native timing
run would not resolve the source-level contract failures identified in
both reviewed releases (0.8.0 for Iced 0.14 and 0.6.0 for Iced 0.13).
Iced-terminal startup, rendering latency, CPU,
memory, executable size and software fallback therefore remain unmeasured.
Existing Iced fixture results cannot stand in for that runtime.

Keep FLTK with Alacritty Terminal and portable-pty as the implementation
stack for the optional CYPRESS Workspace. The decision rests on the
verified implementation paths and the integration work that stock
iced_term would require. There is no matched performance result ranking
the toolkits, and the complete distribution and platform acceptance
gates remain open.

### Packaged runtime isolation on the macOS build host

The experimental archive under
`workspace/.build/releases/terminal-aarch64-apple-darwin-8039230f0f39cfbb488f/`
was built locked, offline and single-job on Apple Silicon macOS 27.2.1
(26B131). The release build took 2m39s and the packer removed its temporary
slot. The archive is 19,484,982 bytes. Its SHA-256 is
`8039230f0f39cfbb488f5b4f33e41e49e5983b6ef374520ed2c9d4c0b307b685`.
The 4,973,232-byte executable SHA-256 is
`ee658a7fcfc289878e7e1eb4a07ad696ce20cb0dea32e618970c6ed8d66b7894`.

The package verifier checked its sidecar and digest-named directory.
Independent archive inspection matched all 77 staged files to both
the current checkout and the packaged source manifest, SHA-256
`c316df492899110765c8a6bb002f67bc2316b658cba0b13d2f945d1c5b55cd15`.
It checked the binary and lockfile against `BUILD.json`, and 82 compressed
registry archives against the packaged lockfile. All 83 dependency notice groups, including the
locally patched VTE, contained notice files. The 13 supplemental groups
passed their recorded SHA-256 and Git blob checks. The archived Rust
library inventory listed 13 files, all present. These checks cover
inventory and integrity. Redistribution clearance remains unverified.

The extracted Mach-O was arm64 `MH_EXECUTE` with a macOS
`LC_BUILD_VERSION` reporting minimum version 11.0 and SDK 27.2.
`otool` found 13 direct dynamic dependencies under macOS system
locations and no `LC_RPATH`. Only the packaged executable was extracted
for the runtime test, which used a private disposable working directory,
HOME, TMPDIR and PATH. The deny-default macOS sandbox permitted system
libraries and dyld's Cryptex inputs, PTY device access and allowlisted
stock shell utilities for the self-check. File-content reads of the
checkout's LICENSE and workspace-local rustc both returned EPERM.
The packaged `--self-check` exited zero. The no-argument window test
used another fresh home, an empty private PATH and a process-exec
allowlist limited to the packaged executable. With identified host GUI
services available, the app opened a 1000×712 window with no direct
child processes. Quartz confirmed its owner PID without accessibility
or input injection.

This establishes same-host execution with the checkout and toolchain
unavailable to the tested process. The host still supplied its installed
macOS runtime and active GUI session. A clean macOS installation,
deployment on other macOS versions, quarantine and Gatekeeper behavior
for a downloaded archive, distribution signing and notarization remain
unverified.

A guarded native mouse test used only a disposable synthetic project and an
owned foreground window. Dragging over ADR-034 selected terminal text without
opening the Reader; after selection was cleared, one click opened the matching
document and readable content on the right while keeping the terminal visible.
An existing selection requires one click to clear before a reference click.
No sibling plant, clipboard or accessibility feature was used in this test.

### Cooperative cleanup of shell jobs

Close now sends the existing waitable direct-child hangup while the owned
PTY master remains open. This gives an interactive shell up to 200 ms
within the shared shutdown deadline to forward HUP to its job table. On
timeout the master closes before direct-child KILL escalation. A disposable
two-PTY test on macOS showed that interactive Bash forwarded HUP to a
background job in the closing pane and left the other pane usable. That
second shell forwarded HUP to its own job when subsequently closed.

An isolated Darwin process-tree probe compared last-master close with
`TIOCSIG(SIGHUP)` on its owned master. Its leader ignored HUP and kept
separate foreground and background job groups until they exited. Last-master
close alone delivered no HUP to either job. The descriptor signal delivered
HUP to the foreground job; the background job remained outside that ioctl's
target. The production implementation omits the ioctl. Darwin's
[TTY driver](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/tty_dev.c)
resolves the foreground group under the kernel's TTY lock, while a preceding
controlling-session identity check is a separate operation. Reattachment
between them prevents a strict ownership guarantee. No process group is
signaled by ID or by process-table enumeration.

The observed background behavior depends on shell cooperation. Foreground
or background jobs that receive no forwarded HUP, ignore it, or disown
themselves or detach may outlive the session. Forced application exit can
interrupt cleanup. The packaged runtime archive above predates this
cleanup change.

### Recorded verification evidence

The inspector's **Recorded evidence** section follows the selected console
and lists exact `docs/graph/plans/<unit>/evidence.jsonl` files in direct unit
directories. The default ledger placement and authored fields come from
`tools/cycle.py`. The workspace reads data only. It displays the recorded
command, result, author, timestamp, inputs, environment, freshness duration,
external flag and ID without calculating freshness, acceptance or readiness.

Discovery uses the existing bounded project catalog and its cancellation
and version checks. It excludes symlinks, evidence hardlinks, and nested
plant scopes. The last scan can miss ledger creation inside a unit directory.
**Refresh** repeats discovery. The reader uses versioned source chunks up
to 8 KiB and prefers complete lines when they fit. **Source** makes malformed,
unfamiliar and partial records available in raw JSONL. Invalid UTF-8 or NUL
is reported and represented with replacement characters. Opening an evidence
ledger runs no commands or checks.

On macOS, the synthetic native fixture showed the selected ledger, authored
fields, a malformed row, the raw source toggle and return to the console.
The combined terminal suite passed 233 checks with 19 opt-in tests skipped.
The Iced fixture suite passed 19 checks with one opt-in test skipped.
The evidence tests cover empty, scope and link rejection, cancellation,
record boundaries including a valid final line without LF, source preservation,
and stale-version rejection. The same compiled Plant discovery code inspected
both sibling plants strictly read-only. Each scan completed with zero exact
unit ledgers. Populated real-plant data therefore remains unverified.

Compatibility checks used a fresh, disposable 9.2.1 install and the two
existing 9.2.0 plants. Stock 9.2.1 project detection, Overview, raw spec
index and default plan passed; a separate augmentation of the disposable plant
verified synthetic spec, plan and search records and rejection of an external
symlink. Both 9.2.0 plants passed read-only project, Overview, spec metadata,
versioned source and default-plan checks. The installer and probe ran with
network and writes outside the temporary install denied; no project scripts
from the sibling plants ran. No older versions were tested.

### Focused authored relationships

**Relationships** opens the selected graph node's direct branches in the
native inspector. The tree groups authored `requires`, `peers`,
`composes`, `superseded_by`, and `owns` fields and keeps the selected
node visible in the page status. **All nodes** returns to the catalog.
**Filter** matches node labels and source paths within the loaded
snapshot, preserving each matching node's authored branches. It runs
without a new project scan. Unresolved and ambiguous targets remain
visible as labels. `owns` lists authored fact keys.

The focused view uses the existing bounded graph identity scan and the
same source and destination version checks as the original catalog.
A project or refresh change invalidates the focused snapshot. The
workspace displays direct recorded connections without calculating
routing, graph validity, or engineering status.

A macOS fixture run at 1000×712 verified native filter submission,
the focused branch layout, and unavailable and ambiguous target labels.
The terminal suite for the combined graph and recorded-usage snapshot
passed 243 checks, with 20 opt-in tests skipped. Disposable tests verify
focus across pages and reject a relationship after its source changes.

A compiled read-only graph probe scanned both sibling plants. Quick
showed 58 source rows and 265 authored branches, including 152 links
whose origin and destination versions were checked. Casa showed
80 source rows and 656 authored branches, including 295 such links.
Other branches were display-only, including fact keys and unavailable
targets. No plants were written, no project scripts ran, and no clipboard
or accessibility APIs were used for the native check.

### Clean project-local bootstrap from pinned archives

On Apple Silicon macOS 27.2.1, the unmodified developer entrypoint
`dev.sh bootstrap` installed Rust and Cargo 1.100.1 for
`aarch64-apple-darwin` and CMake 4.1.3 into a fresh private workspace.
The test copied the two cached release archives to new inodes and verified
their pinned byte counts and SHA-256 digests. Both installation destinations
were absent before the run. Bootstrap took 17.55 seconds and
`dev.sh --use-local doctor` accepted the new installations.

A fresh dependency-free Rust project built with Cargo's locked,
offline, single-job options and ran its arm64 macOS executable. The build
and execution sandbox denied network access and restricted writes to the
disposable root and `/dev/null`. It populated no registry or Git cache.
The invocation used a fresh home and temporary directory. Bootstrap's
tool probes had their own write-denying and network-denying sandbox.
The whole bootstrap ran without an outer sandbox because macOS prevents
nested tool-probe sandbox initialization.

The run maintained a 10 GiB abort floor with a low point of 24.48 GiB.
The original archive digests and metadata for 13 selected host and
workspace tool paths matched before and after the run. This comparison
covers the checked paths. The verified temporary root was removed, and
existing toolchains and caches were preserved. No sibling plants were
accessed.

### Project management, usage and scrollback

**Forget selected** removes only a workspace registration after explicit
confirmation. It refuses a project referenced by this window's live or
stopped panes or the saved layout. A disposable native test verified that
the registered folder and its sentinel file remained unchanged. Other
windows' unsaved consoles are not visible to this check.

**Recorded usage** lists authored Session metrics headings and opens their
original source; it does not calculate token totals or interpret missing
measurements as zero. The bounded scan is labeled as a snapshot and Refresh
is available. A production-reader probe found and checked nine headings in
Quick and four in Casa, strictly read-only. Canonical metrics interpretation
remains unavailable for the resource and trust reasons recorded above.

Scrollback can be set to Off, 250, 500, 1,000 or 2,000 lines. Reducing the
limit requires confirmation before old history is discarded. The setting is
stored privately, and existing sessions update after the write succeeds and
accepted input drains. Tests covered alternate screens and surviving
selections. The final confirmation dialog has not been exercised in a
foreground native session.

### Optional CYPRESS Workspace deliverable

The native Cargo package and executable are now `cypress-workspace`.
The development helper launches this binary by default. Existing explicit
terminal fixture modes and the separate Iced fixture remain available.
The registered-console helper resolves the running executable's path
through `current_exe()`. The crate remains at its existing source path,
and the rename retains existing local toolchains, build caches and archives.

The locked terminal suite passed 245 checks with 20 opt-in tests skipped.
All 25 Python bootstrap and package tests passed. The renamed debug binary
accepted the existing terminal self-check flags and rejected unknown CLI
options and requests to start the internal helper without its handshake
arguments.

The renamed experimental archive is
`workspace/.build/releases/workspace-aarch64-apple-darwin-c233abbddd784b3721d5/cypress-workspace-aarch64-apple-darwin.tar.gz`.
The locked, offline single-job release build took 2m41s. Its minimum free
space was 24.52 GiB. The archive is 20,019,676 bytes and has SHA-256
`c233abbddd784b3721d52756c632de12cf748bcd440b2c95e9813a1a37eb5247`.
The archived executable SHA-256 is
`2725499d636161ac5dc77be759d0501053b1fafd21fc61418b4ce46775ad0372`.

All 82 staged source files matched the checkout at verification time.
The archive source manifest SHA-256 is
`ff5c41722af60490c9725087ffe7190963733c33c58f5e59d357c4527c918cba`.
Six relative links in its guides resolved. The archive verifier checked
85 registry source digests against the embedded lockfile and examined
86 dependency notice groups, 13 supplemental groups and 13 Rust library
notice members. The Mach-O executable is arm64 and links 13 direct
macOS system libraries without an RPATH.

On the build host, the extracted executable passed the terminal self-check
under a deny-default macOS sandbox with disposable HOME and TMPDIR.
Attempts to read the checkout's LICENSE and local rustc returned EPERM.
The no-argument launch used an empty private PATH and opened a
996×710 window with no direct child processes. Quartz verified the
window owner without input injection or accessibility checks. The archived
snapshot predates subsequent launch-argument work. Clean-host execution,
distribution signing, notarization, publication and redistribution
clearance remain unverified.

OpenCode interactive startup remains unverified. A follow-up inert canary
showed that a self-spawned child can detach from the owned process group even
under the proposed network-denying sandbox, and the tested sandbox does not
offer an atomic process-tree containment rule. The canary was reaped and no
OpenCode service, model prompt or external network request was started.

### Integrated native workspace verification

The no-argument debug binary opened an empty private workspace with no
child processes. For visual inspection, a separate build with only a
private capture and resize hook exercised the default application against
two disposable CYPRESS folders and private preferences. The run blocked
IP networking and access to the sibling plants. It used guarded input
targeted to the owned window and did not use the clipboard or accessibility
interfaces.

Relative and inaccessible registration paths produced specific errors.
The Alpha and Beta terminals reported distinct child PIDs and their own
registered working directories. Beta's visible `ADR-034` opened Beta's
authored decision. Switching to Alpha projected Alpha's plan, including
authored increment, dependency and held values. Project search opened the
matching Alpha specification at its source result. Malformed UTF-8 appeared
with replacement characters and an invalid-text notice.

Side-by-side panes survived divider resize, zoom, restore and reorder. A
90,000-byte output burst returned to the terminal prompt. Source paging showed
adjacent byte ranges and returned to the same previous range. Go to byte
reached the final marker in a 6,486,046-byte Markdown file. Close cancellation
left both children alive. Confirmed close removed the chosen pane and its
child. Quitting with two running consoles retired both observed children,
and reopening restored both registrations and their reordered panes as
stopped with no commands replayed.

The launch form now transfers keyboard focus to the newly started console
when the form still owns native focus. The first command after Launch was
verified without clicking inside the pane. The inspector reserves vertical
space for the horizontal scrollbar, and the current minimum is 730 × 400
logical points of window content. A single wide search result remained
visible and selectable at both 730 × 400 and 960 × 540. The same terminal
PID accepted commands after both sizes, with its grid changing from 25 ×
105 to 16 × 79. These are native logical-size checks on a 1× host. A 2×
display and exhaustive acceptance of every fixture state remain unverified.
The final locked offline workspace suite passed 252 tests, with 20 opt-in
tests skipped.

### Current local macOS alpha archive

`workspace/.build/releases/workspace-aarch64-apple-darwin-9336a54a0133a0723525/cypress-workspace-aarch64-apple-darwin.tar.gz`
contains CYPRESS Workspace `0.1.0-alpha.1`, including executable arguments,
the independent version command, launch focus handoff, the revised minimum
window height, and the recorded evidence and usage views. The locked
offline single-job package took 172.6 seconds with a minimum 23.98 GiB free.
The archive is 20,033,966 bytes. Its SHA-256 is
`9336a54a0133a072352561746449bf8ab829a1cb3aa7539ce39246af9822b4fe`.
The executable SHA-256 is
`05029fbdc3bebd9c7f877294e472a64b969c1291090ba25eca249b84aa88269f`.

The archive's 83 source files matched both the frozen build manifest and a
fresh no-follow checkout snapshot. The manifest SHA-256 is
`6f2240a9d292fba4a3d28987b23e5474abaf51802ff9964d42e7fb486d1a738e`.
The final check after the executable argument and launch focus fixes
restaged the complete source inventory and found the same 83 paths and
hashes. The previously built archive was the verified snapshot at that point.
Later source changes make it stale; rebuild and reverify before presenting it
as an artifact of the current source.
Verification checked 85 registry archive hashes, 86 dependency notice
groups, 13 upstream supplemental groups, 13 Rust runtime notice files, and
packaged guide links. The macOS arm64 executable links 13 system libraries
and has no RPATH.

On the build host, the extracted executable passed `--version` and the
disposable terminal `--self-check` under a deny-default sandbox with private
HOME, TMPDIR and preferences. Reads of checkout license data and local
rustc returned EPERM. The no-argument run used an empty executable PATH,
opened a 1002 × 712 Quartz window and had zero direct child processes in
ten samples. This was a same-host runtime test. Clean-host execution,
distribution signing, notarization, publication and redistribution
clearance remain unverified.

### Demand-driven complete document navigation

The native All documents surface now advances through the project on demand
instead of stopping at the former 2,000-path catalog boundary. It retains four
prior pages, preserves the current cursor while the compact reader is open,
and reports incomplete traversal for inaccessible or out-of-scope paths. A
real catalog change makes the scan stale; attaching or retargeting the watcher
does not. Opening a row checks the source version, and continuation checks its
directory ancestry. Previously visited directories remain last-scan data until
refresh. Search and specialized collections retain their separate bounds.

An interactive fixture established the navigation contract before integration.
A disposable 2,017-document project exercised continuation beyond the old
limit, and a real macOS watcher test covered attachment, reader retargeting,
and mutation. The locked terminal suite passed 258 tests with 20 ignored.
The sibling plants were not written to for these checks.

### Collection, reader and terminal navigation batch

Engineering collections now offer a case-insensitive path filter over their
loaded snapshot. Incomplete listings remain identified, and clearing the
filter restores the previous page. Metadata is retained only for the same
path and file version when filters change. Filter controls are unavailable
until a listing is ready. This filter does not claim to search unscanned files.

The Reader provides bounded Back and Forward navigation through local links
and heading jumps. It rechecks source versions, preserves the current view
when a historical target cannot be reopened, and clears history when changing
console or independently opening another document. These controls have not yet
had foreground native interaction verification.

Stop terminal now retains the pane, project, layout and last captured grid,
and explicit Start can launch a replacement after confirmed cleanup. A live
owned child remains stoppable after PTY transport failure. Confirmation is
bound to the original session and selection; the existing direct-child cleanup
boundary still cannot guarantee cleanup of detached or disowned descendants.
An offscreen confirmation fixture and disposable two-PTY tests passed; the
neighboring console continued receiving input. Foreground UI verification of
the new control remains outstanding.

After the review fixes, the locked offline terminal suite passed 264 tests;
23 tests were ignored in the build sandbox. Focused PTY checks were run
separately outside that sandbox using disposable projects. No sibling plant
was written to during this batch.

### Reader and terminal search; resume context

The Reader now offers bounded, case-sensitive Find in its formatted view or
the current Source chunk. In paged Source, the query is reapplied to the new
chunk; it does not claim to search the entire file. Resume Reader stores at
most 32 in-memory console/project locations and explicitly reopens the saved
version and position on request. Switching consoles alone performs no read.

Terminal Find scans only the selected console's retained grid. It uses bounded
incremental work, excludes concealed cells and invalidates matches on terminal
changes or reader/inspector takeover. Its controls passed an offscreen fixture;
native foreground interaction remains to be verified. An independent review
identified a remaining combining-mark search limitation under investigation.

The locked offline suite passed 271 tests with 24 ignored in the sandbox.
Focused disposable tests covered reader search and resume, terminal search
concealment, and an alternate-screen PTY revision. This is not a complete
integrated acceptance run.

### Whole-source search, authored plan rows and console attention

Reader Find can search up to 32 MiB of the current paged Markdown source,
retaining up to 64 results. It reports incomplete scans, cancels superseded
work, and verifies the recorded file version when opening a match. Terminal
Find also searches visible combining characters in exact Unicode order; its
work and result buffers remain bounded and concealed cells are boundaries.

Development exposes a bounded projection of rows in a recognized authored
section 9 plan table, with recorded cells and version-checked source offsets.
It does not calculate readiness or acceptance. Missing, ambiguous and
incomplete scans are identified; the ordinary document remains available.
Rows are labeled as the last scan because directory notifications can miss
in-place edits. Refresh requests a new scan.

Background panes coalesce actual terminal bells and confirmed process exits
into attention marks; an explicit shortcut navigates among marked panes.
No agent activity is inferred, and no sound or OS notification is produced.
The offscreen controls and focused behavior tests passed. The locked offline
terminal suite passed 280 tests with 24 ignored. Foreground interaction for
these new controls remains to be verified, as does full acceptance of the
development surface against canonical semantic outputs.

### Real-plan compatibility, table reading and paste confirmation

The authored plan scan now reads at most 4 MiB and also provides navigation
to authored third-level headings without treating them as increments. A
strictly read-only probe through the workspace loader found 667 table rows in
Quick's default plan: the first 160 and their source offsets were verified,
and the projection is explicitly incomplete. Casa's default plan contained
four third-level headings and no qualifying table rows; all four locations
were verified. No plant scripts or shells were run and neither plant was
modified. The raw plan remains available for omitted rows and other layouts.

The Reader now offers a bounded table view of version-checked Markdown with
table and row navigation and direct source locations. An offscreen fixture
covered the narrow layout and boundary focus; foreground interaction is not
yet verified. The registered workspace asks for confirmation before every
multiline paste, because terminal paste mode may change concurrently. The
confirmation is bound to the session and focus; cancellation discards queued
follow-on input for that pane. Focused disposable PTY checks passed without
using the host clipboard.

The locked offline suite passed 293 tests with 26 ignored in the sandbox.
This verifies the batch at the code level; it does not replace integrated
foreground verification or the remaining release and performance checks.

A later guarded native run used the current debug build, disposable projects
and a private environment. A synthetic PTY's visible ADR and SPEC references
opened the Reader; Find highlighted a match; table navigation reached the
second row and opened its original Markdown source. The registered workspace
also opened with two disposable projects, but macOS denied window capture in
that mode. Resume, authored plan rows, Stop and attention therefore remain
inconclusive in that foreground run. No accessibility APIs, host clipboard or
sibling plants were used.

Authored plan paging now retains up to 1,024 entries from the same bounded
4 MiB scan and filters their displayed captions. A subsequent strictly
read-only Quick probe retained all 667 recorded entries and verified the
first and last source offsets, including filtered navigation. The projection
still reports incomplete because another scan or caption bound was reached;
this is not an authoritative readiness result.

Native sessions opt out of OSC 8 URI metadata before terminal cell links are
allocated. Styled visible text and CYPRESS identifier gestures remain; raw
escape bytes may still reside transiently in existing bounded parser buffers.
An offscreen rendering fixture and focused normal/synchronized parser tests
passed. The later locked offline suite passed 296 tests with 26 ignored.

A subsequent isolated macOS package attempt failed at release compilation:
its frozen source inventory omitted the shared `workspace/src/markdown_tables.rs`
module. The development suite had passed because it reads the checkout directly.
The earlier archive is not a current release artifact; the inventory and its
coverage require correction and a fresh package build.

The source inventory now includes the missing module and validates staged
literal Rust path modules before dependency copying. Six focused packaging
checks passed, including a staged omission regression. This targeted guard is
not a full Rust parser; the isolated Cargo build remains authoritative.

Project search now supports fixed scopes for all Markdown, specifications,
decisions, development plans and sessions, using bounded versioned reads and
cancellation on scope or project changes. Terminal sessions report negotiated
focus transitions through the ordered input queue, bound to the exact session.
Mode is based on the latest processed terminal output; concurrent unprocessed
mode changes cannot be ordered perfectly with input. A disposable PTY confirmed
focus-in, an earlier accepted key, then focus-out. The locked offline suite
passed 301 tests with 27 ignored in the sandbox. Native foreground verification
of these new controls remains outstanding.

The corrected isolated release build completed for a frozen macOS arm64
snapshot in 2 minutes 44 seconds. Its archive is
`workspace/.build/releases/workspace-aarch64-apple-darwin-e4fe100d5adef2ed9ff6/cypress-workspace-aarch64-apple-darwin.tar.gz`,
20,209,732 bytes, SHA-256
`e4fe100d5adef2ed9ff6f050f1ed051af2ad0f1a22df32ac9f5659a7dae007e7`.
Its 95 source entries and dependency checksums were verified. The arm64
executable links 13 system libraries and has no RPATH. Its version command
passed in a network-denied sandbox without checkout or toolchain reads. The
full sandbox self-check is inconclusive: its final PTY test uses `/bin/sleep`,
which the test profile omitted. Clean-host execution remains unverified.
Later ongoing changes mean this archive is an earlier snapshot, not an
artifact of the current checkout.

### Fair terminal work and authored plan dependencies

Routine terminal output now services one ready console per interface turn,
up to 16 queued chunks, rotating across ready consoles including hidden ones.
Explicit input, reader and retirement operations retain their existing ordered
paths. A disposable saturated PTY test showed a quiet peer serviced before
the busy console completed, with both reaching EOF and recorded exit. The
independent review found no missed-wakeup or ordering blocker; fresh release
performance measurements remain outstanding.

Plan Dependencies presents authored `Depends on` text and links supported,
unique row identifiers only within the same versioned table. Unsupported
nonempty identifier cells make that table's unique lookup unavailable rather
than hiding a possible duplicate. Source remains available; this is not a
readiness or scheduling calculation. The UI fixture and focused checks
passed, and the locked offline suite passed 302 tests with 27 ignored. Native
foreground interaction of these latest controls remains unverified.

### Decision references and terminal resource boundaries

The Decisions inspector projects authored References, Related and Amendment
sections from a bounded 256 KiB scan with up to 48 entries. Supported local
links use root-confined no-follow reads and recheck both decision and target
versions. External links, fragments and prose remain source-only. Leading YAML
frontmatter is excluded; incomplete frontmatter or source truncation prevents
unsafe target actions. A read-only structural survey found References sections
in 53 Quick and 30 Casa decision documents; neither plant was modified or had
its code executed. The surface fixture and focused checks passed; integrated
foreground interaction remains outstanding.

Registered layouts now enforce the existing 64-leaf persistence ceiling for
new panes with explicit feedback. Stopped panes retain their slots and can be
restarted in place. Following confirmed child exit, a PTY master is reclaimed
only after reader EOF and all queued output are drained; the final grid stays
visible. Disposable PTY flood tests covered trailing output and reclamation.
This is not an aggregate byte-memory or live-process quota. The current locked
offline suite passed 307 tests with 27 ignored in the sandbox.

Session Handoff now projects the selected record's authored H2/H3 headings,
up to 256 KiB and 128 headings, and opens version-checked source positions.
Read-only structural inspection found 13 dated Quick and 14 Casa records;
their headings vary, so the view does not assume template labels or infer a
current state. Offscreen compact/wide and disposable worker checks passed.

Explicit Stop now collects trailing PTY output during the existing 500 ms
I/O grace while owned-child cleanup proceeds under its original deadline.
It also waits within that bound for synchronized output to render, reporting
possible truncation if collection cannot finish. A real disposable PTY emitted
approximately 224 KiB during shutdown and retained its final marker. The
unusual prior-EOF synchronized-frame ordering was injected in a separate
fixture; native early EOF could not be reproduced reliably. The locked offline
suite passed 309 tests with 27 ignored. Foreground interaction and fresh
release performance evidence remain outstanding.

Verification Gates projects recorded Gate, Command, Expected outcome and
Trusted since fields from a uniquely recognizable authored Gates table, with
an exact source-row link. A read-only structural survey found 14 rows in
Quick's seven-column table and 21 in Casa's four-column table; fields are
selected by unique header rather than fixed column. Ambiguous or clipped
tables fall back to source. This view does not execute commands or determine
whether evidence is current or a gate passed.

After natural exit, Retry now waits up to 500 ms for queued and synchronized
output. Expiry exposes an incomplete-output notice while late output continues
to be read. Retry cancels old queued input before checking the tail, and
rechecks the same session before retirement. Focused real-PTY and injected
ordering checks passed. The locked offline suite passed 314 tests with 27
ignored in the sandbox; latest native interaction remains unverified.

Specifications Contracts projects authored section 4 contract and section 7
failure headings, with explicit first-line Given/When/Then/Check previews and
exact versioned source offsets. Multiline previews say to consult the source;
missing fields do not imply any status. A strictly read-only production-loader
probe covered nine populated Quick specifications (707 contracts, 548
failures) and 29 Casa specifications (714 contracts, 446 failures), with 76
first/last source-offset checks and no incomplete catalogs. No plant code ran
or plant files changed.

Clear history requires confirmation and affects only the selected console's
saved primary-screen history, retaining its visible screen and process. It is
unavailable in alternate-screen mode and sends no clear command to the PTY.
Disposable PTY and offscreen checks passed; this is not secure erasure. The
locked offline suite passed 317 tests with 27 ignored in the sandbox.

Recorded Batch Rows lists only exact direct-plan-unit `batch-record.txt`
files, up to 1 MiB and 2,048 nonblank physical rows. It retains duplicates,
comments and unknown kinds and opens version-checked raw source; payloads are
not executed or interpreted as Markdown, readiness or acceptance. The compact
and wide fixtures and focused scope, paging and raw-source checks passed.
A subsequent strictly read-only production-loader probe found two Quick files
with 985 recorded rows and two header rows, and no Casa files; neither scan
was incomplete. Four first/last rows reopened at their exact retained-version
offsets. No plant scripts ran or plant files changed.

Keyboard queue backpressure pauses subsequent typing and paste in the affected
console until a user-requested Ctrl+C is admitted for the current rejection
epoch. Previously accepted FIFO entries retain their order, and a stale
interrupt cannot clear a later loss. Mouse overload remains recoverable;
terminal replies are queued as a complete bounded batch or an explicit protocol
fault closes that session's input. Focused disposable-PTY and offscreen checks
passed. The locked offline suite passed 320 tests with 27 ignored. Latest
foreground interaction and release performance remain unverified.

Specifications Related projects authored section 0 relationship fields, with
exact versioned source locations. Only explicit safe inline Markdown links can
open a target; reference-style links and prose remain in source. A strict
read-only structural survey found these fields in most specifications in both
plants. The source and target are version-checked and no relationship status
is inferred.
A strict read-only production-loader probe found 45 authored fields and 14
direct local targets in nine Quick specifications, and 115 fields and 34
targets in 29 Casa specifications. No view was incomplete; 76 first/last rows
and their retained versions were checked. No plant files changed or code ran.

Pointer events captured in a scrolled viewport now reject stale coordinate
actions after the viewport changes, while an accepted mouse press still gets a
release at its last valid cell. One combined suite initially failed because
an older regression expected the stale press to create a redraw/selection; the
test was corrected to require no gesture or selection. The subsequent locked
offline suite passed 346 tests with 27 ignored. Foreground interaction of
these latest controls remains outstanding.

Specifications Criteria lists authored section 9 acceptance items and section
10 Test design/Test mapping headings and rows, retaining literal checkbox
marks and exact versioned source offsets. It does not evaluate acceptance or
coverage. Its bounded fixture and focused checks passed; other section titles
remain available in the original source.
A strict read-only production-loader probe found 287 acceptance and 1,969
test-design rows in nine Quick specifications, and 219 acceptance and 1,582
test-design rows in 28 Casa specifications. No catalog was incomplete; 74
first/last entries reopened at retained-version source positions. No plant
files changed and no project code ran.

Terminal reference hit-testing now inspects only the displayed row and treats
adjacent concealed cells and wide-wrap spacers as opaque boundaries. Clicking
and the picker are disabled while a stale terminal grid is clipped by a resize;
the picker currently shows an empty list in that state. Focused offscreen
checks passed for scrolling, wide wraps, concealed cells and clipped viewport
geometry. The locked offline suite passed 323 tests with 27 ignored. Foreground
interaction and measured performance of these latest changes remain open.

Default Plan Handoff exposes authored section 14 Recommended Next Step and
section 15 Changelog entries in source order without selecting a current action.
A strict read-only structural survey found both exact headings in Quick and
Casa, with another differently titled section 15 in Casa; the projection uses
the full title and top-level section boundary. Source remains the fallback.

The existing 64-slot limit now also counts registered terminal incarnations
through startup, operation and workspace-owned I/O cleanup. A cleanup whose
child termination cannot be confirmed quarantines its slot for this workspace
run and reports reduced capacity. This limit does not cover detached jobs or
constitute an aggregate memory bound. Injected failure and disposable PTY
fixtures passed; no new process signals were introduced. The locked offline
suite passed 326 tests with 27 ignored. Latest foreground and release checks
remain outstanding.

Default Plan Decisions displays the authored section 6 Decisions Made table
using unique named headers, with optional Refutation and exact versioned source
rows. A strictly read-only structural survey found 147 rows in Quick's seven-
column table and 12 in Casa's six-column table. Evidence and ADR cells are
recorded text, not inferred verification or readiness. Ambiguous and clipped
tables fall back to source.
A strict read-only production-loader probe confirmed those row counts and
reopened the first and last row in each plant at the retained-version offsets;
neither result was incomplete and neither plant was modified.

A console above the live viewport now shows its scrollback distance and offers
Return to Live from the Scrollback menu. The queued viewport action preserves
history and sends no PTY input; terminal Home and End mappings remain unchanged.
Focused disposable PTY and offscreen checks passed. The locked offline suite
passed 333 tests with 27 ignored. Latest foreground and release checks remain
outstanding.

Contract Covers links a selected, uniquely identified contract to rows that
explicitly name it in a recognizable section 10 Covers column. The entire cell
must be a valid comma-delimited list of standalone slugs; unsupported forms
mark the view incomplete and remain available in source. It does not assert
test execution or coverage. A read-only structural survey found 399 Covers
rows in four Quick specifications and 35 in two Casa specifications; no plant
code ran and no files changed.
A subsequent strict read-only production-loader sample checked one contract
per populated specification. Quick had matches in four of nine samples, with
seven incomplete views; Casa had a match in one of 28, with 27 incomplete
views. Ten first/last matched rows reopened at exact retained-version offsets.
These are sampled views, not total mapping coverage; unsupported forms remain
available in source. No plant files changed or code ran.

The pinned VTE synchronized-output buffer now grows on demand rather than
requesting 2 MiB for every terminal at construction. Requested capacity stays
within the existing limit; allocator capacity and RSS were not measured. On
reservation failure the existing guarded replay path preserves byte order.
Focused parser and offscreen pixel checks passed; no ordinary-output speedup
is claimed. The locked offline suite passed 341 tests with 27 ignored. Latest
foreground and release checks remain outstanding.

Plan Dependencies Used by navigates same-table rows that explicitly name the
selected unique ID. Unsupported or incomplete cells remain flagged and source-
only; no transitive dependency or readiness is inferred. OSC 11 terminal
background overrides now fill the clipped viewport including resize gutters,
while explicit cell backgrounds and surrounding chrome retain their colors.
Focused offscreen checks passed. The locked offline suite passed 363 tests with
28 ignored; latest foreground and release checks remain outstanding.

Plan Checks navigates authored Verification Plan and Done Criteria entries
with pinned section links and exact versioned source locations. Checkbox marks
are preserved as recorded, not evaluated. The terminal now avoids drawing
same-RGB glyphs and decorations, preventing raster antialiasing traces while
retaining cursor fill and existing selection behavior. Offscreen checks in
both themes passed. The locked offline suite passed 360 tests with 27 ignored;
latest foreground and release checks remain outstanding.

A later read-only audit rechecked canonical readiness and acceptance. The
current cycle path loads neighboring project Python and relies on Git history,
revision diffs, trust files and live worktree state. Executing it on a plant
would violate the project's code-execution boundary; a partial snapshot can
change the result. A pinned parser could produce limited structural diagnostics
but would not establish readiness or acceptance. Those canonical statuses
therefore remain unavailable pending a trusted, bounded data-only interface.

Evaluations Structure uses the same bounded, versioned source navigation for
authored headings, lists, tables and fences, including nested Markdown records;
it does not infer a score or result. A strictly read-only structural survey
found four Quick and three Casa Markdown documents. Adjacent terminal cells
with the same resolved background are now painted as runs. Five interleaved
offscreen A/B launches per theme produced matching pixel fingerprints; targeted
colored-panel timings improved about 10% and short alternating runs about 26%,
while plain-text timings varied near 2%. These are debug offscreen measurements,
not an application CPU claim. The locked offline suite passed 362 tests with
28 ignored; latest foreground and release checks remain outstanding.
A strict read-only production-loader probe found 258 evaluation anchors in
four Quick documents and 52 in three Casa documents, with no incomplete
catalogs or documents. Both endpoint anchors of each reopened at exact retained-
version source positions. No plant files changed or code ran.

Authored Plan Rows can filter by the complete literal Status cell, ignoring
case while retaining its punctuation. Cells excluded because of controls or
size make the result incomplete; this is not a readiness calculation. A
terminal-requested blinking cursor uses the existing one-shot scheduler only
while its live input-focused pane and cursor are visible. A steady or hidden
cursor, inactive pane or lost input writer has no blink deadline. Focused
offscreen and disposable-child checks passed. The locked offline suite passed
362 tests with 28 ignored; latest foreground and release checks remain open.
A strict read-only production probe found 667 Quick plan rows, 512 with
indexable Status cells, and an incomplete projection; an exact in-memory
sample matched 19 rows and their endpoints reopened at retained versions. Casa
had four authored rows and no indexable Status cells, with no incomplete scan.
No status values were logged and neither plant changed.
A strict read-only production-loader probe found nine Plan Checks entries in
Quick and 25 in Casa, neither incomplete. First/last entries reopened at exact
retained-version offsets; no plant files changed or code ran.

Data Structure navigates the selected data Markdown document's authored
headings, lists, tables and fenced source anchors without deriving a schema or
lineage. A read-only structural survey found Casa's canonical data-contract
and lineage documents, and three differently named data Markdown documents
in Quick. The bounded source remains available in either case. ANSI faint
text now uses a theme-neutral blend toward the effective background, retaining
selection contrast and concealment. Offscreen checks passed; no new CPU or RSS
claim is made. The locked offline suite passed 356 tests with 27 ignored.
Latest foreground and release checks remain outstanding.

Plan Design navigates the exact authored Options Considered and Architecture
Plan sections, preserving source order and versioned offsets. Both section
links are reserved even when the 2,048-entry detail cap is reached; omitted
detail is reported incomplete. A strict read-only structural survey found
both headings in both plants; Quick has substantially more option tables than
Casa. The view does not infer a choice or architecture. Dedicated ANSI
underline colors now render for ordinary visible cells; selection and block
cursor colors retain their existing contrast rules. Focused offscreen checks
passed in both themes. The locked offline suite passed 359 tests with 27
ignored; latest foreground and release checks remain outstanding.
A strict read-only production-loader probe found 1,280 Design rows in Quick
and 13 in Casa, neither incomplete, and verified the retained section anchors
and first/last versioned source positions. No plant files changed or code ran.
A strict read-only production-loader probe found 23 anchors across Quick's
three data Markdown documents and 108 across Casa's five, with no incomplete
results and 16 exact first/last retained-version source checks. No plant files
changed or project code ran.

Default Plan Risks and Questions displays authored section 11 and 12 table
rows without calculating risk or resolution. A strict read-only structural
survey found 160 risks and 382 questions in Quick, and three risks and 21
questions in Casa. Column layouts differ; ambiguous headers, unnamed rows and
omitted cells are disclosed with source links. No plant files changed or code
ran. ANSI bold and italic now use the corresponding monospace faces at the
existing cell geometry. Dark/light offscreen checks verified style distinction
and unchanged adjacent cells; high-DPI and other font stacks remain unverified.
The locked offline suite passed 350 tests with 27 ignored.

Verification Records navigates authored entries under the exact Per-increment
records section of the verification runbook, with version-checked source
offsets and no inferred outcome. A read-only structural survey found 41 H3
headings in Quick and no matching section in Casa; the latter has an explicit
unavailable state and raw runbook fallback. Terminal rendering now includes
single and double underlines and strikethrough across blank and wide cells.
Curly, dotted and dashed underlines use a straight fallback, and dedicated
underline colors are not rendered. The locked offline suite passed 353 tests
with 27 ignored. Latest foreground and release checks remain outstanding.
A strict read-only production-loader probe found 470 authored Verification
Records rows in Quick and no matching section in Casa, with no incomplete
results. The Quick first and last rows reopened at their retained-version
source positions; Casa retained its complete-runbook fallback.
A strict read-only production-loader probe confirmed the above risk/question
counts and eight first/last retained-version offsets. Quick is explicitly
marked incomplete by the projection; Casa is complete. Neither plant changed.

Recorded Evidence Records indexes up to 2,048 JSONL lines from 1 MiB, showing
literal recorded fields and opening the exact versioned raw line. Unknown,
malformed and truncated records remain distinct source-only entries; positional
arrays are not treated as canonical evidence objects. No freshness or
acceptance is inferred. Both surveyed plants had no exact evidence ledgers,
so populated real-plant validation remains unavailable.

Terminal redraws are suppressed only for chunks that the pinned VTE parser
proves remain entirely inside an existing synchronized-output buffer. Replay,
timeout, overflow and end/restart redraw normally. In a four-pane offscreen
Quartz synchronized-output fixture, paint calls fell from 104 to 8, final
pixels matched, and render/parse time was about 141 ms versus 14 ms. This is
not a foreground CPU result or evidence for ordinary output. The locked
offline suite passed 337 tests with 27 ignored. Latest foreground and release
checks remain outstanding.

Specifications Values exposes literal Declared values cells and Data shapes
source anchors, including tables and fenced examples. Unsupported or duplicate
table headers are reported as incomplete with source access rather than
silently omitted. A strict read-only structural survey found the canonical
values table in two specifications per plant and exact Data shapes sections
in nine Quick and 28 Casa specifications. This is authored data, not schema
validation or a check outcome.
A later strict read-only production-loader probe covered all those populated
specifications without incomplete results: 2,437 projected rows in Quick and
1,280 in Casa. The first and last rows of each reopened at 74 exact retained-
version source offsets. No plant files changed or project code ran.

After bounded terminal resize attempts fail, the selected visible session can
explicitly retry. The old grid and process are retained, and requested versus
applied dimensions remain visible until the PTY accepts the change. Focused
injected-failure and disposable PTY checks passed. The locked offline suite
passed 330 tests with 27 ignored. Latest foreground and release checks remain
outstanding.

API and Architecture now share the bounded Structure view for authored
headings, lists, tables and fenced source anchors. The selected collection and
exact version constrain source access; no endpoint or topology status is
inferred. A strictly read-only structural survey found two API and eight
architecture Markdown files in Quick, and four API and 64 architecture files
in Casa. ANSI curly, dotted and dashed underlines now use distinct bounded
logical-pixel patterns. Focused offscreen dark/light checks passed; clipped
viewport and selection behavior were reviewed in source. The locked offline
suite passed 360 tests with 27 ignored. Latest foreground and release checks
remain outstanding.
A strict read-only production-loader probe found 2 API documents with nine
anchors and eight architecture documents with 839 anchors in Quick; Casa had
four API documents with 83 anchors and 64 architecture documents with 1,564
anchors. No catalogs or documents were incomplete. First/last anchors were
version-checked for each document; no plant files changed or code ran.

### OS-agnostic correction — 2026-12-07

The owner stated on 2026-12-07 that the project must be OS agnostic; earlier
entries that call it "macOS arm64 only" recorded where evidence was gathered,
not the product's scope, and are superseded on that point.

Resumed on Linux x86_64 (Arch, Rust 1.100.1, system CMake). `cargo check` and
`cargo test --locked` passed after fetching the locked crates: 359 passed, 27
ignored. Running the ignored PTY tests found three portability defects:

- `SHELL_SCRATCH_BASE` was the macOS-only `/private/tmp`; it is now `/tmp`
  elsewhere. Six ignored tests that failed on it now pass.
- `shared_shutdown_reaps_two_children_and_leaves_the_other_pty_live` sampled a
  status label while time-bounded exit-output collection was still showing; it
  now waits for that to settle. Three repeated runs passed.
- `scoped_lookup_against_explicit_plants` stays opt-in; it needs the
  `CYPRESS_READONLY_PLANT_*` variables, which were not set.

`workspace/scripts/dev.sh` now hands off on non-macOS hosts to the new
`scripts/dev-system.sh` (system toolchain, no sandbox, offline by default).
`bootstrap` and `package` remain macOS-only. Remaining parity gaps, recorded in
DEVELOPMENT.md "Platform support": no live project filesystem watcher, no
AccessKit adapter and no window-active detection outside macOS; no Linux
launched-window check, portable package, or CI job. The full seed gate
`bash tests/run.sh` has still not been run.

### Drop-in requirement — 2026-12-07

The owner stated on 2026-12-07 that the workspace is a drop-in tenant: someone on
Linux, Windows or macOS should be able to `git clone` the project and run the
binary as it is, installing no dependencies. This supersedes "the helper builds
from source with a local toolchain" as the user path; `dev.sh` remains the
contributor path. Consequences, none yet implemented or verified:

- A ready-to-run binary per target (Linux x86_64 and arm64, Windows x86_64,
  macOS arm64 and x86_64) must be present in the clone or fetched by a
  checksum-pinned launcher, without Rust, CMake or a compiler on the user's host.
- Each binary must link FLTK and its C/C++ code statically (the `fltk-bundled`
  or equivalent static route, with pinned archives rather than a `latest`
  download) and depend only on libraries every desktop of that OS ships. Linux
  X11/Wayland libraries are the open question: list the actual `ldd` closure
  and decide between static linking and runtime loading.
- Binaries in git history are heavy and unreviewable; the choice between
  committed binaries, a per-release artifact fetched by a small launcher, and
  Git LFS is an owner decision still to be put.
- The current CI builds macOS only; per-OS build, `ldd`/`otool`/`dumpbin`
  dependency check, and a clean-host run belong in the release path.
- Windows has no check at all: the PTY, process-group cleanup and Unix-socket
  startup code are Unix-oriented and likely need ConPTY work.

The owner decided on 2026-12-07 that the per-OS binaries are committed to the
repository. Measured on Linux x86_64: the plain release build
(`dev.sh --component workspace build-release`, 13.0 MB) links 40 shared
libraries including pango, cairo, harfbuzz, fontconfig, glib and libsystemd,
so it is not a drop-in binary. A drop-in Linux build needs FLTK configured
without Pango/Cairo and a library closure limited to what every X11 or Wayland
desktop ships (libc, libm, libgcc_s, X11 and its xcb dependencies), built
against an old glibc for compatibility. Whether the terminal's font quality
survives that change is unmeasured.

### Linux drop-in build — 2026-12-07

The owner decided on 2026-12-07 that the Linux floor is Ubuntu 24.04 and
Debian 12 on x86_64 and aarch64 (a Raspberry Pi 4 included), with Wayland
expected and X11 as the fallback, and that Pango and Cairo are a reasonable
expectation on a desktop, with an AppImage as the fallback if they are not.

Implemented: `workspace/scripts/linux-build.sh` builds inside a Debian 12
container with Rust 1.100.1 and CMake 4.1.3 pinned by SHA-256 (Debian 12 ships
CMake 3.25; FLTK needs 3.28). The `fltk` crate takes its `use-wayland` feature
on Linux, which builds both backends; X11 stays unless `CFLTK_WAYLAND_ONLY=1`.

Measured, x86_64 only: the 13.2 MB binary needs at most glibc 2.34 and 16
shared libraries (wayland-client and -cursor, xkbcommon, dbus-1, X11 and three
extensions, pango, pangocairo, cairo, gobject, libgcc_s, libm, libc), down from
40; none were missing on this Arch host, and `--help` runs. Not verified: a
launched window under Wayland or X11, Debian 12 or Ubuntu 24.04 execution,
aarch64 (needs an arm64 runner; emulation is absent here), the AppImage
fallback, and committing the binary. Wayland and EGL libraries are now hard
links, so an X11-only system still needs them installed; the AppImage covers
that case.

Defect found: `--self-check` fails on Linux with "terminal input saturation was
not reported within its bound": its fixture expects a stalled raw-mode PTY to
reject writes within a bounded count, and Linux PTY buffering did not. Not
yet investigated.

### Linux self-check, CI jobs and committed binary — 2026-12-07

The `--self-check` input-saturation failure was the fixture, not the product:
its 132-write bound was calibrated to macOS, where the kernel PTY buffer
absorbs about one chunk; Linux absorbs about 14 KB (measured with a raw-mode
child that never reads), so the last write fit. The bound now allows 16 more
chunks; `--self-check` passed three consecutive runs and the unit suite passed
359 with 27 ignored.

`workspace-native.yml` now builds Linux x86_64 and aarch64 in the Debian 12
image on native runners (enforcing the glibc 2.36 floor and running the
tests), keeps the macOS arm64 job, and adds a non-gating Windows `cargo check`
job to measure the port (about 120 Unix-specific call sites). None of these
jobs has run; they were validated only as YAML. macOS Intel has no job.

`workspace/bin/linux-x86_64/` holds the stripped 9.6 MB binary and its
SHA-256, and `workspace/cypress-workspace` (`.cmd` on Windows) is the launcher
that verifies the checksum and runs the binary for the current OS and CPU.
Verified here: the launcher runs `--help` on Arch. Not verified: a window, any
Debian 12 or Ubuntu 24.04 host, the other platforms' binaries, signing.

The owner authorized pushing on 2026-12-07 and required both arm64 and x86_64
builds. The aarch64 Linux binary was cross-compiled on this x86_64 host
(`scripts/linux-cross-aarch64.sh`, Debian 12 arm64 libraries): a stripped 8.5 MB
aarch64 ELF needing at most glibc 2.34 and 16 libraries, committed under
`workspace/bin/linux-aarch64/` with its SHA-256. It has not been executed; no
arm64 host was available. macOS Intel and Windows binaries remain absent.

CI run 47792088122 on `gui_beta` (commit 582aa22) passed for Linux x86_64,
Linux aarch64 (native arm64 runner, tests included) and macOS arm64; the
Windows `cargo check` job failed as expected, first in FLTK's C++ build under
MSVC (`copysign` redefinition, a patch that does not apply to `Fl_win32.cxx`)
before reaching the Rust code. An earlier macOS run had failed because the
packaging inventory required the vendored `vte` crate's `Cargo.lock`, which that
crate's own `.gitignore` excludes; the inventory no longer lists it. The
runner-built x86_64 binary has the same SHA-256 as the one built locally. The
committed `bin/` binaries are now those artifacts: Linux x86_64 and aarch64 and
macOS Apple Silicon (a Mach-O arm64 executable extracted from the verified
package archive). Still absent: Windows and macOS Intel. Not verified: any
window launch, Debian 12 or Ubuntu 24.04 execution, a Raspberry Pi, macOS
Gatekeeper behavior on a cloned (not downloaded) binary, and redistribution
clearance for these binaries in this public repository.

CI run 47795559682 (commit c30e9e3) added and passed a macOS Intel job: Rust
1.100.1 and the runner's CMake on an Intel runner, `cargo test` then a stripped
release build (Mach-O x86_64, 5.4 MB), committed as `workspace/bin/macos-x86_64/`
with its SHA-256. Unlike the Apple Silicon job it is not the pinned, sandboxed
package flow, so its toolchain is unattested; it was never launched with a
window, and the binary is unsigned.

### Windows port — 2026-12-07

The owner required a drop-in binary for Windows as for the other systems, and
authorized pushing and subagents. The port was done in two layers.

Layer one gates the Unix-only code (`rustix`, `libc`, the descriptor-passing
console launch helper, `UnixStream` wakeups, `waitid`-based child reaping) and
supplies Windows equivalents: a child observer that waits on the process
handle and kills through `portable-pty`'s killer; blocking ConPTY reader and
writer threads; path-based preferences under `%LOCALAPPDATA%` with an
exclusive lock file; direct registered-console launch in the identity-checked
folder; OS random bytes for temporary names; and file identity from the volume
serial number and file index. Layer two is a Windows backend for the plant
reader: it emulates descriptor-relative opens by taking the directory handle's
final path, opening one name below it without following links, and requiring
the opened entry's own final path to be directly inside that directory, so the
existing confinement logic runs unchanged. It does not close the window between
resolving the parent and opening the child the way a Unix descriptor-relative
open does, and Windows has no mode bits, so the preferences folder's privacy is
not checked.

The MSVC build of FLTK 1.5.23 failed on a `copysign` redefinition, so the
binary is cross-built with MinGW-w64 (posix threads) in Debian 12
(`workspace/scripts/windows-build.sh`); it imports only Windows system DLLs.
Evidence: on a Windows runner (CI run 47799114939) the executable printed its
usage, the ConPTY self-check passed (a `cmd.exe` console ran a command, its
output arrived and its exit was reported), and the unit-test executable passed
292 tests with 22 ignored and none failing. Under Wine 19 of the same tests
failed on fixture directory creation and an open-file rename; those did not
occur on Windows. Linux still passes 359 tests with 27 ignored. The committed
`workspace/bin/windows-x86_64/cypress-workspace.exe` is the CI artifact of that
run with its SHA-256.

Not verified: any interactive use of the window on Windows, DPI scaling, a
Windows version older than the runner's, SmartScreen behavior on a downloaded
(not cloned) binary, and the macOS jobs for the final commit when this entry
was written. Not on Windows: the live project file watcher, the accessibility
adapter, window-active detection and an ACL check of the preferences folder.
The binary is unsigned.

### Independent review of the Windows port — 2026-12-07

A separate Opus review of commits 9dc0d03..689ecd8 found no Unix regressions
(Linux 359 passed, 27 ignored, unchanged) and no confinement escape a hostile
project folder can trigger alone, and these defects, each verified in the source
before acting: the macOS Intel job had been deleted from the workflow by the
Windows commit (restored); portable-pty's Windows kill result is inverted, which
made a normal stop report "could not be confirmed" (fixed, not run on Windows);
the launcher could trust a stale environment variable (rewritten, not run on
Windows). Open and unfixed when this entry was written (ce40fce fixed these; see
the correction entry below): reparse-point refusal also rejects OneDrive and
dedup files; `ClosePseudoConsole` can block before Windows 11 24H2 and there is
no job object; no Windows plant-confinement tests; the Windows
`verify_registered_startup` is one `try_wait`; `open_private` creates missing
parents. The claim that run 47799114939 was green was wrong: its macOS job was
cancelled and the run concluded failure; no macOS job has passed since the
Windows changes, so those shared-code edits are unconfirmed on macOS.

Run 47802331509 (commit 40e3b20, after the review fixes): Windows build and the
Windows run job (`--help`, ConPTY self-check, unit tests) passed. The committed
`workspace/bin/windows-x86_64/cypress-workspace.exe` is now that run's artifact,
with its SHA-256 checked, so it contains the stop-result fix. The macOS and
other jobs of that run had not finished when this was written.

### Third-party notices beside each binary — 2026-12-07

Commits ae8966a and adfb4d1. `workspace/scripts/notices.py` writes
`workspace/bin/<os>-<cpu>/NOTICES.md` for each committed binary, offline and
deterministically, from the locked dependency graph for that target triple,
the bundled FLTK sources, and the binary's own import table; `test_notices.py`
checks that the files are current and that every linked crate has a row with a
license text. Counts in the generated files: 132 Rust crates for Linux (both
architectures), 81 for macOS, 97 for Windows. The files are an inventory, not a
clearance. Five crates (three on Linux, two on Windows) ship no license text and
show a sibling crate's text from the same repository, which was not compared with
that repository's own file. Whether redistribution in a public repository is
cleared is the owner's decision and is unmade. Whenever a binary is replaced, the
notices must be regenerated or the staleness test fails.

### Windows hardening — 2026-12-07

Commit ce40fce, closing items of the independent review of the Windows port.
Verified in the source: the Windows plant reader used to refuse every reparse
point; `winsys::is_link_handle` now reads the reparse tag and refuses name-surrogate
tags (symlink, mount point) and anything it cannot classify, so cloud
placeholders and dedup files read. Console close now keeps draining the ConPTY
reader and puts the shell in a kill-on-close job object, so grandchildren die
with a stopped console (a grandchild started before the assignment is not
covered). The registered-startup check settles for up to 150 ms instead of one
`try_wait`. `open_private` creates only the final folder, as on Unix. Windows
plant-confinement tests now exist (junctions and a replaced graph, a junction
swap race, drive, UNC and device forms, alternate data streams, 8.3 aliases, case
variants). An 8.3 short name could have bypassed the name-based exclusions; the
Windows opens now require the real entry name to match the requested one, apart
from case. Not verified: the `ClosePseudoConsole` hang and the job-object
behavior on a real desktop or on Windows before 11 24H2, and a real OneDrive
placeholder (only the tag classification is tested).

### Correction to the Windows review entry — 2026-12-07

The entry above, "Independent review of the Windows port", lists as open and
unfixed the reparse-point refusal, the console close and job object, the missing
Windows confinement tests, the single-`try_wait` startup check and the
`open_private` parents. ce40fce fixed all five (see the entry above this one).
The earlier "Windows port" entry also lists the live project watcher, the
window-active detection and the preferences ACL check as absent on Windows; the
watcher and window-active detection were added afterwards (next entry). The ACL
check remains absent. The CI result recorded as green in the Windows-port entry
(run 47799114939) concluded failure; its macOS job had been cancelled.

### Live project watcher and window activity on Linux and Windows — 2026-12-07

Commits ff7b4ca, ff6f574, aa64264 and 5f0c538. The selected project's watcher,
which existed only on macOS, now exists on Linux (inotify, subscribed through
`/proc/self/fd/N` on objects the plant's confined accessors already opened, with
an eventfd waker) and on Windows (`ReadDirectoryChangesW` on overlapped handles,
one reader thread per directory, the directory reopened by its confined final
path and checked by volume and file index). The quiet period, bounds and
read-only behavior follow the macOS watcher; a link out of the project is not
watched. Window activity for attention notices was first taken from FLTK's focus
widget on Linux and Windows (replaced by 2a71b22, below). Eight Linux watcher
tests passed five runs in a row and the Windows run passed its seven (the link
test is Unix-only). Evidence: the Windows job was red on three runs while the
Windows tests settled (47807431609, 47807814851, 47808405941: a Windows write
arrives as several notifications, and a directory with open descendants cannot be
renamed) and the first run with every job green was 47809807424 at 5f0c538. Not
verified: a launched window on Windows, and the 24-directory cap and inotify
limits under heavy use.

### Data-only cycle export — 2026-12-07

Commit 864b27c. The unavailability this record repeats for readiness
("authoritative cycle readiness ... unavailable") is answered in part by
`tools/cycle-export.py`, a seed-side tool that prints the git-free part of the
cycle's state as one bounded JSON document (`cypress.cycle-export/1`, at most
256 KiB), reading only under the plant root without following a link, importing no
plant code, starting no subprocess and writing nothing. It shares `cycle.py`'s
parsers and hold function, so the report and the export cannot differ; every
status that needs git, the plant's specs or `brief.py` (landed, ready, in flight,
waits, expected RED, the RED-hash watch, design readiness, acceptance, usage) is
listed as unavailable with its reason. SPEC-0027, ADR-0038, the plan of record
`docs/plans/grill-cycle-export.md` and cases X1000 to X1006 hold it. The author
reported 57 of 58 steps of `bash tests/run.sh` green before a rebase, the skipped
step being a lint that reported it checked nothing; the gate has not been re-run
for the whole round. The author wrote both the tool and its cases, so an
independent read of X1000 to X1006 is open. The version bump is left to the
round's release pass.

### Cycle readiness view — 2026-12-07

Commit 4469cae. The workspace's Development inspector gained a "Cycle readiness"
section. The binary embeds `tools/cycle-export.py` and the two seed files it
loads and, per run, writes them to a fresh private directory and runs them under a
system Python 3.10 or newer in isolated mode (empty environment, no stdin, a 10 s
deadline, capped output, cancellable, never the plant's copy). If no suitable
Python is found the view says so and shows nothing else. A missing hold is shown
as "No hold recorded here · not a readiness result"; every status the export does
not compute is listed with its reason; refused, timed-out, oversized, malformed,
truncated, stale and no-Python results each have a labeled state. The Python floor
was measured: byte-identical output on 3.10, 3.11, 3.12 and 3.14, an import
failure on 3.9. The package source inventory now covers `include_str!` targets.
Seen working on 2026-12-07 on a disposable plant (a fresh seed install plus the
seed's cycle fixture, X11 through Xwayland): the unit listed, Readiness run, eight
increments shown, one with a real hold ("unruled Q1.1 in questions/batch-1.md
touches it"). Not verified: Windows (`py -3` discovery) and the macOS system
Python, which is older than 3.10 on some releases.

### Launch cancelled on Linux — 2026-12-07

Commit 2a71b22. On Linux every registered console launch ended in "Console launch
cancelled." Root cause, shown with a temporary backtrace: the form's busy state
deactivates the focused Launch button; FLTK then empties its focus widget and
re-focuses inside the still-focused window in the same call, delivering a focus
event to a form widget whose handler observed the window while the focus widget
was empty. The `app::focus()` proxy read that as the window going inactive and
back, which advanced the ownership epoch twice and cancelled the pending startup.
Window activity on Linux and Windows now comes from `fl_xfocus`, the window FLTK
records as holding the system's keyboard focus (X11 FocusIn, Wayland keyboard
enter, `WM_SETFOCUS`), which the hand-off leaves alone and a system unfocus
clears; macOS still reads `NSWindow.isKeyWindow`. The symbol is internal to FLTK,
pinned by `fltk-sys` 1.5.23, so a later version that drops it fails at link time.
The regression test `focus_hand_off_inside_the_window_keeps_launch_ownership`
fails with the old signal and passes with the new one under Xvfb and under
native KDE Wayland; it is ignored in the normal gate because it needs a display.
End to end on X11 through Xwayland: register a folder, launch, type into the
shell, open the Inspector. Not verified: a native Wayland launch driven by input,
and a Windows launch.

### Readiness view process cleanup — 2026-12-07

Commit 2d3065e, after CI for 4469cae and 2a71b22 failed on Linux and on macOS
arm64. On Linux the deadline kill reached only the direct interpreter; a
grandchild that inherited the output pipe (Debian's `dash` forks `sleep`) kept it
open and the reader joins waited out the grandchild's 30 s sleep. The
interpreter now leads its own process group on Unix and the whole group is killed
on timeout, overflow or cancel; reader threads write to a shared buffer and the
caller waits at most 250 ms after a kill or 500 ms after a normal exit (on
Windows the child joins the kill-on-close job object). Three new tests fail
against the old code after 30 s each and pass in about a second. On macOS the
work directory is deliberately under `/private/tmp`, never the caller's `TMPDIR`
(which could point into a plant), and the macOS build sandbox only allows its own
temp directory, so four readiness tests failed with a permission error; the
production rule is unchanged and the tests now use the sandbox's temp directory.
At the time of writing, the run for 2d3065e had Linux x86_64, Linux aarch64 and
Windows green and macOS arm64 and Intel unfinished, so the macOS fix is
unconfirmed.

### Paste and copy on Linux and Windows — 2026-12-07

Commit 32fa479. Paste was macOS-only: `clipboard_text()` returned nothing
elsewhere. On Linux (Wayland first, X11 fallback) and Windows the focused terminal
requests the clipboard from FLTK and receives the text as a paste event (on X11
asynchronously, so the read waits up to 0.75 s for the selection owner; if none
answers nothing is pasted). The text passes the same bounds as on macOS: 64 KiB,
valid UTF-8, no NUL, and a paste with line breaks asks for confirmation bound to
the pane and its focus. Paste is Shift+Insert and copy is Ctrl+Shift+C (copy
already worked through FLTK); Ctrl+Shift+V stays Split vertical and plain Ctrl+V
and Ctrl+C reach the terminal program as before; macOS keeps Command+V and
Command+C unchanged. Evidence: two new tests (shortcut mapping per platform,
paste-text validation), 385 passed with 28 ignored at the author's checkout, and
an end-to-end run on a private X server against a disposable plant: a one-line
paste reached the shell, a two-line paste raised the confirmation and left both
lines unsubmitted after confirming, and a mouse selection followed by Ctrl+Shift+C
put exactly that text on the clipboard. Not verified: native Wayland, Windows at
runtime (cross-build only), and the macOS path after the change (CI only). The
native window theme stays macOS-only on purpose.

### Committed binaries refreshed — 2026-12-07

All five binaries under `workspace/bin/` were replaced with the artifacts of CI
run 47818585983 (commit 32fa479: watcher, readiness view, focus fix, process-group
kill, paste). Every SHA-256 file was checked against its artifact, the macOS Apple
Silicon binary was taken from the verified package archive, `notices.py --check`
passed and `NOTICES.md` was regenerated unchanged, and the launcher ran `--version`
on this Linux host. Still not verified: a window launched from any committed
binary, and any run on Debian 12, Ubuntu 24.04, a Raspberry Pi, an interactive
Windows desktop, or Gatekeeper and SmartScreen.

### Visual refinement, revision 2 — owner direction and plan, 2026-12-07

The owner supplied five 1920 by 1080 mockups and an interaction contract, now kept
unchanged under `workspace/design/visual-reference-v2/` (README, five PNG and SVG
files; the SVGs were checked for scripts and external links first). The owner's
direction, in their words of 2026-12-07: follow the reference and remove no
functionality that it does not show; add settings and theming; theming means changing
the main palette colours, not custom themes; the interface theme and the terminal
palette are separate settings; the settings panel follows the reference's design
language. No theme files, no named user themes, no import or export.

An independent read-only mapping against the code found that the left and right panel
split already exists, so this is a restyle, a resize and a decoupling and not a rebuild.
The reader is the one real behaviour change: today it is tied to console selection and
the reference requires it to stay bound to the console and plant a reference was
clicked from. Other findings: the toolbar and footer are built inline in a single
`run()` in `dynamic_panes.rs`; neither panel is resizable; terminal references have no
hover affordance and are disabled while a program tracks the mouse; preferences
deliberately save no executable; there are no Claude Code or OpenCode presets; FLTK
1.5.23 ships SVG support by default, so icons need no new dependency; fonts cannot be
bundled because FLTK loads only fonts from disk files.

Defaults chosen by the implementer from the mapping's proposals, not decided by the
owner, and open to the owner's reversal at any time:
- Harness: save only a harness kind (claude-code, opencode, shell) and look it up on
  PATH when needed; custom executables stay unsaved.
- Search shortcut is Ctrl+Shift+K, so plain Ctrl+K keeps reaching the terminal.
- Windows dark title bar: enable the extra `windows-sys` feature (no new crate).
- Reference links inside programs that capture the mouse: Shift+click.
- Window minimise, maximise and close stay OS-native; fonts are the system sans and
  monospace; no bundled font; a per-console palette override is out of scope.

Phases, one writer on `dynamic_panes.rs` at a time: P0 mechanical extraction with no
behaviour change; P1a interface theme tokens, icons and preferences v7; P1b terminal
palette (parallel with P1a); P2 top bar and status bar; P3 pane headers; P4 left
navigation and icon rail; P5 document inspector bound to its source console, with the
link affordance; P6 Projects launcher; P7 Settings panel; P8 narrow-width rules and the
real-application verification sweep. Accessibility remains the last job, gated on the
owner's explicit go; existing accessibility must not regress.

### Visual redesign, field testing and platform findings — 2026-12-07 (late)

Commits on `gui_beta` after the earlier entries, with the evidence each carries
in its own message and tests: `cec0b29` (extraction, no behaviour change),
`2b135b3` and `c6ad601` (terminal palette; interface tokens, icons, system sans,
preferences v7), `00d6bf6` (top bar, status bar), `f65d1dd` and `a0046e1` (pane
headers; a panic on key events fixed), `236a97c` and `957d200` (sidebar and rail;
sidebar hosts the inspector), `7ab40c0` (Projects launcher), `c607334` and
`0957b54` (document inspector and its polish), `1d916ac` and `1a8e962`
(Settings), `ab6ebbf` and `a62ade6` (final chrome; widths; drill-in styling),
`2d3065e`, `20d7c2b` and `ee8785e` (CI repair on macOS and Windows),
`b621873`, `425c910`, `a58ed34` and `96b61e1` (references in full-screen
programs), `3f37568` (no panic without a screen), `71814d3` (New console, New
terminal, folder chooser), `18335b9` (opening size), `23da152` and `934f5a0`
(sidebar repaint and persistence).

Findings worth keeping: a Raspberry Pi 4 with no monitor runs a Wayland
compositor with no output, which made the window-size code panic until it was
made to ignore an implausible work area; a headless second compositor gives a
virtual 1920×1080 screen for tests; the Linux aarch64 build is 31 MB resident
and about 2.4 % CPU idle there; a reviewer audit by capability found three real
losses (starting a stopped console, keyboard access to the pane menu and
Settings, keyboard entry to the sidebar) that were fixed; the app's click
handling was verified only on X11 until the Wayland investigation above.
Limits: nothing was verified on a real HDMI display, with a screen reader, on a
Windows or macOS desktop, or with the native folder chooser on a real desktop.

### Windows binary refreshed — 2026-12-08

The committed `workspace/bin/windows-x86_64/cypress-workspace.exe` was the
artifact of CI run 47818585983 and had fallen behind the day's GUI, painter and
inspector work. It is now the artifact of run 47937745847 (commit 376ca4e, the
`gui_beta` tip at the time): that run's Windows build and Windows run jobs
passed — `--help`, the disposable ConPTY self-check and the unit-test suite on a
Windows runner — as did both Linux jobs; both macOS jobs failed, as in run
47936986885. The SHA-256 file matches the artifact. `NOTICES.md` was regenerated
beside it: the only change is `dwmapi.dll` joining the system-DLL imports, the
crate inventory unchanged. Under wine on this host the artifact answers
`--help` and `--version`, and its unit tests pass 600 of 603, the three failures
being wine-environment artefacts (two filesystem-confinement tests over Named
Data Streams and 8.3 short names, one preference test) that the real Windows run
does not have. A local rebuild from the same commit through `windows-build.sh`
gave a byte-different, size-identical executable; the CI artifact is the one
committed. Still carrying run 47818585983: the other four binaries. Still
unverified: a window launched from any committed binary and an interactive
Windows desktop.

### Linux binaries refreshed — 2026-12-08

The committed Linux x86_64 and aarch64 binaries were the artifacts of CI run
47818585983 (commit 32fa479) and had fallen behind 60 commits touching the
build inputs. They are now the artifacts of run 47937745847 (commit 376ca4e,
the tip the Windows refresh above was taken from): that run built each
architecture in Debian 12 and ran the workspace's tests on its own runner, and
both Linux jobs passed. Each SHA-256 file matches its artifact. `NOTICES.md`
was regenerated beside both binaries and is unchanged: the crate inventory and
the system-library imports did not move. On this x86_64 Linux host the new
binary answers `--version` and `--help`; the aarch64 binary was not run here
(no aarch64 emulation on this host) and rests on its CI run. Still carrying run
47818585983: the two macOS binaries, whose jobs failed in run 47937745847.
Still unverified: a window launched from any committed binary.

### Coding harness detection and session resume — 2026-12-09

The owner asked on 2026-12-09 that the workspace detect which coding harness was
running in each pane and, when the restored workspace starts that pane
again, resume that pane's own session, and only for a pane in which a harness
really ran. Done as follows (the design and its limits are in
`workspace/DEVELOPMENT.md`, "Coding harness detection and resume"; the user's
view is in the guide's "Registered workspace").

A probe lists the processes under each running pane's root (Linux `/proc`, macOS
`libproc` and `sysctl`, Windows Toolhelp) at most every five seconds on its own
thread, only on a UI pass that runs anyway, and once more at close. The nearest
interactive Claude Code, OpenCode, Codex or Prime Agent is the pane's harness.
Claude Code (`~/.claude/sessions/<pid>.json`) and Prime Agent (its session lease)
give the exact session of the process; Codex gives it through the session file it
holds open (Linux); OpenCode, and Codex elsewhere, are paired by time with the
processes of the same harness in the same folder, read from `opencode.db` by a
small read-only SQLite reader and from the first line of Codex's session files,
and an ambiguous pairing gives no id. The record is saved as `layout.sessions`
(no schema version change, damaged entries dropped one by one, ids checked
before any command line). Start console resumes it, as arguments of a project
console running that harness and typed into the shell everywhere else, behind
the new Behaviour switch "Resume coding sessions when starting a restored pane"
(on by default). Codex and Prime Agent are also choices of the project harness
picker now.

Evidence: unit tests for every reader against synthetic files (a Claude pid file,
a Prime lease, Codex names and first lines, an SQLite database and write-ahead
log written by SQLite itself with interior pages, overflow chains and a damaged
log tail), the pairing of several processes in one folder, id validation, the
resume command for each harness, layout round trip and size cap, the setting's
persistence and the Settings row; 34 new tests, and 946 in all pass on Linux. End to end on a
private Xvfb display with stand-in programs named `claude`, `opencode`, `codex`
and `prime-agent` that write the same files as the real ones: four panes (a
Claude Code project console, a Shell project console and two plain terminals)
were detected with their exact ids, saved at close, and resumed on the next start
with `--resume <id>` as a launch argument and `--session <id>`, `resume <id>` and
`--resume <id>` typed into the shells; two OpenCode panes in one folder each kept
its own session; a missing `codex` left its pane as before with a notice; the
switch turned off started the harness without resuming. Not verified: the real
harnesses resuming (none was run), and the macOS and Windows probes, which CI
builds but which have not met a harness.
### Power saving mode — 2026-12-09

The owner named the paint-share hold of commit 8e9b27f **Power saving mode** and
asked for a switch. It is a Settings switch in Behaviour, Off by default, with
the note "Lowers the redraw rate under heavy output to use less CPU, for example
on a Raspberry Pi". The choice is saved in `workspace.json` as the optional
boolean `appearance.power_saving` (no schema version bump; a value of any other
type is ignored), read at startup and applied live. While it is on, painting is
held to a share of 0.4 of the UI thread, the share measured to meet the 50 % bar
on the Raspberry Pi class, and the frame rate falls smoothly under heavy output;
a pane quiet for 50 ms still echoes at once and typing latency is unchanged. The
environment variable is now `CYPRESS_WORKSPACE_POWER_SAVING=1` (forces it on; the
switch shows On) and `CYPRESS_WORKSPACE_POWER_SAVING_SHARE` overrides the share;
the earlier `CYPRESS_WORKSPACE_PAINT_SHARE` was never released and is gone. Off
costs nothing: no window flush ahead of the wait and no timer. Checked on a
private Xvfb: the switch toggled by real clicks, saved, and restored after a
restart. Not run on a Pi.

### Workspaces inside the window — 2026-12-09

The owner asked on 2026-12-09 for "workspaces inside workspaces": several
arranged sets of terminals in one window to swap between, close to virtual
desktops. Done as follows (the design and its limits are in
`workspace/DEVELOPMENT.md`, "Workspaces"; the user's view is in the guide's "The
window").

A window holds one to nine workspaces, each with its own split tree, ratios,
zoom, minimized panes and selected pane, shown one at a time. The terminals of a
hidden workspace keep running: they stay in the one pane map, their output is
parsed under the existing hidden-pane hold and nothing of theirs is painted, and
a single workspace adds no timer and no per-turn allocation. The top bar has a
switcher right of the pills (the shown workspace's number and name, a numbered
chip for each other one, **+**), which folds into one chip with a menu where the
bar is narrow; the overflow menu lists every workspace with New, Rename and
Close. Ctrl+Shift+1 to 9 show a workspace and Ctrl+Shift+. and , step through
them, chords that were free. Rename edits the name in place over the chip (Enter
keeps, Escape discards, 40 characters). Close asks in the confirmation card
whose default keeps, ends the workspace's terminals as Close console does, and
refuses the last workspace. **Move to workspace...** in the pane menu and the
Split and move menu sends a pane with its session to another workspace or a new
one. A bell or an exit in a hidden workspace puts a dot on its chip, and Next
console needing attention goes there when the shown workspace has nothing
marked. New consoles start in the shown workspace; the dock, the Arrange bar,
pane dragging, the drop target and the accessibility tree see only it; the
counter and the Projects launcher count every workspace. The layout section
keeps the first workspace where it was and adds the optional `workspaces`,
`workspace` and `name` keys (no schema version change, damaged entries dropped
one by one, 64 panes over all workspaces, per-workspace console indexes for
titles, minimized panes, start folders and harness sessions).

Evidence: 23 new unit tests (the model's switches, ids across switches and
closes, moves, close and cap; the saved form's round trip of three workspaces,
the per-workspace session index, the single-workspace file unchanged, damaged
entries, the 64-pane and nine-workspace caps, nine full workspaces under 160 KiB,
a project or terminal in a hidden workspace; the top bar's switcher at every
width from 730 to 3440 px; the chords; the menus). Live on a private Xvfb display
with plain terminals only: a counter loop in workspace 1 and a `date` loop in
workspace 2 kept running across switches by chip clicks, Ctrl+Shift+1, 3, . and
, with no gap in their output; rename, a move by the pane menu and by the Split
and move menu (into a new workspace), the attention dot and the Ctrl+Shift+F5
jump, closing a workspace through the card (its shell ended), the folded
switcher and its menu at 730 px, and after a restart both workspaces, their
names and the shown one restored with stopped panes. Not verified: Wayland,
macOS and Windows, and the Raspberry Pi.

2026-12-10 (record recast, owner decision): the names of two sibling plants this record read as data were recast as "the first plant" and "the second plant"; every fact stays. The original text remains at the prior tag and in history, which was not rewritten.
