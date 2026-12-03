---
status: accepted
status_date: 2026-12-03
owner: seed steward
---

# ADR-0036: interface quality is required completeness; design latitude bounds scope, not visual quality

## Status

`accepted`. Recorded 2026-12-03 from the owner's instruction of that day to
reconstruct the shipped method so it stops suppressing the visual and
experiential quality of user-facing interfaces. The owner's principle:
"Minimize complexity, not quality. Constrain scope, not creativity. Prescribe
the standard of the outcome, not the aesthetic." This record transcribes the
decision and does not re-open it. The scope is the doctrine the seed ships into
a plant; the seed's own gate changes only where a shipped node changed and its
existing check had to follow.

## Date

2026-12-03

## Context

No shipped rule asked for a poor interface. Several rules, each sound for code,
reached interface work and pointed it downward together:

- `method.minimum-sufficient-work` §5 ranked "polish" last and named no
  interface quality anywhere above it, so the quality a production interface
  owes read as polish, the first thing efficiency strips.
- `specify.design-latitude` `simple` said "the smallest design that meets the
  goal; when unsure whether something is in scope, it is not", and "the press
  and every ruling refuse anything outside the adopted scope". Nothing said the
  latitude was about functional scope, so a ruling could refuse typography,
  layout or color as out of scope. The implementer's "settle a reversible
  detail yourself inside design latitude", the grill press, the architect's
  ruling pass and the orchestrator's brief item 9 all inherited that reading.
- The orchestrator routed `ui-ux-designer` only for an "unclear interface".
  A request with clear functional requirements therefore went straight to the
  implementer, and nobody decided the visual direction.
- The designer's charter defined a design spec as flows, states, components,
  tokens and accessibility notes, and pointed its "design-craft depth (minimal
  sufficient change)" at `method.design-posture`, a node about code structure.
  A token list passed for a visual design.
- The reviewer read "a style preference is at most a nit" and "smallest change
  that satisfies the spec" with no line on interface quality, so a working but
  visibly inferior interface had no finding to carry it.
- The implementer's "Minimum governs the behavior you add" said nothing about
  the interface, and nothing asked it to look at the rendered result.

## Decision

The owner decided on 2026-12-03 that:

- **The required result is fixed before the smallest work is sized.**
  Efficiency optimizes the path and never redefines the outcome downward
  (`method.minimum-sufficient-work` §5).
- **A production-facing interface's required quality is completeness, not
  polish.** It is usable and visually coherent, with clear hierarchy,
  intentional typography and composition, professional presentation, fidelity
  to the established or selected direction, and fitting responsiveness and
  interaction feedback. It ranks with reliable completion; optional polish
  stays last. A minimal interface can meet it; a prototype the owner asked for
  owes no production design work; without that request nothing is silently
  downgraded. The stopping point is a coherent, professionally designed
  interface that fits its context, not perfection (`method.minimum-sufficient-work`,
  Required interface quality).
- **Design latitude bounds functional scope, architecture and structural
  expansion only.** `simple` authorizes the smallest solution, not a simplistic
  visual experience. Inside the approved scope, reversible visual decisions
  belong to the designer and, where the design leaves them open, to the
  implementer, with no owner approval, ADR or spec amendment. A visual decision
  is escalated only when it materially changes functionality, navigation
  semantics, security, accessibility, privacy, an architectural boundary, a
  dependency commitment, operating cost or a recorded owner constraint
  (`specify.design-latitude`, the one statement every citing node points to).
- **The standard is of the outcome, never an aesthetic.** No visual treatment is
  required; each is an instrument. The direction comes from the product, its
  audience, purpose, environment and any existing identity, which is inherited
  or deliberately evolved; nothing is invented to fill a composition
  (`ui-ux-designer.direction`).
- **Interface work routes by design uncertainty, not file count.** An original
  visual design or a substantial redesign goes to `ui-ux-designer`, resolved
  before implementation; an extension of an established system, a local
  styling refinement and a mechanical change stay with the implementer; a
  prototype the owner asked for is scaled down. The designer's
  `visual-original` spawn runs at high effort, a policy change not yet
  measured; every other spawn keeps its default.
- **Each role carries its part by pointer.** `product` owns the desired
  experience and may state experiential acceptance criteria without numeric
  taste thresholds. The designer joins step 2 of the joint pass where
  consequential visual decisions are open. The implementer realizes the
  intended design, looks at the render where it can and says so where it
  cannot. The reviewer holds interface quality as a reviewable property whose
  severity follows consequence, not taste. A brief for interface work names its
  visual context by path. A plan row may name its governing design leaves in an
  optional `Visual design:` field, whose bytes join the row's design
  fingerprint.

## Consequences

- The causal chain above is cut at each link, and each rule has one home: the
  quality floor in `method.minimum-sufficient-work`, the latitude boundary in
  `specify.design-latitude`, the direction in `ui-ux-designer.direction`.
- Evidence-first is unchanged. `test-first.proportionate-checks` already
  sends a presentation change to the rendered output, inspected; nothing here
  adds a screenshot test, a pixel diff, an aesthetic score or a test of styling
  values, and `protocol.verify`'s render rule stays the evidence home.
- Instruction growth was paid for on the always-loaded surface. The
  orchestrator now composes `method.minimum-sufficient-work` §5 only, and two
  orchestrator sentences that restated nodes composed beside them were cut to
  pointers. The Claude Code and opencode surface moved from 66 813 to 67 027
  bytes, inside the recorded exemption of 67 065.
- Risk: more interface work goes to the designer at high effort. The routing
  rule names the paths that stay with the implementer, and a golden row holds a
  contained styling fix away from the designer.
- Whether rendered interfaces improve is not measured here. No old-versus-new
  rendered comparison was run.

## Alternatives considered

- A separate UI/UX methodology or creativity section: rejected. It would be a
  second home beside the rules that caused the problem, and the owner asked
  for reconstruction, not addition.
- A second classification procedure for visual latitude: rejected. One
  latitude, scoped to functional and structural expansion, says the same with
  no new step.
- A mandatory screenshot-regression or visual-review gate: rejected. The
  existing evidence rules already route a presentation change to an inspected
  render, and a gate would bind every plant to one tooling choice.
- Raising the orchestrator's eager-surface exemption to fit the new text:
  rejected. The exemption may only shrink, so the surface was reduced instead.

## Reversibility

Reversible. Every change is node text, routing triggers and golden rows, one
role-and-kind row in `method.delegation-model-classes`, and one optional plan
field. A plant's own records, design leaves and visual identity are untouched.
