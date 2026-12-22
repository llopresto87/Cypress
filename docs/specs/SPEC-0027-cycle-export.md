---
status: back-written
status_date: 2026-12-07
owner: architect
status_evidence: tests/test-cycle-export.sh (X1000 to X1006), wired into tests/run.sh and classified in tools/gate-registry.py, every §10 row green over the 7 contracts; the cases ran against the tool as written, not first against an absent one (the export and its cases were written together, which §11 records); tests/test-cycle.sh (X508 to X989) stays green over the refactor that gave the report and the export one parser and one hold function
---

# SPEC-0027: the data-only cycle export

## 0. Metadata

- **Identifier:** SPEC-0027-cycle-export
- **Status:** see frontmatter (single home)
- **Owner:** architect
- **Date:** 2026-12-07
- **Last reviewed:** 2026-12-07
- **Related grill section:** docs/plans/grill-cycle-export.md §9 (the one
  increment that carries this spec)
- **Related ADRs:** adr-0003-enforcement-layering-honesty (the class this export
  has: a preventive confinement and a detective comparison, §5);
  adr-0038-the-workspace-reads-the-cycle-through-a-data-only-export (why the
  export reuses `cycle.py`'s own decision code rather than a second calculation)
- **Related specs:** SPEC-0005-cycle-economy (the report whose decisions this
  export repeats and whose git-derived ones it refuses to repeat);
  SPEC-0011-grown-not-carried (the plan engine fallback the export does not use)
- **Related wiki pages:** none (stdlib Python and bash only)
- **Design latitude:** balanced. The owner decided on 2026-12-07 that the
  workspace work proceeds without further questions; the readiness and acceptance
  gap named in `docs/plans/workspace-implementation.md` is closed by the smallest
  slice that adds no second calculation
- **Supersedes:** none
- **Superseded by:** none
- **Sign-offs:** none (back-written: the spec states the tool as built, so no
  promotion was signed; the independent tester's read is open, §11)

## 1. Summary

The CYPRESS Workspace shows a plant's plans without running the plant's code.
`tools/cycle.py` is the one decision code for what a plan and its batch record
say about readiness, but it loads the plant's own engine, runs git and follows
paths a record supplies, so the workspace could not call it against a plant it
does not trust and showed "unavailable" for every cycle status. `tools/cycle-export.py`
is the seed-side tool the workspace calls instead. It reads the plan, the unit's
batch record and question files and the files a record hashes, only under the
plant's root and never through a link; hands that text to `cycle.py`'s own
parsers and decision functions; and prints one bounded JSON document. A status
that needs git, the plant's specs and build sheets, or `brief.py` is listed as
unavailable with its reason, not approximated.

## 2. Scope

In scope: `tools/cycle-export.py`; the refactor of `tools/cycle.py` that makes the
parsers take text (`_parse_plan`, `_parse_record`, `_parse_spawns`,
`_parse_questions`) and gives the hold condition one home (`ruling_hold`,
`question_state`); the grill engine's `engines` parameter in `cycle.grill_lint`.

Out of scope: any change to what `cycle.py` prints or writes; landed, ready,
in-flight, waits, design readiness, acceptance and expected-red, which need
more than this export reads (§6); token usage, which `session-metrics.py` owns
and does not bound; installing the export into a plant (it is seed-side, like
`spec-convert.py`; a plant's own copy would be plant code, which the workspace
must not run).

## 3. User-facing behavior

From the seed: `python3 -I tools/cycle-export.py --plant ROOT --unit UNIT
[--plan docs/graph/plans/NAME.md]` prints a JSON document and exits 0, or prints
one `cycle-export: <reason>` line on stderr, nothing on stdout, and exits 2. The
workspace calls exactly this command. The document has, per increment, its phase,
dependencies, contracts, the RED the record observed (files with their recorded
and current hash state, tests, a wrong-reason note), the hold condition
`delegation.waves` 1 to 3 gives it, tip failures, whether a design line is
recorded, and the reviews and review holds the record states; and, for the unit,
the unruled and unattributed questions and the tests recorded as not run.

## 4. Functional contracts

### Contract: CYCLE_EXPORT_AGREES_WITH_THE_CYCLE_REPORT
- **Given:** a plant whose history lands nothing, a plan, a batch record with an
  observed RED, a wrong-reason RED and a tip failure, an unruled question file,
  and one RED file changed and one deleted since it was recorded
- **When:** `cycle.py` prints its report and `cycle-export.py` prints its document
  for the same unit
- **Then:** the hold conditions, the unruled questions (with provisional marks),
  the questions touching no increment, the tests not run, the RED-hash states
  (path, increment, recorded hash, current hash or `missing`) and the increment
  and RED-observed counts are equal in both

### Contract: CYCLE_EXPORT_NEVER_APPROXIMATES_A_GIT_STATUS
- **Given:** the plant above, and then the same plant after commits that land
  three of its increments
- **When:** the export runs before and after the commits
- **Then:** the two documents are byte-identical while the report differs, and the
  document's `unavailable` object names landed, ready, in_flight, waits,
  expected_red, red_hash_watch, design_readiness, acceptance and usage, each with
  the reason it is not read; no increment carries a key for any of them

### Contract: CYCLE_EXPORT_READS_ONLY_UNDER_THE_PLANT_ROOT
- **Given:** a record whose red lines name a symlink to a file outside the plant, a
  path with `..` components, an absolute path and a path with a backslash (each
  with the correct hash of the file it points at), and, separately, a plan, a
  batch record or a questions directory that is a symlink
- **When:** the export runs
- **Then:** each named file is reported `refused` and is never opened; a linked
  plan, record or questions directory ends the run with one stderr line, exit 2 and
  no document, because an input read as absent would read as "nothing is held"

### Contract: CYCLE_EXPORT_RUNS_NO_PLANT_CODE
- **Given:** a plant carrying its own `grill-lint.py`, `cycle.py`,
  `sitecustomize.py` and `json.py` that record a marker when imported, and a run
  with the plant as its working directory
- **When:** the export runs from the seed
- **Then:** no marker is written, the document names the seed's own engine, and
  every subprocess entry point raises, so a call that would run git or a program
  is refused instead of started

### Contract: CYCLE_EXPORT_IS_BOUNDED
- **Given:** a batch record over 1 MiB, a plan over 4 MiB, more than 64 question
  files, and a document whose increments would exceed 256 KiB
- **When:** the export runs, or its size cut is applied to such a document
- **Then:** each oversized input ends the run with one stderr line, exit 2 and no
  document; the oversized document is cut in a defined order (per-increment lists
  to counts, then increments past 512, then each increment to its number, phase and
  hold), stays at or under 256 KiB and says so in `truncated`; the files read in
  all stay within a 24 MiB budget

### Contract: CYCLE_EXPORT_WRITES_NOTHING
- **Given:** a plant
- **When:** the export runs, successfully and refused
- **Then:** every file and directory entry of the plant is the same afterwards

### Contract: CYCLE_EXPORT_REFUSES_AS_THE_REPORT_DOES
- **Given:** a batch record line the report refuses (`red 1 nothex <path>`),
  a plan with duplicate live fields, or two increments with the same canonical ID
- **When:** both run
- **Then:** both exit 2 and print the same reason after their own prefix

## 5. Non-functional requirements

Stdlib Python. The seed's tools declare a 3.14 floor; this export runs on 3.10 and newer (output byte-identical on 3.10, 3.11, 3.12 and 3.14, import failure on 3.9), which is what the workspace's embedded copy needs. No network, no write, no subprocess:
`subprocess.run`, `Popen`, `call`, `check_call` and `check_output` are replaced by
a function that raises before the first plant byte is read. Confinement is by
descriptors opened one component at a time with `O_NOFOLLOW`, regular files only;
on a platform without them (Windows) each component is checked with `lstat` for a
link or reparse point first, which leaves a window between the check and the open
that the descriptor form does not. The export is preventive for the reading it
does (a path it will not follow is not read) and detective for nothing: it
reports the plant's state and gates nothing.

## 6. Data shapes

### The command line

`cycle-export.py --plant ROOT --unit UNIT [--plan docs/graph/plans/NAME.md]`; the
plan defaults to `docs/graph/plans/grill.md` and must have that shape.

### The document (`schema: cypress.cycle-export/1`)

`schema`, `plan`, `unit`, `engine` (the seed's `templates/knowledge-graph/grill-lint.py`),
`design_floor` (`from N` of §0, or null), `increment_count`, `increments`,
`questions` (`unruled` with `id`, `file`, `provisional`; `unattributed` ids),
`not_run`, `unavailable` (reason per status), `truncated` (null, or `reason`,
`kept`, `omitted`, `detail`) and `limits`. Numeric increment IDs remain JSON numbers. Lettered IDs such as `12b3` are
strings in the increment, dependencies and design floor. The numeric stem loses
leading zeros on input. A historical record for `1` belongs to a plan row headed
`01`. A plan containing both rows is ambiguous and both commands refuse it.
Suffixes stay intact, including `12ab` and `12a2b`. The export compares the full
RED file hash and displays the first 12 hex digits. Each increment: `number`, `title`,
`phase`, `depends_on`, `contracts`, `red` (`recorded`, `wrong_reason`, `tests`,
`files` of `path`, `recorded`, `now`, `state` one of `match`, `mismatch`, `missing`,
`refused`, `too-large`, `unreadable`), `ruling_hold` (the `delegation.waves`
condition 1 to 3 text, or null), `tip_failures`, `design_line` (null, or what the
record states: `recorded`, `challenge_recorded`, `resolution_recorded`), `reviews`
and `review_holds`.

### What is not here

A `ruling_hold` of null does not mean ready; a hold that depends on a landed
increment, a stale design or an unmet dependency is not in the document, because
each needs git or the plant's specs.

## 7. Failure modes

### Failure: PLANT_INPUT_ESCAPES_THE_ROOT
- **Trigger:** a record, plan or question input that is a link, or a path a record
  supplies that leaves the plant
- **Response:** a record-supplied file is reported `refused` and not opened; a link
  where a plan, record or questions directory should be ends the run (exit 2)
- **Recovery:** the plant's owner replaces the link with the file

### Failure: INPUT_EXCEEDS_ITS_LIMIT
- **Trigger:** an input over its size limit, or more question files than the limit
- **Response:** exit 2, one stderr line naming the file and the limit, no document
- **Recovery:** the owner trims the record; no limit is raised by a plant

## 8. Examples

```
$ python3 -I tools/cycle-export.py --plant ~/proj --unit wave-3
{ "schema": "cypress.cycle-export/1", "plan": "docs/graph/plans/grill.md", "unit": "wave-3",
  "engine": "templates/knowledge-graph/grill-lint.py", "increment_count": 8,
  "increments": [ { "number": 4, "phase": "GREEN", "ruling_hold":
      "condition 1: unruled Q1.1 in questions/batch-1.md touches it", ... } ],
  "unavailable": { "landed": "needs git: ...", "ready": "needs git: ...", ... } }
```

## 9. Acceptance criteria

- [x] AC-1: every status the export and the report share is equal in both on a
  plant that lands nothing; maps to CYCLE_EXPORT_AGREES_WITH_THE_CYCLE_REPORT,
  CYCLE_EXPORT_REFUSES_AS_THE_REPORT_DOES
- [x] AC-2: a status that needs git is unavailable, never a guess; maps to
  CYCLE_EXPORT_NEVER_APPROXIMATES_A_GIT_STATUS
- [x] AC-3: the export reads under the plant root only, runs no plant code, stays
  within its limits and writes nothing; maps to
  CYCLE_EXPORT_READS_ONLY_UNDER_THE_PLANT_ROOT, CYCLE_EXPORT_RUNS_NO_PLANT_CODE,
  CYCLE_EXPORT_IS_BOUNDED, CYCLE_EXPORT_WRITES_NOTHING

## 10. Test mapping

(Owned by `tester`.) Every case builds a plant from one fresh install and the
`tests/fixtures/cycle` plan; the comparison in X1000 is `tests/fixtures/cycle-export/compare.py`.

| Contract / Failure | Test case | Test file | Level | Status |
|---|---|---|---|---|
| CYCLE_EXPORT_AGREES_WITH_THE_CYCLE_REPORT | X1000 holds, unruled, unattributed, not run and RED-hash states, report against export | tests/test-cycle-export.sh | integration (temp install) | green |
| CYCLE_EXPORT_NEVER_APPROXIMATES_A_GIT_STATUS | X1001 three increments landed, report changes, export does not | tests/test-cycle-export.sh | integration (temp install) | green |
| CYCLE_EXPORT_READS_ONLY_UNDER_THE_PLANT_ROOT | X1002 four unsafe record paths refused; a linked plan, record and questions directory end the run | tests/test-cycle-export.sh | integration (temp install) | green |
| CYCLE_EXPORT_RUNS_NO_PLANT_CODE | X1003 planted engine, sitecustomize and json never imported; the subprocess entry points raise | tests/test-cycle-export.sh | integration (temp install) | green |
| CYCLE_EXPORT_IS_BOUNDED | X1004 oversized record, plan and question set refused; 700 heavy increments cut under 256 KiB | tests/test-cycle-export.sh | integration (temp install) | green |
| CYCLE_EXPORT_WRITES_NOTHING | X1005 the plant's entries before and after, a run and a refused run | tests/test-cycle-export.sh | integration (temp install) | green |
| CYCLE_EXPORT_REFUSES_AS_THE_REPORT_DOES | X1006 one malformed record line, both tools | tests/test-cycle-export.sh | integration (temp install) | green |
| PLANT_INPUT_ESCAPES_THE_ROOT | X1002 | tests/test-cycle-export.sh | integration (temp install) | green |
| INPUT_EXCEEDS_ITS_LIMIT | X1004 | tests/test-cycle-export.sh | integration (temp install) | green |

## 11. Open questions

| Question | Why it matters | Current assumption | Owner | Resolves by |
|---|---|---|---|---|
| Should an independent tester review X1000 to X1006? | the export and its cases were written together, and none was seen failing against an absent tool first | read by the author only | tester | an independent read, signed in §0 and §12 |
| How does the workspace locate a trusted copy of `cycle-export.py`? | it must not run the copy inside the plant it reads | answered 2026-12-07: the workspace embeds the export and the two seed files it loads at compile time and writes them to a fresh private directory for each run | architect | resolved in the workspace's Cycle readiness view |
| Can `ruling_hold` plus the unavailable list be read as ready by a caller? | a null hold is not readiness | answered 2026-12-07: the workspace view labels a null hold "No hold recorded here · not a readiness result", lists every unavailable status first, and refuses an export that lacks the list | product | resolved in the workspace's Cycle readiness view |

## 12. Changelog

- 2026-12-07 — created by `architect` from the gap `docs/plans/workspace-implementation.md`
  names ("authoritative cycle readiness/acceptance ... unavailable"). Seven
  contracts; the report and the export share `cycle.py`'s parsers and
  `ruling_hold`, so the cases compare rather than re-derive. The independent
  tester's read is open (§11).
- 2026-12-07 — the workspace's Cycle readiness view calls this command from an
  embedded copy of the tool (Python 3.10 or newer; measured byte-identical output
  on 3.10, 3.11, 3.12 and 3.14, import failure on 3.9). The two §11 questions
  about locating the tool and about reading a null hold as ready are answered
  there; the independent tester's read stays open.
- 2026-12-07 — §5 states the measured Python floor (3.10 or newer for this export) instead of the seed's 3.14; the changelog entry above recorded the measurement but the requirement text had not followed it.
- 2026-12-22 — Clarified the shared refusal rules for duplicate live fields and
  canonical IDs, the handling of historical zero padding and the distinction
  between full hash comparison and abbreviated display.
