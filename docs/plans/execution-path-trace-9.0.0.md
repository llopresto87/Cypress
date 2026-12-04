<!-- The path trace behind increment 31 of `docs/plans/grill-8.5.1-follow-ups.md` (ADR-0037). Read from the doctrine and the tools at the 8.9.0 tag and at 9.0.0; nothing here was measured. -->

# What each kind of task pays for, 8.9.0 against 9.0.0

Each row reads the path a task takes through the method from the nodes that
govern it: the tier (`method.tiers`), the delegation and close-out rules, and
the tools. It names the model invocations and the repeated mechanical work, not
tokens: the token and time figures come from the trials in
`docs/plans/owner-decisions-9.0.0-execution-economy.md`, and none exists yet.
"Route" is a `graph-lint.py --plan` run plus the report of its ids; "close-out"
is the canonize step.

| Task | 8.9.0 path | 9.0.0 path | What changed, and what stayed |
|---|---|---|---|
| Read-only question (T0) | session routes, reads, answers; no spawn | same | nothing: T0 was already lean |
| Mechanical edit, no behavior (T1) | session edits, one gate, compact delivery | same | nothing |
| Contained bug fix (T2 contained) | implementer (merged path) or tester + implementer; reviewer; librarian close-out; every worker re-runs the route the brief composer could have run | implementer (merged) or tester + implementer; reviewer; close-out by its probes, often no librarian; workers check a route fingerprint instead of re-routing | the librarian spawn and the repeated route, when the probes clear; reproduction, review and why-record stay |
| Contained non-defect change (T2 contained) | no fitting path: a RED had to be manufactured, or the change went to T3 | state read, target, check run after; same workers as a fix | a legitimate path where there was none; no new spawn |
| Declarative one-file change (T2 contained) | implementer spawn with a light brief; reviewer; librarian | the session edits and logs `--direct`; reviewer; probes decide the close-out | the implementer spawn and, often, the librarian; the run, the why-record and the review stay |
| Behavior-preserving refactor (T2 covered) | implementer; reviewer; librarian; batch-tip run repeats the implementer's gate | same workers; the session and, on a unit with recorded evidence, the worker skip a repeated check on identical inputs | a repeated suite run, when nothing changed between the two; review stays |
| Covered spec increment (T2 covered) | tester RED, implementer GREEN, reviewer, librarian; a verdict in §6/§11 held every governed increment | same; a could-not-refute verdict or a date no longer holds anything, a refuted one still does; `cycle.py --next` prints the next spawn's parameters | reconciliation rounds after unrelated plan progress; the lead's turn spent translating the cycle report into a brief |
| New user-facing feature (T3) | full funnel; librarian | full funnel; close-out by probes, specialist when the work left knowledge | the per-spawn route, the per-spawn token call, and the routing turns; the funnel stays |
| Original visual interface (T3) | designer at high effort, full funnel | same | nothing in the design path, on purpose (ADR-0036) |
| Consequential architecture (T3) | architect, devil's advocate, full funnel | same | nothing in the judgment path |
| Security-sensitive change (T3, trust path) | reviewer then security pass; trust-path review on the authoring class | same; a trust-path recheck keeps the authoring class although the recheck row moved; reuse never stands in for the pass | nothing that weakens assurance |
| Correction after a blocking review | fresh implementer for the fix; light reviewer recheck on the authoring class | the implementer that wrote the diff may continue (continuation case 3); the recheck runs on the investigation class off trust paths | a context rebuild for the fix, and recheck cost; both unmeasured and owner-decided |

## Repeated work the trace found, and where it went

- **The route was computed twice** for every spawn: once when the caller chose
  the specialist, once by the worker's bootstrap. The brief now carries it,
  bound to the task line, role and graph state.
- **Token usage cost a model turn per spawn.** One call now records a run.
- **The close-out always spawned a librarian**, even when every check came back
  empty. Five mechanical probes now decide.
- **A plan verdict invalidated unrelated increments.** The digest now reads past
  verdicts that leave a decision standing.
- **In-session work had no honest record**, so the path of least resistance was
  a spawn. It now has one.
- **A check could be run twice on identical inputs.** It is now reused only on a
  content-identical identity, within its freshness, and never for independent
  assurance.

## Not traced

The lead's own turns in each path are judgment and are not counted here; the
trials read them from the host's session usage.
