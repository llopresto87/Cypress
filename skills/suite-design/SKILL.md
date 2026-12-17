---
name: suite-design
description: Design a spec's whole test set once, before any test, from what already proves it; shrink only a suite no design produced, each deletion naming its survivor.
id: skill.suite-design
tier: 2
kind: skill
origin: seed
title: "suite-design — design a spec's tests once, whole, before any is written; shrink only what no design produced"
owns:
  - suite-design.set
  - suite-design.shrink
requires:
  - skill.test-first
peers:
  - protocol.test-first
  - protocol.specify
  - skill.spec-author
load_when:
  - "plan the tests for a whole spec, which existing tests already cover it"
  - "design the §10 test set before any increment"
  - "consolidate or shrink a test suite, duplicate or expensive tests"
  - "delete or merge a test, which survivor still catches it"
prevents: Tests designed one increment at a time and deduplicated after they are written, and an inherited suite cut by similarity of names so a contract silently loses its last evidence.
est_tokens: 1000
---

# suite-design (a spec's tests, designed once and whole)

Whether a single test is owed, and how it is shaped, is
`docs/graph/skills/test-first.md`; this skill designs the set those
decisions produce and shrinks a suite no design produced.

## Designing the set (`suite-design.set`)

- **Tests are defined once, in the spec's test design, and never by an
  increment.** The tester designs a spec's whole verification in §10
  while the spec is specified (`protocol.specify` phase 4), before any
  test code and before any increment exists. First survey what exists
  once, at the spec's scope: the tests in the suite and what they
  actually assert, the runs and gates that already reach the behavior,
  the setup they share. Then design each case for one mechanism that can
  fail differently, with its blast radius named, give one case every
  contract it can assert, extend the class that owns a behaviour instead
  of starting one, and merge every overlap on paper. Tests and contracts
  are many-to-many: a contract may owe no new test, and an increment may
  cite none. Only the design adds a case. Increments are cut from it: an
  increment cites, by name, the §10 tests it turns red. A RED writer
  writes the tests its increment cites as designed, and may drop or merge
  a designed case that, on contact with the code, only reads back a value
  or duplicates another, recording one line of reason in its §10 row; a
  case that looks missing or untestable is a question back to the design
  (`delegation.question-file`), never a new test on the spot. A test
  written to be merged or deleted later is a design failure, and no plan
  schedules a pass to shrink the tests the design produced: the owner
  decided on 2026-11-02 that tests are planned with intelligence before
  they are written, not deduped after, and on 2026-11-10 that the RED
  writer may drop or merge, never add. Planned whole, the set is written
  whole: the owner decided on 2026-10-14 that a spec's failing tests are
  written in one RED wave and its mutation pass runs once, batched at the
  end. The plan gives a spec's RED increments no `Depends on:` among one
  another, so `grill-lint.py --waves` puts them in one wave
  (`delegation.waves`); a RED that cannot fail for the right reason until
  another increment's behaviour exists is the exception, named with its
  reason in the plan.

- **Keep the conditions that matter together.** At the decision that
  consumes the data, name a plausible mistake the proposed check would
  miss. If the contract distinguishes two sources even when their values
  coincide, make those values coincide in one case and check both sources.
  If that case would hide swapped inputs, use a distinguishable pair in
  another existing case. Strengthen a row before adding one. Keep the
  expected result grounded in the contract.

## Shrinking (`suite-design.shrink`)

- **Shrink on purpose, and only what no design produced.** An inherited
  suite, or one written before this design existed, is cut by its own
  increment (`protocol.grill`) after a read-only survey; a routine cycle
  does not re-survey the whole suite. Every deleted test names its
  survivor, the test or stronger guarantee that still fails when it
  would have; similar names or setup are not equivalence, and where
  equivalence is uncertain and consequential a representative failure or
  a targeted mutant shows it. With no survivor the deletion is a recorded
  coverage loss, and no contract loses its last sufficient evidence. A
  regression test merges only into a named survivor (the regression rule
  in `protocol.test-first`). Removal waits for the authority
  `protocol.test-first` names, and no count is a target. The tool corpus
  catalogs a lint for suite smells, `tool-corpus/testing/test-hygiene-lint.md`.

## Reference files

- `docs/graph/skills/test-first.md` : whether a test is owed, and its shape.
- `docs/graph/protocols/specify.md` : phase 4, where the tester designs §10.
- `docs/graph/protocols/test-first.md` : the regression rule a merge must keep.
