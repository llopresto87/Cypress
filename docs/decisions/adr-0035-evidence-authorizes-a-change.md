---
status: accepted
status_date: 2026-11-30
owner: seed steward
---

# ADR-0035: evidence authorizes a change; the default is no new test

## Status

`accepted`. Recorded 2026-11-30 from the owner's instruction of that day to
move the shipped doctrine from mandatory test-first to mandatory evidence-first
with conditional test-first. This record transcribes it and does not re-open it.
It amends ADR-0034 in part. OD1 (the architect sets each contract's kind; the
tester can challenge it), OD2 (the merged path for low-risk logic) and OD3 (a
test that catches nothing is removed) stand. Its consequence that "a bug
reproduction is always written and stays" now reads "a bug is always reproduced
and seen failing before the fix". Its mitigation that "the architect's doubt
defaults to `test`" now reads "doubt names the failure; on a trust path doubt
defaults to `test`". The scope is the doctrine the seed ships into a plant; the
seed's own gate (`tests/run.sh`, seed-lint) changes only where a shipped node or
tool changed and its existing check had to follow.

## Date

2026-11-30

## Context

ADR-0034 stopped tests that only read back a declaration. The rest of the
shipped text still treated a test as the thing every change owes:

- the kernel anchor said "a failing test authorizes production logic;
  characterize untested code first";
- the bug path wrote a new regression test even when an existing check had
  exposed the bug, and kept it "forever";
- the contract-kind default was `test`, and `run` covered only declarative
  edits, so logic proved by an existing workflow still owed a new test;
- mutation gave every increment in a mandatory class a mutant, and nothing
  classified a survivor;
- a security finding always went to a fresh tester even when the security
  pass had left a probe that already failed for the right reason;
- the verify protocol named the tester as the actor of every gate, while the
  tip cadence had the session run deterministic gates itself;
- a ruling pass always spawned a tester and an implementer after it.

On the executable side, `brief.py --kind merged` weighed the tester reasons
before asking whether the increment cites any test. An increment with no test,
labelled above the band, was therefore told it owed a tester RED spawn.
`cycle.py` landed a bug fix only under an `adds regression for` subject, so a
fix proved by the check that exposed the bug could not land without claiming a
test it never added.

## Decision

The owner decided on 2026-11-30 that:

- **Evidence authorizes a change.** Every production change owes the cheapest
  evidence that would show it wrong: an existing check, a declared run or
  review, a structural guarantee, or a new test only where one earns its place.
  The default is no new test, and the burden of proof sits with the test. The
  one decision procedure is `test-first.proportionate-checks`.
- **Test-first is conditional.** Where a test is owed it is written failing
  first, and RED → GREEN keeps its rigor and its integrity record. Where the
  evidence is an existing check or a run, there is no RED phase, no tester
  spawn and no exception to record (`test-first.cycle`, three paths).
- **A bug a check exposed is proved by that check.** An escaped bug gets the
  cheapest protection that covers its recurrence, with the missed check
  corrected or extended first (`test-first.known-bug`). Characterization is
  owed only where depended-on behavior is uncertain and unprotected
  (`test-first.characterize-first`).
- **Mutation measures discrimination; it is not a quota.** A plausible mutant
  goes on each changed enforcement point in the mandatory classes, and every
  survivor is classified before anything is written
  (`delegation.mutation-at-end`).
- **Consequential guarantees keep their rigor.** Trust paths keep the
  independent tester, the adversarial controls aimed at the enforcement point,
  the security pass and its mutation pass.

## Consequences

- The written doctrine and its enforcement agree. `brief.py` sends an increment
  that cites no §10 test to a GREEN brief (SPEC-0008
  NO_TEST_INCREMENT_OWES_NO_TESTER, X749). `cycle.py` lands a
  `fix(<scope>): <slug> — fixes SPEC-NNNN` subject (SPEC-0005, X508).
  `tools/delivery_rules.py` keeps the new default in the architect, tester,
  reviewer and implementer prompts and forbids eleven retired sentences in
  every composed prompt and method node.
- Two nodes split under the 170-line leaf ceiling, each moved verbatim.
  Designing and shrinking a suite became `skill.suite-design`, and the
  mutation pass became `method.mutation-economy`. No key changed.
- The always-loaded surface fell from 67 065 to 66 813 bytes on Claude Code
  and opencode (seed-lint's `check_eager_surface`).
- Risk: `run` and `review` cover logic more often. The reviewer's first review
  asks whether the declared evidence would show the logic wrong, and doubt on a
  trust path still makes a contract `test`.
- What this changes in the tests plants write, and in the tokens they spend, is
  not measured here. `docs/skills/lever-trial.md` is the measure.

## Alternatives considered

- Keep the unconditional rule and list more exceptions: rejected. The owner
  asked for the rule itself to change, and an exception list grows.
- A new verification-doctrine node beside `skill.test-first`: rejected, because
  it would be a second home. `test-first.proportionate-checks` already owned
  the question and was already carried by the roles that decide.
- A new contract kind for structural guarantees: rejected. `run` names a type,
  schema or static check, so the existing kinds already express every
  disposition.

## Reversibility

Reversible. Every change is text, a lint row, or one ordering in `brief.py` and
one alternation in `cycle.py`. A plant's records are untouched.
