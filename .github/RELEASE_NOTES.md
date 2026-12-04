## 9.2.0 — complete the mechanisms of 9.1 (2026-12-04)

Source-derived consolidation of 9.1.0, per the owner's brief of 2026-12-04. Every
change corrects an existing mechanism; no agent, protocol, ledger or review
document was added. Nothing here is measured: the efficiency effects below are
expected, and the corrections are demonstrated only by the tests named.

### What changed

- **Gate and precheck share the evidence ledger.** `cycle.py gate N` and `precheck N`
  reuse a recorded pass for the same command, tree and environment, record the
  runs they could interpret (never a timeout, an interruption or an unreadable
  result), and take `--rerun`, `--by`, `--not-by`, `--timeout`. The `--tree`
  identity reads a clean tracked file by its git blob id instead of its bytes.
  (Writing a gate log never invalidated evidence: plans are outside the tree.)
- **Exit 0 is not verification.** A run that executed only skips, printed no
  recognized summary, or collected nothing is `NOT ESTABLISHED`; a non-test gate
  says `non-test` in its `Gate:` line. Output streams to an exclusively created
  log under a timeout; failures beyond the shown ones are counted with the log
  named; unittest summaries are read. A failing run whose failures are all
  errors and none an assertion says the test may never have reached the contract,
  the mechanical sign of a wrong RED; other wrong-instrument causes, such as a
  locator matching too many elements, are not detectable and have no check.
- **Review keeps its judgment, drops the duplicate run.** The reviewer charter no
  longer says to re-run the gate: it judges the evidence's identity and
  sufficiency and requires a fresh run only where evidence is absent, stale or
  must be independent.
- **Substantive build sheets.** Empty or placeholder sections, a bare `none`,
  unclassified shared values, a user-facing interface with no `visual:` leaf and
  decisions that resolve to no §6 row or filed ADR hold the increment and refuse
  `record-design`; `n/a — <why>` is the justified exception. The skeleton drops the
  hand-written callees, which the change map derives. **Migration:** a 9.1 sheet
  that wrote a bare `none` is held until it says `n/a — <why>`.
- **One test-owner determination.** A sheet is owed for a RED/GREEN pair only
  where an independent tester is owed; a merged or no-test pair owes none for
  having two rows. A RED row that cites no test is not ready, and a tester RED
  brief for it needs `--tester-reason`.
- **A legacy design digest no longer authorizes a row whose sheet is required or
  written.** Rows with no sheet keep their approval.
- **The change map is derived.** `cycle.py sheet N` prints confirmed (`certain`)
  and inferred (`maybe`) dependents, covering tests and what the index could not
  resolve, from `source-index.py`, never stored; it is a starting point, not a
  read boundary.
- **Precheck scope is the worker's.** `brief.py` records the HEAD and dirty files
  at composition; `precheck` sorts changes since then into the row's own, dirty
  before, another live lane's and the rest, and says `NOT ESTABLISHED` when git
  cannot attribute them.
- **Acceptance is the recorded outcome.** The report prints `acceptance held:` for
  a blocked last pass, an accepted revision since changed, or a missing security
  outcome on a trust path; `--accepted` exits 1 while any landed governed GREEN
  lacks one; the review brief prints its own `record-review` command.
- **Telemetry says unavailable.** `--per-increment` marks a count a ledger row
  lacks as unavailable or partial instead of adding zero, and prints the log's
  wall-clock span apart from summed worker time, noting that cache reads are not
  uncached input and that no billed cost is computed.
- **A read aid in the worker brief.** The build-sheet section tells a worker that
  a file it already read stays current until git names it, and when a second read
  is warranted. It adds no per-file tracking.

- **One slice call returns what workers were searching for.** `spec-lint.py
  --slice --refs --body SLUG` prints the contract block, its §10 rows, the cited
  §6/§7 sections (bounded at 80 lines, with a pointer to the rest) and the §9
  criteria naming the slug; the build-sheet projection and the briefs print that
  invocation. Plain `--refs` is unchanged.
- **One home per shared value.** A sheet that gives a shared value to a different
  owner than another sheet of the unit holds its increment.

### From the recorded plant workload (71 sessions, regex-read, approximate)

Slicing was called twice; workers re-found spec sections by printing a heading
outline and pulling sections by number (the outline ran in at least eight
implementer and tester sessions), and manual spec searches asked mostly for a
contract's data shape, the section it cites and its §10 row. That plant predates
`cycle.py` and `brief.py`, so the underuse was missing tooling, not
noncompliance; `--body` answers the needs the searches showed. Of about 37
tester amendments, 15 followed design settled after the RED existed, 6 duplicate
ownership, 6 a wrong test instrument, 4 a real requirement change, 3 a pinned
implementation detail and 3 a misclassified shared value; about 16 of 40 later
architect rulings were interface shapes the plan had left undefined. The sheet's
substance checks and the single-owner check target the first three. Wrong test
instruments are not mechanically detectable and nothing was added for them.
Unnecessary reopens (288 with unknown region, 102 same region, against 10 needed)
and a median of 13 searches before the first implementer edit are the cost the
change map and the single slice call are meant to cut; whether they do is not
measured. The plant's graph held no entry-point, state-owner or existing-test map
for its subsystems; the change map derives the test inventory and dependents
mechanically, and the graph's growth protocols were left as they are.

### Disproved or already resolved

- Gate logs invalidating the whole-tree identity: they sit under `plans/`, which
  `--tree` already excluded.
- `grow`, `graft` and `harvest` are untouched; nothing they use changed.

### Not done, not measured

No before-and-after token or time comparison was run: the transcripts are of a
plant that predates these tools, so they give a baseline, recorded in
`docs/plans/baseline-9.2-recorded-workload.md`, and no paired measurement.
Per-increment attribution of architecture and close-out cost and a repeated-read
signal from the host were not added. Whether the state-owner cause and the remaining
wrong-instrument causes can be reduced by doctrine is untested.
