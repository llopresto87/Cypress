---
status: back-written
status_date: 2026-11-30
owner: architect
status_evidence: tests/test_agent_lint.py and tests/test_router_reach.py, both wired into tests/run.sh as steps of their own; every contract below names on its Check line the existing case that asserts it
---

# SPEC-0016: agent-lint rules

## 0. Metadata

- **Identifier:** SPEC-0016-agent-lint-rules
- **Status:** see frontmatter (single home)
- **Owner:** architect
- **Date:** 2026-11-30
- **Last reviewed:** 2026-11-30
- **Related grill section:** none. The design of record is
  `docs/plans/agent-routing-and-delegation.md` §4.1 (the frontmatter schema and
  the rules `--lint` enforces) and §4.2 (scoring and confidence bands)
- **Related ADRs:** adr-0001-mechanical-agent-router,
  adr-0002-bounded-delegation-hybrid (the plan's ADR-B, which the depth
  refusals cite), adr-0003-enforcement-layering-honesty (the plan's ADR-C: the
  tool grant is the hard layer the spawn-grant rule keeps honest)
- **Related specs:** SPEC-0002-routing-contract (what `--route` and `--eval`
  may claim, and the corpus classes; this spec holds the rules and fixture
  behaviors SPEC-0002 states no contract for); SPEC-0005-cycle-economy (the
  `effort:` and `model:` rules of `--lint`, AGENT_DECLARES_EFFORT and
  AGENT_DECLARES_MODEL_CLASS); SPEC-0001-install-placement (where the tool is
  placed in a plant)
- **Related wiki pages:** none (stdlib Python only)
- **Design latitude:** none. Back-written over shipped behavior: every
  contract states what `integrations/claude-code/agent-lint.py` (and, for the
  shared stemmer and term strength, `templates/knowledge-graph/graph-lint.py`)
  does today, as an existing test asserts it
- **Supersedes:** none
- **Superseded by:** none
- **Contract form:** kinds
- **Trust path:** no. The spawn-grant rule keeps a delegation bound, which
  is a cost and containment rule, not security, data integrity or money
- **Sign-offs:** none, and none is owed. The spec is `back-written` over
  behavior that shipped before it, so there was no promotion to sign

## 1. Summary

`agent-lint.py` ships into every plant (`docs/graph/agent-lint.py`, and
`.claude/agent-lint.py` for Claude Code). Its `--lint` refuses a roster whose
frontmatter breaks the delegation rules, its `--route` prints a band and a
ranking that a delegation brief cites, and its `--eval` scores a routing corpus
and reports numbers about the router. SPEC-0002 contracts what those numbers
mean. This spec contracts the rest that the seed's suite already asserts: the
spawn-grant, trigger and depth rules of `--lint`, the band and ranking
`--route` gives on small fixture rosters, the corpus shapes `--eval` accepts,
the two facts about the seed's own corpus and roster that SPEC-0002's floors
depend on, and the stemmer and term strength the agent router shares with the
node router. It was written after the behavior, from the tests, by the owner's
decision of 2026-11-30 to pay the spec debt found by the evidence-first
conversion of the seed's suite.

## 2. Scope

- **In scope:**
  - `--lint` rules 1 to 3 of the design of record: routing triggers, the
    spawn grant against `can_delegate` (including an omitted `tools:` line),
    the depth range and the depth order of `delegates_to`
  - `grants_spawn`, the reading of an inline `tools:` list
  - the `--route` output shape, and the band and top pick on fixture rosters
  - `--eval` on a fixture roster with a consistent and with a mislabelled
    corpus, and on a corpus with no class column
  - that the seed's shipped corpus declares every class at its row floors,
    and that every shipped agent carries the origin the floors are keyed to
  - the stemmer's three-character prefix invariant in both routers, and the
    term strength both routers give a word, a compound and a fragment
- **Out of scope:**
  - what `--eval`'s figures claim, the corpus classes, the held-out rules and
    the budgets: SPEC-0002 owns them
  - the `effort:` and `model:` rules (rules 5 and 6 of `--lint`): SPEC-0005
    owns them
  - the walk-up that finds a roster from the working directory, and its
    boundary in a nested checkout: no spec owns it here
  - rule 4, the distinctiveness warnings, which never fail `--lint`; and the
    branches §11 lists that no test asserts
  - the node router's tiers and corpus: SPEC-0002 owns them

