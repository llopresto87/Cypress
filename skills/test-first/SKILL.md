---
name: test-first
description: Decide what evidence a change owes (the default is no new test) and whether a new test earns its place; then shape it at the lowest level that shows the failure. The workflow is the test-first protocol.
id: skill.test-first
tier: 2
kind: skill
origin: seed
title: 'test-first — decide what evidence a change owes, then shape the tests that earn their place'
owns:
  - test-first.shaping
  - test-first.level-selection
  - test-first.proportionate-checks
  - test-first.budget
  - test-first.no-lint-only-tests
requires:
peers:
  - protocol.test-first
  - skill.spec-author
  - skill.suite-design
load_when:
  - "is a test owed for this contract, increment or change"
  - "what evidence does this change owe, is the existing check enough"
  - "does this test earn its place, or only read back what was just written"
  - "shape a new test"
  - "pick a test level"
  - "name a test after a spec contract"
  - "unit vs integration vs e2e choice"
  - "one failure per test, group outcomes of one action"
  - "review finding needs a test, which test class owns the contract"
  - "does this test, gate or runtime check earn its place, how much rigor"
  - "project-specific test, generic or synthetic fixture"
  - "many configurations or declarations on one shared engine"
  - "coverage lint wants a test for a contract"
artifacts:
  - templates/spec.template.md
prevents: Tests written because a method, template, role or lint seemed to expect one, at the highest level that happens to work, asserting several outcomes so a failure names no cause, while the existing evidence that already proved the property goes unread.
est_tokens: 2509
---

# test-first (what evidence a change owes, and the shape of a test that earns its place)

The workflow that runs on this decision (the three evidence paths, RED →
GREEN → REFACTOR → COMMIT where a test is owed, the bug-fix and refactor
variants, characterization, the migration safety gate, and the recorded
exceptions) lives in `docs/graph/protocols/test-first.md`. This skill
decides what evidence a change owes, then shapes each test the decision
authorizes.

## The evidence decision (`test-first.proportionate-checks`)

The one home for whether a check exists (a test, a gate, a run, a review,
a guard in delivered code), which evidence suffices, and what it may cost.
Other nodes link here. Correctness is mandatory, and it is shown by **running
the feature the way its user does**. **The default is no new test.** No
contract, requirement, failure mode, edge case, review finding, mutant,
template or lint owes one.

**Choose tests by risk.** Ask what could break, who would notice and whether
a cheaper check would catch it. One test can cover several contracts. Use
the lowest level that exposes the failure. Record the reason in §10.

| Origin | Protection worth keeping |
|---|---|
| `flow` | An important user journey, checked at its observable outcome |
| `bug` | A shipped defect or difficult reproduction, seen failing before the fix |
| `security control` | A refusal at the enforcement point for access, money or data (`test-first.security-path`) |
| `invariant` | Consequential internal logic, ordering, state transitions or migration properties that ordinary runs can miss |
| `characterization` | Existing behavior that is uncertain, consequential and likely to change again (`test-first.characterize-first`) |

The tester can challenge a missing risk or weak check, even where the architect
chose a run. Reconcile the decision before the affected code. The tester writes
new tests by default (`delegation.effort-scale`). Shipped defects, concurrency,
stateful behavior and migrations require independent regression coverage
at every effort. Reuse an existing test only when it detects the same failure.

For everything else:

1. **Run it.** Start the feature with inputs that tell right from wrong,
   including the ones you worry about, and look at the result. A computed value,
   a condition or an order is shown right by running it on a case whose answer
   you know. Report the result. Automate only where recurrence warrants it.
2. **Use what exists.** An existing test, gate or type check that would have
   gone red is evidence; judge it by what it asserts, never by its name. When it
   covers the change, cite it (kind `covered`).
3. **Read what only reading settles:** wording, layout, a declared value.
   Nothing to get wrong, no new test. A dry run against live infrastructure is
   structural evidence only (`method.host-parity`), and a hidden button does not
   show that the operation refuses: check where the guarantee is held.
4. **Investigate an uncertainty first.** If the run shows a defect, fix it
   and run again. Revisit the evidence decision for a consequential gap.

Three limits hold for every check the procedure keeps:

- **Building the product is the work (`test-first.budget`).** A flow's test
  shares the flow's setup and shows one example. It does not pin exact wording,
  positions, markup, log text or order unless a caller depends on it, and never
  re-implements the code under test. `cycle.py precheck` and `cycle.py test-size`
  compare test and product lines as advice. Judge behavioral coverage,
  defect detection, runtime and maintenance cost together. A line ratio alone
  never blocks delivery or authorizes deletion.
