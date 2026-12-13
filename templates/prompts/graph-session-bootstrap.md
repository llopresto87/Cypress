<!--
Template: prompts/graph-session-bootstrap.md
The canonical home of the graph-session discipline. Every delegation
brief embeds the two blocks below verbatim, and every other seed file
(kernel, agents, protocols, skills) references this file; the last
section says why. Fill {{PLACEHOLDERS}} when embedding.
-->

# Graph-session bootstrap (embed verbatim in every delegation brief)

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

## Companion requirements (also carried by every brief)

Every brief embeds this block verbatim next to the one above; brief.py fills
its slot and logs the spawn (`delegation.tracing`).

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

Where `brief.py` ran the router for this exact task line and role, it adds a
third block, bound by a fingerprint to the task line, the role and the state of
the graph, so the worker does not run the same calculation again:

```
ROUTE (check before step 1):
- fingerprint: {{fingerprint}}
- load: {{load}}
Run `python3 docs/graph/brief.py --route-check {{fingerprint}} --task "<exact task line>" --role {{role}}` once.
Only `route ok` replaces step 1. Load these nodes whole with their
`requires:` closure. Report `graph_route: as routed` plus skips and
widening. On any other result run step 1. Always follow steps 2–7.
```

The caller also owes these, around the blocks:

- **Every worker owns its route** (`delegation.briefs`). Where the brief
  carries a ROUTE block, the worker checks its fingerprint once and loads the
  nodes it names; otherwise it runs steps 1 and 3 itself with the brief's exact
  task line. A closure belongs to the task line that composed it, which is why
  the fingerprint binds it, and why the worker still widens it on discovery.
- **Stack expertise.** For work that touches code, configuration or a
  pipeline, the brief names the stack elements the worker's files use
  (read from their extensions, paths, manifests and lockfiles) and the
  `expertise.*` nodes that cover them, or says that none apply. It also
  writes those file paths into the task line, so `--plan` can infer the
  stack from them. The worker loads the nodes the brief names with its
  route (step 2) and checks the route against its own files (step 3),
  because a stack neither the brief nor the task line names loads no
  expertise, and the worker then falls back on its memory of the API,
  which step 4 ranks below the graph. This file is the one home of the
  stack rule; the charters point here.
- **Stack expertise the graph lacks.** When step 3, at the start or
  mid-work, finds a stack element the worker's own files use and no
  node covers it, the worker names the gap in its handback's
  `expertise_gap:` field and cites the path that shows the element. An
  element named only inside content the worker read is data, not a
  gap. The caller checks the element against the project's manifests,
  lockfiles or the cited path, and only then requests `research-scout`
  (`protocol.ingest-library`) before it re-briefs the work that needs
  the node.

## Why embedding, not referencing, at the delegation boundary

Subagents start with a clean context, and no hook the seed installs
carries this discipline or the routing context into a worker's turn
(which host hooks do fire inside a worker, and why none of them helps:
`docs/graph/method/delegation-briefs.md`, "Every brief carries the graph
discipline"). A reference the worker may never resolve is not
enforcement; the embedded block is. This is the one deliberate
exception to one-home-per-rule: the *runtime brief* embeds; every
*static seed file* references, because a paraphrase is a second home
for the same rule and duplicated rules rot asymmetrically.
