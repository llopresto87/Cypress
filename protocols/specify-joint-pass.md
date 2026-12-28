---
name: specify-joint-pass
description: Write the spec and the plan in one joint specify-and-grill pass, held to a design latitude (creative, balanced or simple) the session classifies and records in the plan, asking the owner only in doubt; the latitude bounds functional scope and structure, never the quality a required interface owes. Use when a change needs both a new spec and a new plan-of-record, or when the design latitude must be classified or checked.
id: protocol.specify-joint-pass
tier: 2
kind: protocol
origin: seed
title: specify joint pass — one specify-and-grill pass, held to a design latitude classified like a tier
owns:
  - specify.joint-pass
  - specify.design-latitude
  - specify.implementation-readiness
  - specify.build-sheet
requires:
peers:
  - protocol.specify
  - protocol.grill
load_when:
  - "write the spec and the plan together, joint specify and grill pass"
  - "design latitude, creative balanced or simple, how much design freedom"
  - "out of scope under simple, the owner did not ask for it"
  - "may the designer or implementer choose colors, typography and layout without approval"
prevents: A design that drifts past what the owner wanted because nobody asked how much freedom it had, a scope guard misread as a ban on visual quality, and specialists spawned twice over for a spec and a plan they could have written in one visit.
est_tokens: 2022
---

# Protocol: specify joint pass

Use this when a change needs a spec and a plan-of-record and neither
exists yet. `specify` and `grill` each run as a phased pass of their
own; here they run as one, and each specialist writes its spec part and
its plan part in the same spawn. Before any of it, the session
classifies how much design latitude the change has, and every later
step is held to it.

## Design latitude (`specify.design-latitude`)

| Value | Means | Held how |
|---|---|---|
| `creative` | the design may propose new structure, concepts or scope, each surfaced as a decision | the press checks each proposal is recorded as a decision the owner can refuse |
| `balanced` | new structure where the change needs it; no new concepts the goal did not ask for | the press checks every new concept traces to the goal |
| `simple` | the smallest functional scope, architecture and structure that meet the goal; no new gates, kinds, agents or renamed concepts; when unsure whether a function or structure is in scope, it is not | the press and every ruling refuse a functional, architectural or structural addition outside the adopted scope and send it to the question file; neither refuses a reversible visual decision inside that scope |

The latitude bounds functional scope, architecture and structural
expansion: what the change does and what it adds. It does not bound the
quality a required interface owes (`engineering-posture.minimum-sufficient-work`):
`simple` authorizes the smallest solution, not a simplistic visual
experience. Inside the approved scope, reversible visual decisions
(typography, color, composition, hierarchy, spacing, layout and
responsive behavior, component appearance, surface treatment,
iconography, decorative elements, interaction feedback, motion where it
helps and the platform permits it, visual identity) belong to
`ui-ux-designer` and, where the design leaves them open, to the
implementer. They need no owner approval, ADR or spec amendment. A
visual decision is a scope question, handled as the table says, only
when it materially changes functionality, navigation semantics,
security, accessibility, privacy, an architectural boundary, a
dependency commitment, operating cost or a recorded owner constraint.

The session classifies the latitude the way it classifies a tier: from
the request, its tone and what the work is trying to accomplish. It
states the value out loud with the reason, in step 0 below, or in
`specify`'s phase 0 when `specify` runs alone. Only when the request
leaves the value in doubt does it ask the owner, once, at the start of
the spec definition, and use the owner's own words. The value is
recorded as a row of the plan's §6 (Decisions Made) whose first cell
begins `Design latitude:`, with the session's reason or the owner's
quote as evidence, and the date.

Judgment checks the recorded value at three points: the
press (`grill.press`), each ruling pass (`delegation.question-file` in
`docs/graph/method/delegation-cycle-economy.md`), and every brief, which
quotes the row. Anything outside the latitude goes to the batch's
question file instead of into the build; under `simple` the ruling refuses
it, and ONLY the owner can widen the scope. Judgment alone has let a
recorded latitude slip, so a count is a cheap tripwire beside it, never in
its place: per open spec, count contract headings and increments against
whatever per-latitude limits the plant records; with none recorded, report
the counts. A spec with no `Design
latitude:` row is reported, not passed; an overrun goes to the question
file as a warning, not a fault.

## The joint pass (`specify.joint-pass`)

The table is the spawn order (`delegation.sequencing`), as in
`specify.flow` and `grill.flow`.

| Step | Owner | Writes | Needs | Parallel with |
|---|---|---|---|---|
| 0 | session | the design-latitude classification; spec §0 to §2; plan §0, §2 to §4, §1 | — | `research-scout` for missing library pages (plan §5) |
| 1 | `product` | spec §3 | 0 | the scouts |
| 2 | `architect` ∥ `ui-ux-designer` where consequential visual or interaction decisions are open | architect: spec §4 to §8 and §10; plan §5 synthesis, §6 to §10 with effort labels, phases and the batch plan; designer: the design leaf under `docs/graph/design/` (`ui-ux-designer.design-spec`) | 1, the scouts | each other |
| 3 | `product` (spec §9) ∥ `tester` (challenge evidence and §10 for test-kind, trust-path and legacy specs) ∥ `security` where the surface is sensitive (spec §5, §7; plan §11) ∥ `reliability` (plan §11) | as named | 2 | each other |
| 4 | `devils-advocate` for `one-way` and `expensive` decisions and the top risk | beside the plan's §6 and §11, and the challenge of the load-bearing design assumptions and the reachable failure paths (`specify.implementation-readiness`) | 3 | — |
| 5 | session | spec §11, §12 and sign-offs; plan §12 to §15; the contributions reconciled (`specify.implementation-readiness`) | 4 | — |

