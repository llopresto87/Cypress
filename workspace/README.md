<div align="center">

<img src="../docs/assets/logo/cypress.svg" alt="The CYPRESS logo: a light green A-shaped tree mark on a dark rounded square." width="96" height="96">

# CYPRESS Workspace

**Terminals and a project's own documents in one native window.**

</div>

Each terminal in the window knows which project it belongs to. Run your coding agent or a plain shell in as many panes as you like. A sidebar and a document inspector show the project's specifications, decisions and runbooks beside them.

![The CYPRESS Workspace in the Dark theme: a sidebar listing a project's specifications, a project console and a plain terminal side by side, and the document inspector showing a rendered specification with its table.](../docs/assets/workspace/hero-dark.webp)

> **Status: alpha (`0.1.0-alpha.1`).** Most of the verification recorded so far is on Linux and Apple Silicon macOS. No interactive Windows desktop run is recorded yet, and the `.cmd` launcher has not been run on Windows. What is still owed is listed in the [implementation record](../docs/plans/workspace-implementation.md). The binaries are not signed or notarized.

The Workspace is optional. [CYPRESS](../README.md) works from your agent's own terminal without it. The window adds one place to see every session, along with the documents of each project that has CYPRESS installed (CYPRESS calls such a project a plant).

Three words recur below. A *pane* is one tile in the window. A *project console* is a pane started in a project folder, where you run your agent. A *plain terminal* is a pane with only a shell and no project.

## Run it

The repository carries a built binary for each platform, so there is nothing to install. From the root of the cloned repository (`cd Cypress`):

```sh
workspace/cypress-workspace            # Linux and macOS
workspace\cypress-workspace.cmd        # Windows (or double-click bin\windows-x86_64\cypress-workspace.exe)
```

The launcher picks `workspace/bin/<os>-<cpu>/`, checks the binary's recorded SHA-256 and starts it (the checksum is skipped when neither `sha256sum` nor `shasum` is installed). When your platform's binary is missing, it says so, names the folder it looked in and points to [DEVELOPMENT.md](DEVELOPMENT.md) for building one.

A first run:

1. The window opens with no panes. Press **Ctrl+Shift+T**, or the terminal button on the top bar, to open a terminal in your home folder. It runs your `SHELL`: bash by default, PowerShell on Windows.
2. Type a command. The pane header shows a status dot, a title you can rename with **F2**, and buttons to split, minimize, zoom and close.
3. Press **Ctrl+Shift+P**, choose **Open project directory...** and pick a folder, then press **Open** on its row. A project console starts in that folder. If the folder holds a CYPRESS install, the sidebar lists its specifications, decisions and runbooks. A printed `ADR-0024`, or a file path, opens in the inspector when you click it in the console.

![The Projects panel open over the workspace, listing three registered projects, one pinned and two recent, with a shell selector and an Open button each.](../docs/assets/workspace/projects-dark.webp)

A folder without a CYPRESS install still opens as a project console, and its sidebar stays empty until the install and growth pass from the [main README](../README.md) have run.

If the window does not open on Linux, check [What it needs](#what-it-needs).

## What you can do with it

| You want to | How |
|---|---|
| Keep several agent sessions in view | Any number of panes; split right or below (**Ctrl+Shift+V** / **H**), drag a pane header to dock it beside another, or open the Arrange bar (**Ctrl+Shift+F6**). Sessions keep running when a pane is minimized to the dock in the status bar (**Ctrl+Shift+D**). |
| Read a spec while the agent cites it | Click a printed identifier such as `SPEC-0012`, or the path of a project file, in a project console. It opens rendered in the document inspector, with a Source view, an outline, tables and find. **Shift+click** opens it without sending the click to the program. |
| Hand a file to an agent | Drag a file, such as a screenshot, from your file manager onto a running terminal pane. Its path is typed at the prompt, quoted for the shell and never run. |
| Return to a folder later | **Bookmarks** (**Ctrl+Shift+B**) lists folders you opened a plain terminal in, with a pin and rename. |
| Work in several projects | Every project console has its own folder and its own program (Claude Code, OpenCode, Codex, Prime Agent or a shell). The inspector follows the selected console, so each project keeps its own last document. |
| Pick up where an agent left off | A pane that was running Claude Code, OpenCode, Codex or Prime Agent when the window closed resumes that pane's own session when you press **Start console** on it the next time. |
| Change the look | **Settings** (**Ctrl+Shift+S**): Dark, Light or High contrast, a separate terminal palette, any colour you type, text size 12 to 20 points, scrollback from off to 2,000 lines. The sun button on the top bar cycles the theme. |

The same layout is available in a [Light](../docs/assets/workspace/light.webp) and a [High contrast](../docs/assets/workspace/high-contrast.webp) theme; open the links for screenshots.

![Four panes arranged in a grid with the sidebar collapsed: two project consoles and two plain terminals.](../docs/assets/workspace/panes-dark.webp)

The screenshots show a synthetic demo project, captured from a build of the current source on a private display. [The guide](experiments/terminal-stack/README.md) covers the full interface, every shortcut and every setting.

## What it needs

| Platform | Binary |
|---|---|
| Linux x86_64, aarch64 | `bin/linux-<cpu>/` |
| macOS Apple Silicon, Intel | `bin/macos-<cpu>/` |
| Windows x86_64 | `bin/windows-x86_64/` |

- Linux: Debian 12 or Ubuntu 24.04 or newer, with the pango, cairo, wayland-client and xkbcommon runtime libraries that a desktop install already carries. It uses Wayland first and falls back to X11 (`FLTK_BACKEND=x11` forces X11). Three X11 libraries that a minimal Wayland desktop may lack (Xinerama, Xcursor, Xfixes) are bundled under `bin/linux-<cpu>/lib` and used only when the host cannot resolve them. Source builds were measured on a Raspberry Pi 4; the committed binary has not been run there.
- macOS: the pinned build and package flow is checked on Apple Silicon.
- Windows: a GUI-subsystem program that opens no console window and links only Windows system DLLs.

It draws on the CPU through Cairo and Pango, so it needs no GPU. The application's own source contains no networking code (it uses only local Unix sockets between its own parts).

Settings, bookmarks and the window layout are saved in one small `workspace.json` in `~/.cypress-workspace` (`%LOCALAPPDATA%\cypress-workspace` on Windows). On Unix the application refuses that folder unless only you can use it. Terminal contents are never saved, only the scrollback limit. Saved panes come back stopped and start only when you choose **Start console**.

## Trust and limits

- The inspector reads documents and never writes to a project. Registering a folder reads directory metadata only and starts no process.
- CI rebuilds the binaries from `main`, never by hand, and commits them in one bot commit per refresh. `bin/BUILT-FROM.txt` records the source commit, the workflow run and each file's SHA-256, so a binary is older than the source whenever the source has changed since that commit. The SHA-256 detects corruption, not a hostile commit.
- Each `bin/<os>-<cpu>/NOTICES.md` inventories the Rust crates and bundled native code that its binary links statically, with the licence texts found for them. The inventory is generated from the locked dependency graph. It is not legal advice, and the project owner has not established whether redistribution is cleared. Regenerate it with `python3 -I workspace/scripts/notices.py` whenever a binary is replaced.
- Not done yet: accessibility work (an AccessKit adapter exists on macOS only, and VoiceOver use is unverified), and the Windows and macOS performance work. The record of what is checked where is in [DEVELOPMENT.md](DEVELOPMENT.md#platform-support).

## Build and develop

From the repository root, on Linux and other non-macOS hosts (macOS uses a pinned toolchain flow; see [DEVELOPMENT.md](DEVELOPMENT.md)):

```sh
workspace/scripts/dev.sh doctor            # what the local toolchain lacks
workspace/scripts/dev.sh --online check    # the first run fetches the locked crates
workspace/scripts/dev.sh test
workspace/scripts/dev.sh run
```

`dev.sh run` builds and launches the application. [DEVELOPMENT.md](DEVELOPMENT.md) covers the toolchain, the pinned macOS build, the container builds for Linux and Windows, the benchmark suite and its budgets, and the CI. The Rust source is in [experiments/terminal-stack](experiments/terminal-stack/).

## More

- [The workspace guide](experiments/terminal-stack/README.md): window, shortcuts, appearance, terminal behaviour, files and settings, inspector and reader.
- [DEVELOPMENT.md](DEVELOPMENT.md): build, test, performance, packaging and CI.
- [The implementation record](../docs/plans/workspace-implementation.md): decisions, state and what is pending.
- [FIXTURE.md](FIXTURE.md): the separate Iced interface fixture of this crate, a simulated interface used by a design gate; it is not the application.
- [The CYPRESS README](../README.md).

Released under the [MIT License](../LICENSE).
