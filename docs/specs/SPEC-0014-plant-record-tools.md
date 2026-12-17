---
status: back-written
status_date: 2026-11-30
owner: architect
status_evidence: tests/test-status-migrate.sh (steps 1 to 6), tests/test-status-register.sh (cases 1 to 14) and tests/test-verify-ledger.sh (D5b to D5g), each wired into tests/run.sh through its existing step and green on 2026-11-30
---

# SPEC-0014: the plant record tools, status migration, the status register and the ledger proof

## 0. Metadata

- **Identifier:** SPEC-0014-plant-record-tools
- **Status:** see frontmatter (single home)
- **Owner:** architect
- **Date:** 2026-11-30
- **Last reviewed:** 2026-11-30
- **Related grill section:** none; back-written over shipped behaviour. The
  lifecycle vocabulary came with docs/plans/grill-7.0.0-status-plant-deviations-standards.md,
  and the ledger proof with docs/plans/grill-7.32.0-harvest.md (its
  verify-ledger increments)
- **Related ADRs:** adr-0003-enforcement-layering-honesty (the status lint is
  the `grow.gate.status` gate; the ledger proof is the check graft names for a
  plan conversion)
- **Related specs:** SPEC-0001-install-placement (the placement of
  `docs/graph/status-register.py` in every plant, its backup on re-install, and
  the tools held against `manifest.json`); SPEC-0006-session-metrics (a reader
  of the register)
- **Related wiki pages:** none (stdlib Python only)
- **Supersedes:** none
- **Superseded by:** none
- **Contract form:** kinds
- **Trust path:** yes. Two of the three tools guard the integrity of a plant's
  own records: `status-migrate.py --write` rewrites the frontmatter and body of
  a plant's ADRs and specs and must never invent a fact, and `verify-ledger.py`
  is the proof that a plan converted to a ledger lost no byte.

## 1. Summary

Three seed tools act on the records a plant keeps under `docs/graph/`.
`tools/status-migrate.py` moves an older plant's lifecycle status from body
prose (an ADR's `## Status` section, a spec's `- **Status:**` bullet) into
frontmatter, in the schema's one vocabulary, and leaves a pointer in the body;
graft and grow run it from the seed against a plant. `tools/status-register.py`,
placed in every plant as `docs/graph/status-register.py`, lints that frontmatter
(the vocabulary per kind, the companion keys each status owes, the date, no
second home in the body) and answers queries over it (`--open`, `--since`,
`--by-kind`, `--summary`, `--json`). `tools/verify-ledger.py` rebuilds a plan
from its ledger and leaves and compares bytes with the plan as it stood before
the conversion, and on an exact rebuild prints the rebuilt file's size in UTF-8
bytes. This spec holds what their existing tests assert.

## 2. Scope

- **In scope:**
  - `tools/status-migrate.py`: the dry run, `--write`, the mappings the fixture
    exercises, idempotence, and the facts it must not invent;
  - `tools/status-register.py`: the lint role, the query role, the in-process
    reuse of `scan()`, `lint()`, `summarize()` and `summary_text()`, and the
    scope a run picks when no `--root` is given;
  - `tools/verify-ledger.py`: the rebuild rule, its byte count, and the
    differences it names.
- **Out of scope:**
  - where `status-register.py` is placed and how a re-install replaces it:
    SPEC-0001-install-placement;
  - the lifecycle vocabulary itself, whose home is
    `templates/knowledge-graph/_schema.md` §"Lifecycle status" and the
    register's own docstring; this spec cites it, it does not restate it;
  - the register's frontmatter reader held to the shared `frontmatter.py`:
    SPEC-0023-plant-lint-engines (FRONTMATTER_STATUS_REGISTER_READS_LIKE_THE_SHARED_READER);
  - the register's finding on a file it cannot read, held by
    `tests/test-lint-audibility.sh` and stated by no spec (§11);
  - prompt and data contract mappings, `--map` and `--kind` (§11);
  - the ledger form's own lint (`grill-lint.py` resolving the index), which
    checks the form, where `verify-ledger.py` checks that nothing moved.

## 3. User-facing behavior

