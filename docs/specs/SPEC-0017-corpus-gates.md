---
status: back-written
status_date: 2026-11-30
owner: architect
status_evidence: tests/test-tool-corpus.sh and tests/test-legal-lint.sh, both wired into tests/run.sh, and tests/legal-lint.py, wired into tests/run.sh as a real-tree gate step; every contract below names the existing case that asserts it, and no case was written for this spec
---

# SPEC-0017: the corpus gates

## 0. Metadata

- **Identifier:** SPEC-0017-corpus-gates
- **Status:** see frontmatter (single home)
- **Owner:** architect
- **Date:** 2026-11-30
- **Last reviewed:** 2026-11-30
- **Related grill section:** none (back-written over shipped behavior)
- **Related ADRs:** adr-0003-enforcement-layering-honesty (both gates are
  detective: they read what the seed ships and fail the seed's own gate);
  adr-0034-a-test-is-owed-only-where-it-can-catch-something;
  adr-0035-evidence-authorizes-a-change
- **Related specs:** SPEC-0001-install-placement (it places `tool-corpus/` and
  `legal-corpus/` pages into a plant, CORPUS_IS_WHOLE_OR_ABSENT, and places
  `tests/legal-lint.py` beside the legal corpus as `docs/graph/legal-lint.py`;
  this spec does not restate placement)
- **Related wiki pages:** `tool-corpus/README.md` ("A portability claim is a
  gate, not an adjective"); `legal-corpus/_schema.md` (the citability contract
  the legal lint enforces)
- **Supersedes:** none
- **Superseded by:** none
- **Contract form:** kinds
- **Trust path:** no
- **Sign-offs:** product [ ] · architect [ ] · tester [ ] · security [ ]

## 1. Summary

The seed ships two corpora a plant trusts without re-checking them: the tool
corpus, whose pages may declare `Stability: portable` and invite an adopting
project to run their embedded implementation as-is, and the legal corpus,
whose entries a corpus-bound analyst cites and whose rule is "no corpus entry,
no claim". Two gates hold what those pages promise. `tests/test-tool-corpus.sh`
parses every implementation a portable page embeds, exercises the behavior
four pages exist for, and re-runs every portable page's offline self-test,
then re-runs it on a mutated copy that must fail. `tests/legal-lint.py` reads
every legal-corpus page and refuses an entry that is not citable under
`legal-corpus/_schema.md`; `tests/test-legal-lint.sh` plants one violation of
each class it guards in a copy of the corpus and watches the lint fail on it
by name. This spec is back-written: it states what the gates do today and what
the existing cases already assert.

## 2. Scope

- **In scope:**
  - the tool-corpus portability gate, `tests/test-tool-corpus.sh`, all six of
    its numbered sections: the parse of portable implementations and its
    floor, the behavior of `working-tree-snapshot`,
    `layered-config-merge-verifier`, `structured-secret-field-detector` and
    `parallel-suite-runner`, and the self-test table with its mutation, its
    fake `docker` and its coverage rule
  - the legal-corpus citability lint, `tests/legal-lint.py`, as the real-tree
    gate step that lints the shipped `legal-corpus/`, and
    `tests/test-legal-lint.sh`, its planted-violation proof
- **Out of scope:**
  - **the corpus pages themselves.** The seed records a deliberate exemption:
    the corpora are deliberately unspecced, because a `library-corpus/`,
    `legal-corpus/` or `tool-corpus/` page is transcribed knowledge, not
    behavior, and its contract is its `_schema.md` plus the linters and
    page-shape checks. This spec does not touch that exemption. It specifies
    the GATES that check the corpora, which are code the seed runs, not the
    pages they read. No contract here states what a statute says or what a
    tool page's prose claims; each states what a gate does with a page.
  - where a corpus lands in a plant and when it is offered (SPEC-0001,
    CORPUS_IS_WHOLE_OR_ABSENT and the install placement contracts)
  - `tests/run-parallel.py` and `tests/test_run_parallel.py`, the seed's own
    parallel runner, which is a different file from the
    `parallel-suite-runner` page's implementation
  - `library-corpus/` and its page-shape checks in `tests/seed-lint.py`

## 3. User-facing behavior

A seed maintainer edits a corpus page and runs the gate. A portable page whose
embedded code no longer parses, or whose self-test no longer passes, or whose
self-test still passes once the property it checks is removed, turns the gate
red with the page and the reason named. A legal entry that lacks a required
field, grades a paraphrase as `verbatim`, uses a status outside the schema, or
reads an amendable instrument without saying which edition, turns the legal
lint red with the file, the entry id and the class named. A plant receives the
corpus pages these gates have read.

## 4. Functional contracts

The tool-corpus contracts run on the seed's own `tool-corpus/` tree; each
behavior section extracts the largest ```` ```python ```` block of its page and
runs it against a fixture in a temporary directory. The legal contracts, from
LEGAL_ENTRY_MISSING_A_REQUIRED_FIELD_FAILS on, run `legal-lint.py` in a mini
tree holding a copy of the real `legal-corpus/` and the linter, with one
synthetic page planted per case; a case expects exit 1 and a named message,
or exit 0.

### Contract: PORTABLE_PAGE_IMPLEMENTATIONS_PARSE
- **Given:** every page under `tool-corpus/` that carries
  `**Stability:** **portable`
- **When:** the gate's first section reads it
- **Then:** every ```` ```python ```` block that defines or imports something
  (a line starting `def `, `class `, `import `, `from ` or `@`) parses under
  `ast.parse`, and every ```` ```bash ```` or ```` ```sh ```` block that is
  meant to run (a shebang, a `set -` line or a function definition) passes
  `bash -n`; otherwise the gate exits non-zero naming the page and the parse
  error
- **And:** a block with none of those markers (an interface sketch, an
  invocation example) is documentation and is not parsed
- **Check:** covered — `tests/test-tool-corpus.sh::ast.parse` (section 1, "embedded implementation(s) on portable pages compile")

### Contract: PORTABLE_PARSE_HAS_A_FLOOR
- **Given:** the selector of PORTABLE_PAGE_IMPLEMENTATIONS_PARSE
- **When:** fewer than 8 implementations were parsed across the portable pages
- **Then:** the gate exits non-zero with "the selector matched almost nothing,
  which is a vacuous pass, not a clean one", so a renamed `Stability` marker
  cannot turn the section into a pass over nothing
- **Check:** covered — `tests/test-tool-corpus.sh::checked` (section 1, the `checked < 8` floor)

### Contract: WORKING_TREE_SNAPSHOT_LISTS_UNTRACKED_AND_DROPS_IGNORED
- **Given:** a git repository with two tracked files (one in a subdirectory),
  a `.gitignore` of `*.log`, an untracked file and an ignored file
- **When:** the page's `list_repo_files` and `copy_repo_tree` run on it
- **Then:** the listing holds both tracked files and the untracked file and not
  the ignored one; with `include_untracked=False` it drops the untracked file;
  and the copy holds the untracked file and the nested tracked file at their
  paths and not the ignored one
- **Check:** covered — `tests/test-tool-corpus.sh::list_repo_files` (section 2, "working-tree-snapshot: untracked in, ignored out, layout preserved")

### Contract: CONFIG_MERGE_VERIFIER_FAILS_A_WEAKENED_GUARD
- **Given:** a base layer setting `${API_TOKEN:?set API_TOKEN}` and an
  overriding layer setting the same key to `${API_TOKEN}`
- **When:** the page's verifier runs with both layers
- **Then:** it exits 1 and its output names `API_TOKEN`
- **Check:** covered — `tests/test-tool-corpus.sh::API_TOKEN` (section 3, "a weakened guard did not fail the verifier")

### Contract: CONFIG_MERGE_VERIFIER_REFUSES_A_ZERO_VARIABLE_RUN
- **Given:** two layers that reference no variable at all
- **When:** the page's verifier runs with both layers
- **Then:** it exits 1 and says it is "refusing to report a pass"
  (case-insensitive), instead of reporting a clean run over nothing
- **Check:** covered — `tests/test-tool-corpus.sh::novars.yml` (section 3, "zero variables analysed was reported as a PASS")

### Contract: SECRET_FIELD_DETECTOR_MATCHES_EXACT_NAMES
- **Given:** a document whose `realm.users` holds `secretData` and `salt`
  under one user and `notSecretDataAtAll` under another
- **When:** the page's `find_forbidden(doc, "realm.users", {"secretData", "salt"})` runs
- **Then:** the hits name `secretData` and `salt`, and no hit names
  `notSecretDataAtAll`: a key is matched by its exact name, not as a substring
- **Check:** covered — `tests/test-tool-corpus.sh::notSecretDataAtAll` (section 4, "substring match flagged a legitimate field")

### Contract: SECRET_FIELD_DETECTOR_RAISES_ON_A_MISSING_SUBTREE
- **Given:** the same document
- **When:** `find_forbidden` is asked to search `realm.absent`
- **Then:** it raises, so a subtree that was never searched is never reported
  clean
- **Check:** covered — `tests/test-tool-corpus.sh::realm.absent` (section 4, "a missing subtree reported clean instead of raising")

### Contract: PARALLEL_RUNNER_REPORTS_THE_SERIAL_FAILURES
- **Given:** a synthetic stdlib-unittest suite with one known failure and one
  error, whose two failing ids a serial `unittest discover` run reports
- **When:** the page's runner runs it with `-j 2` and no baseline
- **Then:** the ids it writes to `failing-ids.txt` equal the serial run's ids,
  and it exits 1, since with no baseline every failure is new
- **Check:** covered — `tests/test-tool-corpus.sh::serial_ids` (section 5, "failing ids ... differ from a serial discover run")

### Contract: PARALLEL_RUNNER_JUDGES_FAILURES_BY_ID
- **Given:** a baseline file of failing ids
- **When:** the runner runs with `--baseline`
- **Then:** with every failing id in the baseline it exits 0 and prints
  `new failing ids: 0`; with one id missing from the baseline it exits 1 and
  lists that id under `new failing ids: 1`; and a suite with the same number
  of failures but one renamed id exits 1
- **Check:** covered — `tests/test-tool-corpus.sh::test_error_renamed` (section 5, "an equal failure COUNT with a new id passed: ids were not compared")

### Contract: PARALLEL_RUNNER_FAILS_A_HUNG_SHARD_AFTER_ONE_RE_RUN
- **Given:** a shard whose test sleeps past `--timeout 3`, with every other
  failing id baselined and a distinct interpreter path passed to `--python`.
  The parent counts each successful launch of the hung shard through that
  path, even if the child times out before executing its first instruction.
- **When:** the runner runs it
- **Then:** the hung shard is launched exactly twice, the run exits 1 and names
  `test_hang: timed out`, and no failing id written to `failing-ids.txt`
  names `test_hang`
- **Check:** covered — `tests/test-tool-corpus.sh::test_hang` (section 5, "a persistently hung shard ran ... time(s); expected exactly 2")

### Contract: PARALLEL_RUNNER_FAILS_CLOSED_ON_AN_UNREADABLE_SHARD
- **Given:** every failing id baselined, and in turn a shard that exits 3
  before its run line, a shard that runs completely and then exits 3, and a
  shard whose log loses one of its two failing ids
- **When:** the runner runs each
- **Then:** each run exits 1 and names the shard (`test_crash:`,
  `test_late_exit: exit 3`, `test_lostid:`)
- **Check:** covered — `tests/test-tool-corpus.sh::test_lostid` (section 5, the crashed, abnormal-exit and lost-id shards)

### Contract: PARALLEL_RUNNER_REFUSES_A_RUN_WHERE_NO_TEST_RAN
- **Given:** a suite whose only test module defines no test
- **When:** the runner runs it
- **Then:** it exits 1 and says `no tests ran`
- **Check:** covered — `tests/test-tool-corpus.sh::test_empty` (section 5, "a suite where zero tests ran exited ..., not 1")

### Contract: PARALLEL_RUNNER_REFUSES_AN_UNREADABLE_BASELINE
- **Given:** a `--baseline` path that does not exist, and in turn a baseline
  whose line is not a `FAIL:` or `ERROR:` id
- **When:** the runner runs with it
- **Then:** it exits 2, the usage error, never treating the file as an empty
  baseline
- **Check:** covered — `tests/test-tool-corpus.sh::no-such-baseline.txt` (section 5, the missing and the malformed baseline)

### Contract: PORTABLE_SELF_TEST_PASSES_AND_FAILS_ON_ITS_MUTANT
- **Given:** each row of the section 6 table: a portable page, the blocks to
  extract from it by a marker that must match exactly one block, the command
  its "How to run the tests" line names, its pass line, and one mutation that
  removes the property the page's self-test says it asserts
- **When:** the gate extracts the blocks into a fresh directory and runs the
  command, then runs it again on a copy with the mutation applied
- **Then:** the first run exits 0 and prints the pass line, and the mutated
  run exits non-zero without the pass line; a page that no longer claims
  portable stability, a marker matching other than one block, or a mutation
  target occurring other than once is a red row naming the page
- **And:** every row runs before the step fails, so one red row does not hide
  the state of the others
- **Check:** covered — `tests/test-tool-corpus.sh::ROWS` (section 6, "extracted self-test passes; fails with ... mutated out")

### Contract: OFFLINE_SELF_TEST_NEVER_REACHES_DOCKER
- **Given:** a fake `docker` first on `PATH` that records its call and exits 97
- **When:** a section 6 self-test runs
- **Then:** a run that called it is a red row, "the offline self-test called
  docker"
- **Check:** covered — `tests/test-tool-corpus.sh::docker-called` (section 6, the fake `docker` marker)

### Contract: PORTABLE_PAGE_NAMING_A_SELF_TEST_HAS_A_ROW
- **Given:** a portable page whose text names `--self-test` or `selftest.sh`
- **When:** section 6 starts
- **Then:** the step fails, naming the page, unless the table has a row for it
- **Check:** covered — `tests/test-tool-corpus.sh::covered` (section 6, the coverage loop over the `covered` set of the table's pages)

### Contract: SHIPPED_LEGAL_CORPUS_IS_CITABLE
- **Given:** the seed's real `legal-corpus/`
- **When:** `legal-lint.py` lints it (in the gate as its own step, and in the
  mini tree as the baseline case)
- **Then:** it exits 0: every entry on every content page is citable under the
  rules of the contracts below, and every row of its `EDITION_DEBT` ledger
  names an entry that still exists and still states no edition
- **Check:** covered — `tests/test-legal-lint.sh::baseline` (case 0, "passes baseline")

### Contract: LEGAL_ENTRY_MISSING_A_REQUIRED_FIELD_FAILS
- **Given:** an entry with no `legal_status`, inline or in its page header
- **When:** the lint runs
- **Then:** it exits 1 with "has no `legal_status`"
- **And:** an inheritable field (`instrument`, `official_url`, `consulted`,
  `language_version`, `verified`, `legal_status`) is satisfied by the page
  header as well as the entry; the case asserts only the absent field, and
  the header half is held by the baseline over the real corpus, whose pages
  state shared fields once in a header
- **Check:** covered — `tests/test-legal-lint.sh::missing-required-field`

### Contract: LEGAL_NEVER_INHERITABLE_FIELD_MUST_BE_INLINE
- **Given:** a page whose header states `provision` and an entry that does not
- **When:** the lint runs
- **Then:** it exits 1 with "is never inherited": `provision`, `text_form` and
  `text` are read from the entry alone
- **Check:** covered — `tests/test-legal-lint.sh::never-inheritable-inline`

### Contract: LEGAL_VERBATIM_GRADE_NEEDS_QUOTED_WORDING
- **Given:** an entry whose `text_form` is `` `verbatim` `` and whose text
  carries no quotation mark and no blockquote outside its `notes`
- **When:** the lint runs
- **Then:** it exits 1 with "`<id>` is graded `verbatim` (in whole or per
  id)": a paraphrase graded as the source's own words is refused
- **Check:** covered — `tests/test-legal-lint.sh::verbatim-without-quotation`

### Contract: LEGAL_COMPOUND_VERBATIM_GRADE_IS_HELD_THE_SAME
- **Given:** an entry whose `text_form` puts text before the grade,
  `**per id, not uniform** — `verbatim` for <id>`, and whose text carries no
  quotation
- **When:** the lint runs
- **Then:** it exits 1 with the same "is graded `verbatim` (in whole or per
  id)" finding; a prefix before `verbatim` does not disable the check
