## 8.9.0 — interface quality is part of the result; design latitude bounds scope, not quality (2026-12-03)

The owner decided on 2026-12-03 to rebuild the method's rules where they kept
user-facing interfaces at prototype quality. The owner's principle: "Minimize
complexity, not quality. Constrain scope, not creativity. Prescribe the
standard of the outcome, not the aesthetic." This release replaces and
clarifies existing rules. It adds no agent, no stage, no gate and no test
doctrine, and it prescribes no look. [ADR-0036](docs/decisions/adr-0036-interface-quality-is-required-completeness.md)
records the decision and the chain of rules that produced the problem.

### The result's quality is fixed before the work is sized

`method.minimum-sufficient-work` §5 now fixes the required result, its quality
included, before it sizes the smallest work: efficiency optimizes the path and
never redefines the outcome downward. In the precedence list, a
production-facing interface's required quality ranks with reliable completion,
and optional polish stays last. A new section of the node states that quality:
usable and visually coherent, with clear hierarchy, intentional typography and
composition, professional presentation, fidelity to the established or chosen
direction, and the responsiveness and feedback the platform calls for. A
minimal interface can meet it. A wireframe or prototype the owner asked for
owes no production design work, and without that request nothing is quietly
downgraded to one. Work stops at a coherent, professional interface that fits
its context, not at perfection.

### Design latitude bounds scope, not visual quality

`specify.design-latitude` keeps its three values and now says what they
govern: functional scope, architecture and structural expansion. `simple`
asks for the smallest solution, not a simplistic visual experience, and its
table row now says so in its own cells: the press and every ruling refuse a
functional, architectural or structural addition outside the adopted scope,
never a reversible visual decision inside it. Inside the
approved scope, reversible visual decisions (typography, color, layout,
spacing, component appearance, iconography, interaction feedback, motion,
visual identity and the like) belong to the designer and, where the design
leaves them open, to the implementer, with no owner approval, ADR or spec
amendment. A visual decision becomes a scope question only when it materially
changes functionality, navigation, security, accessibility, privacy, an
architectural boundary, a dependency, operating cost or a recorded owner
constraint. The grill press, the architect's ruling pass, the orchestrator's
brief and the implementer point at that one statement.

### The designer sets a direction, and routing reaches it

`ui-ux-designer` is rewritten as the authority on how the product looks, reads
and responds. For a new identity or a substantial redesign it decides the
visual concept before any component, from the product, its audience, purpose,
environment and any existing identity, which it inherits or deliberately
evolves (`ui-ux-designer.direction`). No visual treatment is required; rounded
cards, gradients, dark mode, animation and the rest are instruments. It never
invents an identity, a claim, a statistic, a testimonial or a capability to
fill a composition. A design spec opens with its direction, because a list of
tokens and states is not a visual design. It gains the routing trigger
"establish the visual direction for a new interface".

The orchestrator used to route the designer only for an "unclear interface",
so clear requirements skipped design entirely. It now routes a missing visual
direction to the designer too, and keeps styling inside an established design
with the implementer. The designer's "When to invoke" holds the paths:
original design or substantial redesign to the designer before
implementation, design-system extension and local styling to the implementer,
mechanical changes on their usual path, a requested prototype scaled down. An
original design spawn runs at high effort (`--kind visual-original`, a row in
`method.delegation-model-classes`). That is a policy change on the owner's
decision, not yet measured; every other designer spawn keeps its default.

### Product, implementer, reviewer and briefs

- `product` owns the desired experience: audience, usage context, density,
  clarity, tone, trust, friction, consistency with related experiences. An
  acceptance criterion may name an experiential property, proved by review of
  the render, with no numeric threshold for taste. A spec with no aesthetic
  criterion still owes the default quality. The first slice is small in scope,
  not in quality.
- The implementer realizes the intended design rather than a functional
  equivalent, settles the details it leaves open, and uses existing styling
  before any new dependency. It looks at the render where its tools allow,
  fixes what it sees before handback, and says so when nothing can render;
  reading the code is not visual verification. It gains the trigger "apply a
  local styling fix inside the established design".
- The reviewer gains an interface-quality group: an unrealized design, weak
  hierarchy, inconsistent spacing or components, placeholder presentation,
  responsive failures, unclear affordances, missing feedback. Severity follows
  the consequence, not taste. A choice between valid palettes is no finding,
  and the review judges the experience once, with no rounds of redesign. The
  "smallest change" check now targets machinery and complexity.
- A brief for interface work names its visual context by path: identity,
  related interfaces, design leaves, reusable components and tokens,
  direction, binding constraints, delegated decisions, acceptance evidence.
- In the joint pass, the designer works beside the architect in step 2 where
  consequential visual decisions are open, and a field or state the design
  needs that no contract exposes goes to the architect.

### A plan row can name its visual design

A §9 row may carry an optional `Visual design:` field naming its leaves under
`docs/graph/design/`. Their bytes join the row's design fingerprint, so a
material change to the agreed design holds the dependent work until the design
is recorded again. Styling the implementer settles in code inside that design
does not touch the leaf and holds nothing.

### What it costs in context

Word counts (`wc -w`, 8.8.1 against 8.9.0) of the shipped nodes this release
touches rose by 1 828 words, most of it in the designer (+494), the joint pass
(+312), the implementer (+232), the minimum-sufficient-work node (+176), the
reviewer (+158) and product (+140). A composed session prompt grew by 495
words for the designer, 382 for the implementer, 158 for the reviewer, 148 for
the devils-advocate, 140 for product and 16 for the orchestrator. The orchestrator stays almost flat because it now composes only
§5 of `method.minimum-sufficient-work`, and two of its sentences that restated
nodes composed beside them became pointers. The always-loaded surface on
Claude Code and opencode moved from 66 813 to 67 027 bytes, inside the
recorded exemption of 67 065.

### What is measured and what is not

The changes are traced in the text: each rule that pushed interface work
downward now points at one statement that does not. Whether plants ship
better interfaces is not measured. No old-versus-new rendered comparison was
run, and no trial compared designer effort levels.

### Installing and updating

A plant adopts 8.9.0 through the normal install or update. The changes are
node text, routing triggers and one optional plan field, so nothing needs
converting. The design README template is placed only where a plant has none,
so an existing plant keeps its own; the direction a design spec opens with
reaches it through the designer's node. Project-owned visual identities, design leaves and overrides are
untouched, and nothing in this release asks for a redesign of an existing
interface.

### Specs and tests

SPEC-0005 0.28 holds the `Visual design:` field with three contracts in
`tests/test-cycle.sh`. The route corpus `agents/_routes.golden.tsv` gains four
rows: one contract row each for the new designer and implementer triggers, and
two adversarial rows. A new interface with clear requirements and no chosen
look goes to the designer, and a contained styling fix goes to the
implementer. No existing row changed.