For a graft, use the reviewed record migration in SPEC-0012. A steward
investigating older mappings separately runs `python3 <seed>/tools/status-migrate.py
--root <plant>/docs/graph`, reads the table of what would move, then adds
`--write`. Each migrated record gains `status:`, its date when the record holds
one, its owner and companions, and its body section becomes a pointer; a record
whose status needs an owner decision, or states none, is listed and left alone.
The plant's gate then runs `python3 docs/graph/status-register.py --root
docs/graph --strict-unknown`, which prints `status register: PASS` with the
scope it read, or one `path:line: reason` line per finding. A session-start
hook calls `--summary` for one line naming the oldest items needing a hand. A
steward who converted `plans/grill.md` to a ledger runs `verify-ledger.py` with
the plan as it was, and sees `PASS: <n> bytes` or the first byte that differs.

## 4. Functional contracts

The migration contracts run `tools/status-migrate.py` over a copy of
`tests/fixtures/status-migrate/docs/graph` or a tree the step writes. The
register contracts run `tools/status-register.py` over the trees under
`tests/fixtures/status/` or a tree the case writes. The ledger contracts run
`tools/verify-ledger.py` over copies of `tests/fixtures/grill/seed-ledger` and
`tests/fixtures/grill/multi-table`. A shell test names no function for every
step, so a Check line names a token of the step's own code (a fixture file, a
flag, a case function), with the step after it.

### Status migration

### Contract: MIGRATE_DRY_RUN_LISTS_AND_WRITES_NOTHING
- **Given:** the fixture tree (ADRs in `decisions/`, specs in `specs/`)
- **When:** `status-migrate.py --root <tree>` runs without `--write`
- **Then:** it exits 1, prints `6 to migrate, 1 already in frontmatter, 1 need
  a decision`, and writes no `status:` into any record
- **Check:** covered — tests/test-status-migrate.sh::dry-run (step 1)

### Contract: MIGRATE_SUPERSEDED_BY_BECOMES_ITS_COMPANION
- **Given:** an ADR whose `## Status` reads `superseded by ADR-0002` and whose
  `## Date` reads `2026-03-01`
- **When:** `--write` runs
- **Then:** the ADR's frontmatter holds `status: superseded`, `superseded_by:
  ADR-0002` and `status_date: 2026-03-01`; its body holds the pointer `See
  frontmatter — the single home` and no longer the old value
- **Check:** covered — tests/test-status-migrate.sh::adr-0001-old.md (step 2)

### Contract: MIGRATE_DEPRECATED_NAMES_NO_INVENTED_SUCCESSOR
- **Given:** an ADR whose status is `deprecated`
- **When:** `--write` runs
- **Then:** it holds `status: superseded` and `superseded_by: not recorded —
  deprecated without a named successor`, never a successor the record does not
  name
- **Check:** covered — tests/test-status-migrate.sh::adr-0003-gone.md (step 2)

### Contract: MIGRATE_SPEC_BULLETS_CARRY_OWNER_AND_DATE
- **Given:** a spec whose metadata bullets read `Status: draft`, `Owner:
  acme-architect` and `Date: 2026-02-02`
- **When:** `--write` runs
- **Then:** it holds `status: draft`, `owner: acme-architect` and
  `status_date: 2026-02-02`, and its status bullet reads `see frontmatter`
- **Check:** covered — tests/test-status-migrate.sh::SPEC-0001-old.md (step 2)

### Contract: MIGRATE_ANNOTATED_STATUS_KEEPS_ITS_NOTE
- **Given:** a spec whose status reads `active (INC-0..INC-3 implemented and
  verified 2026-07-11; promotes to `implemented` after staging)`
- **When:** `--write` runs
- **Then:** it holds `status: active` and the text of the parenthesis as
  `status_note:`: the annotation is moved, not dropped
- **Check:** covered — tests/test-status-migrate.sh::SPEC-0003-annotated.md (step 2)

### Contract: MIGRATE_WRONG_VOCABULARY_WAITS_FOR_A_DECISION
- **Given:** a spec whose status uses the ADR word `ACCEPTED`
- **When:** `--write` runs
- **Then:** the spec gains no `status:`; it is counted among those that need a
  decision
- **Check:** covered — tests/test-status-migrate.sh::SPEC-0004-wrongvocab.md (step 2)

### Contract: MIGRATE_READS_EITHER_WRITTEN_FORM
- **Given:** an ADR that states its status as metadata bullets (`Status:
  accepted`, `Owner`, `Date`) rather than a `## Status` section, and an ADR
  that states a status in neither form
