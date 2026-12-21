---
status: back-written
status_date: 2026-11-30
owner: architect
status_evidence: tests/test-growth-audit.sh (the scn_* scenarios named in each contract's Check line), wired into tests/run.sh through its existing step; every scenario green on 2026-11-30
---

# SPEC-0013: the growth audit, its coverage gate and its record

## 0. Metadata

- **Identifier:** SPEC-0013-growth-audit
- **Status:** see frontmatter (single home)
- **Owner:** architect
- **Date:** 2026-11-30
- **Last reviewed:** 2026-12-13
- **Related grill section:** none; back-written over shipped behaviour
- **Related ADRs:** adr-0003-enforcement-layering-honesty (the gate is a
  detective check the grow and graft protocols run); adr-0022-the-plant-model-map
  (an unfilled model map means inherit, disclosed and passed);
  adr-0013-harness-memory-is-not-a-home (the session-record form the audit
  reads as a form); adr-0039-role-adaptation-is-a-plant-owned-method-node (accepted; the audit
  claims an adaptation's structure, never its suitability)
- **Related specs:** SPEC-0005-cycle-economy
  (SESSION_RECORD_FORM_IS_NOT_A_SCAFFOLD, the session-record form in an ABSENT
  `plans/` row); SPEC-0007-source-index (GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT
  and SOURCE_INDEX_REPORT_UNAVAILABLE, the build report printed after the
  verdicts); SPEC-0011-grown-not-carried (the plant needs, `--after-graft`, the
  `needs` rows of the record, the testing idiom of a language's expertise node,
  and the audit never being placed in a plant)
- **Related wiki pages:** none (stdlib Python only)
- **Supersedes:** none
- **Superseded by:** none
- **Contract form:** kinds
- **Trust path:** no

## 1. Summary

`tools/growth-audit.py <plant> <seed>` is the coverage gate that grow Phase 6
and graft Phase 7 run (`grow.completeness-contract`). It reads the plant's
coverage record, `.cypress/coverage.json` (schema `cypress.coverage/1`), and
checks every row against the plant's own files: one collection row per
knowledge collection the seed's `templates/docs/` installs, one agent row per
roster agent that declares `plant_knowledge:`, one expert row per
project-specific agent the plant's graph carries, and one inventory row per
item the scouts found. `--plan` writes those rows and each inventory item's
planned artifacts. The lint prints one verdict per failing row (MISSING, BLANK,
UNGROWN, HOLLOW, UNGROUNDED, DANGLING, UNJUSTIFIED, CONTRADICTED, UNSTAFFED,
SILENT, STALE), reports an UNKNOWN row without failing, and exits 1 on any
failing verdict. Its last line is a number it reports about the plant: `coverage
complete`, followed by ` (N named blocker(s) carried)` when N UNKNOWN rows are
carried. This spec holds what the existing scenarios of
`tests/test-growth-audit.sh` assert about that gate and that record. A
successful audit establishes coverage. Grow checks the installed workflow
separately before handing the plant to its owner.

## 2. Scope

- **In scope:**
  - the separation between coverage and the final readiness check in grow,
    whose implementation belongs to `tools/graft-ready.py`;
  - the lint (the default mode) and `--agents`: every verdict above, the exit
    code, and the summary line with its carried-blocker count;
  - `--plan`: the rows it derives from the seed and from the plant's graph, the
    planned artifacts per inventory kind and significance, and the one-way
    migration of a planned record;
  - the record's schema (§6), apart from its `needs` rows;
  - citation reading (paths, line suffixes, symlinks) and the `raw:`
    provenance of a normalized source;
  - the plant walk: a nested plant and a symlinked directory are not walked.
- **Out of scope:**
  - the plant needs, `--after-graft`, the `needs` rows, a language node's
    testing idiom, and the audit never being placed in a plant:
    SPEC-0011-grown-not-carried (`scn_x665`, `scn_x671`, `scn_x720`,
    `scn_x723`, `scn_x724`);
  - the session-record form in an ABSENT `plans/` row: SPEC-0005-cycle-economy
    SESSION_RECORD_FORM_IS_NOT_A_SCAFFOLD (`scn_x382`);
  - the source index build report after the verdicts, and a build that does not
    answer: SPEC-0007-source-index (`scn_x468`);
  - `--json`, which no scenario in this spec's scope reads, and `--help`;
  - which verdict names the protocols may quote: `tests/seed-lint.py` holds them
    to the tool's `VERDICTS`;
  - `tools/graft-audit.py --unfilled --rename`, which the scenarios call as a
    fixture step and whose own contract is not this spec's.

## 3. User-facing behavior

The orchestrator of a grow or a graft runs `--plan`, fills the inventory, grows
the plant, then runs the lint until it prints `coverage complete`. Each failing
row is two lines: the verdict and the row, then what is wrong and, where there
is one, the remedy. A row the plant cannot answer yet closes `UNKNOWN` with its
blocker, is named in the plant's `docs/graph/changelog.md`, and is carried: the
gate passes and the summary counts it. An absence is closed `ABSENT` with a
reason and the paths searched, and a seed scaffold left in an absent collection
is renamed with `graft-audit.py --unfilled --rename`.

## 4. Functional contracts

Every contract runs the seed's `tools/growth-audit.py <plant> <seed>` over a
plant that `install.sh claude-code` placed in a temporary directory, with the
record edited by the scenario. "The lint" is the default mode. "Exits 1" is a
failing verdict. Each Check line names the scenario function; the number after
it is the case comment inside that function.

### Record and modes

### Contract: GROWTH_NO_RECORD_IS_NOT_GROWN
- **Given:** an installed plant with no `.cypress/coverage.json`
- **When:** the lint runs
- **Then:** it exits 1 and reports `MISSING` for the record
- **Check:** covered — tests/test-growth-audit.sh::scn_shared (case 1)

### Contract: GROWTH_PLAN_DERIVES_REQUIRED_ROWS_FROM_THE_SEED
- **Given:** an installed plant with no record
- **When:** `--plan` runs
- **Then:** its output names a new collection row for each collection the seed's
  `templates/docs/` installs (`design/`, `tools/`, `legal/`, `best-practices/`
  and `runbooks/rollback.md` among them) and an agent row for each roster agent
  declaring `plant_knowledge:` (`ui-ux-designer` and `legal` among them)
- **And:** with the inventory empty it prints that the inventory is empty and
  exits 1
- **Check:** covered — tests/test-growth-audit.sh::scn_shared (case 2)

### Contract: GROWTH_EMPTY_INVENTORY_FAILS
- **Given:** a planned record whose `inventory` is an empty list and whose
  other rows are all honestly ABSENT
- **When:** the lint runs
- **Then:** it exits 1 with a finding that names `.cypress/coverage.json` and
  its inventory, and the output does not read `coverage complete`
- **Check:** covered — tests/test-growth-audit.sh::scn_absent (case 49)

### Contract: GROWTH_MALFORMED_RECORD_EXITS_2
- **Given:** a record `{"schema": "cypress.coverage/1", "collections": "nope"}`
- **When:** the lint runs
- **Then:** it exits 2, an unreadable record, rather than a traceback or a verdict
- **Check:** covered — tests/test-growth-audit.sh::scn_s9 (case 13)

### Contract: GROWTH_OLDER_SEED_RECORD_IS_STALE
- **Given:** a fully grown plant whose record's `seed_version` is older than the
  seed's `manifest.json` version
- **When:** the lint runs
- **Then:** it exits 1 with a `STALE` finding: a graft re-opens the record
- **Check:** covered — tests/test-growth-audit.sh::scn_shared (case 9)

### Contract: GROWTH_STAMP_WITHOUT_PROJECTIONS_IS_STALE
- **Given:** a plant whose `.cypress/seed.json` records no `agent_projections`
- **When:** `--agents` runs
- **Then:** it reports `STALE        .cypress/seed.json`, so a stamp naming no
  projection paths does not pass every expert's registration check
- **Check:** covered — tests/test-growth-audit.sh::scn_dflt (case 24)

### Contract: GROWTH_FULLY_GROWN_PLANT_PASSES
- **Given:** a plant installed with `--legal-corpus yes` whose every collection
  holds a filled leaf, whose agent rows are COVERED, whose one runtime item has
  its library page, its best-practices page, its expertise node, a normalized
  source cited as its grounding and a reasoned staffing decision, and whose
  open plant needs the owner declined
- **When:** the lint runs
- **Then:** it exits 0 and prints `coverage complete`
- **Check:** covered — tests/test-growth-audit.sh::scn_shared (case 8)

### Contract: GROWTH_AGENTS_MODE_REPORTS_AGENT_AND_EXPERT_ROWS_ONLY
- **Given:** a planned plant with unanswered collection and agent rows
- **When:** `--agents` runs
- **Then:** it reports the `legal` agent row and no collection row
- **Check:** covered — tests/test-growth-audit.sh::scn_shared (case 7)

### Collections

### Contract: GROWTH_PLACEHOLDER_PAGE_IS_HOLLOW
- **Given:** a planned library page that still carries `{{what this library is}}`
- **When:** the lint runs
- **Then:** it reports `HOLLOW`, naming `template placeholder {{what this library is}}`
- **Check:** covered — tests/test-growth-audit.sh::scn_shared (case 4)

### Contract: GROWTH_ABSENCE_NEEDS_A_REASON
- **Given:** a collection row set `ABSENT` with no reason, or an inventory row
  set `UNKNOWN` with no blocker
- **When:** the lint runs
- **Then:** it reports `UNJUSTIFIED  collection legal/` for the first and
  `UNJUSTIFIED  regulatory-exposure gdpr` for the second
- **Check:** covered — tests/test-growth-audit.sh::scn_shared (case 5; the
  bare UNKNOWN is `scn_s9` case 10)

### Contract: GROWTH_COVERED_COLLECTION_NEEDS_AN_AUTHORED_LEAF
- **Given:** `design/` claimed COVERED with only its seed scaffold, or with a
  one-byte edit appended to the seed's own `design/README.md`; `legal/` claimed
  COVERED over a one-byte edit to the seed's `legal/index.md`
- **When:** the lint runs
- **Then:** it reports `CONTRADICTED collection design/` and `CONTRADICTED
  collection legal/`, and exits non-zero: a touched scaffold is not a filled
  leaf
- **Check:** covered — tests/test-growth-audit.sh::scn_s9 (case 10; the
  untouched scaffold is `scn_shared` case 6)

### Contract: GROWTH_ABSENT_OVER_A_SEED_SCAFFOLD_NAMES_THE_RENAME
- **Given:** a planned plant whose every row is ABSENT with a reason and the
  paths searched, while the seed's untouched scaffolds still sit in those
  collections
- **When:** the lint runs, then `graft-audit.py --unfilled --rename` renames the
  scaffolds and the lint runs again
- **Then:** the first run names each collection as one that `still carries the
  seed's unfilled scaffold` and names `--unfilled --rename`; the second exits 0
- **Check:** covered — tests/test-growth-audit.sh::scn_absent (case 14)

### Contract: GROWTH_AUTHORED_ABSENCE_STATEMENT_IS_NOT_A_SCAFFOLD
- **Given:** an all-ABSENT plant where `design/README.md` is the untouched seed
  scaffold, `legal/index.md` is an authored statement of the absence, and
  `api/README.md` is past the size floor but still holds a placeholder
- **When:** the lint runs
- **Then:** it reports `CONTRADICTED collection design/` with the
  `--unfilled --rename` remedy, nothing on `legal/`, and `CONTRADICTED
  collection api/` without that remedy, which cannot act on a leaf that is no
  longer byte-identical
- **And:** once the scaffold is renamed and the hollow leaf removed the lint
  exits 0 with the authored `legal/index.md` still on disk
- **Check:** covered — tests/test-growth-audit.sh::scn_x41

### Contract: GROWTH_WALK_STAYS_INSIDE_THE_PLANT
- **Given:** an all-ABSENT plant that audits clean, then a directory under
  `architecture/` holding its own `.cypress/seed.json` and a filled leaf, a
  symlinked directory inside `design/` and a `product/` collection that is
  itself a symlink, both to filled leaves outside the plant
- **When:** the lint runs
- **Then:** it exits 0 and names neither the nested plant's leaf nor a leaf
  behind a symlink, nor the collections that hold them
- **And:** a filled leaf in an ordinary subdirectory of the ABSENT `data/` is
  found: `CONTRADICTED collection data/`, naming `plainleaf.md`
- **Check:** covered — tests/test-growth-audit.sh::scn_walk

### Contract: GROWTH_MODEL_MAP_IS_DISCLOSED_NOT_REQUIRED
- **Given:** a grown all-ABSENT plant whose record has no `models.md` row and
  whose `docs/graph/models.md` is the seed's template, with its plant needs left
  open
- **When:** the lint runs with `--after-graft`
- **Then:** it exits 0, and a line of its output names `docs/graph/models.md`
  as unfilled
- **Check:** covered — tests/test-growth-audit.sh::scn_model_map_disclosed

### Inventory

### Contract: GROWTH_PLANNED_ARTIFACT_MUST_EXIST
- **Given:** an inventory row `runtime dotnet 9.0` re-planned by `--plan`, with
  none of its planned pages written
- **When:** the lint runs
- **Then:** it exits 1 and reports `UNGROWN`, naming `libraries/dotnet.md — does
  not exist` and `best-practices/dotnet.md — does not exist`
- **Check:** covered — tests/test-growth-audit.sh::scn_shared (case 3)

### Contract: GROWTH_PLANNED_ARTIFACT_WITHOUT_A_PATH_IS_NAMED
- **Given:** an inventory row whose `expect` holds an entry with no `path`
- **When:** the lint runs
- **Then:** the output names `a planned artifact with no path`
- **Check:** covered — tests/test-growth-audit.sh::scn_s9 (case 10)

### Contract: GROWTH_ABSENT_INVENTORY_ROW_OWES_WHAT_IT_DECLARES
- **Given:** an inventory row closed ABSENT with a reason, which still declares
  a planned artifact, or requires grounding, or is of `core` significance
  with no `expert` key
- **When:** the lint runs
- **Then:** it exits 1: `UNGROWN` naming `best-practices/gfm.md — does not exist`
  (and `HOLLOW` once that file holds only a placeholder); `UNGROUNDED` naming
  `framework gfm`; `UNSTAFFED` naming `framework gfm`
- **And:** an ABSENT row with an empty `expect` is not reported `BLANK`
- **Check:** covered — tests/test-growth-audit.sh::scn_absent (cases 46 to 48)

### Contract: GROWTH_GROUNDING_RESOLVES_TO_A_FILLED_SOURCE
- **Given:** an item whose grounding is required and cites nothing (a runtime
  row), or cites the directory `docs/graph/sources/` itself (a framework row)
- **When:** the lint runs
- **Then:** it reports `UNGROUNDED` for the runtime and `UNGROUNDED   framework
  react` for the framework: a directory or a scaffold is not a retrieved source
- **Check:** covered — tests/test-growth-audit.sh::scn_s9 (case 10; the
  uncited runtime is `scn_shared` case 3)

### Contract: GROWTH_UNAVAILABLE_GROUNDING_IS_DECLARED_AND_DISCLOSED
- **Given:** a domain row closed UNKNOWN with a blocker, requiring grounding,
  citing no source and declaring `grounding.unavailable` with its reason, and a
  changelog entry naming the row
- **When:** the lint runs
- **Then:** it exits 0, reports no `UNGROUNDED`, and reports `grounding declared
  unavailable: <the reason>`
- **And:** a blank declaration exits 1 with `UNGROUNDED   domain vendor wire
  protocol`; a declared-unavailable ABSENT row the changelog never names exits 1
  with `SILENT       framework gfm` and no `UNGROUNDED`
- **Check:** covered — tests/test-growth-audit.sh::scn_x69

### Contract: GROWTH_EXPERTISE_NODE_OWED_BY_SIGNIFICANCE
- **Given:** a `dotnet` item planned by `--plan` as a core runtime, a
  significant dependency, an incidental dependency, or an incidental runtime
- **When:** `--plan` derives its planned artifacts
- **Then:** the core runtime and the significant dependency are planned
  `nodes/expertise.dotnet.md`, and the core one's lint reports `UNGROWN`
  naming `nodes/expertise.dotnet.md — does not exist`
- **And:** the incidental dependency is planned `libraries/index.md` and no
  expertise node; the incidental runtime is planned exactly
  `libraries/dotnet.md` and `best-practices/dotnet.md` with grounding required
- **Check:** covered — tests/test-growth-audit.sh::scn_x28 (cases 28 to 30)

### Contract: GROWTH_PLANT_OWING_NO_EXPERTISE_GOES_GREEN
- **Given:** an all-ABSENT plant whose only item is an incidental dependency,
  planned, its scaffolds renamed, and `libraries/index.md` holding its row
- **When:** the lint runs
- **Then:** it exits 0, and no planned path of the item names an expertise node
- **Check:** covered — tests/test-growth-audit.sh::scn_x34

### Contract: GROWTH_INCIDENTAL_ITEM_OWES_AN_INDEX_ROW
- **Given:** an incidental dependency `dotnet` planned onto `libraries/index.md`
- **When:** the lint runs before and after a row whose first cell is `dotnet` is
  appended to that index, and on a plant whose index holds only a
  `dotnet-tools` row
- **Then:** before, it reports `UNGROWN      dependency dotnet` naming
  `libraries/index.md has no row naming 'dotnet'`; after, that finding is gone;
  the `dotnet-tools` row does not count, because a cell is matched whole
- **Check:** covered — tests/test-growth-audit.sh::scn_x42

### Contract: GROWTH_FILLED_IN_EXPERTISE_FORM_IS_NOT_A_NODE
- **Given:** `nodes/expertise.dotnet.md` written as the seed's expertise form
  with its placeholders replaced by their own words
- **When:** the lint runs
- **Then:** it names `nodes/expertise.dotnet.md — holds <n> bytes this plant
  wrote` and `inherited from its seed template`
- **Check:** covered — tests/test-growth-audit.sh::scn_x31

### Contract: GROWTH_PINNED_EXPERTISE_NODE_ROUTES_TO_ITS_LIBRARY
- **Given:** a substantive expertise node for a core runtime whose frontmatter
  names `artifacts:` and no `libraries: dotnet`
- **When:** the lint runs
- **Then:** it names the node as one that `names no libraries: dotnet`
- **Check:** covered — tests/test-growth-audit.sh::scn_x32

### Contract: GROWTH_TWO_MAJORS_COMPOSE_A_CHILD_PER_MAJOR
- **Given:** two core runtime rows for `dotnet`, versions `8.0` and `10.0`
- **When:** `--plan` runs
- **Then:** it prints `NEEDS COMPOSITION dotnet runs majors 8, 10`, majors in
  numeric order, and the item plans `nodes/expertise.dotnet.md`,
  `nodes/expertise.dotnet-8.md` and `nodes/expertise.dotnet-10.md`
- **Check:** covered — tests/test-growth-audit.sh::scn_x33

### Contract: GROWTH_UNOWED_EXPERTISE_NODE_IS_OVER_GROWTH
- **Given:** an incidental dependency whose `expect` was hand-extended with
  `nodes/expertise.dotnet.md`
- **When:** the lint runs
- **Then:** it names the node as one `which this item does not owe`
- **Check:** covered — tests/test-growth-audit.sh::scn_x39

### Contract: GROWTH_PLAN_MIGRATES_ONE_WAY
- **Given:** a planned record with a core domain row (grounding not required, a
  hand-written `architecture/widget-catalog.md` in `expect`) and an objective
  row whose grounding is already required
- **When:** `--plan` runs, then runs again
- **Then:** the domain's grounding is raised to required; its `expect` keeps the
  hand-written path and gains `best-practices/widget-catalog.md` and
  `nodes/domain.widget-catalog.md`, and no expertise path; the objective's
  grounding stays required
- **And:** the second run does not lower the grounding it raised
- **Check:** covered — tests/test-growth-audit.sh::scn_x58 (cases 58 to 60)

### Contract: GROWTH_DOMAIN_OWES_A_GROUNDED_PAGE_AND_ITS_NODE
- **Given:** the domain row of GROWTH_PLAN_MIGRATES_ONE_WAY, re-planned and set
  COVERED with neither owed file written and no source cited
- **When:** the lint runs
- **Then:** it exits 1 naming `best-practices/widget-catalog.md — does not
  exist`, `nodes/domain.widget-catalog.md — does not exist` and `UNGROUNDED
  domain the widget catalog`
- **Check:** covered — tests/test-growth-audit.sh::scn_x61

### Contract: GROWTH_OBJECTIVE_ARTIFACT_NAMES_ITS_ROW
- **Given:** an objective row `O2` grounded by a grounded domain, whose one
  artifact `plans/objectives.md` has a section for `O1` only
- **When:** the lint runs, then again after an `## O2.` section is appended
- **Then:** the first run reports `UNGROWN      objective O2` naming `names no
  section for 'O2'`; the second names nothing on `objective O2`
- **Check:** covered — tests/test-growth-audit.sh::scn_x62x63 (case 62)

### Contract: GROWTH_GROUNDED_BY_NAMES_A_GROUNDED_DOMAIN
- **Given:** the objective row `O2`, its `grounded_by` removed, then naming a
  slug the record does not carry, then naming a domain whose grounding is not
  required
- **When:** the lint runs after each change
- **Then:** it reports `UNGROUNDED   objective O2` naming no `grounded_by`, then
  `no domain row in this record`, then `whose grounding is not required`
- **Check:** covered — tests/test-growth-audit.sh::scn_x62x63 (case 63)

### Contract: GROWTH_OBJECTIVE_PLANT_GOES_GREEN_UNSTAFFED
- **Given:** an all-ABSENT plant with a grounded `kg` domain and an objective
  `O1` resting on it, its scaffolds renamed and the three collections they
  fill set COVERED
- **When:** the lint runs
- **Then:** it exits 0, prints `coverage complete`, and asks the objective no
  staffing question (no `UNSTAFFED    objective`)
- **Check:** covered — tests/test-growth-audit.sh::scn_x64

### Contract: GROWTH_STALE_PLAN_OMITTING_AN_OWED_PATH_IS_BLANK
- **Given:** a COVERED domain row whose `expect` holds only its node, so it
  omits the best-practices page its kind owes
- **When:** the lint runs, then `--plan`, then the lint again
- **Then:** the first run exits 1 with `BLANK        domain kg` naming `its plan
  is missing best-practices/kg.md, which its kind owes`; `--plan` adds
  `best-practices/kg.md` to `expect`; the last run no longer names the omission
- **Check:** covered — tests/test-growth-audit.sh::scn_x65

### Citations and provenance

### Contract: GROWTH_ABSOLUTE_PATH_IS_NOT_EVIDENCE
- **Given:** an inventory row citing `/etc/hostname` as evidence
- **When:** the lint runs
- **Then:** it reports `DANGLING`: an absolute path is not a claim about this plant
- **Check:** covered — tests/test-growth-audit.sh::scn_s9 (case 12)

### Contract: GROWTH_CITED_LINE_MUST_EXIST
- **Given:** evidence citing `docs/graph/index.md:999999`, or the `:line:col`
  form `:999999:1`, or the `:line-line` form `:999998-999999`
- **When:** the lint runs
- **Then:** it exits 1 with `DANGLING` naming the citation and the file's real
  line count, or `names line 999999 of a file` and `names line 999998 of a
  file` for the two suffixed forms
- **And:** `docs/graph/index.md:1`, `:1:5`, `:1-2` and the bare path resolve,
  with no `DANGLING`
- **Check:** covered — tests/test-growth-audit.sh::scn_absent (case 51; the
  suffixed forms are `scn_x70` case 71)

### Contract: GROWTH_MALFORMED_CITATION_IS_NAMED_AS_MALFORMED
- **Given:** evidence `docs/graph/index.md:1 (the note that broke it)`
- **When:** the lint runs
- **Then:** it names the reference as one that `is not a path citation`, naming
  `(the note that broke it)`, and never calls it a file that `does not exist in
  the plant`
- **And:** evidence naming a file that is not there exits 1 with `does not exist
  in the plant` and not `is not a path citation`
- **Check:** covered — tests/test-growth-audit.sh::scn_absent (case 66)

### Contract: GROWTH_SYMLINK_ESCAPING_CITATION_IS_DANGLING
- **Given:** evidence `docs/graph/escape/elsewhere.md`, where `escape` is a
  symlink to a directory outside the plant holding that file
- **When:** the lint runs
- **Then:** it exits 1 with `DANGLING` naming `'docs/graph/escape/elsewhere.md'
  does not exist in the plant`
- **Check:** covered — tests/test-growth-audit.sh::scn_x70 (case 70)

### Contract: GROWTH_NORMALIZED_SOURCE_KEEPS_RAW_PROVENANCE
- **Given:** a COVERED `sources/` whose `normalized/react.md` has no `raw:` line
  and no raw snapshot
- **When:** the lint runs, then with a `raw: withheld — <reason>` line, then
  with `raw: raw/react-2026-09-10.html` and no such file, then with that file
  written
- **Then:** the first run reports `UNJUSTIFIED  collection sources/` naming
  `normalized/react.md retains no raw snapshot`; the recorded reason clears
  it; the named missing file is reported as one `which does not exist`; the
  file on disk clears every finding on `sources/`
- **Check:** covered — tests/test-growth-audit.sh::scn_x43

### Contract: GROWTH_RAW_LINE_IS_RESOLVED_TOKEN_BY_TOKEN
- **Given:** a normalized page under a COVERED `sources/`, and a `raw:` value
  that names one or more snapshot paths, with or without the `raw/` prefix, or
  a withheld reason, or nothing
- **When:** the lint runs
- **Then:** a named path that is not on disk exits 1 with `UNJUSTIFIED
  collection sources/`, naming the page, the token, and the resolved path
  under `docs/graph/sources/raw/`, which `ls` confirms is absent, even when a
  snapshot of the same stem is on disk
- **And:** a named path on disk is never reported; a multi-token value is
  reported for the one token that does not resolve and not for the one that
  does; a withheld reason is provenance and a bare filename inside it is not
  read as a path; a page naming no path is satisfied by a same-stem snapshot
  and reported without one; a bare token is opened under `sources/raw/` like a
  prefixed one
- **Check:** covered — tests/test-growth-audit.sh::scn_rawbase (cases 52 to 57
  and 67)

### Agents

### Contract: GROWTH_AGENT_COVERAGE_IS_ALL_OF
- **Given:** `ui-ux-designer` claimed COVERED while its declared `design/`
  holds no filled leaf, with a best-practices page written elsewhere
- **When:** `--agents` runs
- **Then:** it reports `CONTRADICTED agent ui-ux-designer`, naming `design/ holds
  no filled leaf`
- **Check:** covered — tests/test-growth-audit.sh::scn_s9 (case 11; the agent
  with no design material at all is `scn_shared` case 6)

### Contract: GROWTH_AGENT_COLLECTIONS_ARE_ANSWERED_SEVERALLY
- **Given:** the first seed agent declaring two collections, the first filled
  and the second empty, its row claimed COVERED
- **When:** `--agents` runs as the row's `absent` map changes
- **Then:** with no `absent` entry it reports `CONTRADICTED agent <name>`; with
  every declared entry but the filled collection in `absent`, each with a
  reason and searched paths, the row is no longer reported
- **And:** an `absent` entry with no reason names `absent by design with no
  reason`; with no searched paths, `absent by design with a reason but no
  searched paths`; on the filled collection, `is one it wrote in`; on a
  collection the agent does not declare, `does not declare it reads it`; on
  every declared collection of a COVERED row, `no declaration is left for the
  coverage to be about`
- **And:** a collection that holds only its own authored `index.md` or
  `README.md` can be recorded `absent`: that page states the absence and is not
  counted as a filled leaf against it (`scn_absent_index`)
- **Check:** covered — tests/test-growth-audit.sh::scn_x68

### Contract: GROWTH_ABSENCE_THAT_FOUND_A_FILLED_LEAF_IS_CONTRADICTED
- **Given:** `ui-ux-designer` closed ABSENT, its `searched` naming
  `docs/graph/product/design-system.md`, a filled leaf of this plant's graph
- **When:** the lint runs
- **Then:** it reports `CONTRADICTED agent ui-ux-designer`, naming that path as
  `among the paths it searched — is a filled leaf` and the remedy `re-home it`
- **And:** searched paths that are source paths and seed scaffolds give no
  contradiction
- **Check:** covered — tests/test-growth-audit.sh::scn_x44

### Experts and staffing

### Contract: GROWTH_UNPROJECTED_EXPERT_IS_UNGROWN
- **Given:** a plant whose graph carries `agents/claims-expert.md` (`origin:
  project`, `plant_knowledge:` declared) and no `.claude/agents/claims-expert.md`
- **When:** `--plan` runs, then `--agents`, then the default lint
- **Then:** `--plan` opens an expert row for `claims-expert`; `--agents`
  reports `UNGROWN      expert claims-expert`, names
  `.claude/agents/claims-expert.md` and says `no claude-code session can spawn
  it`; the default lint reports the same `UNGROWN`, so the expert arm runs in
  the mode grow and graft use
- **Check:** covered — tests/test-growth-audit.sh::scn_staff (case 15; the
  default mode is `scn_dflt` case 20)

### Contract: GROWTH_PROJECTION_IS_A_VERBATIM_COPY
- **Given:** the expert of GROWTH_UNPROJECTED_EXPERT_IS_UNGROWN
- **When:** its projection is a byte copy of the graph file, then a copy with a
  line appended
- **Then:** the copy draws no finding on `expert claims-expert`; the edited copy
  reports `CONTRADICTED expert claims-expert`
- **Check:** covered — tests/test-growth-audit.sh::scn_staff (case 16)

### Contract: GROWTH_PAPER_STAFFING_IS_UNSTAFFED
- **Given:** an inventory item staffed with `fraud-expert`, which has a COVERED
  expert row and no agent file in the plant
- **When:** `--agents` runs
- **Then:** it reports `UNSTAFFED    expert fraud-expert`, naming `staffed on
  paper only`
- **Check:** covered — tests/test-growth-audit.sh::scn_staff (case 17)

### Contract: GROWTH_EXPERT_IS_A_PLANT_NODE
- **Given:** the expert's file stripped of `origin: project` and of
  `plant_knowledge:`, and its row's `motivated_by` empty
- **When:** `--agents` runs
- **Then:** it names the missing `origin: project` (`no` followed by it), the
  missing `plant_knowledge:` (`declares no` followed by it), and reports
  `UNJUSTIFIED  expert claims-expert` for the row that cites nothing
- **Check:** covered — tests/test-growth-audit.sh::scn_staff (case 18)

### Contract: GROWTH_EXPERT_ROW_KEEPS_ITS_PROMISES
- **Given:** an expert `netting-expert` the plant carries, declaring it reads
  `design/`
- **When:** `--agents` runs with no expert row; then with the row ABSENT; then
  COVERED and motivated by `src/nowhere.cs:1`; then motivated by its own agent
  file
- **Then:** it reports `MISSING      expert netting-expert`; then
  `CONTRADICTED expert netting-expert`; then `DANGLING     expert
  netting-expert` and `design/ holds nothing this plant wrote`; then `cannot be
  its own evidence`
- **Check:** covered — tests/test-growth-audit.sh::scn_rows (case 25)

### Contract: GROWTH_STAFFING_DECISION_IS_A_REASONED_BOOLEAN
- **Given:** an item that must answer the staffing question (a domain, or a
  core item)
- **When:** the lint runs with no `expert` object; with `warranted: false` and
  no `why`; with `warranted: "no"`; with `warranted: true` and no `why`; with
  `warranted: true`, a `why` and no `name`
- **Then:** it reports `UNSTAFFED    runtime dotnet` naming `records no staffing
  decision`; `UNSTAFFED    domain batch etl` naming `is a decision, and a
  decision carries`; `not true or false`; `gives no reason`; `warrants a
  project-specific expert and names none`
- **And:** `warranted: false` with a `why`, its planned artifacts written and
  its collections covered, exits 0
- **Check:** covered — tests/test-growth-audit.sh::scn_nostaff (case 19; the
  other answers are `scn_rows` case 26 and `scn_dflt` case 20)

### Contract: GROWTH_WARRANTED_AGENT_NAMES_ITS_SPAWN_TRIGGER
- **Given:** a core runtime staffed `warranted: true` with a name and a `why`
  but no `needs`
- **When:** the lint runs, then again with `needs: isolation`
- **Then:** the first run reports `UNSTAFFED` naming `tools, model, stance,
  isolation`; the second does not
- **Check:** covered — tests/test-growth-audit.sh::scn_x38

### Contract: GROWTH_TEMPLATE_OR_SEED_COPY_IS_NOT_AN_EXPERT
- **Given:** an expert file that is the seed's agent template with its braces
  stripped, or a byte copy of the seed's `agents/05-security.md` under a new
  name, each projected
- **When:** `--agents` runs
- **Then:** the template copy reports `HOLLOW       expert form-expert` naming
  `inherited from its seed template`; the seed copy is named
  `byte-identical to ` the seed agent
- **Check:** covered — tests/test-growth-audit.sh::scn_dflt (case 21; the seed
  copy is `scn_copy` case 27)

### Contract: GROWTH_SEED_ORIGIN_IS_DERIVED_NOT_DECLARED
- **Given:** a plant expert file that declares `origin: seed`
- **When:** `--agents` runs
- **Then:** it still reports a finding on `expert fraud-expert`: declaring the
  seed's origin does not hide a plant file from the gate
- **Check:** covered — tests/test-growth-audit.sh::scn_dflt (case 22)

### Contract: GROWTH_EXPERT_NAME_MATCHES_ITS_FILE
- **Given:** `agents/claims-expert.md` declaring `name: claims-adjudicator`, and
  `agents/20-ordered-expert.md` declaring `name: ordered-expert`
- **When:** `--agents` runs
- **Then:** the first reports `HOLLOW       expert claims-expert` naming `only
  some of them can call`; the second, whose name matches once the ordering
  prefix is removed, does not
- **And:** every agent of the seed's own `agents/` satisfies the same rule
  through the tool's `spawn_name`
- **Check:** covered — tests/test-growth-audit.sh::scn_dflt (case 23)

### Contract: GROWTH_EXPERT_DECLARED_READS_MUST_RESOLVE
- **Given:** an expert declaring it reads node `expertise.dotnet`, or collection
  `desing/`, or the slash-less `data`
- **When:** `--agents` runs with the node missing, then the node the seed's
  form, then a substantive node routing to `libraries: dotnet`
- **Then:** the missing node reports `DANGLING`, naming that the expert
  `declares it reads node` `expertise.dotnet`; the form reports `CONTRADICTED expert netting-expert`;
  the real node draws neither; each bad collection is named as `declares it
  reads collection '<name>'`
- **Check:** covered — tests/test-growth-audit.sh::scn_x35 (cases 35 to 37;
  the collections are `scn_x40`)

### Disclosure

### Contract: GROWTH_UNDISCLOSED_UNKNOWN_IS_SILENT
- **Given:** a planned plant whose `legal/` row is UNKNOWN with a blocker and
  whose `docs/graph/changelog.md` never names it
- **When:** the lint runs, then again after a changelog entry naming `legal/`
- **Then:** the first run reports `SILENT       collection legal/` naming
  `changelog.md never names it`; the second reports no `SILENT`
- **And:** in the tool's own `Finding`, `SILENT` is fatal and `UNKNOWN` is not
- **Check:** covered — tests/test-growth-audit.sh::scn_x45

### Contract: GROWTH_DISCLOSED_UNKNOWN_IS_CARRIED_AND_COUNTED
- **Given:** an all-ABSENT plant, its scaffolds renamed, whose `legal/` row is
  UNKNOWN with the blocker `regulatory applicability is the owner's
  determination`, named in a changelog entry whose own row is COVERED
- **When:** the lint runs
- **Then:** it exits 0, reports `UNKNOWN      collection legal/` quoting the
  blocker, reports no `SILENT`, and its summary reads `coverage complete (1
  named blocker(s) carried)`
- **Check:** covered — tests/test-growth-audit.sh::scn_absent (case 50)

### Role adaptations

### Contract: GROWTH_AUDIT_CLAIMS_STRUCTURE_NOT_SUITABILITY
- **Given:** a green plant, then the same plant carrying a synthetic role
  adaptation (a `kind: method`, `origin: project` node under
  `docs/graph/method/` with `format: cypress.role-adaptation/1` and
  `adapts: <agent id>`) bound to a role with a coverage row and cited by that
  row's `artifacts`, a second bound to a role with no coverage row, then an
  invalid candidate (an `adapts` naming no agent, an agent field) and a
  near-miss binding key
- **When:** the lint runs, with `--agents`, with `--json`, and `--plan` on a
  disposable copy
- **Then:** with zero candidates the output is what it was before; a valid
  adaptation opens no row and leaves the record's `cypress.coverage/1` shape
  unchanged, and an `agents[].artifacts` entry citing it resolves
- **And:** the summary prints one line before `audited ...`, reading
  `role adaptations: N candidate(s) checked for structure and resolution
  only ...` and saying that whether a delta suits its role is a review
  question; `--json` carries `role_adaptations: {candidates, scope}` only
  when a candidate exists, and no verdict
- **And:** a structural finding on a candidate (binding, format, fields,
  references) is verdict `CONTRADICTED role adaptation <path>` with the
  composer's finding; there is no new verdict and no line on suitability, and
  a near-miss key is named and never read as a binding
- **And:** the finding names the actual source problem, its scope (every host,
  one composer) and the repair, and separates three things the earlier text
  ran together: a fresh composition that fails, native files generated before
  the fault that may still carry the earlier text, and a running session that
  keeps the prompt it loaded. A new session, or a supported Prime reset, reads
  the repaired graph; the finding claims no hot reload and offers no Prime
  recomposition
- **And:** the audit validates with the seed's own `tools/agent_compose.py`,
  so no plant code runs in the audit process (the SPEC-0007 stance), and a
  plant with or without a placed `docs/graph/agent_compose.py` is audited the
  same way; an expert's projection that is its
  home followed by `## Plant adaptation of ...` is a verbatim copy, not a drift
- **Check:** test — tests/test-growth-audit.sh::scn_role_adaptation

### Handoff

### Contract: GROWTH_HANDOFF_REQUIRES_READINESS
- **Given:** an installed plant with all coverage rows answered
- **When:** its `docs/graph/cycle.py` goes missing
- **Then:** the audit still exits 0 with `coverage complete`. The installed
  entry prompt points to `grow.gate.readiness`, the last gate in grow.
  Its separate read-only command fails and names the missing driver.
- **And:** restoring the driver clears readiness on that plant.
- **Check:** test — tests/test-growth-audit.sh::scn_handoff

## 5. Non-functional requirements

- **Compatibility:** stdlib Python 3. The tool runs from the seed against a
  plant and is never placed in one (SPEC-0011 NEED_BLOCKS_NO_DAILY_WORK).
- **Determinism:** collection and agent rows are derived from the seed, expert
  rows from the plant's graph, and every verdict from the plant's files; no
  verdict depends on a model's judgment.

## 6. Data shapes

The record, `<plant>/.cypress/coverage.json`, tracked beside the plant's
`.cypress/seed.json` stamp:

```yaml
coverage_record:
  schema: "cypress.coverage/1"        # any other value exits 2
  run: grow                           # set by --plan when absent
  seed_version: <manifest.json version of the seed that planned it>
  collections:                        # one per collection of templates/docs/, plus legal/corpus/
    - { name, status, reason, searched: [path], evidence: [citation], leaves, blocker }
  agents:                             # one per roster agent declaring plant_knowledge:
    - { name, reads: [collection or node id], status, reason, searched, evidence,
        artifacts: [path], blocker, absent: { <collection>: { reason, searched } } }
  experts:                            # one per project expert under docs/graph/agents/
    - { name, home, reads, status, motivated_by: [citation], reason, searched,
        evidence, blocker, absent }
  inventory:                          # one per item the scouts found
    - { kind, name, slug, version, significance: core|significant|incidental,
        status, evidence: [citation], reason, searched, blocker,
        expect: [{ path, why }],
        grounding: { required, sources: [citation], unavailable },
        expert: { warranted: true|false, name, why, needs },
        grounded_by: [domain slug] }  # objective rows
  needs: [...]                        # SPEC-0011-grown-not-carried
status: COVERED | ABSENT | UNKNOWN    # empty: BLANK
citation: <plant-relative path>[:line[:col] | :line-line]
```

A planned inventory item's `expect` defaults come from the tool's `KIND_PLAN`
by kind, and an expertise node from its significance (§4
GROWTH_EXPERTISE_NODE_OWED_BY_SIGNIFICANCE). A finding prints as two lines:
`  <VERDICT padded to 12> <row>`, then the detail indented. The lint's last
lines are `  audited <counts>` and the verdict line: `  !! N finding(s) — growth
is not complete. ...` or `  coverage complete` with the carried count and, after
a graft, the plant needs SPEC-0011 names.

## 7. Failure modes

### Failure: RECORD_UNREADABLE
- **Trigger:** the record is not valid JSON, is not an object, declares another
  schema, or holds a row array of the wrong shape
- **Response:** exit 2 with one `!!` line naming what is wrong, never a
  traceback (GROWTH_MALFORMED_RECORD_EXITS_2 holds the wrong-shape arm)
- **Recovery:** fix the record by hand or re-run `--plan`

### Failure: RECORD_ABSENT
- **Trigger:** the plant carries no record
- **Response:** exit 1 with `MISSING` (GROWTH_NO_RECORD_IS_NOT_GROWN)
- **Recovery:** run `--plan` and fill the inventory

## 8. Examples

```text
# Happy: an honest all-ABSENT plant with one disclosed UNKNOWN (scn_absent case 50)
  UNKNOWN      collection legal/
               regulatory applicability is the owner's determination
  audited <n> collection(s), <n> agent(s), 0 expert(s), 1 inventory item(s)
  coverage complete (1 named blocker(s) carried)
exit 0

# Failure: the same row, never named in the changelog (scn_x45)
  SILENT       collection legal/
               UNKNOWN with its blocker named in the record and nowhere the owner reads — docs/graph/changelog.md never names it. ...
exit 1
```

## 9. Acceptance criteria

- [x] AC-1: a plant with no record, an empty inventory or a record planned
  against an older seed is not grown, and a malformed record is refused; maps to GROWTH_NO_RECORD_IS_NOT_GROWN, GROWTH_EMPTY_INVENTORY_FAILS, GROWTH_OLDER_SEED_RECORD_IS_STALE, GROWTH_STAMP_WITHOUT_PROJECTIONS_IS_STALE, GROWTH_MALFORMED_RECORD_EXITS_2
- [x] AC-2: the required rows come from the seed and the plant's graph, and a
  fully grown plant passes; maps to GROWTH_PLAN_DERIVES_REQUIRED_ROWS_FROM_THE_SEED, GROWTH_FULLY_GROWN_PLANT_PASSES, GROWTH_AGENTS_MODE_REPORTS_AGENT_AND_EXPERT_ROWS_ONLY
- [x] AC-3: a collection is covered by an authored leaf and absent only where it
  says so, inside this plant; maps to GROWTH_PLACEHOLDER_PAGE_IS_HOLLOW, GROWTH_ABSENCE_NEEDS_A_REASON, GROWTH_COVERED_COLLECTION_NEEDS_AN_AUTHORED_LEAF, GROWTH_ABSENT_OVER_A_SEED_SCAFFOLD_NAMES_THE_RENAME, GROWTH_AUTHORED_ABSENCE_STATEMENT_IS_NOT_A_SCAFFOLD, GROWTH_WALK_STAYS_INSIDE_THE_PLANT, GROWTH_MODEL_MAP_IS_DISCLOSED_NOT_REQUIRED
- [x] AC-4: each inventory item is held to what its kind and significance owe,
  absent or not; maps to GROWTH_PLANNED_ARTIFACT_MUST_EXIST, GROWTH_PLANNED_ARTIFACT_WITHOUT_A_PATH_IS_NAMED, GROWTH_ABSENT_INVENTORY_ROW_OWES_WHAT_IT_DECLARES, GROWTH_EXPERTISE_NODE_OWED_BY_SIGNIFICANCE, GROWTH_PLANT_OWING_NO_EXPERTISE_GOES_GREEN, GROWTH_INCIDENTAL_ITEM_OWES_AN_INDEX_ROW, GROWTH_FILLED_IN_EXPERTISE_FORM_IS_NOT_A_NODE, GROWTH_PINNED_EXPERTISE_NODE_ROUTES_TO_ITS_LIBRARY, GROWTH_TWO_MAJORS_COMPOSE_A_CHILD_PER_MAJOR, GROWTH_UNOWED_EXPERTISE_NODE_IS_OVER_GROWTH
- [x] AC-5: domains and objectives are planned one way and grounded where they
  rest; maps to GROWTH_PLAN_MIGRATES_ONE_WAY, GROWTH_DOMAIN_OWES_A_GROUNDED_PAGE_AND_ITS_NODE, GROWTH_OBJECTIVE_ARTIFACT_NAMES_ITS_ROW, GROWTH_GROUNDED_BY_NAMES_A_GROUNDED_DOMAIN, GROWTH_OBJECTIVE_PLANT_GOES_GREEN_UNSTAFFED, GROWTH_STALE_PLAN_OMITTING_AN_OWED_PATH_IS_BLANK
- [x] AC-6: every citation and grounding is resolved inside the plant, line and
  raw snapshot included; maps to GROWTH_GROUNDING_RESOLVES_TO_A_FILLED_SOURCE, GROWTH_UNAVAILABLE_GROUNDING_IS_DECLARED_AND_DISCLOSED, GROWTH_ABSOLUTE_PATH_IS_NOT_EVIDENCE, GROWTH_CITED_LINE_MUST_EXIST, GROWTH_MALFORMED_CITATION_IS_NAMED_AS_MALFORMED, GROWTH_SYMLINK_ESCAPING_CITATION_IS_DANGLING, GROWTH_NORMALIZED_SOURCE_KEEPS_RAW_PROVENANCE, GROWTH_RAW_LINE_IS_RESOLVED_TOKEN_BY_TOKEN
- [x] AC-7: an agent row answers each declared collection; maps to GROWTH_AGENT_COVERAGE_IS_ALL_OF, GROWTH_AGENT_COLLECTIONS_ARE_ANSWERED_SEVERALLY, GROWTH_ABSENCE_THAT_FOUND_A_FILLED_LEAF_IS_CONTRADICTED
- [x] AC-8: an expert is a projected plant node, and a staffing decision is a
  reasoned boolean naming its trigger; maps to GROWTH_UNPROJECTED_EXPERT_IS_UNGROWN, GROWTH_PROJECTION_IS_A_VERBATIM_COPY, GROWTH_PAPER_STAFFING_IS_UNSTAFFED, GROWTH_EXPERT_IS_A_PLANT_NODE, GROWTH_EXPERT_ROW_KEEPS_ITS_PROMISES, GROWTH_STAFFING_DECISION_IS_A_REASONED_BOOLEAN, GROWTH_WARRANTED_AGENT_NAMES_ITS_SPAWN_TRIGGER, GROWTH_TEMPLATE_OR_SEED_COPY_IS_NOT_AN_EXPERT, GROWTH_SEED_ORIGIN_IS_DERIVED_NOT_DECLARED, GROWTH_EXPERT_NAME_MATCHES_ITS_FILE, GROWTH_EXPERT_DECLARED_READS_MUST_RESOLVE
- [x] AC-9: an UNKNOWN row passes only when the changelog names it, and the
  summary counts what it carries; maps to GROWTH_UNDISCLOSED_UNKNOWN_IS_SILENT, GROWTH_DISCLOSED_UNKNOWN_IS_CARRIED_AND_COUNTED
- [ ] AC-10: a role adaptation is checked for structure and resolution only, opens no row, and the audit says suitability is a review question; maps to GROWTH_AUDIT_CLAIMS_STRUCTURE_NOT_SUITABILITY
- [x] AC-11: the installed growth flow requires a separate readiness pass even when coverage is complete. This maps to GROWTH_HANDOFF_REQUIRES_READINESS

## 10. Test design

Every contract of the 2026-11-30 back-writing is `covered` by an existing
scenario of `tests/test-growth-audit.sh`, read for what it asserts.
GROWTH_AUDIT_CLAIMS_STRUCTURE_NOT_SUITABILITY (2026-12-13) is kind `test`,
held by the new scenario `scn_role_adaptation`, whose label carries the
contract's name; it passed in the round's full gate runs of 2026-12-13.

| Risk (what breaks, for whom) | Test (file::name, lowest level) | Covers | Origin | Status |
|---|---|---|---|---|
| the audit opens a row for an adaptation, or reads a structural pass as a verdict that the delta suits its role | tests/test-growth-audit.sh::scn_role_adaptation | GROWTH_AUDIT_CLAIMS_STRUCTURE_NOT_SUITABILITY | design | green |
| An owner receives a plant without a working cycle driver. A coverage-only fixture misses this, so the installed handoff is checked with the driver removed and restored | tests/test-growth-audit.sh::scn_handoff | GROWTH_HANDOFF_REQUIRES_READINESS | design | green |

Setup sharing: the suite builds four bases once per run (`installed`,
`planned`, `absent`, `renamed`) and copies one per scenario; each scenario runs
under the gate pool on its own copy. A new scenario starts from one of those
bases.

## 11. Open questions

| Question | Why it matters | Current assumption | Owner | Resolves by |
|---|---|---|---|---|
| The carried count in `coverage complete (N named blocker(s) carried)` counts UNKNOWN findings, not rows. Read from the code, a row that is UNKNOWN and also declares its grounding unavailable gives two UNKNOWN findings, so one row counts 2; no scenario pins the count above 1 | the number is reported about a plant and read as "how many things wait on the owner" | the count is of carried findings, as the code computes it; no test asserts a row counted twice | owner | a decision on whether the count names rows or findings |
| The docstring says exit 2 on "a malformed command line or an unreadable record" and 1 on "any failing verdict"; a plant root with no `docs/graph/`, or a seed root with no `templates/docs/`, exits 1 with an `!!` refusal, not a verdict, and no scenario asserts either | a caller reading exit 1 as "verdicts" misreads a refusal | the code's exit 1 stands; noted, not changed | architect | a later round |
| Whether an ABSENT inventory row must declare `expect` | GROWTH_ABSENT_INVENTORY_ROW_OWES_WHAT_IT_DECLARES holds an ABSENT row to what it declares and asserts no `BLANK` for an empty `expect`; the tool's `needs_staffing` docstring and the scenario both leave the kind-derived arm open | not owed: an ABSENT row with no `expect` is not BLANK | owner | the owner's ruling on the open question the scenario and the code both cite |
| `--json` (findings, `plant_needs`, `source_index_report`) and the `audited` line | no scenario in this spec's scope reads `--json` or the `audited` counts; `scn_x468` reads only its `source_index_report` item (SPEC-0007) | left out of this spec: their shapes are stated in §6 from the code and the docstring, not contracted | architect | a later round |
| The scenarios of cases 46, 49 to 51, 52 to 57 and 58 to 65 carry the comment `no spec contract yet (spec debt)` | with this spec live those comments are stale | the session edits the test comments; this spec does not touch `tests/` | session | the session after this spec lands |

## 12. Changelog

- 2026-11-30 — created back-written from the existing tests by the owner's
  decision of 2026-11-30 to pay the spec debt found by the evidence-first
  conversion of the seed's suite; no behavior changed. Every contract is
  `covered` by a `scn_*` scenario of `tests/test-growth-audit.sh`. The file's
  header says each case pins a false "grown", or an unpassable gate, that
  shipped for real, so every scenario here reproduces a shipped defect and its
  contract states the corrected behavior; `scn_x70` is the exception, a
  characterization pinned before the citation reader moved into
  `tools/source_paths.py`. `scn_x382`, `scn_x468` and the needs scenarios are
  left to SPEC-0005, SPEC-0007 and SPEC-0011, which own them.
- 2026-12-13 — GROWTH_AUDIT_CLAIMS_STRUCTURE_NOT_SUITABILITY added under §4
  "Role adaptations", with AC-10, for round 10.0.0's plant-owned role
  adaptation
  ([ADR-0039](../decisions/adr-0039-role-adaptation-is-a-plant-owned-method-node.md)).
  Validity is mechanical and suitability is judgment: the audit names a
  structural finding as CONTRADICTED and leaves the suitability of a delta to
  review. The contract is kind `test`, held by the new `scn_role_adaptation`;
  it is not recorded passing yet. The status stays `back-written` for the
  earlier contracts.
- 2026-12-13 — The §10 risk row of
  GROWTH_AUDIT_CLAIMS_STRUCTURE_NOT_SUITABILITY turns `green`:
  `scn_role_adaptation` passed in the round's full gate run of 2026-12-13.
- 2026-12-13 — Added GROWTH_HANDOFF_REQUIRES_READINESS and AC-11. The
  installed protocol requires readiness after canonize and advises a new
  plant session. The audit keeps its existing verdicts and record format.
- 2026-12-21. A harvest correction. GROWTH_AGENT_COLLECTIONS_ARE_ANSWERED_SEVERALLY
  no longer reads a collection's own index as content that contradicts an
  `absent` entry.
