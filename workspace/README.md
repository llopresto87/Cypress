<div align="center">

<img src="../docs/assets/logo/cypress.svg" alt="The CYPRESS logo: a light green A-shaped tree mark on a dark rounded square." width="96" height="96">

# CYPRESS Workspace

**Terminals for your coding agents, with each project's specifications, decisions and runbooks open beside them, in one native window.**

[![desktop app build](https://img.shields.io/github/actions/workflow/status/llopresto87/Cypress/workspace-native.yml?branch=main&label=desktop%20app%20build)](https://github.com/llopresto87/Cypress/actions/workflows/workspace-native.yml)
[![status: alpha](https://img.shields.io/badge/status-alpha-orange)](#trust-and-limits)
[![license: MIT, with exceptions](https://img.shields.io/badge/license-MIT%20(with%20exceptions)-blue)](#trust-and-limits)

[Run it](#run-it) · [What it does](#what-it-does) · [Workflows](#two-workflows) · [How it is built](#how-it-is-built) · [What it needs](#what-it-needs) · [Trust and limits](#trust-and-limits) · [Build from source](#build-and-develop)

</div>

It is for people who run coding agents in [CYPRESS](../README.md) projects. CYPRESS keeps a project's specifications, decisions and runbooks as documents in the repository, and this window puts them beside the agent that is working on the code. Run Claude Code, OpenCode, Codex, Prime Agent or a plain shell in up to 64 panes. In a local project console, a printed `SPEC-0004` or a file path opens in a document inspector when you click it. A project without CYPRESS still gets terminals and session resume, with no project records in the sidebar.

![The CYPRESS Workspace in the Dark theme: a sidebar listing a project's specifications, a project console and a plain terminal side by side, and the document inspector showing a rendered specification with its table.](../docs/assets/workspace/hero-dark.webp)

On the left are the project's specifications. In the middle, a project console shows a test run next to a plain terminal. On the right, the inspector shows `SPEC-0001` rendered, with its table. Printed spec identifiers in the console are underlined, and a click on one opens it in the inspector. The project is a synthetic demo.

> **Status: alpha (`0.1.0`).** Most of the verification recorded so far is on Linux and Apple Silicon macOS. No interactive Windows desktop run is recorded yet, and CI has run the `.cmd` launcher only with `--help`; its no-argument start and a desktop double-click have not been run. What is still owed is listed in the [implementation record](../docs/plans/workspace-implementation.md). The binaries are not signed or notarized. `bin/BUILT-FROM.txt` names the source commit each binary was built from.

The Workspace is optional: CYPRESS works from your agent's own terminal without it. A *pane* is one tile in the window. A *project console* is a pane started in a project folder, where you run your agent. A *plain terminal* is a pane with only a shell and no project. CYPRESS calls a project that has it installed a plant.

## Run it

The repository carries a built binary for each platform, so there is nothing to install. On Linux you need a Wayland or X11 desktop session with the pango, cairo and xkbcommon libraries that a desktop install already has (Debian 12 or Ubuntu 24.04 or newer); [What it needs](#what-it-needs) has the rest.

```sh
git clone https://github.com/llopresto87/Cypress
cd Cypress
workspace/cypress-workspace
```

On macOS the command is the same. On Windows, run `workspace\cypress-workspace.cmd` or double-click `workspace\bin\windows-x86_64\cypress-workspace.exe`.

The launcher picks `workspace/bin/<os>-<cpu>/`, checks the binary's recorded SHA-256 and starts it. On a checksum mismatch it refuses to run the binary; the check is skipped when neither `sha256sum` nor `shasum` is installed. When your platform's binary is missing, it says so, names the folder it looked in and points to [DEVELOPMENT.md](DEVELOPMENT.md) for building one. To update, `git pull` and start it again.

A first run:

1. A window opens with a top bar and no panes. Press **Ctrl+Shift+T**, or the terminal button on the top bar, to open a terminal in your home folder. It runs your `SHELL`: zsh by default on macOS, bash on Linux, PowerShell on Windows.
2. Type a command. The pane header shows a status dot, a title you can rename with **F2**, and buttons to split, minimize, zoom and close. The **…** menu of a plain terminal has **Restart terminal**: after a confirmation it ends the shell and starts a new one in the same pane, in the folder the old shell was in, so the arrangement, the pane's title and its size stay as they were.
3. Press **Ctrl+Shift+P**, choose **Open project directory...**, pick a folder and press **Open** on that folder's row in the list. A project console starts in the folder. If the folder holds a CYPRESS install (see [the install steps](../README.md#try-it)), the sidebar lists its specifications, decisions and runbooks, and a printed `ADR-0024` or a file path opens in the inspector when you click it in the console.

![The Projects panel open over the workspace, listing three registered projects, one pinned and two recent, with a shell selector and an Open button each.](../docs/assets/workspace/projects-dark.webp)

A folder without a CYPRESS install still opens as a project console, and its sidebar shows no project records until the install and growth pass have run. The screenshots use a synthetic demo project that is not shipped.

## What it does

### Terminals bound to a project folder

A project console starts in its project folder and runs the program stored for that project: Claude Code, OpenCode, Codex, Prime Agent or your shell. Another executable can be launched once from the launch card; it is not saved. A plain terminal runs your `SHELL` in your home folder and belongs to no project, so it reads no documents and detects no references. Every pane has the same controls: split right or below (**Ctrl+Shift+H** splits below; **Ctrl+Shift+V** splits right, except on Linux, where it pastes and Split right is in the pane's Split and move menu), drag its header to dock it beside another pane, zoom it, or minimize it to the dock in the status bar (**Ctrl+Shift+D**) while its session keeps running. The Arrange bar (**Ctrl+Shift+F6**) reorders panes from the keyboard, and the layout, up to 64 panes, is saved. A window holds up to nine workspaces, each its own arrangement of panes, and switches between them like virtual desktops (**Ctrl+Shift+1** to **9**, or the chips in the top bar); the terminals of the hidden ones keep running.

![Four panes in a grid with the sidebar collapsed to its icon rail: two project consoles and two plain terminals.](../docs/assets/workspace/panes-dark.webp)

Four panes with the sidebar collapsed.

### Copy and paste

Drag to select text or double-click a word. Right-click inside the terminal
(Control-click also works on macOS) for **Copy** and **Paste**. Hold Shift to
get the terminal menu when the running program handles mouse clicks. In text
fields the menu also offers Cut, Delete and Select All where allowed.

Use **Command+C** and **Command+V** on macOS, **Ctrl+Shift+C** and
**Shift+Insert** on Linux and Windows; on Linux **Ctrl+Shift+V** pastes too,
while on Windows it splits the pane. **Ctrl+C** still interrupts a command.
A paste with line breaks asks for confirmation only while the multiline-paste
warning (Settings › Behaviour) is on, which it is not by default, and never
when the program has enabled bracketed paste.

### Open an SSH folder

1. Set up your system OpenSSH client first. Verify the host key independently and make sure the remote account accepts your public key. The matching private key must be usable without a prompt, for example through your SSH agent. Use a trusted SSH config alias for a custom port or identity.
2. In **Projects** (**Ctrl+Shift+P**) or **Bookmarks** (**Ctrl+Shift+B**), choose **Add SSH…**. Enter a destination such as `dev@build-box` and an absolute remote folder such as `/srv/orchard`. Choose **Shell** or a program installed on the remote host. **Save** records the folder without connecting.
3. Choose **Open** to start a terminal there. The remote login shell must understand POSIX shell commands. Remote files stay on the host and are unavailable to the document inspector. If connection or folder access fails, correct the problem and choose **Start console** to retry.

Restored panes wait for **Start console**. With **Resume coding sessions when starting a restored pane** enabled, a remote Claude Code, OpenCode, Codex or Prime Agent pane asks that agent for the **latest session in the folder**. That can differ from the last conversation you saw. If several panes share the same destination, folder and agent across workspaces, each starts fresh. **Open** from a list always starts fresh.

Choose **tmux** or **GNU Screen** explicitly to rejoin a surviving terminal session on restore. With resume off, each restored pane starts fresh. A missing program or failed resume leaves you in a new remote shell in the saved folder.

### The project's documents next to the terminal

The sidebar lists the project's collections: specifications, decisions, design notes, verification, runbooks and the rest of the graph. The inspector opens one document at a time as rendered Markdown, with a Source view, an outline, tables and find. The inspector only reads: it never writes to a project. When an agent prints `SPEC-0012`, an ADR identifier or the path of a project file, a plain click opens it. A click on a path works only for an existing regular file inside that project folder; paths outside it, through a symbolic link or into `.git` and `node_modules` never open. **Shift+click** opens the reference without sending the click to the program that printed it.

In **Recorded evidence**, look for the execution proof attached to a behavioral
test pass. **Cycle readiness** shows individual reviewer and security outcomes
when recorded. The export omits the reviewed revision, so these rows alone
cannot establish that the current change is accepted.

### Agent sessions that resume after the window closes

For local panes, the Workspace records which agent ran where. At most every five seconds the Workspace looks at the processes under each running local pane and notes which of the four supported tools is running, and which session it is using. It reads only process and session-record metadata, never conversation content. When you start a restored pane with **Start console**, the Workspace resumes that pane's own session with the tool's resume option, for example `claude --resume <id>`. Where two panes of the same tool share one folder and the records cannot tell them apart, the pane starts fresh instead of guessing. If the tool exits with an error within 45 seconds of a resume (for example because it no longer has that session), the pane becomes a plain terminal in the project folder and says so. The behaviour has a switch in **Settings**, on by default. The process checks were run on Linux; on Windows only executables named `claude.exe`, `opencode.exe`, `codex.exe` or `prime-agent.exe` are recognised. It was tested with stand-in programs and the tools' record formats as they exist today, not with the real tools resuming.

### Themes and colours

The interface has Dark, Light and High contrast themes. Six colours can be changed to any value you type: Background, Title bars, Outlines, Text, Accent and Link. Each row says what it changes, and the contrast of a choice is advisory, never a refusal. The terminal palette is a separate setting, so a light terminal can sit in a dark interface. Choosing a theme card shows that theme's own colours and clears your six custom ones, while the sun button keeps them. And `CYPRESS_WORKSPACE_RESET_COLORS=1` clears saved colours if a choice leaves the window unreadable.

### Low CPU use, and where it is not

On Linux the window draws on the CPU through Cairo and Pango, with no GPU path, and repaints only the rows that changed. On a Raspberry Pi 4 (a headless 1920x1080 virtual output), ordinary use stays cheap: typing, a log gaining a line a second, an idle window and a blinking cursor each use a few percent of one core or less. The heaviest output does not: a full-screen program redrawing every cell 30 times a second used about 75% of a core in the last measurement. **Power saving mode**, off by default, holds painting to a share of the UI thread and lowers the frame rate under such load. [DEVELOPMENT.md](DEVELOPMENT.md#cpu-bar) lists the measured rows and the ones that still miss the bar.

### Files dropped into a terminal

Dragging a file from your file manager onto a running terminal pane types its path at the prompt, quoted for the pane's shell and never run. It is how a screenshot goes to an agent: drop it, then press Enter yourself. A stopped pane, the sidebar and any open panel refuse the drop.

Every screenshot here shows the Dark theme. The same layout exists in a [Light](../docs/assets/workspace/light.webp) and a [High contrast](../docs/assets/workspace/high-contrast.webp) theme, and the links open screenshots. [The guide](experiments/terminal-stack/README.md) covers the full interface, every shortcut and every setting.

## Two workflows

**Read the spec an agent cites.** In a project console, ask the agent about a feature. When it prints `SPEC-0012` or `src/orchard/zones.py`, click the printed text. The inspector opens the specification rendered, or the file as paged source at its line, and **Back to console** returns the keyboard to the terminal. For a CYPRESS project this replaces a trip to the editor to check what the agent meant.

**Work in two projects and come back tomorrow.** Open both projects from **Ctrl+Shift+P**, start an agent in each console, minimize the one you are not using and close the window at the end of the day. The next day the panes come back stopped, in the same places, with the same titles, and the inspector still shows the last document you read in each project. Press **Start console** on each. With the resume switch on, which is the default, each pane tries to bring its own agent session back. That behaviour has been tested with stand-in programs, not yet with the real tools.

## How it is built

| Part | What it does |
|---|---|
| Window and drawing | FLTK 1.4 (through the fltk-rs 1.5 bindings), with Wayland first and X11 as the fallback on Linux, drawn on the CPU (through Cairo and Pango on Linux) |
| Terminal engine | `alacritty_terminal` keeps each screen's state, and a row-level painter redraws only what changed |
| Programs in panes | `portable-pty` starts the shell or the tool in a pseudo-terminal, with a bounded queue for its output |
| Document reader | Reads a project's Markdown through directory-relative handles, refuses symbolic links and reports a change in a file's identity or size |
| Preferences | One small `workspace.json` holds registered projects, bookmarks, layout, colours and settings |
| Session probe | One background thread, at most every five seconds, finds the supported tools under each pane |

The application is one process that owns the window. Each pane's shell or tool is a separate child process that the application starts in a pseudo-terminal. Output flows from the child through a bounded queue to the terminal engine and then to the painter, and keystrokes flow back the other way. The reader opens documents on its own path and never goes through a terminal. [DEVELOPMENT.md](DEVELOPMENT.md) describes each part, the benchmark suite and its budgets.

## What it needs

| Platform | Binary |
|---|---|
| Linux x86_64, aarch64 | `bin/linux-<cpu>/` |
| macOS Apple Silicon, Intel | `bin/macos-<cpu>/` |
| Windows x86_64 | `bin/windows-x86_64/` |

- Linux: Debian 12 or Ubuntu 24.04 or newer, with the pango, cairo, wayland-client and xkbcommon runtime libraries that a desktop install already carries. It uses Wayland first and falls back to X11 (`FLTK_BACKEND=x11` forces X11). Three X11 libraries that a minimal Wayland desktop may lack (Xinerama, Xcursor, Xfixes) are bundled under `bin/linux-<cpu>/lib` and used only when the host cannot resolve them. Performance was measured on a Raspberry Pi 4; no run of the committed binary there is recorded.
- macOS: the pinned build and package flow is checked on Apple Silicon.
- Windows: a GUI-subsystem program that opens no console window and links only Windows system DLLs.

Settings, bookmarks and the window layout are saved in `~/.cypress-workspace` (`%LOCALAPPDATA%\cypress-workspace` on Windows). On Unix the application refuses that folder unless only you can use it. Terminal contents are never saved, only the scrollback limit. Saved panes come back stopped and start only when you choose **Start console**. SSH panes use the system SSH client for network connections. Saving the first SSH row or pane upgrades `workspace.json` to version 9. Older builds refuse that file even after the last SSH entry is removed, so keep a pre-SSH backup if you plan to downgrade. To remove the Workspace, delete the clone and, if you want your settings gone, the folder above.

## Trust and limits

- Status: alpha. See the note under the title for what is verified where. The licence is MIT for the project's own source and files, and the committed binaries link third-party code under its own licences, listed in the notices below.
- The inspector reads documents and never writes to a project. Registering a folder reads directory metadata only and starts no process.
- CI rebuilds the binaries from `main`, never by hand, and commits them in one bot commit per refresh. `bin/BUILT-FROM.txt` records the source commit, the workflow run and each file's SHA-256, so a binary is older than the source whenever the source has changed since that commit. The SHA-256 detects corruption, not a hostile commit.
- Each `bin/<os>-<cpu>/NOTICES.md` inventories the Rust crates and bundled native code that its binary links statically, with the licence texts found for them. The inventory is generated from the locked dependency graph. It is not legal advice, and the project owner has not established whether redistribution is cleared. Regenerate it with `python3 -I workspace/scripts/notices.py` whenever a binary is replaced.
- Not done yet: accessibility work (an AccessKit adapter exists on macOS only, and VoiceOver use is unverified), and the Windows and macOS performance work. The record of what is checked where is in [DEVELOPMENT.md](DEVELOPMENT.md#platform-support).

## Build and develop

From the repository root, on Linux and other non-macOS hosts (macOS uses a pinned toolchain flow; see [DEVELOPMENT.md](DEVELOPMENT.md)):

```sh
workspace/scripts/dev.sh doctor            # what the local toolchain lacks
workspace/scripts/dev.sh --online check    # the first run fetches the locked crates
workspace/scripts/dev.sh run
```

`dev.sh run` builds and launches the application. While you change code, run only the tests of the modules you touched with `workspace/scripts/test-changed.sh`; [DEVELOPMENT.md](DEVELOPMENT.md#which-tests-to-run) says when to run the whole suite. The same file covers the toolchain, the pinned macOS build, the container builds for Linux and Windows, the benchmark suite and its budgets, and the CI. The Rust source is in [experiments/terminal-stack](experiments/terminal-stack/).

## More

- [The workspace guide](experiments/terminal-stack/README.md): window, shortcuts, appearance, terminal behaviour, files and settings, inspector and reader.
- [DEVELOPMENT.md](DEVELOPMENT.md): build, test, performance, packaging and CI.
- [The implementation record](../docs/plans/workspace-implementation.md): decisions, state and what is pending.
- [FIXTURE.md](FIXTURE.md): the separate Iced interface fixture of this crate, a simulated interface used by a design gate; it is not the application.
- [The CYPRESS README](../README.md).

Released under the [MIT License](../LICENSE). Whether redistributing the binaries' third-party code is cleared is unsettled; see [Trust and limits](#trust-and-limits).