- **Check:** covered — `tests/test-legal-lint.sh::compound-grade-honesty`

### Contract: LEGAL_STATUS_OUTSIDE_THE_VOCABULARY_FAILS
- **Given:** an entry whose `legal_status` is `` `probably fine` ``
- **When:** the lint runs
- **Then:** it exits 1 with "legal_status is not a schema value"
- **Check:** covered — `tests/test-legal-lint.sh::invalid-vocabulary`

### Contract: LEGAL_PAGES_ARE_SELECTED_BY_CONTENT
- **Given:** a page named `eu/index.md` holding one entry with no `verified`
- **When:** the lint runs
- **Then:** it exits 1 naming `eu/index.md`: any file holding a `` ### `id` ``
  entry is a content page, whatever its name; only `_schema.md` itself is
  skipped
- **Check:** covered — `tests/test-legal-lint.sh::index-named-page-is-scanned`

### Contract: LEGAL_TEXT_FORM_DOES_NOT_SATISFY_TEXT
- **Given:** an entry with `text_form` and no `text`
- **When:** the lint runs
- **Then:** it exits 1 with "has no `text`": the grade is not the words
- **Check:** covered — `tests/test-legal-lint.sh::text_form-does-not-satisfy-text`

### Contract: LEGAL_ENTRY_WITHOUT_AN_EDITION_FAILS
- **Given:** an entry outside `case-law/`, not in `EDITION_DEBT`, whose
  `language_version` is `English`
