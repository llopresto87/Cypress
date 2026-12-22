---
name: specify
description: Author an executable specification under docs/graph/specs/SPEC-NNNN-<slug>.md through a phased pass — product (§3), architect (§4 §5 §6 §7 §8), then product (§9) and tester (§10, testability) side by side, security where the surface is sensitive — signed off in §0 while still draft; the spec turns active only when the first evidence its contracts declare lands. Use whenever a goal is clear but no spec covers it, an existing feature's contract is changing, or a bug investigation reveals an implicit contract that needs to be made explicit. Specs are the source of truth for behavior — do not write code without one, the single exception being a T2 contained-lane change (small, single-surface, reversible, no spec over the surface), which is pinned by its reproduction and its close-out why-record instead.
id: protocol.specify
tier: 2
kind: protocol
origin: seed
title: specify — authoring the executable spec that is the source of truth for behavior
owns:
  - rule.spec
  - specify.flow
  - specify.revision-discipline
requires:
peers:
  - protocol.brainstorm
  - protocol.grill
  - protocol.specify-joint-pass
artifacts:
  - templates/spec.template.md
  - templates/knowledge-graph/spec-lint.py
load_when:
  - "write a spec, no spec covers this behavior"
  - "new feature, endpoint, job, or LLM interaction to define"
  - "changing an existing feature's contract"
  - "bug revealed an implicit or missing contract"
  - "acceptance criteria, Given/When/Then, failure modes"
prevents: Behavior whose source of truth is the implementation, so a test can only assert what the code already does and correct comes to mean unchanged.
est_tokens: 2127
command: true
---

# Protocol: specify

Use this when the goal is clear and you need to produce an executable
specification before planning the implementation. The deliverable is a
new (or refreshed) file in `docs/graph/specs/` populated through every
section of `docs/graph/templates/spec.template.md`, signed off by
product, architect and, where a test is owed, tester.

This node owns **the spec rule**: specs are the source of truth for
*behavior*. Every non-trivial behavior (feature, endpoint, job,
significant function, LLM/VLM interaction) has a spec in
`docs/graph/specs/`, written before the code, using the template with
stable section numbers. Specs are executable: every functional
contract names what proves it, by its kind (the template's §4).
Superseded specs stay on disk with status `superseded` and a
link forward, catalogued in `docs/graph/specs/index.md`. If wiki and
spec disagree about how a library *can* be used, the wiki is right;
if product and spec disagree about what to build, fix the spec.

**The exceptions.** A T1 change (`tiers.direct-change`) edits the line of the
spec that states the value, if one does, and never enters this protocol. A **T2
contained-lane** change carries its behavior in the evidence that pins it and
its why in the close-out's why-record, while the lane's conditions hold
(`tiers.contained-lane` owns them). It belongs here when the behavior is
contested or has to be designed, not because of its size.

This protocol is the bridge between "we know what we want" and "we
have a plan". The spec is the contract that the plan will implement
and the tests will enforce.

## Entry conditions

One of:
- `brainstorm` has just converged on a problem statement and a first
  useful slice; the next step is to specify what that slice does.
- An existing feature is being changed in a way that affects its
  contract (new behavior, behavior removal, behavior change).
- A bug investigation revealed that the original spec was incomplete
  or wrong.
- An ADR introduces a new system behavior that needs a spec.

## The pass (`specify.flow`)

The pass is a sequence of phases, each filling named sections with a
named owner. **The table is the spawn order** (`delegation.sequencing`,
`docs/graph/method/delegation-sequencing.md`); two phases run side by side
ONLY where the last column says so. This is spawned, clean-context work: if
the host cannot spawn workers of the required model classes, stop and report
the unsupported operating model, because personas simulated in the
orchestration chat would produce sign-offs no specialist gave. A specialist
the host has no *type* for is a different condition and does not stop the
pass (`delegation.harness-registration`).

| Phase | Sections | Owner | Needs | Parallel with |
|---|---|---|---|---|
| 0 | the design-latitude classification (`specify.design-latitude`); identifier; §0 Metadata, §1 Summary, §2 Scope | orchestrator, in-session | brainstorm output or the clear goal | — |
| 1 | §3 User-facing behavior | `product` | §2 | — |
| 2 | §4 Contracts, §5 NFRs, §6 Data shapes, §7 Failure modes, §8 Examples; the design leaf where consequential visual or interaction decisions are open (`specify.joint-pass`) | `architect`; `ui-ux-designer` for the leaf | §3 | the two owners |
| 3 | §9 Acceptance criteria | `product` — each criterion maps to §4 slugs | §4 | phase 4 |
| 4 | §10 Test design; review of every §4 kind | `tester`, only when the bullet below owes one | §4, §7, §8 | phase 3 |
| 5 | adversarial failure modes into §7, abuse cases into §5 | `security`, when the surface is sensitive | §4, §7 | phases 3–4 |
| 6 | §11 Open questions; sign-offs in §0; §12 entry; grill.md §3/§9 links | orchestrator, in-session, reconciling the contributions (`specify.implementation-readiness`) before the signers tick §0 | phases 3–5 | — |

What the table cannot hold:

- **One pass when the plan is new too.** When no plan-of-record implements
  this work yet, the spec and the plan are written in one joint pass, and
  phase 0's latitude is classified there (`specify.joint-pass`,
  `docs/graph/protocols/specify-joint-pass.md`).
