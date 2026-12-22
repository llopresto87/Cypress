---
name: suite-design
description: Select tests by behavioral risk. Consolidate an inherited suite while preserving defect detection.
id: skill.suite-design
tier: 2
kind: skill
origin: seed
title: "suite-design — select tests by risk and preserve evidence when shrinking a suite"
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

# suite-design (a spec's tests by risk)

Whether a single test is owed, and how it is shaped, is
`docs/graph/skills/test-first.md`; this skill designs the set those
decisions produce and shrinks one that is inherited or has outgrown its code.

## Designing the set (`suite-design.set`)

- **One test can cover several contracts.** Start with user flows, known
  defects and enforcement points. Look for consequential internal invariants,
  migration hazards and uncertain behavior that those checks miss. Reuse an
  existing test or named run where it exposes the same failure.
- **The architect proposes §10 with the contracts.** Each row says what
  breaks and for whom. The tester challenges missing coverage, weak runs
  and redundant cases. Record the answer before the affected work. A pending
  row justified only by a contract (`design`) fails `spec-lint.py`.
- **The tester writes RED before implementation** except for the explicit
  mechanical exception (`delegation.effort-scale`). Independent REDs can
  share a wave (`delegation.waves`). Schedule a flow's test before its
  completing change, without duplicating it at each step.

- **Keep the conditions that matter together.** At the decision that
  consumes the data, name a plausible mistake the proposed check would
  miss. If the contract distinguishes two sources even when their values
  coincide, make those values coincide in one case and check both sources.
  If that case would hide swapped inputs, use a distinguishable pair in
  another existing case. Strengthen a row before adding one. Keep the
  expected result grounded in the contract.

## Shrinking (`suite-design.shrink`)

- **Shrink on purpose, and only what needs it.** An inherited suite, one
  whose cost or duplication warrants review (`cycle.py test-size --largest 10`
  is a lead only), is cut by its own increment (`protocol.grill`) after a read-only survey; a routine cycle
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
- `docs/graph/protocols/specify.md` : phase 2, where the architect lists §10.
- `docs/graph/protocols/test-first.md` : the regression rule a merge must keep.