- **When:** the lint runs
- **Then:** it exits 1 with "does not state the EDITION"
- **Check:** covered — `tests/test-legal-lint.sh::amendment-trap`

### Contract: LEGAL_STATED_EDITION_PASSES
- **Given:** the same entry with `language_version` "English, consolidated
  version as at 2024-11-20"
- **When:** the lint runs
- **Then:** it exits 0
- **Check:** covered — `tests/test-legal-lint.sh::amendment-trap-stated-edition`

### Contract: LEGAL_CASE_LAW_IS_EXEMPT_FROM_THE_EDITION_RULE
- **Given:** an entry under `case-law/` whose `language_version` is `English`
- **When:** the lint runs
- **Then:** it exits 0: a decision is not amended, so the edition rule does
  not apply under `case-law/`
- **Check:** covered — `tests/test-legal-lint.sh::amendment-trap-case-law-exempt`

### Contract: LEGAL_LANGUAGE_PROSE_IS_NOT_AN_EDITION_CLAIM
- **Given:** an entry whose `language_version` is "Italian, original-language
  text", and in turn "the Italian version published by the OJ"
- **When:** the lint runs
- **Then:** each exits 1 with "does not state the EDITION": a marker must be
  an edition claim, and the words "original" and "version" in language prose
  are not one
