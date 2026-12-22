---
name: spec-author
description: Write an executable specification under docs/graph/specs/ that turns a clear goal into testable contracts. Use whenever a feature, endpoint, job, significant function, or AI interaction needs a contract that the tester can encode and the implementer can satisfy. Coordinates product (§3, §9), architect (§4, §6, §7), and tester (§10 testability review) into a single signed-off document. Specs are the source of truth for behavior (`rule.spec`).
id: skill.spec-author
tier: 2
kind: skill
origin: seed
title: spec-author — write executable specs whose contracts a tester can encode and an implementer can satisfy
owns:
  - spec-author.method
  - spec-author.contract-kind
  - spec-author.sign-off
requires:
  - protocol.specify
peers:
  - skill.test-first
  - protocol.grill
load_when:
  - "write a spec"
  - "define functional contracts"
  - "given when then contract slugs"
  - "spec sign-off before code"
  - "code and spec disagree"
artifacts:
  - templates/spec.template.md
prevents: A spec whose contracts no tester can encode, which turns section 10 into a list of intentions and leaves the spec unfalsifiable.
est_tokens: 1640
---

# spec-author

This skill is the discipline of writing a spec that another agent can
turn into failing tests and another into passing code. It is invoked
from `docs/graph/protocols/specify.md`.

A spec is **executable** when every functional contract names what
proves it: its `Check` kind (the template's §4) and that kind's
evidence. Specs that
read like marketing or like implementations are not specs;
implementation detail belongs in grill.md §8.

## When to apply this skill

- `brainstorm` has converged and the next step is to formalize the
  behavior.
- An existing feature's contract is changing.
- A bug investigation revealed a contract that was implicit and is now
  being made explicit.
- An ADR introduces a new system behavior that needs a spec.

## How to write each section

### §1 Summary

One paragraph: what this spec covers and why, in the two sentences you
would give the next agent on the team before they implement it.

**Size follows the job.** A spec holds the outcomes somebody can observe, and
only those. A regex, a command line, a file layout or a message text belongs to
the code unless a caller depends on it, because every one written here turns a
code fix into a spec amendment. New scope is a new spec (or a slice,
`specify.flow`), never another block on the nearest existing one: when a spec
passes about 40 contracts, or a finding would add a contract nobody asked for,
stop and split or drop. A finding that an existing contract already covers is a
code fix, not a new contract. A disposable or internal tool gets a handful of
contracts.

### §2 Scope

Two bullet lists: "in scope" and "out of scope". The out-of-scope
bullets are equally important. Reading the spec a year later, the
out-of-scope list is what tells the next agent "no, we considered that
and excluded it deliberately."

### §3 User-facing behavior (product)

Describe what the user experiences. Use the user's vocabulary, not the
system's. If the spec is for an internal API or a job, the "user" might
be another service or a developer: name them and describe their
experience.

### §4 Functional contracts (architect)

The heart of the spec. Each contract is one Given/When/Then, single-
outcome, observable from outside.

**Naming.** Use `UPPER_SNAKE_CASE` slugs that read as sentences. §10
cites them in its Covers cell.

```
### Contract: SUBMIT_VALID_FORM_RETURNS_2XX
### Contract: SUBMIT_FORM_SCHEMA_INVALID
### Contract: SUBMIT_FORM_PERSISTS_RECORD
### Contract: GET_SUBMITTED_RECORD_RETURNS_BY_ID
```

The `### ` heading form is load-bearing: `spec-lint.py` only counts
`### Contract: SLUG` headings as live contracts, so a bare `Contract:`
line is invisible to coverage.

**One outcome per contract.** "Returns 201 *and* sends an email" is two
contracts: one for the response, one for the side effect. Many small,
single-outcome contracts compose into the behavior.

**Observable from outside.** If the test has to inspect a private field,
the contract is wrong. Move the observation to a public surface (a
returned value, a queried record, an emitted event).

**The kind (`spec-author.contract-kind`).** Write each contract's `Check`
line as you write the contract. Name who is hurt if it is wrong, then
ask what evidence would show it wrong, cheapest first
(`test-first.proportionate-checks`; the default is no new test): an
existing test (`covered`), a named run (`run`), a reading (`review`), and
only when none of those would show it, a new test (`test`). The
template's §4 defines the kinds; when you cannot tell, name the failure
you fear: one with a victim no existing check or run would show is
`test`, and on a trust path doubt makes the kind `test` where the rule is
enforced, once. Several contracts share one test. A declared value with nothing
to get wrong (a label, a route, a flag, a key) is a row of the Declared
values table, not a contract. The tester's challenge and your answer go
on the contract's `Challenge` line; a kind you keep against it
(`Kept: yes`) goes to the owner as a numbered decision before sign-off.

### §5 Non-functional requirements

Only the constraints that bind this behavior; the template carries the
category list and the bind-only rule at point of use.

### §6 Data shapes (architect)

Schemas for inputs, outputs, persisted state. Use a language- agnostic
notation (YAML-like) by default; cross-link to native schema files when
they exist.

Required fields, types, allowed values, max sizes. These become test
fixtures and validation rules.

### §7 Failure modes (architect, with security)

For each contract, the named ways it can fail and what happens. This is
what separates a spec from a description: a happy-path-only spec is half
a spec.

```
Failure: SUBMIT_FORM_SCHEMA_INVALID
- Trigger: payload violates §6 schema
- Response: 422 with field-level error in body
- Side effects: audit log entry; nothing persisted
- Recovery: client may resubmit with corrections
```

Each response says `Evidence: measured | inferred`, and the template's
optional `Disposition` line keeps a known defect, an accepted residual or a
dormant path from reading as a promise: an unmarked inference is where a
wrong assumption about another layer goes free.

Security adds adversarial cases here: prompt injection, tool hijacking,
data exfiltration when AI is involved. Label a contract that guards a trust
surface `security`, and name every path to a gated action's effect, so its
RED carries the controls `method.security-controls` lists.

### §8 Examples

Concrete input/output pairs. Three minimum: one happy, one edge, one
failure. Examples are the seed for test fixtures and turn abstract
contracts into concrete tests, so make them real values, not
`<placeholders>`.

### §9 Acceptance criteria (product)

Measurable conditions for "done". Each criterion maps to one or more
contracts in §4, or to a declared value as `DV:<value>`.

Acceptance criteria include the non-functional ones (latency,
accessibility). Write them now, beside the functional ones, so the
tester can encode them.

### §10 Test design (tester)

One row per risk, designed once before any increment (`specify.flow`);
its Covers cell names the `test` contracts each test covers. The
template's §10 holds the columns and values.

### §11 Open questions

Every "we'll decide later" with a named resolution path. A spec with
open questions stays in `draft`.

## The sign-off rule

A sign-off is a specialist's check that its own sections hold. The specialist
who wrote or reviewed the section gives it in the same visit; the session ticks
it. The owner signs nothing: what the owner asked for is the authorization, and
no spec waits for the owner to approve, activate or move it. A spec is signed
when every sign-off below that applies is recorded, and a signed `draft` is
enough to plan against, test and implement:
- **product ✓** confirms §3 and §9 reflect the user outcome.
- **architect ✓** confirms §4, §6, §7 are coherent.
- **tester ✓** reviews every contract's kind and may challenge one
  (`spec-author.contract-kind`), and confirms each `test` contract is
  observable and §10 covers it. A spec with no `test` or `covered`
  contract and no trust path takes no tester sign-off (`specify.flow`).
- **security ✓** if the spec touches auth, secrets, payments, uploads,
  external integrations, or AI behaviors that act on data.

**A tick stands until its own ground moves.** An edit re-opens only the
sign-off whose confirmed content it changed, and the signer re-checks only that
edit. Wording, a renumbering, an aligned criterion, a corrected value the owner
gave or a result line re-opens none. No worker is spawned only to tick a box.
A signer re-checks once after its findings are answered; what is left after
that and is not a defect in behavior is recorded as a residual, and work starts.

A sign-off may be conditional. Each numbered condition states the exact
text or behaviour required and where it is encoded (a decision row, a
check, a section); the spec counts as signed once every condition is
marked met, and its §12 changelog records the re-sign.

When the owner is unsure the change is wanted, rejection is a supported
outcome with a recorded-risk path, and the review packet says so first.
When an owner answer contradicts the spec's design rationale, the spec
goes back for a form that satisfies both, with a §7 failure mode for the
hazard; if no such form exists, the spec says so and names the
compensating gate. Before planning, re-derive severity with who is hurt,
when, and why.

Sign-off goes in §0 (Metadata), and the signed spec stays `draft`.
The session moves every later status itself, as bookkeeping.
Sign-off says the contract is authoritative; `active` says it is under
verification. The signed spec moves to `active` in the change that lands
the first evidence its contracts declare: its first RED for a `test`
contract, or, when it owes no new test, the first recorded run, review
or covered check (`test-first`'s COMMIT; `verify.status-evidence` owns
the moment), and to `implemented` when every contract has shown its
evidence. A live status over no evidence is a false green: `active`
with none is a red gate until that evidence lands, and a false green
once someone silences it.

A spec that grows by slice (`specify.flow`) is signed the same way, one
slice at a time. The slice's contracts, their §10 rows (status
`pending`) and a §12 changelog row naming its signers are written before the tester writes the slice's RED, and
they land in the same commit as that RED, so a live spec never holds a
`test` contract with no test.

