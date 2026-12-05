---
name: evidence-first-conversion
description: Convert a plant grown under the test-first doctrine (seed before 8.7.0) to evidence-first once its graft has brought the new machinery. Sweep the old rule out of the plant's own pages, re-kind its contracts by the evidence that already proves them, re-plan open increments that no longer owe a test, and prune the tests that catch nothing more, each removal named with its survivor and confirmed by the owner. Invoke after a graft from a pre-8.7.0 base, or when an old plant's suite is inflated with tests the evidence decision would not have written.
id: skill.evidence-first-conversion
tier: 2
kind: skill
title: evidence-first-conversion, bring a pre-8.7.0 plant's own records and suite to the evidence-first doctrine
owns:
  - evidence-first-conversion.procedure
  - evidence-first-conversion.prune
requires:
load_when:
  - "convert the plant to evidence-first after the graft"
  - "the plant was grown before 8.7.0, its tests were written test-first"
  - "prune the tests the evidence decision would not have written"
  - "too many tests from the old test-first rule, shrink the suite"
  - "re-kind the old specs' contracts, which ones need a test"
prevents: A plant whose machinery says evidence-first while its own specs, plans and suite still follow the old rule. Its sessions keep owing tests the new decision would not write, its suite stays inflated, and a later prune done by similarity deletes some contract's last evidence.
est_tokens: 2675
---

# Suggested skill: evidence-first-conversion