- **Check:** covered — `tests/test-legal-lint.sh::edition-marker` (both phrasings)

### Contract: LEGAL_ENTRY_INHERITS_ITS_OWN_GROUPS_EDITION
- **Given:** a page with two provenance groups, the first stating a
  consolidated edition and the second stating `English` only, and one entry
  under each
- **When:** the lint runs
- **Then:** it exits 1 with "`<second entry>` does not state the EDITION": an
  entry inherits the edition of the nearest group above it, not the page's
  first
- **Check:** covered — `tests/test-legal-lint.sh::edition-group-scope`

## 5. Non-functional requirements

- **Compatibility:** stdlib Python 3 and bash; the tool-corpus gate needs
  `git` for section 2 and no network, container engine or third-party package.
- **Cost:** the tool-corpus gate runs each section 6 row twice with a 300 s
  cap per run; the legal cases copy the corpus once and run the lint once per
  case.

## 6. Data shapes

The section 6 table row: `(page, [(file, marker)], command, pass-line regex,
(file, exact text, replacement), property)`. A legal entry: a
`` ### `<id>` `` heading followed by `- **<field>:** <value>` bullets; a
page header is the text before the first entry heading.

## 7. Failure modes

### Failure: PORTABLE_SELECTOR_MATCHES_NOTHING
- **Trigger:** the `Stability` marker is renamed or the pages lose their
  implementations, so the parse section reads almost nothing
