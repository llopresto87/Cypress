# Developing CYPRESS Workspace

The optional native application is `cypress-workspace` and uses FLTK. It is
OS-agnostic by design; see [Platform support](#platform-support).
The separate Iced fixture supports interface development. Both are
experimental local builds. Ordinary CYPRESS installation and seed checks
do not require Rust or the workspace.

## Working agreements

These are the owner's standing rules for work on the workspace, whoever or
whatever does it (the dated entries in
`docs/plans/workspace-implementation.md` record when each was stated).

- Follow the visual reference (`design/visual-reference-v2/`), but edit existing
  code and reattach working mechanisms instead of rewriting; where the new UI
  exists, delete the old one. Never add or remove interface scaling: the app
  follows what the operating system gives it.
- Colours: the interface theme and the terminal palette are separate settings;
  only main palette colours are editable, no theme files, and no limits on the
  colours a user may choose (contrast is advisory).
- The sidebar page changes only through Back and persists through a collapse;
  the bars keep the last project when a plain terminal is selected; the right bar
  never appears or disappears on its own. A click on a reference in a terminal
  must open it.
- Accessibility is the last job and starts only on the owner's explicit go; keep
  what exists compiling and passing.
- Tests and fixtures use invented project and file names, never names from the
  owner's real projects (private). Real plants are read only, with an explicit
  read-only instruction in every prompt typed into an agent program.
- Test windows are opened only on a private virtual display (an own Xvfb, with
  `WAYLAND_DISPLAY` unset and verified empty before every display run); never on
  the owner's desktop unless the owner asks. Processes are killed by PID, never
  with `pkill -f` on a pattern.
- Parallel work: one writer per file. Each brief names the files the agent owns
  and the files it must not touch, and says other agents are editing the tree.
  Narrow tasks go to fresh agents (a fork inherits the whole conversation).
  Spawning with worktree isolation needs the shell inside a git repository. Builds
  go in each worktree's `.build` and are deleted afterwards (a shared `/tmp`
  tmpfs filled up with per-agent caches). Sonnet-class agents are the default;
  the strongest model is for problems that are really hard or when the owner
  asks.
- Commits carry no AI attribution lines and use the owner's configured identity.
- Raspberry Pi 4 testing uses a headless second compositor and writes only to
  `/tmp/cw` on the board, without root; the board's own compositor is left alone.
  Its address and access are private and are not recorded in this repository.
  The recipe is
  `WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_HEADLESS_OUTPUTS=1 WLR_LIBINPUT_NO_DEVICES=1 labwc -C <dir>`
  and `wlr-randr --output HEADLESS-1 --custom-mode 1920x1080` (the owner's
  target size). The app refuses a preferences folder that is not mode 0700;
  `CYPRESS_WORKSPACE_CONFIG_DIR` overrides it.

## Platform support

`workspace/scripts/dev.sh` is the one entry point. On macOS it runs the pinned,
sandboxed flow described below. On any other host it hands off to
`scripts/dev-system.sh`, which uses `cargo`, `rustc`, `cmake`, `make` and a
C++ compiler from `PATH`, builds offline unless `--online` is given, and does
not sandbox the build. `bootstrap` and `package` exist only in the macOS flow.

```sh
workspace/scripts/dev.sh doctor
workspace/scripts/dev.sh --online check   # first run fetches locked crates
workspace/scripts/dev.sh test
workspace/scripts/dev.sh run
```

Checked on Linux x86_64 (Arch, Rust 1.100.1): `check` and `test` pass; the
opt-in PTY tests (`cargo test -- --ignored`) pass except
`scoped_lookup_against_explicit_plants`, which needs the
`CYPRESS_READONLY_PLANT_*` variables, and
`focus_hand_off_inside_the_window_keeps_launch_ownership`, which needs a
display (`xvfb-run`, or a desktop session). A launched window was checked on
Linux (X11 through Xwayland on KDE): registering a folder and launching a
console. Not yet checked on Linux: packaging.

Known parity gaps outside macOS:

- The AccessKit adapter is attached on macOS only; accessibility is deferred and
  gated on the owner's explicit go.
- The native window theme is set on macOS only, on purpose: FLTK offers no
  supported way to color window decorations on Wayland or X11.
- The pinned, sandboxed bootstrap and the package flow exist only on macOS Apple
  Silicon. Linux and Windows binaries come from the container builds below.

### Which tests to run

Run the tests of the module you changed while you work, and the whole suite once
before a push: `workspace/scripts/test-changed.sh` runs the modules changed since
`origin/gui_beta`, `workspace/scripts/test-changed.sh <module>` runs the tests
whose path contains the name, and `--full` runs everything. A workspace-only
change needs no repository gate (`tests/run.sh` checks the seed). Benchmarks answer
one question each: run the rows the change can move, interleaved against the base,
and no more. CI runs the full suites on every push, so a local full run is only
for finding a failure before CI does.

The UI crawl clicks the running app on a private Xvfb display and checks the
invariants of SPEC-0002 §4.7 after each click: run
`workspace/tests/ui/crawl.py --binary <absolute binary> --shard <state>` from
`Cypress/`, where the shards are the states G01, G02, G03, G04, G04S, G05, G06,
G08, G12, G13, G21 and G30, and `--part K/N` splits a shard into slices that run
at once. A shard too long for one run needs its slices, and the command line
names the count (`SLICES` in `crawl.py`). Every part of a shard takes the same
`--seed`; the command line refuses a part of several without one. Every left
click also goes out as Shift, Ctrl and Alt clicks, with the modifier held around
the button. The report lands under `workspace/.build/crawl/`. `--tree-walk` clicks the
rectangles the app reports for its own controls instead of a grid, and needs a
binary built with the test-only geometry dump into its own target directory,
never a release path or `workspace/bin`:
`(cd workspace/experiments/terminal-stack && cargo build --release --locked --features geometry-dump --target-dir "$PWD/../../.build/geometry-dump-target")`.
Given a binary without the dump, the tree walk stops at setup.

## Committed binaries

`workspace/bin/<os>-<cpu>/` holds a binary and its SHA-256 for `linux-x86_64`,
`linux-aarch64`, `macos-aarch64`, `macos-x86_64` and `windows-x86_64`, each with a
`NOTICES.md`. `workspace/cypress-workspace` (`.cmd` on Windows) checks the hash
and runs the one for the host. How each is made:

- Linux: `scripts/linux-build.sh --publish` builds in a Debian 12 container
  (glibc 2.34 measured, 2.36 enforced; Wayland first with X11 fallback) and
  records the SHA-256. `workspace-native.yml` runs it on native x86_64 and arm64
  runners and runs the tests there; `scripts/linux-cross-aarch64.sh` is a local
  fallback that cross-builds the arm64 binary and cannot run it.
- Linux X11 libraries: both binaries list `libXinerama.so.1`, `libXcursor.so.1`
  and `libXfixes.so.3` as `NEEDED` (read with `readelf -d`; FLTK links them
  even when it runs on native Wayland), and a minimal Wayland desktop such as a
  bare labwc install does not have them, so the loader refused to start the
  binary. Every other `NEEDED` library (cairo, pango, wayland-client/cursor,
  xkbcommon, dbus, libX11, fontconfig, libc) comes with such a desktop. There is
  no dlopen for these three, so the publish step (`scripts/bundle-x11-libs.sh`)
  copies the Debian 12 builds from the build image into
  `bin/linux-<cpu>/lib/` with their Debian copyright files and `PACKAGES.txt`,
  and `bin/linux-<cpu>/cypress-workspace.sha256` lists the binary and the three
  libraries, so the launcher's `sha256sum -c` covers all four. The launcher puts
  `lib/` first on `LD_LIBRARY_PATH` only when `ldd` reports an unresolved
  library, so a host that has them keeps its own. `notices.py` records them
  under "Redistributed shared libraries".
  `scripts/test-minimal-wayland.sh` (also a step of the Linux CI job, run on the
  fresh build) starts the launcher in a Debian 12 container with the desktop
  libraries but no libXinerama, libXcursor or libXfixes, and first checks that
  the bare binary fails there.
- macOS Apple Silicon: the pinned package flow through `scripts/ci-native.sh`.
  macOS Intel: a native build on an Intel runner with the runner's CMake and Rust
  1.100.1, so its toolchain is not attested.
- Windows: `scripts/windows-build.sh` (see Windows below).
- CI refreshes them on `main`, and nowhere else. A push to `main` that touches
  the build inputs (`workspace/**` except `workspace/bin/**`, the workflow, and
  the three embedded seed files) builds every target; when all five build jobs
  pass, the `publish-binaries` job runs `scripts/ci-publish-binaries.sh` on the
  run's artifacts, which verifies each SHA-256 against the checksum CI published,
  installs the binaries (Apple Silicon from the verified package tarball),
  regenerates and checks `NOTICES.md`, runs `test_notices.py`, starts the Linux
  x86_64 binary through the launcher, writes `bin/BUILT-FROM.txt` (source commit,
  run id and URL, date, SHA-256 of each binary), and makes one commit by
  `github-actions[bot]` that touches only `workspace/bin/**`; the job pushes it
  to `main`. The bot identity is deliberate: the commit is a CI product, not
  something a person or an assistant wrote. `BUILT-FROM.txt` replaces the
  hand-written plan entries; CI does not edit the plan record.
  - Guards: the workflow has no pull-request trigger and the job is skipped on
    forks and on every branch but `main`; it needs all five build jobs to
    succeed (no `always()`); it checks out `main` and stops with a notice when
    `main` has moved past the run's commit (the newer push has its own run); the
    script refuses to start on a dirty tree, refuses any change outside
    `workspace/bin/**`, and the job checks the commit's paths again before the
    push; the job's `permissions: contents: write` is the only write grant in the
    workflow and its concurrency group (`publish-binaries`, no cancelling)
    serializes publishes. The bot's commit does not rebuild anything: the paths
    filter excludes `workspace/bin/**`, and a push made with `GITHUB_TOKEN` does
    not trigger workflows anyway. The job summary carries `git diff --stat` and
    `BUILT-FROM.txt`.
  - On `gui_beta` (and any other branch) the `publish-dry-run` job runs the same
    script with `--no-commit`, so it is tested on every push and writes nothing.
  - Operating rule. Develop on `gui_beta`. Merge into `main` (fast-forward). CI
    refreshes the binaries on `main` with one bot commit. Then
    `git fetch && git merge --ff-only origin/main` back into `gui_beta`. Never
    refresh binaries by hand on `gui_beta`: a hand commit there makes `main` and
    `gui_beta` diverge from the bot's commit and breaks the fast-forward.
  - Bootstrap and refresh by hand: once the workflow is on `main`, run
    `gh workflow run workspace-native.yml --ref main` (or **Run workflow** on
    `main`). It builds the tip of `main` and publishes it. The same button
    re-publishes after a failed publish job.
  - If `main` becomes protected, the default `GITHUB_TOKEN` cannot push to it.
    Use a deploy key with write access, or a GitHub App token that is allowed to
    bypass the protection, and give it to the checkout step of
    `publish-binaries` in place of the default credentials.
  - Cost. Every refresh adds about 50 MB of binaries to history (the committed
    set is about 52 MB, and a binary rarely delta-compresses against its
    predecessor). The paths filter, the concurrency group and one commit per run
    limit that; they do not remove it. If it becomes a problem: refresh only on
    version tags through the release workflow, or move the binaries to release
    assets and keep a small downloader, which gives up the clone-and-run
    requirement.
- They are not signed or notarized, and the SHA-256 beside each detects
  corruption, not a hostile commit. A binary is stale whenever the source or one
  of the three embedded seed files (see Cycle readiness and Python) changes after
  it was built.

## New console, New terminal and the folder chooser