## 3. User-facing behavior

A plant's steward or a growth protocol adds or edits an agent and runs
`agent-lint.py --lint`. The lint refuses an agent that names no routing
trigger, an agent whose tools grant the spawn tool while it declares itself a
leaf (or the reverse), an agent with no `tools:` line, and a delegator whose
depth or allowlist would let delegation run deeper than declared. Each refusal
names the agent.

A session asks `--route` for a specialist. It prints that the router is a
keyword heuristic, the band, and a ranked list. A task that is an agent's own
trigger comes back HIGH with that agent first; a task with no matching word
comes back NONE and points at commissioning; a word every agent shares is not
enough for HIGH; a trigger outweighs a description.

## 4. Functional contracts

Every `--lint` and `--route` contract below runs a copy of `agent-lint.py` in
a temporary project whose `.claude/agents/` holds only the fixture roster the
contract names, unless it says the seed's roster. A fixture agent carries
`description`, inline `tools: [Read, Write, Edit, Glob, Grep, Bash]`,
`model: opus`, `effort: medium`, one routing trigger and `can_delegate: false`
unless the contract says otherwise.

### Contract: SPAWN_GRANT_IS_READ_FROM_THE_INLINE_TOOLS_LIST
- **Given:** an agent `boss` beside a leaf `leaf` (`tools: [Read, Grep]`),
  `boss` carrying an inline `tools:` list and a `can_delegate` value, and,
  when it delegates, `max_spawn_depth: 1` and `delegates_to: [leaf]`
- **When:** `agent-lint.py --lint` runs, once per pair
- **Then:** it exits 0 exactly when `can_delegate` equals whether the list
  grants the spawn tool: `[Read, Write, Bash, Task]` with `can_delegate: true`
  passes; `[Read, Write, Task]` with `false`, `[Read, Write, Edit]` with
  `true`, and `[Read, Agent(leaf)]` with `false` each fail
- **And:** `grants_spawn` reads `[Read, Task]`, `[Agent, Read]`,
  `[Agent(leaf)]` and a bare `Task` as a grant, and `[Read, Grep]` and `[]`
  as none
- **Check:** covered — tests/test_agent_lint.py::test_inline_tools_list_parsed_detects_task_present

### Contract: AN_UNDECLARED_SPAWN_GRANT_IS_REFUSED
- **Given:** an agent whose `tools:` is `[Read, Write, Agent]`, `Agent` being
  the spawn tool's canonical name, with `can_delegate: false`, beside a leaf
- **When:** `--lint` runs
- **Then:** it exits non-zero and its output names the spawn tool (`spawn
  tool`)
- **Check:** covered — tests/test_agent_lint.py::test_agent_grant_without_can_delegate_fails_lint

### Contract: A_DECLARED_DELEGATOR_WITH_THE_SPAWN_GRANT_PASSES
- **Given:** an agent with `tools: [Read, Write, Bash, Agent]`,
  `can_delegate: true`, `max_spawn_depth: 1` and `delegates_to: [leaf]`,
  beside the leaf
- **When:** `--lint` runs
- **Then:** it exits 0
- **Check:** covered — tests/test_agent_lint.py::test_agent_grant_with_can_delegate_passes_lint

### Contract: AN_OMITTED_TOOLS_LINE_IS_REFUSED
- **Given:** a leaf (`can_delegate: false`) with no `tools:` line, which
  inherits every tool, the spawn tool included, beside another leaf
- **When:** `--lint` runs
- **Then:** it exits non-zero
- **Check:** covered — tests/test_agent_lint.py::test_omitted_tools_fails_lint

### Contract: A_DELEGATOR_WITHOUT_A_TOOLS_LINE_IS_REFUSED_AS_AN_OMISSION
- **Given:** a delegator (`can_delegate: true`, `max_spawn_depth: 1`,
  `delegates_to: [leaf]`) named `boss` with no `tools:` line, beside the leaf
- **When:** `--lint` runs
- **Then:** it exits non-zero, and its output names `boss` and says it
  `omits its tools: line`, so the refusal is the omission's and not the
  grant comparison's
- **Check:** covered — tests/test_agent_lint.py::test_delegator_without_tools_line_fails_through_the_omission_branch

