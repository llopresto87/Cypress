## 9.0.0 — execution economy without weaker assurance (2026-12-04)

The owner's brief of 2026-12-04 asked for the execution economy of the early
generations, without their defects and without touching any quality doctrine.
[ADR-0037](docs/decisions/adr-0037-execution-economy-without-weaker-assurance.md)
records the decision. Growth, graft and harvest are unchanged, and whole nodes
still load whole. The owner released it as 9.0.0 on 2026-12-04 with its
measurements still to run: every saving below is unmeasured.

### What changed

- **The design fingerprint stops counting verdicts.** The readiness digest
  leaves out the Refutation and Date columns of the plan's §6 and §11. Before,
  a devil's-advocate verdict written there held every governed increment. A
  record made by 8.9.0 stays ready until its inputs change.
- **One call records tokens.** `brief.py --tokens-all DIR` fills the ledger for
  every logged spawn a subagent transcript names once, and names the rest
  without estimating them.
- **In-session work is attributed honestly.** `brief.py --direct` logs a unit
  the session executed as role `session`; the log prints it as `produced_by:
  session` and the Spawns line counts it apart from spawns.
- **Direct execution is defined** in `method.tiers` and
  `delegation.direct-execution`: deterministic operations on any tier, and a
  one-file mechanical contained-lane edit off every trust path under no spec.
  The independent review, the lane's run and the why-record stay.
- **The contained lane fits a non-defect.** The evidence is the state read, the
  authorized target and a check run after; no failing run is manufactured. A
  defect keeps its reproduction. The five entry conditions are unchanged.
- **The close-out scales with what the work found** (`canonize.depth`): five
  mechanical probes pick a mechanical close-out with no spawn, a librarian with
  a bounded brief, or the full flow. This adopts the T1 proposal of the 8.3.1
  owner notes. Grow and graft close-outs are unchanged.
- **The always-loaded surface shrank on Claude Code and opencode.** The new
  rules would have added about 3.6 KB; the orchestrator charter's brief list,
  routing examples and tier prose now point at the nodes that own them instead.
  On Claude Code and opencode the surface went from 67,027 to 66,949 bytes. The
  kernel grew 156 bytes, so the codex, Prime Agent and Copilot figures rose by
  that much.

- **A brief carries the router's result once.** `brief.py` runs the router
  while it composes and adds a ROUTE block, bound by a fingerprint to the task
  line, the role and the state of the graph. The worker checks it with
  `brief.py --route-check`, which hashes files and runs no router, loads the
  nodes whole, and runs its own route when the check says stale or mismatch or
  when its work widens. A router that cannot run leaves no block.
- **The cycle driver names the next spawn.** `cycle.py --next` prints, for each
  ready batch, the role, kind, label, effort, model class, shared files and
  specs, evidence owed, the `brief.py` command with only the task line, route
  and part left to fill, the record command for after the handback, the states
  the batch moves through, and whether `tiers.direct-execution` is ruled out
  (several increments, several files, a spec contract, a trust claim) or a
  candidate the lead confirms.
- **A check result can be reused on identical inputs.** `cycle.py evidence
  record|check` keys a result on the command, the environment and the bytes of
  every input, with a freshness, and refuses reuse of an external-state, failed
  or excluded-author result.
- **Worker time is an informational plant metric.** A transcript whose records
  carry the host's timestamps stores its span in the token ledger, and `brief.py
  --log` prints the sum as `Worker time (informational)`; no rule, gate or
  decision reads it, by the owner's decision of 2026-12-04. Elapsed time to
  accepted delivery is a seed-trial measure (`lever-trial.measures`).
- **The session consults the evidence ledger** before it repeats a check (`delegation.evidence-reuse`); an independent review, the security pass and an adversarial check exclude the author's own result.
- **Affinity packing is an opt-in arm.** `CYCLE_PACK_AFFINITY=1` packs a batch by common spec; the default is unchanged.
- **Fixes from a review of this round.** A `refuted` verdict in §6 or §11 still
  holds the governed increments; a trust-path review keeps its definition's class
  whatever its kind row says; `--tokens-all` reads a spawn's id only from the
  transcript's spawn prompt; the batch rule allows continuation case 3; the
  mechanical close-out keeps the librarian's reclassification check; the direct
  edit is reviewed before it is committed, because the trust check reads
  uncommitted changes. `cycle.py evidence --tree` takes the whole checkout as the
  input, and the worker's reuse step uses it, so a file nobody named cannot give
  a false reuse.
- **Routine handbacks are shorter.** A `complete` handback leaves out fields
  that are `none`; blocked, failed and review endings keep every caveat.

- **Two owner decisions of 2026-12-04 applied, unmeasured.** A worker may be
  continued for a contained correction of its own diff or the next increment of
  its own lane when nothing it relied on moved (`delegation.continuation`
  case 3), and the reviewer's `recheck` kind runs on the investigation class.
  The recheck kind alone moved, so the implementer's and the first review's
  classes stay as they were and the two nets are not both lowered. A worker brief
  for a unit with recorded evidence tells the worker to consult the evidence check
  before it repeats its own gate, excluding the author for independent checks.
- **The delivery's file lists come from git.** `brief.py --files REF` prints
  the Files changed and Documentation lists from the commits since REF and the
  uncommitted files; the session writes only each path's purpose.
- **Escalation, allocation and records.** The implementer decides a reversible
  choice inside its assignment and hands back only what the doctrine reserves;
  related questions are one entry. The model-class node says a tool's printed answer
  needs no model and that class follows the judgment, not the role name. The
  delivery says each fact is recorded once at its boundary and points at it.

The paths each kind of task takes at 8.9.0 and at 9.0.0, and the repeated work
the round removed, are traced in `docs/plans/execution-path-trace-9.0.0.md`.

### Fixes from an independent review

An authoring-class review of the round, briefed apart from the author, found no
critical defect and nine major ones; each is fixed and its test extended. The
evidence ledger records only a roster role or `session` as author, needs a
result and an environment, binds the interpreter and platform, refuses reuse on
any recorded failure or unknown author, and answers `run` on a malformed record;
the worker's reuse step now matches what the session records. The design digest
drops a Refutation or Date cell only in its exact non-reversing forms and hashes
a row with an escaped pipe whole. The cheaper `recheck` class is printed only
when the reviewed paths are known, the plant marks its trust paths and none is
claimed. Continuation case 3 checks a hash baseline taken at the handback, and
the kernel names the case. The mechanical close-out's first probe clears absent
handback fields only on a routine `complete` ending. `--direct` takes the file,
refuses a trust path or an unclear marking, and `--log` blocks a direct edit no
reviewer follows. `--next` leaves effort to composition on a trust path and
omits an unlabelled `--label`; `--tokens-all` matches the brief's header only.

### Held, and not measured

No before-and-after token or wall-clock figure exists, and no two-arm quality
trial was run. The direct-execution, close-out, route and handback changes rest
on the owner's decision, not on a trial. Continuation case 3, the `recheck` class, affinity packing and evidence reuse are
landed and unmeasured; the two patches in `docs/plans/arms-9.0.0/` are the
reverse arm for the trial. Every arm has its margins in
`docs/plans/owner-decisions-9.0.0-execution-economy.md`. The trial protocol
gained the execution-economy task kinds and the one-call ledger.
