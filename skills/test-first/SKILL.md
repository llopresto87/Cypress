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
Other nodes link here. Correctness is mandatory; a test is one instrument
for showing it. **The default is no new test.** The burden of proof sits
with the proposed test, and no method, template, role or lint owes one.

1. **Name the victim.** A check exists for what breaks, and for whom, if
   it is absent, and the failure must be realistic. No name, no check. A
   hypothetical failure invented to justify a test is not a name.
2. **Read the evidence that exists.** An existing test, gate, workflow or
   structural guarantee may already establish the property. Judge it by
   what it actually asserts, on which path, with which inputs, never by
   its name, a slug, a coverage figure, or the fact that it passed. When
   it suffices, cite it (kind `covered`) and write nothing.
3. **Classify the change by its consequence**, not its file count:

   | Change | Default evidence |
   |---|---|
   | Behavior-preserving refactor, cleanup, rename, relocation | The existing checks, re-run; no new test |
   | Presentation, wording, visual adjustment | The rendered output, inspected (`review`) |
   | Declarative configuration (selector, route, flag, key, label, mapping) | Nothing to get wrong, no new test. An existing check or the cheapest real run proves it, one for the whole set |
   | Documentation | The docs' own lint or a review |
   | New or changed observable behavior | Existing or direct behavioral evidence where it discriminates; a test where it does not |
   | Changed decision rule (a pattern, condition, order, precedence, computed value) | The changed outcome, verified; a test when no run can feed it the inputs that tell right from wrong |
   | New externally consumed interface | Its consequential contract, at that boundary |
   | Background or internal behavior no workflow reaches | Focused automation, when nothing cheaper reaches it |
   | Bug exposed by an existing check | Fix it and re-run that check (`test-first.known-bug`) |
   | Escaped defect | The protection step 4 chooses, extending the check that should have caught it first |
   | Trust surface (auth, permission, secret, moving money, data integrity; not arithmetic about them) | Adversarial evidence at the enforcement point (`test-first.security-path`) |
   | Existing behavior newly specified | The evidence that already shows it; never a manufactured RED |

4. **Choose the cheapest evidence that would show the change wrong.** An
   existing check first, then a named run (a workflow, a focused
   reproduction, a gate, a static, type or schema check, an observed
   output), then a review for what only reading settles. A dry run
   against live infrastructure is structural evidence only
   (`method.host-parity`). Observing an effect does not prove the
   invariant beneath it: a hidden button proves presentation, not that
   the operation refuses. Check at the boundary that holds the
   guarantee. Persistent automation earns its place when a consequential
   invariant cannot rest on an occasional run, the regression risk
   recurs, repeated manual checking costs more, the state is out of an
   ordinary workflow's reach, timing or concurrency needs control,
   adversarial input must reach an enforcement point, or many
   configurations must each be checked.
5. **Justify a new test in one line, where it is designed.** Its spec §10
   row names the defect it catches, who is hurt, why the existing
   evidence misses it, and why its level is the right one. A test with no
   such row is not written.

Three limits hold for every check the procedure keeps:

- **A test is smaller than what it tests (`test-first.budget`).** An
  increment adds no more lines of test than of code, setup and fixtures
  included. `cycle.py precheck` measures each row, where `Test budget:` may say
  why one needs more. `cycle.py test-size` holds the whole project: the shell
  guard refuses a commit that adds tests past it, a project already past it
  keeps its excess as a limit that only falls, and only the owner's words raise
  it. Write one case for each way the behavior can really fail and hurt someone;
  one example stands for its class. Do not pin exact wording, positions, markup,
  log text or order unless a caller depends on it, nor attack a file only the
  team writes. A test never re-implements the code under test.
- **A finding or a surviving mutant is not a new test.** Fix the cause and
  re-run what exposed it. When it must stay guarded, tighten the assertion that
  should have caught it; a new case needs its own victim and fits the budget.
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
  and the test design is recorded (§10).
- `docs/graph/agents/04-tester.md` : the agent that designs the tests.
- `docs/graph/agents/02-implementer.md` : the agent that writes GREEN.
- `docs/graph/skills/suite-design.md` : designing or shrinking a whole set.