### Contract: A_VALID_ROSTER_LINTS_CLEAN
- **Given:** three leaves, `reviewer`, `tester` and `architect`, each with a
  distinct routing trigger and the fixture defaults
- **When:** `--lint` runs
- **Then:** it exits 0
- **Check:** covered — tests/test_agent_lint.py::test_lint_passes_on_valid_roster

### Contract: AN_AGENT_WITHOUT_ROUTING_TRIGGERS_IS_REFUSED
- **Given:** the valid roster above plus an agent `broken` whose
  `routing_triggers` is missing, and, in a second run, present and empty
- **When:** `--lint` runs, once for each
- **Then:** each run exits non-zero and its output names `broken`
- **Check:** covered — tests/test_agent_lint.py::test_lint_fails_on_missing_triggers

### Contract: A_DELEGATE_AT_EQUAL_DEPTH_IS_REFUSED
- **Given:** delegator `boss` (`max_spawn_depth: 1`, `delegates_to: [mid]`)
  and delegator `mid` (`max_spawn_depth: 1`, `delegates_to: [leaf]`), both
  listing `Task` so the spawn-grant rule stays silent, and a leaf
- **When:** `--lint` runs
- **Then:** it exits non-zero, and its output names `ADR-B`, `boss` and `mid`
- **Check:** covered — tests/test_agent_lint.py::test_lint_fails_on_delegates_to_equal_depth

### Contract: A_DELEGATE_AT_GREATER_DEPTH_IS_REFUSED
- **Given:** the same roster with `mid` at `max_spawn_depth: 2`
- **When:** `--lint` runs
- **Then:** it exits non-zero, and its output names `ADR-B`, `boss` and `mid`
- **Check:** covered — tests/test_agent_lint.py::test_lint_fails_on_delegates_to_greater_depth

### Contract: A_SPAWN_DEPTH_OUTSIDE_ONE_TO_THREE_IS_REFUSED
- **Given:** delegator `boss` with `max_spawn_depth: 5` and
  `delegates_to: [leaf]`, and the leaf
- **When:** `--lint` runs
- **Then:** it exits non-zero, and its output names `max_spawn_depth`, the
  range `[1,3]` and `boss`
- **Check:** covered — tests/test_agent_lint.py::test_lint_fails_on_max_spawn_depth_out_of_range

### Contract: A_DELEGATE_MUST_BE_ON_THE_ROSTER
- **Given:** delegator `boss` with `delegates_to: [ghost]`, no agent `ghost`
  on the roster
- **When:** `--lint` runs
- **Then:** it exits non-zero, and its output reads `unknown agent` and names
  `ghost` and `boss`
- **Check:** covered — tests/test_agent_lint.py::test_lint_fails_on_delegates_to_unknown_agent

### Contract: ROUTE_PRINTS_A_BAND_A_RANKING_AND_THE_HEURISTIC_NOTE
- **Given:** the seed's roster and the task "write the failing test that
  encodes the contract"
- **When:** `agent-lint.py --route "<task>"` runs
- **Then:** it exits 0; its output gives `confidence:` one of HIGH, MEDIUM,
  LOW or NONE, ranks at least one agent on an indented line under the
  `ROUTE` header, and says the router is a `keyword heuristic`
- **Check:** covered — tests/test_agent_lint.py::test_route_emits_ranked_list_and_band