- **When:** `--write` runs
- **Then:** the first holds `status: accepted`, `status_date: 2026-06-01` and
  `owner: acme-architect`, its bullet becomes the pointer and the old value is
  gone; the second gains no `status:` and is reported `skipped — no status line
  found`
- **Check:** covered — tests/test-status-migrate.sh::adr-0004-bullets.md (step 2)

### Contract: MIGRATE_LEAVES_A_MIGRATED_FILE_UNTOUCHED
- **Given:** a spec whose frontmatter already carries `status:`
- **When:** `--write` runs
- **Then:** the file is byte-identical to the fixture
- **Check:** covered — tests/test-status-migrate.sh::SPEC-0002-done.md (step 2)

### Contract: MIGRATE_IS_IDEMPOTENT
- **Given:** the tree `--write` migrated
- **When:** the dry run runs again
- **Then:** it exits 0 and prints `0 to migrate, 7 already in frontmatter, 1
  need a decision`
- **Check:** covered — tests/test-status-migrate.sh::idempotent (step 3)

### Contract: MIGRATED_TREE_PASSES_THE_STATUS_LINT
- **Given:** the tree `--write` migrated, with the seed's `tools/status-register.py` present
- **When:** `status-register.py --root <tree>` runs
- **Then:** it exits 0
- **Check:** covered — tests/test-status-migrate.sh::status-register.py (step 4)

### Contract: MIGRATE_MOVES_A_WRAPPED_STATUS_WHOLE
- **Given:** an ADR whose `## Status` paragraph `Accepted — <note>` wraps over
  two lines, followed by `## Date` and `## Context`
- **When:** `--write` runs
- **Then:** it holds `status: accepted` and a `status_note:` with both lines of
  the note joined; the continuation line is gone from the body, and `##
  Context` is still there
- **Check:** covered — tests/test-status-migrate.sh::adr-0007-wrapped.md (step 5)

### Contract: MIGRATE_INVENTS_NO_STATUS_DATE
- **Given:** an ADR whose status is `Accepted` and which records no date
- **When:** the dry run runs, then `--write`
- **Then:** the dry run exits 1 and names `adr-0008-undated.md: no status date
  recorded`; the write gives `status: accepted` and no `status_date:`, so the
  status lint names the date as owed rather than the migration stamping the
  day it ran
- **Check:** covered — tests/test-status-migrate.sh::adr-0008-undated.md (step 6)

### Contract: MIGRATE_KEEPS_THREAT_MODELS_OUT_OF_ADRS
- **Given:** a threat model in the decisions directory whose old status
  also belongs to the ADR vocabulary
- **When:** the steward runs the legacy migration without a mapping
- **Then:** it reports an owner decision and leaves the record untouched.
- **Check:** test — tests/test-status-migrate.sh::threat_is_not_adr

### The status register

### Contract: REGISTER_PASS_LINE_STATES_ITS_SCOPE
- **Given:** a clean tree: each base status with its companion, an ADR
  `accepted` with its kind inferred from `decisions/`, a spec `active` with a
  `see frontmatter` bullet, a deviation `standing` with `ends_when`, a body
  `## Status` pointer, and files carrying no lifecycle at all
- **When:** the lint runs with `--root` on it
- **Then:** it exits 0 and prints `status register: PASS` with `12 file(s)
  scanned, 9 status-carrying`, names the root it scanned, and says what the
  verdict covers
- **Check:** covered — tests/test-status-register.sh::REGISTER_PASS_LINE_STATES_ITS_SCOPE (case 1)

