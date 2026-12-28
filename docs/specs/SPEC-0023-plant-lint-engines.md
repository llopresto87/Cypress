---
status: back-written
status_date: 2026-11-30
owner: architect
status_evidence: tests/test-grill-lint.sh, tests/test-spec-lint.sh, tests/test_graph_lint.py and tests/test_frontmatter_contract.py, each wired into tests/run.sh and written before this spec; every contract below is `covered` by a case those files already held on 2026-11-30, read for what it asserts. No case was written or changed for this spec
---

# SPEC-0023: the plant lint engines

## 0. Metadata

- **Identifier:** SPEC-0023-plant-lint-engines
- **Status:** see frontmatter (single home)
- **Owner:** architect
- **Date:** 2026-11-30
- **Last reviewed:** 2026-11-30
- **Related grill section:** none. The spec is back-written over shipped
  behavior; no plan of record carried these base rules
- **Related ADRs:** adr-0003-enforcement-layering-honesty (each engine is a
  detective check: it reports and fails a gate, it blocks nothing);
  adr-0015-cross-repository-decision-references (the qualified decision
  reference); adr-0020-a-plans-ledger-lives-beside-it (the ledger form and the
  seed layout); adr-0023-a-declarative-edit-is-proved-by-a-run (the `none —
  ...; proved by <run>` increment)
- **Related specs:** SPEC-0001-install-placement (where `install.sh` places
  each engine, and the reconcile that carries an engine onto an existing
  plant); SPEC-0002-routing-contract (what `graph-lint.py --plan` loads);
  SPEC-0003-per-prompt-injection (§6, the compact grammar `--plan` prints);
  SPEC-0005-cycle-economy (the contract kinds both linters read, the
  `--waves` and `--batches` reports, expertise inference);
  SPEC-0007-source-index (a consumer of `frontmatter.py`);
  SPEC-0010-spec-conversion (grafted engines lint as a fresh install does)
- **Related wiki pages:** none (stdlib Python only)
- **Design latitude:** none. Back-written over behavior that already ships:
  the owner decided on 2026-11-30 to pay the seed's spec debt found by the
  evidence-first conversion of the seed's own suite, with each contract
  stating what the code does today and what an existing test already asserts
- **Supersedes:** none
- **Superseded by:** none
- **Contract form:** kinds
- **Trust path:** no
- **Sign-offs:** none (back-written: there was no promotion to sign)

## 1. Summary

`install.sh` places four engines into every plant's `docs/graph/`:
`grill-lint.py` (the plan of record is a plan), `spec-lint.py` (every live
contract names its evidence), `graph-lint.py` (the node graph keeps its
invariants) and `frontmatter.py` (the one reader of the `---` block the other
three and several tools use). They run in somebody else's repository and they
decide whether that repository's gate is green, so their base rules are a
surface the seed's rule on its own specs requires a spec for. This spec states
those base rules as they ship, one contract per rule, each held by a case the
seed's suite already runs. What SPEC-0002 and SPEC-0005 already contract about
the same files is named in §2 and not restated.

## 2. Scope

