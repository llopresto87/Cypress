<!--
Template: prompts/investigation-brief.md
Used: when delegating a read-only investigation of a subsystem to a
sub-agent, to gather facts for a spec, a graph node, or a plan.
Model class: sonnet (the investigation class; read-only evidence).
Fill the {{PLACEHOLDERS}} and hand the body to the sub-agent.
Discipline: agents/00-orchestrator.md (delegation), skills/knowledge-graph.
-->

# Investigation brief — {{subsystem or area}}

Investigate {{subsystem / repo / path}} and report **facts only**, read-only,
for the purpose of {{authoring a node / writing a spec / planning a change}}.

## Rules (state these to the sub-agent verbatim)

- **Execute the graph first; these blocks are your routing.**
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

- **You are a read-only leaf.** At an out-of-domain boundary you ONLY
  recommend the next specialist; the work stays with them.
- **Sample the load-bearing files.** Start from {{which manifests, entry
  points, config files to prioritize}}, and confirm a path with
  `ls`/`grep` before you open it; the graph gives you your bearings, so
  reading in bulk only spends budget.
- **Report facts with evidence.** Every claim carries a concrete file
  path (and line where it matters) and an exact value (version, port,
  name) — not a paraphrase.
- **Name the gap instead of guessing.** Write "not recorded" for a fact
  you could not establish, and "none found" for an absence you checked,
  with what you searched. Accuracy matters more than completeness: a gap
  you name is useful (the no-fabrication rule is GRAPH DISCIPLINE 4,
  above).
- **If what this brief assumes exists does not, say so and stop.** A
  brief that asks you to restore something from history, or to find
  where something is set, assumes that it exists or once did. When the
  search shows it does not, or never did, report that result with what
  you searched (every branch, deleted and renamed paths, a content
  search over history) and stop. Hand back the negative result itself:
  an invention in its place reads like a recovery.
- **Read-only.** Use commands that only inspect (`ls`, `grep`, `wc`,
  `git log`, reading files); anything that changes state, in files, Git
  or elsewhere, is outside this brief.
- Be terse. Bullets and tables. This feeds a system prompt / a node, so
  precision beats prose.

## Report these, concretely

1. {{Structure: layout, main abstractions, conventions — naming, error
   handling, layering.}}
2. {{Versions / pins / config that other work depends on.}}
3. {{External edges: what it calls, what calls it, over what protocol.}}
4. {{Data it owns: entities/tables/documents, constraints, enums.}}
5. {{Tests, gates, CI — what exists and what is absent.}}
6. {{Anything surprising or non-standard a maintainer must know.}}

## Return

A structured, terse report. Cite paths. Flag every "not recorded" and
"none found". End
with anything you deliberately omitted for length, so the caller can
ask for it.