### Contract: REGISTER_NAMES_EACH_VIOLATION
- **Given:** the violations tree, one file per class
- **When:** the lint runs
- **Then:** it exits 1 with `FAIL (9 finding(s))` and one `<file>:<line>:
  <reason>` per class: a status outside its kind's vocabulary; `closed`
  without `status_evidence`, `superseded` without `superseded_by`, `deferred`
  without `reopen_when`, `open` without `owner`, `standing` without
  `ends_when`; a missing `status_date`; a malformed one, at its own line; and a
  body that states a different status, naming both values
- **Check:** covered — tests/test-status-register.sh::closed-no-evidence.md (case 2)

### Contract: REGISTER_PROSE_IS_NOT_A_STATED_STATUS
- **Given:** a tree whose `## Status` section points at frontmatter and then
  explains itself in a sentence using a lifecycle word
- **When:** the lint runs
- **Then:** it exits 0 with `2 file(s) scanned, 2 status-carrying` and no `body
  states status` finding; a line that is the value still fails (REGISTER_NAMES_EACH_VIOLATION)
- **Check:** covered — tests/test-status-register.sh::prose (case 3)

### Contract: REGISTER_KIND_VOCABULARY_IS_PER_KIND
- **Given:** `accepted` on an ADR under `decisions/` and on a spec under `specs/`
- **When:** the lint runs on each directory
- **Then:** the ADR passes; the spec exits 1 with exactly one finding, `status
  'accepted' is not in the vocabulary for kind spec, inferred from the directory
  name`, naming `'accepted' belongs to kind adr`
- **Check:** covered — tests/test-status-register.sh::kind-extension (case 4)

### Contract: REGISTER_STRICT_UNKNOWN_ASKS_ONLY_STATUS_KINDS
- **Given:** a tree holding a status-less ADR and a status-less ordinary node
- **When:** the lint runs, then with `--strict-unknown`
- **Then:** the first run exits 0 with `0 status-carrying`; the second exits 1
  with exactly one finding on the ADR, at line 1, saying it has no `status:`
  in frontmatter (kind adr, inferred from the directory name), and none on the
  ordinary node
- **Check:** covered — tests/test-status-register.sh::strict-unknown (case 5)

### Contract: REGISTER_REFUSES_A_VACUOUS_LINT
- **Given:** an empty directory, a root that does not exist, or `--since
  2026-13-40`
- **When:** the register runs on it
- **Then:** the lint over the empty directory exits 2 with `refusing a vacuous
  pass`; the missing root exits 2 with `no such path`; the bad date exits 2
  with `--since wants YYYY-MM-DD`
- **And:** a query over the same empty directory is not refused: `--open` exits
  0 and prints nothing, `--summary` exits 0 and says `no status-carrying files
  under` the root
- **Check:** covered — tests/test-status-register.sh::vacuous (case 6)

### Contract: REGISTER_OPEN_LISTS_OLDEST_FIRST
- **Given:** the query tree
- **When:** `--open` runs, then `--open --hotfix`, then `--open` over the
  violations tree
- **Then:** `--open` lists the open items oldest `status_date` first with the
  undated one last, each line `status  kind  id  owner  status_date`; `--open
  --hotfix` merges both statuses in date order and lists no other status; the
  violations tree exits 0, because a query never fails on content
- **Check:** covered — tests/test-status-register.sh::oldest-open (case 7)

### Contract: REGISTER_QUERY_FILTERS_AND_SHOWS_THE_COMPANION
- **Given:** the query tree
- **When:** `--since 2026-02-01`, then `--by-kind risk --deferred --rejected`,
  then `--by-kind adr` run
- **Then:** `--since` keeps the three items dated on or after it and drops the
  undated one; a deferred line ends `reopen_when=<value>` and a closed line
  carries `status_evidence=<value>`; the risk filter keeps two; the ADR filter
  keeps exactly the one ADR whose kind is inferred from its directory
- **Check:** covered — tests/test-status-register.sh::by-kind (case 8)