- **Response:** the gate exits non-zero naming the count
  (PORTABLE_PARSE_HAS_A_FLOOR)
- **Side effects:** none
- **Recovery:** restore the marker, or lower the floor by an owner decision

### Failure: SELF_TEST_CHECKS_NOTHING
- **Trigger:** a page's self-test still passes with the property it names
  removed
- **Response:** a red row naming the page and the mutated property
  (PORTABLE_SELF_TEST_PASSES_AND_FAILS_ON_ITS_MUTANT)
- **Side effects:** none; the page is never edited, only an extracted copy
- **Recovery:** strengthen the page's self-test, or re-aim the mutation when
  the code moved

## 8. Examples

```text
# legal lint, a planted entry with no language edition
legal lint: FAIL (1 finding(s))
  - legal-corpus/eu/zz.md: `eu.zz-edition` does not state the EDITION of the text it read ...
```

## 9. Acceptance criteria

- [x] AC-1: an implementation a portable page embeds parses, and the parse
  section cannot pass over nothing; maps to PORTABLE_PAGE_IMPLEMENTATIONS_PARSE,
  PORTABLE_PARSE_HAS_A_FLOOR
- [x] AC-2: the four pages whose behavior is the reason they exist
  demonstrate it; maps to WORKING_TREE_SNAPSHOT_LISTS_UNTRACKED_AND_DROPS_IGNORED,
  CONFIG_MERGE_VERIFIER_FAILS_A_WEAKENED_GUARD,
  CONFIG_MERGE_VERIFIER_REFUSES_A_ZERO_VARIABLE_RUN,
  SECRET_FIELD_DETECTOR_MATCHES_EXACT_NAMES,
  SECRET_FIELD_DETECTOR_RAISES_ON_A_MISSING_SUBTREE,
  PARALLEL_RUNNER_REPORTS_THE_SERIAL_FAILURES,
  PARALLEL_RUNNER_JUDGES_FAILURES_BY_ID,
  PARALLEL_RUNNER_FAILS_A_HUNG_SHARD_AFTER_ONE_RE_RUN,
  PARALLEL_RUNNER_FAILS_CLOSED_ON_AN_UNREADABLE_SHARD,
  PARALLEL_RUNNER_REFUSES_A_RUN_WHERE_NO_TEST_RAN,
  PARALLEL_RUNNER_REFUSES_AN_UNREADABLE_BASELINE
