# CYPRESS Workspace

The optional native application, `cypress-workspace`, is an experimental,
OS-agnostic build: one window of real terminals, each tied to a project folder or
to none, with the project's documents in a sidebar and a document inspector beside
them. The pinned, sandboxed build and package flow is checked on Apple Silicon
macOS; other hosts build with their system toolchain through the same `dev.sh`
entry point (Linux checked), and the Windows binary is cross-built in a
container. Platform parity gaps are listed in
[DEVELOPMENT.md](DEVELOPMENT.md#platform-support).

## Run it (no installation)

After `git clone`, run the committed binary for your machine:

```sh
workspace/cypress-workspace            # Linux and macOS
workspace\cypress-workspace.cmd        # Windows
```

The launcher picks `workspace/bin/<os>-<cpu>/`, checks the binary's recorded
SHA-256, and runs it; it says so when a platform's binary is missing. Committed
today: Linux x86_64 and aarch64 (Raspberry Pi 4 class), macOS Apple Silicon and
Intel, and Windows x86_64. The Linux binaries need Debian 12 or Ubuntu 24.04 or
newer with the desktop's own pango, cairo, wayland-client, xkbcommon and X11
libraries; they use Wayland first and fall back to X11, and they draw on the CPU
(there is no GPU path). They also link libXinerama, libXcursor and libXfixes,
which a minimal Wayland desktop may lack, so copies sit under
`bin/linux-<cpu>/lib` and the launcher uses them only when the host cannot
resolve a library. The Windows binary is a MinGW-w64 build that links only
Windows system DLLs and is a GUI-subsystem program, so it opens no console
window: double-click `bin\windows-x86_64\cypress-workspace.exe` (the `.cmd`
with no arguments starts it detached, after a brief console flash).

The binaries are not refreshed by hand. CI rebuilds them from `main` and commits
them in one bot commit per refresh, and `workspace/bin/BUILT-FROM.txt` records the
source commit, the workflow run and the SHA-256 of each; a binary is older than
the source whenever the source has changed since that commit (see
[Committed binaries](DEVELOPMENT.md#committed-binaries)). They are unsigned and
not notarized, and the SHA-256 beside each detects corruption, not a hostile
commit. Windows and macOS interactive use has been exercised only in part (the
checks still owed are listed in the implementation record). Build from source
with the contributor path below.

### Third-party notices

Each `workspace/bin/<os>-<cpu>/` directory has a `NOTICES.md` beside its binary.
It lists the Rust crates and bundled native code (FLTK, zlib, libpng, libjpeg,
the language runtimes) that binary statically links, with the license texts
found for them, and names the system libraries it only loads, which are not
redistributed here. These files are an inventory generated from the locked
dependency graph; they are not legal advice, and whether redistribution is
cleared is the owner's decision and has not been established. Regenerate them
with `python3 -I workspace/scripts/notices.py` whenever a binary is replaced.

## Build from source

From the repository root, use `workspace/scripts/dev.sh` with the local
toolchain and CMake paths described in [DEVELOPMENT.md](DEVELOPMENT.md).
Choose the `run` action with no application arguments to open the registered
workspace (native accessibility is attached on macOS only). Saved consoles return
as stopped panes and require an explicit start. Settings (the top bar, or
Ctrl+Shift+S) holds the interface theme (Dark, Light, High contrast), the
terminal palette and every colour, terminal text size and scrollback. See the
[native workspace guide](experiments/terminal-stack/README.md) for the interface,
the keyboard shortcuts, the files and settings the workspace saves, registration,
console use and trial modes.

## Iced interface fixture

Select `--component fixture` in the development helper to launch this separate
interface fixture. The rest of this page describes its simulated behavior.

This is an experimental native UI fixture for the interface-definition gate.
By default it uses simulated projects, records and consoles. An explicitly
selected plant can also be inspected through the limited read-only source
preview described below. It does not launch shells, emulate terminals or
persist state. It is not a usable release of CYPRESS Workspace.

The fixture uses Iced 0.13.1 with the `tiny-skia` feature for the purpose of
exercising the interface. This is not a production toolkit or terminal-engine
selection. On a machine with a suitable Rust toolchain, run `cargo run --locked`
from this directory after dependencies have been acquired. The local build
artifacts under `.build/` are not distributed or tracked.

Click a pane to change the simulated project context; use the inspector to
open a representative document. Pane headers can be dragged, boundaries
resized, and the footer offers splits. The register and search controls are
simulations. Keyboard navigation, small-window behavior, accessible roles,
real documents and actual terminal interaction have not been verified.

Fixture shortcuts: Control-Shift-F opens search, Control-Shift-B toggles the
inspector, Control-Shift-V/H splits, and Control-Shift-arrow selects an adjacent
pane. These bindings have not yet been verified through a graphical session.

For off-screen review, set `CYPRESS_FIXTURE_RENDER_DIR` to an existing writable
directory and run `cargo test --locked`; the render test writes PNGs there.
This exercises Iced's software drawing path without verifying a native window.

The new-console and registration surfaces provide simulated success and failure
states. Their project names, executable choices, records and search results are
fixtures; they do not inspect or launch anything. Off-screen review does not
establish native accessibility or keyboard focus behavior.

Escape dismisses an open fixture dialog. Workspace shortcuts and pane actions
are suppressed while a dialog is open, but native focus trapping is not yet
verified. At narrow widths the document reader temporarily occupies the work
area; closing it returns to the simulated console layout.

Each simulated console offers a fixture ADR reference. Selecting it, or using
Control-Shift-O for the selected console, opens the fixture's formatted record
immediately and keeps its identifier and path visible. Source switches to the
fixture Markdown. At compact widths the navigation sidebar is temporarily
hidden while the reader is open; its preference is preserved for wider views.
This interaction is simulated and does not resolve real terminal output in
this fixture.

Registration contains an empty-workspace preview. It and the launch flow use
only fixture projects and simulated console state; closing or creating these
panes does not affect a real process.

Control-Shift-I enters fixture inspector keyboard navigation; Up/Down moves the
visible selection, Enter opens it, and Escape exits. This is a limited fixture
interaction, not complete keyboard access or screen-reader support. The pinned
Iced button implementation lacks general keyboard focus; see the implementation
record for the resulting toolkit-selection risk.

The fixture's header adjusts interface scale from 100% to 200% in 25% steps;
Control-Shift-Plus/Minus also changes it. This preference is not persisted.
Off-screen review includes 1920×1080, 3440×1440, 3840×2160 and the host's
2560×1600 Retina pixel dimensions, including representative scaled views. These
renders do not verify Windows or actual macOS display scaling behavior.

All documents contains a filterable list and raw-source preview of simulated
records, including an unrecognized example. Selection is held per fixture
project; this fixture search does not discover filesystem documents or parse Markdown.

Control-Shift-P opens simulated registration and Control-Shift-N opens
simulated console creation. In the console-creation surface, Left/Right selects
a fixture project, Up/Down selects a program, and Enter creates a simulated
pane. Registration and search request text-field focus and support Enter;
Escape dismisses these surfaces. Live keyboard and focus restoration are not
verified.

Control-Shift-W opens the simulated close confirmation and Control-Shift-Z
toggles the selected pane's zoom. Confirming the final fixture pane returns to
the empty preview; no real process is started or terminated.

Each fixture pane can preview an exited state. A simulated launch failure or
exit offers Retry, which keeps the same fixture pane and project identity. No
PTY or process lifecycle is implemented.

Global search matches titles, paths and text in the five simulated documents.
It does not search the host filesystem or establish real project search behavior.

A running fixture pane offers a simulated input field. It keeps text only in
fixture memory, never executes it, and removes focus when navigating away.
Control-Shift-Enter selects that field for the current simulated pane. This does
not implement or verify terminal keyboard behavior; shortcut delivery while a
text input is focused remains an open toolkit risk.

A limited, read-only source-preview integration can be started by adding
`--read-only-plant /absolute/path/to/plant` after Cargo's `--` separator.
It reads `.cypress/seed.json` and project Markdown without running project
scripts or writing project files. Specialized collections remain scoped to
`docs/graph`; All documents also discovers Markdown elsewhere in the project,
excluding version-control, dependency, generated-build and graft-backup
directories. Select Specifications, Development,
Decisions, Knowledge graph, or All documents in the sidebar. The first fixture
console supplies the inspection context; every console remains simulated.
This is not project registration or a working terminal. Full-text search,
semantic projections and rendered Markdown are not implemented. The source
preview offers bounded literal identifier lookup over plant records. It lists
source occurrences with paths and line numbers and opens the selected occurrence
in the raw reader. Results may be incomplete: the search is limited to 2,000
paths, 32 MiB total, 4 MiB per file, 32 KiB per line, and 64 matches; unreadable
or unsupported content is reported as incomplete. This is not yet a link from
real terminal output, and it does not determine the canonical owner of an ID.
Raw source also supports case-sensitive Find and Next match within the selected document.
Search runs on demand, finds non-overlapping matches, inspects at most 32 MiB
and retains at most 64 matches;
when either limit prevents a complete scan, the interface says so. Changing
the query or project cancels the scan, and source version changes are reported.
Invalid UTF-8 cannot be searched by this preview; raw access remains available.
Opening a match starts the displayed source at that position, and Previous
returns toward earlier text. An explicitly opened document also offers
**Tables**, a paginated, read-only view of its authored GFM pipe tables. It
loads a version-checked snapshot on demand and returns to the previous raw
segment. It scans at most 4 MiB, 64 columns and 65,536 cells; limits and load
failures are shown. Displayed cell text is shortened to 192 Unicode characters,
with the full source available in raw view. This does not interpret readiness,
acceptance or other CYPRESS semantics, and is not a complete formatted
Markdown reader.
Raw source is read in segments of up to 8 KiB. Collection discovery is limited to 2,000
paths, 2,000 directories, 20,000 entries and 16 directory levels; incomplete
results are identified. Discovery runs off the UI thread, with one active
scan and a single latest pending request. There is currently no continuation beyond these
discovery limits, so the preview is not a complete document explorer. Previous
and Next navigate source segments. On Unix,
the reader uses directory-relative handles and rejects symlinks; on Windows it
emulates those opens by the parent handle's final path and refuses symlinks and
junctions, without closing the gap between resolving a parent and opening its
child. It reports changes in file identity, size or modification time. These
checks are not an OS sandbox and cannot prove that a file was never modified in
place.