### Contract: AN_EXACT_TRIGGER_ROUTES_HIGH
- **Given:** a fixture of four agents, `reviewer` ("audit the diff for
  regressions"), `alpha`, `beta` and `gamma`, each with one distinct trigger
  and a description holding the word `code`
- **When:** `--route` runs on `reviewer`'s trigger, word for word
- **Then:** it exits 0, the band is HIGH and `reviewer` is first
- **Check:** covered — tests/test_agent_lint.py::test_confidence_high_on_unambiguous_task

### Contract: NO_MATCHING_WORD_IS_BAND_NONE
- **Given:** the same four-agent fixture and a task whose words no agent
  carries ("xyzzy plugh frobnicate quux")
- **When:** `--route` runs
- **Then:** it exits 0, the band is NONE, and the hint points at commissioning
  (its output holds `commission`)
- **Check:** covered — tests/test_agent_lint.py::test_confidence_none_on_no_match

### Contract: A_NOVEL_STACK_DOES_NOT_ROUTE_CONFIDENTLY
- **Given:** the same fixture and "set up a cobol batch job on the mainframe"
- **When:** `--route` runs
- **Then:** it exits 0, the band is LOW or NONE, and the output holds
  `commission`
- **Check:** covered — tests/test_agent_lint.py::test_confidence_low_on_novel_stack

### Contract: A_DISTINCTIVE_TRIGGER_PUTS_ITS_AGENT_FIRST
- **Given:** the same fixture and `beta`'s trigger, "quarantine the flaky
  end-to-end fixture"
- **When:** `--route` runs
- **Then:** it exits 0 and `beta` is first
- **Check:** covered — tests/test_agent_lint.py::test_scoring_distinctive_trigger_dominates

### Contract: A_WORD_EVERY_AGENT_DESCRIBES_DOES_NOT_ROUTE_HIGH
- **Given:** the same fixture, whose four descriptions all hold `code`, and
  the task "improve the code"
- **When:** `--route` runs
- **Then:** it exits 0 and the band is not HIGH
- **Check:** covered — tests/test_agent_lint.py::test_scoring_generic_word_does_not_misroute

### Contract: A_TRIGGER_MATCH_OUTRANKS_A_DESCRIPTION_MATCH
- **Given:** `trig`, whose trigger is "reconcile the ledger", and `desc`,
  whose description is "this agent will reconcile things" and whose trigger
  shares no word with the task
- **When:** `--route` runs on "reconcile the accounts"
- **Then:** it exits 0 and `trig` is first
- **Check:** covered — tests/test_agent_lint.py::test_scoring_trigger_beats_description

### Contract: A_CONSISTENT_FIXTURE_CORPUS_PASSES_EVAL
- **Given:** a fixture roster of `reviewer`, `tester`, `implementer` and
  `architect`, two triggers each and no `origin:`, and a two-column
  `_routes.golden.tsv` whose routed rows each name the agent whose trigger
  they restate, plus one row expecting `LOW`
- **When:** `agent-lint.py --eval` runs
- **Then:** it exits 0 and its standard output holds a figure (a digit)
- **Check:** covered — tests/test_agent_lint.py::test_eval_passes_on_good_golden

### Contract: A_CORPUS_OF_WRONG_LABELS_FAILS_EVAL
- **Given:** the same roster and a two-column corpus in which every row names
  an agent other than the one whose trigger it restates
- **When:** `--eval` runs
- **Then:** it exits non-zero
- **Check:** covered — tests/test_agent_lint.py::test_eval_fails_below_threshold

### Contract: A_TWO_COLUMN_CORPUS_STILL_EVALUATES
- **Given:** a copy of the seed's roster and a corpus with no class column:
  "audit this diff against the spec" naming `reviewer`, and "set up a cobol
  batch job on the mainframe" expecting `LOW`
- **When:** `--eval` runs over the copy
- **Then:** it exits 0
- **Note:** what the code does to pass it, which the test does not assert:
  a row with no class is read as `contract`, a `LOW` row with no class as
  `unknown-domain`, and the row floors of the held-out classes apply only to
  a corpus that declares a class (`load_golden`'s `classed`)
- **Check:** covered — tests/test_agent_lint.py::test_a_legacy_two_column_corpus_still_passes

### Contract: THE_SEED_CORPUS_DECLARES_EVERY_CLASS
- **Given:** the seed's corpus, `agents/_routes.golden.tsv`, read by the
  test's own parser (a row's class defaults to `contract`)
- **When:** its rows are counted by class
- **Then:** it holds `paraphrase`, `adversarial` and `unknown-domain` rows,
  at least `PARAPHRASE_MIN_ROWS` paraphrase rows and at least
  `ADVERSARIAL_MIN_ROWS` adversarial rows, both constants read from
  `agent-lint.py`'s text
- **And:** the reason is the one A_TWO_COLUMN_CORPUS_STILL_EVALUATES's note
  gives: without the class column every floor of SPEC-0002 switches off
- **Check:** covered — tests/test_agent_lint.py::test_the_shipped_corpus_may_not_drop_its_class_column

### Contract: THE_SEED_ROSTER_IS_THE_MEASURED_ROSTER
- **Given:** `agent-lint.py` and the seed's roster, every `agents/*.md` whose
  name does not start with `_`
- **When:** their text is read
- **Then:** `MEASURED_ROSTER_ORIGIN` is a module-level string of `agent-lint.py`,
  and the frontmatter of every agent file carries `origin:` with that value
- **And:** this is the precondition of SPEC-0002
  AN_ABSOLUTE_FLOOR_IS_KEYED_TO_ITS_ROSTER's Except: the paraphrase floor
  gates only on a roster made entirely of the measured origin
- **Check:** covered — tests/test_agent_lint.py::test_the_shipped_roster_is_the_measured_one

### Contract: A_STEM_KEEPS_ITS_WORDS_FIRST_THREE_LETTERS
- **Given:** the constructed table of `StemPrefixInvariant` in
  `tests/test_router_reach.py`: plurals in `-s`, `-es`, `-ies`, forms in
  `-ing` and `-ed`, irregulars (`analyses`, `criteria`, `schemata`), and
  short words (`bus`, `api`)
- **When:** each word is reduced by `_stems` in `agent-lint.py` and in
  `graph-lint.py`
- **Then:** every form either router returns starts with the same three
  characters as its word
- **And:** both routers' `_match` skip a token whose first three characters
  match none of the term's stems, which is sound only while this holds
- **Check:** covered — tests/test_router_reach.py::test_the_constructed_table_holds_for_both_routers

### Contract: THE_SHIPPED_VOCABULARY_KEEPS_THE_STEM_PREFIX
- **Given:** every token of the seed roster's names, triggers and
  descriptions, and every `load_when` word of the seed's protocols, skills,
  agents and `core/method/` nodes that is alphabetic, three letters or
  longer, no stopword and not ending in `s`
- **When:** the roster tokens are reduced by `agent-lint.py`'s `_stems` and
  the `load_when` words by `graph-lint.py`'s
- **Then:** every form returned starts with the same three characters as its
  word
- **Check:** covered — tests/test_router_reach.py::test_the_real_vocabulary_holds

### Contract: THE_TWO_ROUTERS_SCORE_A_TERM_ALIKE
- **Given:** the table of `RoutersScoreAlike` in `tests/test_router_reach.py`
- **When:** a term is scored against a text by `agent-lint.py`'s `_match`
  over `_tokens(text)` and by `graph-lint.py`'s `_strength` over
  `_split_terms(text)`
- **Then:** both give 2 to a word written on its own (`security` in "the
  security review process"), 1 to a word sharing only its first six letters
  with the term (`delegation` for `delegate`), and 1 to a piece of a compound
  split on `-`, `/` or `.` (`chain` in `supply-chain`, `supply/chain` and
  `supply.chain`)
- **And:** both prefer a standalone inflection over a weaker exact fragment,
  regardless of which appears first
- **And:** `graph-lint.py` gives 2 to the compound written whole
  (`supply-chain`, `supply/chain`, `supply.chain`), and, with
  `keep_path_segments`, to a node id's own segment (`ef-core` in
  `expertise.ef-core`); the agent router is not asked either
- **Check:** covered — tests/test_router_reach.py::test_routers_score_alike

## 5. Non-functional requirements

- **Compatibility:** stdlib `python3` only; `agent-lint.py` runs on every
  harness, and the stemmer block is byte-identical in both routers
  (`seed-lint.py`'s `check_canonical_router_blocks`).
- **Cost:** every case runs one to four `agent-lint.py` subprocesses in a
  temporary directory, or none (the in-process reads of
  `tests/test_router_reach.py`).

## 6. Data shapes

The agent frontmatter keys `--lint` reads: `name`, `description`, `tools`
(an inline list, or absent), `routing_triggers` (a block list),
`can_delegate`, `max_spawn_depth`, `delegates_to`, `origin`, `effort`,
`model`. The constants these contracts lean on live in `agent-lint.py`, each
in one home: `SPAWN_TOOLS`, `MIN_DEPTH`, `MAX_DEPTH`, `FLOOR`, `HIGH_RATIO`,
`MEASURED_ROSTER_ORIGIN`, `PARAPHRASE_MIN_ROWS`, `ADVERSARIAL_MIN_ROWS`, and
in the canonical stemmer block of both routers `STEM` and `STEM_PREFIX`.

## 7. Failure modes

### Failure: A_LEAF_THAT_CAN_SPAWN
An agent declared a leaf whose tools grant the spawn tool, or that lists no
tools and so inherits it, could spawn while the depth caps read it as depth 0.
`--lint` refuses it: SPAWN_GRANT_IS_READ_FROM_THE_INLINE_TOOLS_LIST,
AN_UNDECLARED_SPAWN_GRANT_IS_REFUSED, AN_OMITTED_TOOLS_LINE_IS_REFUSED.

### Failure: A_DELEGATION_CHAIN_DEEPER_THAN_DECLARED
A delegator that names a delegate of equal or greater depth, a delegate not
on the roster, or a depth outside the range lets delegation run deeper than
any agent declares. `--lint` refuses each: A_DELEGATE_AT_EQUAL_DEPTH_IS_REFUSED,
A_DELEGATE_AT_GREATER_DEPTH_IS_REFUSED, A_DELEGATE_MUST_BE_ON_THE_ROSTER,
A_SPAWN_DEPTH_OUTSIDE_ONE_TO_THREE_IS_REFUSED.

### Failure: A_STEM_PREFILTER_SKIPS_A_REAL_MATCH
A stem rule whose output loses its word's first three characters makes
`_match` skip a token that would have matched, silently, in both routers.
A_STEM_KEEPS_ITS_WORDS_FIRST_THREE_LETTERS and
THE_SHIPPED_VOCABULARY_KEEPS_THE_STEM_PREFIX hold it.

## 8. Examples

```
$ python3 agent-lint.py --lint      # boss: [Read, Write, Agent], can_delegate: false
agent-lint: 1 error(s) across 2 agent(s)

  ✗ boss: can_delegate=false but the spawn tool (`Agent`, alias `Task`) is in tools — ...
```

## 9. Acceptance criteria

- [x] AC-1: `--lint` refuses an agent whose spawn grant and `can_delegate`
      disagree, or that omits its tools, and passes a declared delegator — maps to
      SPAWN_GRANT_IS_READ_FROM_THE_INLINE_TOOLS_LIST,
      AN_UNDECLARED_SPAWN_GRANT_IS_REFUSED,
      A_DECLARED_DELEGATOR_WITH_THE_SPAWN_GRANT_PASSES,
      AN_OMITTED_TOOLS_LINE_IS_REFUSED,
      A_DELEGATOR_WITHOUT_A_TOOLS_LINE_IS_REFUSED_AS_AN_OMISSION
- [x] AC-2: `--lint` refuses an untriggered agent and a delegation chain
      deeper than declared, and passes a valid roster — maps to
      A_VALID_ROSTER_LINTS_CLEAN, AN_AGENT_WITHOUT_ROUTING_TRIGGERS_IS_REFUSED,
      A_DELEGATE_AT_EQUAL_DEPTH_IS_REFUSED,
      A_DELEGATE_AT_GREATER_DEPTH_IS_REFUSED,
      A_SPAWN_DEPTH_OUTSIDE_ONE_TO_THREE_IS_REFUSED,
      A_DELEGATE_MUST_BE_ON_THE_ROSTER
- [x] AC-3: `--route` prints its band, ranking and heuristic note, and its
      band and top pick follow the fixture's triggers — maps to
      ROUTE_PRINTS_A_BAND_A_RANKING_AND_THE_HEURISTIC_NOTE,
      AN_EXACT_TRIGGER_ROUTES_HIGH, NO_MATCHING_WORD_IS_BAND_NONE,
      A_NOVEL_STACK_DOES_NOT_ROUTE_CONFIDENTLY,
      A_DISTINCTIVE_TRIGGER_PUTS_ITS_AGENT_FIRST,
      A_WORD_EVERY_AGENT_DESCRIBES_DOES_NOT_ROUTE_HIGH,
      A_TRIGGER_MATCH_OUTRANKS_A_DESCRIPTION_MATCH
- [x] AC-4: `--eval` passes a consistent corpus and a two-column one, fails a
      mislabelled one, and the seed's corpus and roster are the ones the
      floors were set over — maps to
      A_CONSISTENT_FIXTURE_CORPUS_PASSES_EVAL, A_CORPUS_OF_WRONG_LABELS_FAILS_EVAL,
      A_TWO_COLUMN_CORPUS_STILL_EVALUATES, THE_SEED_CORPUS_DECLARES_EVERY_CLASS,
      THE_SEED_ROSTER_IS_THE_MEASURED_ROSTER
- [x] AC-5: both routers reduce and score a word the same way — maps to
      A_STEM_KEEPS_ITS_WORDS_FIRST_THREE_LETTERS,
      THE_SHIPPED_VOCABULARY_KEEPS_THE_STEM_PREFIX,
      THE_TWO_ROUTERS_SCORE_A_TERM_ALIKE

## 10. Test mapping

None: every contract is `covered` by an existing test, which its Check line
names and `spec-lint.py` finds in the suite's code. No new test was written
for this spec.

## 11. Open questions

| Question | Why it matters | Current assumption | Owner | Resolves by |
|---|---|---|---|---|
| Uncovered, owed a decision: rule 3's other two refusals | `--lint` also refuses a delegator with an empty `delegates_to` and a leaf that carries `max_spawn_depth` or `delegates_to`. No test asserts either, and both keep the delegation bound the depth contracts hold | the code refuses both today; the spec leaves them out rather than contract what no test holds | architect | the owner decides whether each owes a case |
| Uncovered, owed a decision: the corpus's own refusals | `load_golden` refuses a repeated task, a near-duplicate pair within one class above `NEAR_DUPLICATE_CEILING`, an unknown class, and `cmd_eval` a corpus with no contract row. No test asserts any of them, and they keep SPEC-0002's class denominators honest | the code refuses each today | data-ml | the owner decides, with SPEC-0002, whether each owes a case |
| Left out, no test: notes that change no exit code | rule 4's distinctiveness warnings, the `NOTE` under a HIGH or MEDIUM route scoring below `LOW_ABSOLUTE`, the registration `NOTE`, and `grants_spawn` reading an absent `tools:` value as a grant (the lint path reaches the omission refusal first) | advisory output, not contracted | architect | none owed unless a reader cites one |
| The MEDIUM band, and LOW exactly, are asserted by no case | A_NOVEL_STACK_DOES_NOT_ROUTE_CONFIDENTLY's case is named for LOW, but its task matches no fixture word and comes back NONE; A_WORD_EVERY_AGENT_DESCRIBES_DOES_NOT_ROUTE_HIGH's task comes back LOW (every agent scores 2, under `FLOOR`) and the case asserts only "not HIGH" | the bands follow `confidence()`; a change to `FLOOR` or `HIGH_RATIO` could move a band unseen | architect | the owner decides whether a band case is owed |
| A_WORD_EVERY_AGENT_DESCRIBES_DOES_NOT_ROUTE_HIGH holds by `FLOOR` alone | each agent's score of 2 is under `FLOOR` whatever the document-frequency weight, so the case does not isolate that weighting; SPEC-0002 §11 says the same of it | the contract states only what the case asserts | data-ml | none |
| A_CORPUS_OF_WRONG_LABELS_FAILS_EVAL does not isolate the threshold its case is named for | every row of its corpus routes HIGH to another agent, so `--eval` fails on the confident-wrong budget and on `EVAL_THRESHOLD` at once; with the threshold check removed the case still passes. No case fails `--eval` on the threshold alone | the contract states the outcome, a non-zero exit, and claims no reason | data-ml | the owner decides whether the threshold owes an isolating case (with SPEC-0002 CONTRACT_ROW_ABSTENTION_IS_A_DEFECT, the same gap seen from the abstention side) |
| A stale reference in a case | the case for ROUTE_PRINTS_A_BAND_A_RANKING_AND_THE_HEURISTIC_NOTE carries a comment naming `BannerTests.test_banner_honesty_note`, a case that no longer exists | harmless to the assertion | tester | the comment is removed or repointed |
| The design of record disagrees with the code | `docs/plans/agent-routing-and-delegation.md` §4.2 gives `FLOOR ≈ 6`, and §4.1 rule 2 reads `can_delegate == (Task ∈ tools)`; the code's `FLOOR` is higher (its comment records why), it reads `Agent` as the canonical spawn tool with `Task` its alias, bare or parenthesized, and it refuses an omitted `tools:` line | the plan is a historical design; this spec and the code are current | architect | the plan is marked superseded on those points, or left as history |

## 12. Changelog

- 2026-11-30 — created back-written from the existing tests by the owner's
  decision of 2026-11-30 to pay the spec debt found by the evidence-first
  conversion of the seed's suite; no behavior changed.
- 2026-12-26. Exercise mixed evidence and sentence punctuation in both routers.