- [x] AC-3: a portable page's recorded self-test PASS is re-run, checked
  against a mutant, kept offline, and never left without a row; maps to
  PORTABLE_SELF_TEST_PASSES_AND_FAILS_ON_ITS_MUTANT,
  OFFLINE_SELF_TEST_NEVER_REACHES_DOCKER,
  PORTABLE_PAGE_NAMING_A_SELF_TEST_HAS_A_ROW
- [x] AC-4: the shipped legal corpus is citable, and each class of
  non-citable entry is refused by name; maps to SHIPPED_LEGAL_CORPUS_IS_CITABLE,
  LEGAL_ENTRY_MISSING_A_REQUIRED_FIELD_FAILS,
  LEGAL_NEVER_INHERITABLE_FIELD_MUST_BE_INLINE,
  LEGAL_VERBATIM_GRADE_NEEDS_QUOTED_WORDING,
  LEGAL_COMPOUND_VERBATIM_GRADE_IS_HELD_THE_SAME,
  LEGAL_STATUS_OUTSIDE_THE_VOCABULARY_FAILS,
  LEGAL_PAGES_ARE_SELECTED_BY_CONTENT,
  LEGAL_TEXT_FORM_DOES_NOT_SATISFY_TEXT
- [x] AC-5: an entry on an amendable instrument states its edition, and
  language prose does not count as one; maps to LEGAL_ENTRY_WITHOUT_AN_EDITION_FAILS,
  LEGAL_STATED_EDITION_PASSES, LEGAL_CASE_LAW_IS_EXEMPT_FROM_THE_EDITION_RULE,
  LEGAL_LANGUAGE_PROSE_IS_NOT_AN_EDITION_CLAIM,
  LEGAL_ENTRY_INHERITS_ITS_OWN_GROUPS_EDITION