> Optional procedure: the one-time conversion of a plant's own content after the
> doctrine moved from mandatory test-first to evidence-first (seed 8.7.0). The
> graft brings the machinery; this page converts what the graft never
> fast-forwards: the plant's own pages, specs, plans and tests. It composes by
> reference: the evidence decision `test-first.proportionate-checks` and the
> paths `test-first.cycle` (`docs/graph/skills/test-first.md`,
> `docs/graph/protocols/test-first.md`), suite shrinking `suite-design.shrink`,
> survivor classification `delegation.mutation-at-end`, contract kinds
> `spec-author.contract-kind`, the shrink increment `grill.increment-shape`,
> removal `protocol.test-first` ("Removing a test that catches nothing"), and the
> graft's shape migration (`graft.migration`). Parameterized by `<SEED>` (a
> checkout of the seed at the version the plant was grafted to) and
> `<PLANT_GATE>` (the plant's full suite command from its verification runbook).

## When to apply

- The graft record shows a base before 8.7.0, and the graft to 8.7.0 or later
  has landed. Graft Phase 1 prints the base with `python3
  <SEED>/tools/graft-ledger.py <plant> <SEED> --base`. A plant grown at 8.7.0
  or later, or one already converted, never owes this procedure; a later
  graft (8.7 to 8.8, say) does not re-run it.
- Or an older plant's suite shows what the old rule produced: read-back tests,
  a second test for a bug an existing check already caught, characterization
  pinning behavior a contract test now pins, tests written for mutants that
  could hurt nobody.

The owner starts it, as its own unit of work: it changes the plant's own
records, and removing a test is the owner's decision. Graft and grow propose it
and stop there.

## The procedure

### 1. Confirm the machinery, never hand-edit it

Replaces: patching the placed nodes or agent prompts by hand.

The graft placed the current nodes and recomposed the agents. Confirm with the
installer's check for every host the stamp names (`install.sh <host>
--project-dir <plant> --check`). It holds the must-reach rule ("The default is
no new test.") and the retired sentences in every composed prompt. A finding
here is a graft defect: go back to the graft's Phase 7, not around it.

### 2. Sweep the old rule out of the plant's own pages

Replaces: leaving plant nodes that still teach the old rule, that a failing
test is what authorizes all production logic, beside machinery that no longer does.

Run `python3 <SEED>/tools/delivery_rules.py --scan <plant>/docs/graph`. It
reads every Markdown file, the plant's own nodes, expertise and runbooks
included, for each retired sentence, folding case and line breaks. Then:

- A current-truth page (a node, an expertise page, a runbook) is rewritten in
  place to point at the evidence decision, never to restate it
  (`skill.holistic-editing`).
- An append-only record (an ADR, a changelog, a landed plan increment, a spec's
  changelog) keeps its words. Where a plant ADR made the old rule its own
  policy, a new plant ADR supersedes it (`skill.adr-writer`).
- A rule the plant holds stricter on purpose (an owner rule in
  `crosscut.operator`) is kept and named in the conversion record: an owner
  rule outranks the seed's default.

Gate: `--scan` exits 0, or each remaining finding is an append-only record or a
kept owner rule, named in the record.

### 3. Re-kind the specs by the evidence that already proves them

Replaces: a `Check: test` (or an unlabelled legacy contract) that owes a new
test no one would write today.

A legacy spec is converted to the kinds form first, by the graft's shape
migration (`<SEED>/tools/spec-convert.py --dry-run`, then `--write
--steward-ratified`), and only when it is reopened or the worth check flags
its tests. Read the dry run's `plan:` line first: the plant's grill-lint asks
every increment that cites a test-kind contract to cite its §10 row, and a landed
increment is a record that stays as written, so a spec whose increments have
landed is converted when it is reopened. A `--write` runs the plant's spec-lint
and grill-lint before and after and exits 3 when one that passed now fails; the
spec stays written and its backup is named, for the steward to keep, fix or
restore. Then the plant's architect walks each `test` contract through the
evidence decision:

- An existing test that actually asserts the contract (read its assertions,
  not its name) makes the kind `covered — <path>::<name>`.
- A named run that fails when the contract breaks (a gate, a workflow, a type
  or schema check) makes it `run`. A property only reading settles makes it
  `review`.
- It stays `test` where no existing check or run would show it wrong, and
  wherever doubt meets a trust path.

The tester challenges a kind it thinks is unsafe, and a kind kept against the
challenge goes to the owner (`spec-author.contract-kind`). An implemented
contract never gets a manufactured RED. Gate: `python3 docs/graph/spec-lint.py`
exits 0, and the live specs stay live.

### 4. Re-plan the open work, not the landed work

Replaces: tester spawns and RED phases still scheduled for increments that owe
no test.

For each §9 increment not yet landed (`python3 docs/graph/cycle.py --unit U`):
an increment whose contracts are now all `run`, `review` or `covered` reads
`Tests to write (RED): none — <why>`, carries the `Run:` or `Review:` its kinds
call for, and its phase is GREEN; a RED increment left with nothing to write is
dropped from the plan by a new entry, never deleted (`rule.grill`). Landed
increments are records and stay as written. Gate: `python3
docs/graph/grill-lint.py` exits 0, and `--batches` prints no tester batch for
work that owes no test.

### 5. Survey the suite once, read-only (`evidence-first-conversion.prune`)

Replaces: deleting tests by name similarity, or by a target count.

One survey, at the plant's scope, under `suite-design.shrink`. The candidates:

- read-back tests: `python3 docs/graph/worth-check.py --removal-list`, and
  `--spec SPEC-NNNN` for a reopened spec;
- a second test for a bug a check already exposed: the check that found it is
  the bug's proof (`test-first.known-bug`), and the later test is a merge
  candidate into it;
- characterization that pins behavior a contract test now asserts;
- tests born from surviving mutants that, classified now, were equivalent,
  unreachable or changed no required outcome (`delegation.mutation-at-end`);
- assertions of existence, wording, a declared constant or one function
  calling another, where that structure is not itself the contract
  (`test-first.shaping`);
- several tests repeating one expensive action, each asserting one outcome:
  merge them into one action with named sub-cases.

For each candidate, record five things: what it actually asserts, the distinct
defect it catches, its survivor (a named test, or a stronger guarantee such as
a type, a schema or a gate), what removing it saves, and the residual risk.
Similar names or setup are not equivalence. Where equivalence is uncertain and
the contract is consequential, kill one targeted mutant with the survivor alone
(`skill-corpus/mutation-verify.md`) before proposing the removal.

Never a candidate here: a contract's last sufficient evidence, a failing test,
a security control, a test whose §10 origin is `bug`, a test no §10 row maps.
The last three wait for a decision of their own, put to the owner separately.

### 6. Put the removals to the owner by name

Replaces: removing older tests on the conversion's own authority.

One numbered list (`deliver.numbered-decisions`). Each entry names the test,
its survivor or guarantee, the evidence for equivalence, and what it saves.
The owner confirms in the chat with a reply that names the tests (kernel §4).
Work that does not depend on a removal goes on meanwhile. A declined entry
stays in the suite and in the record, unchanged.

### 7. Remove in one shrink increment, then re-prove

Replaces: removals scattered across feature work.

One increment (`grill.increment-shape`): `Tests to write (RED): none — shrink
of <the confirmed tests>`. It removes only the confirmed tests, merges the
confirmed overlaps into their named survivors, and marks each §10 row
`removed: <reason>` or `merged into <survivor>: <reason>`. Gate:
`<PLANT_GATE>` green; `spec-lint.py`, `grill-lint.py` and `worth-check.py`
exit 0. For a security, data-integrity or money contract whose test was merged,
re-run its mutants against the survivor before the increment lands.

### 8. Record and measure

The plant's `changelog.md` entry names what the conversion changed: the pages
swept, the contracts re-kinded and why, the increments re-planned, each test
removed with its survivor, and each one declined. Report the suite's size and
`<PLANT_GATE>`'s runtime before and after, taken from the same command on the
same machine; no figure stands as a target. Close out through
`protocol.canonize`.

Stop when the candidates are exhausted or the owner has declined the rest.
Three attempts at one step without progress escalate (`protocol.recover`).

## Reference files

- `docs/graph/skills/test-first.md`: the evidence decision every step applies.
- `docs/graph/protocols/test-first.md`: the three evidence paths, the bug rule,
  removing a test.
- `docs/graph/skills/suite-design.md`: shrinking a suite no design produced.
- `docs/graph/method/mutation-economy.md`: classifying surviving mutants.
- `<SEED>/protocols/graft.md`, "Evidence-first migration": where the graft
  proposes this procedure.
- `skill-corpus/mutation-verify.md`: proving a survivor still catches the bug.
