# CYPRESS Workspace

The workspace has an independent `0.1.0-alpha.1` version. Run
`cypress-workspace --version` to display it. This alpha designation does not
indicate that the initial-release acceptance checks are complete.

`cypress-workspace` is the optional, OS-agnostic native application. Most
verification recorded below was made on Apple Silicon macOS; see
[Platform support](../../DEVELOPMENT.md#platform-support) for what is checked elsewhere.
The no-argument entrypoint opens the registered workspace. The terminal trial
and self-check modes below require explicit flags.

Use **Theme: Dark / Light** and **A− / A+** in the registered workspace footer
to switch palettes and set terminal text from 12 to 20 points. From a focused
console, **Ctrl+Shift+F10** moves focus to the theme button. Press Space to
switch themes or Tab to reach the size controls. Changes apply in place.
Running consoles keep their processes and update their PTY geometry. Reader
and inspector text sizes stay fixed.

Use **Scrollback** in the footer to retain 0, 250, 500, 1,000 (default), or
2,000 lines per console. Lower choices warn that they discard older history
and require confirmation.
The change applies to open consoles after the workspace saves the preference.
A console currently showing an alternate screen keeps that screen intact.
Only the limit is saved. Terminal contents stay in memory.

A console showing history displays how many rows it sits above live output.
Choose **Return selected terminal to live output** in the Scrollback menu
to jump to the bottom without sending a key to the terminal.

The Scrollback menu can also retry a selected terminal resize after the
automatic attempts have failed. The pane reports both the requested and
still-applied sizes. Retrying preserves the terminal process and its output.

The workspace saves appearance changes with its private preferences. Set
`CYPRESS_WORKSPACE_THEME=light` (or `dark`, `high-contrast`) to choose the initial palette when there is no
saved preference or when launching a fixture. `CYPRESS_WORKSPACE_RESET_COLORS=1`
ignores and clears saved colour overrides at start (see `workspace/DEVELOPMENT.md`). The workspace also updates the
appearance of its own native window on macOS; Linux and Windows keep the
system's window decorations, which FLTK cannot color.

The no-argument launch opens the registered workspace. It restores saved
registrations and stopped panes without starting shells. The explicitly selected
fixed terminal fixture opens four interactive `/bin/sh` processes in a temporary
directory and displays synthetic identities and documents.

A registered workspace can save up to 64 panes. Its launch limit also counts
terminals starting or still closing. If capacity is reached, wait for cleanup
or stop a running terminal before launching another. If the workspace can no
longer confirm that an owned child has stopped, its slot stays reserved for
the current workspace run. Detached jobs may still outlive their terminal.

From the repository root, with the project-local Rust and CMake paths provisioned:

```sh
workspace/scripts/dev.sh --use-local run -- --self-check
```

Use `-- --terminal-fixture` to open the fixed comparison window. The terminal handles basic
text, common control keys, application cursor and keypad modes, and terminal
mouse reports. On the primary screen, **Shift+Page Up** and **Shift+Page Down**
page through local history. Shift-wheel scrolls primary-screen history even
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

Click a terminal pane and paste clipboard UTF-8 text into that shell (the
shortcut per system is given below). In bracketed-paste mode, original line endings
are preserved. In ordinary mode, pasted line breaks act like Enter and can
submit input. The registered workspace asks before sending any paste with
line breaks because a PTY application can change paste modes at any time.
The prompt shows the number of breaks and keeps the clipboard text private.
A change to the terminal or its focus cancels the request.
Canceling discards later queued keystrokes for that pane. Retry the paste
or press Ctrl+C before submitting the existing command line.
Each paste is limited to 64 KiB including bracket markers. The
pane reports oversized input, invalid UTF-8, unsupported control characters,
or insufficient queue space without inserting a partial paste. Paste is
available in both macOS trials.

On Linux and Windows, paste with Shift+Insert; copy with Ctrl+Shift+C; macOS keeps
Command+V and Command+C. Ctrl+Shift+V is Split vertical, and plain Ctrl+V and
Ctrl+C reach the terminal program. Paste is bounded (64 KiB, valid UTF-8, no NUL),
and a paste with line breaks asks for confirmation first. On Wayland and X11 the
clipboard read waits up to 0.75 s for the selection owner; if none answers
nothing is pasted.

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

### Registered workspace

Remove `-- --self-check` to open the workspace. On macOS, the native
accessibility adapter is enabled. When a restored stopped pane is selected,
the workspace may read its project metadata to provide the inspector context.
This read-only inspection never executes project scripts. Explicit dynamic
trial modes honor the fixture environment selectors documented below. Choose **New console**, enter an absolute folder path, then choose
**Register folder**. Registration reads directory metadata; it creates no
project files and starts no process. Selecting an alias reuses the registered
project. To recover a moved project, register its new path. If it is the same
directory, the existing registration follows it.

Check **Project cwd** and enter the absolute **Executable** path, which
defaults to `/bin/sh`. Leave **Arguments (JSON)** blank or type an array of
strings such as `["--flag", "two words"]`. Each string becomes one literal
argument. Strings may be empty or contain spaces and Unicode. The form
accepts up to 32 arguments and 4,096 argument bytes total. The field accepts
typed input only. If a drag passes over it, edit the JSON before launching,
even if the drag is canceled or finishes elsewhere.

Choose **Launch console** to start a new PTY in the selected project's
physical working directory with your inherited HOME, environment and
permissions. The executable may run its normal startup scripts. Consoles
sharing a working directory can overwrite each other's files. The workspace
saves neither the executable nor its arguments. It restores registered
folders, the last window size, and up to 64 panes with their split directions,
divider positions, and selected pane. Restored panes are stopped. Choose **Start console**, then
choose an executable and confirm **Launch console** to start a terminal in
the same pane. A missing or replaced folder leaves its pane stopped, with
Start disabled. Register the original directory again to make the pane
available if the directory has moved.

Preferences default to the private directory `$HOME/.cypress-workspace`.
Set `CYPRESS_WORKSPACE_CONFIG_DIR` to an absolute, isolated directory with no
symbolic path components to run the workspace with separate preferences.
Each restored folder must match its canonical path, filesystem identity,
and directory creation time. Filesystems without a durable directory identity
require manual registration for each run. **Forget unavailable** removes
project registrations reported missing or replaced after a fresh check.
It leaves any stopped panes visible for removal. Executables, shell
environments, terminal transcripts, focus, and temporary zoom stay out of
preferences. Opening a workspace starts no process.

The **Inspector** follows the selected console. For a registered CYPRESS
project, it offers read-only collections and Markdown search, and
**Terminal references** opens records from the current pane. Ordinary project
folders still support consoles and show an explicit records-unavailable
message instead of synthetic CYPRESS data. Saved project validation and
inspector metadata checks each use at most two background workers. If both
slots are occupied, later folders wait for a slot. Re-register a folder to
retry an unavailable inspection. An operating-system filesystem read that
has stalled cannot be interrupted.

Preference writes queue in the background. Window geometry and changed pane
layouts save on clean close. A newer layout saved by another window takes
precedence over a stale edit. A damaged saved layout displays a warning
while registered projects and window geometry remain available. Change the
layout to replace the damaged record. Closing before a stalled preferences
operation returns may leave the last queued change unsaved.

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
**Formatted** view, or select it with **Next local link** and **Open local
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

For an existing pane, **Split horizontal** opens the form for a console below
it and **Split vertical** opens the form for a console to the right.
**New console** also opens a vertical split when a console is selected.
**Cancel** or Escape leaves the existing panes in place.

The native workspace requires 730 × 400 logical points of window content, plus
the system title bar and borders. Display scaling affects the available logical
area. On a smaller work area, the workspace anchors the title bar within the
display and some content can extend past the edge.

Drag a shared border to resize. **Zoom** fills the terminal area with the
selected pane, and **Restore** brings the layout back. When the complete layout
cannot fit, **Next console** cycles through the live shells. Click inside
the shown pane to direct keystrokes to it after using a layout control. The
chooser blocks terminal input while it is open. Hidden shells continue to
drain output into their existing terminal state and retain their last PTY
dimensions until shown again.

Open **Arrange** to see the selected pane’s position. **Move earlier** and
**Move later** exchange it with the neighboring pane in reading order, across
nested splits if needed. The sessions, projects and output stay with their panes.

| Control + Shift + key | Workspace action |
| --- | --- |
| N | New console |
| H / V | Split below / right |
| Arrow keys | Select a pane in that direction |
| Page Up / Page Down | Previous / next console |
| Z | Zoom / restore |
| W | Close selected console, with confirmation |
| F6 | Open / close Arrange |
| [ / ] | Move earlier / later while arranging |
| F9 | Open / close Inspector |

Pane shortcuts work from the active console or pane controls. The launcher,
Reader and terminal review have their own focus and input handling.

Use **Forget selected** in the project chooser, then **Confirm forget**, to
remove a registered folder from the workspace. Its files remain in place.
Close any live or stopped consoles for that folder in this window and its
saved layout first. Other running windows keep their unsaved consoles. If
another window changes the saved registration or layout during confirmation,
review the selected folder and confirm again.

Set `CYPRESS_DYNAMIC_REGISTRATION_FIXTURE=1` and launch with `--dynamic-layout`
to exercise the form without read or process access to the entered path. The fixture accepts any absolute
folder path, shows a sample registered directory, and simulates a failure for
executables other than `/bin/sh`. Reader and inspector opt-in runs continue to
use the disposable **Synthetic Alpha** and **Synthetic Beta** chooser. Those
private temporary directories act as both cwd and HOME for their synthetic
shells. The launcher removes its empty directories on exit and retains any
trial files you create. Run `-- --dynamic-layout-self-check` to verify the two
physical synthetic working directories and the parent environment.

#### Synthetic project inspector

Set `CYPRESS_DYNAMIC_INSPECTOR_FIXTURE=1` and launch `--dynamic-layout`.
The inspector follows the selected synthetic console's project. Overview,
engineering records, evidence and handoff, architecture and operations, and
knowledge and discovery show fixture navigation. The Sessions fixture spans
two pages, API is empty, Data is unavailable, and Evaluations is incomplete. Alpha and Beta remember
their own selected section within the trial.

Use **Inspector** or **Control+Shift+F9** to show or hide it. At 1,100 logical
pixels and above it sits beside the terminals. Below that width it covers the
work area on demand. Up and Down move through sections, and Escape closes the
inspector and restores the terminal or covered reader. The fixture can run
alongside the synthetic reader. It does not open plants or infer readiness or
acceptance.

#### Read-only project collections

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
  result, author, and timestamp. Unfamiliar or malformed lines retain source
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
  unattributed questions and tests recorded as not run. **A row without a hold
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
**Sessions**, enter part of a relative path and choose **Filter path** or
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
Tab to the list and press Enter on a record, or double-click it, to open the
reader. Collections, search and document links stay inside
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
results and keeps the query for resubmission. Results show the file and
its source byte offset. Open a result
to start in Source at the verified match. **Formatted** switches to the
readable document view. Editing the query or switching consoles cancels the
previous search. An incomplete result means the bounded search could not
inspect everything.

In the formatted reader, click a project-relative Markdown link or a heading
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

#### Synthetic console reader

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

#### Read-only plant records in the dynamic layout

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
text, and named **Source**, **Formatted**, and **Back to console** controls.
Long records expose up to 4,096 UTF-8 bytes at a time. **Previous text
section** and **Next text section** move the reader to the corresponding
part of its current snapshot. VoiceOver speech and other platforms remain
unverified.

The layout model sets no fixed console count. Its growth depends on available
memory and identities, and each live shell uses a PTY and worker threads. A
failed split allocation or shell launch leaves the existing layout and shells
alive. FLTK needs space for each pane's minimum width and height in the tiled
view, so a small window displays the selected console. Native behavior at
extreme nesting depths remains unmeasured. Select **Close console** and confirm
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
process exits. The **Next console** control shows how many other consoles
need attention. **Ctrl+Shift+F5** jumps to the next marked console in pane
order. Selecting and viewing a console clears its mark. Bells produce no
sound or system notification.

To end a running terminal and keep its tile, choose **Stop terminal** and
confirm in the footer. Stop is also available if I/O has failed and the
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
project. With terminal mouse mode enabled, the application receives pointer
reports and identifier clicks are disabled. Drag to select terminal text.
Use **Shift+drag** to select text locally when an application has mouse tracking
enabled.

Formatted Markdown uses `pulldown-cmark` 0.13.6 (MIT) without its default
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
an excerpt, which may omit the requested heading. Full accessibility, light
theme, cross-platform behavior, and performance remain unverified.

In synthetic modes, optional visual diagnostics require
`CYPRESS_TERMINAL_FIXTURE_CAPTURE_DIR` to name an existing, absolute directory
with no symlink components. F12 writes a new owner-only capture there.
Captures can contain terminal and document text. Both read-only plant reader
modes disable fixture capture.