### Contract: REGISTER_SUMMARY_IS_ONE_SHORT_LINE
- **Given:** the query tree
- **When:** `--summary` runs
- **Then:** it prints one line under 400 characters: `Status register: 8 tracked
  — 1 hotfix, 3 open, 1 deferred, 1 standing, 1 rejected, 1 closed.` followed by
  `Oldest needing attention:` and the three oldest open or hotfix items, each
  with its status, date and owner, in date order
- **And:** `--by-kind` does not narrow `--summary`, which speaks for the whole root
- **Check:** covered — tests/test-status-register.sh::Oldest (case 9)

### Contract: REGISTER_JSON_MIRRORS_THE_QUERY
- **Given:** the query tree
- **When:** `--open --json`, then `--summary --json` run
- **Then:** the first is a list of the same items in the same order, each with
  `path`, `id`, `kind`, `status`, `owner`, `status_date` (null when undated),
  `status_evidence`, `superseded_by`, `reopen_when` and `ends_when`; the second
  is an object whose `tracked`, `counts` and `oldest_attention` match the line
- **Check:** covered — tests/test-status-register.sh::oldest_attention (case 10)

### Contract: REGISTER_SCAN_AND_LINT_ARE_IMPORTABLE
- **Given:** `tools/status-register.py` loaded by path in another process
- **When:** a caller runs `scan()`, `lint()`, `summarize()` and `summary_text()`
- **Then:** `scan()` of the clean tree returns 11 items, the file without
  frontmatter excluded, 9 carrying a status, and `lint()` returns none; `lint()`
  of the violations tree returns the rules `body-status`, `companion`,
  `status-date` and `vocabulary`, the body finding at
  `violations/body-disagrees.md` line 12; with `strict_unknown` the strict tree
  gives one `missing-status`; `summary_text(summarize(...))` of the query tree
  starts `Status register: 8 tracked` and is under 400 characters
- **Check:** covered — tests/test-status-register.sh::summary_text (case 11)

### Contract: REGISTER_DEFAULT_ROOT_PREFERS_THE_GRAPH
- **Given:** a directory holding a clean `docs/graph/` and, outside it, a file
  that violates the lint; and a directory with no `docs/graph/` holding the
  same file
- **When:** the lint runs from each with no `--root`
- **Then:** the first exits 0 with `status register: PASS` and names nothing
  outside `docs/graph/`; the second exits 1 naming `open-no-owner.md:5` and the
  `owner` its `open` status requires, its scope being the working directory
- **Check:** covered — tests/test-status-register.sh::caseREGISTER_DEFAULT_ROOT_PREFERS_THE_GRAPH (case 12)

### Contract: REGISTER_DEFAULT_SWEEP_SKIPS_VIOLATION_FIXTURES
- **Given:** a directory with a clean ADR and two violation fixtures, one under
  `Cypress/tests/fixtures/status/` and one directly under `tests/fixtures/`
- **When:** the lint runs from it with no `--root`
- **Then:** it exits 0 with `status register: PASS`, and no finding comes from a
  `tests/fixtures/` subtree at either depth
- **Check:** covered — tests/test-status-register.sh::caseREGISTER_DEFAULT_SWEEP_SKIPS_VIOLATION_FIXTURES (case 13)

### Contract: REGISTER_EXPLICIT_ROOT_IS_HONOURED_VERBATIM
- **Given:** the same layout with two violation fixtures under
  `Cypress/tests/fixtures/status/`
- **When:** the lint runs with no `--root`, then with `--root` naming that
  fixtures directory
- **Then:** the default sweep reports neither; the named root exits 1 with
  `FAIL (2 finding(s))`, the `open` without `owner` and the `wip` vocabulary
  finding: the exclusion is a property of the scope the tool picks, never of
  one a caller names
- **Check:** covered — tests/test-status-register.sh::caseREGISTER_EXPLICIT_ROOT_IS_HONOURED_VERBATIM (case 14)

### The ledger proof

### Contract: VERIFY_LEDGER_EXACT_REBUILD_PRINTS_ITS_UTF8_BYTE_COUNT
- **Given:** the seed-ledger fixture, whose monolith holds multibyte text, and
  its unchanged ledger and leaves