A spec's readers are the agents that implement, test and review it, so it
is graph text: compact instruction language (`method.engineering-posture`
§8), no humanizer pass (`humanizer.scope`). Owner quotes stay verbatim. What
the owner reads to decide is put to them separately, through
`skill.brainstorm-socratic` or the `deliver` summary.

The sign-offs are judgment; the shape and the coverage are mechanical.
`python3 docs/graph/spec-lint.py` (the kernel §3.1 gate in the gate
table of `docs/graph/protocols/verify.md`) checks every spec's shape
(unique slugs, a `Check` line per contract in a kinds-form spec, §9
criteria that map to real slugs, sign-offs present on anything past
`draft`) and, for live specs, each contract's evidence by its kind. A draft is shape-checked
and not counted for coverage, so a spec in authoring never reports
uncovered.

## Specifying an existing system

A campaign that rebuilds a whole system's contracts from its code (a
rebuild, a takeover, a port) follows the corpus page
`specify-from-existing-code`, placed in the plant when that work is taken
on. Where it is not placed, hold two rules: code on disk is the only
source, and a legacy defect is never written as a requirement. It is
classed FIX, PRESERVE or DECIDE, and the owner decides.

## Spec drift management

When the code and the spec disagree, decide deliberately which side is
right (kernel §4 owns the boundary):
- **Code is right, spec is wrong:** edit the spec deliberately, add a
  §12 changelog entry, get re-sign-off.
- **Spec is right, code is wrong:** file a bug, reproduce it, fix the
  code; its protection follows `test-first.known-bug`.
- **Both partially right:** the brainstorm needs to revisit the
  contract; back up to `brainstorm` or `specify` and write a new
  version.

## Reference files

- `docs/graph/templates/spec.template.md` : the template.
- `docs/graph/protocols/specify.md` : the protocol.
- `docs/graph/protocols/test-first.md` : what happens next.
- `docs/graph/agents/01-architect.md`, `docs/graph/agents/04-tester.md`,
  `docs/graph/agents/08-product.md` : the three co-authors.