- **A finding or a surviving mutant is not a new test.** Fix the cause and
  re-run what exposed it. If an existing test should have caught it, correct its
  assertion through its author. Revisit uncovered risk with the tester.
- **Rigor follows blast radius.** Mutation proof and planted violations
  belong to the classes `delegation.mutation-at-end` names. Elsewhere a
  test seen failing for the right reason, or a run seen discriminating,
  is the proof.

**The owner adds checks to runs; the seed adds none.** A new check joins
the project's automated runs, or the running product, only by a recorded
owner decision; a new gate is `protocol.verify-new-gates`'s call. A
correction to a runtime guard the product needs is a fix, not a gate.

## Test level selection (`test-first.level-selection`)

Pick the lowest, cheapest stable level that detects the failure, and the
boundary that actually holds the guarantee. A focused check never stands
for a workflow it does not run.

| Level             | Use when                                                |
|-------------------|---------------------------------------------------------|
| Unit              | Pure logic, transformations, parsers, validators.       |
| Integration       | Crossing an adapter (DB, file, network, SDK, model).    |
| Contract          | API endpoints, structured outputs, message schemas.     |
| End-to-end        | Critical flows, one or two per flow.                    |
| Golden / snapshot | Deterministic transforms, prompts, renderers.           |
| Property-based    | Algorithms where the property is clearer than examples. |
| Evaluation        | LLM/VLM behavior, with rubrics and pass thresholds.     |

## Test shape (`test-first.shaping`)

- **The name serves the reader of a failure.** It says what broke, in
  the language's convention (`test_submit_valid_form_returns_2xx`,
  `submitValidFormReturns2xx`). A name that claims more than its body
  asserts is worse than an empty assertion: the standard way to ask "is
  this covered?" is to search test names, and a false name answers yes.
  In a kinds-form spec the §10 Covers cell links a test to its
  contracts; a legacy spec's test carries each covered slug.
- **The body is Given/When/Then.** Set up Given, perform When, assert
  Then.
- **One failure, one diagnosis.** Split tests by independently
  meaningful failure, not by assertion count. Outcomes of one action,
  above all an expensive one, share that action and are asserted as named
  sub-cases, so no first failure hides the rest; isolation stays where
  shared state would make order, contamination or concurrency decide the
  result.
- **Assert the required property, by its behavior.** A test must tell
  correct behavior from a meaningful wrong one; it need not tell two
  correct implementations apart. It does not assert that a component,
  file or declaration exists, that a constant equals its declaration,
  that one function calls another, an incidental representation,
  wording or order, a platform's own guarantee, or the logic of its own
  mock. Structure or text is asserted only where it is itself the
  contract: a machine-consumed format, a contract-fixed identifier, an
  accessibility requirement, information that must not appear, an order
  correctness depends on. A test that breaks on a behavior-preserving
  refactor without naming a violated requirement is coupled. Mocks for
  time, randomness, network and external services stay fine; a
  substitute never re-implements the decision under test, and one that
  models an external contract is grounded in evidence of it.
- **A shared mechanism is tested once, its instances together.** When
  the code under test serves many consumers (plugins, packs, tenants,
  configurations, projects), test the engine through representative
  cases at its boundary, and check every declared instance in one
  collective validation (required fields, valid references, declared
  constraints). An instance earns its own behavioral test only when it
  adds a failure mode: a new operation, its own decision rule, a new
  trust boundary. Use one generic, synthetic fixture consumer, never
  production data (kernel §4), and assert generic values: a test that
  pins a real consumer's literals ties the shared code to one customer.
- **A test holds its evidence.** An assertion fails when its evidence is
  missing and targets the component under test, not a neighbour. On a trust
  surface each path to the effect is tested; elsewhere the point they share
  is. Stateful behaviour is tested again after rebuilding the component
  that holds the state.
- **A test joins the class that owns its contract** and shares its setup.
  A new class, fixture hierarchy or harness is a choice with a stated
  reason, in the handback and the spec's §10.

## Answer a coverage lint with evidence (`test-first.no-lint-only-tests`)

A coverage lint can report a contract that no evidence names. Answer it
with the evidence the contract owes under the procedure above: the
existing test that already asserts it (cite it), the run or review that
proves it (named in the spec), or, when none does and one is owed, the
test it needs. A test that asserts nothing new only turns the lint
green, and a lint that demands one is fixed instead.

## Reference files

- `docs/graph/protocols/test-first.md` : the workflow this decision
  drives.
- `docs/graph/templates/spec.template.md` : where contracts live (§4)
  and its §10 row is recorded.
- `docs/graph/agents/04-tester.md` : the agent that designs the tests.
- `docs/graph/agents/02-implementer.md` : the agent that writes GREEN.
- `docs/graph/skills/suite-design.md` : designing or shrinking a whole set.