- **When:** `verify-ledger.py --monolith M --ledger P --leaves D` runs
- **Then:** it exits 0 and prints the rebuilt file's length in UTF-8 bytes,
  which is the monolith's `wc -c`, and not its length in characters
- **Check:** covered — tests/test-verify-ledger.sh::case_verify_ledger_counts_utf8_bytes (D5d)

### Contract: VERIFY_LEDGER_CHANGED_BYTE_NAMES_THE_LEAF_AND_OFFSET
- **Given:** the seed-ledger fixture with one byte changed in
  `increment-02-b.md`
- **When:** the proof runs
- **Then:** it exits 1, names `increment-02-b.md`, and names the 0-based offset
  of the first differing byte, in the rebuilt file or in the leaf
- **Check:** covered — tests/test-verify-ledger.sh::case_verify_ledger_changed_byte (D5b)

### Contract: VERIFY_LEDGER_UNINDEXED_LEAF_IS_NAMED
- **Given:** the seed-ledger fixture with a copy of a leaf saved as
  `increment-03-stray.md`, which no index row names
- **When:** the proof runs
- **Then:** it exits 1 and names `increment-03-stray.md`: a leaf nobody indexes
  is text the rebuild would drop
- **Check:** covered — tests/test-verify-ledger.sh::case_verify_ledger_unindexed_leaf (D5c)

### Contract: VERIFY_LEDGER_EVERY_INDEX_TABLE_COUNTS
- **Given:** the multi-table fixture, whose §9 holds two `| # | Increment |
  Status | Detail |` index tables
- **When:** the proof runs on it unchanged, then with one byte changed in
  `increment-04-d.md`, a leaf of the second table
- **Then:** the first exits 0 naming the monolith's byte count and 4 leaves;
  the second exits 1, naming `increment-04-d.md` and the rebuild as one that
  `differs from` the monolith
- **Check:** covered — tests/test-verify-ledger.sh::case_verify_ledger_multi_table (D5e, D5f)

### Contract: VERIFY_LEDGER_DETAIL_CELL_NAMES_THE_LEAF
- **Given:** the multi-table fixture with a row's title extended to name
  `INSTALL.md`
- **When:** the proof runs
- **Then:** it exits 0 and does not name `INSTALL.md`: a row's leaf is its
  Detail cell, not the first `.md` token on the row
- **Check:** covered — tests/test-verify-ledger.sh::case_verify_ledger_detail_cell_names_the_leaf (D5g)

## 5. Non-functional requirements

- **Compatibility:** stdlib Python 3, no dependency. `status-register.py` runs
  in a plant from `docs/graph/`; `status-migrate.py` and `verify-ledger.py` run
  from the seed against a plant and are not placed in it.
- **Integrity:** `verify-ledger.py` writes nothing. `status-migrate.py` writes
  only with `--write`, only a record that has no frontmatter `status:` yet, and
  only facts the record states or the `not recorded` value it names.

## 6. Data shapes

The lifecycle vocabulary and its companion keys have their home in
`templates/knowledge-graph/_schema.md` §"Lifecycle status"; the register's
docstring carries the same table for its readers. The register's line formats:

```text
lint, clean:    status register: PASS — <files> file(s) scanned, <n> status-carrying
                  scope: <root>[ (default)] — the verdict covers the <n> status-carrying file(s); ...
lint, findings: status register: FAIL (<n> finding(s))
                  - <path>:<line>: <reason>
query line:     <status>  <kind>  <id-or-path>  <owner>  <status_date>  [<companion>=<value>]
summary:        Status register: <n> tracked — <count> <status>, ... Oldest needing attention: <id> (<status> since <date>, owner <owner>); ...
```