- **The identifier comes from disk.** `SPEC-NNNN-<slug>` takes the next
  free number among `docs/graph/specs/SPEC-*.md`; the catalog row in
  `docs/graph/specs/index.md` is a fact-bearing surface the
  `docs-librarian` writes at close-out (`protocol.canonize`), not a
  mid-pass spawn. Until then the file on disk is the registration.
- **§3 before §4, §4 before §9.** `product` writes the user's view
  first, in the user's vocabulary; `architect` turns it into named,
  single-outcome Given/When/Then contracts with their data shapes,
  failure modes, and three real examples; only then can `product` map
  each acceptance criterion to the slugs it accepts. A §9 written
  beside §3 maps to nothing.
- **§10 is a risk-based test design**, made once before any increment by
  `tester` (`test-first.proportionate-checks`) after surveying the existing
  suite: a contract an existing test already asserts is `covered`. Each row
  is a risk (what breaks, for whom) and its lowest-level test; its Covers
  cell, not a slug in test code, links the test to its `test` contracts.
  The tester reviews every kind (`spec-author.contract-kind`) and checks each
  `test` contract is observable, measurable in §9, fixturable from §6 and
  triggerable. A failed contract goes to a fresh `architect` (phase 2 for it,
  with the review), an attempt under `protocol.recover`'s three-attempt
  boundary. A spec with no `test` or `covered` contract and no trust path
  (§0 `Trust path: no`; `test-first.security-path`) gets no test-design spawn and no tester
  sign-off: phase 4 is skipped.
- **Whoever changes §4 aligns the rest.** The architect who writes or amends a
  contract also corrects the §3, §7, §8 and §9 lines that restate it, in the
  same visit. `product` returns only for a new user-facing behavior or outcome.
- **Sensitive surface** (auth, secrets, payments, file uploads,
  external integrations, LLM/VLM behavior that acts on data) adds a
  `security` review: abuse cases become failure modes in §7 or
  requirements in §5.
- **Sign-off is not promotion.** Who signs §0, and when a signed `draft`
  moves to `active` and `implemented`, is `spec-author.sign-off` (the
  `active` moment is `verify.status-evidence`). `spec-lint.py` counts only
  live specs, so a signed draft is planned against and encoded, never
  reported uncovered.
- **A spec may grow by slice.** When the plan builds a walking
  skeleton first (`grill.increment-shape`), or when its §9 splits the
  work into increment groups that each get a real run before the next
  is written, the first pass states only the thin contracts the first
  increments need: the record shape, the outcome set, the hard rules.
  Each later increment group adds its contract slice just before its
  RED, through phases 1 to 6 again for that slice, and the slice is
  signed before its own RED lands (`spec-author.sign-off`). Signed
  before RED still holds, one slice at a time. A slice adds contracts;
  changing one already signed is a revision (below).
- **Hand-off.** A signed draft is what `grill` plans against: its §4
  contracts are the rows §9 of grill.md maps increments to, in
  increments small enough for one RED-GREEN-REFACTOR cycle (or a small
  handful).

## Revising an existing spec

When behavior changes:
1. Read the existing spec.
2. Decide: is this a *clarification* (the spec was unclear, the new
   text says the same thing better) or a *change* (the behavior
   itself is different)?
3. Clarifications: edit in place; the spec's §12 Changelog row says
   what the earlier text claimed and why it missed.
4. Changes inside the same surface: amend the contract in place, bump the
   version, and write one §12 row: used to be X, now Y, when and why. A value
   the owner dictates is changed this way in one edit (`tiers.direct-change`).
5. A replacement, where most of the old behavior goes: copy the spec to a new
   identifier, mark the old one `superseded` with a link, and update what
   depended on it. New scope beside the old behavior is a new spec.

## Exit conditions

"Populated" means every section §0–§12 carries either content or an
explicit one-line `not applicable — <reason>`; a template placeholder
is neither.

- `docs/graph/specs/SPEC-NNNN-<slug>.md` exists, populated, status
  `draft` with product ✓ architect ✓ (tester ✓ where phase 4 ran,
  security ✓ where it reviewed) in §0, constraints reconciled (`specify.implementation-readiness`).
- Every §4 contract has a `Check` line; every `test` contract is in a
  §10 Covers cell; every §9 criterion maps to a slug or declared value
  that exists; every failure mode in §7 names its contract.
- §11 is empty, or every row's current assumption is a flagged
  assumption in grill.md §12.
- grill.md links the spec from §3 and §9.
- `python3 docs/graph/spec-lint.py` exits 0: the shape checks above,
  mechanically, for every spec on disk.


## What a spec states

A spec states behavior as an executable contract, exhaustive about
behavior. It says what the system does, not how: "User records persist
across restarts and are retrievable by ID" is a contract; "Stores the user
record in a Postgres table" is a design. Every contract carries its failure
modes (§7) and three real examples (§8), because a happy path alone is half
a spec and examples are the bridge from contract to test.

A record written after the work it governs says so. A spec written after the
code carries status `back-written`, so the team knows (a whole existing
system: `spec-author`). A plan-of-record entry written after its work says so
in its first line, lists the steps the work skipped (no spec, no RED first),
and names what stood in for the missing input (the commit, the issue). Neither
is dated to look prior: the next reader believes the order a date implies.
