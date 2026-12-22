---
name: specify-from-existing-code
description: Run a campaign that rebuilds a whole system's contracts from its code on disk, so the system could be reimplemented from the specs alone: code as the only source, capability-sliced specs, a stack-neutral logical architecture, as-built versus target ADRs, a FIX/PRESERVE/DECIDE legacy-defect table, a migration-compatibility contract, self-sufficient reference appendices, and a pilot-first proportionality gate. Invoke when the owner wants specs written for an existing system that has none, or wants a reimplementation-ready specification.
id: skill.specify-from-existing-code
tier: 2
kind: skill
title: specify-from-existing-code, a reimplementation-ready spec campaign written from the code on disk
owns:
  - specify-from-existing-code.source-rule
  - specify-from-existing-code.capability-slicing
  - specify-from-existing-code.legacy-defects
  - specify-from-existing-code.self-sufficiency
  - specify-from-existing-code.proportionality-gate
requires:
load_when:
  - "write specs for the existing system from its code, reverse-engineer the specs"
  - "we want to be able to reimplement this project from the specs alone"
  - "spec the legacy application before a rewrite, rebuild the contracts from the code"
prevents: Specs written from an existing system restate earlier notes the code contradicts, mirror the source files instead of the behaviour, turn legacy bugs into requirements, and still need "look at the code" to rebuild anything, after a fan-out whose cost nobody measured.
est_tokens: 2058
---

# Suggested skill: specify-from-existing-code

> Optional procedure. Scope: a **campaign** that rebuilds the contracts of a
> whole existing system from its code, to the bar that the system could be
> reimplemented, functionality and user experience intact, by someone who
> never reads the original code. One spec written after its own code is
> `protocols/specify.md` ("What a spec states": status `back-written`); growing
> graph nodes over an existing codebase without inventing specs is
> `skills/adopt-existing`. This page is what neither covers: the ordering,
> shape and acceptance of the campaign. It composes, by reference:
> `protocols/specify.md` (each spec's shape, contracts, failure modes and
> examples, and its `back-written` status), `skills/adr-writer` (the ADR form),
> `protocols/grill.md` (the plan of record that holds the campaign's decisions
> and its gate), `core/method/decision-economy.md` (what goes to the owner and
> how), and `templates/prompts/clean-context-validation-brief.md` (the
> known-answer reader the final check reuses).
>
> Parameters: `<CODE_ROOT>` (the code on disk that is the source),
> `<CAPABILITIES>` (the capability list the campaign specs), `<APPENDIX_DIR>`
> (where reference appendices live, outside the paths the spec linter parses).

## When to apply

- The owner wants specs for an existing system that has none, or wants a
  specification good enough to rebuild the system on another stack.
- Earlier ledgers, notes or graph nodes describe the system, and the specs
  must not inherit their errors.

## 1. Fix the source rule first

Facts come **only from the code on disk**. Earlier ledgers, notes and graph
pages are orientation maps: they say where to look. Where the code contradicts
them, the code wins, and the contradiction is recorded. Replaces "copy the
existing description into spec form", which carries every stale claim into
the contract.

## 2. Organize by capability, sliced through the layers

One spec per capability, cut vertically through every layer that carries it:
behaviours, rules, state machines, data shapes, API contracts, UI behaviour,
permissions, failure modes, architecture. Never one spec per source file: a
file-shaped spec describes the implementation the rebuild will replace.

## 3. Write a stack-neutral logical architecture

Each spec carries a logical-architecture section that names the domain-pure
components (a permission evaluator as a pure function, a state machine owning
its allowed transitions) and no framework. The target stack stays a later
owner choice: the section gives direction, not a decision. A target-state ADR
may only narrow the options; it never picks the stack for the owner.

## 4. Declare two kinds of ADR

- **As-built, inferred**: the decision the code embodies, its original
  rationale marked "not recorded", its evidence cited by `file:line`.
- **Recommended target**: what the rebuild should do instead, and why.

Follow `skills/adr-writer/SKILL.md`. Record a settled decision as `accepted`
with evidence of who made it. Running code establishes behaviour alone.
If the original rationale is missing, record that gap. If a decision needs
owner authority and remains unanswered, mark it `proposed`, ask about the
choice once and hold only dependent work. Record reversible choices made
within the session's authority as `accepted`. Reserve ADR numbers per spec
when authors work in parallel.

## 5. Put legacy defects in a table, never into a requirement

A defect found while reading the code goes into a legacy-defects table, with
columns id, observed defect (evidence `file:line`), class, and required
behaviour or options. The class is one of:

- **FIX**: the rebuild corrects it;
- **PRESERVE**: the rebuild reproduces it, because something depends on it (a
  client keyed on a non-standard status code changes only together with it);
- **DECIDE**: the owner chooses.

A contract keeps the legacy behaviour and adds a line `DECIDE <id>: <options>`;
an open question points at the defect id; each DECIDE's default is the legacy
behaviour until the owner chooses. Ask the owner early whether FIX defects are
corrected in the rebuild or reproduced for a first parity phase: the answer
changes the equivalence criterion of every acceptance section.

## 6. Write the migration-compatibility contract

State what the old and new systems must accept from each other during a
cutover: an artifact issued by the old system (a token signed with the same
secret, a stored record, a message on the bus) is accepted by the new one,
and the reverse. Without it, a rebuild that meets every behaviour contract
still logs every user out on the day it ships.

## 7. Acceptance is self-sufficiency

If rebuilding a behaviour needs "look at the code", that spec is incomplete.
Besides the behaviour contracts, each capability carries exhaustive reference
appendices, organized by entity, endpoint and screen, never by source file:

- a data dictionary (every field, type and constraint) and the exact enum
  values;
- an endpoint catalogue (requests, responses, errors, permissions);
- per screen: regions, components, fields, labels and exact messages, states,
  navigation, permissions.

Keep the appendices in `<APPENDIX_DIR>`, where the spec linter does not parse
them, so their bulk does not trip spec-shape checks.

## 8. Prove coverage with a tool, and sufficiency with readers

Both checks are planned and not yet run, so treat them as a design:

- **A coverage index generated by a tool** that enumerates every endpoint,
  entity, enum, route, configuration key and shared component in the code and
  checks that a spec covers each: a gate, not a declaration.
- **A final readiness check** in which clean-context readers given only the
  specs answer known-answer questions derived from the code
  (`templates/prompts/clean-context-validation-brief.md` holds the reader
  brief); each gap reopens the spec that owns it.

## 9. Record what was not run

The spec metadata carries a sign-offs row; each role not run in this pass is
named and marked "not run in this pass", not left blank.

## 10. Gate the fan-out on a measured pilot

Before writing every spec:

1. Pilot two specs.
2. Measure their size (contracts, lines), their cost (tokens: one measured
   datum, so estimate the rest with a wide band) and the owner's appetite.
3. Offer the owner a stop option alongside the full fan-out.
4. Pre-record the expansion order for later: foundations before domains, with
   domain specs citing the foundations instead of repeating them.

Replaces "spec everything, then find out what it cost".

## Reference files

- `protocols/specify.md` (one spec's shape; `back-written`)
- `skills/adopt-existing` (graph adoption of an existing codebase, no invented
  specs)
- `skills/adr-writer` (ADR form)
- `protocols/grill.md` (the plan of record holding the campaign gate)
- `core/method/decision-economy.md` (owner decisions)
- `templates/prompts/clean-context-validation-brief.md` (known-answer readers)
