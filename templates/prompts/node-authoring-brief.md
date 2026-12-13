<!--
Template: prompts/node-authoring-brief.md
Used: when delegating authoring of one or more knowledge-graph nodes
(or wiki pages) to a capable sub-agent, with the linter's rules stated
as constraints so the output passes on the first try.
Model class: opus (the authoring class): node authoring is judgment
work, and a mechanical fill-in produces a node that lies.
Discipline: skills/knowledge-graph, templates/knowledge-graph/_schema.md.
-->

# Node-authoring brief — {{which nodes}}

Write {{N}} knowledge-graph node file(s) for {{project}}. Read
`docs/graph/_schema.md` first for the contract, and {{an existing node}}
as a style exemplar. Execute the graph first; these blocks are your
routing.
<!-- canonical blocks from docs/graph/templates/prompts/graph-session-bootstrap.md;
     tests/seed-lint.py holds them byte-identical, so edit them there -->

```
GRAPH DISCIPLINE — execute before reading any source:
1. Run: python3 docs/graph/graph-lint.py --plan "{{exact delegated task}}" --role {{role}}
   Report it in `graph_route:` as ids, never the router's output.
2. Load ONLY the reported nodes plus their `requires:` closure.
   Everything else a loaded node lists (leaves, children, links,
   neighbours) is a menu: open an item only when its one-line
   "load when" serves your task, and list the rest as skipped.
3. Before source reads, check route coverage for the area and stack
   (extensions, paths, manifests, lockfiles). For each missing owner,
   `expertise.*` or `libraries/` page, run `--plan "<element>"` and load
   results. Report loads, skips and widening with reasons.
4. Link to the owning node. Use recorded facts over memory without
   re-deriving them. Verify code facts you rely on against source unless
   the brief's code anchor says unchanged. Never invent missing facts.
5. Read specs once per scope with the brief's slice command or, if absent,
   `python3 docs/graph/spec-lint.py --slice --refs SLUG...`. Read only
   cited §6/§7 sections, fetching missing ranges. Recheck after changes
   or context loss. Stop when verified. Return only what the parent needs.
6. Protect shared git state. No stash, checkout, restore, reset or clean.
   Copy files or use `git show HEAD:<path>` for the wave baseline.
7. No graph nodes yet? Report the failed probe and stay in briefed paths.
```

```
COMPANION:
- Routed by: {{the protocol phase, the agent-lint --route line and band,
  or the override rationale}}. Logged with spawn_id, role and effort.
  LOW/NONE requires the gap in `out_of_domain_needed`. At a boundary
  name the specialist in `recommended_next`.
- Return HANDBACK from `status:`. On clean completion omit empty gap,
  tool and skill fields per handback-payload.md. Keep all caveats.
  Past the soft target write and name the overflow note as you work.
```

If you can delegate (for example, spawning `research-scout` to refresh a
source), spawn only from your `delegates_to` allowlist within your depth
cap; outside it, hand back.

Write: {{list the exact file paths; each filename is the id plus `.md`}}.

## Linted rules (a violation fails the build)

1. Frontmatter is the tiny YAML subset: `key: scalar`, or `key:` then
   two-space-indented `  - item` lines. That subset is house style for
   an authored node; the reader also accepts two exceptions, an agent
   node's inline `tools: [a, b]` list and the router's one-level
   `plant:` block, and rejects any other YAML shape.
2. Required keys (the linter checks presence, not order): `id`, `tier`,
   `kind`, `title`, `owns`, `requires`, `load_when`, `est_tokens`.
   `tier: 2`. `repo`, `peers`, `composes`, `libraries`, and `artifacts`
   are optional keys the linter validates only when they are present;
   listing them in the order above is house style, not a gate.
3. **Versions live in `docs/graph/libraries/`**: the body links there,
   and the linter rejects a version number outside inline or fenced
   code.
4. `owns:` fact-keys are prefixed with the node's short name and are
   unique across the whole graph.
5. `requires:` only ids from {{the allowed set}} — minimal (2–4).
   `peers:` only ids from {{the allowed set}}. `composes:` only on an
   `expertise` node and only toward `expertise` nodes — the parent lists
   its specialisations, and each child `requires:` that parent back.
6. Body: the linter hard-fails only above 170 lines — aim for ~150. The
   section order is house style, not a linted rule: "What this is" (2–3
   sentences), "What you must know", "Sharp edges", "Where the code is",
   "Neighbours" (one line per peer: why + when to cross).
7. `est_tokens` ≈ 1.35 × body word count — honest; the linter fails if
   off by >2×.
8. Every `artifacts:` path is relative to `docs/graph/`, resolves there,
   and points to source-backed depth owned by this node.
9. A role adaptation (a node carrying `adapts:`) meets
   `docs/graph/_schema.md` "Role adaptations" (rule 22): it lives in
   `docs/graph/method/`, binds one existing agent, keeps `requires:` empty,
   and is reached by its binding alone.

## FACTS (verbatim: the complete set you write from)

{{Paste the investigation facts for each node here. If a fact is not
supplied, the node says "not recorded".}}

## Return

The file paths written, and any fact you deliberately omitted for
length. Then confirm the linter passes (or report what it flags).
