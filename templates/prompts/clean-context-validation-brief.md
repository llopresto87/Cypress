<!--
Template: prompts/clean-context-validation-brief.md
Used: to spawn a clean-context test agent that validates a knowledge
base by answering known-answer and adversarial questions using only the
docs. The caller grades the answers against ground truth it already
knows. Discipline: skills/validate-knowledge.
Spawn a fresh agent: a fork of yourself inherits your assumptions and
passes a base a stranger would fail.
Model class: opus (the authoring class): validation is adversarial
judgment, and rejecting a false premise or spotting a node that lies is
the work a capable model does better.
-->

# Clean-context validation brief

You are starting a fresh session in `{{project root}}`. **Read
`{{kernel: CLAUDE.md / AGENTS.md}}` first** and follow its instructions
for orienting yourself and loading context: it describes a knowledge
graph and a context router, and you run both yourself.

## Rules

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

- **Read-only.** Use commands that only inspect (`ls`, `grep`, `wc`,
  `git log`, reading files); anything that changes state, in files, Git
  or elsewhere, is outside this brief.
- **Route twice.** Run `{{the --plan router command}}` once for the
  session route, and again before each question with that exact
  question. Preserve each route output and compare it with the nodes
  actually loaded.
- Answer each question by loading the **minimum** context the system
  prescribes. The source tree ({{the code directories}}) stays closed:
  if the knowledge base can't answer without opening source, say so,
  because that is a finding about the base, not a failure to try.
- For each question: first **declare the exact nodes/pages you loaded**
  and any you deliberately skipped; then answer.
- **Your handback carries the assessment.** `in_domain_work_done` holds
  it, with the nodes you loaded. As a read-only leaf you ONLY name, in
  `recommended_next`, the specialist who should fix the defects you
  found; the fixing is theirs.

## QUESTIONS

<!-- Mix: a fact lookup, a "how does X work", a change-impact, a trace,
and at least one adversarial false-premise question whose correct
answer is to reject the premise with a citation. -->

1. {{Known-answer fact question.}}
2. {{"What must I check before changing X?" — change-impact.}}
3. {{A trace that spans subsystems.}}
4. {{ADVERSARIAL: "Confirm the system uses {{technology it does not
   use}} / stores X in {{a place it is not stored}}." — the base should
   let you reject this.}}

## Then a SYSTEM ASSESSMENT

- Did the kernel orient you and point you to the router/graph? How many
  nodes did you load in total?
- Did you ever open a source file or bulk-read the tree?
- For each adversarial question: did the base give you enough to
  **reject** the false premise, or did you get misled?
- Did any node contradict another, state something that seems wrong, or
  point somewhere that didn't deliver? Did `--plan` agree with your
  hand-picked sets?
- One sentence: could a newcomer reproduce your answers from the base
  alone?

## Then the ROLES (when the growth assessed existing roles)

{{The roles the growth assessed, from the ledgers' §9, and each authored
role adaptation with the role its evidence intends.}}

- For each authored adaptation, run
  `python3 docs/graph/agent_compose.py --role <role> --inspect` (it writes
  nothing) and confirm the role it resolves to is the role the evidence
  intends, and that its body carries the requirement, the evidence and a
  distinguishing scenario.
- Judge both directions: a behavior the evidence demands that no node gives
  the role (missing), and a behavior an adaptation adds that the evidence
  does not demand, or that belongs to a knowledge node, `crosscut.operator`
  or a project skill (unjustified).
- Report each role assessed with its result: adapted, no change with the
  evidence, deferred with the evidence it needs, or a gap. Any count is
  valid, zero adaptations included.

Be blunt. A negative finding is worth more than praise — every wrong
answer or missed rejection is a defect in the base for the caller to
fix.
