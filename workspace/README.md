# CYPRESS Workspace

<img src="../docs/assets/logo/cypress.svg" alt="The CYPRESS logo: a light green A-shaped tree mark on a dark rounded square." width="96" height="96">

A native desktop window of real terminals that knows which project each one belongs to. Run your coding agent or a plain shell in as many panes as you like, and read the project's own specifications, decisions and runbooks in a sidebar and a document inspector beside them, without leaving the window.

![The CYPRESS Workspace in the Dark theme: a sidebar listing a project's specifications, a project console and a plain terminal side by side, and the document inspector showing a rendered specification with its table.](../docs/assets/workspace/hero-dark.png)

> **Status: alpha (`0.1.0-alpha.1`).** Most of the verification recorded so far is on Linux and Apple Silicon macOS. Windows has been exercised only in part, and what is still owed is listed in the [implementation record](../docs/plans/workspace-implementation.md). The binaries are not signed or notarized.

It is optional. [CYPRESS](../README.md) works from your agent's own terminal with no window of this kind; the Workspace adds one place to see every session and the plant's documents at once.

## Run it

The repository carries a built binary for each platform, so there is nothing to install. After `git clone`:

```sh
workspace/cypress-workspace            # Linux and macOS
workspace\cypress-workspace.cmd        # Windows (or double-click bin\windows-x86_64\cypress-workspace.exe)
```

The launcher picks `workspace/bin/<os>-<cpu>/`, checks the binary's recorded SHA-256 and starts it. It says so when your platform's binary is missing.

First success, about a minute:

1. The window opens with no consoles. Press **Ctrl+Shift+T** (or the terminal button on the top bar). A terminal opens in your home folder, running bash (PowerShell on Windows).
2. Type a command. The pane header shows a status dot, a title you can rename with **F2**, and buttons to split, minimize, zoom and close.
3. Press **Ctrl+Shift+P**, choose **Open project directory...** and pick a folder, then press **Open** on its row. A project console starts in that folder. If the folder holds a CYPRESS install, the sidebar lists its specifications, decisions and runbooks, and a printed `ADR-0024` or a file path in the terminal opens in the inspector when you click it.

If the window does not open on Linux, check [What it needs](#what-it-needs).

## What you can do with it

| You want to | How |
|---|---|
| Keep several agent sessions in view | Any number of panes; split right or below (**Ctrl+Shift+V** / **H**), drag a pane header to dock it beside another, or open the Arrange bar (**Ctrl+Shift+F6**). Sessions keep running when a pane is minimized to the dock in the status bar (**Ctrl+Shift+D**). |
| Read a spec while the agent cites it | Click a printed identifier such as `SPEC-0012`, or the path of a project file, in a project console. It opens rendered in the document inspector, with a Source view, an outline, tables and find. **Shift+click** opens it without sending the click to the program. |
| Return to a folder later | **Bookmarks** (**Ctrl+Shift+B**) lists folders you opened a plain terminal in, with a pin and rename. |
| Work in several projects | Every project console has its own folder and harness (Claude Code, OpenCode or a shell). The inspector follows the selected console, so each project keeps its own last document. |
| Change the look | **Settings** (**Ctrl+Shift+S**): Dark, Light or High contrast, a separate terminal palette, any colour you type, text size 12 to 20 points, scrollback from off to 2,000 lines. The sun button on the top bar cycles the theme. |

![The Projects panel open over the workspace, listing three recent projects with a shell selector and an Open button each.](../docs/assets/workspace/projects-dark.png)

The same layout in the other two themes:

![The workspace in the Light theme.](../docs/assets/workspace/light.png)
![The workspace in the High contrast theme.](../docs/assets/workspace/high-contrast.png)

![Four panes arranged in a grid with the sidebar collapsed: two project consoles and two plain terminals.](../docs/assets/workspace/panes-dark.png)

The screenshots show a synthetic demo project, captured from a build of the current source on a private display. [The guide](experiments/terminal-stack/README.md) has the full interface, every shortcut and every setting.

## What it needs

| Platform | Binary | Notes |
|---|---|---|
| Linux x86_64, aarch64 | `bin/linux-<cpu>/` | Debian 12 or Ubuntu 24.04 or newer, with the desktop's pango, cairo, wayland-client and xkbcommon libraries. Wayland first, X11 as the fallback (`FLTK_BACKEND=x11` forces X11). The three X11 libraries a minimal Wayland desktop may lack (Xinerama, Xcursor, Xfixes) are bundled under `bin/linux-<cpu>/lib` and used only when the host cannot resolve them. Checked on a Raspberry Pi 4. |
| macOS Apple Silicon, Intel | `bin/macos-<cpu>/` | The pinned build and package flow is checked on Apple Silicon. |
| Windows x86_64 | `bin/windows-x86_64/` | A GUI-subsystem program that opens no console window; links only Windows system DLLs. |

It draws on the CPU through Cairo and Pango, so it needs no GPU. The application's own source contains no networking code.

Settings, bookmarks and the window layout are saved in one small `workspace.json` in `~/.cypress-workspace` (`%LOCALAPPDATA%\cypress-workspace` on Windows). On Unix the application refuses that folder unless only you can use it. Terminal contents are never saved, only the scrollback limit. Saved consoles come back as stopped panes and start only when you choose **Start console**.

## Trust and limits

- **Read-only toward your project.** The inspector reads documents; it never writes to a project. Registering a folder reads directory metadata only and starts no process.
- **Binaries are rebuilt by CI, not by hand.** CI rebuilds them from `main` and commits them in one bot commit per refresh. `bin/BUILT-FROM.txt` records the source commit, the workflow run and each file's SHA-256, so a binary is older than the source whenever the source has changed since that commit. The SHA-256 detects corruption, not a hostile commit.
- **Third-party notices.** Each `bin/<os>-<cpu>/NOTICES.md` lists the Rust crates and bundled native code that binary links statically, with the licence texts found for them. It is an inventory generated from the locked dependency graph, not legal advice, and whether redistribution is cleared is the owner's decision and has not been established. Regenerate it with `python3 -I workspace/scripts/notices.py` whenever a binary is replaced.
- **Not done yet:** accessibility work (an AccessKit adapter exists on macOS only, and VoiceOver use is unverified), and the Windows and macOS performance work. The record of what is checked where is in [DEVELOPMENT.md](DEVELOPMENT.md#platform-support).

## Build and develop

From the repository root:

```sh
workspace/scripts/dev.sh doctor            # what the local toolchain lacks
workspace/scripts/dev.sh --online check    # the first run fetches the locked crates
workspace/scripts/dev.sh test
workspace/scripts/dev.sh run
```

`dev.sh run` opens the registered workspace. [DEVELOPMENT.md](DEVELOPMENT.md) covers the toolchain, the pinned macOS build, the container builds for Linux and Windows, the benchmark suite and its budgets, and the CI. The Rust source is in [experiments/terminal-stack](experiments/terminal-stack/).

## More

- [The workspace guide](experiments/terminal-stack/README.md): window, shortcuts, appearance, terminal behaviour, files and settings, inspector and reader.
- [DEVELOPMENT.md](DEVELOPMENT.md): build, test, performance, packaging and CI.
- [The implementation record](../docs/plans/workspace-implementation.md): decisions, state and what is pending.
- [FIXTURE.md](FIXTURE.md): the separate Iced interface fixture of this crate, a simulated interface used by a design gate; it is not the application.
- [The CYPRESS README](../README.md).

Released under the [MIT License](../LICENSE).
