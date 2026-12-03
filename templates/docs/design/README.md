# Design

Implementable interface/interaction design specs, authored by
`ui-ux-designer`, each mapping to a spec's §3 (user-facing behavior)
and §9 (acceptance criteria).

- `<feature>.md` — one design spec per deliverable. It opens with a
  short **Direction** part: the impression and character the interface
  aims for, its composition, how typography, color, spacing, density
  and surfaces work together, which interaction it puts first, and the
  existing identity it inherits or evolves (or a link to the leaf that
  holds the direction, and how this deliverable applies it). Then:
  screen flows, interaction states (loading/empty/error/success),
  components and design tokens used, visual hierarchy, and
  accessibility implementation notes (the floor itself is owned by
  `product`). A rendered reference is optional and sits beside the
  leaf; no mockup or moodboard is required.
- `tokens.md` — the project's design-token and component-system
  reference, kept current as specs extend it.

A plan row that realizes a leaf names it in its `Visual design:` field
(`specify.implementation-readiness`).

A leaf here carrying node frontmatter is never routed: graph lint scans
only the node and machinery directories. A leaf is reached through an
`artifacts:` edge from its owning node, so add that edge when you add the
leaf.
