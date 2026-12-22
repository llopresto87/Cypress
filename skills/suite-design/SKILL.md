---
name: suite-design
description: List a spec's tests from its user flows, never its contracts; shrink an inherited or an outgrown one, each deletion naming its survivor.
id: skill.suite-design
tier: 2
kind: skill
origin: seed
title: "suite-design — a spec's tests come from its user flows, not its contracts; shrink what is inherited or has outgrown its code"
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

# suite-design (a spec's tests, one per user flow)

Whether a single test is owed, and how it is shaped, is
`docs/graph/skills/test-first.md`; this skill designs the set those
decisions produce and shrinks one that is inherited or has outgrown its code.

## Designing the set (`suite-design.set`)

- **The set follows the user flows, never the contracts.** List what a user
  comes to do, from the spec's §3 and §9. Each flow leaves one test, which covers
  the contracts it passes through. Add the refusals: each point that enforces
  access, money or the safety of data leaves one. A real defect later adds its
  reproduction. That is the whole set. A contract no flow test reaches is proved
  by a run (`Check: run`), and a flow an existing test already walks leaves none.
- **The architect writes these rows into §10 with the contracts**; no tester is
  spawned to design tests, because a role whose only product is tests finds more
  of them. `spec-lint.py` refuses an unwritten row whose origin is only that a
  contract exists (`design`).
- **The flow's test is written last, by whoever built it**, in the increment
  that completes the flow (`tiers.execution-paths`); the increments before it
  write none and run what they built. Only a refusal on a trust path is written
  ahead, by a separate `tester`, and those share one wave (`delegation.waves`).
- **A row says in one sentence what breaks and for whom.** The writer picks the
  example. A ruling or a finding changes code, or a contract; it adds no row and
  no case.

- **Keep the conditions that matter together.** At the decision that
  consumes the data, name a plausible mistake the proposed check would
  miss. If the contract distinguishes two sources even when their values
  coincide, make those values coincide in one case and check both sources.
  If that case would hide swapped inputs, use a distinguishable pair in
  another existing case. Strengthen a row before adding one. Keep the
  expected result grounded in the contract.

## Shrinking (`suite-design.shrink`)

- **Shrink on purpose, and only what needs it.** An inherited suite, one
  written before this design existed, or one that has outgrown its code
  (`cycle.py test-size --largest 10`), is cut by its own increment (`protocol.grill`) after a read-only survey; a routine cycle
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