The migration's report: one table row per record to migrate, then `! <file>: no
status date recorded ...`, `? <file>: <why it needs a decision>`, `- <file>:
skipped — <why>`, and the line `status-migrate: <n> to migrate, <n> already in
frontmatter, <n> need a decision, <n> skipped`.

The ledger rebuild: the ledger plan with each index table (its header row
through its last numbered row) replaced by its leaves in row order, joined by
one `\n` byte; every other byte kept. On success: `verify-ledger: PASS: <bytes>
bytes; <ledger> and <n> leaves rebuild <monolith> exactly`.

## 7. Failure modes

### Failure: REGISTER_VACUOUS_SCOPE
- **Trigger:** the lint matches no markdown file, or a named root does not exist
- **Response:** exit 2 with one `!!` line; never the PASS a real scan earns
  (REGISTER_REFUSES_A_VACUOUS_LINT)
- **Recovery:** name the right `--root`

### Failure: LEDGER_REBUILD_DIFFERS
- **Trigger:** a leaf changed, a leaf left unindexed, or an index table skipped
- **Response:** exit 1 naming the leaf and the first differing byte, or the
  unindexed leaf (VERIFY_LEDGER_CHANGED_BYTE_NAMES_THE_LEAF_AND_OFFSET,
  VERIFY_LEDGER_UNINDEXED_LEAF_IS_NAMED, VERIFY_LEDGER_EVERY_INDEX_TABLE_COUNTS)
- **Recovery:** restore the leaf from the plan as it stood, or index it

## 8. Examples

```text
$ python3 tools/status-migrate.py --root <tree>            # the fixture, dry run
...
status-migrate: 6 to migrate, 1 already in frontmatter, 1 need a decision, 1 skipped
exit 1

$ python3 docs/graph/status-register.py --root tests/fixtures/status/violations
status register: FAIL (9 finding(s))
  - .../open-no-owner.md:5: status 'open' requires `owner`
  ...