The top bar has two creation buttons. New console (Ctrl+Shift+N) opens another
console in the project of the selected console, the way the Projects launcher's
Open does (the project's stored harness, Automatic placement); with no project
selected it opens the Projects launcher. New terminal (Ctrl+Shift+T) opens the
user's shell (`SHELL`, else the platform default) in the home folder and ties it
to no project: nothing is registered, no plant is read, and the project history
is untouched. Such a pane shows "No project" in the sidebar, counts as a console
but not as a plant, and says so when a reference in it is clicked.

A plain terminal is saved in the layout as `{"terminal": true}`. The preferences
file requires at least version 8 once such a pane is saved. Older local files
still load and keep their version until a newer feature needs it.

Wherever a project folder is asked for (the launcher's "Open project directory…"
and Relocate…, and the registration form's Browse… button) the app opens
FLTK's `NativeFileChooser` in folder mode: native on Windows and macOS; on Linux
it loads GTK at run time when it can, then `zenity` or `kdialog`, and otherwise
shows FLTK's own chooser. No dependency is added. The chosen folder is registered
by the same code that registers a typed path. While the chooser is up the window
is not read as inactive, so a launch in flight is not cancelled, and the keyboard
goes back to where it came from. It starts at the parent of the project opened
most recently, else the home folder.

Debug builds (not release builds) read `CYPRESS_WORKSPACE_TEST_PICK_FOLDER`: when
set, the chooser returns that folder without opening a window (an empty value is a
cancel). It exists to drive the application on a display with no desktop portal.
The native chooser itself has been exercised on no real desktop yet.

## Bookmarks

Bookmarks is the Projects launcher's sibling for plain terminals: a list of
folders without a plant from which a new plain terminal can be reopened. It opens
from the top bar's Bookmarks pill (right of Projects), Ctrl+Shift+B, the top bar's
"..." menu and the empty workspace's Bookmarks button. The panel is built from the
launcher's own pieces (the overlay, the geometry, the placement segments, the
search field "Find a folder by name or path...", Esc, Up, Down, Enter and Tab) and
only one of Projects, Bookmarks and Settings is open at a time. A row shows the
folder's name, its path with the home folder written `~`, when it was last opened,
Open, a pin and a "..." menu (Rename, Open in Split right, Open in Split below,
Remove bookmark). Rename edits the name in the search field; an empty name brings
the folder's own name back. A folder that is gone shows "Unavailable" with Remove
only and is never opened in the home folder instead. A folder that is a registered
project is not listed (it belongs to Projects); this is decided when the list is
shown, so the saved record stays.

Open starts a new plain terminal through the same path as New terminal (same
gates, placement and capacity checks), with the shell's working directory set to
the folder and the pane's own title text set to the bookmark's name, which the user
can edit or clear. Folders get into the list three ways: "Add folder..." in the
footer (the folder chooser; canonical path, deduplicated, refuses a registered
project and anything that is not a folder), "Bookmark this folder" in a plain
terminal's pane menu (the folder is read from the shell process at that moment),
and automatically: when a plain terminal is closed, its shell has ended or the
window closes, its last known folder becomes an unpinned recent bookmark (never the
home folder or a project's). The last known folder is read only on those events
and when the user selects another pane: nothing polls, and a shell that exits on
its own can only be recorded as of the last read.

The list is at most 64: the least recently opened unpinned entry makes room, a
pinned one is never dropped, and a list that is all pins refuses a new folder.
It is saved as an optional `bookmarks` list in `workspace.json`
(`path`, `name`, `pinned`, `last_opened`), omitted when empty, with no schema
version change; a damaged entry is dropped on its own. A plain terminal started
from a bookmark also keeps its start folder in `layout.cwds` (omitted when none),
so a restored, stopped terminal starts again in that folder when it still exists
and in the home folder otherwise.

Reading a shell's folder works on Linux (`/proc/<pid>/cwd`) and macOS
(`proc_pidinfo`); on Windows, and elsewhere, "Bookmark this folder" says it is not
available and "Add folder..." is the way in.

## SSH projects and bookmarks

Both panels use `src/dynamic_panes/ssh_dialog.rs` and the validated target in
`ssh.rs`. A destination is a host or alias with an optional `user@` prefix.
The absolute POSIX folder stays a string throughout. Open and Start console
use OpenSSH to connect to the saved target. New console and Split in an SSH
pane open fresh remote sessions. New terminal stays local.

Resolve the client from absolute PATH directories (`ssh.exe` on Windows).
The user's SSH configuration is trusted, including any helpers it runs.
The client requires an already trusted host and
noninteractive public-key authentication. It requests a PTY without forwarding
the agent, X11 or ports. One remote command checks a literal `cd -P` before
launching anything, including a fallback shell.

`registration/ssh_prefs.rs` decodes up to 64 distinct SSH rows per list in
`ssh_folders`. An SSH project takes display precedence over a bookmark for the
same destination and folder. Each `ssh` layout leaf has its own kind, destination,
folder, program and random pane session name. A bad row is skipped. A damaged
SSH leaf or repeated pane session name invalidates the layout. The first SSH
row or pane raises the file version to 9 permanently. Older clients refuse it.
Use a separate pre-SSH copy for rollback. The same lock, atomic write, layout
revision and 256 KiB file limit apply.

SSH panes skip local plant, cwd and harness probes. A restored pane with resume
enabled can request the remote harness's latest session only for a unique
destination, folder and program across all panes. Only explicit tmux or GNU
Screen selections can reattach a terminal. They use the saved pane name,
rotated on a restored start with resume disabled. Screen lookup uses the
C-locale socket listing and POSIX awk. An ambiguous lookup or failed attach
falls back to a remote shell. Test with `test_ssh` and `test_ssh_command` on
the private display using the fixture client and synthetic remote programs.

## Workspaces

A window holds one to nine workspaces, each its own arrangement of panes, shown
one at a time (`src/pane_layout/workspaces.rs` for the model,
`src/dynamic_panes/workspace_switch.rs` for the name editor and the folded
switcher's menu, the switcher itself in `top_bar.rs`).

The main loop keeps one `Layout`, the shown workspace's, and every pane command
works on it as before. `Workspaces` holds the others: each one's name, its
`Layout` (split tree, ratios, zoom and minimized list), the console that was
selected in it, and its member list, computed when it is put away (a hidden tree
does not change, so a per-turn look at its consoles allocates nothing).
Switching exchanges the shown layout with the target's and restores the target's
selection. Every pane of every workspace stays in the one `panes` map, so the PTY
readers, the harness probe, the console counter, the Projects launcher's active
counts and the shutdown path cover them all without change. `project()` hides
every frame and shows only the shown tree, so a hidden workspace's panes are
hidden frames like minimized ones: their output is parsed on its turn and held
by `HIDDEN_OUTPUT_WAKE`, nothing is painted, and the drop target, pane dragging
and the accessibility tree (which list visible frames) see only the shown
workspace. With one workspace the switcher's per-turn update compares one name
in place, and no timer exists.

Console ids come from one sequence for the window: a layout is raised past the
highest id any workspace has used (closed ones included) before it hands out an
id again, when it is shown or a console moves into it, so an id is never reused
for another console. Moving a console to another workspace closes it in the
shown tree and adopts the same id beside the target's tree (`Layout::adopt`), so
its session, title and output go with it. Closing a workspace ends its consoles
as Close console does (the plain terminal's folder becomes a recent bookmark, the
session gets the shutdown deadline). The model is pure and tested: round trips of
selection, zoom and minimized panes, id uniqueness across switches and closes,
moves into empty, zoomed and full workspaces, the cap of nine and the names.

Saved form. The first workspace is the layout section as it always was, so a
window with one workspace that keeps its default name writes the same file as
before. More workspaces add optional keys and no schema version:
`layout.workspaces`, a list with each other workspace's `name` and its own
`nodes`, `selected`, `titles`, `minimized`, `cwds` and `sessions`;
`layout.workspace`, the place of the shown one (omitted for the first); and
`layout.name`, the first workspace's name when it is not the default. Console
indexes in a workspace's lists count that workspace's own leaves in saved order,
so the index space of `sessions` is per workspace and a dropped workspace takes
its own lists with it and moves no other index. Reading drops a damaged entry by
itself (not an object, nodes or selection unreadable, a tree that does not
rebuild), drops an entry that would take the total past 64 panes, and keeps at
most eight entries; a shown index that names a dropped or damaged entry shows the
first workspace. Restoring rebuilds each workspace with ids after the previous
one's. All panes of all workspaces come back stopped, and the harness records of
the panes of every workspace are restored, probed while they run (hidden panes
included) and saved at close. Nine workspaces with 64 panes at their largest
titles, folders and session ids encode to under 160 KiB, inside the 256 KiB cap.

Limits. A build that does not know the keys opens the first workspace alone and,
if it saves, drops the others. Zoom is kept per workspace while the window is
open but is not saved, as before. The chords are Ctrl+Shift+1 to 9 (show) and
Ctrl+Shift+. and , (next, previous); they were free in `Command::from_shortcut`
and a terminal program does not receive them. X11 reports the unshifted key; the US shifted
symbols are accepted too, which another layout's shifted digits are not. Next
console needing attention moves across workspaces when the shown one has no
marked console. The switcher, the overflow menu's workspace section and the
folded menu were checked on X11 only; Wayland, macOS and Windows have not run it.

## Coding harness detection and resume

A local pane remembers which coding harness ran in it and which session, so that
Start console on the restored pane can resume that session
(`src/dynamic_panes/harness_resume.rs`, with `sources.rs` and `sqlite.rs`
beside it, and the platform probe in `src/process_probe.rs`).

The probe takes the root process of each running local pane (the shell, or the
harness a project console runs directly) and lists what runs under it. On Linux
it walks `/proc/<pid>/task/*/children` from the roots when the kernel offers
that file (`CONFIG_PROC_CHILDREN`) and otherwise reads every
`/proc/<pid>/stat` once; names come
from `/proc/<pid>/exe`, arguments from `cmdline` (the first four, 512 bytes
each) and the start time from the `starttime` field. macOS uses
`proc_listallpids`, `proc_pidinfo(PROC_PIDTBSDINFO)` (parent, start time,
controlling terminal), `proc_pidpath` and `sysctl(KERN_PROCARGS2)` for the
arguments. Windows takes a Toolhelp snapshot (`CreateToolhelp32Snapshot`:
process id, parent and executable name) and the start time from
`GetProcessTimes`; it reads no arguments, because another process's command
line is only reachable through its memory, so on Windows a harness is
recognised only by an executable named `claude.exe`, `opencode.exe`,
`codex.exe` or `prime-agent.exe`, and one started by `node.exe` is not. A child
that claims a parent which started after it is not that parent's (a reused
process id), on every platform.

A process is a harness when its executable, its `argv[0]` (a program that
renamed itself: Claude Code's native binary is named after its version and
runs as `claude`), or the script an interpreter runs (`node .../prime-agent`,
`node .../claude-code/cli.js`, a shell script named `claude`) is `claude`,
`opencode`, `codex` or `prime-agent`, unless its subcommand or options make it
a server or a one-shot run (`opencode serve`, `claude -p`, `codex exec` and
the like) or the platform reports it has no controlling terminal. The pane's
harness is the one nearest its root, so a harness that starts another keeps
the pane.

The session id comes from the most exact source each harness offers. Claude
Code writes `~/.claude/sessions/<pid>.json` (or under `CLAUDE_CONFIG_DIR`) for
every interactive process, with the process id, the session id and, on Linux,
the start ticks, which are compared so a reused process id never borrows an
old file. Prime Agent's lease (`~/.prime/agent/session-leases/*/owner.json`)
names its owner's process id, start (`proc:<ticks>`) and session file; the
file's name is the id. Codex keeps its `rollout-*.jsonl` session file open, and
on Linux the process's open descriptors (`/proc/<pid>/fd`) name it; the id is
the end of the file name. OpenCode's process carries no session at all: its
`session` table in `opencode.db` (under `XDG_DATA_HOME`, else
`~/.local/share/opencode`) is read by a small read-only SQLite reader that lays
the committed write-ahead-log frames over the database pages, never locks and
never writes; it reads `id`, `parent_id`, `directory`, `time_created` and
`time_updated` (the record format makes it pass over the columns stored before
them), at most 64 MiB of log and 400,000 pages, and any inconsistency is an
error, never a guess. Codex without a readable open file (macOS, Windows) uses
the first line of its session files instead (`session_meta`: id, folder,
creation time; nothing after that line is read).

OpenCode, and Codex in that fallback, are paired by time with every process of
the same harness that runs in the same folder, on the whole system (an
OpenCode in another terminal counts too). One process alone in its folder takes
the top-level session it was most recently active in since it started, so a
session it switched to counts. Several processes pair in start order, and only
when each one's window (from its start to the next one's start; the last runs
on) holds exactly one newly created session and none is left over; anything
else is ambiguous and no pane in that folder gets an id, so the harness starts
fresh there. When the session records cannot be read at all and the process is
alone in its folder, the record says "continue" (`--continue`, Codex
`resume --last`). Two seconds of slack absorb the gap between a process's start
and its stamps.

Cadence: the UI loop asks for a probe at most every five seconds and only on a
pass it makes anyway, so the probe adds no timer and no wake-up of its own. The
probe runs on one long-lived thread (`cypress-harness-probe`) that blocks on its
channel between requests, is started on the first request with a running pane,
and keeps what does not change between probes (each Codex file's first line;
OpenCode's rows until the database or its log changes size or time). A pane
whose program ended loses its record at the next pass. When the window closes
the probe runs once more on the UI thread before the shells are asked to end,
and what runs then is what is saved. While a resume command waits for its
pane's prompt, a 150 ms timeout keeps the loop turning; nothing else is armed.

The record is saved beside the layout as `layout.sessions`, a list of
`[console index, {"harness": "claude" | "opencode" | "codex" | "prime", "id": ...,
"continue": true}]` (`id` and `continue` omitted when absent or false), with no
schema version change; the layout is saved at close when a record changed even
if nothing else moved. A damaged entry, an unknown harness, an index past the
last pane or a repeated index drops that entry only. An id is kept only when it
is 1 to 128 ASCII letters, digits, `-` or `_` and starts with a letter or digit,
so it can never be read as an option or as shell syntax; the check runs when a
record is made and again when it is read. Sixty-four records with 128-character
ids, with the longest titles and folders beside them, stay under half the
256 KiB file cap (`sixty_four_maximal_titles_folders_and_sessions_stay_inside_the_preferences_size_cap`).

Starting a restored pane that has a record (and the Behaviour switch on): a
project console whose stored harness is the recorded one starts it with the
resume arguments appended as separate argument-vector words (`--resume <id>`,
OpenCode `--session <id>`, Codex `resume <id>`, Prime Agent `--resume <id>`);
a plain terminal or a Shell project console starts its shell as before and
types `<program> <arguments>` and Enter into it 300 ms after the shell first
moves the cursor (its prompt), or after 4 s without a prompt, and gives up
after 30 s; a project console that runs another harness directly has no shell
to type into and starts as before. A program missing from the app's `PATH`
(which a shell's own startup files may extend) is not typed, and the notice
strip says so. The switch is saved as `appearance.resume_sessions: false`,
absent when on.

Limits, stated: the harness homes are taken from the app's own environment
(`HOME`, `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `XDG_DATA_HOME`), so a pane whose
shell changes them is read in the wrong place and gets no id. The session
formats are the harnesses' internal files and may change; each reader answers
"no id" when a file is missing or different. Their shapes were checked on Linux
against Claude Code 2.1.340, OpenCode 2.4.6, Codex CLI 0.174.0 and Prime Agent
0.10.1 in December 2026, and the detection and the resume were run end to end on
a private display with stand-in programs named like the harnesses that write
the same files; no real harness was run. The macOS and Windows probes are built
by CI and have not been run against a harness.

## Interface themes and colours

The interface has three themes: Dark, Light and High contrast (pure black
surfaces, white text and lines, a bright cyan accent whose selected rows take
black text, bright green links). The top bar's sun button cycles Dark, Light,
High contrast, Dark, and its tooltip names the next one; Settings offers the
same three as cards. The choice is stored as `appearance.theme`
(`"dark"`, `"light"` or `"high-contrast"`) in the same preferences version as
before: a build that does not know `"high-contrast"` reads it as no choice and
uses its default. `CYPRESS_WORKSPACE_THEME` accepts the same three names, in any
case, when no theme is saved.

Under High contrast the terminal palette's Match mode resolves to a
high-contrast terminal (white on black, bright ANSI colours that each read at
7:1 or better). The explicit Dark, Light and Cypress default terminal palettes
stay selectable on their own.

The interface theme and the terminal palette are separate settings: only the
Match mode reads the interface theme, by name, and nothing else about a console
does. The pane body, the stopped, exited and failed placeholder (its text, its
Start console, Retry or Locate folder button, fill, 1 px outline and hover),
the scrollback review, selection, links and cursor all come from the resolved
terminal palette. The placeholder derives from the palette's own background and
foreground (the foreground when it reads at 7:1, black or white otherwise), so
its text keeps 4.5:1 and its button outline 3:1 on any background. The terminal's black is exactly `#000000`: every colour the terminal renderer
paints goes through `theme::color`, which maps pure black to FLTK's own black
(`Color::from_rgb(0, 0, 0)` alone would be colour 0, the application foreground,
white here, and would paint any true-black cell white in every theme).

Colour choices are not limited. Any value is accepted for any role: the
interface's background, title bar, outline, text, accent and link colours, and the terminal's
foreground, background, cursor, selection and link colours and the sixteen ANSI
colours, in every theme. A typed value is `#rrggbb` or `#rgb`, with or without
the `#`, and so are a grey of one or two digits (`0`, `00`, `f`) or one digit
repeated (`0000`): pure black is accepted in every spelling. Four or five other
digits are ambiguous, so Settings says what it takes ("use 6 or 3 hex digits,
for example #000000") instead of guessing. That syntax is the only check; no
setting has to be switched off to use a colour. Contrast is advisory: after a colour is
applied, Settings may show a quiet line such as "Low contrast 2.1:1 for text on
its worst surface (applied)". Every preset chip is shown in every theme.
Settings has "Reset interface colours", "Reset terminal colours" and "Reset all
colours", drawn in a fixed black-on-white pair (not from any colour a user can
edit) and reachable with Tab.

If an unreadable choice ever locks the window up, start the application with
`CYPRESS_WORKSPACE_RESET_COLORS=1`. At start it ignores the saved colour
overrides, interface and terminal, and clears them from the preferences file
(the chosen theme and terminal palette preset stay). The Settings footer says so.

## Clicking a reference in a terminal

A recognised reference (ADR-0024, SPEC-0012, ...) opens in the document inspector
on a plain click, in every terminal. While a full-screen program has mouse
tracking on, the same plain click (press and release without dragging) also goes
to the program as its normal mouse report, so a click on such text may act in both;
Shift+click opens the reference alone and sends nothing to the program. Drags, clicks
off a reference, the wheel and the right and middle buttons are the program's
alone. The status bar says so while the pointer is on a reference under tracking.

A printed path is a link too, but only when it names a file that exists in the
project of that console: `docs/a.md`, `./src/lib.rs`, `src/lib.rs:123:9`, an
absolute path or a `~/` path that lies inside the project folder. The terminal
looks, at scan, hover and click time, with one `lstat` per path component and a
non-blocking open (never a directory scan), and remembers each answer, a
missing file too, for 3 seconds; a scan makes at most 48 fresh look-ups. Trailing
sentence punctuation and brackets, quotes, backticks, bullets and box-drawing
characters around the path are not part of it. Never a link: a path with `..`, one
outside the project (also by absolute path), through a symbolic link, to a
directory, FIFO or device, through an excluded directory (`.git`, `node_modules`,
`target`, ...), with control characters, or over 256 bytes (an identifier stays
capped at 128). A space ends a token, so a path with spaces (escaped or quoted)
is not a link, and a path the program itself hard-wraps with a newline is two
tokens and not a link; a soft wrap is joined as for references. A plain terminal
(no project) runs no detection. Clicking opens the file in the inspector through
the plant's confined handles: Markdown renders as any plant document (a `:line`
is ignored there), another text file opens as paged Source (monospace, 8 KB
pages, at its line with 3 lines above), a file with NUL or invalid UTF-8 shows
"Binary file", and one over 8 MiB shows "File too large to preview: N KB". The
header shows the plant-relative path. Only a clicked text file is admitted to the
reader (in memory, 128 at most), so Markdown links inside documents still open
Markdown only. Mouse tracking, Shift+click and the status-bar hint behave as for
references. The sidebar's All documents is unchanged.

A reference that soft-wraps across terminal rows is one reference: the rows of a
wrapped line are read as one line (at most 1024 cells at a time, so a longer
line is cut into runs of whole rows, and a token over 128 bytes is refused), the
mark, the hover highlight and the click cover every row it occupies, and a row
repaint owes the whole wrapped line. The first row of the main screen starts a
token; a full-screen program's first row still proves nothing.

What makes a gesture a click is decided from the press, not from FLTK's click
flag at the release: the pointer may stray 3 pixels from the press and the
gesture is still a click, whatever drag events arrive meanwhile and however long
the button was held, and the release opens by what the press was (so Shift
timing at the release does not matter). A native Wayland compositor reports
pointer motion below one pixel, and FLTK turns each report into a drag even when
the integer position is unchanged, so a click with a resting hand arrives as
drags; counting those as a drag had made a reference open on X11 and not on
Wayland. To drive this on a headless wlroots compositor, one persistent virtual
pointer connection (not one `wlrctl` call per click, whose device coming and
going drops the seat's keyboard and leaves the window inactive) with a held
virtual keyboard (`wtype -s`) is needed.

## Third-party notices for the committed binaries

`workspace/scripts/notices.py` writes `bin/<os>-<cpu>/NOTICES.md` for each
committed binary, offline and deterministically (`--check` reports staleness).
Per target triple it takes the closure of normal dependencies from
`cargo metadata --filter-platform ... --locked --offline`, the license files
packaged in each crate (plus the retained upstream texts in
`experiments/terminal-stack/notices/upstream/`), FLTK's bundled C and C++
sources from the locked `fltk-sys` crate (FLTK, zlib, libpng, IJG libjpeg,
nanosvg, and libdecor on Linux), and the binary's own import table for the
dynamic libraries. The Debian GCC, mingw-w64 and Rust-standard-library license
files that the build containers carried are kept in `NOTICE-texts/`, copied
from the pinned build images, and cited by name. `test_notices.py` checks that
the files are current, that every linked crate has a row with at least one text,
and that the library list matches the binary. Its regeneration tests are skipped,
with the reason printed, on a host without cargo or the locked crates.

What this does not establish, and the owner has not decided:

- Whether redistributing these binaries in a public repository is cleared. The
  files are an inventory, not a legal opinion.
- Three crates on Linux (`accesskit_atspi_common`, `accesskit_unix`,
  `atspi-proxies`) and two on Windows (`accesskit_windows`,
  `winapi-x86_64-pc-windows-gnu`) ship no license text. Their notices show the
  texts of a sibling crate from the same repository and say so; those have not
  been compared with that repository's own files.
- The inventory is the dependency graph, not a link map, so a crate the linker
  dropped is still listed. FLTK's `CREDITS.txt` was not audited line by line.
- The C++ runtime is statically linked on Linux and Windows. The GCC Runtime
  Library Exception text is in the Debian `copyright` files under `NOTICE-texts/`
  and was not separately reviewed. macOS links the system `libc++abi`.

## Cycle readiness and Python

The Cycle readiness inspector view embeds three seed files at compile time
(`tools/cycle-export.py`, `tools/cycle.py`,
`templates/knowledge-graph/grill-lint.py`) and runs them with a system Python 3.10
or newer; it is the only workspace feature that needs Python. The floor is what
was measured: the export's output was byte-identical on 3.10, 3.11, 3.12 and
3.14 and the tool does not import on 3.9. The seed's declared floor for its other
tools is 3.14; this view does not need that. The package source inventory
lists the three files, and `test_ci_package.py` fails if a package omits an
`include_str!` target. Editing any of the three files changes what the binary
embeds, so the committed binaries and their `NOTICES.md` are stale after such a
change until rebuilt. Not exercised yet: Windows (`py -3` discovery, the
MinGW-built binary) and macOS system Python, which is older than 3.10 on some
releases.

### What an investigation can establish on a v11 plant

Use a binary built against the seed being checked. A plant can carry local
overrides and older tools even when the version string matches. The following
boundaries apply to the dedicated views. Opening a file manually as text
doesn't add it to a structured view.

| Question | What the reader can establish | Next evidence needed |
| --- | --- | --- |
| Was the latest grow or graft effective? | `src/plant.rs` checks the seed marker and reads its declared version. | Compare the installed engines, delivered files, host set and projections separately. The seed's `tools/graft-ready.py` is for trusted projects and has an adoption mode. Do not run it automatically on a folder opened in Workspace. |
| Which project instructions apply? | `inspector/knowledge_graph.rs` resolves direct `nodes/*.md` entries. | Inventory `docs/graph/method/` separately for `cypress.role-adaptation/1` candidates. Preserve invalid or duplicate targets as diagnostics. Distinguish composition, projected bytes, session activation and successful reads after compaction. A hook on disk proves none of the last three. |
| What did the team check? | `recorded_evidence.rs` recognizes optional `behavioral-test:v1` in a unit ledger. Unfamiliar proof values retain raw access. `inspector/cycle_readiness.rs` shows RED observations, design markers and separate review outcomes from `cypress.cycle-export/1`. | Reuse requires identity, freshness, independence and execution checks in `cycle.py`. The export drops the reviewed revision. An accepted row cannot clear a later revision, and a resolution marker cannot clear a review by itself. |
| Which units and costs are covered? | Structured cycle inspection targets `docs/graph/plans/grill.md` and direct unit records. Recorded usage surfaces authored metrics. | Other plans need explicit plan-to-unit binding. Reconcile `spawns.jsonl` with `tokens.jsonl` by spawn ID, keeping direct session actions and multi-increment groups separate. Unreported counts remain unknown. |

For a future compatibility view, start with an on-demand, bounded, data-only
snapshot of install and projection drift. Test a current plant, an older one
and a matching version stamp with one outdated file. Invalidate results on
a project switch or source change. Keep host sessions, transcripts, scripts
and repair operations out of the reader.

## Windows

The default shell of a console is PowerShell: PowerShell 7 (`pwsh`) when it is on
`PATH`, otherwise the Windows PowerShell that ships with the system
(`%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe`), and `cmd.exe`
only when neither exists. On macOS the default shell is zsh, then bash; on Linux it is
bash (see the shell choice in `registration/harness.rs`). Shells start as login shells
(`-l`), so the user's profile puts their tools, such as `claude`, on `PATH`. An app started from the Dock or Finder gets launchd's minimal `PATH`, so on macOS it asks the
user's login shell for its `PATH` once at startup (`login_path.rs`, 3 s limit, skipped when started
from a terminal) and adopts it, which is how a harness such as `claude` is found. A plain terminal still honours `SHELL`
where it names a usable shell.

An independent review of the port (commits 9dc0d03 to 689ecd8) found defects that
have since been fixed, and limits that remain. None of it has been exercised on a
real Windows desktop.

Fixed since the review:

- Stopping a live console no longer reports "could not be confirmed":
  portable-pty 0.9.0's Windows `kill` returns the opposite of `TerminateProcess`'s
  result, so it is ignored and the observer confirms the exit.
- `cypress-workspace.cmd` clears inherited `ACTUAL` and `EXPECTED` and no longer
  breaks on a path containing `)`.
- Plant reading refuses only name-surrogate reparse points (symlinks, junctions)
  and anything it cannot classify, so OneDrive placeholders and dedup files read.
- Closing a console keeps draining the ConPTY reader, and the shell runs in a
  kill-on-close job object, so a stopped console takes its grandchildren with it.
- The startup check settles for up to 150 ms, `open_private` creates only the
  final folder, and Windows plant-confinement tests exist (junctions, replaced
  graphs, a swap race, drive, UNC and device forms, alternate data streams, 8.3
  aliases, case variants).

Still open:

- The `ClosePseudoConsole` and job-object behavior on a real desktop, and on
  Windows before 11 24H2, was not observed; a grandchild started before the job
  assignment is not covered.
- No ACL check on the preferences folder, and the gap between resolving a parent
  and opening a child is not closed (see below).
- CI runs `cypress-workspace.cmd` only through its synchronous path
  (`--help`); the detached no-argument start has not been run on a desktop.

No console window (GUI subsystem):

- The release executable is linked for the Windows GUI subsystem
  (`windows_subsystem = "windows"`, PE Subsystem 2), so a double-click or a
  shortcut opens the app with no black console behind it. Unit-test executables
  (`cfg(test)`) and debug builds stay console programs, so test output is
  captured and `cargo run` prints. `windows-build.sh` checks the PE header
  (`scripts/check-pe-subsystem.py`): the shipped binary must be GUI, the test
  executable console.
- Command-line modes (`--help`, `--self-check`, any start with an argument)
  call `AttachConsole(ATTACH_PARENT_PROCESS)` first and point stdout and stderr
  at the parent console only when those handles are not already valid, so a
  pipe or file from the parent (CI, a redirect) is left alone. A start with no
  argument attaches and prints nothing; its startup failures (for example an
  unusable preferences folder) and panics show in a message box instead. In
  PowerShell, pipe a GUI-subsystem program's output (`| Out-String`) to make
  the shell wait for it.
- Children started by the app (the readiness Python export) use
  `CREATE_NO_WINDOW`; console shells run in a ConPTY and have no window.
- `cypress-workspace.cmd` with no argument checks the hash, then starts the
  executable detached (`start`) and exits at once; with arguments it runs it
  synchronously and returns its exit code. A `.cmd` always shows a console for
  a moment when double-clicked; to avoid even that, double-click
  `bin\windows-x86_64\cypress-workspace.exe` itself.

`workspace/scripts/windows-build.sh` cross-builds `cypress-workspace.exe` and a
unit-test executable for `x86_64-pc-windows-gnu` inside Debian 12 with
MinGW-w64 (posix threads), so no Windows toolchain or Visual Studio is needed
and the MSVC build of FLTK 1.5.23 (a `copysign` redefinition) is avoided. The
executable imports only Windows system DLLs. `--publish` writes it and its
SHA-256 to `bin/windows-x86_64/`, which `cypress-workspace.cmd` verifies.
The `windows-run` CI job downloads both executables to a Windows runner and runs
`--help`, the ConPTY `--self-check` and the unit tests (292 passed, 22 ignored
on the first full run).

How it differs from Unix, all by design of the port rather than missing checks:

- Consoles run on ConPTY through blocking reader and writer threads. There is
  no hangup signal: stopping closes the pseudoconsole, then kills the process.
- A registered console starts directly in the project folder after its identity
  is re-checked; there is no descriptor-passing launch helper.
- Plant files are read by emulating descriptor-relative opens: a child is
  opened by its parent handle's final path and must land directly inside it,
  and links and junctions are refused. The gap between resolving the parent and
  opening the child is not closed the way a Unix descriptor-relative open
  closes it.
- Preferences live in `%LOCALAPPDATA%\cypress-workspace`, locked by a file
  inside it. Windows has no mode bits, so the check that the folder is private
  and user-owned is not made; the folder inherits its parent's ACL.
- Not on Windows yet: the accessibility adapter and screen capture permission
  handling. The Windows binary is unsigned.

## What the helper does (macOS)

On native Apple Silicon macOS, `workspace/scripts/dev.sh bootstrap`
provisions the pinned Rust/Cargo **1.100.1** toolchain and CMake **4.1.3**
under the checkout's ignored `workspace/.build/`. Its default is offline.
Place the exact archives in `workspace/.build/downloads/` or explicitly
allow a download for this invocation.

```sh
workspace/scripts/dev.sh --online bootstrap
workspace/scripts/dev.sh --use-local doctor
workspace/scripts/dev.sh --use-local run
```

Bootstrap preserves existing tool directories and does not attest those
existing files. `--use-local` explicitly selects and trusts the current
contents of `.build/toolchain` and the project-local CMake bundle.
`--toolchain DIR` and `--cmake-dir DIR` explicitly select other trusted
local files. The helper rejects redirected tool directories and symlink
executables. Version probes use a clean environment and a sandbox that
blocks writes, network access, and child forks. Probes have a 15-second
deadline, a 64 KiB combined output limit, and require successful process
exit. Version
checks do not authenticate an existing manual installation. A successful
bootstrap authenticates the extracted files at installation time.
Xcode, Command Line Tools, and system packages remain separately managed.

### Pinned download provenance

| Tool | Pinned artifact | Compressed bytes | SHA-256 |
| --- | --- | ---: | --- |
| Rust/Cargo 1.100.1 | [Rust arm64 release archive](https://static.rust-lang.org/dist/2026-11-27/rust-1.100.1-aarch64-apple-darwin.tar.xz) | 156751084 | `d3ef86b9c27587497485824d8d485146c6759041c6f343e81f962213b3ea6752` |
| CMake 4.1.3 | [Kitware macOS Universal release archive](https://github.com/Kitware/CMake/releases/download/v4.1.3/cmake-4.1.3-macos-universal.tar.gz) | 81205391 | `c49928ef376f563214902d0a9b5de619febc7d3cef9a42b8ce8e208911d3e50b` |

The Rust archive and release-manifest OpenPGP signatures verified against
the Rust release key `108F66205EAEB0AAA8DD5E1C85AB96E6FA1BE5FE`.
The manifest's SHA-256 was
`5b7037aed7436905b9c8ebc5af92554df9e045408a294a8f08f216ff7687d273`.
[Release announcement](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/)
and [release manifest](https://static.rust-lang.org/dist/channel-rust-1.100.1.toml).

Kitware's signed checksum file matched the asset digest published alongside
the release. Its OpenPGP signing subkey was
`C6C265324BBEBDC350B513D02D2CEF1034921684` under Brad King's primary key
`CBA23971357C2E6590D9EFD3EC8FEF3A7BFB4EDA`. The app bundle is verified
against the Apple Developer ID team `W38PE5Y733` and bundle identifier
`org.cmake.cmake` before local publication.
[Kitware release assets](https://github.com/Kitware/CMake/releases/expanded_assets/v4.1.3).

Normal provisioning compares cached or downloaded bytes to the reviewed pins
in [bootstrap.py](scripts/bootstrap.py). It does not retrieve trust sidecars
or require GPG. Verified archives are unpacked under private staging with
path, type, decoder-memory, decompressed-byte and tar-metadata limits.
Global PAX records and GNU sparse metadata are rejected before processing,
and processed member metadata is discarded.
A downloaded archive
enters the shared cache only after staging and verification complete, as a
separate file from the private extraction snapshot. Known CMake framework
links are created only after ordinary files are in place. The bootstrap assembles Rust components
directly without running the upstream installer. Tools are probed in a
network-denying, read-only sandbox before an exclusive atomic move. Existing
custom and project-local installations are left in place.

The selected Xcode or Apple Command Line Tools must provide `xcrun`, `clang`,
`clang++`, `ar` and a macOS SDK. Select or install those tools separately using
Apple's procedures; the helper will only check and use them. It sets `CC`,
`CXX`, `AR` and `SDKROOT` for the invoked Cargo process to the paths reported
by `xcrun`. The exact Apple toolchain and SDK version are not pinned, so a
successful local build alone does not establish a bit-reproducible release.

The native terminal also requires CMake **4.1.3** and `/usr/bin/make`.
Tool probes and bootstrap require Python 3.9 or later from the selected
Apple developer tools. During earlier validation, a
reconfiguration of an old FLTK CMake cache attempted to install `libfltk_z.a`
in `/usr/local/lib`; the OS rejected that write. The file was absent afterward.
Changing native compiler settings may reset cached values, so checking the
prefix before a build is insufficient. Terminal builds now run under macOS
`sandbox-exec` with writes restricted to the local Cargo cache, a fresh
terminal target, local temporary files, and `/dev/null`. The helper rejects
symlinked build directories and nondefault terminal build locations. A clean
offline build and terminal tests passed; a separate deliberate CMake install
targeting `/usr/local` was denied by the sandbox. This check is for this host
and does not establish support for other macOS versions or platforms.
`sandbox-exec` is a deprecated macOS facility. If it is absent, tool probes
and native builds fail with a diagnostic. The sandbox is not a security guarantee for arbitrary
untrusted build scripts, and it does not sandbox the application or its shells.

On Apple Silicon macOS 27.2.1, the offline command installed both pinned
toolchains from copied, checksum-verified archives into an empty disposable
workspace. The bootstrap took 17.55 seconds and local prerequisite checks
passed. The freshly installed Cargo built and ran a dependency-free
`aarch64-apple-darwin` executable with a lockfile, fresh caches and a
network-denying sandbox. The checkout's original cached archives and 13
selected host and workspace tool paths had no observed changes. Tool probes
and the smoke build had sandboxed write limits. The complete bootstrap ran
without an outer sandbox because macOS prevents nesting the tool probes.

## Commands

Run from the repository root after installing the local tools with
bootstrap or supplying trusted compatible paths.

```sh
workspace/scripts/dev.sh --use-local run
```

The native workspace is the default component. The same tool arguments
support `doctor`, `check`, `test`, and `build-release`. Existing
`--component terminal` invocations still select this binary. Use
`--component fixture` for the separate Iced UI fixture, which does not
require CMake. The test action leaves opt-in tests ignored. To run the
disposable terminal self-check, append `-- --self-check` to the launch command.
Use `-- --terminal-fixture` only when intentionally opening the fixed
four-console fixture.

The local release build can also be started directly.

```sh
workspace/scripts/dev.sh --use-local build-release
workspace/.build/terminal-helper-target/release/cypress-workspace
```

The `cypress-workspace` manifest enables read-only plant capabilities by default.
`--plant-links` remains accepted for previous invocations. Launching the
terminal does not connect to either sibling plant unless you explicitly select
its opt-in read-only trial or register and inspect that project. The explicit
read-only trial is documented in the [native workspace guide](experiments/terminal-stack/README.md).

`doctor` checks executables, versions, host and native prerequisites; it does
not build, check that dependencies are cached, or establish platform support.
`check`, `test`, `run` and `build-release` use `--locked --offline` by default.
If dependencies are missing, the action fails rather than downloading them. To
explicitly permit Cargo to acquire the selected lockfile's dependencies, add
`--online` **before** a build action. That invocation may use the network
for the selected Cargo dependencies. Only the separate bootstrap action
can acquire Rust or CMake.

```sh
workspace/scripts/dev.sh --use-local --component fixture --online check
```

By default, Cargo's home is `workspace/.build/cargo`, temporary files are under
`workspace/.build/tmp`, and fixture outputs go to `workspace/.build/target`.
The native build target is `workspace/.build/terminal-helper-target`, separate
from the old experimental target. The terminal build accepts only these default
locations and requires real directories, rather than symlinks, so its write
sandbox cannot inadvertently grant access to an external directory. The `run`
action builds under that sandbox, restores the caller's original environment,
then launches the program outside it; the environment and normal permissions of
its interactive shells are not replaced with the build environment.
The optional `CYPRESS_WORKSPACE_CARGO_HOME`, `CYPRESS_WORKSPACE_TARGET_DIR` and
`CYPRESS_WORKSPACE_TMP_DIR` environment variables explicitly select different
fixture build
locations. These may be outside the repository; the person selecting them owns
their contents and lifecycle. The selected toolchain's `rustc` is passed to
Cargo directly. None of these settings changes the user's global Cargo or Rust
configuration.

To inspect what Cargo would remove from the fixture's default build-output
location, run the following from the repository root:

```sh
CARGO_HOME="$PWD/workspace/.build/cargo" \
CARGO_TARGET_DIR="$PWD/workspace/.build/target" \
RUSTC="$PWD/workspace/.build/toolchain/bin/rustc" \
  workspace/.build/toolchain/bin/cargo clean --offline --locked \
    --manifest-path workspace/Cargo.toml --dry-run
```

Remove `--dry-run` only when intentionally clearing that entire build-output
location. This does not clean the separate terminal target, dependency cache,
downloads or toolchain. No cleanup is performed automatically.

## Local workspace packaging

`build-release` still builds an executable only. To produce a local
experimental archive on the tested Apple Silicon macOS build host, run

```sh
workspace/scripts/dev.sh --use-local package
```

The selected Apple developer tools must also provide Python 3.9 or later
through `xcrun`. The package action excludes `--online`. It seeds a fresh
workspace-local Cargo home with the existing registry index and compressed
archives, snapshots the terminal source into that slot, and builds with
`--locked --offline`. It does not import Cargo configuration, compiled
artifacts, or unpacked dependency directories from the ordinary development
cache. The invoked Cargo and native build run with a narrow environment and
the macOS sandbox confines writes to the isolated Cargo cache, build outputs,
and scratch directory, and disallows network access. The staged application
source and metadata remain outside those writable directories. Before
compilation, the packer compares unpacked registry source to the verified
archives and makes the registry read-only to the build. It checks both the
registry and staged application source again before packaging. The recorded
tool paths and executable hashes identify the compiler drivers, linker,
archiver, Cargo and CMake selected for the build. Tool selection and version
probes run as trusted host commands outside the Cargo sandbox.
Rust paths in the output use workspace-relative placeholders.
The action removes its temporary slot and retains the finished archive.

The archive and its SHA-256 sidecar are under the ignored
`workspace/.build/releases/` directory. From the artifact directory, verify
and unpack the archive as follows

```sh
shasum -a 256 -c cypress-workspace-aarch64-apple-darwin.tar.gz.sha256
tar -xzf cypress-workspace-aarch64-apple-darwin.tar.gz
./cypress-workspace/cypress-workspace
```

The archive contains build provenance and the lockfile, the staged application
source with a per-file SHA-256 manifest, notices found in the selected Cargo
build graph, and exact registry crate archives checked against their lockfile
hashes. The staged source identifies the workspace at invocation time, even
if the checkout changes while the build runs. It also
includes the local VTE source and patch notes. The native FLTK dependency
archive contains its bundled C sources. Cargo metadata reports build and
normal dependencies, so inclusion in the archive does not establish that a
crate or native library is linked into the executable. The package records
declared licenses and groups each dependency's notices with its exact
source. The thirteen registry crates whose archives omitted standalone
license files now have pinned upstream texts. See the [supplemental
provenance](experiments/terminal-stack/notices/upstream/README.md) for the
AccessKit Chromium notice and the objc2-encode license history. Missing
Cargo-graph notice coverage or a provenance mismatch stops packaging. Rust
standard-library notices are collected from the selected toolchain when
provided. Redistribution clearance remains unverified. The included sources are not a complete
Cargo bootstrap cache.

The packer snapshots one regular executable from the build outputs. It
verifies the snapshot is arm64 with a macOS build platform, checks that
dynamic library paths are canonical paths under the macOS system locations,
and uses that snapshot for the archive and checksum. The archive uses normalized timestamps,
permissions and entry order. Builds still depend on the selected Xcode and
SDK, whose versions are recorded. Byte-identical builds across environments,
clean-host execution, an app bundle, distribution signing, notarization and
publication are outside this local trial. The seed release workflow is
independent.

## Stress and performance suite

`cypress-workspace --bench <scenario>` is a hidden, self-driving benchmark of the
real window. It needs no keyboard, pointer, shell or Python. It opens N panes
(1, 2, 4, 6, 8 or 16, laid out as 1x1, 2x1, 2x2, 3x2, 4x2 and 4x4), starts a
deterministic workload in each, waits 1.5 s, measures for T seconds, prints a
JSON summary and exits. The workloads are the same binary re-executed as
`--bench-child <kind> <seed>`; the panes run the synthetic-project trial
(`--dynamic-layout` with the inspector fixture), so the paint, parse, link scan
and redraw paths are the product's.

```sh
cypress-workspace --bench flood-sgr --panes 4 --seconds 20 --json out.json \
    --target pi4-1080p --budget workspace/scripts/stress/budgets.json
```

Scenarios: `flood-ascii` (maximum-rate plain lines), `flood-sgr` (256-colour and
truecolor SGR on every line), `wide-text` (CJK, emoji, combining marks), `scroll`
(floods, then sweeps the viewport through the history at 60 Hz), `alt-redraw`
(full-screen alternate-screen repaint at 30 fps with mouse tracking on), `links`
(dense `ADR-`/`SPEC-` identifiers and paths), `resize` (window resizing during
output), `many-panes` (every pane floods; use with `--panes 4|6|8|16`), `idle`
(no output: the wake-up cost), `mixed` (short commands, a burst, a progress
bar) and `stream` (eight lines every 16 ms per pane, the pace of a program that
prints as it works: a few lines of scroll per paint). The states the app sits
in have scenarios of their own (see Wake-ups below): `typing`, `trickle`,
`blink`, `unfocused`, `minimized`, `minimized-stream` and `inspector`.
`--scrollback` takes one of the app's presets (0, 250, 500, 1000, 2000).
The window is sized to the screen; a layout that cannot open within 60 s exits
with code 3 and says so.

The summary carries, measured inside the app: paints per second and the draw
time p50/p95/max of one terminal grid paint (the `draw_*` metrics, which the
budgets bound), the same for a whole pane draw with its header and what is
drawn over the grid (`pane_paint_*`), parse time per output chunk,
chunks and bytes per second, redraw requests per second and chunks per paint
(the coalescing ratio), the latency of a probe byte echoed by the child until
the next paint that shows it, time to the first paint, and from `/proc` on
Linux: app CPU (total, UI thread, other threads), RSS, peak RSS, PSS, context
switches per second of the main thread, wake-ups per second of every thread
(see Wake-ups below), CPU temperature and clock. The hooks test one relaxed
atomic and do nothing without `--bench`. Every run ends with a check of row
repaint in the real window: owed rows are brought up to date, the window is
captured, every pane is repainted in full and captured again, and
`repaint_mismatch_px` counts the pixels that differ (it must be 0). The child's
latency probe is echoed as a visible character, as a typed key is, because an
invisible change no longer repaints anything.

Budgets are the file `workspace/scripts/stress/budgets.json`:
`{"<target>": {"<scenario>@<panes>": {"<metric>_max": n, "<metric>_min": n}}}`
(a row without `@` applies to every pane count). The app exits 1 when a run
exceeds one, which is the regression gate. The rows are generated, not typed:
`workspace/scripts/stress/make_budgets.py` takes the medians that `run.py
--save-baseline` wrote (3 runs, 10 s, 1920x1080) and adds the margins listed in
its header (draw p95 x1.5, peak RSS x1.35, latency p95 x1.6, flood throughput
x0.6; CPU only below saturation, because a flood always fills one core;
`repaint_mismatch_px` 0; the wake-up goals and the fluidity rows are listed
under Wake-ups below). They
bound regressions from the measured state, not the goal. Add a target row for
another machine by measuring it first and running the script with `--merge`.

`workspace/scripts/stress/run.py` (Python 3 standard library) runs the matrix,
starts a headless `labwc` or `Xvfb` when no display is set, samples the app and
the board once a second into a CSV per run (app CPU per thread, RSS/HWM/PSS,
system CPU, MemAvailable, swap, context switches, temperature, clock, minor
page faults), and
prints a table of medians over `--runs` with the change against a saved
baseline:

```sh
python3 workspace/scripts/stress/run.py --bin ./cypress-workspace \
    --target pi4-1080p --scenarios flood-ascii,alt-redraw --panes 1,4 \
    --seconds 15 --runs 3 --save-baseline before.json
python3 workspace/scripts/stress/run.py ... --baseline before.json \
    --budget workspace/scripts/stress/budgets.json
```

On a Raspberry Pi without a monitor, start a headless compositor first
(`WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_HEADLESS_OUTPUTS=1
WLR_LIBINPUT_NO_DEVICES=1 labwc`) and set `WAYLAND_DISPLAY`; the screen size is
reported with every result and must be compared like for like. A headless labwc
without input devices has no keyboard, so it sends no keyboard focus changes.
For X11 on the same board, a virtual X server with a minimal stacking window
manager (the X11 counterpart of labwc, click-to-focus) stands in for a desktop:
`Xvfb :45 -screen 0 1920x1080x24 -nolisten tcp &`, then `DISPLAY=:45 openbox &`,
and run with `WAYLAND_DISPLAY` unset, `DISPLAY=:45` and `FLTK_BACKEND=x11`
(with only `DISPLAY` set the default backend picks X11 as well). The window
manager moves the focus to a new window, so `unfocused` takes effect there. The
X11 runs on the Pi used the Debian packages `openbox`, `xvfb`, `xdotool`,
`x11-utils` and `x11-apps` (installed with `apt-get install
--no-install-recommends`, with their dependencies; `apt-get remove` the same
list to take them away). The X11 budgets are the `pi4-1080p-x11` rows. The suite is not
part of the gating CI: add it as a manual `workflow_dispatch` job on a native
arm64 runner if wanted, since CI hardware varies too much for absolute budgets.

`CYPRESS_DYNAMIC_FAST_PAINT_FIXTURE=1 cypress-workspace --dynamic-layout` runs
the offscreen pixel-identity fixtures. The row-buffer painter's: 15 cases are
painted by both painters and compared byte for byte. Row repaint's: 24 cases
(cursor move, single cell, progress bar step, cursor blink, link hover on and
off, selection extend and shrink, a change inside a wrapped reference;
output that scrolls by one, three and five lines, a reverse scroll, a scroll
region with a fixed bottom line, a scroll with the cursor on a moved row, on
a narrow screen, a long row scrolled away or under a short one, and with the
cursor far right, a viewport scroll and one through the history, which move
the painted rows and repaint the rest; a full-screen program that clears the
screen and draws it again with one line different, which repaints that row;
and a screen drawn all new and a resize, which must repaint in full) paint a
state in full, change it as the app does, repaint only the rows the pane asks
for under a clip of exactly those rows, and compare the result with a fresh
full paint byte for byte. They run on every platform with the painter that
platform uses; where painted rows cannot be moved (Windows) the scrolling
cases may repaint in full instead, and off Linux, where the toolkit clips to
one rectangle at a time and the clip is the rows' bounding box, each partial
repaint is also checked to leave every pixel outside its rows as it was. The
pane header's: 9 headers (active, unselected, stopped, a hovered and a
pressed button, a title being edited, a placeholder, a plain terminal) at 5
sizes, at the toolkit's scale and at twice it, drawn as the app draws them and
in one pass over the whole frame, compared byte for byte.

How a pane paints (`render_fast.rs`, `grid_damage.rs`, `redraw_gate.rs`,
`dynamic_panes/pane_header.rs`): on Linux rows are composed in `0x00RRGGBB`
words and handed to the toolkit's own Cairo context a run of rows at a time,
with no `draw_image` (which allocates two image-sized buffers and converts
every pixel per call); on macOS and Windows every glyph is a text draw of the
toolkit (the per-cell painter). The header and the card are drawn as one flat
fill of the card's interior and the gutter, the rounded card, the header bar
and the outline clipped to the strips around it, where their antialiased
edges are: the same pixels as drawing them over the whole frame, without
covering the pane three times. Row repaint is the same on every platform, under
FLTK's region damage and clip (on macOS the window's bitmap is kept between
flushes; on Windows the double buffer is). Each pane keeps a
signature of every viewport row as last painted (cells, selection, cursor);
output, a selection change, a blink or a hover damages only the rows that
differ, with FLTK's region damage, and the draw repaints only those rows and
not the header, so a Wayland commit copies and damages only them. Output that
scrolls the terminal (alacritty reports every scroll as full damage and not by
how many lines) or a viewport that moves through the history is told from the
row signatures: the shift that maps the most painted rows onto rows of the new
state is found, those rows are moved on the surface (`render_fast::copy_band`:
a `memmove` per pixel row when the toolkit's surface is in memory, as on
Wayland and in the Quartz bitmap a macOS window is drawn into, a Cairo copy of
the surface onto itself otherwise, as on X11; on Windows rows are not moved,
and output that scrolls repaints the rows that differ, or the pane when most
do), and only the rows that are new, the cursor row and the rows whose link
marks moved are painted. The copy and the damage stop at the widest row on the screen
before or after, since everything to the right of it is background on both
sides, and everything is repainted when no shift saves anything (a flood that
replaces the whole screen between two paints is told by three probe rows
before any row is hashed), when the rows are not known to be on the surface or
when a copy did not reach it. A full-screen program that clears the screen and
draws it again repaints only the rows that differ unless most do. Output that
leaves no row to keep or move (a screen drawn all new, a scroll of more than
the pane between two paints) repaints every row of the grid but not the
header, when the geometry, the colours and the header's status are the ones
already painted (`GridMemo::request_content`); a header that changed
meanwhile is repainted by the draw's follow-up. The
alternate screen, a resize or a colour change repaints the pane. A glyph whose
coverage is the same in its three channels (greyscale antialiasing, the usual
case) is blended from one coverage byte per pixel, the three channels in one
64-bit word with the same `div255` rounding (`render_fast::blend_gray`,
checked against the per-channel blend for every value). Callers that
move the viewport without asking `request_grid_repaint` (a pane's own
`redraw()`) repaint the whole pane, as before. Output
repaints of a pane are held to at least 16 ms apart, or one and a half times
what its paints cost when that is longer (at most 100 ms), which keeps a slow
full-screen program below the compositor's frame rate (on Wayland a frame drawn
while the last is still pending is committed as a whole-window copy). On
Wayland they also wait while the window's last frame is still with the
compositor (`redraw_gate::frame_pending` reads FLTK's `wld_window::frame_cb`):
the frame callback wakes the loop and every pane with new output is painted
in that pass, one flush and one commit with only their damage; a frame
pending for 100 ms gets one pass of drawing anyway. Nothing the user drives
waits for it. Power saving mode (the Settings switch, or
`CYPRESS_WORKSPACE_POWER_SAVING=1`, which forces it on) also
holds painting as a whole to a share of the UI thread, 0.4 unless
`CYPRESS_WORKSPACE_POWER_SAVING_SHARE` names another (above 0, below 1): each flush of the
window is timed, output repaints wait until the painting is paid back at that
share, every pane with output due is then painted in the same flush, and a
pane quiet for 50 ms paints its next change at once whatever the budget. It is
off by default; see CPU bar below for what it does on a Raspberry Pi and why
it is the owner's decision. Under X11 every window flush sends an event 0 to
every widget; the panes' and the status bar's handlers return at once on it
instead of measuring their text.
`CYPRESS_WORKSPACE_FULL_REPAINT=1` turns row repaint off;
`CYPRESS_WORKSPACE_LEGACY_PAINT=1` selects the per-cell painter at run time (and
full repaint with it); a toolkit scale other than 1 repaints in full as well.

Measured on a Raspberry Pi 4 (aarch64, 1920x1080 virtual output of a headless
`labwc` with the pixman renderer, median of 3 runs of 10 s; the governor could
not be pinned without root and stayed on `ondemand`, which ran at 1.8 GHz in
92 % of the once-a-second samples and lower only in idle ones; at most 38 °C),
before (the benchmark's own timer fix applied, nothing else) and after:

| scenario@panes | paint/s before → after | draw p95 ms before → after | CPU % before → after | RSS peak MB before → after | parsed KB/s before → after | latency p95 ms before → after |
| --- | --- | --- | --- | --- | --- | --- |
| mixed@1 | 14.9 → 15 | 13.53 → 9.62 | 34.69 → 8.5 | 43.98 → 45.01 | 36 → 36 | 41.9 → 12.37 |
| mixed@4 | 46.89 → 47.68 | 7.6 → 3.6 | 51.62 → 20.1 | 46.3 → 47.26 | 145 → 145 | 38.97 → 12.75 |
| mixed@8 | 88.84 → 90.6 | 4.72 → 1.83 | 68.45 → 29.99 | 46.88 → 47.88 | 281 → 289 | 50.42 → 12.15 |
| alt-redraw@1 | 16.3 → 32.75 | 51.39 → 23.09 | 100.88 → 83.36 | 45.62 → 46.51 | 946 → 954 | 183.75 → 48.46 |
| alt-redraw@4 | 57.74 → 125.14 | 11.23 → 7.07 | 100.98 → 94.16 | 46.24 → 47.16 | 838 → 837 | 69.3 → 23.14 |
| alt-redraw@8 | 88.5 → 242.35 | 5.5 → 3.89 | 101.39 → 92.08 | 43.97 → 45.18 | 897 → 898 | 90.28 → 11.83 |
| flood-sgr@1 | 21.85 → 33.96 | 35.85 → 13.5 | 101 → 104.92 | 48.18 → 49.09 | 1032 → 4900 | 139.06 → 55.21 |
| flood-sgr@4 | 55.72 → 86.5 | 10.16 → 3.81 | 104.55 → 107.75 | 48.87 → 49.79 | 3598 → 5648 | 216.25 → 125.26 |
| flood-sgr@8 | 77.9 → 103.1 | 5.14 → 2.9 | 106.83 → 104.99 | 46.66 → 47.75 | 5094 → 6715 | 283.3 → 235.35 |
| scroll@1 | 28.08 → 48.42 | 24.81 → 8.98 | 102.34 → 104.34 | 48.13 → 48.98 | 1610 → 2950 | 0 → 0 |
| scroll@4 | 84.46 → 124.84 | 7.04 → 2.73 | 102.72 → 103.95 | 48.78 → 49.63 | 1340 → 2083 | 0 → 0 |
| scroll@8 | 143.85 → 223.93 | 4.2 → 1.52 | 101.89 → 103.35 | 46.77 → 47.83 | 1161 → 1856 | 0 → 0 |
| links@1 | 27.73 → 44.09 | 24.42 → 8.49 | 102.84 → 105.99 | 48.38 → 49.34 | 1814 → 4609 | 108.24 → 61.26 |
| links@4 | 64.69 → 83.76 | 6.03 → 2.45 | 108.13 → 111.2 | 49.16 → 50.15 | 4251 → 5482 | 183.51 → 129.89 |
| links@8 | 80.01 → 92.91 | 3.89 → 1.65 | 109.71 → 105.59 | 47.14 → 48.23 | 5300 → 6305 | 280.11 → 257.02 |
| resize@1 | 25.86 → 42.14 | 37.05 → 13.84 | 101.44 → 104.54 | 59.03 → 60.47 | 1338 → 4595 | 0 → 0 |
| resize@4 | 61.99 → 86.05 | 10.51 → 3.83 | 103.48 → 104.22 | 78.8 → 79.9 | 3007 → 4647 | 0 → 0 |
| resize@8 | 98.74 → 127.59 | 5.42 → 1.79 | 103.63 → 104.74 | 74.48 → 77.73 | 4141 → 6083 | 0 → 0 |
| idle@1 | 0 → 0 | 0 → 0 | 0 → 0 | 42.98 → 44.14 | 0 → 0 | 0 → 0 |
| idle@4 | 0 → 0 | 0 → 0 | 0 → 0.1 | 43.59 → 44.74 | 0 → 0 | 0 → 0 |
| idle@8 | 0 → 0 | 0 → 0 | 0 → 0.1 | 43.73 → 44.8 | 0 → 0 | 0 → 0 |

The painting floor of a full-screen colour program at one pane is about 21 ms
per frame on the Pi (glyph blending and cell backgrounds for every cell, each
frame changes every cell), so it shows its 30 frames a second at about 84 % of
a core; a flood still fills one core by design, with more of it spent parsing.
Under X11 (a private Xvfb on the development host) the row painter's page-fault
storm came from cairo-xlib creating a shared-memory segment per uploaded row;
painting a run of rows per call ended it (mixed: 4200 to a few faults a
second, alt-redraw: about 59000 to a few dozen).

Moving painted rows, measured on the same Pi, output and window as above
(median of 3 runs of 10 s; before is the build with row repaint and the
repaint throttle, after the build that moves the rows that a scroll leaves on
the surface and repaints only the new ones):

| scenario@panes | paint/s | draw p50 ms | draw p95 ms | CPU % | RSS peak MB | parsed KB/s | latency p95 ms |
| --- | --- | --- | --- | --- | --- | --- | --- |
| mixed@1 | 14.9 → 14.8 | 0.58 → 0.57 | 9.39 → 5.2 | 8.6 → 5.9 | 44.89 → 44.95 | 36 → 36 | 15.84 → 12.06 |
| mixed@4 | 47.6 → 47.29 | 0.27 → 0.27 | 3.54 → 2.86 | 20.6 → 16.8 | 47.22 → 47.32 | 145 → 145 | 15.24 → 13.59 |
| mixed@8 | 89.98 → 89.8 | 0.18 → 0.2 | 1.34 → 1.91 | 30.1 → 28.1 | 47.8 → 47.88 | 289 → 289 | 18.27 → 13.02 |
| stream@1 | 48.68 → 60.59 | 6.7 → 3.9 | 7.02 → 6.13 | 87.07 → 48.5 | 48.84 → 48.96 | 38 → 38 | 31.65 → 19.28 |
| stream@4 | 139.59 → 222.87 | 2.7 → 2.11 | 4.33 → 3.83 | 101.49 → 83.8 | 47.47 → 47.4 | 153 → 153 | 20.95 → 24.26 |
| stream@8 | 181.55 → 178.26 | 1.44 → 1.43 | 2.82 → 2.7 | 102.67 → 102.76 | 46.88 → 46.87 | 306 → 306 | 43.59 → 44.64 |
| alt-redraw@1 | 29.6 → 30 | 21.92 → 21.5 | 23.33 → 21.68 | 83.6 → 84.29 | 46.39 → 46.31 | 957 → 957 | 54.69 → 30.63 |
| alt-redraw@4 | 125.18 → 125.08 | 5.19 → 5.14 | 7.09 → 7.03 | 95.37 → 94.91 | 47.05 → 47.07 | 840 → 840 | 23.24 → 19.08 |
| alt-redraw@8 | 243.49 → 243.05 | 2.24 → 2.26 | 3.92 → 3.95 | 93.98 → 93.2 | 45.1 → 45.18 | 898 → 898 | 19.84 → 15.37 |
| flood-sgr@1 | 34 → 34.08 | 12.79 → 13.06 | 14.74 → 13.49 | 104.59 → 104.53 | 48.82 → 48.97 | 4847 → 4757 | 54.2 → 54.81 |
| flood-sgr@4 | 86.38 → 86.39 | 3.74 → 3.69 | 3.89 → 3.85 | 107.67 → 107.88 | 49.68 → 49.68 | 5615 → 5653 | 138.89 → 125.48 |
| flood-sgr@8 | 102.14 → 100.28 | 1.6 → 1.67 | 2.92 → 2.23 | 104.74 → 104.17 | 47.69 → 47.66 | 6662 → 6549 | 241.49 → 233.15 |
| flood-ascii@1 | 44 → 24.1 | 8.16 → 8.22 | 8.6 → 8.64 | 105.45 → 109.78 | 48.86 → 49 | 4489 → 9991 | 51.33 → 42.26 |
| flood-ascii@4 | 85.68 → 85.89 | 2.6 → 2.61 | 2.82 → 2.82 | 109.97 → 110.36 | 49.43 → 49.63 | 5596 → 5619 | 141.05 → 127.68 |
| flood-ascii@8 | 92.45 → 92.91 | 1.48 → 1.47 | 1.78 → 1.58 | 105.44 → 105.22 | 47.92 → 47.87 | 6293 → 6284 | 249.88 → 236.49 |
| scroll@1 | 48.97 → 48.73 | 8.32 → 8.14 | 8.81 → 8.6 | 104.46 → 104.36 | 48.82 → 49 | 3162 → 3168 | 0 → 0 |
| scroll@4 | 149.93 → 150.05 | 2.59 → 2.6 | 2.8 → 2.81 | 104.77 → 104.74 | 49.59 → 49.66 | 2460 → 2437 | 0 → 0 |
| scroll@8 | 223.53 → 219.53 | 1.41 → 1.43 | 1.54 → 1.53 | 102.99 → 103.19 | 47.82 → 47.78 | 1752 → 1852 | 0 → 0 |
| links@1 | 43.38 → 25.27 | 8.29 → 8.42 | 8.86 → 8.68 | 105.6 → 108.98 | 49.29 → 49.24 | 4530 → 9632 | 51.57 → 61.97 |
| links@4 | 82.57 → 83.91 | 2.41 → 2.41 | 2.54 → 2.51 | 111.06 → 111.21 | 49.88 → 50.05 | 5435 → 5488 | 144.13 → 140.31 |
| links@8 | 92.39 → 92.79 | 1.56 → 1.55 | 1.69 → 1.65 | 105.49 → 105.88 | 48.2 → 48.14 | 6212 → 6265 | 214.36 → 192.07 |
| resize@1 | 41.99 → 38.67 | 6.77 → 6.68 | 13.66 → 13.45 | 104.39 → 105.13 | 60.51 → 60.4 | 4522 → 5634 | 0 → 0 |
| resize@4 | 97.45 → 97.83 | 1.56 → 1.53 | 3.85 → 3.84 | 104.86 → 104.88 | 80.7 → 81.82 | 5344 → 5409 | 0 → 0 |
| resize@8 | 128.07 → 127.94 | 0.8 → 0.79 | 1.74 → 1.7 | 104.87 → 104.92 | 81.07 → 79.93 | 6091 → 6085 | 0 → 0 |

What moved: `stream` (a few lines of scroll per paint) at one pane went from 87
to 49 % of a core, from a draw of 6.7 to 3.9 ms and from 49 to 61 paints a
second; at four panes from 101 to 84 % and from 140 to 223 paints a second; at
eight panes the pane is saturated either way. `mixed` at one pane: draw p95 9.4
to 5.2 ms, CPU 8.6 to 5.9 %. In `flood-ascii` and `links` at one pane the
paints a second fall by half (44 to 24) while the parsed bytes a second double
(4.5 to 10 MB/s): every other output request used to repaint a screen that the
paint before it had already drawn from the newest output (damage `Full` with
every row signature equal to what is on the surface), and those identical
repaints are no longer made. What did not move: a flood replaces the whole
screen between two paints, so there is nothing to move (three probe rows say so
before any row is hashed), and the draw time of `flood-sgr`, `flood-ascii`
and `links` is the same. `scroll` sweeps the viewport with the pane's own
`redraw()`, which does not ask `request_grid_repaint` and so repaints the pane;
a local build that asks it (not committed, the file is the panes' and not the
painter's) left the draw time as it was (p50 8.0 against 8.3 ms, the flood
phase dominates) and moved the parser from 2.5 and 1.8 to 4.1 and 4.2 MB/s at
four and eight panes. `alt-redraw` is the floor: every cell of every frame
changes, so no row survives. Skipping the glyph blend altogether in an
experimental build (never committed) took the frame from 24.1 to 10.6 ms and
skipping the background fills as well to 6.1 ms, so blending is 13.5 of the 24
ms; a cache of pre-composed cell tiles (glyph, colours and attributes) could
at best recover that, and a simulation of one bounded at 6000 tiles (about 3.7
MB) in the same build hit 7 % of the glyphs in `alt-redraw`, 17 % in
`flood-sgr` and about 100 % in plain text (`links`). It would help only the
cases that are already parse-bound, so it was not built.

The pixel check of every run is the in-window `repaint_mismatch_px`, 0 in all
66 `pi4-1080p` configurations below. The offscreen fixtures pass on both
backends: on the Pi's native Wayland (a headless `labwc` with the pixman
renderer, 1920x1080) the 15 row-buffer cases and all 24 row-repaint cases are
byte for byte identical, with the 14 moved bands copied in memory by `memmove`;
under a private Xvfb the same 24 cases are identical with the 14 bands moved by
the Cairo copy of the surface onto itself.

All 66 `pi4-1080p` budget rows (`alt-redraw`, `flood-ascii`, `flood-sgr`,
`idle`, `links`, `many-panes`, `mixed`, `resize`, `scroll`, `stream` and
`wide-text`, each at 1, 2, 4, 6, 8 and 16 panes) were regenerated by
`make_budgets.py` from medians of 3 runs of 10 s of the build above.

### Wake-ups

A wake-up is a thread coming off the CPU's run queue to run again: every
context switch of every thread of the app, voluntary (it blocked and was woken)
or involuntary (it was preempted). The summary reports them from
`/proc/self/task/<tid>/status` as `wakeups_per_s` (all threads),
`main_thread_wakeups_per_s` and `thread_wakeups_per_s` (per thread, name/tid);
`ctx_switches_per_s` is the main thread's alone, as before. A wake of the UI
thread is a pass of the whole event loop, so the UI thread's wake-ups are the
expensive ones. The driver's own timers bound FLTK's poll and do not call
`app::awake` (that bought a second, empty pass).

Scenarios for the states the app sits in: `typing` (ten probe keys a second
into a program at rest, with the echo latency), `trickle` (one line a second),
`blink` (a program at rest that asked for a blinking cursor), `unfocused` (the
same after another process's window, `--bench-decoy`, took the keyboard; it
needs a compositor or window manager that moves the focus, and a headless
labwc without input devices moves none), `minimized` and `minimized-stream`
(every pane in the dock, at rest or streaming) and `inspector` (a document
open in the reader).

What wakes the app (the inventory, by source):

| source | thread | when it runs | at rest | unfocused | minimized or hidden pane |
| --- | --- | --- | --- | --- | --- |
| event loop wait (`Fl::wait`) | UI | blocks until an event, a timeout or `app::awake`; no heartbeat | blocked | blocked | blocked |
| cursor blink | UI (timeout) | 500 ms phases, only for a program that asked for a blinking cursor, in the pane with the keyboard, while the window has the system's focus | none | stops (the toolkit clears the focus widget) | stops (the pane is not visible) |
| synchronized update (mode 2026) | UI (timeout) | one 150 ms deadline while a program holds an update open | none | same | same |
| repaint throttle | UI (timeout) | the first output within 16 ms of keyboard input can paint early subject to compositor and power limits. Otherwise one trailing repaint 16 ms (or 1.5 paint times, at most 100 ms) after held output | none | same | none (hidden panes are not painted) |
| Wayland frame callback | UI (event) | one per committed frame; held output repaints wait for it | none | same | none |
| resize retry, stop and exit output deadlines | UI (timeout) | one-shot, only during those operations | none | same | same |
| PTY reader | one per pane | blocks in `poll` on the PTY and a stop socket; one read per burst the program writes; at most one UI wake until the loop starts its next pass (`UI_SIGNALLED`). Bursts can share an already scheduled redraw within 8 ms. Quiet starts and queue pressure still wake the UI. On Wayland, output that follows other output within 50 ms while the UI waits for its frame callback is left for the pass that callback wakes (`FRAME_OUTPUT_HOLD`) | blocked | same | first output wakes the UI at once, then at most every 250 ms (`HIDDEN_OUTPUT_WAKE`) |
| PTY writer | one per pane | blocks on its channel; one write per input chunk, then wakes the UI | blocked | same | same (input is never delayed) |
| child observer | one per pane | blocks in `waitid`; wakes once when the program exits | blocked | same | same |
| project watcher | one (registered projects) | Linux: `poll` on inotify and an eventfd without a timeout; a change starts a 140 ms quiet period (700 ms at most) before one outcome; macOS kqueue, Windows `ReadDirectoryChangesW` the same way | blocked | same | same |
| Pango font configuration | one | futex wait | blocked | same | same |
| workers (catalog search, document loads, preference writes, project metadata, launch, cleanup) | one per job | started for a job, exit when done | none | same | same |
| harness probe | one (`cypress-harness-probe`) | blocks on its channel; one probe at most every 5 s, asked only on a UI pass that runs anyway, while a pane runs; a 150 ms UI timeout only while a resume command waits for its prompt | blocked | same | same |
| synthetic fixture delays | UI (timeout) | 650 ms or 2 s, once per request, trial fixtures only | none | same | same |
| key repeat (FLTK, Wayland) | UI (timeout) | 0.5 s then 50 ms, only while a key is held | none | none | none |
| tooltips (FLTK) | UI (timeout) | the toolkit's delay after the pointer enters a widget with a tip, once | none | none | none |

What was changed, each measured before and after on the Pi: a pane that is not on screen holds its reader's
UI wake-ups to one at once and then at most every 250 ms (the first output
after a quiet moment, a full queue and the pane coming back on screen are
never held, and a pane coming back takes the queue before its first frame);
on Wayland, output repaints wait for the window's frame callback (above), so
a streaming pane is no longer committed as a whole-window copy at every frame;
and a pane that loses the system's focus repaints its cursor as unfocused (a
stale focused cursor cell that `repaint_mismatch_px` caught as 153 pixels).
Tried and dropped because they measured nothing: timer callbacks that skip
the `app::awake` (a self-wake costs no context switch), waking the UI once per
output turn instead of once per read, and waking it after a write only when
input is held. Not changed: the release profile (`lto = "fat"` with
`codegen-units = 1` gave the same CPU and throughput on the Pi within noise
and a 16 % smaller binary, so the CI builds keep their faster profile; `panic
= "abort"` would turn a panic in a worker thread, which today ends that
thread, into the end of every session), and glibc's allocator
(`GLIBC_TUNABLES=glibc.malloc.trim_threshold=131072:glibc.malloc.arena_max=2`
left RSS after a flood, after the quiet and after clearing the history the
same within 0.1 MB in the `memory` scenario at 1 and 4 panes).

Measured on a Raspberry Pi 4 (aarch64, 1920x1080 virtual output of a headless
`labwc` with the pixman renderer, median of 3 runs of 10 s, governor
`ondemand`), the build before these changes (with the wake-up instrumentation)
and after:

| scenario@panes | wake-ups/s | UI wake-ups/s | CPU % | paints/s | draw p95 ms | echo latency p50 / p95 ms |
| --- | --- | --- | --- | --- | --- | --- |
| idle@1 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | 0 → 0 | - |
| idle@4 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0.1 | 0 → 0 | 0 → 0 | - |
| idle@8 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | 0 → 0 | - |
| typing@1 | 49.69 → 48.09 | 29.59 → 28.09 | 2.4 → 2.4 | 10 → 10 | 1.6 → 1.6 | 2.31 / 2.42 → 2.33 / 2.43 |
| typing@4 | 44.09 → 43.59 | 24.09 → 23.59 | 1.2 → 1.2 | 10 → 10 | 0.71 → 0.71 | 0.96 / 1.12 → 0.92 / 1.11 |
| typing@8 | 41.09 → 42.09 | 21.09 → 22.09 | 1.1 → 1.1 | 10 → 10 | 0.61 → 0.62 | 0.71 / 0.94 → 0.71 / 0.96 |
| trickle@1 | 3.1 → 3.1 | 2.1 → 2.1 | 0.4 → 0.4 | 1 → 1 | 4.31 → 4.33 | - |
| trickle@4 | 12.1 → 12.1 | 8.1 → 8.1 | 1.2 → 0.6 | 4 → 4 | 1.82 → 1.77 | - |
| trickle@8 | 24.19 → 24.19 | 16.19 → 16.18 | 1.4 → 0.9 | 8 → 8 | 1.46 → 1.37 | - |
| blink@1 | 4.1 → 4.1 | 4.1 → 4.1 | 0.3 → 0.4 | 2 → 2 | 1.67 → 1.66 | - |
| blink@4 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | 0 → 0 | - |
| blink@8 | 4.1 → 4.1 | 4.1 → 4.1 | 0.2 → 0.2 | 2 → 2 | 0.36 → 0.37 | - |
| unfocused@1 | 4.2 → 4.3 | 4.2 → 4.3 | 0.4 → 0.3 | 2 → 2 | 1.67 → 1.67 | - |
| unfocused@4 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | 0 → 0 | - |
| unfocused@8 | 4 → 4.1 | 4 → 4.1 | 0.2 → 0.3 | 2 → 2 | 0.37 → 0.39 | - |
| minimized@1 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | 0 → 0 | - |
| minimized@4 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | 0 → 0 | - |
| minimized@8 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | 0 → 0 | - |
| minimized-stream@1 | 125.08 → 70.58 | 62.59 → 4.1 | 1.2 → 0.7 | 0 → 0 | 0 → 0 | - |
| minimized-stream@4 | 500 → 282.22 | 250 → 16.1 | 4.7 → 3 | 0 → 0 | 0 → 0 | - |
| minimized-stream@8 | 957.79 → 563.59 | 453.6 → 30.49 | 9.6 → 5 | 0 → 0 | 0 → 0 | - |
| inspector@1 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | 0 → 0 | - |
| inspector@4 | 0.3 → 0.1 | 0.3 → 0.1 | 0.1 → 0 | 0 → 0 | 0 → 0 | - |
| stream@1 | 183.66 → 171.44 | 113.28 → 100.98 | 49.39 → 40.69 | 61.39 → 56.09 | 6.17 → 5.23 | 10.53 / 20.45 → 11.54 / 16.83 |
| stream@4 | 346.53 → 362.79 | 87.2 → 104.5 | 84.4 → 80.7 | 219.5 → 206.6 | 3.91 → 2.73 | 8.81 / 21.5 → 6.41 / 23.22 |
| stream@8 | 517.45 → 532.09 | 1.3 → 5.6 | 102.43 → 102.31 | 185.18 → 226.1 | 2.83 → 1.54 | 21.73 / 42.64 → 7.68 / 42.57 |
| mixed@1 | 62.19 → 64.59 | 35.39 → 35.79 | 6.1 → 5.4 | 14.8 → 14.6 | 5.96 → 5.54 | 1.07 / 15.53 → 1.06 / 13.55 |
| mixed@4 | 175.05 → 174.15 | 76.88 → 85.88 | 16.6 → 9.4 | 47.19 → 46.29 | 2.84 → 2.77 | 0.65 / 14.46 → 1.33 / 15.87 |
| alt-redraw@1 | 270.86 → 248.51 | 65.09 → 69.66 | 84.89 → 84 | 29.99 → 33.7 | 21.82 → 21.79 | 30.22 / 30.8 → 25.67 / 31.31 |
| alt-redraw@4 | 282.64 → 336.79 | 49.57 → 90.78 | 95.2 → 80.68 | 123.87 → 121.97 | 7.03 → 5.24 | 9.4 / 24.02 → 7.05 / 15.84 |
| scroll@1 | 2252.9 → 1985.86 | 6.99 → 6.69 | 107.21 → 106.19 | 34.84 → 40.48 | 8.84 → 9.02 | - |
| scroll@4 | 1260.02 → 1328.84 | 7.99 → 6.4 | 107.78 → 107.45 | 111.68 → 112.12 | 2.81 → 2.87 | - |
| resize@1 | 1752.45 → 1686.72 | 8.09 → 6.79 | 105.13 → 105.21 | 39.17 → 38.37 | 13.42 → 13.79 | - |
| resize@4 | 1359.31 → 1726.2 | 14 → 12.9 | 104.87 → 105.89 | 93.27 → 101.69 | 3.83 → 3.83 | - |
| flood-ascii@1 | 3016.33 → 2912.69 | 6.69 → 7.49 | 109.62 → 107.83 | 23.65 → 34.15 | 8.82 → 9.17 | 40.09 / 61.45 → 27.7 / 50.77 |
| flood-ascii@4 | 1665.95 → 2068.66 | 8.79 → 6.19 | 110.02 → 108.62 | 85.67 → 97.43 | 2.84 → 2.85 | 112.88 / 137.57 → 91.25 / 133.6 |

What did not move, and why: a flood (`scroll`, `resize`, `flood-ascii`) fills
a core by design, and its wake-ups are the reader thread's, one per read of at
most 8 KiB, which the UI's draining unblocks; a pane's blink costs two
wake-ups a phase (the timer's pass and the frame callback of its paint);
typing costs about three UI passes a key (the key, the writer's wake-up after
writing it and the echo) and the writer's wake-up is what drains input the UI
could not queue; a streaming pane's reader wakes once per burst the program
writes. Echo latency p95 of `stream@4` and `mixed@4` moved by 1 to 2 ms
either way between builds with the same code, so single runs of those rows
are noise at that size; `typing` held within 0.05 ms. UI wake-ups rise where
several panes or a full-screen program paint (`alt-redraw@4`), because each
frame callback is now a loop pass that paints; CPU falls there (95 to 81 %).
Paints per second of one streaming pane fall (61 to 56) while the frames the
compositor receives rise (476 to 537 commits in 8 s), because the paints that
landed between two frames were never shown on their own.

The `pi4-1080p` rows of every scenario above were regenerated by
`make_budgets.py` from these medians, with the wake-up goals and the fluidity
rows listed in its header.

Re-measured at commit `719e8a0` (the repaint and header commit `81bb936` plus
the Start console fix), on a Raspberry Pi 4 (aarch64) at 1920x1080 on a headless compositor: the
`pi4-1080p` matrix of 40 configurations (the 12 scenarios below at 1, 4 and 8
panes, `stream` and `mixed` also at 6 and 16), 3 runs of 10 s each, medians,
governor `ondemand`. `unfocused`, `minimized`, `inspector` and `flood-ascii`
were not run again; their rows above are the 2bb0ebe record. Each cell reads
previous record → `719e8a0`; the pane paint column (the time of one pane's
paint, which the build of the table above did not report) is new.

| scenario@panes | wake-ups/s | UI wake-ups/s | CPU % | paints/s | draw p95 ms | pane paint p95 ms | echo latency p50 / p95 ms |
| --- | --- | --- | --- | --- | --- | --- | --- |
| idle@1 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0.1 | 0 → 0 | 0 → 0 | 0 | - |
| idle@4 | 0.1 → 0.1 | 0.1 → 0.1 | 0.1 → 0 | 0 → 0 | 0 → 0 | 0 | - |
| idle@8 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | 0 → 0 | 0 | - |
| typing@1 | 48.09 → 45.49 | 28.09 → 25.5 | 2.4 → 2.4 | 10 → 10 | 1.6 → 1.64 | 1.67 | 2.33 / 2.43 → 2.29 / 2.43 |
| typing@4 | 43.59 → 42.09 | 23.59 → 22.09 | 1.2 → 1.2 | 10 → 10 | 0.71 → 0.71 | 0.72 | 0.92 / 1.11 → 0.96 / 1.21 |
| typing@8 | 42.09 → 41.69 | 22.09 → 21.69 | 1.1 → 1.1 | 10 → 10 | 0.62 → 0.61 | 0.62 | 0.71 / 0.96 → 0.72 / 0.99 |
| trickle@1 | 3.1 → 3.1 | 2.1 → 2.1 | 0.4 → 0.4 | 1 → 1 | 4.33 → 4.46 | 4.49 | - |
| trickle@4 | 12.1 → 12.4 | 8.1 → 8.4 | 0.6 → 0.5 | 4 → 4 | 1.77 → 1.89 | 1.92 | - |
| trickle@8 | 24.19 → 24.09 | 16.18 → 16.09 | 0.9 → 0.9 | 8 → 8 | 1.37 → 1.46 | 1.49 | - |
| blink@1 | 4.1 → 4.3 | 4.1 → 4.3 | 0.4 → 0.3 | 2 → 2 | 1.66 → 1.67 | 1.7 | - |
| blink@4 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0.1 | 0 → 0 | 0 → 0 | 0 | - |
| blink@8 | 4.1 → 4.2 | 4.1 → 4.2 | 0.2 → 0.2 | 2 → 2 | 0.37 → 0.39 | 0.41 | - |
| minimized-stream@1 | 70.58 → 70.68 | 4.1 → 4.1 | 0.7 → 0.7 | 0 → 0 | 0 → 0 | 0 | - |
| minimized-stream@4 | 282.22 → 282.02 | 16.1 → 16.1 | 3 → 2.8 | 0 → 0 | 0 → 0 | 0 | - |
| minimized-stream@8 | 563.59 → 565.87 | 30.49 → 31.79 | 5 → 5.8 | 0 → 0 | 0 → 0 | 0 | - |
| stream@1 | 171.44 → 171 | 100.98 → 100.4 | 40.69 → 41.59 | 56.09 → 56.08 | 5.23 → 5.49 | 5.52 | 11.54 / 16.83 → 12.81 / 20.01 |
| stream@4 | 362.79 → 362.29 | 104.5 → 101.3 | 80.7 → 79.41 | 206.6 → 208.99 | 2.73 → 2.68 | 4.56 | 6.41 / 23.22 → 6.91 / 20.94 |
| stream@8 | 532.09 → 513.56 | 5.6 → 5.4 | 102.31 → 102.29 | 226.1 → 235.24 | 1.54 → 1.5 | 3.42 | 7.68 / 42.57 → 7.52 / 41.15 |
| mixed@1 | 64.59 → 61.79 | 35.79 → 35.29 | 5.4 → 5 | 14.6 → 14.5 | 5.54 → 5.16 | 8.69 | 1.06 / 13.55 → 1.03 / 14.43 |
| mixed@4 | 174.15 → 171.25 | 85.88 → 83.78 | 9.4 → 9.6 | 46.29 → 46.49 | 2.77 → 3.11 | 4.08 | 1.33 / 15.87 → 2.23 / 16.55 |
| alt-redraw@1 | 248.51 → 246.78 | 69.66 → 67.49 | 84 → 83.68 | 33.7 → 34.72 | 21.79 → 21.63 | 21.65 | 25.67 / 31.31 → 24.5 / 33.74 |
| alt-redraw@4 | 336.79 → 336.78 | 90.78 → 106.39 | 80.68 → 80 | 121.97 → 122 | 5.24 → 5.14 | 5.15 | 7.05 / 15.84 → 10.73 / 22.51 |
| scroll@1 | 1985.86 → 2267.97 | 6.69 → 8.1 | 106.19 → 107.09 | 40.48 → 43.34 | 9.02 → 8.82 | 14.14 | - |
| scroll@4 | 1328.84 → 1415.14 | 6.4 → 6.69 | 107.45 → 108.07 | 112.12 → 116.37 | 2.87 → 2.82 | 5.04 | - |
| resize@1 | 1686.72 → 1783.18 | 6.79 → 5.8 | 105.21 → 105.49 | 38.37 → 39.48 | 13.79 → 13.77 | 17.74 | - |
| resize@4 | 1726.2 → 1782.71 | 12.9 → 13.59 | 105.89 → 106.1 | 101.69 → 104.38 | 3.83 → 3.74 | 5.66 | - |

Result: no budget was violated in the 120 runs, and `repaint_mismatch_px`
was 0 in every one of them (a row repaint never left a pixel unlike a full
repaint). The three offscreen fixture families (15 fast-paint, 24
partial-repaint, 45 header cases) came out identical byte for byte, on Wayland
and on X11. Nothing moved by more than 10 % in a direction that matters, and
what did is run-to-run variation: `scroll@1` wake-ups (1986 → 2268) and UI
wake-ups (6.69 → 8.1) are a saturated flood whose three runs read 2287, 2027
and 2268 wake-ups; `alt-redraw@4` UI wake-ups (90.78 → 106.39) and echo p95
(15.84 → 22.51) are single slow runs (UI wake-ups 95.3, 114.57, 106.39; echo
p95 25.43, 15.87, 22.51); `stream@1` echo p95 (16.83 → 20.01) sits where the
8dc670d build also reads (15.92, 19.75, 21.84 ms over its three runs); and
`mixed@4` draw p95 (2.77 → 3.11, +12 %), the one row the first look flagged,
is the same on both builds in the A/B below (2.9 against 2.88 ms, ranges
2.52 to 3.16 and 2.53 to 3.13). A shift of 0.8 CPU points on a 5 % row
(`minimized-stream@8`, 5 → 5.8 %, runs 5.8, 5.2, 6.1) is below what three runs
can tell apart.

A throughput trade at one pane, measured and not noise: the parsed bytes of
`links@1` are 6.6 to 7.1 MB/s over its three runs (the previous record
reads 9.6 MB/s) while its paints rise (25.27 → 36.89 a second, runs 35.6, 36.89,
37.29), and `flood-sgr@1` parses 4.3 to 4.4 MB/s (previous 4.76) at 36.4 to
37.0 paints a second; the paints rise while the parsing falls on one
saturated core. Every run still meets its
budget, so the `bytes_per_s_min` floors of those rows were kept as they are.

Baseline against head, run in the same session, same window and compositor,
for `typing`, `stream`, `mixed` and `alt-redraw` at 1 and 4 panes (3 runs of
10 s each; min / median / max; the 8dc670d build is the one before the
repaint and header commit). Of the seven figures compared on each of the eight rows (CPU, UI wake-ups,
wake-ups, draw p95, paints, echo p95, RSS), these moved more than 10 % in the
median:

| row and metric | 8dc670d min / median / max | 719e8a0 min / median / max | verdict |
| --- | --- | --- | --- |
| stream@1 echo p95 ms | 15.92 / 19.75 / 21.84 | 15.86 / 21.96 / 22.62 | noise: the ranges overlap almost entirely |
| mixed@1 CPU % | 5.5 / 5.6 / 6.7 | 5 / 5 / 5.4 | small real gain: 0.6 points, the ranges separate, and the base has one high run |
| mixed@1 echo p95 ms | 15.28 / 15.65 / 16.01 | 11.25 / 13.04 / 14.7 | real: the ranges separate, 2.6 ms lower |
| alt-redraw@1 echo p95 ms | 31.5 / 37.51 / 38.64 | 30.14 / 32.38 / 49.74 | noise: the head has one 49.74 ms run |

Everything else in those rows agrees within 9 %. A few of those separate by
amounts of that size (`mixed@4` UI wake-ups +5 %, `alt-redraw@4` UI wake-ups
+6 %, `alt-redraw@1` paints +3 %), and typing CPU at one pane reads 2.3 against
2.5 % (head runs 2.3, 2.5, 2.9); none of them is a change of more than a few
percent, and none is claimed.

The same board under X11 (a virtual X server at 1920x1080x24 with openbox,
`FLTK_BACKEND=x11`, the recipe above; median of 3 runs of 10 s, the same two
builds). FLTK's X11 driver has no MIT-SHM path of its own: the window is drawn
through cairo-xlib, so pixels go through the X socket (cairo-xlib uses shared
memory for large uploads where the server offers it), which is why a streaming
pane paints far fewer frames than on Wayland at four panes. With a window
manager the focus moves for real: `unfocused` stops the blink (0.1 wake-ups a
second) and the cursor is repainted as unfocused (`repaint_mismatch_px` 153
before, 0 after, at 1, 4 and 8 panes). The frame-callback wait is Wayland's
alone, so X11 differs only by the hidden-pane hold; the other differences are
run-to-run variation of saturated scenarios. The minor page faults that a run
of rows per upload ended stay low while typing and in `alt-redraw` (0 to 8 a
second); `scroll@1` and `stream@4` still show bursts of thousands a second in
both builds, the full-pane uploads of a scroll. The offscreen fixtures are
identical byte for byte under this X server too (15 and 24 cases, the 14
moved bands copied by Cairo). Driven through the window manager (iconify and
restore, a resize to 1200x700 and back, typing before and after), the window
showed its current state each time. Started with only `DISPLAY` set, the
default backend takes X11, provided no Wayland socket is reachable through
`XDG_RUNTIME_DIR` (libwayland falls back to `wayland-0` there when
`WAYLAND_DISPLAY` is unset).

| scenario@panes | X11 wake-ups/s | X11 CPU % | X11 draw p95 ms | X11 echo p95 ms | Wayland wake-ups/s, CPU %, draw p95 ms (after) |
| --- | --- | --- | --- | --- | --- |
| idle@1 | 0.1 → 0.1 | 0.1 → 0 | 0 → 0 | - | 0.1, 0, 0 |
| idle@4 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | - | 0.1, 0.1, 0 |
| idle@8 | 0.1 → 0.1 | 0.1 → 0 | 0 → 0 | - | 0.1, 0, 0 |
| typing@1 | 55.99 → 56.09 | 3.1 → 3.1 | 1.49 → 1.49 | 2.16 → 2.13 | 48.09, 2.4, 1.6 |
| typing@4 | 54.29 → 56.49 | 2.3 → 2.4 | 1.12 → 1.17 | 1.42 → 1.48 | 43.59, 1.2, 0.71 |
| typing@8 | 49.18 → 51.48 | 2.6 → 2.5 | 1.04 → 1.03 | 1.33 → 1.31 | 42.09, 1.1, 0.62 |
| blink@1 | 6.1 → 6.2 | 0.5 → 0.7 | 1.66 → 1.66 | - | 4.1, 0.4, 1.66 |
| blink@4 | 6.2 → 6.2 | 0.5 → 0.5 | 0.63 → 0.64 | - | 0.1, 0, 0 |
| blink@8 | 6.1 → 6.1 | 0.5 → 0.6 | 0.45 → 0.46 | - | 4.1, 0.2, 0.37 |
| unfocused@1 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | - | 4.3, 0.3, 1.67 |
| unfocused@4 | 0.1 → 0.1 | 0.1 → 0.1 | 0 → 0 | - | 0.1, 0, 0 |
| unfocused@8 | 0.1 → 0.1 | 0 → 0 | 0 → 0 | - | 4.1, 0.3, 0.39 |
| minimized-stream@1 | 125.19 → 70.69 | 1.1 → 0.7 | 0 → 0 | - | 70.58, 0.7, 0 |
| minimized-stream@4 | 500.1 → 279.73 | 4.6 → 2.9 | 0 → 0 | - | 282.22, 3, 0 |
| minimized-stream@8 | 1000.3 → 565.49 | 9.5 → 6.3 | 0 → 0 | - | 563.59, 5, 0 |
| stream@1 | 305.14 → 302.75 | 25.99 → 27 | 2.69 → 2.12 | 18.14 → 18.12 | 171.44, 40.69, 5.23 |
| stream@4 | 589.16 → 454.32 | 79.33 → 90.5 | 8.07 → 7.86 | 51.55 → 48.55 | 362.79, 80.7, 2.73 |
| stream@8 | 596.85 → 580.3 | 104.54 → 104.36 | 3.69 → 3.3 | 81.47 → 75.51 | 532.09, 102.31, 1.54 |
| mixed@1 | 66.09 → 66.29 | 6.5 → 6.3 | 17.29 → 17.08 | 17.02 → 15.19 | 64.59, 5.4, 5.54 |
| mixed@4 | 192.39 → 191.75 | 13.1 → 13.8 | 4.42 → 4.52 | 14.44 → 10.82 | 174.15, 9.4, 2.77 |
| alt-redraw@1 | 381.26 → 345.8 | 78.98 → 80.2 | 22.57 → 22.9 | 45.81 → 36.24 | 248.51, 84, 21.79 |
| alt-redraw@4 | 276.61 → 243.17 | 102.15 → 102.09 | 6.99 → 6.87 | 40.39 → 27.67 | 336.79, 80.68, 5.24 |
| scroll@1 | 1788.06 → 1485.6 | 104.14 → 104.95 | 29.75 → 32.75 | - | 1985.86, 106.19, 9.02 |
| scroll@4 | 1144.63 → 1017.72 | 106.87 → 107.84 | 7.9 → 6.13 | - | 1328.84, 107.45, 2.87 |
| flood-sgr@1 | 3213.32 → 2957.32 | 106.89 → 107.14 | 33.78 → 33.75 | 54.7 → 54.48 | - |
| flood-sgr@4 | 1932.25 → 3743.9 | 106.95 → 106.61 | 6.87 → 6.68 | 224.74 → 198.07 | - |

The `pi4-1080p-x11` budget rows come from these medians the same way.

Re-measured at commit `719e8a0` under X11 on the same board (a virtual X
server at 1920x1080x24 with openbox, 3 runs of 10 s, the same 40
configurations as the Wayland pass above; `unfocused` and `flood-ascii` were
not run, so the table has the rows the previous record also has). Cells read
previous record → `719e8a0`; the UI wake-up and pane paint columns are new, so
they show the new value only.

| scenario@panes | wake-ups/s | UI wake-ups/s | CPU % | draw p95 ms | pane paint p95 ms | echo p95 ms |
| --- | --- | --- | --- | --- | --- | --- |
| idle@1 | 0.1 → 0.1 | 0.1 | 0 → 0 | 0 → 0 | 0 | - |
| idle@4 | 0.1 → 0.1 | 0.1 | 0 → 0 | 0 → 0 | 0 | - |
| idle@8 | 0.1 → 0.1 | 0.1 | 0 → 0 | 0 → 0 | 0 | - |
| typing@1 | 56.09 → 58.09 | 38.09 | 3.1 → 3.1 | 1.49 → 1.46 | 1.48 | 2.13 → 2.16 |
| typing@4 | 56.49 → 53.49 | 33.49 | 2.4 → 2.3 | 1.17 → 1.14 | 1.15 | 1.48 → 1.43 |
| typing@8 | 51.48 → 51.18 | 31.19 | 2.5 → 2.6 | 1.03 → 1.05 | 1.06 | 1.31 → 1.32 |
| blink@1 | 6.2 → 6.3 | 6.3 | 0.7 → 0.5 | 1.66 → 1.65 | 1.68 | - |
| blink@4 | 6.2 → 6.4 | 6.4 | 0.5 → 0.5 | 0.64 → 0.62 | 0.64 | - |
| blink@8 | 6.1 → 6.2 | 6.2 | 0.6 → 0.6 | 0.46 → 0.45 | 0.48 | - |
| minimized-stream@1 | 70.69 → 70.69 | 4.1 | 0.7 → 0.6 | 0 → 0 | 0 | - |
| minimized-stream@4 | 279.73 → 282.12 | 16 | 2.9 → 2.8 | 0 → 0 | 0 | - |
| minimized-stream@8 | 565.49 → 575.09 | 30.89 | 6.3 → 5.9 | 0 → 0 | 0 | - |
| stream@1 | 302.75 → 306.96 | 236.06 | 27 → 25.5 | 2.12 → 2.62 | 2.63 | 18.12 → 18.08 |
| stream@4 | 454.32 → 276.81 | 3.8 | 90.5 → 102.24 | 7.86 → 5.66 | 7.48 | 48.55 → 33.19 |
| stream@8 | 580.3 → 577.76 | 7 | 104.36 → 104.25 | 3.3 → 2.91 | 6.98 | 75.51 → 60.16 |
| mixed@1 | 66.29 → 61.69 | 37.19 | 6.3 → 5.2 | 17.08 → 7.16 | 8.34 | 15.19 → 16.14 |
| mixed@4 | 191.75 → 179.96 | 92.28 | 13.8 → 12.9 | 4.52 → 2.92 | 5.45 | 10.82 → 9.85 |
| alt-redraw@1 | 345.8 → 353.39 | 156.25 | 80.2 → 79.18 | 22.9 → 22.05 | 22.11 | 36.24 → 35.04 |
| alt-redraw@4 | 243.17 → 379.34 | 6.8 | 102.09 → 102.48 | 6.87 → 7.02 | 7.07 | 27.67 → 41.35 |
| scroll@1 | 1485.6 → 1586.42 | 7.9 | 104.95 → 109.37 | 32.75 → 10.9 | 14.7 | - |
| scroll@4 | 1017.72 → 1243.64 | 6.7 | 107.84 → 109.06 | 6.13 → 3.71 | 7.18 | - |
| flood-sgr@1 | 2957.32 → 2271.18 | 8.89 | 107.14 → 109.86 | 33.75 → 14.95 | 16.89 | 54.48 → 49.41 |
| flood-sgr@4 | 3743.9 → 1646.93 | 6.8 | 106.61 → 108.94 | 6.68 → 4.05 | 8.35 | 198.07 → 180.35 |

Result: `repaint_mismatch_px` was 0 in all 120 runs. Ten runs exceeded a
budget, and none of them is a new regression: nine are all the `blink` runs at
1, 4 and 8 panes, reading 6.1 to 6.5 wake-ups a second against the goal of 6
(the previous record of this table already read 6.1 to 6.2 at the same rows,
so the goal was marginally over under X11 before this build; the budget row
was kept as it is, not loosened), and one is a single `typing@8` run at 2.61 ms echo p95
against 2.6 (the median of its three runs is 1.32 ms, the previous record
1.31). The first X11 file ended with exit status 1 for that reason; the other 110
runs, the 12 runs of `stream` and `mixed` at 6 and 16 panes included, met
every budget.

What moved, over 10 % and beyond the spread of the three runs: `mixed@1` draw
p95 17.08 → 7.16 ms (runs 6.89, 7.2, 7.16; the baseline build reads 15.13,
15.4, 17.69 in the A/B), `mixed@4` draw p95 4.52 → 2.92 (runs 2.92, 3.12,
2.35 against 2.6, 3.33, 3.72 for the baseline; the ranges overlap, so the gain
is likely and not proven), `mixed@1` CPU 6.3 → 5.2 %, `scroll@1` draw p95
32.75 → 10.9 ms (10.86 to 10.98 over the runs), `scroll@4` 6.13 → 3.71,
`flood-sgr@1` 33.75 → 14.95 (14.88 to 15.0) and `flood-sgr@4` 6.68 → 4.05
(4.01 to 4.06). These
three flood rows were not in the baseline A/B, so their comparison is with the
previous record only. `flood-sgr@1` parses fewer bytes (5.5 to 5.7 MB/s; the
budget floor derived from the previous record is 4.1 MB/s, so it still
passes), the same trade as on Wayland.

Two rows are worse, and are said so: `stream@4` is saturated now (CPU 90.5 →
102.2 %, runs 102.53, 101.87, 102.24) while painting more (paints/s 80.57 →
122.7 in the A/B, and 121.2 to 122.2 in the matrix) at a lower draw p95
(7.86 → 5.66 ms) and echo p95 (48.55 → 33.19 ms); the UI thread stays
busy and almost never sleeps, so its wake-ups fall to 1.1 to 6.6 a second
(the baseline reads 240 to 276), and total wake-ups fall 454 → 277. In the A/B
the ranges separate on every one of those: base 83.3 to 85.4 % CPU against
head 102.0 to 102.6 %, base 79.7 to 80.8 paints a second against head 114.2 to
123.8. More work per second done at a higher CPU price is the trade; the
budget row for `stream@4` stays unchanged. And `stream@1` draw p95 2.12 →
2.62 ms (runs 2.0, 2.73, 2.62; A/B: base 1.99 / 2.0 / 2.09, head 2.0 / 2.35 /
2.65): the head's best run equals the base's worst, so this is a possible
small regression of about 0.3 ms on a 2 ms row that three runs cannot settle;
its budget (4.2 ms) is not touched. `alt-redraw@4` wake-ups 243 → 379 and
echo p95 27.67 → 41.35 ms are noise: the baseline's own three runs read 195,
285 and 379 wake-ups (head 301, 331, 356) and 32 to 47 ms of echo p95 (head
33 to 41).

Budgets: `make_budgets.py` was run on these medians, and only for the rows that
improved by more than 10 % in a performance figure without any budget getting
looser: the `pi4-1080p-x11` rows `scroll@1`, `scroll@4` and `flood-sgr@4`
(draw p95 ceilings 50.1 → 17.4, 10.2 → 6.6 and 11.0 → 7.1 ms, with their
throughput and paint floors raised). No `pi4-1080p` row qualified: its
changes are RSS and latency ceilings a tenth or a few percent either way, and
every row that would have loosened a ceiling or floor from this pass kept its
budget as it was. The X11 rows of the 6 and 16 pane counts, `links`,
`resize@*`, `trickle`, `mixed@6/8/16` and `scroll@8` that the budget file does
not hold were not added in this pass.

### CPU bar

The owner's requirement for the Raspberry Pi class: no realistic scenario may
take 50 % of one core or more, short of an extreme circumstance (a flood that
any terminal answers with a full core: `flood-sgr`, `scroll`, `links`,
`resize`), and light output must stay as fluid as it is.

What changed to approach it, each measured on a Raspberry Pi 4 (aarch64) at
1920x1080 on a headless compositor, and identical pixels throughout (the 15
fast-paint, 24 partial-repaint and 45 header fixture cases on Wayland and on
X11, `repaint_mismatch_px` 0 in every run): the greyscale glyph blend in one
64-bit word (the frame of `alt-redraw@1` from about 21 to about 12.5 ms of
painting), the content-only row repaint instead of a whole-pane repaint (the
header was redrawn and its text laid out with Pango on most paints of
`stream@4` under X11 and on a sixth of them under Wayland), and the event-0
early return (under X11 a Pango layout of the harness label per pane per
flush). Power saving mode (`redraw_gate.rs`) is built and off by default; the
owner named it. See the trade below.

Interleaved A/B, the gui_beta build before these changes (base) against the
build after (head), same session, window and compositor; min / median / max
(three runs of 10 s; `mixed@16`, and the head of `stream@4`, `stream@8` and
`alt-redraw@*`, are two runs of 5 s of the final build, whose only difference
from the 10 s head is that it no longer flushes the window ahead of the wait
when no paint share is set):

| row | backend | CPU % base → head | paints/s base → head | pane paint p95 ms base → head | echo p95 ms base → head | under 50 %? |
| --- | --- | --- | --- | --- | --- | --- |
| typing@1 | Wayland | 2.3 / 2.3 / 2.4 → 2.3 / 2.4 / 3 | 10 → 10 | 1.65 → 1.68 | 2.43 / 2.45 / 2.48 → 2.48 / 2.48 / 3.56 | yes |
| typing@1 | X11 | 3 / 3.2 / 3.6 → 2.6 / 2.6 / 2.7 | 10 → 10 | 1.5 → 1.52 | 2.18 / 2.19 / 3.72 → 2.16 / 2.16 / 2.17 | yes |
| stream@1 | Wayland | 40.09 / 40.09 / 40.29 → 39.09 / 40.49 / 40.49 | 56.1 → 56.0 | 5.24 → 5.21 | 19.77 → 17.7 | yes (target 35 % not met) |
| stream@1 | X11 | 26.8 / 27.59 / 27.9 → 24 / 24.2 / 24.5 | 61.8 → 61.9 | 2.23 → 2.33 | 16.15 → 17.87 | yes |
| stream@4 | Wayland | 79.39 / 80.07 / 80.11 → 70.6 / 71.11 | 206.5 → 212 | 4.57 → 2.78 | 20.78 → 21.9 | no |
| stream@4 | X11 | 102.65 / 102.83 / 103.26 → 84.4 / 85.8 | 101.3 → 119 | 9.13 → 7.4 | 46.29 → 40.9 / 50.4 | no |
| stream@8 | Wayland | 102.13 / 102.19 / 102.25 → 88.57 / 90.8 | 232.8 → 411 | 3.45 → 1.52 | 39.97 → 21.31 / 31.56 | no |
| stream@8 | X11 | 104.38 / 104.74 / 104.94 → 74.61 / 78.33 | 112.3 → 140 | 8.14 → 5.4 | 62.58 → 51.58 / 64.62 | no |
| mixed@16 | Wayland | 25.19 / 26.4 → 15.8 / 19.4 | 172 → 170 | 3.3 → 0.9 | 16.8 → 16.42 / 18.27 | yes |
| mixed@16 | X11 | 87.39 / 88.2 → 54.5 / 54.79 | 136 → 154 | 6.9 → 2.4 | 88.23 / 180.28 → 26.42 / 27.46 | no |
| alt-redraw@1 | Wayland | 84.24 / 84.32 / 84.39 → 75.45 / 75.53 | 32.3 → 44.5 | 22.63 → 18.3 | 35.87 → 40.88 / 51.46 (10 s runs: 28.46) | no |
| alt-redraw@1 | X11 | 82.03 / 83.09 / 84.18 → 70.35 / 73.2 | 33.2 → 45 | 24.19 → 17.6 | 35.86 → 22.31 / 32.64 | no |
| alt-redraw@4 | Wayland | 80.78 / 80.8 / 81.3 → 70.19 / 70.76 | 121.8 → 122 | 5.26 → 4.5 | 22.65 → 21.5 / 21.92 | no |
| alt-redraw@4 | X11 | 102.17 / 102.23 / 102.57 → 102.16 / 102.44 | 104.6 → 94 / 101 | 8.21 → 11 | 38.31 → 48.86 / 53.65 | no, and worse |

Read with care: the 5 s pairs are two runs, so a difference inside the
spread of the base's three runs is noise. Two figures are worse and are not
noise. `alt-redraw@4` under X11, saturated before and after, now paints a
little less often at a higher pane paint p95 and echo p95, and the X11 rows
that stay near a full core (`alt-redraw@4`, `stream@4`) hold more memory at
peak (28 → 40 MB and 36 → 54 MB; a 10 s run of `alt-redraw@4` reached 88 MB,
over its 43.3 MB budget, its RSS rising for as long as the UI thread was
saturated and falling at the end), which points at cairo-xlib's shared-memory
uploads piling up behind a virtual X server that gets less of the board's CPU
while the client paints faster; it was not established further. And
`stream@1` X11 echo p95 is about 1.7 ms higher (budget 39 ms). In the 10 s
Wayland matrix of the head, the UI wake-up ceilings of `alt-redraw@1`,
`alt-redraw@4` and one run of `stream@4` were exceeded (for example 67 → 94
a second at `alt-redraw@1`): the UI thread no longer runs back to back, so it
sleeps and wakes between frames, and a full-screen program is painted more
often now that its paint is cheaper. Those budget rows were not loosened.

Rows not re-measured with the final build: `idle`, `trickle`, `blink`,
`minimized-stream`, `links`, `resize`, `scroll`, `flood-sgr` (no code path of
theirs changed beyond the cheaper glyph blend; the 10 s Wayland matrix of the
previous head build read them at or below their earlier CPU, with more paints
in the floods), and `typing@4/8`, `mixed@1/4/6/8`, `stream@6/16`,
`alt-redraw@8` beyond that matrix (Wayland: `stream@6` 101 → 81 %,
`stream@16` 104 → 79 %, `alt-redraw@8` 74 → 66 %, `mixed@8` 14.9 → 11.8 %).

Which rows meet the bar: typing, trickle, blink, idle, minimized, `mixed` up to
16 panes on Wayland and up to 8 under X11, and `stream@1` on both backends.
Which do not, and why: `alt-redraw` (every cell of every frame changes, 30
frames a second; a frame costs about 15 ms of painting and commit on
Wayland, so 30 frames are about 45 % before parsing), `stream` at 4 panes or
more, `mixed@16` under X11, and the floods by design. They can be brought
under half a core only by painting fewer frames. Power saving mode does
that and degrades smoothly (one share for the whole window, every pane due
painted in one flush, a quiet pane's echo never held). Measured on Wayland
with the 8 s runs of the build before the content-row change, CPU % and
paints/s at shares 1 / 0.5 / 0.4 / 0.3: `stream@4` 69 / 61 / 49 / 39 % at
213 / 154 / 106 / 69 paints; `stream@8` 88 / 70 / 56 / 45 % at 414 / 284 /
228 / 136; `alt-redraw@1` 75 / 58 / 48 / 40 % at 45 / 24 / 18 / 15 paints
(echo p95 27 / 51 / 56 / 64 ms); `alt-redraw@4` 70 / 61 / 50 / 46 % at 122 /
98 / 76 / 50. Under X11 the flush time the hold measures does not follow the
cost (the X server does part of the work), and the same shares gave uneven
results (`stream@8` 80 / 86 / 74 / 82 %). Every share that brings these rows
under 50 % on Wayland also takes them below the `paints_per_s_min` fluidity
floors of their budget rows (for example `alt-redraw@1` 18 paints against a
floor of 30.3 at share 0.4, `stream@4` 106 against 185.9). The owner decided
that the trade is theirs to make per machine: it is a switch, **Power saving
mode** in Settings under Behaviour, off by default and saved in `workspace.json`
as `appearance.power_saving`. It applies at once, without a restart. Its share is
0.4, the one measured to meet the bar on this class of board;
`CYPRESS_WORKSPACE_POWER_SAVING=1` forces it on (the switch then shows On), and
`CYPRESS_WORKSPACE_POWER_SAVING_SHARE` overrides the share for measuring. With the
mode off the window is not flushed ahead of the wait and no timer is armed, so it
costs nothing.

Budgets: the `pi4-1080p` rows `stream@4/6/8/16`, `mixed@1/4/6/8/16`,
`alt-redraw@1/4/8`, `flood-sgr@1/4/8` and `links@1/4/8` were regenerated by
`make_budgets.py` from the 10 s Wayland medians and merged field by field,
keeping the old value wherever the new one would be looser (CPU ceilings,
paint floors and latency ceilings tightened; the wake-up ceilings that the
head exceeds stay as they were). No `pi4-1080p-x11` row was changed.

### Fewer wake-ups

After the paint changes above, the UI thread sleeps between frames, so each
read of a PTY reader woke it on its own. Traced on the development host (every
wait of the UI thread, by what ended it), the sources were: on Wayland, one wake
per read of every streaming pane plus one per frame callback, so two passes per
frame where one would do (at `stream@8` about 470 reader wakes a second on top
of 60 callbacks); on both backends, one loop pass per `app::awake`, so a reader
that read several chunks while the UI was busy queued that many passes (750 to
870 extra passes a second in `alt-redraw@4` and `mixed@16`; these cost CPU, not
context switches); under X11, about two X events per paint, which are
cairo-xlib's own MIT-SHM completion markers (it sends them to itself with
`XSendEvent`), plus the redraw gate's timer.

What changed (`main.rs`, `dynamic_panes.rs`): one UI wake at a time (a reader,
writer or exit watcher that finds a wake already sent and its pass not yet
started sends no other; a pass whose wake a nested loop such as a popup menu
may have taken only polls, so no output waits for the next event), and on
Wayland, output that follows other output within 50 ms while the UI is blocked
waiting for its frame callback stays queued for the pass that callback wakes,
which takes the output of every pane at once. The first output after a quiet
moment still wakes the UI at once; at most eight chunks are held per frame, so
a large burst does not stall the reader on a full queue; output not taken
within 50 ms wakes the UI from the reader. In power saving mode the window is
flushed before the wait as before, so the hold sees the frame that flush
committed. Nothing drawn changes: the 15 fast-paint, 24 partial-repaint and 45
header fixture cases are identical, and `repaint_mismatch_px` was 0 in every run.

Measured on a Raspberry Pi 4 (aarch64) at 1920x1080 on a headless compositor,
Wayland, power saving mode off, the gui_beta build before the change (base)
against the change, interleaved, two runs of 5 s each per build (min / max where
the runs differ):

| row | wake-ups/s | UI wake-ups/s | CPU % | paints/s | pane paint p95 ms | echo p95 ms |
| --- | --- | --- | --- | --- | --- | --- |
| stream@1 | 170 → 136 | 99 → 65 | 43.2 → 37.8 / 38.8 | 55.8 → 56.0 / 56.4 | 5.5 → 4.6 / 5.3 | 19.5 → 27.0 / 30.1 (worse) |
| stream@4 | 376 / 396 → 323 / 330 | 113 / 139 → 65 / 71 | 70.2 / 70.3 → 67.9 / 68.7 | 211 → 213 | 2.7 → 2.7 | 20.7 / 21.8 → 20.8 / 22.9 |
| stream@8 | 636 / 640 → 610 / 614 | 119 / 131 → 99 / 100 | 89.2 / 90.4 → 85.6 | 413 / 415 → 413 / 414 | 1.48 → 1.51 / 1.52 | 21.7 / 29.2 → 8.2 / 20.9 |
| alt-redraw@1 | 294 / 301 → 317 / 331 (worse) | 92 / 95 → 92 / 94 | 75.6 → 72.8 / 73.2 | 44.4 / 44.8 → 44.8 / 45.2 | 17.9 → 17.6 / 17.7 | 30.7 / 33.6 → 35.1 / 35.7 |
| alt-redraw@4 | 328 / 352 → 281 / 301 | 114 / 129 → 63 / 67 | 69.4 → 67.8 / 68.6 | 122 → 122 / 123 | 4.3 → 4.4 / 4.5 | 12.8 / 18.9 → 16.2 / 20.0 |

The build before the eight-chunk limit, otherwise the same, read `mixed@4`
(wake-ups 176 / 182 → 178 / 186, UI 88 → 85 / 87), `mixed@16` (598 → 591 /
608, UI 199 / 214 → 196 / 205), `typing@1` (45 / 48 → 47, echo p95 2.47 →
2.45 ms), `trickle@1` (3.4 → 3.4) and `blink@1` (4.4 / 4.6 → 4.4 / 4.6):
unchanged, as intended, since sporadic output still wakes the UI at once. The
limit does not act on those rows, and they were not measured again.

Two regressions, accepted by the owner on 2026-12-09. The echo of a probe typed
into a pane that streams on its own (`stream@1`) is faster in the median (14.5
→ 9.5 ms) but slower in the tail: p95 and the slowest echo rise from about 20
to 27 to 32 ms, in three of the four runs of the change. The cause was not
established; the likely ones are the 50 ms fallback wake or a frame callback the
compositor did not send after a commit the hold predicted. And `alt-redraw@1`
wakes more: its reader thread goes from about 200 to 226 wake-ups a second (the
eight-chunk limit brought the rise from 45 down to 27 a second), while the UI
thread's wake-ups stay the same and CPU falls 2.5 points. Against the
`pi4-1080p` budgets, the `stream@1` echo stays under its 36.9 ms ceiling; one of
the two `alt-redraw@1` runs exceeds its wake-up ceiling (330.9 against 325.1 a
second) and one exceeds the UI wake-up ceiling (94.4 against 92.6, as one base
run does too, at 94.6). Those budget rows were left as they are, and no row was
tightened.

Tried and dropped: painting a held repaint at once when it is due within 3 ms
(keeping the cadence), which ended the gate's timer wakes of `stream@1` under X11
on the host (65 → 4.5 a second) but cut its UI wake-ups only from 260 to 227 a
second while CPU rose from 2.4 to 4.2 %, pane paint p95 from 0.36 to 0.91 ms
and echo p95 from 15.7 to 18.8 ms. cairo-xlib's completion markers come from
its shared-memory uploads and stay. Not re-measured: X11 on the Pi (on the host
the change leaves X11 wake-ups as they were, `stream@1` UI 260 → 265 a second,
at the same CPU, since only the one-wake-at-a-time part applies there), power
saving mode on, and every row outside the table and list above.

## Native workspace CI

`.github/workflows/workspace-native.yml` builds and tests the workspace for every
target. It runs on a push to `gui_beta` or `main` that touches `workspace/**` (but not
`workspace/bin/**`), the workflow, or one of the three embedded seed files, and
by hand (**CYPRESS Workspace build** in GitHub Actions, with a branch choice once
the workflow is on the default branch). Its jobs:

| Job | Runner | What it does |
| --- | --- | --- |
| `linux` (x86_64 and aarch64) | `ubuntu-24.04`, `ubuntu-24.04-arm` | `linux-build.sh --online --publish` in the Debian 12 image (enforces the glibc 2.36 floor, records the SHA-256), then the unit tests in that image on the same architecture |
| `windows-build` | `ubuntu-24.04` | `windows-build.sh --online --publish`: the MinGW-w64 cross-build of the executable and the unit-test executable |
| `windows-run` | `windows-2025` | downloads both, runs `--help` (captured, usage asserted), the `.cmd` launcher with `--help`, the ConPTY `--self-check` and the unit tests |
| `macos-x86_64` | `macos-15-intel` | Rust 1.100.1 and the runner's CMake, `cargo test`, a stripped release build |
| `macos-arm64` | `macos-15` | `scripts/ci-native.sh --online`: the pinned, sandboxed package flow |
| `publish-dry-run` | `ubuntu-24.04` | not on `main`: `scripts/ci-publish-binaries.sh --no-commit` on the other jobs' artifacts, once all five passed |
| `publish-binaries` | `ubuntu-24.04` | `main` only: the same script with a commit, pushed as `github-actions[bot]` (see Committed binaries) |

Each build job uploads its binary and checksum (`cypress-workspace-linux-<arch>`,
`windows-dist`, `cypress-workspace-macos-x86_64`,
`cypress-workspace-aarch64-apple-darwin`) as an Actions artifact for three days
on every run; the publish jobs consume them. The workflow has no tag, release,
pull-request or deployment trigger; only `publish-binaries` on `main` can commit;
the seed gates and release workflow are independent. The runners record their own toolchain versions, which can differ
from a local machine.

The macOS Apple Silicon job passes the same checks as a local build and runs the
steps below, which can also be run on an Apple Silicon Mac with selected Apple
developer tools.

```sh
workspace/scripts/ci-native.sh --online
```

The online step provisions the pinned Rust and CMake archives and fetches
locked crates for `aarch64-apple-darwin` into the workspace-local cache.
Omit `--online` to use an already prepared toolchain and cache. The test
step blocks IP networking while preserving Unix-domain startup tests. The
package build blocks networking entirely. The command checks the
archive checksum and the presence of the executable, lockfile, build
provenance and notice inventory under `workspace/.build/releases/`.

## Release packaging

When a seed release tag `vX.Y.Z` is pushed, `.github/workflows/release.yml` runs
`scripts/package-release.sh`, which reads the version from
`experiments/terminal-stack/Cargo.toml`, verifies every committed binary in `bin/`
against its `.sha256`, and writes one zip per platform, a `.AppImage` for each
Linux architecture and a `SHA256SUMS` file; the workflow uploads them to the
release. It packages what is committed at the tag, so the tag goes after the
`publish-binaries` refresh. To try it without appimagetool:
`workspace/scripts/package-release.sh --no-appimage --out /tmp/assets`.

## Clipboard smoke test on Linux

Run `workspace/scripts/test-clipboard-linux.sh /absolute/path/to/cypress-workspace`
against a locally built release. The script starts its own Xvfb display with
Openbox and isolated home and configuration directories. It needs Python 3,
Bash, Xvfb, xauth, Openbox, xdotool, xclip or xsel, and DejaVu fonts. Its click positions
assume Debian 13 defaults. It checks terminal and field selection, menus,
shortcuts, Unicode paste and multiline confirmation with synthetic data.
To exercise native Wayland, append `wayland` to the same command. This uses
labwc with its X11 backend inside Xvfb, dbus-run-session, wl-copy and wl-paste.
Only the input driver sees the outer display after compositor startup. The
test uses a private socket and takes clipboard ownership from an external
client before copying. A round trip within FLTK would miss a stale selection
serial. It never uses the desktop clipboard.

The Linux workaround in `src/terminal_paste.rs` depends on the bundled
fltk-sys 1.5.23 Wayland driver. On a toolkit change, check the seat listener
data, structure and copy implementation and rerun both modes. Remove the
workaround when native Copy offers the current input serial itself.