## 10. Test design

none: every contract is `covered` by an existing test, named on its Check
line. No test was written for this spec.

Setup sharing: the legal cases share one mini tree (one copy of the corpus and
the linter), each case planting and removing its own page; the tool-corpus
sections share one temporary directory.

## 11. Open questions

| Question | Why it matters | Current assumption | Owner | Resolves by |
|---|---|---|---|---|
| The `EDITION_DEBT` ledger's two shrink rules (a listed entry that now states its edition must be struck; a listed id that is in no page must be struck) have no planted case | they are what keeps the ledger from growing quietly; today only the real-tree run would show a breach, and only if the corpus happened to hold one | uncovered, owed a decision: a planted case for each, or recorded as held by the real-tree run alone | architect | the owner's decision |
| `legal-lint.py` refuses a missing corpus (exit 1, "no corpus at ..."), accepts `--corpus DIR`, and picks the plant layout `docs/graph/legal/corpus` when it sits at `docs/graph/`; no case runs any of the three | the plant layout is the copy a plant runs, and a linter that cannot find its corpus is exactly the false pass its docstring warns of | left out of §4 as untested; the placed copy is SPEC-0001's to place, and its behavior in a plant is unasserted | architect | the owner's decision |
| `check()` opens with `if not CORPUS.is_dir(): return`, which `main()` makes unreachable by failing first | dead code that reads as a skip path | harmless; the reachable behavior is `main()`'s refusal | architect | a later edit of the linter |
| Five portable pages (`disposable-test-identity-provisioner`, `env-secret-rotation`, `self-signed-tls-cert`, `failure-signature-triage`, `http-smoke-suite`) are only parsed, never run | the README says the gate "exercises the behaviour of the pages that ship a runnable one"; these name no self-test, so the coverage rule does not reach them | consistent with the README read as "a runnable self-test"; parse-only is what they get | architect | an owner decision to require a self-test of every portable page |

## 12. Changelog

- 2026-11-30 — created back-written from the existing tests by the owner's
  decision of 2026-11-30 to pay the spec debt found by the evidence-first
  conversion of the seed's suite; no behavior changed. The scope keeps the
  recorded exemption of the corpus pages intact: this spec holds the gates,
  not the pages. Two cases reproduce defects that shipped, and their
  contracts state the corrected behavior: LEGAL_PAGES_ARE_SELECTED_BY_CONTENT
  (an earlier name-based rule silently excluded `case-law/index.md`, per the
  linter's docstring) and LEGAL_COMPOUND_VERBATIM_GRADE_IS_HELD_THE_SAME (per
  the case's comment, a prefix before `verbatim` once disabled the check);
  section 1's two-language parse likewise follows a defect its comment records,
  five portable pages whose shell implementations nothing parsed.
- 2026-12-27. The timeout check counts launches in the parent. A child marker could miss a launch on a busy machine.