exit 1
```

## 9. Acceptance criteria

- [x] AC-1: the migration moves each status into frontmatter whole, with only
  the facts the record states; maps to MIGRATE_DRY_RUN_LISTS_AND_WRITES_NOTHING, MIGRATE_SUPERSEDED_BY_BECOMES_ITS_COMPANION, MIGRATE_DEPRECATED_NAMES_NO_INVENTED_SUCCESSOR, MIGRATE_SPEC_BULLETS_CARRY_OWNER_AND_DATE, MIGRATE_ANNOTATED_STATUS_KEEPS_ITS_NOTE, MIGRATE_MOVES_A_WRAPPED_STATUS_WHOLE, MIGRATE_INVENTS_NO_STATUS_DATE
- [x] AC-2: the migration reads either written form, leaves what needs a
  decision or is done, runs once, and leaves a tree the lint passes; maps to MIGRATE_READS_EITHER_WRITTEN_FORM, MIGRATE_WRONG_VOCABULARY_WAITS_FOR_A_DECISION, MIGRATE_LEAVES_A_MIGRATED_FILE_UNTOUCHED, MIGRATE_IS_IDEMPOTENT, MIGRATED_TREE_PASSES_THE_STATUS_LINT
- [x] AC-3: the status lint names every violation where it is, and passes
  honest prose; maps to REGISTER_PASS_LINE_STATES_ITS_SCOPE, REGISTER_NAMES_EACH_VIOLATION, REGISTER_PROSE_IS_NOT_A_STATED_STATUS, REGISTER_KIND_VOCABULARY_IS_PER_KIND, REGISTER_STRICT_UNKNOWN_ASKS_ONLY_STATUS_KINDS, REGISTER_REFUSES_A_VACUOUS_LINT
- [x] AC-4: the query role answers what is open and never fails on content;
  maps to REGISTER_OPEN_LISTS_OLDEST_FIRST, REGISTER_QUERY_FILTERS_AND_SHOWS_THE_COMPANION, REGISTER_SUMMARY_IS_ONE_SHORT_LINE, REGISTER_JSON_MIRRORS_THE_QUERY, REGISTER_SCAN_AND_LINT_ARE_IMPORTABLE
- [x] AC-5: a run with no `--root` speaks for the plant's graph only, and a
  named root is read as named; maps to REGISTER_DEFAULT_ROOT_PREFERS_THE_GRAPH, REGISTER_DEFAULT_SWEEP_SKIPS_VIOLATION_FIXTURES, REGISTER_EXPLICIT_ROOT_IS_HONOURED_VERBATIM
- [x] AC-6: a ledger conversion is proved byte for byte and its byte count is
  bytes; maps to VERIFY_LEDGER_EXACT_REBUILD_PRINTS_ITS_UTF8_BYTE_COUNT, VERIFY_LEDGER_CHANGED_BYTE_NAMES_THE_LEAF_AND_OFFSET, VERIFY_LEDGER_UNINDEXED_LEAF_IS_NAMED, VERIFY_LEDGER_EVERY_INDEX_TABLE_COUNTS, VERIFY_LEDGER_DETAIL_CELL_NAMES_THE_LEAF

## 10. Test design

The original cases cover the register, migration and ledger. The directory
collision needs a separate regression.

| Risk | Test | Covers | Origin | Status |
|---|---|---|---|---|
| a threat model is silently accepted as a decision | tests/test-status-migrate.sh::threat_is_not_adr | MIGRATE_KEEPS_THREAT_MODELS_OUT_OF_ADRS | bug | green |

## 11. Open questions

| Question | Why it matters | Current assumption | Owner | Resolves by |
|---|---|---|---|---|
| `status-register.py`'s docstring and its `--root` help both say the default is `.`; the code's default is `docs/graph/` when it exists and the working directory otherwise, and the default sweep skips `tests/fixtures/` subtrees | a reader of `--help` expects a whole-tree sweep and gets the graph; REGISTER_DEFAULT_ROOT_PREFERS_THE_GRAPH and REGISTER_DEFAULT_SWEEP_SKIPS_VIOLATION_FIXTURES assert the code | the code is right; the docstring and help are stale | architect | a later round edits the two strings |
| Are prompt and data contracts, `--map` and `--kind` covered end to end? | Incorrect mappings can change lifecycle meaning | Only the threat model collision has a regression | owner | a separate mapping case |
| `status-migrate.py` replaces each `:` in a `status_note` with ` -` (an annotation `owner: dev` lands as `owner - dev`), while its `split_annotation` docstring says nothing the author wrote is dropped, only relocated | the note is the author's text, changed on the way; seen on a probe of 2026-11-30, no test asserts it | the replacement keeps the frontmatter one `key: value` per line; the docstring overstates | architect | a later round |
| `verify-ledger.py` exits 1 on an index row that points at a leaf not on disk and on a ledger with no index table; no case asserts either | the first is part of the byte-for-byte proof: a row naming nothing is a leaf the rebuild cannot hold | uncovered, owed a decision | owner | a decision to add a case or record the gap as accepted |
| `verify-ledger.py`'s docstring promises exit 2 on a read error; a leaf it cannot read raises a `PermissionError` out of `main`, a traceback and exit 1, seen on a probe of 2026-11-30 | exit 1 reads as "the rebuild differs" | the code's behaviour stands until a round fixes it; no test asserts it | architect | a later round |
| The register's finding on an unreadable file (exit 1, naming the file and the reason) | asserted by the status-register arm of `tests/test-lint-audibility.sh`, and stated by no spec | left out of this spec, which holds `tests/test-status-register.sh`; a spec of the unreadable-input rule across the lints, or this one amended, would hold it | session | the session deciding where the lint-audibility contracts live |
| `tests/test-status-register.sh` introduces its last block as "Cases 12-15"; case 15 was folded into case 1 | a stale count in a test comment | the session edits the comment; this spec does not touch `tests/` | session | the session after this spec lands |

## 12. Changelog

- 2026-12-17 — Threat models in the decisions folder bypass the ADR mapper.

- 2026-11-30 — created back-written from the existing tests by the owner's
  decision of 2026-11-30 to pay the spec debt found by the evidence-first
  conversion of the seed's suite; no behavior changed. Every contract is
  `covered` by an existing step or case. Steps 2 (the metadata-bullet ADR), 5
  and 6 of `tests/test-status-migrate.sh` are marked REGRESSION in the test:
  each reproduces a shipped defect of the migration (an ADR stating its status
  as a bullet skipped, a wrapped status paragraph half left in the body, a
  status date invented from the day of the run), and its contract states the
  corrected behaviour. D5d of `tests/test-verify-ledger.sh` is the survivor of
  an earlier mutation case (D5a), kept to pin bytes against characters.
