---
status: back-written
status_date: 2026-11-30
owner: architect
status_evidence: tests/test-graft-tools.sh (the GT, GA, GL and GR cases each contract's Check line names, wired into tests/run.sh through the graft-tools step); written back from what those cases assert today, no case written or changed for this spec
---

# SPEC-0012: the graft tools, audit, ledger and run

## 0. Metadata

- **Identifier:** SPEC-0012-graft-tools
- **Status:** see frontmatter (single home)
- **Owner:** architect
- **Date:** 2026-11-30
- **Last reviewed:** 2026-11-30
- **Related grill section:** none; back-written over shipped tools
- **Related ADRs:** adr-0014-graft-reconciles-every-graph-engine (the engine
  pairs the audit and the run read); adr-0022-the-plant-model-map (the
  disclosed model map); adr-0003-enforcement-layering-honesty (a check that
  did not run is not reported as run); adr-0039-role-adaptation-is-a-plant-owned-method-node (accepted; a graft keeps the
  plant's role adaptations, and a downgrade is coordinated)
- **Related specs:** SPEC-0001-install-placement (the backups these tools
  read, the engine reconciliation, and the graft-run rows named in §2);
  SPEC-0010-spec-conversion (the SHAPE-MIGRATED class and the first worth
  baseline); SPEC-0005-cycle-economy (the trust markers graft-run lists)
- **Related wiki pages:** none (stdlib Python only)
- **Supersedes:** none
- **Superseded by:** none
- **Contract form:** kinds
- **Trust path:** yes   # the contracts that keep a plant's authored content from being lost or written over unseen, named in §5
- **Sign-offs:** none; back-written, so no promotion was signed

## 1. Summary

Seed tools carry a graft's mechanical half, and each runs against a
plant, which is somebody else's repository. `tools/graft-audit.py` reads the
backups an install left and says whether the fast-forward buried a plant
customization or overwrote plant knowledge, reports template scaffolds a
plant never filled (and renames or removes them on request), re-checks the
files a graft record claims it kept, and reports the currency of the kernel,
the node schema and the graph engines. `tools/graft-ledger.py` prints the
three-way table a graft starts from and the base it rests on.
`tools/graft-run.py` copies the plant into a stage, runs the installer and
the other tools there, and prints the Phase 7 gate table, never writing in
the plant. The owner decided on 2026-11-30 to pay the seed's spec debt found
by the evidence-first conversion of the seed's own suite, and these tools had
tests and no spec. Every contract below states what the code does today and
what an existing case in `tests/test-graft-tools.sh` already asserts.

## 2. Scope

- **In scope:**
  - `tools/graft-audit.py`, backup audit: the CUSTOMIZED and knowledge
    overwrite gates, the refusal of a vacuous audit, the `--date`, `--tokens`
    and `--base` readings, the command line, the plant signals, the map of a
    delivered tool, an engine backup read against the current engine, and
    the walk that skips a nested plant and a vendored seed checkout
  - `tools/graft-audit.py`, currency: the kernel body in replace mode, the
    engine-currency comparison of one pair, the absence of an engine verdict
    when none was asked for, and the node schema
  - `tools/graft-audit.py --unfilled`, with `--rename` and `--prune`
  - `tools/graft-audit.py --record`
  - `tools/graft-ledger.py`: the classes, and the base by tag, by content
    lineage, as a lower bound and from `--base-dir`
  - `tools/graft-shapes.py` and record compatibility in `tools/graft-ready.py`
  - `tools/graft-run.py`: the stage refusal, the untouched plant, the stage
    copy and its install log, the engines in the stage, the derived tokens,
    the gate table and the exit code it sets, the base passed to the audit,
    the adapters inferred for an old stamp, and the routes row's hook-check
    report
- **Out of scope, owned elsewhere (cited, not restated):**
  - SPEC-0001 EVERY_BACKUP_IS_CLASSIFIABLE: no backup is `UNMAPPED`, and an
    unclassifiable one fails the audit (X390 to X392, the GA-C3 projection
    case)
  - SPEC-0001's scope item for the reconciliation `tools/graft-graph-engine.py`
    performs, with ENGINE_RECONCILE_PICKS_CONFIG_BY_ENGINE and
    EXISTING_PLANT_RECEIVES_CURRENT_ENGINES (X383, X385, X386, X644); the
    engine merge cases GT01, GT03 and GT04 are §11's first row
  - SPEC-0001 ENGINE_AUDIT_CHECKS_EVERY_PAIR and ENGINE_LEFT_STALE_BY_GRAFT:
    one engine line per pair, a malformed or unreadable pair fails, a STALE
    engine does not gate the audit's exit code (X387, X389)
  - SPEC-0001 HUB_KEPT_CANONICAL_IN_COMPOSE_MODE: the kernel check in compose
    mode (X485)
  - SPEC-0001 CHECK_FLAGS_RETIRED_HARNESS_ENTRY, CHECK_FLAGS_ORPHAN_HARNESS_ENTRY
    and CHECK_FLAGS_RETIRED_GRAPH_NODE: `--harness` and the RETIRED and ORPHAN
    lines; PLACED_PAGE_CARRIES_ITS_PROVENANCE: the CORPUS-PLACED class
  - SPEC-0001 CHECK_EXECUTES_EACH_WIRED_HOOK: what `install.sh <host> --check`
    runs; this spec holds only how graft-run's routes row reports it
  - SPEC-0001 GRAFT_RUN_NAMES_PLAN_DEFECTS_THE_UPGRADE_RAISES (X493),
    GRAFT_RUN_TIES_LINT_ERRORS_TO_RETIRED_NODES (X469),
    INSTALL_KEEPS_DIVERGED_MACHINERY (X500) and
    GRAFT_RUN_RECREATED_LEAVES_OUT_SEED_NEW (X499)
  - SPEC-0010 SPEC_CONVERT_BACKUP_IS_AUDITED (the SHAPE-MIGRATED class),
    GRAFT_ENGINE_KEEPS_THE_PLANT_TEST_LAYOUT, GRAFTED_ENGINES_LINT_AS_A_FRESH_INSTALL,
    NEW_ENGINES_LINT_EXISTING_RECORDS_UNCHANGED and
    GRAFT_RECORDS_THE_FIRST_WORTH_BASELINE (X644 to X648)
  - SPEC-0005 TRUST_MARKER_IS_SETTLED: the judgment items graft-run lists
    from `graph-lint.py --trust-unsettled` (X497)
  - the installer's own writes and backups (SPEC-0001), the walk's rule in
    `tools/plant_walk.py` beyond the audit's use of it, the judgment rows of
    the gate table, and the steward's ratification (`protocols/graft.md`)

## 3. User-facing behavior

A steward grafting a newer seed onto a plant runs
`python3 <seed>/tools/graft-run.py <plant> <seed> --stage <dir>` and reads a
gate table at the end of stdout, one line per Phase 7 row, while the plant is
left as it was. On the plant after the real install, the steward runs
`graft-audit.py` over the run's backups with the plant's tokens and the base,
`--unfilled` for the scaffolds, and `--record` last against the graft record.
`graft-ledger.py` gives the three-way table and the base on its own. Each
tool says when it refuses, and a refusal never reads as a clean result.

## 4. Functional contracts

The cases run the tools on synthetic plants and seeds built in a temporary
directory, on `tests/fixtures/graft/`, or, for graft-run, on a plant the
seed's own `install.sh` placed and the case then edited. A case's label (GT,
GA, GL, GR) is printed by the suite and named beside each Check line.

### Backup audit

### Contract: AUDIT_GATES_A_BURIED_CUSTOMIZATION
- **Given:** a plant whose backups of one date are a graph-home agent, a
  flattened skill (`docs/graph/skills/<name>.md` from the seed's
  `skills/<name>/SKILL.md`) and a `.claude/agents/` projection each identical
  to its seed source; one agent backup carrying a line with a `--tokens`
  token the seed does not carry; and one an older seed version with no plant
  signal
- **When:** `graft-audit.py <plant> <seed> --date=<date> --tokens=<token>` runs
- **Then:** it counts `'CUSTOMIZED': 1`, `'DELTA': 1` and `'IDENTICAL': 3`,
  prints no `knowledge overwrite` for the seed-owned machinery under
  `docs/graph/`, and exits 1
- **Check:** covered — tests/test-graft-tools.sh::case_audit_classifies_and_gates_buried_customization (GT05)

### Contract: AUDIT_PASSES_A_CLEAN_FAST_FORWARD
- **Given:** the same plant with the customized backup removed
- **When:** the same audit runs
- **Then:** it exits 0
- **Check:** covered — tests/test-graft-tools.sh::case_audit_clean_fast_forward_exits_0 (GT06)

### Contract: AUDIT_GATES_A_PLANT_KNOWLEDGE_OVERWRITE
- **Given:** a backup over plant-authored graph content: a node under
  `docs/graph/nodes/`, the plant's `docs/graph/_schema.md`, or a
  `docs/graph/skills/<name>.md` no seed source backs
- **When:** the audit runs over that backup's date
- **Then:** each prints `knowledge overwrite` and exits 1
- **And:** the plant skill's backup is also listed under `UNMAPPED backup`
  (GT12 is the `_schema.md` arm, GT13 the skill arm)
- **Check:** covered — tests/test-graft-tools.sh::case_audit_flags_plant_graph_overwrite (GT07)

### Contract: AUDIT_REFUSES_A_ROOT_WITH_NO_GRAPH
- **Given:** a plant root with no `docs/graph/`
- **When:** the audit runs
- **Then:** it prints `not a plant root` and exits 1, because auditing
  nothing proves nothing
- **Check:** covered — tests/test-graft-tools.sh::case_audit_refuses_non_plant_root (GT08)

### Contract: AUDIT_REFUSES_A_DATE_THAT_AUDITS_NOTHING
- **Given:** a plant with backups, none stamped with the `--date` given
- **When:** the audit runs with that date
- **Then:** it prints `wrong --date` and exits 1, never the clean line a real
  audit earns
- **Check:** covered — tests/test-graft-tools.sh::case_audit_refuses_wrong_date (GT09)

### Contract: AUDIT_DATE_IS_A_STAMP_PREFIX
- **Given:** two backups of one day, stamped `<day>-160000` and `<day>-170000`
- **When:** the audit runs with `--date=<day>` and again with `--date=<day>-16`
- **Then:** the first prints `backups audited: 2` and the second
  `backups audited: 1`, and both exit 0
- **Check:** covered — tests/test-graft-tools.sh::case_audit_date_is_stamp_prefix (GT10)

### Contract: AUDIT_READS_SPACE_FORM_OPTIONS_AND_REFUSES_A_STRAY_ARGUMENT
- **Given:** a backup whose one added line carries a plant token
- **When:** the audit runs with `--date <date> --tokens <token>`, each value
  as a separate argument
- **Then:** it classifies as the `=` form does, `'CUSTOMIZED': 1`, and exits 1
- **And:** a third positional argument exits 2
- **Check:** covered — tests/test-graft-tools.sh::case_audit_space_form_flags_and_stray_positional (GT11)

### Contract: AUDIT_REFUSES_A_FLAG_TAKEN_AS_A_VALUE
- **Given:** `--tokens --engine=x`, where an option's value would be another
  option
- **When:** the audit parses its command line
- **Then:** it exits 2 and audits nothing with default tokens
- **Check:** covered — tests/test-graft-tools.sh::case_audit_rejects_flag_swallowing_flag (GT14)

### Contract: AUDIT_MAPS_A_DELIVERED_TOOL_TO_ITS_SEED_SOURCE
- **Given:** a backup of `docs/graph/status-register.py` identical to the
  seed's `tools/status-register.py`, beside the three identical backups of
  AUDIT_GATES_A_BURIED_CUSTOMIZATION
- **When:** the audit runs
- **Then:** it counts `'IDENTICAL': 4`, prints no `knowledge overwrite`, and
  exits 0
- **Check:** covered — tests/test-graft-tools.sh::case_audit_status_register_is_registered (GT15)

### Contract: AUDIT_IGNORES_A_GENERIC_PHRASE_THE_SEED_SHIPS
- **Given:** a protocol backup whose only self-referring phrase
  (`this project's`) the seed source also carries, reworded around it
- **When:** the audit runs with no tokens
- **Then:** it prints no `FF-overwritten plant customization`
- **Check:** covered — tests/test-graft-tools.sh::case_audit_generic_seed_phrase_is_not_signal (GT24)

### Contract: AUDIT_REPORTS_A_TOKEN_OR_A_PHRASE_THE_SEED_LACKS
- **Given:** a backup carrying a `--tokens` token, and another carrying a
  generic phrase (`our stack`) the seed source does not
- **When:** the audit runs over each
- **Then:** each prints `FF-overwritten plant customization`
- **Check:** covered — tests/test-graft-tools.sh::case_audit_true_signals_still_fire (GT25)

### Contract: AUDIT_MATCHES_A_TOKEN_AT_WORD_EDGES
- **Given:** `--tokens=ace`, a backup whose only `ace` is inside `replaced`,
  and a backup where `ace` stands as its own word
- **When:** the audit runs over each
- **Then:** the first prints no customization; the second prints
  `FF-overwritten plant customization` and names `signal: ace`
- **Check:** covered — tests/test-graft-tools.sh::case_audit_token_matches_at_word_edges (GT26)

### Contract: AUDIT_READS_A_BASE_IDENTICAL_BACKUP_AS_DELTA
- **Given:** a seed Git checkout with two commits, and a plant backup
  byte-identical to the seed file at the first, carrying a `--tokens` token
- **When:** the audit runs without `--base`, then with `--base <first commit>`
- **Then:** without it the backup is `'CUSTOMIZED': 1`, exit 1; with it the
  backup is `'DELTA': 1` and `'CUSTOMIZED': 0`, exit 0
- **And:** under `--base`, a backup carrying a token line the base lacks is
  still `'CUSTOMIZED': 1`, exit 1
- **Check:** covered — tests/test-graft-tools.sh::case_audit_base_identical_is_delta (GA-C1)

### Contract: AUDIT_READS_AN_ENGINE_LINE_THE_ENGINE_KEPT_AS_NOT_LOST
- **Given:** a plant `graph-lint.py` with a commented config, reconciled by
  `graft-graph-engine.py`, whose backup's token lines survive in the plant's
  current engine
- **When:** the audit runs over that backup's stamp
- **Then:** it counts `'CUSTOMIZED': 0` and exits 0
- **And:** an engine backup carrying a token line the current engine lacks
  is `'CUSTOMIZED': 1`, exit 1
- **Check:** covered — tests/test-graft-tools.sh::case_audit_engine_signal_survives (GA-C2)

### Contract: AUDIT_SKIPS_A_NESTED_PLANT_COPY
- **Given:** a plant with one clean backup, and below it a directory holding
  its own `.cypress/seed.json` with backups of its own, one of a later day
- **When:** the audit runs with `--date` of the plant's backup, and again with
  no `--date`
- **Then:** both print `backups audited: 1` and exit 0; the first prints
  neither `UNMAPPED backup` nor `knowledge overwrite`, and the nested copy's
  later stamp does not choose the default date
- **Check:** covered — tests/test-graft-tools.sh::case_audit_skips_nested_plant_copy (GA-C4)

### Contract: AUDIT_SKIPS_A_VENDORED_SEED_CHECKOUT
- **Given:** a plant with one clean backup, and below it a seed checkout (its
  `manifest.json`, `install.sh` and `core/AGENTS.md`, no stamp) holding backups
- **When:** the audit runs
- **Then:** it prints `backups audited: 1` and exits 0
- **Check:** covered — tests/test-graft-tools.sh::case_audit_skips_nested_seed_checkout (GA-C5)

### Kernel, engine and schema currency

### Contract: AUDIT_GATES_A_STALE_OR_EXTENDED_KERNEL
- **Given:** a plant in replace mode whose `AGENTS.md` is compared with the
  seed's `core/AGENTS.md`
- **When:** the audit runs
- **Then:** an identical body prints `kernel: current` and exits 0; a body
  missing a seed line prints `KERNEL STALE` and exits 1; the seed body plus
  plant lines, with no standing deviation, prints `KERNEL EXTENDED` (never
  `KERNEL STALE`) counting `2 plant-authored line`, and exits 1
- **Check:** covered — tests/test-graft-tools.sh::case_audit_kernel_currency (GT22)

### Contract: STANDING_KERNEL_DEVIATION_CLEARS_AN_EXTENDED_KERNEL
- **Given:** an extended kernel and a `docs/graph/nodes/deviation.<slug>.md`
  with `kind: deviation`
- **When:** the audit runs
- **Then:** with `status: standing` and `departs_from: kernel.body` (an inline
  comment allowed) it prints `standing deviation <id>` with the node's
  `ends_when`, no `!! KERNEL` line, and exits 0
- **And:** a `closed` deviation, a deviation departing from another fact, or
  the same node named `_deviation.template.md` leaves `KERNEL EXTENDED`,
  exit 1; and a standing deviation does not excuse a body missing a seed
  line, which stays `KERNEL STALE`, exit 1
- **Check:** covered — tests/test-graft-tools.sh::case_audit_kernel_currency (GT22)

### Contract: AUDIT_READS_A_GENERATED_VIEW_ON_ITS_ADDED_LINES
- **Given:** a backup of a generated harness view, and a `--tokens` word its generator carries
- **When:** the audit runs
- **Then:** signals are read only on lines that no generator text (current, `--base`, always-loaded) carries: a stale view is
  `GENERATED`, and one with a plant line holding the word is `CUSTOMIZED`
- **Check:** covered — tests/test-graft-tools.sh::case_audit_tokens_skip_lines_the_generator_carries (GA-T1)

### Contract: AUDIT_READS_A_SEED_TEMPLATE_BACKUP_AS_MACHINERY
- **Given:** a backup of a seed-backed template under `docs/graph/templates/` whose frontmatter says `origin: project`
- **When:** the audit runs
- **Then:** it is not counted as a knowledge overwrite when it is byte-equal to a
  seed revision of that template
- **And:** a plant's own file there, or one holding a line of the plant's, still is
- **Check:** covered — tests/test-graft-tools.sh::case_audit_seed_template_backup_is_not_knowledge (GA-O1)

### Contract: ENGINE_CURRENCY_SKIPS_CONFIG_ASSIGNMENTS
- **Given:** a seed engine whose `KINDS` assignment spans two lines and a
  plant engine with its own one-line `KINDS` and `ROOT_ID`, the rest identical
- **When:** the audit's engine-currency comparison runs over the pair
- **Then:** it reports the engine current, with no `STALE`
- **And:** once the seed engine gains a function the plant lacks, it reports
  `STALE` with `2 seed engine line`
- **Check:** covered — tests/test-graft-tools.sh::case_audit_engine_currency_multiline_config (GT23)

### Contract: AUDIT_WITHOUT_ENGINE_PAIRS_PRINTS_NO_ENGINE_VERDICT
- **Given:** a plant and seed, and no `--engine` option
- **When:** the audit runs
- **Then:** its output names no `graph engine` verdict
- **And:** the same case's other arm, an `--engine` pair naming files that do
  not exist exiting non-zero, is SPEC-0001 ENGINE_AUDIT_CHECKS_EVERY_PAIR's
  unreadable-pair clause, cited here and not restated
- **Check:** covered — tests/test-graft-tools.sh::case_audit_missing_engine_file_fails_loudly (GT27)

### Contract: SCHEMA_CURRENCY_IS_REPORTED_NOT_GATED
- **Given:** a seed `templates/knowledge-graph/_schema.md` and the plant's
  `docs/graph/_schema.md`
- **When:** the audit runs
- **Then:** an identical schema prints `node schema: current`; a schema
  missing the seed's terms prints `node schema STALE`; the seed's schema plus
  a plant line prints `node schema: current` and the audit exits 0
- **Check:** covered — tests/test-graft-tools.sh::case_audit_schema_currency (GT28)

### Contract: SCHEMA_CURRENCY_COMPARES_CONTRACT_TERMS
- **Given:** a plant schema written in the plant's own words that keeps every
  section heading, fenced frontmatter key and backticked vocabulary term the
  seed's names
- **When:** the audit runs
- **Then:** it prints `node schema: current`
- **And:** the same schema without the `status` key and the `closed` term
  prints `node schema STALE` and names the missing terms, not a count alone
- **Check:** covered — tests/test-graft-tools.sh::case_audit_schema_currency_by_contract_terms (GT29)

### Unfilled scaffolds

### Contract: UNFILLED_REPORTS_EACH_TEMPLATE_IDENTICAL_LEAF
- **Given:** a plant (the `tests/fixtures/graft/` plant) with one leaf
  byte-identical to its template under the seed's `templates/docs/`, one
  filled leaf and a plant node with no template
- **When:** `graft-audit.py <plant> <seed> --unfilled` runs
- **Then:** it prints exactly one line, `  UNFILLED docs/graph/<rel>` for the
  identical leaf, and `unfilled scaffolds: 1 reported`, exits 1, and renames
  and removes nothing
- **Check:** covered — tests/test-graft-tools.sh::case_unfilled_reports_identical_scaffold (GT16)

### Contract: UNFILLED_MATCHES_EARLIER_TEMPLATE_REVISIONS
- **Given:** a leaf byte-identical to an earlier committed revision of its
  template, which the seed has since changed, and a filled leaf
- **When:** `--unfilled` runs against a seed that is a Git work tree
- **Then:** the first leaf is reported `UNFILLED` and the filled one is not
- **Check:** covered — tests/test-graft-tools.sh::case_unfilled_matches_an_earlier_template_revision (GT30)

### Contract: UNFILLED_RENAME_KEEPS_THE_BODY
- **Given:** that plant
- **When:** `--unfilled --rename` runs
- **Then:** it exits 0, prints `unfilled scaffolds: 1 renamed`, and the leaf
  is now `<name>.unfilled.md` with its template bytes and no file at its old
  name; the filled leaf and the plant node are untouched
- **And:** a report-only pass afterwards exits 0 with `unfilled scaffolds: 0`
- **Check:** covered — tests/test-graft-tools.sh::case_unfilled_rename (GT17)

### Contract: UNFILLED_PRUNE_REMOVES_ONLY_THE_SCAFFOLD
- **Given:** a fresh copy of that plant
- **When:** `--unfilled --prune` runs
- **Then:** it exits 0, prints `unfilled scaffolds: 1 removed`, the leaf is
  gone with no `.unfilled.md` left, and the filled leaf is still there
- **Check:** covered — tests/test-graft-tools.sh::case_unfilled_prune (GT18)

### Contract: UNFILLED_MODEL_MAP_IS_DISCLOSED
- **Given:** a plant whose `docs/graph/models.md` is the seed's map template
- **When:** `--unfilled` runs with no other unfilled leaf
- **Then:** it prints one `DISCLOSED` line naming `docs/graph/models.md`, no
  `UNFILLED` line for it, `unfilled scaffolds: 0 reported`, and exits 0
- **And:** with another leaf unfilled it exits 1 naming that leaf `UNFILLED`
  and still prints the `DISCLOSED` line; `--rename` leaves `models.md` in
  place and writes no `models.unfilled.md` (adr-0022)
- **Check:** covered — tests/test-graft-tools.sh::case_unfilled_model_map_disclosed (GT-MAP)

### Contract: EXECUTED_VERIFICATION_RUNBOOK_IS_FILLED
- **Given:** a plant `verification.md` in its runbooks folder, byte-identical
  to its template
- **When:** `--unfilled` runs
- **Then:** with no gate row marked `executed` it is `UNFILLED`, exit 1; with
  a template carrying an `executed` gate row it is not reported, exit 0
- **Check:** covered — tests/test-graft-tools.sh::case_unfilled_verification_exemption (GT19)

### Contract: UNFILLED_MIRRORS_THE_SEED_TEMPLATE_TREE
- **Given:** a plant holding the real seed's rollback runbook template at its
  mirrored path under `docs/graph/`
- **When:** `--unfilled` runs against this seed
- **Then:** it prints `UNFILLED` for that leaf and exits 1
- **Check:** covered — tests/test-graft-tools.sh::case_unfilled_real_seed_layout (GT20)

### Contract: UNFILLED_REMEDIES_NEED_UNFILLED_AND_EXCLUDE_EACH_OTHER
- **Given:** a plant and seed
- **When:** the audit runs with `--prune` alone, with `--unfilled --rename
  --prune`, and with `--unfilled` against a seed root holding no
  `templates/docs/`
- **Then:** the first two exit 2, and the third exits 1 naming `templates/docs`
- **Check:** covered — tests/test-graft-tools.sh::case_unfilled_flag_discipline (GT21)

### The graft record

### Contract: RECORD_GATES_A_LOST_DELTA
- **Given:** a graft record whose newest entry lists a merged file now
  byte-equal to its seed source and a kept file that still differs, and whose
  older entry lists a third file byte-equal to the seed
- **When:** `graft-audit.py <plant> <seed> --record <record>` runs
- **Then:** it names the merged file `LOST` and exits 1, and names neither the
  kept file nor the older entry's file `LOST`
- **And:** once the merged file carries a plant line again, it exits 0
- **Check:** covered — tests/test-graft-tools.sh::case_audit_record_kept_delta_lost (GA-K1)

### Contract: RECORD_READS_THE_LATEST_DATED_GRAFT_HEADING
- **Given:** a record whose older entry is `# Graft — ... — <date>` listing a
  file that kept its delta, and whose newer entry is a date-first lower-case
  heading, `# <later date> — graft: ...`, listing a file that lost it
- **When:** `--record` runs
- **Then:** it reads the later-dated entry, names its file `LOST`, and exits 1
- **Check:** covered — tests/test-graft-tools.sh::case_audit_record_date_first_heading (GA-K2)

### Contract: RECORD_READS_EVERY_PATH_OF_A_BOLD_LABEL_BULLET
- **Given:** an entry `## Grafted from ... (<date>)` whose files sit on
  bold-label bullets: a `**Merged (...):**` line naming two backticked paths,
  one lost and one kept, and a `**Fast-forwarded:**` line naming a third
- **When:** `--record` runs
- **Then:** it names the lost path `LOST` and the other `KEPT`, never checks
  the fast-forwarded file, and exits 1
- **Check:** covered — tests/test-graft-tools.sh::case_audit_record_bold_label_bullets (GA-K3)

### Contract: RECORD_WITH_NO_READABLE_FILE_FAILS_CLOSED
- **Given:** a newest graft entry whose Merged text is prose naming no file
  the audit can read
- **When:** `--record` runs
- **Then:** it prints `NO-PATH` and exits 1
- **And:** an entry whose Merged and Kept sections each say `- none` exits 0
- **Check:** covered — tests/test-graft-tools.sh::case_audit_record_zero_files_fails_closed (GA-K4)

### Contract: RECORD_BEFORE_NAMES_A_TRUNCATED_RECORD
- **Given:** the plant's changelog and the copy of it taken before the graft
- **When:** `--record <changelog> --before <copy>` runs
- **Then:** a changelog that still begins with the copy's bytes prints
  `APPENDED`, and the record is judged as without the flag
- **And:** one whose earlier entries were replaced prints `TRUNCATED` and exits 1
- **Check:** covered — tests/test-graft-tools.sh::case_audit_record_truncated_changelog (GA-K6)

### Contract: RECORD_READS_A_PROSE_BULLET_AS_PROSE
- **Given:** a Merged or Kept bullet that names no file and may name none: no backtick, `/`, file suffix
  or `*file` name anywhere in it, and a first word that does not stand alone, is not set off by
  punctuation and is no file of the plant
- **When:** `--record` runs
- **Then:** it prints `PROSE` with the bullet and checks no file for it; an entry with no other
  readable file still fails closed, `- none` beside it or not
- **And:** any other bullet is checked by the file it names, or fails as `NO-PATH`; a lost file
  with no suffix named inside a longer sentence reads as prose, and the `PROSE` line shows it
- **Check:** covered — tests/test-graft-tools.sh::case_audit_record_none_beside_prose_fails (GA-K8),
  case_audit_record_named_file_is_not_prose (GA-K9)
- **Check:** covered — tests/test-graft-tools.sh::case_audit_record_prose_bullet_is_not_a_path (GA-K7)

### The ledger

### Contract: LEDGER_CLASSIFIES_EACH_MACHINERY_FILE
- **Given:** a seed Git repository tagged v1.0.0, v1.1.0 and v1.2.0, and a
  plant stamped 1.1.0 that edited some machinery files
- **When:** `graft-ledger.py <plant> <seed>` runs
- **Then:** it exits 0 and prints exactly one row with exactly one class for
  each file: `FAST-FORWARD` for a file the plant kept at the base that the
  seed moved on; `KEEP-PLANT` for one the plant edited and the seed did not;
  `MERGE` for one both edited; `CURRENT` for one equal to the seed's, a
  `core/method/` source mapped to `docs/graph/method/` included; `SEED-NEW`
  for one neither the base nor the plant has; `HARVESTED` for one whose plant
  additions the seed now carries; and `MERGE` for one where the plant removed
  a line the seed still carries, whatever it added
- **And:** the plant's own node gets no row
- **Check:** covered — tests/test-graft-tools.sh::case_ledger_classifies_three_ways (GL-a)

### Contract: LEDGER_CLASSES_A_LACKED_FILE_ABSENT
- **Given:** a file the base had and the seed changed, which the plant lacks
- **When:** `graft-ledger.py` runs
- **Then:** its row is `ABSENT`, not `MERGE`
- **Check:** covered — tests/test-graft-tools.sh::case_ledger_classes_a_lacked_file_absent (GL-g)

### Contract: LEDGER_BASE_IS_THE_STAMPED_TAG
- **Given:** that seed and plant, the stamped version tagged v1.1.0
- **When:** `graft-ledger.py <plant> <seed> --base` runs
- **Then:** it exits 0, prints `v1.1.0`, says the base came from the tag, and
  does not say `inferred`
- **Check:** covered — tests/test-graft-tools.sh::case_ledger_base_from_tag (GL-c)

### Contract: LEDGER_INFERS_THE_BASE_BY_CONTENT_LINEAGE
- **Given:** a copy of that seed with the v1.1.0 tag deleted
- **When:** `--base` runs
- **Then:** it exits 0, prints the commit at which the most plant machinery
  files are byte-equal to the seed's and no other release's commit, says the
  base is `inferred`, and prints a line naming the match count, 3
- **And:** it does not call the base a `lower bound`, because the stamped
  version is in the retained history
- **Check:** covered — tests/test-graft-tools.sh::case_ledger_base_inferred_by_lineage (GL-d)

### Contract: LEDGER_NAMES_A_BASE_OLDER_THAN_HISTORY_A_LOWER_BOUND
- **Given:** a seed whose history starts at 1.1.0 and a pristine plant
  stamped 1.0.0
- **When:** `graft-ledger.py <plant> <seed>` runs, then again with
  `--base-dir <a copy of the 1.0.0 files>`
- **Then:** the first exits 0 calling the inferred base a `lower bound` and
  offering `--base-dir`; the second exits 0, prints `base:` naming the
  directory, and classes the files the plant never touched `FAST-FORWARD` or
  `CURRENT`, not `MERGE`
- **Check:** covered — tests/test-graft-tools.sh::case_ledger_base_predates_history (GL-e)

### Contract: LEDGER_ROWS_A_NEW_ADAPTER_FILE_SEED_NEW
- **Given:** a seed that added `integrations/claude-code/resume-hook.py` since
  the plant's base, and a plant carrying `.claude/` without that file and
  carrying neither `.github/hooks/` nor `.prime/`
- **When:** `graft-ledger.py <plant> <seed>` runs
- **Then:** it exits 0 and prints the row
  `  SEED-NEW  .claude/resume-hook.py  <- integrations/claude-code/resume-hook.py`
  (column padding aside), and no row for an adapter directory the plant lacks
- **Check:** covered — tests/test-graft-tools.sh::case_ledger_new_adapter_file_is_seed_new (GL-f)

### The run

### Contract: GRAFT_RUN_REFUSES_A_STAGE_INSIDE_THE_PLANT
- **Given:** a plant, and `--stage` naming a directory inside it, or a path
  that reaches it through a symlink
- **When:** `graft-run.py <plant> <seed> --stage <dir>` runs
- **Then:** it exits 2 saying the stage is inside the plant, makes no stage,
  and leaves the plant's checksum, `.git` included, unchanged
- **Check:** covered — tests/test-graft-tools.sh::case_run_refuses_stage_inside_plant (GR-a)

### Contract: GRAFT_RUN_LEAVES_THE_PLANT_BYTE_IDENTICAL
- **Given:** a plant installed from this seed and edited, as a Git
  repository, and a stage that is a sibling whose name extends the plant's
- **When:** the run completes
- **Then:** the stage is not refused, it exists, and a checksum of every entry
  under the plant, `.git` included, equals the one taken before the run
- **Check:** covered — tests/test-graft-tools.sh::case_run_leaves_plant_byte_identical (GR-b)

### Contract: GRAFT_RUN_INSTALLS_INTO_A_STAGE_COPY_AND_KEEPS_THE_LOG
- **Given:** that run
- **When:** the stage is read
- **Then:** it holds a copy of the plant (with the plant's own node) in which
  the installer re-placed the seed protocol the plant had deleted, byte-equal
  to the seed's, and a captured install log carrying the installer's
  `[seed] done.` line
- **Check:** covered — tests/test-graft-tools.sh::case_run_stage_holds_installed_copy_and_log (GR-c)

### Contract: GRAFT_RUN_RECONCILES_THE_THREE_ENGINES
- **Given:** that run, over a plant whose `grill-lint.py` was stale and whose
  `graph-lint.py` carried the plant's `KIND_PREFIX`
- **When:** `graft-audit.py` checks the stage copy's three engines against the
  seed's
- **Then:** it prints `graph engine: current` three times, and the copy's
  `graph-lint.py` keeps the plant's `KIND_PREFIX`
- **Check:** covered — tests/test-graft-tools.sh::case_run_reconciles_three_engines (GR-d)

### Contract: GRAFT_RUN_DERIVES_TOKENS_FROM_THE_PLANT
- **Given:** that run
- **When:** its stdout is read
- **Then:** it prints a `--tokens` list holding the plant's directory name, an
  id of a node the plant authored (whole or its name part), and the stamp's
  `seed` value
- **Check:** covered — tests/test-graft-tools.sh::case_run_derives_tokens_from_plant (GR-e)

### Contract: GRAFT_ADOPTS_THE_INSTALLED_WORKFLOW
- **Given:** a trusted plant after placement with the new stamp, an old
  spec reader and a project-specific test layout
- **When:** the steward runs the new seed's `tools/graft-ready.py` on that
  plant, first read-only and then after ratification with
  `--adopt-engines-from` and the saved ledger base
- **Then:** the first check blocks. The second verifies every proposed
  engine before replacing any, keeps the layout and backups, refreshes the
  source index and checks the recorded hosts. A second adoption of the same
  engines writes no further engine backup.
- **And:** unrecognized engine logic, a stale helper or a stale projection
  blocks handoff. A failed write or host check can follow earlier writes.
  Verify every installed host even after partial placement. Include the
  full set of applicable graph tools and the Claude router and reader.
  A missing stamp cannot hide a restored protocol on an existing plant.
  Inspect the checkpoint and repeat the check on the applied plant.
  Rehearsal and live activation are separate evidence.
- **Check:** test — tests/test-graft-tools.sh::case_graft_adopts_workflow (GR-ready)

### Contract: GRAFT_READY_READS_A_REVIEWED_COMPANION
- **Given:** a plant whose brief template carries reviewed list items appended to its COMPANION block, and an independent
  file of those items
- **When:** `graft-ready.py` runs with `--reviewed-companion FILE`
- **Then:** it passes only when the template equals the seed's with exactly those items at the end of that block;
  without the flag the seed's own bytes are required, and a file that is not list items is refused
- **Check:** covered — tests/test-graft-tools.sh::case_graft_ready_reads_a_reviewed_companion (RC-a)

### Contract: GRAFT_RECONCILES_RECORD_SHAPES
- **Given:** project records of mixed ages, including specs and decisions
  with dated status in prose, even under a current seed stamp
- **When:** the steward rehearses a graft and checks the applied workflow
- **Then:** both checks hold handoff for required conversions or unresolved
  meanings. The survey preserves valid records and separates optional work.
  It flags ambiguous contract keys. An unreadable lint verdict blocks the
  rehearsal even when the same reader failed before placement.
- **And:** only the reviewed digest, ratification and a new external backup
  directory permit a bounded change to status, a matching index cell,
  missing forward plan floors or the known Claude recovery matcher. Back up the entire write set
  before replacing a file. Refuse stale inputs, links and unresolved records.
  Recheck the output hashes. Preserve the decision body, coverage, trust
  choices, evidence and plan IDs. An interrupted writer can leave a prefix
  applied. Survey again before resuming.
- **And:** report duplicate spawn IDs by occurrence and legacy references.
  Preserve the history, project hooks and other settings. Record no inferred
  worker closure, usage or approval. Keep local commands out of matcher diffs.
- **And:** the spec index is read as the plant wrote it. A linked or emphasised
  ID, a `Spec` header, a placeholder or planned row, a history table and a
  status that agrees apart from case or annotation pass untouched. Two rows for
  one ID in one table, a malformed ID, a live status with no spec file and an
  annotated or unknown status that disagrees with the spec block. A blocked
  spec file is reported on the file alone.
- **And:** a heading outside §9 that names an existing §9 increment and carries
  no `Phase:` or `Depends on:` field is a note and does not block the plan.
- **Check:** test — tests/test-graft-tools.sh::case_graft_record_shapes (GR-shapes)

### Contract: GRAFT_RUN_EXCLUDES_ONLY_WHAT_IS_NAMED
- **Given:** a plant whose scratch directory holds a link back into the plant
- **When:** graft-run runs with `--exclude <rel>`
- **Then:** that path is left out of the stage copy and its link scan and the report lists it
- **And:** exit 2 refuses a path that is, holds or sits in `docs/graph`, the stamp, a kernel file or
  a harness directory (`.claude/worktrees` excepted), compared as the filesystem resolves it and
  every link under them, and one not spelled as the directory entries are
- **Check:** covered — tests/test-graft-tools.sh::case_run_exclude_refuses_what_the_graft_reads (GR-y)
- **Check:** covered — tests/test-graft-tools.sh::case_run_excludes_named_scratch (GR-x)

### Contract: ADOPTED_INSTRUCTIONS_ACCEPTS_ANY_EARLIER_SEED_KERNEL
- **Given:** this run's kernel backups, one equal to an earlier committed seed kernel that is not the base
- **When:** graft-run judges `graft.gate.adopted-instructions`
- **Then:** it counts that backup as a verified seed copy and names the revision, as the installer files no row for it;
  a backup that matches none still blocks
- **Check:** covered — tests/test-graft-tools.sh::case_run_accepts_any_earlier_seed_kernel (GL-k)

### Contract: GRAFT_RUN_ENDS_WITH_THE_GATE_TABLE
- **Given:** that run, and the Phase 7 table of the seed's `protocols/graft.md`
  (at least ten rows)
- **When:** its stdout is read
- **Then:** the last lines are one per table row, in the table's order, each
  opening `<gate id>:`; a judgment row says `not run` and does not open with
  `PASS`; every other row opens with `PASS`, `BLOCK` or `N-A`
- **Check:** covered — tests/test-graft-tools.sh::case_run_prints_gate_table (GR-f)

### Contract: GRAFT_RUN_EXITS_1_ON_A_BLOCK
- **Given:** that run, whose plant deleted a seed node the install re-creates,
  so a gate row says `BLOCK`
- **When:** the run ends
- **Then:** it exits 1
- **Check:** covered — tests/test-graft-tools.sh::case_run_exits_1_when_a_gate_blocks (GR-g)

### Contract: GRAFT_RUN_PASSES_THE_INFERRED_BASE_TO_THE_AUDIT
- **Given:** that run, over a plant stamped with a version the seed has no tag
  for, so graft-ledger infers the base
- **When:** its stdout is read
- **Then:** it prints `base: <commit> (inferred`, one `audit: --date=` line
  carrying `--base=` with that commit, and a `graft.gate.customization` row
  naming the same `--base=`
- **Check:** covered — tests/test-graft-tools.sh::case_run_passes_inferred_base_to_audit (GR-h)

### Contract: GRAFT_RUN_INFERS_ADAPTERS_FOR_A_STAMP_WITHOUT_TOOLS
- **Given:** a copy of that plant whose stamp has no `tools` key and which
  carries `.claude/agents/`
- **When:** the run starts without `--tools`
- **Then:** it exits 1 naming `claude-code` and the `--tools` line that
  confirms it, sends nobody to work by hand, and leaves the stage absent or
  empty
- **And:** the run again with `--tools=claude-code` prints
  `install: install.sh claude-code`
- **Check:** covered — tests/test-graft-tools.sh::case_run_infers_adapters_for_old_stamp (GR-i)

### Contract: GRAFT_RUN_ROUTES_ROW_REPORTS_THE_HOOK_CHECK
- **Given:** that run, over a plant whose stamp records `claude-code`
- **When:** the gate table is read
- **Then:** its `graft.gate.routes` row says
  `claude-code --check exit 0, <n> hook(s) ran, 0 failed`, with n at least 1
- **Check:** covered — tests/test-graft-tools.sh::case_run_routes_runs_hook_check (GR-j)

### Role adaptations (10.0.0)

A role adaptation is plant knowledge (SPEC-0001
ROLE_ADAPTATION_BINDING_IS_VALIDATED;
[ADR-0039](../decisions/adr-0039-role-adaptation-is-a-plant-owned-method-node.md)):
graft keeps it as the plant wrote it and names what the running seed cannot
compose. The cases build a synthetic plant with the seed's own `install.sh`
and add the adaptation node to it.

### Contract: GRAFT_PRESERVES_ROLE_ADAPTATIONS
- **Given:** a plant carrying a valid role adaptation of an agent the seed
  still ships, and in further arms an adaptation whose target agent the
  running seed no longer ships, two adaptations of one role, and another
  node whose `requires`, `composes` or `always_loads` names an adaptation
- **When:** `tools/graft-run.py <plant> <seed> --stage <dir>` runs, and
  `graft-audit.py --harness` reads the stage copy
- **Then:** in every arm the adaptation node in the stage copy is
  byte-identical to the plant's (body, id, `format`, `adapts` and the
  references to it), and the plant is byte-identical before and after
- **And:** in the valid arm the recomposed projections carry its section
  once and no ADAPTATION line is printed
- **And:** each other arm prints one `ADAPTATION <node>: <class>: <finding>`
  line from `graft-audit.py --harness` with its class (`orphaned target`,
  which includes an `adapts` naming an `origin: seed` agent the seed no
  longer ships; `collision`; `broken reference`; and, for the other
  findings, `unsupported format` or `malformed`), naming the owner's repair
  (retarget `adapts:`, merge, or re-home the text and remove both `format`
  and `adapts`, then recompose), and the `graft.gate.routes` row is BLOCK
  and carries that finding
- **And:** graft leaves every adaptation for the owner to repair: no tool
  retargets, merges or deletes one
- **And:** a plant's direct edits to seed machinery beside the adaptations are
  kept as before, and once the owner retargets the orphaned adaptation and
  recomposes, the next rehearsal composes it once and the row clears
- **Check:** test — tests/test-graft-tools.sh::case_graft_preserves_role_adaptations (RA-G1)

### Contract: GRAFT_AUDIT_FINDS_SOURCE_LOSS_AT_ITS_OWNER
- **Given:** a clean `docs/graph/agents/02-implementer.md` and its sibling
  backup of the run's date that carries one plant line the seed lacks
  (`--tokens` names its signal), and a derived host file (a Claude Code agent
  file, the orchestrator output style, an OpenCode agent file) whose backup
  carries the generated adaptation section of its role
- **When:** `graft-audit.py <plant> <seed> --date=<date> --tokens=<signal>`
  runs with no adaptation, with the same line in a valid adaptation of another
  role, and with an unrelated sentence there
- **Then:** the exit is 1 each time and the audit names that backup as an
  FF-overwritten plant customization to reintegrate; an adaptation never
  stands in for the source's lost text
- **And:** in a derived file only the exact section the seed's composer renders
  for that file's own role and node is set aside, when it occurs once and ends
  the file: an unchanged derived backup audits clean (exit 0), and a copy of
  the instruction before the section, another role's section, an edited
  section, a lookalike heading or text after the section is found
- **And:** the exemption is composed by the seed's `agent_compose.py` over the
  plant's graph as data, and a role with two adaptations or a repeated
  `adapts` excludes nothing
- **Check:** test — tests/test-graft-tools.sh::case_audit_source_loss_is_found_at_its_owner (RA-G3)

### Contract: GRAFT_NAMES_EACH_ADAPTATION_DEFECT_AND_CLEARS_ON_REPAIR
- **Given:** a stamped disposable plant carrying one valid adaptation, a
  direct edit to a charter and one to a method node, rehearsed once for each
  defect: an orphaned target, a collision, an incoming `always_loads` edge, an
  unsupported format and a malformed binding
- **When:** `graft-run.py <plant> <seed> --stage <fresh dir>` runs for each
- **Then:** the plant is byte-identical before and after, the exit is 1, and
  the `graft.gate.routes` row is BLOCK naming the class and the node
- **And:** when the installer stopped on the defect, the row says that
  placement and recomposition did not run, and no row carries a verdict for a
  check the stopped installer prevented; the finding itself is read from the
  stage copy's graph, so it never depends on the installer or on `--check`
  having run
- **And:** after the owner repairs the plant and recomposes it, a second
  rehearsal into a fresh stage clears the row, keeps the plant's edits
  byte-identical and carries the rule once in each host's agent file and in no
  other role's
- **Check:** test — tests/test-graft-tools.sh::case_run_names_each_adaptation_defect_and_clears_on_repair (RA-G4)

### Contract: ROLE_ADAPTATION_DOWNGRADE_IS_COORDINATED
- **Given:** a plant carrying a role adaptation, and a graph engine older
  than the role-adaptation contract standing in for an earlier seed's
- **When:** the older engine routes a task that names the adaptation's id
  over that graph, and then the plant takes graft's retire-first recovery
  (`graft` migration (e)): the node, its index row and its references are
  removed and the hosts recomposed before the older engine runs again
- **Then:** before the recovery the older engine loads the adaptation as an
  ordinary method, which is why a downgrade is coordinated and never left to
  the older tooling to read
- **And:** after the recovery no route, `--show` view or recomposed
  projection carries the adaptation's text, and the current composer and
  `graph-lint.py` report no role adaptation finding
- **And:** stripping both fields and leaving the text routes the unchanged
  obligation under the older and the current engine alike, so it is no
  re-homing (the negative control); the node's reusable fact and its obsolete
  obligation carry separate markers, and the re-homing moves only the fact to
  its owner and removes the obligation with both fields, after which the older
  engine's plan for the original trigger loads the owner, `--show` finds the
  fact there, and no route, host file or Prime child brief carries the
  obligation
- **And:** the other recovery, restoring the machinery, the graph and the
  projections together from the earlier revision, leaves no host and no older
  tool reading the role text
- **Check:** test — tests/test-graft-tools.sh::case_role_adaptation_downgrade_is_coordinated (RA-G2)

## 5. Non-functional requirements

- **Compatibility:** stdlib Python at the seed's floor (SPEC-0005 §5); bash
  3.2 for the cases.
- **Security:** a trust path in the data-integrity sense: these contracts keep
  a plant's authored content from being lost or written over unseen, so a
  break hurts the plant's owner silently. They are
  AUDIT_GATES_A_BURIED_CUSTOMIZATION, AUDIT_GATES_A_PLANT_KNOWLEDGE_OVERWRITE,
  AUDIT_REFUSES_A_ROOT_WITH_NO_GRAPH, AUDIT_REFUSES_A_DATE_THAT_AUDITS_NOTHING,
  AUDIT_REFUSES_A_FLAG_TAKEN_AS_A_VALUE, RECORD_GATES_A_LOST_DELTA,
  RECORD_WITH_NO_READABLE_FILE_FAILS_CLOSED,
  UNFILLED_REMEDIES_NEED_UNFILLED_AND_EXCLUDE_EACH_OTHER,
  GRAFT_RUN_REFUSES_A_STAGE_INSIDE_THE_PLANT and
  GRAFT_RUN_LEAVES_THE_PLANT_BYTE_IDENTICAL and GRAFT_RECONCILES_RECORD_SHAPES.
- **Side effects:** `graft-ledger.py` writes nothing, bytecode included.
  `graft-audit.py` writes only under `--unfilled --rename` or `--prune`.
  `graft-run.py` writes only in the stage. An approved `graft-shapes.py`
  apply writes the reviewed records and a private backup outside the plant.

## 6. Data shapes

### Command lines

- `graft-audit.py <plant> <seed> [--date YYYYMMDD[-HHMMSS]] [--tokens a,b]
  [--base <rev>] [--engine <plant-file>:<seed-file>]...`, each value option in
  `--opt=value` or `--opt value` form; `--unfilled [--rename | --prune]`;
  `--record <file>`; `--harness` (SPEC-0001). `--date` is a prefix of the
  backup stamp and defaults to the newest day this plant's backups carry.
- `graft-ledger.py <plant> <seed> [--base] [--base-dir <dir>]`
- `graft-run.py <plant> <seed> --stage <dir> [--tools <a,b,...>]
  [--exclude <rel>]...`
- `graft-ready.py <plant> <seed> [--adopt-engines-from <rev>]
  [--reviewed-companion <file>]`

- `graft-shapes.py <plant> [--json] [--apply SHA256 --steward-ratified --backup-dir NEW]`
  reports `cypress.graft-shapes/1` with target version, seed form hashes,
  per-record action, reason and hashes, proposed diffs and an approval
  digest only for a complete actionable proposal.

### Exit codes, as the code returns them

- graft-shapes returns 0 when compatible, 1 for a migration or decision and
  2 for a refused or incomplete operation.

- graft-audit: 0 clean; 1 a gate hit (CUSTOMIZED, a knowledge overwrite, an
  `UNMAPPED` backup, a STALE or EXTENDED kernel, an `--engine` check that did
  not run, a refused root or date, an unresolvable `--base`, an unfilled
  scaffold in report mode, a `LOST`, `MISSING` or `NO-PATH` record finding);
  2 a malformed command line (an unknown or valueless option, a flag taken as
  a value, a third positional, `--rename` or `--prune` without `--unfilled`,
  both together). A command line missing the two roots exits 1 (§11).
- graft-ledger: 0 printed; 1 no `docs/graph/`, not a seed checkout, a
  `--base-dir` that is not a directory, no Git work tree without `--base-dir`,
  or no base found; 2 a malformed command line.
- graft-run: 0 every mechanical row PASS or N-A; 1 a BLOCK, a step that could
  not run, or a stamp with no `tools` awaiting confirmation; 2 a malformed
  command line or a refused stage.

### Lines the cases read

- audit: `  backups audited: <n> -> {<class>: <count>, ...}`; `knowledge
  overwrite`; `FF-overwritten plant customization` with `[signal: <tokens>]`;
  `kernel: current`, `!! KERNEL STALE: <file>`, `!! KERNEL EXTENDED: <file>
  ... <n> plant-authored line(s)`; `node schema: current`, `!! node schema
  STALE: ... <terms>`; `graph engine: current: <file>`, `!! graph engine
  STALE: <file>: <n> seed engine line(s)`
- unfilled: `  UNFILLED docs/graph/<rel>`, `  DISCLOSED docs/graph/<rel>`,
  `  unfilled scaffolds: <n> reported|renamed|removed (of <m> ...)`
- record: `KEPT`, `LOST`, `MISSING`, `UNMAPPED`, `NO-PATH`, each with its path,
  and `PROSE` with its bullet
- ledger: `base: <tag> (from the tag of the stamped version <v>)`,
  `base: <commit> (inferred by content lineage; ...)`, `matched: <n> of <m>
  ...`, `base: <dir> (the directory --base-dir names, ...)`, then rows
  `  <CLASS>  <plant path>  <- <seed path>`
- run: `tokens: --tokens=<list>`, `audit: --date=<prefix>[ --base=<rev>]
  exited <rc>`, `install: install.sh <adapters> ... exited <rc>`, and the
  table, `<gate id>: <PASS|BLOCK|N-A|not run> — <evidence>`

## 7. Failure modes

### Failure: VACUOUS_AUDIT
- **Trigger:** a wrong plant root, a `--date` that matches none of the
  backups present, or a graft record entry the audit reads no file from
- **Response:** exit 1 naming what was not audited
  (AUDIT_REFUSES_A_ROOT_WITH_NO_GRAPH, AUDIT_REFUSES_A_DATE_THAT_AUDITS_NOTHING,
  RECORD_WITH_NO_READABLE_FILE_FAILS_CLOSED)
- **Side effects:** none
- **Recovery:** name the right root or date, or write the record's files in a
  shape the audit reads, or `- none`

### Failure: GATE_CRIES_WOLF
- **Trigger:** a backup that carries nothing the plant authored: a phrase the
  seed ships, the seed at the base, an engine line the reconcile kept, a
  nested copy's backups
- **Response:** not CUSTOMIZED and not counted
  (AUDIT_IGNORES_A_GENERIC_PHRASE_THE_SEED_SHIPS,
  AUDIT_READS_A_BASE_IDENTICAL_BACKUP_AS_DELTA,
  AUDIT_READS_AN_ENGINE_LINE_THE_ENGINE_KEPT_AS_NOT_LOST,
  AUDIT_SKIPS_A_NESTED_PLANT_COPY)
- **Side effects:** none
- **Recovery:** not needed; a token line the seed lacks still fires

### Failure: BASE_PREDATES_HISTORY
- **Trigger:** a stamp whose version no reachable seed commit carries
- **Response:** the inferred base is called a lower bound and `--base-dir` is
  offered (LEDGER_NAMES_A_BASE_OLDER_THAN_HISTORY_A_LOWER_BOUND)
- **Side effects:** none
- **Recovery:** pass `--base-dir` with a copy of the stamped seed

### Failure: STAMP_WITHOUT_TOOLS
- **Trigger:** a plant stamp older than the `tools` key
- **Response:** the run names the adapters it inferred and the `--tools` line
  that confirms them, and stops before writing, exit 1
  (GRAFT_RUN_INFERS_ADAPTERS_FOR_A_STAMP_WITHOUT_TOOLS)
- **Side effects:** none
- **Recovery:** re-run with that `--tools` line

## 8. Examples

```
$ graft-audit.py <plant> <seed> --date=20260101 --tokens=<token>
  backups audited: 5 -> {'IDENTICAL': 3, 'DELTA': 1, 'CUSTOMIZED': 1, ...}
  ...
  !! 1 FF-overwritten plant customization(s) — RE-INTEGRATE or ratify:
       docs/graph/agents/b.md.bak-20260101-000000  [signal: <token>]
(exit 1)

$ graft-ledger.py <plant> <seed> --base
base: v1.1.0 (from the tag of the stamped version 1.1.0)
(exit 0)
```

## 9. Acceptance criteria

- [x] AC-1: a fast-forward that buried a plant customization or overwrote plant knowledge fails the audit, and a clean one passes; maps to AUDIT_GATES_A_BURIED_CUSTOMIZATION, AUDIT_PASSES_A_CLEAN_FAST_FORWARD, AUDIT_GATES_A_PLANT_KNOWLEDGE_OVERWRITE, AUDIT_MAPS_A_DELIVERED_TOOL_TO_ITS_SEED_SOURCE
- [x] AC-2: an audit of nothing, or one run on a misread command line, never reads as clean; maps to AUDIT_REFUSES_A_ROOT_WITH_NO_GRAPH, AUDIT_REFUSES_A_DATE_THAT_AUDITS_NOTHING, AUDIT_DATE_IS_A_STAMP_PREFIX, AUDIT_READS_SPACE_FORM_OPTIONS_AND_REFUSES_A_STRAY_ARGUMENT, AUDIT_REFUSES_A_FLAG_TAKEN_AS_A_VALUE
- [x] AC-3: the customization gate fires on what the plant authored and on nothing else; maps to AUDIT_IGNORES_A_GENERIC_PHRASE_THE_SEED_SHIPS, AUDIT_REPORTS_A_TOKEN_OR_A_PHRASE_THE_SEED_LACKS, AUDIT_MATCHES_A_TOKEN_AT_WORD_EDGES, AUDIT_READS_A_BASE_IDENTICAL_BACKUP_AS_DELTA, AUDIT_READS_AN_ENGINE_LINE_THE_ENGINE_KEPT_AS_NOT_LOST, AUDIT_SKIPS_A_NESTED_PLANT_COPY, AUDIT_SKIPS_A_VENDORED_SEED_CHECKOUT, AUDIT_READS_A_GENERATED_VIEW_ON_ITS_ADDED_LINES, AUDIT_READS_A_SEED_TEMPLATE_BACKUP_AS_MACHINERY
- [x] AC-4: the kernel, engine and schema currency report what is stale and gate only the kernel; maps to AUDIT_GATES_A_STALE_OR_EXTENDED_KERNEL, STANDING_KERNEL_DEVIATION_CLEARS_AN_EXTENDED_KERNEL, ENGINE_CURRENCY_SKIPS_CONFIG_ASSIGNMENTS, AUDIT_WITHOUT_ENGINE_PAIRS_PRINTS_NO_ENGINE_VERDICT, SCHEMA_CURRENCY_IS_REPORTED_NOT_GATED, SCHEMA_CURRENCY_COMPARES_CONTRACT_TERMS
- [x] AC-5: an unfilled scaffold is reported, and renamed or removed only on request; maps to UNFILLED_REPORTS_EACH_TEMPLATE_IDENTICAL_LEAF, UNFILLED_MATCHES_EARLIER_TEMPLATE_REVISIONS, UNFILLED_RENAME_KEEPS_THE_BODY, UNFILLED_PRUNE_REMOVES_ONLY_THE_SCAFFOLD, UNFILLED_MODEL_MAP_IS_DISCLOSED, EXECUTED_VERIFICATION_RUNBOOK_IS_FILLED, UNFILLED_MIRRORS_THE_SEED_TEMPLATE_TREE, UNFILLED_REMEDIES_NEED_UNFILLED_AND_EXCLUDE_EACH_OTHER
- [x] AC-6: a delta the graft record claims and the plant lost fails the graft; maps to RECORD_GATES_A_LOST_DELTA, RECORD_READS_THE_LATEST_DATED_GRAFT_HEADING, RECORD_READS_EVERY_PATH_OF_A_BOLD_LABEL_BULLET, RECORD_WITH_NO_READABLE_FILE_FAILS_CLOSED, RECORD_BEFORE_NAMES_A_TRUNCATED_RECORD, RECORD_READS_A_PROSE_BULLET_AS_PROSE
- [x] AC-7: the ledger classes each machinery file and says where its base came from; maps to LEDGER_CLASSIFIES_EACH_MACHINERY_FILE, LEDGER_BASE_IS_THE_STAMPED_TAG, LEDGER_INFERS_THE_BASE_BY_CONTENT_LINEAGE, LEDGER_NAMES_A_BASE_OLDER_THAN_HISTORY_A_LOWER_BOUND, LEDGER_ROWS_A_NEW_ADAPTER_FILE_SEED_NEW, LEDGER_CLASSES_A_LACKED_FILE_ABSENT
- [x] AC-8: a rehearsal runs on a stage, leaves the plant as it was, and ends in the gate table that sets its exit code; maps to GRAFT_RUN_REFUSES_A_STAGE_INSIDE_THE_PLANT, GRAFT_RUN_LEAVES_THE_PLANT_BYTE_IDENTICAL, GRAFT_RUN_INSTALLS_INTO_A_STAGE_COPY_AND_KEEPS_THE_LOG, GRAFT_RUN_RECONCILES_THE_THREE_ENGINES, GRAFT_RUN_DERIVES_TOKENS_FROM_THE_PLANT, GRAFT_RUN_ENDS_WITH_THE_GATE_TABLE, GRAFT_RUN_EXITS_1_ON_A_BLOCK, GRAFT_RUN_PASSES_THE_INFERRED_BASE_TO_THE_AUDIT, GRAFT_RUN_INFERS_ADAPTERS_FOR_A_STAMP_WITHOUT_TOOLS, GRAFT_RUN_ROUTES_ROW_REPORTS_THE_HOOK_CHECK, GRAFT_RUN_EXCLUDES_ONLY_WHAT_IS_NAMED, ADOPTED_INSTRUCTIONS_ACCEPTS_ANY_EARLIER_SEED_KERNEL, GRAFT_READY_READS_A_REVIEWED_COMPANION
- [ ] AC-9: a graft keeps every role adaptation as the plant wrote it, names the ones the running seed cannot compose with the owner's repair, finds a lost source line at its owner whatever an adaptation says, and a move back to an earlier seed is coordinated; maps to GRAFT_PRESERVES_ROLE_ADAPTATIONS, GRAFT_AUDIT_FINDS_SOURCE_LOSS_AT_ITS_OWNER, GRAFT_NAMES_EACH_ADAPTATION_DEFECT_AND_CLEARS_ON_REPAIR, ROLE_ADAPTATION_DOWNGRADE_IS_COORDINATED

- [x] AC-10: the applied plant must pass GRAFT_ADOPTS_THE_INSTALLED_WORKFLOW before handoff.

- [x] AC-11: GRAFT_RECONCILES_RECORD_SHAPES holds for the applied workflow and the reviewed record migration.

## 10. Test design

Every contract of the 2026-11-30 back-writing is `covered` by an existing case
of `tests/test-graft-tools.sh`, named on its Check line and read for what it
asserts. The four role adaptation contracts of 2026-12-13 are kind `test`: each
is held by a new case of `tests/test-graft-tools.sh` whose label carries the
contract's name, and each passed in the round's full gate runs of
2026-12-13. The graft-run cases GR-b to GR-h and GR-j share
one run over one installed plant (`gr_run_once`); GR-i copies that plant; the
GL cases share one tagged seed repository; GT05 to GT15 and GT24 to GT29 build
on the state earlier cases leave in the same temporary directory. Each contract
added 2026-12-21 is held by the new case its Check line names, seen failing
before the change.

| Risk (what breaks, for whom) | Test (file::name, lowest level) | Covers | Origin | Status |
|---|---|---|---|---|
| a stamped plant loses decisions or uses an incompatible record | tests/test-graft-tools.sh::case_graft_record_shapes | GRAFT_RECONCILES_RECORD_SHAPES | design | green |
| an ordinary index table or a plan note blocks the record survey, or a real disagreement passes it | tests/test-graft-tools.sh::case_graft_ordinary_index_tables | GRAFT_RECONCILES_RECORD_SHAPES | design | green |
| the version advances while the installed workflow stays behind or replacement loses plant test settings | tests/test-graft-tools.sh::case_graft_adopts_workflow | GRAFT_ADOPTS_THE_INSTALLED_WORKFLOW | design | green |
| a graft rewrites, retargets or drops a plant's role adaptation, or passes one the running seed cannot compose | tests/test-graft-tools.sh::case_graft_preserves_role_adaptations | GRAFT_PRESERVES_ROLE_ADAPTATIONS | design | green |
| a lost line in a graph source's backup is hidden by an adaptation that carries the same words, or a derived file's changes hide behind its generated section | tests/test-graft-tools.sh::case_audit_source_loss_is_found_at_its_owner | GRAFT_AUDIT_FINDS_SOURCE_LOSS_AT_ITS_OWNER | design | green |
| a rehearsal over a plant with an uncomposable adaptation passes, or reports checks a stopped installer never ran | tests/test-graft-tools.sh::case_run_names_each_adaptation_defect_and_clears_on_repair | GRAFT_NAMES_EACH_ADAPTATION_DEFECT_AND_CLEARS_ON_REPAIR | design | green |
| an older engine reads a left-behind adaptation as an ordinary method after a move back to an earlier seed, or stripping both fields is taken for a re-homing | tests/test-graft-tools.sh::case_role_adaptation_downgrade_is_coordinated | ROLE_ADAPTATION_DOWNGRADE_IS_COORDINATED | design | green |

## 11. Open questions

| Question | Why it matters | Current assumption | Owner | Resolves by |
|---|---|---|---|---|
| Which spec owns the merge rules of `graft-graph-engine.py` that GT01, GT03 and GT04 assert: a set the seed extended (KINDS) is unioned, a plant superset reports KEEP-PLANT and is left byte-unchanged, a kept value carries the comment above it, and a second pass says `already current` and rewrites nothing (GT02)? | SPEC-0001 scopes the reconciliation, but ENGINE_RECONCILE_PICKS_CONFIG_BY_ENGINE states only which config each engine keeps; no contract states these rules, and the GT labels cannot bind a SPEC-0001 §10 row | uncovered, owed a decision: a SPEC-0001 amendment with `covered` Check lines naming the three cases; left out here so the reconciliation keeps one home | architect | the owner's decision, in the round that amends SPEC-0001 |
| The docstring of `graft-audit.py` says exit 2 on a malformed command line, but a command line missing the two roots prints the usage and exits 1 | a caller reading the exit code takes a usage error for a gate hit | the code's 1 stands; no case asserts either | architect | a later round, by the owner's decision on which to change |
| The docstring of `graft-audit.py` sets the kernel-currency paragraph under MODE 2 (`--unfilled`), but the kernel check runs only in the backup audit; `--unfilled` never compares the kernel | a steward reading the docstring expects `--unfilled` to gate a stale kernel | the code stands; GT22 runs the check in the backup audit | architect | a later round |
| The docstring's backup-audit exit line names CUSTOMIZED and a docs overwrite only, while the code also exits 1 on an UNMAPPED backup, a STALE or EXTENDED kernel, an engine check that did not run, a refused date and an unresolvable `--base` (§6) | the summary under-states what gates | §6 states the code's exits | architect | a later round |
| `protocols/graft.md` classes `graft.gate.schema` and `graft.gate.engine` detective, not gating, while `graft-run.py` turns a STALE schema or engine line into a BLOCK row, and a BLOCK sets exit 1 | a rehearsal exits 1 on a finding the protocol says reads only | uncovered, owed a decision: no case reads either row's verdict | architect | the owner's decision |
| GT28 asserts exit 0 only on its extension arm; that a STALE schema leaves the audit's exit code unchanged is the code's and is not asserted | SCHEMA_CURRENCY_IS_REPORTED_NOT_GATED states only what the case asserts | the code returns no gate for the schema | tester | a later round |
| Consequential guards of `graft-run.py` that no case asserts: a stage that holds the plant, sits inside the seed, or is a non-empty directory exits 2; the plant equal to the seed exits 2; a symlink in the plant resolving into the plant stops the run before any write, exit 1; an unknown `--tools` name exits 2 | each keeps a write from landing in the plant or the seed | uncovered, owed a decision; left out of §4 | architect | the owner's decision |
| Behaviors left out of §4 because no case asserts them: `--base` naming a revision Git cannot resolve (exit 1); a record with no graft entry, and the `MISSING` and `UNMAPPED` record verdicts; the ledger's tie note, and its refusal of a seed that is not a checkout or not a Git work tree; the verdicts of graft-run's other mechanical rows, whose shape GR-f alone holds | they are code, not contract, until a case holds them | left out | tester | a later round |
| GT23 calls the private `_engine_currency` of `graft-audit.py` directly rather than the command line | a rename of the function turns the case red with the behavior unchanged | the case stands as written | tester | a later round |
| The comment above the GA cases in `tests/test-graft-tools.sh` (near line 862) says the GA cases other than GA-C3 are contained and no spec owns them | this spec now owns GA-C1, GA-C2, GA-C4 and GA-C5 | the comment is stale; the session that lands this spec fixes it | architect | the session landing this spec |

## 12. Changelog

- 2026-12-17 — Added the record survey, bounded status migration and
  rehearsal and applied compatibility checks (GR-shapes).

- 2026-12-13 — Added applied workflow readiness and bounded engine adoption
  (GR-ready). A current stamp alone cannot close a graft.

- 2026-11-30 — created back-written from the existing tests by the owner's
  decision of 2026-11-30 to pay the spec debt found by the evidence-first
  conversion of the seed's suite; no behavior changed. Forty-eight contracts,
  each `covered` by the case its Check line names. By their own comments,
  several cases reproduce a shipped defect, and their contracts state the
  corrected behavior: GT14 (a flag once consumed as another option's value),
  GA-C1, GA-C2 and GA-C4 (graft-audit false alarms reported in round 7.32.0),
  and GL-e, GR-i and GA-K1 (graft-tool defects reported in round 8.0.0 and
  reproduced first).
- 2026-12-13 — GRAFT_PRESERVES_ROLE_ADAPTATIONS and
  ROLE_ADAPTATION_DOWNGRADE_IS_COORDINATED added under §4 "Role adaptations
  (10.0.0)", with AC-9, for round 10.0.0's plant-owned role adaptation
  ([ADR-0039](../decisions/adr-0039-role-adaptation-is-a-plant-owned-method-node.md)).
  `graft-audit.py --harness` names each adaptation the running seed cannot
  compose, and `graft-run.py`'s routes row blocks on it; graft changes no
  adaptation. The two contracts are kind `test`, and §10 says their cases are
  new; neither is recorded passing yet. The status stays `back-written` for
  the earlier contracts.
- 2026-12-13 — The §10 risk rows of GRAFT_PRESERVES_ROLE_ADAPTATIONS and
  ROLE_ADAPTATION_DOWNGRADE_IS_COORDINATED turn `green`: RA-G1 and RA-G2
  passed in the round's full gate run of 2026-12-13.
- 2026-12-13 — The role-adaptation repair round. GRAFT_AUDIT_FINDS_SOURCE_LOSS_AT_ITS_OWNER
  (RA-G3) and GRAFT_NAMES_EACH_ADAPTATION_DEFECT_AND_CLEARS_ON_REPAIR (RA-G4)
  added: `graft-audit.py` no longer subtracts every adaptation line from every
  backup, so a lost graph-source line stays CUSTOMIZED whatever an adaptation
  says, and sets aside only the exact generated section of a derived file's own
  role; `graft-run.py` reads ADAPTATION findings from the stage copy and its
  routes row says what a stopped installer did not run. ROLE_ADAPTATION_DOWNGRADE_IS_COORDINATED
  now separates a reusable fact from an obsolete obligation, keeps stripping
  both fields as a negative control, and checks both engines, `--show`, the
  host files and the Prime child brief for each recovery.
- 2026-12-21. A harvest correction. UNFILLED_MATCHES_EARLIER_TEMPLATE_REVISIONS
  and RECORD_BEFORE_NAMES_A_TRUNCATED_RECORD added, each with its existing case
  (GT30, GA-K6).
- 2026-12-21. Graft-tool corrections from a harvest, each with its new case:
  generated views are read on added lines (GA-T1), a seed template backup is
  machinery (GA-O1), a prose bullet is prose (GA-K7), the ledger class ABSENT
  (GL-g), any earlier seed kernel is a seed copy (GL-k), `graft-run --exclude`
  (GR-x) and `graft-ready --reviewed-companion` (RC-a). The last stays subject
  to the owner's ratification. After review the template exemption, the prose
  reading and `--exclude` were narrowed (GA-O1, GA-K8, GA-K9, GR-y).
- 2026-12-26. GR-plan-index extends the ratified record review to forward
  readiness floors, canonical index status and the Claude recovery matcher.
  Report historical assignments by occurrence without rewriting them.
- 2026-12-26. Check retained hosts, installed routers and protocol restorations after partial placement.
- 2026-12-28. GR-index-tables: ordinary spec index tables and plan notes no longer block the record survey.