- **In scope:**
  - `grill-lint.py`: the plan-shape gate over `docs/graph/plans/grill.md`
    (sections, §1 discovery, §5 research, §6 and §11 press verdicts, §9
    increment fields and dependency order, §14), the ledger form and its
    index, plan-to-spec alignment, decision citations, the fence rule, the
    seed layout through `--plan`, `--specs` and `--decisions`, `--list` and
    `--warn`.
  - `spec-lint.py`: the legacy coverage link (a slug in a test's code), the
    shape checks every spec meets whatever its form, the headline's account of
    drafts, `--slice`, the §10 row-cell count, the plan's `proved by <run>`,
    spec discovery, comment-only coverage and its ratchet.
  - `graph-lint.py`: the structural lint of `_schema.md` "The rules the linter
    enforces" as the cases hold it, `--warn`, the agreement of the seed copy
    with the installed copy, and the reason each skipped node carries in the
    `--plan` skip block.
  - `frontmatter.py`: the subset it reads, what it refuses, and the
    status-register reader held to it.
- **Out of scope:**
  - The contract kinds both linters read (`Contract form: kinds`, `Check:`,
    the §10 Covers link, the accepted-untested row), the `--waves` and
    `--batches` reports and the gate-unchanged replay over every recorded
    plan: SPEC-0005 (X360 to X377, X486 to X491, X540 to X544, X560 to X565,
    X941).
  - What `graph-lint.py --plan`, `--plan-json`, `--show` and `--eval` load,
    rank and score: SPEC-0002, with the printed grammar in SPEC-0003 §6.
    Expertise inference and the trust-claim readers: SPEC-0005.
  - Where the engines are placed and how an existing plant receives a newer
    one: SPEC-0001 and SPEC-0010.
  - `tests/fixtures/grill/scheduled_plan.py` refusing a file that is not a plan
    (case G4a): a seed-only fixture writer the suite checks on itself, never
    placed in a plant (§11).
  - The byte-identity of the `frontmatter.py` copies: a seed-lint check over
    the seed's own tree (FRONTMATTER_COPIES), not a plant behavior.
  - The rules a numbered schema rule names and no case asserts (§11).

## 3. User-facing behavior

A plant runs the four engines in its gate. Each prints one line per finding
and a one-line verdict, exits 0 when the gate passes and 1 when it fails, and
under `--warn` prints the same findings and exits 0 so a plant can adopt a rule
it has never been linted against. A finding names the file, the section or the
node, and what to do. A missing input is a SKIP, never a failure: no plan, no
specs directory.

## 4. Functional contracts

Every case runs a copy of the engine from `templates/knowledge-graph/` inside a
temporary directory laid out as a plant (`docs/graph/` beside its `plans/`,
`specs/`, `libraries/` and `nodes/`), or loads `frontmatter.py` in process.
The grill-lint cases start from one valid two-increment plan and one active
spec with two contracts, and change one thing per case; the numbered cases
have no label in code, so each Check line names the helper that asserts the
case and gives its number and the message it expects. Exit 1 is the gate
failing and exit 0 passing unless a contract says otherwise.

### grill-lint.py

### Contract: GRILL_LINT_VALID_PLAN_PASSES_AND_LISTS_ITS_GRAPH
- **Given:** a plan whose sixteen sections are populated, whose increments
  carry their fields in dependency order, and whose contracts match an active
  spec
- **When:** `grill-lint.py --list` runs
- **Then:** it exits 0 and prints each increment with its title and its
  dependencies, `2 Persist submissions  <- 1`
- **Check:** covered — tests/test-grill-lint.sh::expect_rc (case 1, `lint --list` on the valid plan)

### Contract: GRILL_LINT_DEPENDENCY_POINTS_BACK_TO_A_REAL_INCREMENT
- **Given:** increment 1 depending on increment 2, or on an increment 9 the
  plan does not hold
- **When:** the lint runs
- **Then:** it exits 1 naming `increment 1: depends on increment 2, listed
  after it`, or `increment 9, which does not exist`
- **Check:** covered — tests/test-grill-lint.sh::fails (case 2, the forward dependency; case 3, the missing increment)

### Contract: GRILL_LINT_ORDER_IS_DOCUMENT_ORDER
- **Given:** a plan where an increment numbered 3 is written between
  increments 1 and 2, and increment 2 depends on it
- **When:** the lint runs
- **Then:** it exits 0: a dependency is forward only when it is written after
  the increment that needs it, whatever the numbers
- **Check:** covered — tests/test-grill-lint.sh::append_order.py (case 18)

### Contract: GRILL_LINT_INCREMENT_FIELDS_ARE_PRESENT_AND_NOT_BLANK
- **Given:** an increment whose `Depends on:` is blank, or an increment file
  of the ledger form that lacks `Depends on:`
- **When:** the lint runs
- **Then:** it exits 1 naming ``increment 1: `Depends on:` is blank``, or
  naming `Depends on` for the ledger file
- **And:** the first active §0 floor requires a schedulable Phase on every
  row from there. Name a missing or invalid token by increment. Warn on older
  mixed rows. Refuse malformed, repeated, reversed or orphaned floors.
- **Check:** covered — tests/test-grill-lint.sh::fails (case 4, the blank field; case 17, the field missing from the increment's own file)

### Contract: GRILL_LINT_FENCED_FIELD_VALUE_IS_NOT_BLANK
- **Given:** a `Tests to write (RED):` label whose value is a fenced block
  indented under it
- **When:** the lint runs
- **Then:** it exits 0: the fence is the field's value
- **Check:** covered — tests/test-grill-lint.sh::expect_rc (case 26)

### Contract: GRILL_LINT_RESEARCH_COVERS_EVERY_LIBRARY_A_ROW_DEPENDS_ON
- **Given:** increment 2 depends on `docs/graph/libraries/sqlalchemy.md` and
  §5 does not name it
- **When:** the lint runs
- **Then:** it exits 1 naming `§5: silent about
  docs/graph/libraries/sqlalchemy.md, which increment 2 depends on`
- **Check:** covered — tests/test-grill-lint.sh::fails (case 5)

### Contract: GRILL_LINT_NAMED_LIBRARY_PAGE_EXISTS
- **Given:** a plan naming `docs/graph/libraries/redis.md`, which is not on
  disk
- **When:** the lint runs
- **Then:** it exits 1 naming `docs/graph/libraries/redis.md is named by the
  plan but does not exist`
- **Check:** covered — tests/test-grill-lint.sh::redis.md (case 6)

### Contract: GRILL_LINT_PLAN_AND_SPEC_CONTRACTS_ALIGN
- **Given:** an increment citing `SPEC-0001/REJECT_EVERYTHING`, which the
  spec does not declare, so the spec's `REJECT_BAD_SCHEMA` is cited nowhere
- **When:** the lint runs
- **Then:** it exits 1 naming `SPEC-0001/REJECT_EVERYTHING is not a` contract
  of the spec, and `contract REJECT_BAD_SCHEMA appears in no §9 increment`
- **Check:** covered — tests/test-grill-lint.sh::REJECT_EVERYTHING (case 7)

### Contract: GRILL_LINT_RETIRED_SPEC_IS_NOT_DEMANDED
- **Given:** a spec whose frontmatter reads `status: retired` and whose body
  reads `- **Status:** see frontmatter (single home)`, and a plan that cites
  only one of its two contracts
- **When:** the lint runs
- **Then:** it exits 0, warns `SPEC-0001 whose status is retired`, and does
  not report the uncited contract: the status is read from frontmatter
- **Check:** covered — tests/test-grill-lint.sh::case_retired_spec_status_from_frontmatter (S1)

### Contract: GRILL_LINT_MISNAMED_SPEC_FAILS
- **Given:** a Markdown file in the specs directory not named `SPEC-*.md`,
  beside an `index.md` and a `README.md`
- **When:** the lint runs
- **Then:** it exits 1 naming `misnamed spec, not checked:
  install-placement.md`, and names neither `index.md` nor `README.md`
- **Check:** covered — tests/test-grill-lint.sh::case_misnamed_spec_refused (M1)

### Contract: GRILL_LINT_NEXT_STEP_IS_ONE_ACTION
- **Given:** a §14 of two bullets
- **When:** the lint runs
- **Then:** it exits 1 naming `one action, not a list`
- **Check:** covered — tests/test-grill-lint.sh::fails (case 8)

### Contract: GRILL_LINT_DISCOVERY_LINE_CITES_OR_SAYS_NONE
- **Given:** a §1 line `- Existing tests inspected:` with nothing after it
- **When:** the lint runs
- **Then:** it exits 1 naming ``§1: `- Existing tests inspected:` has no path``
- **Check:** covered — tests/test-grill-lint.sh::fails (case 9)

### Contract: GRILL_LINT_VERIFY_MARKER_FAILS_IN_THE_PLAN_AND_WARNS_IN_DECISIONS
- **Given:** a `[verify]` marker in an increment's field, or in a §6 row
- **When:** the lint runs
- **Then:** the §9 marker exits 1 naming ``increment 2: carries `[verify]` ``;
  the §6 marker exits 0 with a `WARN §6` line
- **Check:** covered — tests/test-grill-lint.sh::fails (case 10; its §6 half through expect_rc)

### Contract: GRILL_LINT_FORM_PROSE_IS_NOT_A_POPULATED_SECTION
- **Given:** a §10 whose only line is a line of the installed
  `templates/grill.template.md`
- **When:** the lint runs
- **Then:** it exits 1 naming `§10: not populated`: the template's own lines
  are subtracted before a section counts as populated
- **Check:** covered — tests/test-grill-lint.sh::fails (case 11)

### Contract: GRILL_LINT_TOP_RISK_CARRIES_A_PRESS_VERDICT
- **Given:** a §11 risk table whose rows carry no press verdict, then the same
  table with `waived by owner 2026-09-09`
- **When:** the lint runs
- **Then:** the first exits 1 naming `§11: no risk carries a press verdict`;
  the second exits 0
- **Check:** covered — tests/test-grill-lint.sh::fails (case 13a)

### Contract: GRILL_LINT_ONE_WAY_OR_EXPENSIVE_DECISION_CARRIES_A_PRESS_VERDICT
- **Given:** a §6 row graded `one-way` or `expensive`, now or after a named
  milestone
- **When:** the lint runs
- **Then:** with no verdict it exits 1 naming the decision and its grade,
  ``§6: `Use the existing session factory` (reversible now → one-way after
  the first release) has no press verdict``
- **And:** it exits 0 when the row carries `could-not-refute` or `waived by
  owner`, when a plan line records the verdict for an ADR the row cites, when
  the row is struck through, and when the table sits in a fenced example; a
  verdict line naming another ADR than the one the row cites still fails
- **Check:** covered — tests/test-grill-lint.sh::ROW6 (case 13, eight plan states)

### Contract: GRILL_LINT_WARN_REPORTS_AND_EXITS_ZERO
- **Given:** a plan with a forward dependency
- **When:** `grill-lint.py --warn` runs
- **Then:** it exits 0
- **Check:** covered — tests/test-grill-lint.sh::expect_rc (case 12)

### Contract: GRILL_LINT_NO_PLAN_IS_A_SKIP
- **Given:** no `plans/grill.md` and no ledger
- **When:** the lint runs
- **Then:** it exits 0
- **Check:** covered — tests/test-grill-lint.sh::expect_rc (the last numbered case, labelled 13 a third time)

### Contract: GRILL_LINT_LEDGER_FORM_LINTS_AS_THE_INLINE_FORM
- **Given:** the valid plan in the ledger form: §9 an index of rows, each
  increment in its own file under `plans/grill/`
- **When:** the lint runs, with and without `--list`
- **Then:** its output equals the inline form's byte for byte and it exits 0;
  `--list` resolves the increments through the index
- **And:** a §9 progress table that repeats an increment already read owes
  no ledger path
- **And:** an index row with extra columns and its path in a markdown link
  still resolves (case 21, `link_row.py`)
- **Check:** covered — tests/test-grill-lint.sh::case_plant_layout_unchanged (G3f; cases 14 and 21 hold the list and the richer row)

### Contract: GRILL_LINT_INDEX_ROW_POINTS_AT_ITS_OWN_INCREMENT_FILE
- **Given:** an index row whose file is missing, or whose file is headed with
  another increment number than the row
- **When:** the lint runs
- **Then:** it exits 1 naming `increment 2`, or `index says increment 2`
- **Check:** covered — tests/test-grill-lint.sh::fails (case 15, the missing file; case 20, the number that differs)

### Contract: GRILL_LINT_INDEX_ROW_STAYS_INSIDE_THE_LEDGER
- **Given:** an index row whose path is absolute (`/tmp/plans/grill/x.md`) or
  sits beside the ledger (`other/grill/x.md`), each pointing at a readable
  increment file
- **When:** the lint runs
- **Then:** it exits 1 naming `points outside plans/grill/`
- **Check:** covered — tests/test-grill-lint.sh::fails (cases 19 and 19b)

### Contract: GRILL_LINT_UNINDEXED_INCREMENT_FILE_FAILS
- **Given:** a Markdown file under the ledger that no index row names, under
  any name and at any depth (`plans/grill/2026/inc-99.md`)
- **When:** the lint runs
- **Then:** it exits 1 naming `inc-99.md is not indexed`
- **Check:** covered — tests/test-grill-lint.sh::inc-99.md (case 22)

### Contract: GRILL_LINT_INCREMENT_HEADING_OUTSIDE_SECTION_9_FAILS
- **Given:** a well-formed `### Increment 9` under a `## 16.` section
- **When:** the lint runs
- **Then:** it exits 1 naming `outside §9`
- **Check:** covered — tests/test-grill-lint.sh::fails (case 25)

### Contract: GRILL_LINT_FENCED_EXAMPLE_IS_NOT_THE_PLAN
- **Given:** an `### Increment` heading or a `## 9.` header inside a fenced
  block, before §10 or after §15
- **When:** the lint runs
- **Then:** it exits 0, under the CommonMark fence rule: `~~~` and three
  backticks do not close each other, a shorter run does not close a longer
  one, a line with an info string does not close a fence, an unclosed fence
  runs to the end of the file, and CRLF line ends read as LF
- **Check:** covered — tests/test-grill-lint.sh::fence_ok (cases 24 and 27 to 32)

### Contract: GRILL_LINT_CITED_DECISION_IS_FILED
- **Given:** a §6 row citing `ADR-0002`
- **When:** the lint runs with no decision of that number, then with
  `decisions/adr-0002-session-factory.md` at `status: proposed`, then with it
  renamed `0002-session-factory.md`
- **Then:** the first exits 1 naming `ADR-0002 is named by the plan but is not
  filed`; the other two exit 0
- **Check:** covered — tests/test-grill-lint.sh::ADR-0002 (case 23)

### Contract: GRILL_LINT_EXTERNAL_DECISION_IS_REPORTED_NOT_RESOLVED
- **Given:** a plan citing `seed:ADR-0009` twice and no local ADR-0009
- **When:** the lint runs
- **Then:** it exits 0 and prints one line naming `seed:ADR-0009` as external
  and not checked
- **Check:** covered — tests/test-grill-lint.sh::case_external_decision_reported (G1a)

### Contract: GRILL_LINT_SEED_LAYOUT_LINTS_IN_PLACE
- **Given:** a plan at `docs/plans/round.md` with its ledger in
  `docs/plans/round/`, linted with `--plan`, `--specs` and `--decisions`
- **When:** the lint runs with `--list`
- **Then:** it exits 0 and prints `2 Persist the round <- 1`
- **And:** an unindexed `increment-09-stray.md` in that ledger fails naming
  it (G3b), and an absolute index row fails naming `increment 2 points
  outside` (G3c)
- **Check:** covered — tests/test-grill-lint.sh::case_seed_ledger_lints_in_place (G3a)

### Contract: GRILL_LINT_SPECS_FLAG_NAMES_THE_SPEC_HOME
- **Given:** the seed layout linted with `--specs`, and a decoy spec in the
  plant's `docs/graph/specs/` beside the engine
- **When:** the lint runs, then runs again with an increment citing
  `SPEC-0042/ROUND_NOWHERE`
- **Then:** the first exits 0 and prints no line naming `SPEC-0042`, the
  number the decoy and the seed fixture share; the second
  exits 1 naming `SPEC-0042/ROUND_NOWHERE is not a` contract, `invents a
  contract`
- **Check:** covered — tests/test-grill-lint.sh::case_seed_ledger_contract_from_specs_flag (G3d)

### Contract: GRILL_LINT_DECISIONS_FLAG_NAMES_THE_DECISION_HOME
- **Given:** the seed layout linted with `--decisions`, and no
  `docs/graph/decisions/` beside the engine
- **When:** the lint runs
- **Then:** it exits 0 and does not report the plan's `ADR-0007` as unfiled
- **Check:** covered — tests/test-grill-lint.sh::case_seed_ledger_decision_from_decisions_flag (G3e)

### spec-lint.py

The spec-lint cases write their specs with the suite's `spec` helper: a
legacy spec (no `Contract form` line) with frontmatter status, the template's
body status line, §0 sign-offs, one contract per slug, a §7 failure, a §9
criterion per slug and a §10 row per slug. A legacy contract is covered when a
file the `TEST_GLOBS` read carries its slug in code.

### Contract: SPEC_LINT_UNCOVERED_LIVE_CONTRACT_FAILS
- **Given:** an active spec with two contracts, a test file carrying only one
  slug, and a superseded spec whose contract no test carries
- **When:** `spec-lint.py` runs
- **Then:** it exits 1 naming `REJECT_BAD_SCHEMA` and not the superseded
  spec's slug; once a test carries the second slug it exits 0 (case 3)
- **Check:** covered — tests/test-spec-lint.sh::REJECT_BAD_SCHEMA (case 1; case 3 for the pass)

### Contract: SPEC_LINT_WARN_EXITS_ZERO
- **Given:** the uncovered contract of the case above
- **When:** `spec-lint.py --warn` runs
- **Then:** it exits 0
- **Check:** covered — tests/test-spec-lint.sh::run_rc (case 2)

### Contract: SPEC_LINT_ZERO_TEST_FILES_IS_A_GREEN_LIE
- **Given:** live contracts and no file the test globs match
- **When:** the lint runs
- **Then:** it exits 1 and the verdict says `green lie`
- **Check:** covered — tests/test-spec-lint.sh::run_rc (case 4)

### Contract: SPEC_LINT_SLUG_MATCH_IS_BOUNDED
- **Given:** contracts `PARSE_JSON` and `PARSE_JSON_STRICT`
- **When:** the tests carry `PARSE_JSON_STRICT`, or an unregistered
  `PARSE_JSON_V2`, or the snake-case test names `test_parse_json_strict` and
  `test_parse_json_v2`
- **Then:** `PARSE_JSON` stays uncovered (exit 1, named) and a longer slug
  credits no prefix; `test_parse_json_strict` covers `PARSE_JSON_STRICT`, and
  with `test_parse_json` beside it the lint exits 0
- **Check:** covered — tests/test-spec-lint.sh::PARSE_JSON_STRICT (cases 5 and 5b to 5e)

### Contract: SPEC_LINT_FRONTMATTER_STATUS_DECIDES_LIVENESS
- **Given:** a spec whose frontmatter reads `status: active` and whose body
  reads `- **Status:** see frontmatter (single home)`, with no test carrying
  its contract
- **When:** the lint runs
- **Then:** it exits 1 naming the contract: the spec is live, read from
  frontmatter
- **Check:** covered — tests/test-spec-lint.sh::FRONT_ONLY (case 6)

### Contract: SPEC_LINT_UNSIGNED_DRAFT_OWES_NO_ROWS
- **Given:** a draft nobody signed, with an empty §10
- **When:** the lint runs
- **Then:** it exits 0: the draft is shape-checked and owes no §10 row and no
  coverage
- **Check:** covered — tests/test-spec-lint.sh::run_rc (case 7)

### Contract: SPEC_LINT_SIGNED_OR_LIVE_SPEC_OWES_A_ROW_PER_CONTRACT
- **Given:** a draft signed by product, architect and tester, whose §10 lacks
  the row of `SHAPE_B`
- **When:** the lint runs
- **Then:** it exits 1 naming `contract SHAPE_B has no §10 test-mapping row
  (signed`
- **Check:** covered — tests/test-spec-lint.sh::SHAPE_B (case 8)

### Contract: SPEC_LINT_ACTIVE_SPEC_MUST_BE_SIGNED
- **Given:** a spec at `status: active` with no sign-off ticked
- **When:** the lint runs
- **Then:** it exits 1 naming `status active but unsigned by product,
  architect, tester`
- **And:** a `#` standing alone starts a comment on the sign-off line, an
  issue number such as `#12` does not. A heading inside a code fence is no
  section, so it is never a duplicate
- **Check:** covered — tests/test-spec-lint.sh::run_rc (case 9)

### Contract: SPEC_LINT_DUPLICATE_SLUG_FAILS
- **Given:** a spec declaring `### Contract: SHAPE_A` twice
- **When:** the lint runs
- **Then:** it exits 1 naming `contract SHAPE_A is declared twice`
- **Check:** covered — tests/test-spec-lint.sh::run_rc (case 10)

### Contract: SPEC_LINT_CRITERION_MAPS_TO_A_DECLARED_CONTRACT
- **Given:** a §9 criterion that `maps to SHAPE_GHOST`, which the spec does
  not declare
- **When:** the lint runs
- **Then:** it exits 1 naming `§9 maps to SHAPE_GHOST, which is not a`
  contract of the spec
- **And:** a hyphenated label after `maps to` (`AC-P23`) is not read as a
  contract slug (case 12c)
- **Check:** covered — tests/test-spec-lint.sh::SHAPE_GHOST (case 11)

### Contract: SPEC_LINT_IMPLEMENTED_SPEC_HAS_NO_OPEN_ROW
- **Given:** an implemented spec with a §10 row still `red`, then with every
  row `green`
- **When:** the lint runs
- **Then:** the first exits 1 naming ``implemented, but §10 row SHAPE_B is
  `red` ``; the second exits 0
- **And:** a mapping table with no `Status` or `State` column is read from
  its last cell
- **Check:** covered — tests/test-spec-lint.sh::run_rc (case 12)

### Contract: SPEC_LINT_HEADLINE_NAMES_EVERY_UNCHECKED_DRAFT
- **Given:** a tree whose only spec is a draft, then the same draft beside a
  covered live spec
- **When:** the lint runs
- **Then:** both exit 0 and the verdict line says `not coverage-checked` and
  names `SPEC-0006-onlydraft`, the PASS headline included
- **Check:** covered — tests/test-spec-lint.sh::SPEC-0006-onlydraft (cases 14 and 14b)

### Contract: SPEC_LINT_TESTED_DRAFT_WARNS_OF_A_MISSED_PROMOTION
- **Given:** a draft whose slug a test already carries
- **When:** the lint runs
- **Then:** it exits 0 with a WARN naming the draft and its promotion, and
  no defect line
- **And:** under `--uncovered-budget 1` with one live debt the WARN leaves the
  exit at 0 (case 15b); the same spec active and covered prints no promotion
  WARN and `PASS — 1 live contract(s) covered` (case 16); a draft re-declaring
  a live spec's slug draws no promotion WARN (case 16b)
- **Check:** covered — tests/test-spec-lint.sh::DRAFT_ONLY_THING (case 15; 15b, 16 and 16b)

### Contract: SPEC_LINT_NO_SPECS_DIRECTORY_IS_A_SKIP
- **Given:** no `docs/graph/specs/`
- **When:** the lint runs
- **Then:** it exits 0
- **And:** `--root DIR` without `--specs` reads `DIR/docs/graph/specs`, and the
  SKIP line names the directory it looked for. A named `--root` or `--specs`
  that is not a directory exits 1 (case 12b)
- **Check:** covered — tests/test-spec-lint.sh::run_rc (case 13)

### Contract: SPEC_LINT_SLICE_PRINTS_ONE_BLOCK
- **Given:** a spec with a sub-heading inside a contract block and a
  contract heading inside a fence
- **When:** `spec-lint.py --slice SLUG` runs
- **Then:** it prints the `### Contract:` or `### Failure:` block up to the
  next heading of the same or a higher level, the sub-heading included and the
  next contract left out; a heading inside a fence is text, and a `~~~` line
  inside a backtick fence does not close it
- **Check:** covered — tests/test-spec-lint.sh::slice-block

### Contract: SPEC_LINT_SLICE_PRINTS_THE_ROWS_AND_POINTERS
- **Given:** the same spec, whose slug has rows in two §10 tables and a row
  in an §11 table
- **When:** `--slice`, `--slice --refs` and `--slice --lines` run
- **Then:** the slice prints the §10 rows only, each under its own table
  header; `--refs` prints `file:line` pointers to the §6 and §7 headings the
  block cites, never their text; `--lines` prints `file:start-end` ranges for
  each block and each §10 row, and no text
- **And:** in a multi-slug `--refs --body` read, each file supplies each
  requested block once. Show shared §9 lines and §10 rows once by source
  position under their own file and table. Each citation keeps its pointer.
  The first citation supplies the bounded body and any continuation range.
  Print overlapping reference bodies once per source line. Another read
  starts fresh.
- **And:** match §9 by explicit target or exact legacy name. Read §10
  cells with the same table parser as the gate, including escaped pipes
  and optional outer pipes. Keep a standalone row without adding a header.
  Ignore fenced examples when selecting criteria and rows.
- **Check:** covered — tests/test-spec-lint.sh::slice-rows

### Contract: SPEC_LINT_SLICE_EXIT_NAMES_WHAT_IT_FOUND
- **Given:** a slug no spec declares beside one it does, a slug declared only
  inside a fence, a slug two specs declare, and no slug at all
- **When:** `--slice` runs on each
- **Then:** the unknown slug exits 1, prints the found block and names the
  unknown one on stderr; the fenced one exits 1; the shared one exits 0 and
  names both files on stderr; no slug exits 2
- **Check:** covered — tests/test-spec-lint.sh::slice-exit

### Contract: SPEC_LINT_ROW_CELL_COUNT_MATCHES_ITS_HEADER
- **Given:** a §10 row with one cell fewer, or one more, than its header
- **When:** the lint runs
- **Then:** it exits 1 with one finding line naming the spec, the row's line
  and both counts
- **And:** an escaped `\|` is one cell, and a table whose rows drop their
  outer pipes is read as GFM reads it, so neither is miscounted
  (case_row_escaped_pipe_is_one_cell, G2c and G2d)
- **Check:** covered — tests/test-spec-lint.sh::case_row_one_cell_fewer (G2a and G2b)

### Contract: SPEC_LINT_PLAN_RUN_PROVES_A_NO_TEST_INCREMENT
- **Given:** a plan increment reading `Tests to write (RED): none — <why>;
  proved by <run>` that names a live contract no test carries
- **When:** the lint runs
- **Then:** it exits 0 and reports the contract as proved by a run; the same
  increment reading `none — consolidation` leaves the contract uncovered
  (exit 1)
- **And:** a `none — ...; proved by` increment cannot cover a contract another
  increment plans a test for: it stays uncovered until a test carries it (P2)
- **Check:** covered — tests/test-spec-lint.sh::P1 (P2 for the stub)

### Contract: SPEC_LINT_MISNAMED_SPEC_FAILS
- **Given:** a specs directory holding `install-placement.md`, `index.md` and
  `README.md`
- **When:** the lint runs, and `--slice` runs
- **Then:** both exit 1 naming `misnamed spec, not checked:
  install-placement.md`; neither names `index.md` or `README.md`, and the
  lint prints no PASS
- **Check:** covered — tests/test-spec-lint.sh::M1

### Contract: SPEC_LINT_COMMENT_IS_NOT_COVERAGE
- **Given:** a live contract whose slug only a comment carries (`#` in Python,
  `//` and `/* */` in TypeScript), and one carried in code
- **When:** the lint runs, and `--list` runs
- **Then:** it exits 0 with `WARN COMMENT_ONLY_THING ...: only a comment
  carries it`, the headline counts one covered and one more carried only by a
  comment, and `--list` marks it `COMMENT ONLY, not coverage`
- **And:** a slug inside a shell string after a `#` is code, not a comment,
  and counts as covered
- **Check:** covered — tests/test-spec-lint.sh::C1

### Contract: SPEC_LINT_COMMENT_ONLY_COUNT_IS_RATCHETED
- **Given:** one comment-only contract
- **When:** the lint runs with `--comment-only-budget` 1, 0, 2, and with no
  number
- **Then:** at 1 it exits 0 naming the recorded budget; at 0 it exits 1,
  above the budget; at 2 it exits 1, the count shrank and the record did not;
  with no number it exits 1 saying `comment-only-budget needs a number`
- **And:** it holds beside an uncovered backlog inside `--uncovered-budget`
- **Check:** covered — tests/test-spec-lint.sh::C2

### graph-lint.py

The graph-lint cases build a temporary graph with the engine, its
`frontmatter.py`, an `index.md` listing the nodes, and nodes whose
`est_tokens` the fixture measures as the engine does. Numbers in brackets are
the `_schema.md` rule each contract holds.

### Contract: GRAPH_LINT_ID_PREFIX_MATCHES_KIND
- **Given:** the shipped `KIND_PREFIX = {}`, or a mapping
  `{"subsystem": "sub"}`
- **When:** the lint runs [3]
- **Then:** with no mapping a node `sub.alpha` of kind `subsystem` fails
  naming `does not match kind` and the id, and `subsystem.alpha` passes; under
  the mapping `sub.alpha` passes, `subsystem.alpha` fails naming the
  effective `'sub.'` prefix, and an unmapped kind keeps the identity rule
- **Check:** covered — tests/test_graph_lint.py::test_identity_mismatched_prefix_fails
  (with test_mapped_prefix_mapped_id_passes, test_mapped_prefix_literal_kind_id_fails,
  test_unmapped_kind_keeps_identity_under_a_mapping)

### Contract: GRAPH_LINT_MACHINERY_KIND_MATCHES_ITS_DIRECTORY
- **Given:** a machinery node under `protocols/`, `skills/`, `agents/` or
  `method/`
- **When:** the lint runs
- **Then:** a node whose kind names its directory passes; `skill.context-router`
  under `protocols/` fails naming `does not match its directory`; a filename's
  `NN-` ordering prefix (`00-orchestrator.md`) is stripped before the id is
  compared
- **Check:** covered — tests/test_graph_lint.py::test_machinery_kind_must_match_directory
  (with test_machinery_node_in_kind_dir_passes, test_machinery_filename_nn_prefix_is_stripped)

### Contract: GRAPH_LINT_ID_IS_DECLARED_ONCE
- **Given:** a project node and a machinery node with the same id
- **When:** the lint runs [2]
- **Then:** it fails naming `declared by 2 files`
- **Check:** covered — tests/test_graph_lint.py::test_duplicate_id_fails

### Contract: GRAPH_LINT_EVERY_NODE_IS_REACHABLE_OR_LISTED
- **Given:** a node no edge from the root reaches
- **When:** the lint runs [7]
- **Then:** it fails naming the node `unreachable` unless `index.md` lists its
  id exactly: an index string the id only prefixes (`subsystem.orphaned-thing`)
  or a dotted child of it (`subsystem.orphan.child`) is not a listing
- **And:** a node reached only through a `composes:` edge, unlisted, passes
  (test_reachable_only_through_composes_passes)
- **Check:** covered — tests/test_graph_lint.py::test_prefix_of_longer_string_is_not_listed
  (with test_dotted_child_id_is_not_the_parent, test_exact_listing_still_counts)

### Contract: GRAPH_LINT_PRE_GROWTH_GRAPH_LINTS_WITHOUT_A_ROOT
- **Given:** a graph with no root node
- **When:** the lint runs [7]
- **Then:** machinery nodes `index.md` lists pass; an unlisted node whose id
  only prefixes a listed one fails naming it; two unlisted nodes that peer
  each other fail; a project node with no root fails naming `missing root
  node`
- **Check:** covered — tests/test_graph_lint.py::test_pregrowth_machinery_only_graph_lints_without_root
  (with test_pregrowth_prefix_collision_is_not_listed, test_pregrowth_orphan_island_fails,
  test_project_node_still_requires_root)

### Contract: GRAPH_LINT_ARTIFACT_RESOLVES_BENEATH_THE_GRAPH
- **Given:** a node with an `artifacts:` edge
- **When:** the lint runs [9]
- **Then:** it passes while the file exists under `docs/graph/` and fails
  naming `artifacts → missing docs/graph/<path>` once it is gone; a `../`
  path fails naming `path escapes docs/graph/`
- **And:** containment reads the path, not the resolved file: under a
  `templates/` that is a symlink out of the graph, an edge through the link
  passes, and a dangling edge through it fails as missing, not as an escape
  (test_symlinked_templates_edge_is_not_an_escape)
- **Check:** covered — tests/test_graph_lint.py::test_missing_artifacts_path_fails

### Contract: GRAPH_LINT_VERSION_PIN_IN_A_BODY_IS_A_LEAK
- **Given:** a non-machinery node whose body names a release
- **When:** the lint runs [10]
- **Then:** `v2.7.2`, `draft-07`, `RFC 8259`, `STD 90` and `0.29-gfm` each
  fail naming `version pin`, and each of the last four is named in the
  finding
- **And:** `SPEC-0002 v0.2.0` (a spec revision), `§5.4` (a section reference)
  and an identifier inside a code span pass
- **Check:** covered — tests/test_graph_lint.py::testGRAPH_LINT_NON_DOTTED_RELEASE_IN_BODY_IS_A_LEAK
  (with test_v_prefixed_semver_is_caught, test_spec_revision_citation_is_not_a_pin,
  test_section_reference_is_not_a_pin, testGRAPH_LINT_NON_DOTTED_RELEASE_IN_A_CODE_SPAN_IS_STILL_EXEMPT)

### Contract: GRAPH_LINT_VERSION_PIN_IN_AN_ASSERTION_KEY_IS_A_LEAK
- **Given:** a release identifier in a node's frontmatter
- **When:** the lint runs [10]
- **Then:** in `title:` it fails naming `version pin`, the node and the key
  `title`; in `load_when:` (`draft-07`, `bash 3.2 floor`) it is a routing
  keyword and passes
- **Check:** covered — tests/test_graph_lint.py::testGRAPH_LINT_FRONTMATTER_ASSERTION_PIN_IS_A_LEAK
  (with testGRAPH_LINT_LOAD_WHEN_KEYWORD_IS_NOT_A_LEAK)

### Contract: GRAPH_LINT_BUDGET_MEASURES_THE_WHOLE_FILE
- **Given:** a node with sixty triggers and a short body, whose `est_tokens`
  is the body's figure and less than half the whole file's
- **When:** the lint runs [11]
- **Then:** it fails, and the verdict `est_tokens=<n> but ... ~<m>` names the
  whole file's figure (words times 1.35, frontmatter included) and no body
  figure
- **Check:** covered — tests/test_graph_lint.py::testGRAPH_LINT_BUDGET_COUNTS_FRONTMATTER

### Contract: GRAPH_LINT_STATUS_IS_A_KIND_VALUE_WITH_ITS_COMPANIONS
- **Given:** a node with `status:` in its frontmatter
- **When:** the lint runs [12]
- **Then:** `status: greenish` exits 1 naming `status 'greenish' not in`;
  `status: closed` with no `status_evidence` exits 1 naming `requires
  'status_evidence'`; `status: open` with an `owner` exits 0
- **Check:** covered — tests/test_graph_lint.py::test_status_vocabulary_is_controlled
  (with test_closed_requires_evidence, test_open_with_owner_passes)

### Contract: GRAPH_LINT_BODY_STATUS_MAY_NOT_DISAGREE
- **Given:** a node whose frontmatter reads `status: open` and whose body
  `## Status` reads `closed`
- **When:** the lint runs [12]
- **Then:** it exits 1 naming `one home`
- **Check:** covered — tests/test_graph_lint.py::test_body_status_may_not_disagree

### Contract: GRAPH_LINT_DEVIATION_IS_STANDING_WITH_ITS_KEYS
- **Given:** a `deviation` node at `status: open`, then one at `status:
  standing` with `departs_from`, `reason`, `scope`, `ends_when` and
  `recorded_in`
- **When:** the lint runs [13]
- **Then:** the first exits 1 naming `deviation status must be 'standing' or
  'closed'`; the second exits 0
- **And:** the second node at `status: closed` exits 0 with a
  `status_evidence`, which names what fired its `ends_when`, and 1 without one
- **Check:** covered — tests/test_graph_lint.py::test_deviation_kind_requires_standing_and_keys
  (with test_deviation_closed_with_evidence_passes, test_deviation_closed_without_evidence_fails)

### Contract: GRAPH_LINT_PLANT_BLOCK_IS_COMPLETE
- **Given:** an `index.md` with no `plant:` block, on an adopted plant and on
  a grown one (`grown: true`)
- **When:** the lint runs [14]
- **Then:** the adopted plant exits 0 with ``warning: index.md: missing
  `plant:` block``; the grown plant exits 1 naming the missing block
- **And:** on a grown plant a placeholder followed by an inline comment
  (`<bcp47>  # x`) exits 1 naming `plant block not yet declared for
  comment_language`, and an `environment_class` outside the vocabulary exits 1
  naming `environment_class 'sorta-prod' not in`
- **And:** a plant with a `.cypress/coverage.json` whose `index.md` reads
  `grown: false` is still linted as grown, and exits 0 with a warning naming
  the stale flag; with `grown: true` there is no such warning
- **Check:** covered — tests/test_graph_lint.py::test_plant_block_missing_warns_on_adopted_fails_on_grown
  (with test_plant_commented_placeholder_is_not_declared, test_plant_environment_class_is_controlled,
  test_coverage_record_with_grown_false_warns, test_coverage_record_with_grown_true_does_not_warn)

### Contract: GRAPH_LINT_COMPOSES_RESOLVES_BETWEEN_EXPERTISE_NODES
- **Given:** an expertise family (a parent composing two children that each
  require it)
- **When:** one edge of it is changed and the lint runs [15]
- **Then:** a `composes:` target no node declares exits 1 naming `composes →
  unknown node 'expertise.ghost'`; a node composing itself names `composes →
  itself`; a subsystem that composes, and an expertise node composing a
  subsystem, each name `composes joins expertise nodes only`, the second also
  naming `composes to subsystem.orders`
- **Check:** covered — tests/test_graph_lint.py::test_composes_target_must_resolve
  (with test_composes_self_edge_fails, test_composes_only_between_expertise_nodes,
  test_composes_target_end_must_be_expertise)

### Contract: GRAPH_LINT_COMPOSES_IS_ACYCLIC
- **Given:** a child that composes its parent, and the unchanged family where
  the parent composes the child and the child requires the parent
- **When:** the lint runs [16]
- **Then:** the first exits 1 naming `composes cycle:`; the second exits 0
  and names no cycle, because the union of `requires` and `composes` is not
  checked
- **Check:** covered — tests/test_graph_lint.py::test_composes_cycle_fails
  (with test_requires_composes_pair_is_not_a_cycle)

### Contract: GRAPH_LINT_REQUIRED_EXPERTISE_COMPOSES_ITS_CHILD
- **Given:** a child expertise node that requires its parent, which no longer
  lists it in `composes:`
- **When:** the lint runs [17]
- **Then:** it exits 1 naming `does not compose it` and the child
- **Check:** covered — tests/test_graph_lint.py::test_child_requires_parent_needs_reciprocal_composes

### Contract: GRAPH_LINT_EXPERTISE_NODE_HAS_A_DEPTH_EDGE
- **Given:** an expertise node with no `libraries:` and no `artifacts:` edge
- **When:** the lint runs [18]
- **Then:** it exits 1 naming `routes to nothing`
- **Check:** covered — tests/test_graph_lint.py::test_expertise_without_depth_edge_fails

### Contract: GRAPH_LINT_VERSIONED_EXPERTISE_SLUG_IS_A_COMPOSED_CHILD
- **Given:** `expertise.dotnet-10`, which `expertise.dotnet` composes, and
  `expertise.orphan-10`, which nothing composes
- **When:** the lint runs [19]
- **Then:** the first graph exits 0; the second exits 1 naming
  `version-qualified expertise slug`
- **Check:** covered — tests/test_graph_lint.py::test_versioned_slug_only_as_composed_child

### Contract: GRAPH_LINT_OVERLAPPING_TRIGGER_WARNS
- **Given:** two sibling children sharing one trigger phrase, or a child
  trigger most of the graph also carries
- **When:** the lint runs
- **Then:** it warns `is shared with`, or `too generic` naming the term
  (`'pipeline'`); a family whose per-major children carry the parent's
  words and the `0` of `net8.0` exits 0 with no `is shared with` warning
- **Check:** covered — tests/test_graph_lint.py::test_shared_sibling_trigger_warns

### Contract: GRAPH_LINT_FRONTMATTER_PARSES_UNDER_A_STRICT_LOADER
- **Given:** a node whose unquoted `title:` carries an inner `: `
- **When:** the lint runs [20]
- **Then:** it fails naming `strict-YAML loader`; the same clause written with
  ` - ` passes
- **Check:** covered — tests/test_graph_lint.py::test_inner_colon_space_in_title_is_caught
  (with test_reworded_title_passes)

### Contract: GRAPH_LINT_INGESTED_LIBRARY_PAGE_IS_PINNED_AND_DATED
- **Given:** a library page carrying a `## 0. Pin` heading
- **When:** the lint runs
- **Then:** a page with an exact version, a dated `Last reviewed` and an index
  row passes; a placeholder version (`<exact>`) fails naming `no exact
  version`; `YYYY-MM-DD` fails naming `Last reviewed`; a page with no `## 0.
  Pin` heading owes none of this and passes with no index row
- **Check:** covered — tests/test_graph_lint.py::test_placeholder_version_fails
  (with test_shaped_page_passes, test_undated_review_fails, test_bare_fixture_page_owes_nothing)

### Contract: GRAPH_LINT_INGESTED_LIBRARY_PAGE_IS_REGISTERED
- **Given:** an ingested library page and a `libraries/index.md`
- **When:** the lint runs [21]
- **Then:** it fails naming `libraries/<page>.md: no row` when the index
  names the page only as a substring of a longer sibling's row, a column
  header or prose, when the row sits under a heading marked `pending`,
  `planned`, `unwritten`, `not yet`, `to ingest`, `backlog` or `TODO`, or
  when there is no row
- **And:** it passes on the page's own row beside a longer sibling, a named
  cell with no link, a link whose target is `zamber.md`, `./zamber.md`,
  `<zamber.md>`, `libraries/zamber.md` or `zamber.md#pin`, a row cased
  differently from the file, an index with no headings, and a section after a
  pending one
- **Check:** covered — tests/test_graph_lint.py::test_substring_of_a_longer_sibling_row_is_not_a_row
  (with test_that_same_page_with_its_own_row_passes, test_substring_of_a_header_or_prose_is_not_a_row,
  test_a_row_under_a_pending_heading_is_not_registration, test_missing_index_row_fails)

### Contract: GRAPH_LINT_WARN_REPORTS_EVERY_FINDING_AND_EXITS_ZERO
- **Given:** a graph with an unregistered ingested page, and a clean graph
- **When:** `graph-lint.py --warn` runs
- **Then:** both exit 0; the first prints the finding and `reported, not
  enforced`; the second prints `graph-lint: OK` and not `reported, not
  enforced`
- **Check:** covered — tests/test_graph_lint.py::test_warn_reports_the_same_finding_and_exits_zero
  (with test_warn_does_not_invent_a_pass)

### Contract: GRAPH_LINT_SEED_AND_PLANT_COPIES_AGREE
- **Given:** the seed's `graph-lint.py` and the copy a fresh `install.sh
  claude-code` placed, run on one graph whose node pins a release in its
  title and its body
- **When:** each copy lints it
- **Then:** both exit with the same non-zero code and print the same
  non-empty set of error lines
- **Check:** covered — tests/test_graph_lint.py::testGRAPH_LINT_SEED_COPY_AGREES_WITH_PLANT_COPY

### Contract: GRAPH_PLAN_SKIP_BLOCK_NAMES_WHY_A_NODE_STAYED_OUT
- **Given:** an expertise family whose parent loads, a child the task names
  no piece of, and a peer of a loaded subsystem
- **When:** `graph-lint.py --plan "<task>"` runs
- **Then:** the output holds the `skip (cross only if the task needs it):`
  block, listing the child under ` composed by expertise.dotnet, no specific
  term: ` and the peer as a peer of `subsystem.orders`
- **And:** which nodes load is SPEC-0002's (COMPOSED_CHILD_NEEDS_ITS_OWN_PHRASE),
  and the grammar of the block is SPEC-0003 §6; this contract holds only that
  a node left out is listed with its reason
- **Check:** covered — tests/test_graph_lint.py::test_plan_reports_not_loaded_with_reason
  (with test_plan_leaves_the_unnamed_sibling_with_a_reason)

### frontmatter.py

### Contract: FRONTMATTER_READS_SCALARS_LISTS_AND_ONE_LEVEL_OF_NESTING
- **Given:** a `---` block holding a nested mapping (`plant:` with two keys),
  a block list, an inline list, quoted scalars and an integer
- **When:** `frontmatter.parse(text, where)` reads it
- **Then:** the mapping is a dict of its values, both lists are lists of
  strings, a quoted value loses its quotes, `max_spawn_depth: 2` is the
  integer 2, and the body after the closing `---` is returned unchanged
- **And:** a comment after `plant:` leaves the map open for its indented keys
- **And:** `graph-lint.py` still reads a plant fact written as an inline list
  or a number as declared
- **Check:** covered — tests/test_frontmatter_contract.py::test_a_nested_mapping_keeps_its_values
  (with test_a_block_list_parses, test_quoting_protects_a_hash_and_a_bracket,
  test_integers_are_coerced_and_the_body_survives)

### Contract: FRONTMATTER_COMMENT_IS_TWO_SPACES_AND_A_HASH
- **Given:** `title: fix #42 in the parser`, `tier: 2  # the contained lane`
  and `name: "a  # b"`
- **When:** the reader reads them
- **Then:** the title keeps `#42`, the tier is 2, and the quoted name keeps
  `  # b`: only an unquoted value's two spaces and a hash open a comment
- **Check:** covered — tests/test_frontmatter_contract.py::test_a_trailing_double_space_comment_is_stripped
  (with test_a_hash_inside_a_value_is_content, test_quoting_protects_a_hash_and_a_bracket)

### Contract: FRONTMATTER_REPEATED_KEY_IS_LAST_WINS
- **Given:** `status: draft` then `status: active` in one block
- **When:** the reader reads it
- **Then:** `status` is `active`
- **Check:** covered — tests/test_frontmatter_contract.py::test_a_repeated_key_is_last_wins

### Contract: FRONTMATTER_REFUSES_A_SHAPE_IT_DOES_NOT_KNOW
- **Given:** a value continued on an indented second line, or a block with no
  closing `---`
- **When:** the reader reads it
- **Then:** it raises `FrontmatterError`; it does not keep the first line and
  drop the rest
- **Check:** covered — tests/test_frontmatter_contract.py::test_a_multi_line_value_is_refused
  (with test_an_unterminated_block_is_refused)

### Contract: FRONTMATTER_STATUS_REGISTER_READS_LIKE_THE_SHARED_READER
- **Given:** seven texts: a plain value, a value holding `3:1`, an empty key
  followed by another, a block list, a boolean word, a file with no
  frontmatter, and an unterminated block
- **When:** `tools/status-register.py` and `frontmatter.py` each read them
- **Then:** the two give the same mapping, and status-register gives nothing
  where the shared reader refuses
- **And:** status-register keeps its own tolerant reader for one shape the
  shared reader refuses: a value continued on an indented line is read as its
  first line (test_the_unshared_reader_is_named_and_still_tolerant; §11)
- **Check:** covered — tests/test_frontmatter_contract.py::test_status_register_reads_like_the_shared_reader

## 5. Non-functional requirements

- **Compatibility:** stdlib Python 3 only, no third-party package: each engine
  runs in a repository the seed does not own. `graph-lint.py` loads
  `frontmatter.py` from beside itself and writes no `__pycache__` into
  `docs/graph/`.
- **Reliability:** an engine never passes over a set it did not read. A
  misnamed spec, zero test files, an unindexed increment file and an increment
  heading outside §9 each fail by name (§7).

## 6. Data shapes

Exit codes, the same for the three linters: 0 the gate passes, or `--warn` was
given, or the input is absent (a SKIP); 1 a defect. `spec-lint.py --slice`
adds 2 for a call with no slug.

Flags: `grill-lint.py [--list] [--warn] [--plan P] [--specs D] [--decisions D]`;
`spec-lint.py [--list] [--warn] [--specs D] [--root D] [--uncovered-budget N]
[--comment-only-budget N]` and `--slice [--refs] [--lines] SLUG...`;
`graph-lint.py [--warn]`. The other `graph-lint.py` modes are SPEC-0002's,
SPEC-0003's and SPEC-0005's.

A finding is one line. grill-lint prints `  - <finding>` under `grill lint:
FAIL — <n> defect(s) in <plan>:` and `  WARN <text>` and `  NOTE <text>`
lines; spec-lint prints `  - <finding>` under `spec lint: FAIL` and `  WARN
<text>`; graph-lint prints, on stderr, `graph-lint: <n> error(s) in <m>
node(s)` and one `  ✗ <text>` per error (under `--warn`, `warning(s)`, `  !
<text>` and a closing `graph-lint: --warn — reported, not enforced`), a
warning as `  ! warning: <text>`, and on a pass `graph-lint: OK — <n> nodes,
~<t> tokens if fully loaded` on stdout.

## 7. Failure modes

### Failure: GREEN_OVER_AN_UNREAD_SET
- **Trigger:** the engine skips input it was meant to read: a spec file
  outside the `SPEC-*.md` pattern, a test glob that matches no file
- **Response:** exit 1 naming the file, or the `green lie` verdict
  (GRILL_LINT_MISNAMED_SPEC_FAILS, SPEC_LINT_MISNAMED_SPEC_FAILS,
  SPEC_LINT_ZERO_TEST_FILES_IS_A_GREEN_LIE)
- **Side effects:** none; the engines write nothing
- **Recovery:** rename the spec, or set `TEST_GLOBS` to the plant's layout

### Failure: INCREMENT_NO_CHECK_READS
- **Trigger:** an increment the plan checks would not read: a ledger file no
  index row names, an index row pointing outside the ledger, an `### Increment`
  heading outside §9
- **Response:** exit 1 naming the file, the row or the heading
  (GRILL_LINT_UNINDEXED_INCREMENT_FILE_FAILS,
  GRILL_LINT_INDEX_ROW_STAYS_INSIDE_THE_LEDGER,
  GRILL_LINT_INCREMENT_HEADING_OUTSIDE_SECTION_9_FAILS)
- **Side effects:** none
- **Recovery:** index the file, move it under the ledger, or move the heading
  into §9

### Failure: COMMENT_TAKEN_FOR_A_TEST
- **Trigger:** a contract's slug appears in a test file only inside a comment
- **Response:** a WARN naming the contract and the file, never coverage; the
  count is held by `--comment-only-budget` (SPEC_LINT_COMMENT_IS_NOT_COVERAGE,
  SPEC_LINT_COMMENT_ONLY_COUNT_IS_RATCHETED)
- **Side effects:** none
- **Recovery:** name the contract in the test's code

## 8. Examples

```text
$ python3 docs/graph/grill-lint.py
grill lint: FAIL — 1 defect(s) in grill.md:
  - §9 increment 1: depends on increment 2, listed after it — ...

$ python3 docs/graph/spec-lint.py
  WARN COMMENT_ONLY_THING (SPEC-0301-comment.md): only a comment carries it, in tests/c.test.ts, tests/test_c.py — ...
spec lint: PASS — 1 live contract(s) covered across 2 test file(s); 1 more of 2 carried only by a comment (WARN, not coverage)

$ python3 docs/graph/graph-lint.py --warn; echo "exit $?"
graph-lint: 1 warning(s) in 1 node(s)

  ! libraries/zamber.md: no row in libraries/index.md outside its pending sections — ...
graph-lint: --warn — reported, not enforced
exit 0
```

These are the outputs of GRILL_LINT_DEPENDENCY_POINTS_BACK_TO_A_REAL_INCREMENT,
SPEC_LINT_COMMENT_IS_NOT_COVERAGE and
GRAPH_LINT_WARN_REPORTS_EVERY_FINDING_AND_EXITS_ZERO on their cases' fixtures,
each finding trimmed after its dash; the graph-lint run also prints a warning
line for the fixture's missing `plant:` block, left out here.

## 9. Acceptance criteria

- [x] AC-1: grill-lint fails a plan whose sections, fields or dependency order
  an orchestrator would misread, and passes the valid plan; maps to
  GRILL_LINT_VALID_PLAN_PASSES_AND_LISTS_ITS_GRAPH,
  GRILL_LINT_DEPENDENCY_POINTS_BACK_TO_A_REAL_INCREMENT,
  GRILL_LINT_ORDER_IS_DOCUMENT_ORDER,
  GRILL_LINT_INCREMENT_FIELDS_ARE_PRESENT_AND_NOT_BLANK,
  GRILL_LINT_FENCED_FIELD_VALUE_IS_NOT_BLANK,
  GRILL_LINT_NEXT_STEP_IS_ONE_ACTION,
  GRILL_LINT_DISCOVERY_LINE_CITES_OR_SAYS_NONE,
  GRILL_LINT_VERIFY_MARKER_FAILS_IN_THE_PLAN_AND_WARNS_IN_DECISIONS,
  GRILL_LINT_FORM_PROSE_IS_NOT_A_POPULATED_SECTION,
  GRILL_LINT_INCREMENT_HEADING_OUTSIDE_SECTION_9_FAILS,
  GRILL_LINT_FENCED_EXAMPLE_IS_NOT_THE_PLAN
- [x] AC-2: grill-lint holds the plan to its research, its decisions, its
  press verdicts and its specs; maps to
  GRILL_LINT_RESEARCH_COVERS_EVERY_LIBRARY_A_ROW_DEPENDS_ON,
  GRILL_LINT_NAMED_LIBRARY_PAGE_EXISTS,
  GRILL_LINT_PLAN_AND_SPEC_CONTRACTS_ALIGN,
  GRILL_LINT_RETIRED_SPEC_IS_NOT_DEMANDED,
  GRILL_LINT_MISNAMED_SPEC_FAILS,
  GRILL_LINT_TOP_RISK_CARRIES_A_PRESS_VERDICT,
  GRILL_LINT_ONE_WAY_OR_EXPENSIVE_DECISION_CARRIES_A_PRESS_VERDICT,
  GRILL_LINT_CITED_DECISION_IS_FILED,
  GRILL_LINT_EXTERNAL_DECISION_IS_REPORTED_NOT_RESOLVED
- [x] AC-3: the ledger form and the seed layout lint as the inline plan
  does, and no increment file escapes the checks; maps to
  GRILL_LINT_LEDGER_FORM_LINTS_AS_THE_INLINE_FORM,
  GRILL_LINT_INDEX_ROW_POINTS_AT_ITS_OWN_INCREMENT_FILE,
  GRILL_LINT_INDEX_ROW_STAYS_INSIDE_THE_LEDGER,
  GRILL_LINT_UNINDEXED_INCREMENT_FILE_FAILS,
  GRILL_LINT_SEED_LAYOUT_LINTS_IN_PLACE,
  GRILL_LINT_SPECS_FLAG_NAMES_THE_SPEC_HOME,
  GRILL_LINT_DECISIONS_FLAG_NAMES_THE_DECISION_HOME
- [x] AC-4: grill-lint has a staged mode and skips a plant with no plan;
  maps to GRILL_LINT_WARN_REPORTS_AND_EXITS_ZERO, GRILL_LINT_NO_PLAN_IS_A_SKIP
- [x] AC-5: spec-lint counts a legacy contract covered only by its slug in a
  test's code, bounded, and never over an empty set; maps to
  SPEC_LINT_UNCOVERED_LIVE_CONTRACT_FAILS, SPEC_LINT_ZERO_TEST_FILES_IS_A_GREEN_LIE,
  SPEC_LINT_SLUG_MATCH_IS_BOUNDED, SPEC_LINT_COMMENT_IS_NOT_COVERAGE,
  SPEC_LINT_COMMENT_ONLY_COUNT_IS_RATCHETED, SPEC_LINT_PLAN_RUN_PROVES_A_NO_TEST_INCREMENT
- [x] AC-6: spec-lint holds every spec's shape and status; maps to
  SPEC_LINT_FRONTMATTER_STATUS_DECIDES_LIVENESS, SPEC_LINT_UNSIGNED_DRAFT_OWES_NO_ROWS,
  SPEC_LINT_SIGNED_OR_LIVE_SPEC_OWES_A_ROW_PER_CONTRACT, SPEC_LINT_ACTIVE_SPEC_MUST_BE_SIGNED,
  SPEC_LINT_DUPLICATE_SLUG_FAILS, SPEC_LINT_CRITERION_MAPS_TO_A_DECLARED_CONTRACT,
  SPEC_LINT_IMPLEMENTED_SPEC_HAS_NO_OPEN_ROW, SPEC_LINT_ROW_CELL_COUNT_MATCHES_ITS_HEADER,
  SPEC_LINT_MISNAMED_SPEC_FAILS
- [x] AC-7: spec-lint says what it did not check, reads one contract on
  request, and has a staged mode; maps to
  SPEC_LINT_HEADLINE_NAMES_EVERY_UNCHECKED_DRAFT,
  SPEC_LINT_TESTED_DRAFT_WARNS_OF_A_MISSED_PROMOTION,
  SPEC_LINT_NO_SPECS_DIRECTORY_IS_A_SKIP, SPEC_LINT_WARN_EXITS_ZERO,
  SPEC_LINT_SLICE_PRINTS_ONE_BLOCK, SPEC_LINT_SLICE_PRINTS_THE_ROWS_AND_POINTERS,
  SPEC_LINT_SLICE_EXIT_NAMES_WHAT_IT_FOUND
- [x] AC-8: graph-lint holds node identity, reachability and edges; maps to
  GRAPH_LINT_ID_PREFIX_MATCHES_KIND, GRAPH_LINT_MACHINERY_KIND_MATCHES_ITS_DIRECTORY,
  GRAPH_LINT_ID_IS_DECLARED_ONCE, GRAPH_LINT_EVERY_NODE_IS_REACHABLE_OR_LISTED,
  GRAPH_LINT_PRE_GROWTH_GRAPH_LINTS_WITHOUT_A_ROOT,
  GRAPH_LINT_ARTIFACT_RESOLVES_BENEATH_THE_GRAPH
- [x] AC-9: graph-lint holds what a node may assert and how it is measured;
  maps to GRAPH_LINT_VERSION_PIN_IN_A_BODY_IS_A_LEAK,
  GRAPH_LINT_VERSION_PIN_IN_AN_ASSERTION_KEY_IS_A_LEAK,
  GRAPH_LINT_BUDGET_MEASURES_THE_WHOLE_FILE,
  GRAPH_LINT_FRONTMATTER_PARSES_UNDER_A_STRICT_LOADER,
  GRAPH_LINT_STATUS_IS_A_KIND_VALUE_WITH_ITS_COMPANIONS,
  GRAPH_LINT_BODY_STATUS_MAY_NOT_DISAGREE, GRAPH_LINT_DEVIATION_IS_STANDING_WITH_ITS_KEYS,
  GRAPH_LINT_PLANT_BLOCK_IS_COMPLETE
- [x] AC-10: graph-lint holds the expertise family; maps to
  GRAPH_LINT_COMPOSES_RESOLVES_BETWEEN_EXPERTISE_NODES, GRAPH_LINT_COMPOSES_IS_ACYCLIC,
  GRAPH_LINT_REQUIRED_EXPERTISE_COMPOSES_ITS_CHILD,
  GRAPH_LINT_EXPERTISE_NODE_HAS_A_DEPTH_EDGE,
  GRAPH_LINT_VERSIONED_EXPERTISE_SLUG_IS_A_COMPOSED_CHILD,
  GRAPH_LINT_OVERLAPPING_TRIGGER_WARNS
- [x] AC-11: graph-lint holds ingested library pages, has a staged mode, and
  behaves the same in the seed and in a plant; maps to
  GRAPH_LINT_INGESTED_LIBRARY_PAGE_IS_PINNED_AND_DATED,
  GRAPH_LINT_INGESTED_LIBRARY_PAGE_IS_REGISTERED,
  GRAPH_LINT_WARN_REPORTS_EVERY_FINDING_AND_EXITS_ZERO,
  GRAPH_LINT_SEED_AND_PLANT_COPIES_AGREE,
  GRAPH_PLAN_SKIP_BLOCK_NAMES_WHY_A_NODE_STAYED_OUT
- [x] AC-12: one frontmatter reader reads a known subset and refuses the
  rest, and the register's reader agrees with it; maps to
  FRONTMATTER_READS_SCALARS_LISTS_AND_ONE_LEVEL_OF_NESTING,
  FRONTMATTER_COMMENT_IS_TWO_SPACES_AND_A_HASH, FRONTMATTER_REPEATED_KEY_IS_LAST_WINS,
  FRONTMATTER_REFUSES_A_SHAPE_IT_DOES_NOT_KNOW,
  FRONTMATTER_STATUS_REGISTER_READS_LIKE_THE_SHARED_READER

## 10. Test design

None: every contract is `covered` by an existing test, named on its Check
line, and this spec maps no risk row and owes no new test. The cases share
their setup by file: the grill-lint numbered cases rewrite one plan in one
temporary plant, in call order; the spec-lint cases share one temporary plant
per block; the graph-lint cases build one temporary graph each, and the one
case that needs an installed plant shares the module's single install
(`setUpModule`); the frontmatter cases run in process.

## 11. Open questions

| Question | Why it matters | Current assumption | Owner | Resolves by |
|---|---|---|---|---|
| Should graph-lint's rules 1, 2 (id equals the filename; a `_*.md` form is skipped), 4 (a fact-key owned once), 5 (`requires` and `peers` resolve), 6 (`requires` is acyclic) and 8 (a `libraries` id has a page) get a case? | graph-lint gates every plant, and no case in the graph-lint suite asserts these six; seed-lint checks the seed's own machinery for some of them, which says nothing about the engine a plant runs | uncovered, owed a decision; left out of §4 because no test asserts them | owner | a later round |
| Should the grill-lint rules no case asserts get one: a missing section, a self-dependency, an increment number defined twice, a ledger file with no increment heading, a §9 citation of a spec not in the specs directory, `[verify]` in §13? | the engine's header lists them as gate rules; a regression in any would pass the suite | uncovered, owed a decision; left out of §4 | owner | a later round |
| spec-lint's header promises that a slug appearing in tests and in no live spec is drift, reported as a WARN | no code implements it: the header and the engine disagree, and a plant reading the header expects a warning it never gets | the code is the behavior; the header line is stale; neither changed here | owner | a later round: implement it or drop the line |
| `_schema.md` "The rules the linter enforces" names no rule for an ingested page's exact version and dated `Last reviewed`, which `graph-lint.py` enforces and GRAPH_LINT_INGESTED_LIBRARY_PAGE_IS_PINNED_AND_DATED holds | the schema is the engine's declared contract (its header says so), and a rule it does not list is one a plant cannot find there | the rule ships and is contracted here; the schema list is short one rule | owner | a later documentation pass |
| status-register keeps a tolerant reader that reads a continued value as its first line | `frontmatter.py` was promoted to end exactly that silent truncation, and the test that holds it (test_the_unshared_reader_is_named_and_still_tolerant) pins it as intended | kept as written and contracted here as an `And` of FRONTMATTER_STATUS_REGISTER_READS_LIKE_THE_SHARED_READER, since SPEC-0014-plant-record-tools leaves the reader's parity out; whether the truncation stays is the owner's call | owner | a later round, with SPEC-0014 |
| Is GRAPH_LINT_ARTIFACT_RESOLVES_BENEATH_THE_GRAPH a trust-path contract? | the evidence pass classed the symlinked-templates case as a security control; a trust path would raise the evidence it owes | no: the engine opens no artifact, it reports a `../` path and a missing file, and its failure is a false or missing finding, not a read outside the graph | owner | a later round |
| Should case G4a get a contract? | it checks that the suite's own fixture writer refuses a file that is not a plan, a defect that once corrupted the writer's source | no: the writer is a seed test fixture, never placed in a plant; it stays unmapped by design | owner | none needed |

## 12. Changelog

- 2026-11-30 — created back-written from the existing tests by the owner's
  decision of 2026-11-30 to pay the spec debt found by the evidence-first
  conversion of the seed's suite; no behavior changed. Several cited cases
  reproduce a shipped defect, as their comments say: grill-lint case 18 (the
  numeric sort that broke an appended increment), case 21 (an index row with
  more columns went unread), M1 in both suites (a green over a misnamed spec),
  spec-lint's G2a and G2b (a row read from the wrong column), and graph-lint's
  test_substring_of_a_longer_sibling_row_is_not_a_row and
  test_plant_commented_placeholder_is_not_declared; each contract states the
  corrected behavior.
- 2026-12-13. Extended slice-rows to cover repeated slugs and shared
  evidence within a batch. The line report still binds each slug to its rows.
- 2026-12-17. Extended slice-exit. If one spec declares a requested slug
  twice outside fences, even once as a contract and once as a failure,
  `--slice` exits 1 and names the slug, file and conflicting lines on stderr.
  It omits that slug from every file and keeps the other requested slices,
  including their shared evidence. One declaration per file still prints
  every match.
- 2026-12-21. A harvest correction. GRAPH_LINT_DEVIATION_IS_STANDING_WITH_ITS_KEYS
  now lets a deviation whose `ends_when` has fired be retired as `closed` with
  its evidence, and GRAPH_LINT_PLANT_BLOCK_IS_COMPLETE warns on a `grown: false`
  left beside a coverage record.
- 2026-12-21. A harvest correction. SPEC_LINT_NO_SPECS_DIRECTORY_IS_A_SKIP moves
  the specs directory with `--root` and refuses a root that is not there;
  SPEC_LINT_CRITERION_MAPS_TO_A_DECLARED_CONTRACT skips a hyphenated label.
- 2026-12-26. Check the first schedulable phase token at active plan
  boundaries. Keep historical mistakes visible through warnings.
- 2026-12-26. Keep acceptance criteria, test rows and bounded excerpts tied to their sources.
- 2026-12-26. Recognize a comment on the plant map header.
- 2026-12-28. A progress table, a fenced heading, an issue number on the sign-off
  line, a renamed status column and a list-valued plant fact no longer change
  what the linters conclude.