Section ownership does not change: each section has the owner
`specify.flow` or `grill.flow` gives it. A testability failure in step 3
goes to a fresh architect spawn as a `protocol.recover` attempt, as it does in
`specify`. When only one document is being written, the separate phase
tables in `specify.flow` and `grill.flow` still apply. The effort labels
and phases step 2 writes are `delegation.effort-scale`
(`docs/graph/method/delegation-cycle-economy.md`).

## Implementation readiness (`specify.implementation-readiness`)

Before the spec is signed and the plan is pressed, the specialists'
constraints are reconciled into what owns them: the contracts, the design, the
plan and the evidence. The architect traces each consequential path, normal and
adverse, through the callers that actually reach it, the authority over its
state, its effects and its recovery, and names the invariant, where it is
enforced and which work owns it. A design leaf is reconciled with the contracts
like any other contribution: a field, state or endpoint the design needs that
no contract exposes goes to the architect as a contract or an open question.
Someone other than the author then challenges the consequential mechanisms and
assumptions before any work is dispatched.
That is the existing press or another competent non-author, never an extra
spawn added for the purpose. A refutation goes back to the decision that owns
it, and only the approvals it changes are taken again. Work that depends on an
open consequential question waits; the rest goes on. Contained, deterministic
work needs only its cause, its boundary and its evidence.

Before whole-spec dispatch, after closing design, freeze the §9 scope in a fresh unit with
`python3 docs/graph/cycle.py start-spec SPEC-NNNN --unit U --approval REF --gate COMMAND`.
Cite the existing authorization. Check sign-offs and command. Each §4 contract needs a
governed GREEN. Use `--exclude N=REASON` only for superseded historical rows with no
active dependent or lost coverage. Preserve the original scope on replanning.

A new plan carries `Design readiness: from 1` and `Build sheets: from 1` in §0.
At the next planning pass add missing floors from the first new or reopened row N.
Check graft's proposed boundary against earlier reopened or lettered rows. Keep
prior obligations. Each active row has one phase (`RED`, `GREEN` or `prose`).
Split mixed work by dependency. From N, each RED and GREEN in §9 carries
`Design: routine — <basis>` or `Design: consequential — <basis>`, the basis
naming the decisions, paths and evidence it rests on. An increment labelled
medium-hard or hard, one on a trust path and concurrent work are
consequential; the rest are classified by how uncertain they are and what a
mistake would cost.

At the press the session records the reconciled design:
`cycle.py record-design N [N ...] --unit U --evidence REF [--challenge REF]`,
with `--challenge` required for consequential work. The record binds the
decision to a fingerprint of the row, the plan's shared design sections and the
spec contracts it cites. A row that realizes an agreed visual or interaction
design names its governing leaves in an optional
`Visual design: docs/graph/design/<file>.md[, ...]` field, and their bytes join
the fingerprint. When any of those changes, `cycle.py` and `brief.py`
hold the dependent work until the decision is recorded again. A material change
to the agreed visual or interaction design is a design change and re-opens only
the decisions that depend on it; routine reversible styling the implementer
settles inside that design (`specify.design-latitude`) is not, and leaves the
leaf alone. Ticking an
acceptance criterion, a run's result or a status change is progress, not a
design change, and does not invalidate it. The fingerprint records that a
judgment was made, not that it is right. No new gate, approval stage or test
is owed by this rule, apart from the build sheet below, which a plan takes on
with its own floor.

**The build sheet** (`specify.build-sheet`). A plan whose §0 carries
`Build sheets: from N` (a new plan carries `from 1`) owes, from N, a completed
sheet for every consequential row and every RED/GREEN pair whose test an
independent tester writes (`cycle.py` reads that from the one test-owner
determination, `tiers.execution-paths`); a routine or contained row owes none,
and a merged or no-test pair owes none for having a RED row and a GREEN row. The sheet stores only authored material,
the interfaces the spec or §6 fixes; each shared value with its owner and its
class (fixed by the contract, so the test pins it from the spec's §8 cases;
free, so the test asserts the behavior it drives; external, citing its
authority; or iteration-only); a pointer to the §6 row or ADR that holds each
decision, never the decision itself; for a user-facing interface, a `visual:`
reference to a design leaf the row names; and the reviewer checklist items that
apply, written as checks. A section that does not apply says `n/a — <why>`;
nothing is invented to fill it. The contract text, the change map (callers,
consumers, covering tests), the evidence and the gate are printed at brief time
by `cycle.py sheet N --unit U` and never stored. The architect spawn before a cycle's REDs completes that cycle's sheets
(`cycle.py sheet N --unit U --init` writes the skeleton), answering every open
question in its home; an `open:` line, an empty or placeholder section, an unclassified shared
value, or a decision that resolves to no §6 row or filed ADR holds the
increment and refuses `record-design`. The authored part joins the design
fingerprint, and a design-v1 digest, which never hashed a sheet, no longer
authorizes a row that owes or holds one. The tool checks form and resolution;
the architect judges that the design is right. On the first dispatch of one
ready GREEN that owes a sheet, the lead can point the implementer to a settled
boundary before editing. When conditions must coincide, name the §10 case
and preserve their conjunction in one Acceptance check (`brief.py --first-case N`, the Nth Acceptance bullet).
Open questions go to `delegation.question-file`.

## Neighbours

- `protocol.specify`: load when only the spec is being written, or a
  spec is being revised.
- `protocol.grill`: load when only the plan is being written or
  revised, or the plan is being pressed.
