# CYPRESS Workspace

The workspace has an independent `0.1.0` version. Run
`cypress-workspace --version` to display it. This alpha designation does not
indicate that the initial-release acceptance checks are complete.

`cypress-workspace` is the optional, OS-agnostic native application: one window
holding any number of real terminals, each tied to a project folder or to none,
with the project's own documents beside them. Most verification recorded below
was made on Apple Silicon macOS and on Linux; see
[Platform support](../../DEVELOPMENT.md#platform-support) for what is checked
elsewhere. Windows interactive use has been exercised only in part, and the
checks still owed are listed in DEVELOPMENT.md.

The no-argument entrypoint opens the registered workspace. The other launch
modes take exactly one flag: `--help`, `--version`, `--self-check` (terminal
engine self-check), `--terminal-fixture` (a fixed comparison window with four
`/bin/sh` shells in a temporary directory and synthetic identities and
documents), `--dynamic-layout` and `--dynamic-layout-self-check` (the
synthetic trial and its check) and `--dynamic-layout-accessibility`. They are
described under [Trial modes and fixtures](#trial-modes-and-fixtures). From the
repository root, with the project-local Rust and CMake paths provisioned:

```sh
workspace/scripts/dev.sh --use-local run -- --self-check
```

On Linux the window uses Wayland and falls back to X11 (set `FLTK_BACKEND=x11`
to force X11). The CPU draws the window through Cairo and Pango; there is no
GPU path. The Windows executable is a GUI-subsystem program and opens no console
window; command-line modes print to the console that started them.

## The window

The window follows the owner's visual reference: a dark, light or high contrast
interface of rounded cards. It needs at least 730 × 400 logical points of window
content, plus the system title bar and borders, and opens at 1440 × 900 (clamped
to the screen) until a size is saved. The interface follows the scale the
operating system gives it; the workspace has no scaling setting of its own. On a
smaller work area the workspace anchors the title bar within the display and some
content can extend past the edge.

**Top bar.** The **Workspace**, **Projects** and **Bookmarks** pills, the
workspace switcher (see [Workspaces](#workspaces) below), a search
field (it opens **Search project** for the selected console's plant), a counter
of registered plants and consoles, **+** (New console), **New terminal**, a
**...** overflow menu, **Settings**, the sun button that cycles the interface
theme, and the buttons that show or hide the sidebar and the document inspector.
Each button's tooltip names its shortcut. As the bar narrows the Bookmarks pill,
the search hint and the counter text go first; the overflow menu keeps New
console, New terminal, Bookmarks, **Next console**, **Next console needing
attention**, **Arrange panes**, **Terminal references** and the workspaces, and
shows a badge when other consoles have output waiting. **Workspace** returns from
a panel to the consoles.

**Panes.** Each console is a rounded card. Its header shows a status dot, the
title, the harness label (Claude Code, OpenCode or Shell; dropped in a narrow
pane) and five buttons: the pane menu (**...**), the Split and move menu,
**Minimize**, **Zoom** and **Close**. In a narrow header Minimize and Zoom move
into the pane menu. A console is one of three kinds:

- A **project console** is tied to a registered project folder, runs that
  project's harness in it, is numbered, and shows `01  <text> <project>` as its
  title, where `<text>` is the optional title text described below.
- A **plain terminal** is the user's own shell (`SHELL`, else the platform
  default) in the home folder, tied to no project: nothing is registered, no plant
  is read, the project history is untouched, the title has no number (`Terminal`,
  or the title text alone), and printed references are not detected. The sidebar
  shows a "No project" card for it. A plain terminal opened from a bookmark starts
  in that folder.
- An **SSH pane** connects to a saved remote folder. Its terminal uses the
  system SSH client and its files stay outside the local project inspector.

Click the title (or press **F2** or **Ctrl+Shift+R**, or choose **Rename**) to
edit the title text in place: Enter keeps it, Escape discards it, and 40
characters are kept. **Split** next to a plain terminal opens another plain
terminal. Use the placement controls in either list to open an SSH folder
beside the selected pane.

The **pane menu** lists **Start console** or **Retry console** (when offered),
**Stop terminal**, **Review terminal screen** (macOS with accessibility only),
**Clear history...**, **Retry terminal resize**, **Return to live output**,
**Rename**, **Bookmark this folder** (plain terminals), **Zoom console** (narrow
headers), **Minimize**, **Move to workspace...** and **Close console**. The
**Split and move menu** lists **Split right**, **Split below**, **Move below...**,
**Move above...**, **Move left of...**, **Move right of...** (each then asks which
pane), **Move to bottom edge**, **Move to top edge**, **Move to left edge**,
**Move to right edge**, **Swap with...** and **Move to workspace...**. Closing and
stopping ask for confirmation in a card whose default button keeps the console.

**Minimize** sends a console to the dock in the status bar and its session keeps
running: press **Ctrl+Shift+D**, use the header button, or choose the menu entry.

<a id="workspaces"></a>**Workspaces.** A window holds up to nine workspaces, each
its own arrangement of panes, and shows one at a time, like virtual desktops.
Each keeps its split tree, divider positions, zoomed pane, minimized panes and
selected pane. The terminals of a hidden workspace keep running: their output is
read and parsed as it arrives and painted when the workspace is shown again, so a
hidden workspace costs no drawing. The switcher right of the top bar's pills shows
the shown workspace's number and name and a numbered chip for each other one;
click a chip, or press **Ctrl+Shift+1** to **9**, to show that workspace, and
**Ctrl+Shift+.** and **Ctrl+Shift+,** step to the next and the previous one. **+**
adds an empty workspace named for its place ("Workspace 3") and shows it. Click
the shown workspace's chip, or choose **Rename workspace** in the overflow menu,
to edit its name in place: Enter keeps it, Escape discards it, and 40 characters
are kept. **Close workspace...** in the overflow menu asks in a card whose default
button keeps the workspace; closing ends the terminals in it as **Close console**
does, and the last workspace cannot be closed. **Move to workspace...** sends the
selected pane, with its session, title and output, to another workspace or to a
new one; it arrives right of that workspace's panes and is selected there. When a
pane in a hidden workspace rings the bell or exits, a dot marks that workspace's
chip until the pane is viewed, and **Ctrl+Shift+F5** goes to it when the shown
workspace has no marked console. New consoles and terminals open in the shown
workspace, the dock and the Arrange bar work on it, and a pane can be dragged only
within it; the top bar's counter and the Projects launcher count the consoles of
every workspace. The overflow menu lists every workspace at any width, and where
the top bar is narrow the switcher folds into one chip that opens the same list.
Switching ends a title edit in progress (keeping the text) and closes the Arrange
bar; it waits while a confirmation, a launch or a carried pane holds the window.

**Status bar and dock.** The status bar shows the recorded branch of the selected
plant, the name of the active project, one chip per minimized console, and the selected
console's project, number and state. A plain terminal keeps the
last project's name, as the sidebar does, and the bar shows no name before any
project was selected. The name is the first thing to shrink when the bar is
narrow, and hovering it shows the full name. A chip shows the console's title, its state
(Running, Stopped or Exited) and a dot when output arrived since it was minimized.
Click a chip, or press Enter or Space on it, to restore the console to its own
place; right-click it (or press the Menu key or Shift+F10) for its menu. When the
chips do not fit, the rest collapse into a `+N` chip whose menu restores any of
them or **Restore all**.

**Sidebar.** The left sidebar has the **Active plant** card, the engineering
navigation (Overview, Development, Specifications, Decisions, Design,
Verification, Knowledge graph, Architecture & API, Runbooks, Sessions and All
documents) and the plant root. Choosing an entry opens a page whose rows show
file names only; the page changes only when you choose **Back** and persists
through a collapse. The sidebar collapses to a rail, its right edge is draggable
(double-click it for the starting width), and its width and collapsed state are
saved. **Ctrl+Shift+E** moves the keyboard into it: arrows and Enter choose a page, Up
and Down change its section, Tab and Shift+Tab go through its controls, and Escape
goes back to the list of pages, then to the console. The sidebar and the status bar
keep the last project when a plain terminal is selected, and its page works there
as beside that project's console.

**Document inspector.** The right bar reads one document at a time (see
[Inspector and reader](#inspector-and-reader)). It never appears or disappears on
its own, because that would resize the terminals suddenly: only its button or
Ctrl+Shift+F12, Escape and **Back to console** change it, and **Hide the document inspector when a
terminal is clicked** in Settings (off by default) lets a terminal click collapse
it. Selecting a console of another project shows that project's own last
document, or a blank page.

**Bookmarks** (Ctrl+Shift+B, the Bookmarks pill, the overflow menu, or the empty
workspace's button) lists folders without a plant from which a plain terminal can
be reopened. A row shows the folder's name, its path with the home folder written
`~`, when it was last opened, **Open**, a pin and a **...** menu (**Rename**,
**Open in Split right**, **Open in Split below**, **Remove bookmark**). A missing
folder shows "Unavailable" with Remove only. **Add folder...** in the footer
chooses a folder; **Bookmark this folder** in a plain terminal's pane menu
bookmarks that terminal's current folder (Linux and macOS read it from the shell
process; on Windows use Add folder). When a plain terminal closes, its last known
folder is added as an unpinned recent entry. A project folder is listed under
Projects, not here. At most 64 local bookmarks are kept; the least recently opened
unpinned one makes room and a pinned one is never dropped.

**Projects** (Ctrl+Shift+P) is the launcher for project consoles: a search field,
pinned and recent projects, a placement choice (**Automatic**, **Split right**,
**Split below**), and per row the harness to start (Claude Code, OpenCode, Shell,
or **Other executable...**), **Open**, a pin and a **...** menu (**Remove from
history**, **Relocate...**; Shift+F10 opens the highlighted row's). **Open project directory...** registers another
folder. Only one of Projects, Bookmarks and Settings is open at a time, and each
closes with Escape.

**Add SSH…** in either panel saves a remote folder. From search, press
Shift+Tab and Enter. Enter a host or SSH alias, optionally with a user
(`dev@build-box`), and an absolute folder (`/srv/orchard`). **Launch** defaults
to **Shell**. Choose a remote agent, **tmux** or **GNU Screen** if desired.
**Save** returns to the list. **Open** connects with the system OpenSSH client,
which needs an already trusted host, an authorized key usable without prompts
and a POSIX-compatible remote login shell. Configure ports and identities in
your trusted SSH config. Remove and add the row again to change its target or
program. Existing panes retain their original selection. With an SSH pane
selected, **New console** and **Split** start a fresh pane in the same remote
folder with the same launch choice. **New terminal** always starts locally.

**Start console** on a restored SSH pane reconnects to its saved folder.
With resume on, the selected agent tries to continue the latest session
for that folder, which may be a different conversation. Matching panes in any
workspace with the same destination, folder and agent start fresh. Explicit
tmux and Screen selections can reattach their own surviving sessions. With
resume off, all start fresh. A failed program or resume opens a remote shell.
Connection or directory errors stay visible for correction and explicit retry.

Wherever a local folder is asked for (**Open project directory...**, **Relocate...**,
**Browse...**, **Add folder...**) the workspace opens the system's folder chooser:
native on Windows and macOS; on Linux GTK, `zenity` or `kdialog` when present,
otherwise FLTK's own.

## Keyboard shortcuts

Shortcuts are chords of **Ctrl+Shift** and a key. The whole chord is needed: plain
keys, Ctrl alone and Ctrl+Shift+Alt reach the terminal program. The chords work
from a focused console and from the pane controls; panels have their own keys.
The toolbar uses the configured bindings. On macOS the defaults include
Ctrl+Shift+B for Bookmarks, Cmd+Shift+K for Search and Ctrl+Shift+S for Settings.

| Chord | Action |
| --- | --- |
| Ctrl+Shift+N | New console in the selected console's project (Projects when none) |
| Ctrl+Shift+T | New terminal (plain, in the home folder) |
| Ctrl+Shift+P | Projects |
| Ctrl+Shift+B | Bookmarks |
| Ctrl+Shift+S | Settings |
| Ctrl+Shift+K | Search project (plain Ctrl+K stays with the terminal) |
| Ctrl+Shift+M | Open the selected pane's menu, its first available item highlighted |
| Ctrl+Shift+R, F2 | Rename the selected console (F2 only when no program takes the key) |
| Ctrl+Shift+E | Move the keyboard into the sidebar |
| Ctrl+Shift+H / V | Split below / right |
| Ctrl+Shift+Z | Zoom / restore |
| Ctrl+Shift+D | Minimize to the dock |
| Ctrl+Shift+W | Close the selected console, with confirmation |
| Ctrl+Shift+Arrow keys | Select the pane in that direction |
| Ctrl+Shift+Page Up / Page Down | Previous / next console |
| Ctrl+Shift+F5 | Jump to the next console with a bell or an exit mark, in another workspace when the shown one has none |
| Ctrl+Shift+F6 | Open / close the Arrange bar |
| Ctrl+Shift+[ / ] | Move earlier / later while arranging |
| Ctrl+Shift+F7 | Review terminal screen (macOS with accessibility) |
| Ctrl+Shift+F8 | Terminal references |
| Ctrl+Shift+F9 | Show / hide the sidebar |
| Ctrl+Shift+F10 | Open Settings |
| Ctrl+Shift+F11 | Find terminal output (from a focused console) |
| Ctrl+Shift+F12 | Show / hide the Document inspector |
| Shift+F10 | In Projects, open the highlighted row's **...** menu |
| Ctrl+Shift+1 to 9 | Show workspace 1 to 9 |
| Ctrl+Shift+. / , | Next / previous workspace |

A terminal program does not receive Ctrl+Shift with a digit, the comma or the full
stop: those chords belong to the workspaces. On X11 the key is read
without Shift; a backend that reports the shifted symbol is understood for the US
layout (Ctrl+Shift+! is workspace 1).

In the terminal, Shift+Page Up and Shift+Page Down page through history; paste is
Shift+Insert (Command+V on macOS) and copy is Ctrl+Shift+C (Command+C), so plain
Ctrl+V and Ctrl+C reach the program. Dragging selects text, and Shift+drag selects
locally while a program has mouse tracking on, also when text is already
selected. Shift+click extends the selection to the clicked cell. Selecting text in a console makes
it what a middle click pastes into any console whose program has no mouse tracking
on. On X11 the selection is also the desktop's PRIMARY, so other programs paste it,
and a newer selection made in another program wins, as does a newer one made in the
document reader or a text field. On Wayland and macOS a middle
click pastes only the Workspace's own selection. Closing the console the text came
from forgets it. Escape closes the open panel, find
bar, menu or card and does not close the window; the window manager's close button
does.

**Dragging a pane.** Press on a pane's header and move more than a few pixels to
pick it up; Escape drops nothing. Over another pane, a side strip docks beside it
and its centre swaps places; the narrow strips along the work area's edges move
the pane to that edge. Sessions, projects and output stay with their panes.

**Arrange bar** (Ctrl+Shift+F6 or **Arrange panes**). It shows the selected pane's
position and offers **Previous console**, **Move earlier**, **Move later** and
**Done arranging** (Escape or Ctrl+Shift+F6). Move earlier and later exchange the
pane with its neighbour in reading order, across nested splits if needed.

## Appearance

Open **Settings** (the top bar button, Ctrl+Shift+S or Ctrl+Shift+F10). It has
five sections and Escape closes it. Changes apply in place; running consoles keep
their processes and update their PTY geometry.

![Settings open over a console: the interface theme cards, the four colour roles with typed values and swatches, and the start of the terminal palette.](../../../docs/assets/workspace/settings-dark.webp)

- **Interface theme.** Dark, Light or High contrast (black surfaces, white text, a
  bright cyan accent, green links). The sun button on the top bar cycles the same
  three and its tooltip names the next one. Below the cards, six colours can be set
  to any value, each with a note under its name saying what it changes:
  **Background** (the window, bars, sidebar and panels), **Title bars** (the pane
  headers; the selected pane's bar still leans toward the accent), **Outlines**
  (the contour of panes that are not selected, the lines between bars and panels,
  input borders), **Text**, **Accent** (selection, highlights and the ring around the
  selected pane) and **Link**. Choosing a theme card shows that theme's own colours
  and clears the six; the sun button keeps them.
- **Terminal bar height.** The Interface section's last row: **Full** (the default)
  or **Half**, which halves the header bar of every terminal pane, in every
  workspace, and gives the freed rows to the consoles at once. Every control stays
  in the bar at the same place; text and icons keep their size (it is a density
  setting, not interface scaling). The colour resets leave it as it is.
- **Terminal palette.** Separate from the interface theme: **Match interface
  theme** (High contrast gives a white-on-black terminal), **Dark**, **Light** or
  **Cypress default** (the reference palette); the terminal's background, text,
  cursor, selection and link colours; and the sixteen ANSI colours under
  **Advanced colours**.
- **Terminal text.** 12, 14 (default), 16, 18 or 20 points, with the smaller and
  larger buttons. Reader and inspector text sizes stay fixed.
- **Scrollback.** **History per console**: Off, 250, 500, 1,000 (default) or 2,000
  lines. A lower choice discards older history in open consoles and asks to
  confirm first. The change applies to open consoles after the workspace saves
  it; a console showing an alternate screen keeps that screen intact. Only the
  limit is saved; terminal contents stay in memory.
- **Behaviour.** **Hide the document inspector when a terminal is clicked** (off
  by default) and **Resume coding sessions when starting a restored pane** (on by
  default; see [Registered workspace](#registered-workspace)). **Power saving mode** (off by default) lowers the redraw rate
  under heavy output to use less CPU, for example on a Raspberry Pi. It takes
  effect at once and is remembered. A pane that has been quiet for a moment
  still shows typing and prompts immediately. **Ask before pasting text with
  line breaks** (off by default) holds a paste whose line breaks would act as
  Enter until you choose **Paste anyway**; see [Terminal behaviour](#terminal-behaviour).

Colour choices are not limited: a typed value is `#rrggbb` or `#rgb` (the `#` is
optional) and is applied whatever its contrast. Contrast is advisory only, shown
as a quiet line such as "Low contrast 2.1:1 for text on its worst surface
(applied)". A per-role button restores that colour's preset; **Reset interface
colours**, **Reset terminal colours** and **Reset all colours** restore a group,
drawn in a fixed black-on-white pair that no colour setting can change. If an
unreadable choice locks the window up, start the application with
`CYPRESS_WORKSPACE_RESET_COLORS=1`: it ignores and clears the saved colour
overrides at start (the chosen theme and palette mode stay).

The scrollback menu actions live in the pane menu. **Clear history...** drops the
saved history of the selected console (the current screen stays). **Retry terminal
resize** retries after the automatic attempts failed; the pane reports the
requested and still-applied sizes and keeps the process and its output. **Return
to live output** jumps to the bottom without sending a key. A console showing
history displays how many rows it sits above live output.

`CYPRESS_WORKSPACE_THEME=light` (or `dark`, `high-contrast`, in any case) chooses
the initial theme when there is no saved choice or when launching a fixture, and
`CYPRESS_WORKSPACE_TERMINAL_PALETTE` (`match`, `dark`, `light`, `reference`) does
the same for the terminal palette. The workspace also updates the appearance of
its own native window on macOS; Linux and Windows keep the system's window
decorations, which FLTK cannot color.

## Terminal behaviour

A registered workspace can save up to 64 panes, counted over all its workspaces
together. Its launch limit also counts
terminals starting or still closing. If capacity is reached, wait for cleanup or
stop a running terminal before launching another. If the workspace can no longer
confirm that an owned child has stopped, its slot stays reserved for the current
workspace run. Detached jobs may still outlive their terminal.

The terminal handles basic text, common control keys, application cursor and keypad modes, and terminal
mouse reports. On the primary screen, **Shift+Page Up** and **Shift+Page Down**
page through local history; in a full-screen program (the alternate screen)
they reach the program. Shift-wheel scrolls primary-screen history even
when a program requests mouse reports. Typing returns the viewport to the
live screen. An accepted paste follows the live screen before later local
navigation, selection, and copy actions are applied. Full-screen
programs can enable wheel-to-cursor input when mouse tracking is inactive. Ctrl+C was checked interactively on macOS. The
disposable PTY checks cover keypad, cursor, wheel and clipboard byte ordering.
Full rendering correctness, extended keyboard and focus protocols, an
accessible terminal grid, and release packaging remain open. The shell uses
`TERM=xterm-256color` for the experiment.
Each PTY reader and writer has bounded queues and scrollback is bounded in the
engine. Mouse releases have separate bounded capacity in both input queues.
They go to the pane that owns the gesture, after its earlier accepted input.
The pane reports an unavailable release when input is closed or the reserve
is exhausted. A dedicated observer blocks in `waitid(WEXITED | WNOWAIT)` for the
managed child and wakes the UI after reaping it. PTY EOF and child exit are
independent, so queued output can still be displayed and the exact exit status
can arrive later. The observer leaves the child waitable until it acquires the
same lock used by close signals. It reaps the child and clears the stored PID
under that lock, preventing a close signal from targeting a reused PID.

Drag to select text, double-click to select a word, or triple-click to select a
line. Shift+click extends the selection to the clicked cell, and holding a drag
past the top or bottom edge scrolls the history and keeps selecting. Right-click in the
grid for Copy and Paste, or use the Menu key. On macOS Control-click also
opens the menu. Hold Shift while right-clicking to override a terminal
program's mouse tracking. Single-line editors have their own Cut, Copy,
Paste, Delete and Select All menu. Disabled actions respect field restrictions.

Click a terminal pane and paste clipboard UTF-8 text into that shell (the
shortcut per system is given below). In bracketed-paste mode, original line endings
are preserved. In ordinary mode, pasted line breaks act like Enter and can
submit input, as in xterm and GNOME Terminal. A paste is sent at once, whole,
in the paste mode the program has when it is sent. With **Ask before pasting
text with line breaks** switched on (Settings › Behaviour), the registered
workspace asks before sending a paste with line breaks into a program that has
bracketed paste off; a program with bracketed paste on, such as a coding agent,
still gets the paste at once. The question shows the number of breaks and
keeps the clipboard text private, with the keyboard on **Cancel**; Tab,
Shift+Tab, Left and Right move between its two buttons and Enter or Space runs
the focused one. Program output, mode changes, focus reports and resizes leave
it in place; selecting another pane or the program ending withdraws it, and
nothing is sent. **Paste anyway** sends the captured text in the paste mode in
effect at that moment. After Cancel, Escape or a withdrawal, typing and Enter
work as usual. Switching the setting off while a question shows leaves that
question until it is answered.
Each paste is limited to 64 KiB including bracket markers. The
pane reports oversized input, invalid UTF-8, unsupported control characters,
insufficient queue space, or a clipboard that did not answer in time,
without inserting a partial paste. Paste is
available in both macOS trials.

Dropping files works like pasting. Drag one or more files from a file manager
onto a running terminal pane, plain terminal or project console, and the pane
outlines in the accent colour while the drag hovers over it. On release the
pane is selected and the paths are typed at the prompt as given, separated by
one space, quoted for the shell only when they need it (single quotes for
POSIX shells and PowerShell, double quotes for cmd.exe), with no newline, so
nothing runs until you press Enter. The drop follows the paste rules: bracketed
paste is honoured, and the 64 KiB limit applies. A drop of more than 256 paths, or with a
control character in a path, is refused whole with a note in the pane. Dropped
text without file links pastes as text. Stopped panes, the sidebar, the top bar
and any open panel refuse the drop. The dropped files are never opened or read.

On Linux, paste with Ctrl+Shift+V or Shift+Insert; on Windows, with
Shift+Insert (Ctrl+Shift+V there is Split right); copy with Ctrl+Shift+C on
both; macOS keeps Command+V and Command+C. Plain Ctrl+V and Ctrl+C reach
the terminal program. Paste is bounded (64 KiB, valid UTF-8, no NUL) whether or
not the paste question is switched on. On X11 the clipboard read waits up to
0.75 s for the selection owner; if none answers, nothing is pasted and the pane
shows "The clipboard did not answer in time. Try the paste again." On Wayland
a clipboard with no text says so at once.

Terminal color queries report the effective palette. OSC 4 reports indexed
colors, and OSC 10, 11 and 12 report foreground, background and cursor colors.
Each reply reflects the theme and any terminal color override in effect at that
point in the output stream, including during synchronized updates. A single
OSC 4 supports 16 indexed color pairs. Exceeding that limit stops terminal
output with a diagnostic before applying any pair from the oversized OSC.

The preview caps each OSC at 64 KiB of retained payload and each terminal
cell at 64 zero-width characters. These limits allow ordinary titles,
colors and composed text while bounding individual allocations. The terminal
displays OSC 8 labels as styled text and discards their URI and ID metadata.
Visible CYPRESS identifiers still open matching project records.
To tighten the output limits before launch, set
`CYPRESS_TERMINAL_OSC_BYTES` (1–65536) or
`CYPRESS_TERMINAL_CELL_ZERO_WIDTH_CHARS` (1–64). Invalid values stop startup
with a diagnostic.

If a limit is exceeded, the pane retains the grid already parsed and displays
the limit that stopped its PTY session. Later output and any queued replies
from the accepted prefix are discarded when the PTY closes. The
[local VTE patch](vendor/vte/CYPRESS-PATCH.md) applies these limits during
ordinary output and synchronized replay. Total memory and processing work
across grids, panes, and other engine features are not bounded by these two
limits.

### Consoles, search and shutdown

The layout model sets no fixed console count. Its growth depends on available
memory and identities, and each live shell uses a PTY and worker threads. A
failed split allocation or shell launch leaves the existing layout and shells
alive. FLTK needs space for each pane's minimum width and height in the tiled
view, so a small window displays the selected console. Native behavior at
extreme nesting depths remains unmeasured. Choose **Close console** (Ctrl+Shift+W) and confirm
to end that pane's terminal session. The remaining consoles keep running.

From a focused console, **Ctrl+Shift+F11** opens **Find terminal output**.
Enter a case-sensitive literal and press Enter. The workspace searches the
retained screen and scrollback, including soft wraps and visible combining
characters, and outlines the selected match. Search preserves the exact
Unicode sequence. Use **Previous**, **Next**, or Shift+Enter to
navigate. The finder keeps up to the latest 128 matches and skips concealed
cells. Press Enter to rescan after new output changes results. **Done** or
Escape returns to the console. Search results stay in memory while the
finder is open.

The native workspace sends XTerm focus-in and focus-out reports when the
terminal application requests mode 1004. Reports follow changes in terminal
keyboard input ownership and join the same input queue as keys and paste.
Selecting a pane without giving it keyboard input does not send focus-in.
Returning to a window reports focus-in only when its terminal pane actually
regains keyboard focus. Reports use the mode in the latest processed terminal
output. Closed sessions and disabled reporting modes discard pending reports.
A full control queue is reported in the pane status.

A background console marks its header when it rings the terminal bell or its
process exits. The overflow menu's **Next console needing attention** entry shows how many other consoles
need attention, in every workspace. **Ctrl+Shift+F5** jumps to the next marked
console in pane order, and when the shown workspace has none it shows the next
workspace that has one, with that console selected. Selecting and viewing a
console clears its mark. Bells produce no
sound or system notification.

To end a running terminal and keep its tile, choose **Stop terminal** in the pane
menu and confirm. Stop is also available if I/O has failed and the
workspace still owns the child. The last captured screen stays in the pane. If some
terminal output may have been discarded during cleanup, the pane shows a
warning. Once cleanup is confirmed, **Start console** offers an explicit
new process in the original project. An unconfirmed cleanup keeps Start
disabled. Close the pane to recover. The stopped screen is kept in memory
for this workspace session. Restoring the layout restores the tile only.

For a failed or exited registered console, choose **Retry console** and
confirm **Launch console** for its original project. The terminal must be
confirmed closed before another process starts in that pane. The existing
screen remains visible after a canceled or failed retry. A warning marks
any unread output discarded during retirement. If cleanup is unconfirmed,
close the pane and open a new console to continue.

Nonblocking I/O workers are signaled on close and cleanup runs in the
background. Closing either trial window starts cleanup across its consoles
before waiting on a shared two-second deadline. Shutdown verifies that each
direct signal target is still a waitable child. Close keeps the PTY attached
during the shell's brief hangup grace so it can forward HUP to jobs it manages.
Interactive Bash forwarding to a background job was verified on macOS.
Foreground or background jobs the shell does not signal, jobs that ignore
hangup, and detached or disowned processes can outlive the terminal.
Forced application termination can interrupt cleanup. The trial requires the
default SIGCHLD disposition and reports unconfirmed direct-child or I/O cleanup.
The self-check verifies exit code 7 after a large output burst, a child that
closes its PTY before exiting, output backpressure during close, and
unsubmitted-command safety. The delayed-exit fixture replaces its shell with a
short-lived process and verifies that the process was reaped.

## Registered workspace

Remove the flag to open the workspace. Selecting a restored stopped pane may read
its project metadata to provide the inspector context; this read-only inspection
never executes project scripts. A project is registered by choosing **Open project
directory...** in Projects (or **Browse...** and **Register folder** in the launch
card). Registration reads directory metadata; it creates no project files and
starts no process. Selecting an alias reuses the registered project. To recover a
moved project, **Relocate...** it or register its new path; if it is the same
directory, the existing registration follows it.

**Open** in Projects, **New console** (Ctrl+Shift+N) and **New terminal**
(Ctrl+Shift+T) start a new PTY with your inherited HOME, environment and
permissions. A project console starts in the project's physical working directory
with the project's stored harness; a project that has never been opened starts
with the shell. A harness is a kind, never a saved path: `claude`, `opencode`,
`codex` and `prime-agent` are looked up on `PATH` at launch (absolute entries only), and the shell is bash
on Linux and macOS (`/bin/sh` only as a last resort) and PowerShell on Windows
(`pwsh`, else the Windows PowerShell that ships with the system, else `cmd.exe`).
A plain terminal runs `SHELL` when it names an absolute executable file.
The executable may run its normal startup scripts. Consoles sharing a working
directory can overwrite each other's files.

**Other executable...** in a project's harness choice opens the launch card.
Choose the project, then **Harness** (the shell, **Claude Code**, **OpenCode**,
**Codex**, **Prime Agent** or **Other executable...**; the default is the shell). For another executable, enter
its absolute path; **Arguments** is blank or a JSON array of strings such as
`["--flag", "two words"]`, where each string becomes one literal argument. Strings
may be empty or contain spaces and Unicode. The form accepts up to 32 arguments
and 4,096 argument bytes total. The field accepts typed input only; if a drag
passes over it, edit the JSON before launching, even if the drag is canceled or
finishes elsewhere. Choose **Launch console**. The workspace saves neither the
executable nor its arguments.

The launcher verifies both endpoints of a private startup channel and waits
for the helper to verify and enter the registered directory before allowing
exec. It reports known startup failures and treats an immediately observed
unsuccessful exit as ambiguous startup. A command that exits unsuccessfully
right away can get this result even if the kernel did run it. After
authorization, a close-on-exec channel closing can also result from abrupt
helper death. The socket wait is
bounded. A single background job handles launch preflight and process creation.
The form stays responsive while the job runs. **Cancel** withdraws startup
authorization if exec has not been committed. A cancellation after
authorization closes any started child and discards its console. The launcher
accepts one job at a time even if a filesystem operation is slow to return.

The workspace restores registered folders, the last window size, and up to 64
panes with their split directions, divider positions, titles, minimized state and
selected pane, in their workspaces, with each workspace's name; the workspace that
was shown is shown again. Restored panes are stopped, in every workspace. Choose **Start console** (the stopped
pane's button or the pane menu) to start a shell in place: a project pane starts
in the project folder with the project's stored harness, a plain terminal in its
saved folder when that still exists and otherwise the home folder. A missing or
replaced project folder leaves its pane stopped, with Start disabled; register
the original directory again to make the pane available if the directory has
moved. Executables, shell environments, terminal transcripts, focus and temporary
zoom stay out of preferences. Opening a workspace starts no process.

A local pane in which a coding harness was running when the workspace closed comes back
able to resume that harness's session. While a local pane runs, the workspace looks at
most every five seconds, on a background thread, at the processes its shell (or
its project console's harness) started, and once more as the window closes. The
nearest interactive **Claude Code**, **OpenCode**, **Codex** or **Prime Agent**
is the pane's harness, and the harness's own records say which session it has:
Claude Code's `~/.claude/sessions/<pid>.json` and Prime Agent's session lease
name the session of the process itself; Codex keeps its session file open (read
on Linux); OpenCode's sessions (its `opencode.db`) and, where the open file
cannot be read, Codex's session files are matched to the harness processes
running in the same folder by when each started. Only session ids are read,
never a conversation. **Start console** on such a pane then resumes it: a project
console whose own harness is the recorded one starts it with `--resume <id>`
(OpenCode `--session <id>`, Codex `resume <id>`), and any other pane starts its
shell as before and types the same command into it once the prompt appears, so
leaving the harness returns to that shell. Several OpenCode or Codex panes in one
folder each get their own session when their sessions were created one after
another in the order the panes started them; when that cannot be told, the
harness starts fresh in that pane, and when the session records cannot be read
at all and the pane is the only one of its harness in the folder, it continues
the folder's latest session (`--continue`, Codex `resume --last`). A harness missing
from `PATH` leaves the pane as before, and the notice strip says so. A
pane in which no harness ran comes back exactly as before. Turn the behaviour off
in Settings, Behaviour; the panes are still watched, so turning it on again
resumes what ran last.

Each restored folder must match its canonical path, filesystem identity, and
directory creation time. Filesystems without a durable directory identity require
manual registration for each run. **Forget unavailable** in the launch card removes
project registrations reported missing or replaced after a fresh check. It leaves
any stopped panes visible for removal.

For an existing pane, **Split right** and **Split below** (the Split and move
menu, Ctrl+Shift+H for Split below, and Ctrl+Shift+V for Split right except on
Linux, where Ctrl+Shift+V pastes and Split right has no default key) open another
console of the same kind: a
project console opens the launch form for a console below or to the right, and a
plain terminal opens another plain terminal. **Cancel** or Escape leaves the
existing panes in place. **New console** also splits when a console is selected.

Drag a shared border to resize. **Zoom** (Ctrl+Shift+Z) fills the terminal area
with the selected pane, and **Restore** brings the layout back. When the complete
layout cannot fit, **Next console** cycles through the live shells. Click inside
the shown pane to direct keystrokes to it after using a layout control. A launch
form or panel blocks terminal input while it is open. Hidden shells (zoomed away
or minimized) continue to drain output into their existing terminal state and
retain their last PTY dimensions until shown again.

Use **Forget selected** in the launch card's project list, then **Confirm
forget**, to remove a registered folder from the workspace. Its files remain in
place. Close any live or stopped consoles for that folder in this window and its
saved layout first. Other running windows keep their unsaved consoles. If
another window changes the saved registration or layout during confirmation,
review the selected folder and confirm again.

## Files and settings

Preferences live in one JSON file, `workspace.json`, in a private folder:
`$HOME/.cypress-workspace` on Linux and macOS, `%LOCALAPPDATA%\cypress-workspace`
on Windows (`%USERPROFILE%` when that is unset). Set `CYPRESS_WORKSPACE_CONFIG_DIR`
to an absolute, isolated directory with no symbolic path components to run the
workspace with separate preferences. The workspace creates the folder if it is
missing and refuses one that is not private (mode 0700 and owned by the user on
Unix; Windows has no mode bits, so the folder inherits its parent's access
control and is not checked).

`workspace.json` holds the registered projects and the Projects launcher's pinned
and recent records (name, harness kind, pin, last opened); the window size; the
pane layout (the split tree, divider positions, selected pane, each plain
terminal, the titles, the minimized panes, a plain terminal's start folder and,
for a pane in which a coding harness ran, which harness and its session id) of
every workspace, with the workspaces' names and which one was shown;
the Bookmarks list; and the appearance: interface theme, colour overrides,
terminal palette mode and colours, terminal text size, scrollback limit, the
sidebar's collapsed state and width, the document inspector's collapsed state and
width, **Hide the document inspector when a terminal is clicked** and **Resume
coding sessions when starting a restored pane** (stored only when off), and
**Power saving mode** (`appearance.power_saving`, an optional true or false; any
other value is ignored), and **Ask before pasting text with line breaks**
(`appearance.confirm_multiline_paste`, stored as `true` only while on; any other
value reads as off; an older build that saves the file drops it, so the setting
reads as off again), and **Terminal bar height** (`appearance.pane_bar_height`,
stored as `"half"` only while Half; any other value reads as Full). It holds
no executables, arguments, environment, transcripts or documents. A file written
by an older version loads; a file with a newer version than the build knows is
refused rather than misread, and a damaged saved layout displays a warning while
registered projects and window geometry remain available (change the layout to
replace the damaged record).

Saving any SSH folder or pane upgrades `workspace.json` to version 9.
The file keeps that version even after all SSH entries are removed. Keep a
pre-upgrade backup if an older build must read the settings. SSH rows and
panes store the destination, folder and program, never key material.

The first workspace is saved where the layout always was, so a window with one
workspace writes the file it wrote before workspaces existed. More workspaces add
optional keys beside it: `layout.workspaces`, a list holding each other
workspace's `name` and its own `nodes`, `selected`, `titles`, `minimized`, `cwds`
and `sessions`, whose pane numbers count that workspace's own panes;
`layout.workspace`, the place of the workspace that was shown (left out for the
first); and `layout.name`, the first workspace's name when it was renamed. A
damaged entry in the list is dropped by itself, and so is one that would take the
panes past 64. A build that does not know the keys opens the first workspace
alone, and if it saves the layout the other workspaces are gone.

Preference writes queue in the background. Window geometry and changed pane
layouts save on clean close; on Linux and macOS a logout's or `kill`'s SIGTERM or
SIGHUP closes the window the same way (an open menu has to be dismissed first). A newer layout saved by another window takes
precedence over a stale edit. Closing before a stalled preferences operation
returns may leave the last queued change unsaved.

| Variable | Effect |
| --- | --- |
| `CYPRESS_WORKSPACE_CONFIG_DIR` | Absolute folder to use instead of the default preferences folder |
| `CYPRESS_WORKSPACE_THEME` | `dark`, `light` or `high-contrast`: initial theme when none is saved |
| `CYPRESS_WORKSPACE_TERMINAL_PALETTE` | `match`, `dark`, `light` or `reference`: initial terminal palette mode |
| `CYPRESS_WORKSPACE_RESET_COLORS=1` | Ignore and clear the saved colour overrides at start |
| `CYPRESS_WORKSPACE_POWER_SAVING=1` | Turn power saving mode on whatever the saved choice is; the Settings switch shows On |
| `CYPRESS_WORKSPACE_POWER_SAVING_SHARE` | Advanced: the share of the UI thread painting may take in power saving mode, above 0 and below 1 (default 0.4) |
| `CYPRESS_TERMINAL_OSC_BYTES`, `CYPRESS_TERMINAL_CELL_ZERO_WIDTH_CHARS` | Tighten the output limits (1 to 65,536 and 1 to 64) |
| `FLTK_BACKEND=x11` | Linux: use X11 even when Wayland is available |
| `SHELL` | The shell a plain terminal runs (an absolute executable file) |

## Inspector and reader

The sidebar lists a plant's collections and the right-hand **document inspector**
shows one document at a time as **Rendered**, **Source** or **Outline**, with
**Tables** for authored tables and a find field. The inspector tracks one document
per project, so selecting a console of another project switches to that project's
own last document (or a blank page), and **Resume Reader** returns to it. Escape or
**Back to console** closes the inspector and returns the keyboard to the terminal.
In a narrow window the sidebar or the inspector can fill the work area instead of
sitting beside the terminals.

### Clicking a reference in a terminal

A printed reference opens in the inspector on a plain click, in every project
console: an ADR or specification identifier (`ADR-0024`, `SPEC-0012`), a qualified
contract (`SPEC-0007/DOC_SCOPE`), a graph node identifier, an owner-record path
such as `plans/grill.md`, and the path of a plain project file. A path is a link
only when it names an existing regular file inside the console's project folder,
alone or as `file:line`, written relative, absolute or with `~/`, even when the
program wraps it across rows. Paths with `..`, outside the project, through a
symbolic link, to a directory or device, in an excluded directory (`.git`,
`node_modules`, `target`), with a space, or over 256 bytes are never links.
Markdown opens rendered like any plant document; another text file opens as paged
Source at its line; a binary file or one over 8 MiB says so. A plain terminal
detects no references at all and says so if the shortcut is used.

A plain click opens the reference and still reaches the program, as its normal
mouse report when it has mouse tracking on, so a click may act in both;
**Shift+click** opens the reference alone and sends nothing to the program. Drags,
clicks off a reference, the wheel and the right and middle buttons belong to the
program. The status bar says so while the pointer is over a reference under mouse
tracking. **Terminal references** (Ctrl+Shift+F8, or the overflow menu) lists up
to 32 distinct references visible in the selected console. It shows the document
inspector when it is hidden, and leaving the list hides it again.

The **Inspector** follows the selected console. For a registered CYPRESS
project, it offers read-only collections and Markdown search, and
**Terminal references** opens records from the current pane. Ordinary project
folders still support consoles and show an explicit records-unavailable
message instead of synthetic CYPRESS data. Saved project validation and
inspector metadata checks each use at most two background workers. If both
slots are occupied, later folders wait for a slot. Re-register a folder to
retry an unavailable inspection. An operating-system filesystem read that
has stalled cannot be interrupted.

For a selected CYPRESS project, **Overview** shows the recorded seed version
and the branch or detached object named by the checkout's local Git HEAD.
The workspace reads HEAD as data. It does not read Git configuration, run
Git or project scripts, or inspect the index or worktree. A Git file pointing
to linked worktree metadata is unavailable. Working tree status is always
shown as unavailable. The registered overview watches the selected
checkout's HEAD when possible (kqueue-style on macOS, inotify on Linux,
`ReadDirectoryChangesW` on Windows). Use **Refresh** to recheck the snapshot.
The authored graph index and changelog open as independent records when
present.

In the project inspector, **Default plan file** opens the authored
`docs/graph/plans/grill.md` when available. **Development** still lists the
other plan and development documents. File presence does not establish
whether the plan is active or accepted.

Choose **Handoff** from **Default plan file** to navigate the plan’s
**14. Recommended Next Step** and **15. Changelog**. The inspector lists
authored headings, paragraphs, and list items in document order. Hover for
a first-line preview or press Enter to open the exact versioned source.
The scan covers up to 4 MiB and lists up to 1,024 entries. **Plan file**
returns to the original record.

From **Handoff**, choose **Design** to browse the plan’s authored
**7. Options Considered** and **8. Architecture Plan**. From **Design**,
choose **Checks** for the authored **10. Verification Plan** and **13. Done
Criteria**. Each view places its section links above first-line previews
of headings, prose, lists, tables, and fenced examples. Enter opens the exact
source position. Each scan covers up to 4 MiB and 2,048 entries. From
**Checks**, **Handoff** returns to the handoff outline.

Choose **Decisions** from **Default plan file** to read the authored
**6. Decisions Made** table. Hover to preview Decision, Rationale, Evidence,
Reversibility, ADR, Date, and Refutation when present. Enter opens the exact
source row. ADR identifiers and evidence remain literal text. The scan covers
up to 4 MiB and lists up to 1,024 decisions. Unavailable or ambiguous table
projections keep the original plan source available.

From **Decisions**, choose **Risks** to inspect the plan’s authored
**11. Risks and Mitigations** and **12. Open Questions**. Hover to preview
recorded fields, including any probability, impact, owner, or assumption.
Enter opens the exact source row. The scan covers up to 4 MiB and lists up
to 1,024 entries. Section links provide the surrounding prose and
unsupported tables.

**Authored plan rows** lists top-level Markdown table rows and
level-three headings from section 9 of that file, in document order.
The captions keep authored heading or cell text, including status or
dependency cells when present. Enter opens the exact source location
after checking the file version. Use **Refresh** to recheck the last scan.
The view scans up to 4 MiB and lists up to 1,024 entries. Use **Previous**
and **Next** to page through them. **Filter rows** searches the loaded captions
without regard to case. Submitting an empty filter restores the previous page.
Choose **Status** to switch to **Status equals**. It compares the complete
authored Status table cell without regard to case and preserves literal
Markdown punctuation. Hover over a row to read its exact filter value.
**Captions** clears the status filter and restores caption filtering.
Select a row and choose **Dependencies** to read its authored **Depends on**
cell. The inspector can open unique numeric or `S-<number>` row IDs from the
same table, including rows outside the current filter. An unsupported row ID
prevents resolving dependencies in its table. For ambiguous IDs, incomplete
scans, or unsupported dependency text, open the selected row to see the source.
From **Dependencies**, choose **Used by** to find rows in the same table
whose authored **Depends on** list names the selected unique ID. References
outside the active filter can appear. Unsupported lists are disclosed and
the original rows can be opened in source. **Depends** returns to the
selected row’s outgoing references.
**Back to rows** restores the filter, page, and selected row.
Captions can be shortened, and the inspector reports incomplete or ambiguous
results. The scan requires a single-link regular file. **Default plan file** opens
the source document, including content outside the projection. Readiness,
acceptance, and scheduling remain unavailable here.

In the registered workspace Reader, click a local PNG image label in
**Rendered** view, or select it with **Next local link** and **Open local
link**. The image preview shows the authored alt text, filename, and pixel
dimensions. Use **Back to document** or Escape to return to the same Markdown
snapshot. **Source** retains the original image syntax.

Images are snapshots. **Reload image** reads and validates the current file
again. The registered workspace's watcher flags changes to the open image
independently of the Markdown document when it can watch the file. The reader
supports single-frame PNG up to 4 MiB encoded, 4096 pixels per side, and
4,194,304 pixels total. Other formats, animated PNG, remote URLs, unsafe
paths, and images that fail validation display an explanation.

In the document reader, **Outline** lists the headings and table rows authored
in the current Markdown snapshot. The view button cycles through **All
entries**, **Headings**, and **Tables**. The text filter works within the
current view, for example to find a contract heading, plan increment or
evidence row. Choose a row with Up and Down, then Enter, or click it, to open
the corresponding **Source** section. **Document** returns to the reader,
and **Back to console** closes it. Duplicate labels retain their separate
source locations. Compact labels may be shortened. The filter scans up to the first 1,024
UTF-8 bytes per entry, and the outline marks results incomplete if this clips
searchable text. The complete row remains available in Source, and related Markdown links remain available in Formatted
view. Canonical status is unavailable in this authored view. The workspace
does not run the plant linters to compute acceptance, readiness, dependencies,
or an increment schedule.

Choose **Tables** to browse the open Markdown document one authored table
row at a time. **Prev table** and **Next table** switch tables. **Prev row**
reaches the column headers from the first data row. **Source row** opens
the selected row at its original byte offset, and **Document** returns to the
previous view. The scan requires a versioned single-link source file, reads
up to 4 MiB, and reports incomplete results when extraction reaches a limit.

The outline has a 2,048-entry limit and requires the complete, lossless
formatted snapshot. Documents over 4 MiB open directly as paged **Source**. The reader also
uses paging when malformed text prevents a complete snapshot.
Use **Previous chunk**, **Next chunk**, or enter a one-based byte number and
choose **Go to byte**. Each page reports the range from the original file.
Forward and backward paging keep valid UTF-8 characters intact. Recent
windows retain their exact boundaries when you navigate back and forward. The reader
labels malformed text and displays replacement characters.

Paged Source reads a bounded chunk from the same file version on each
request. If that version changes, the last loaded chunk remains visible and
the reader asks you to reopen the document. Whole-document formatting and
outline are unavailable for paged Source. A local link with an unverified
heading opens the destination's first chunk and discloses that the heading
was unavailable. Project search still reports incomplete scans when it
reaches its bounded per-document or Project budget.

### Read-only project collections

In the registered workspace, the inspector follows the selected console's
CYPRESS project. To use the same lists in the read-only trial, set
`CYPRESS_DYNAMIC_READONLY_INSPECTOR=1` alongside the reader settings below.

- **Overview** shows the recorded seed version and opens the authored graph index.
- **Specifications** and **Decisions** read recorded identifiers, titles, and
  frontmatter status for the current page. Each page contains at most eight
  records. Captions reflect the last read. The selected row tooltip includes
  its project-relative path. Use Refresh to reread the page, or open the
  original Markdown for older or ambiguous metadata.
- Select a specification and choose **Contracts** for its authored **Contract**
  headings under **4. Functional contracts** and **Failure** headings under
  **7. Failure modes**. Hover for first-line previews of explicit Given, When,
  Then, and Check fields. Enter opens the exact source heading, where the full
  text and any repeated fields remain visible. Missing Check fields are left
  unassigned. The scan covers up to 4 MiB and lists up to 1,024 entries.
  **Specs** restores the filter, page, and selected specification.
- Select an authored contract and choose **Covers** to find rows that name
  its exact slug in a comma-separated Covers list under **10. Test design**
  or **10. Test mapping**. The inspector previews the recorded test text and
  status. Cells with unsupported syntax remain available in the test-design
  source. Enter opens the exact source row. **Contracts** returns to the
  selected contract. The scan covers up to 4 MiB and lists up to 1,024
  matching rows.
- From a specification’s **Contracts** view, choose **Values** to browse
  authored Value, Kind, and Where cells under **Declared values**, plus
  headings, tables, and fenced source under **6. Data shapes**. Hover to
  preview the original text. Enter opens the exact source position. The
  scan covers up to 4 MiB and lists up to 2,048 entries. **Contracts**
  returns to the contract list for the same specification.
- Select a specification and choose **Criteria** to navigate authored AC-numbered
  items in **9. Acceptance criteria** and source rows and headings in **10. Test
  design** or **10. Test mapping**. Hover to preview the original Markdown,
  including checkbox marks and table cells. Enter opens the exact source position.
  The scan covers up to 4 MiB and lists up to 1,024 entries. **All specs** restores
  the filter, page, and selected specification.
- From a specification’s **Criteria** view, choose **Related** to inspect
  the authored relationship fields in **0. Metadata**. Enter opens the exact
  source entry. An inline local Markdown link can open its version-checked
  target. Reference-style links and other references remain in the specification source. The scan covers
  up to 4 MiB and lists up to 128 entries. **Criteria** returns to the
  acceptance and test-design view for the same specification.
- Select a decision and choose **Record** to open its authored **Context**,
  **Decision**, **Consequences**, and **Status** sections. Each heading opens
  the exact position in the version-checked source. The scan covers up to
  256 KiB and 48 headings. **All decisions** restores the original
  page and selection.
- Select a decision and choose **References** to inspect top-level **References**,
  **Related**, and **Amendment** sections. Open a row to see its original
  Markdown. Explicit local Markdown links and inline-code `docs/…/*.md` paths
  in reference sections can open a version-checked linked file. Reference prose,
  fragments, external destinations, and unavailable files remain in the decision
  source. The projection scans at most 256 KiB and lists up to 48 authored
  entries. **All decisions** restores the filter, page, and selected row.
- **Knowledge graph** shows identifiers, kinds, recorded statuses, owned facts,
  and direct relationships from authored Markdown in `docs/graph/nodes`.
  Open a node or an available relationship target to read the original record.
  **Relationships** focuses the selected node and groups its direct authored
  branches by field. **All nodes** returns to the catalog. In the catalog,
  **Filter** narrows the loaded snapshot by recorded node label or source path.
  Unresolved and ambiguous targets stay visible without an open action.
  The view reads bounded flat frontmatter from up to 512 project node records
  and leaves unsupported summaries and reference files openable as raw Markdown.
  Relationship targets reflect the last completed identity scan of the
  project's direct authored nodes. A detected catalog change clears the
  relationship list while the new scan runs. Opening a target revalidates the
  individual source and destination files.
- **Verification** opens the authored verification runbook. Choose **Gates**
  to browse its gate rows. The row tooltip shows the recorded Gate, Command,
  Expected outcome, and Trusted since fields. Enter opens the exact authored
  row, including any additional columns. The scan covers up to 256 KiB and
  lists up to 128 rows from a single supported table in the **Gates** section.
  Choose **Records** to browse the runbook’s authored **Per-increment records**
  headings, prose, lists, tables, and fenced block anchors. First-line previews
  link to their exact source. The scan covers up to 4 MiB and 2,048 entries.
  **Runbook** returns to the original record. **Evaluations** lists authored
  evaluation documents. These views leave commands and tests inactive.
- **Recorded evidence** lists read-only `docs/graph/plans/<unit>/evidence.jsonl`
  ledgers for direct unit directories in the selected plant. Open a ledger to
  read the recorded command, result, author, timestamp, inputs, environment,
  freshness duration, external flag, and ID. **Source** shows the current raw
  JSONL chunk, including lines with unfamiliar fields or malformed JSON.
  Choose **Records** in the inspector to browse up to 2,048 physical
  JSONL lines from the first 1 MiB. Previews show the recorded ID, command,
  result, author, timestamp and optional `behavioral-test:v1` execution proof.
  Older records can omit proof. Unfamiliar or malformed lines retain source
  links. Enter opens exact version-checked raw JSONL at the selected line.
  The reader reports partial records and invalid text. **Refresh** rechecks
  the last discovery scan for changes inside unit directories. These are
  recorded values. The workspace does not run commands or evaluate freshness,
  acceptance, or readiness.
- **Recorded batch rows** lists exact `docs/graph/plans/<unit>/batch-record.txt`
  files for direct plan units. Choose **Rows** to browse the authored lines,
  including comments, duplicates, and unrecognized record kinds. The view scans
  up to 1 MiB and lists up to 2,048 nonblank lines. Enter opens version-checked
  raw source at the selected line, and **All records** returns to the list.
  Use **Refresh** to recheck discovery and in-place edits. Recorded paths,
  hashes, commands, and verdicts are displayed as text.
- **Cycle readiness** lists the same plan units. Choose **Readiness** to run
  the seed's data-only cycle export (SPEC-0027) for the selected unit and read
  its result. It needs a system Python 3.10 or newer on `PATH`; with none the
  view says "Readiness unavailable" and shows nothing else. The export is the
  seed's own `tools/cycle-export.py`, embedded in the binary with the two seed
  files it loads and written to a fresh private temporary directory for each
  run, never taken from the plant. It runs in isolated mode (`-I -X utf8 -B`)
  with an empty environment, no stdin, a 10-second deadline, at most 256 KiB of
  output, and is killed on a timeout, an overrun or a change of selection. It
  reads under the plant root without following links and writes nothing; the
  workspace checks the plan and batch record are unchanged when it finishes.
  Rows show each increment's phase and the hold condition `cycle.py` records
  (conditions 1 to 3), RED-file hash states, tip failures, unruled and
  unattributed questions and tests recorded as not run. Bounded details
  include design, challenge and resolution markers, recorded test names and
  reviewer and security verdicts with spawn IDs and causes. Reduced exports
  can provide counts only, including how many RED files differ. The export
  omits the reviewed revision, so a recorded verdict cannot establish
  acceptance of the current revision. **A row without a hold
  says "No hold recorded here · not a readiness result."** The first row names
  every status the export does not compute (landed, ready, in flight, waits,
  expected RED, design readiness, acceptance, usage: they need git or the
  plant's specs), and each has its own **Unavailable** row with the export's
  reason. A refused unit, a timeout, an oversized or malformed result, a
  truncated export and a result made stale by an edit during the run are each
  labelled in words. Tooltip detail is dropped when you page away, as in other
  versioned lists.
- **Recorded usage** lists authored **Session metrics** headings from the
  first 512 KiB of `docs/graph/changelog.md`, up to 160 headings. Open a row
  to read the changelog in **Source** beginning at that heading. The inspector
  reports a missing changelog, an empty heading list, or an incomplete scan.
  Rows show line numbers from the last scan. Use **Refresh** to recheck
  in-place edits. Opening the root changelog requires a single-link regular
  file. Canonical usage interpretation remains unavailable.
- **Sessions** opens authored handoff Markdown under `docs/graph/plans/sessions/`.
  Select a record and choose **Handoff** to navigate its top-level second-
  and third-level headings in document order. Enter opens the exact source
  position. The outline scans up to 256 KiB and lists up to 128 headings.
  **All sessions** restores the filter, page, and selected record.
  The shipped blank session form remains accessible through **All documents**.
- Select an **API**, **Architecture**, **Data**, or **Evaluations** document
  and choose **Structure** to browse its authored headings, list items,
  tables, and fenced examples. First-line previews link to exact source positions.
  The scan covers up to 4 MiB and 1,024 entries. The return button restores
  the collection page and selection.
- **API**, **Data**, and **Runbooks** list the corresponding graph collections,
  alongside Specifications, Development, Decisions, Design, Architecture,
  and Knowledge graph.

Lists show up to eight records per page and report incomplete enumeration.
In engineering collections such as **Specifications**, **Decisions** and
**Sessions**, enter part of a relative path and choose **Filter by path** or
press Enter. The filter is case-insensitive and covers all rows in the
loaded collection across pages. It matches paths. Use **Search project**
to find document text. Submit an empty filter to return to the original
page, or use **Refresh** to reload the collection. An incomplete listing
stays marked incomplete when filtered. Opening a result in the compact
Reader keeps the filter when you reopen the same console's inspector.

**All documents** scans on demand in directory traversal order. Use **Next**
or **Continue** to scan farther, including past 2,000 documents. **Previous**
visits up to four retained earlier pages. Use **Refresh** to return to the
start or after the inspector reports a changed scan. Opening a document in a
compact window keeps the current page and scan position when you return to
the same project's Inspector. Rows show the last scan and are checked again
when opened. Changes in folders already passed can
require a refresh. Unreadable folders and paths beyond the supported depth
are reported as incomplete.
On a page reached by Ctrl+Shift+E, Tab goes from the section to **Refresh**, the
filter, the list, the paging buttons and the buttons below them, and wraps. Tab to
the list and press Enter on a record, or double-click it, to open the reader. Collections, search and document links stay inside
the selected plant. Nested folders with their own seed stamp and complete seed
checkouts are outside its scope. Development documents include all Markdown under
`docs/graph/plans/`, including nested session records and forms. Readiness,
test outcomes and acceptance are outside these collection views.

In the registered workspace, live notices follow the selected project,
its active collection and the open document. Notifications are coalesced and
cover the watched directories and file, with bounded parent-directory
coverage. Unwatched descendant edits and missed notifications may require
**Refresh** in the project inspector. This checks registered project metadata
and reloads the selected collection. A changed document keeps its previous
snapshot visible and disables source navigation. Use **Refresh** in the
reader to open the current version. A failed refresh leaves the previous
snapshot visible. Neither action runs a project command.

Choose **Search project** and use **Search in** to select All Markdown,
Specifications, Decisions, Development plans, or Sessions. Enter a literal
case-sensitive query and press **Enter**. Changing scope clears the old
results and keeps the query for resubmission. Reopening Search project selects
the kept query: typing replaces it, an arrow key keeps it. Results show the file and
its source byte offset. Open a result
to start in Source at the verified match. **Rendered** switches to the
readable document view. Editing the query or switching consoles cancels the
previous search. An incomplete result means the bounded search could not
inspect everything.

In the rendered reader, click a project-relative Markdown link or a heading
anchor to follow it within the current plant. When local links are available,
**Next local link** selects one and **Open local link** follows it. Both
controls are reachable by keyboard. External links and the raw Source view
are inert.

After following a local link, use **Back** and **Forward** to revisit document
locations in the current Reader. The trail holds up to 12 locations and
rechecks the recorded file version on each return. An unavailable location is
skipped while the current snapshot stays visible. Opening a separate record
or switching consoles starts a new trail.

After switching consoles or choosing **Back to console**, use **Resume
Reader** beside that console's project name in the inspector. It reopens
that console's last document at the saved cursor position or Source chunk
and rechecks the recorded file version. If the file changed or is no longer
available, open it from its collection to read the current version. The
workspace holds up to 32 recent locations in memory and clears them when
you quit. Switching consoles alone leaves the Reader closed and performs
no resume read.

Choose **Find**, enter literal case-sensitive text, and press Enter to
highlight a match in the current Reader view. **Prev** and **Next** wrap;
Shift+Enter moves to the previous match. In paged Source, the search covers
the current chunk and reapplies the query when you open another chunk.
For paged Markdown, click **This chunk** to switch to **Whole source**.
The whole-source search reads the open file version in the background,
scans up to 32 MiB and retains up to 64 matches. It reports when the scan
is limited and rechecks the match before opening its Source chunk.

### Rendered Markdown

Rendered Markdown uses `pulldown-cmark` 0.13.6 (MIT) without its default
features. Click a link label to jump to a heading or open a relative Markdown
document within the active plant. Links can target explicit heading IDs or IDs
generated from heading text. The reader opens documents read-only with
no-symlink path checks, and leaves the current document open if a link is
unavailable. The reader displays a snapshot. Reopen a document to check for
changes.

The Source view, printed destination text, whitespace, external URLs, and
image references are inert. Native text selection and copy remain available.
Clear any selection before clicking a link. Links currently require a mouse
click and are not exposed as link controls to screen readers. A pane click
returns keyboard input to that terminal.

Search and source buffers are bounded. Links to files larger than 4 MiB open
an excerpt, which may omit the requested heading. Full accessibility remains
unverified.

## Trial modes and fixtures

These modes need explicit flags or environment variables and use synthetic
projects or an explicitly named plant. They exist to exercise the interface and
the read-only reader; the no-argument workspace uses none of them.

Set `CYPRESS_DYNAMIC_REGISTRATION_FIXTURE=1` and launch with `--dynamic-layout`
to exercise the form without read or process access to the entered path. The fixture accepts any absolute
folder path, shows a sample registered directory, and simulates a failure for
executables other than `/bin/sh`. Reader and inspector opt-in runs continue to
use the disposable **Synthetic Alpha** and **Synthetic Beta** chooser. Those
private temporary directories act as both cwd and HOME for their synthetic
shells. The launcher removes its empty directories on exit and retains any
trial files you create. Run `-- --dynamic-layout-self-check` to verify the two
physical synthetic working directories and the parent environment.

### Synthetic project inspector

Set `CYPRESS_DYNAMIC_INSPECTOR_FIXTURE=1` and launch `--dynamic-layout`.
The inspector follows the selected synthetic console's project. Overview,
engineering records, evidence and handoff, architecture and operations, and
knowledge and discovery show fixture navigation. The Sessions fixture spans
two pages, API is empty, Data is unavailable, and Evaluations is incomplete. Alpha and Beta remember
their own selected section within the trial.

Use the sidebar button or **Control+Shift+F9** to show or hide the sidebar. In a
narrow window it covers the work area on demand. Up and Down move through
sections, and Escape closes it and restores the terminal or covered reader. The fixture can run
alongside the synthetic reader. It does not open plants or infer readiness or
acceptance.

### Synthetic console reader

Set `CYPRESS_DYNAMIC_READER_FIXTURE=1` and launch `--dynamic-layout`.
Start either synthetic console and print `ADR-034`, `SPEC-0007`,
`SPEC-0007/PROJECT_IDENTITY`, `subsystem.fixture`, or
`plans/grill/increment-02-fixture.md` in the disposable shell. Click the
identifier, or press **Control+Shift+F8** to open **Terminal references**.
The toolbar button also opens the picker. Use Up and Down to select a
visible reference and Enter to open its synthetic record.
Scroll to the end, switch to **Source**, then choose **Back to console** or
press **Escape** to resume terminal input.

Below 1,000 logical pixels the reader fills the work area while the console
continues running. With two consoles open, use **Next console** during the
two-second loading state to verify that the previous console's result stays
closed. This fixture uses synthetic records and does not read or register
real plants.

### Read-only plant records in the dynamic layout

Build with `--plant-links`, set `CYPRESS_DYNAMIC_READONLY_READER=1`, and
provide both `CYPRESS_READONLY_PLANT_CASA` and `CYPRESS_READONLY_PLANT_QUICK`
as explicit plant paths. Launch `--dynamic-layout`. The console chooser maps
Synthetic Alpha to the first path and Synthetic Beta to the second. Each
shell still starts with its working, home and temporary directories in a
disposable shell root. Startup checks that the system temporary base is
outside both registered plants and creates private scratch directories there.
Interactive shell commands run with the launching user's filesystem
permissions. The directory checks are pathname-based and assume the
directories are not concurrently relocated or replaced.

Click a visible reference or use **Terminal references**. The picker lists
up to 32 distinct supported tokens from the selected console. Reopen it if
output changed and the token is no longer visible. It recognizes established
ADR and specification identifiers, a qualified contract such as
`SPEC-0007/DOC_SCOPE`, ordinary dotted node identifiers such as
`subsystem.audit`, and exact plan paths such as `plans/grill.md` or
`docs/graph/plans/grill/increment-01-description.md`.

Qualified contracts look for authored Contract or Failure headings in the
named specification. Node identifiers address matching filenames within
`docs/graph/nodes`. Both surfaces label their results as candidates. Exact
plan paths open their document within the same project. Bare contract
slugs and increment numbers carry too little scope for this picker.

When sources are ambiguous or a bounded lookup could not establish
uniqueness, use Up and Down in the reader to inspect the available
candidates and Enter to open one. Incomplete searches are labeled.
Changing consoles or closing the reader discards obsolete results.
This mode reads plant metadata and document source and disables fixture
capture.

### Optional plant-link check

The optional `plant-link-check` feature enables a main-thread experiment that
reads the explicitly supplied `CYPRESS_READONLY_PLANT_CASA` and
`CYPRESS_READONLY_PLANT_QUICK` directories. With both variables set to the
desired plant paths, invoke:

```sh
workspace/scripts/dev.sh --use-local --component terminal --plant-links \
  --cmake-dir "$PWD/workspace/.build/extract/cmake-4.1.3-macos-universal/CMake.app/Contents/bin" \
  run -- --plant-link-check
```

It opens disposable shells in the system temporary
directory, extracts a token from actual PTY output and looks it up in each
plant without writing or executing plant files. The same optional feature also
offers `--interactive-plant-link-check`: its temporary-directory shells are
explicitly associated with the two supplied plants for read-only lookup. A
clicked token searches its associated plant and opens an unambiguous
identifier-matching record in a scrollable formatted reader with a Source
toggle. ADR and specification lookups first inspect their respective owner
collections. Incomplete or ambiguous ownership is identified rather than
silently resolved, and an explicitly chosen occurrence opens the full bounded
document. This
is an experiment, not production project registration or a complete reader.

Without that interactive mode, printing `ADR-034` in a disposable shell
allows a click on that token to show a simulated decision for its fixture
project.

### Diagnostic captures

In synthetic modes, optional visual diagnostics require
`CYPRESS_TERMINAL_FIXTURE_CAPTURE_DIR` to name an existing, absolute directory
with no symlink components. F12 writes a new owner-only capture there.
Captures can contain terminal and document text. Both read-only plant reader
modes disable fixture capture.

## Accessibility

The registered workspace on macOS attaches the experimental AccessKit adapter
by default. Use `-- --dynamic-layout-accessibility` to attach it in a dynamic trial. The terminal binary links `fltk-accesskit`
0.2.1 and `accesskit` 0.21.1. On macOS, the trial also uses the pinned
`accesskit_macos` 0.22.2 and Objective-C bindings to synchronize AppKit key
window state with AccessKit during FLTK event processing. The adapter attaches
on the UI thread after FLTK creates the native window and content view. Focus
and accessibility behavior before that first attachment remain unverified.
The command-line mode enables the adapter without a separate Cargo feature.

On macOS arm64, native AX queries exposed the named toolbar and project chooser
buttons, disabled controls, and status text. `AXPress` exercised opening and
canceling the chooser, creating Alpha, splitting to Beta, switching consoles,
and zooming and restoring. The chooser and toolbar were removed from the tree
when hidden. A keyboard probe used Space to cancel the chooser and then reopen
it on the restored control. Native `AXFocused` followed the chooser, its opener,
and the Alpha button after an AX focus request. The focused state cleared and
returned when two isolated trial processes exchanged key-window status.
VoiceOver and other platforms remain unverified.

Each visible console has a stable, named AccessKit Terminal node. macOS maps
these nodes to AX text areas. The nodes report console selection, input focus,
and shell status. The chooser and zoom omit inaccessible consoles from the
tree. In the native probe, AX focus directed keyboard input to each synthetic
shell independently. On macOS, use **Review terminal screen** or **Control+Shift+F7** in the
selected terminal to open a read-only accessibility snapshot. The snapshot
includes displayed scrollback when that is on screen, redacts terminal cells
marked hidden, and exposes the visible caret or text selection. It covers up
to 96 rows, 256 columns and 48 KiB of text. Refresh is explicit. While the
review is open, keyboard input stays out of the terminal. **Escape** or
**Back to console** discards the snapshot. Output does not cause automatic
text announcements. Spoken VoiceOver use remains unverified.

The accessibility mode exposes the reader's full heading, status, static
text, and named **Source**, **Rendered**, and **Back to console** controls.
Long records expose up to 4,096 UTF-8 bytes at a time. **Previous text
section** and **Next text section** move the reader to the corresponding
part of its current snapshot. VoiceOver speech and other platforms remain
unverified.
