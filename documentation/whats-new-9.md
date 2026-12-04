# CYPRESS: what's new in 9.0

9.0 makes routine work cheaper to carry out without lowering what the method
asks of the result. Each change below removes an operation that repeated work
already done, or that administered the process without producing anything. Review,
the security pass, the evidence a change owes and the full growth, graft and
harvest procedures are unchanged. None of the savings has been measured yet: the
trial design is in
[owner-decisions-9.0.0-execution-economy.md](../docs/plans/owner-decisions-9.0.0-execution-economy.md),
and the full record is [CHANGELOG.md](../CHANGELOG.md).

---

## The session does what needs no specialist

**Deterministic steps stay in the session.** Reading the cycle's state, running a
check the plan already names, recording evidence and composing a brief are tool
calls, and the session makes them itself instead of spawning a worker for them.

**A one-file mechanical edit can stay in the session.** When a small change
touches one file, its exact target is stated, no spec owns the surface and no
trust path is involved, the session makes the edit and records it with
`brief.py --direct --file <path>`. The reviewer still reads the diff, and `brief.py
--log` blocks the delivery until a reviewer spawn follows. A trust path, or a
project that marks none of its trust paths, refuses the shortcut. Reference:
[tiers](../core/method/tiers.md) and `delegation.direct-execution` in
[delegation-light-variants.md](../core/method/delegation-light-variants.md).

## Small changes that are not bug fixes have a path

The contained lane used to authorize a small change only by a reproduction seen
failing, which fits a defect and nothing else. A bounded visual adjustment, a
declarative value or a local refinement now needs the state read, the target the
request asks for, and a check seen telling the two apart. A defect still needs its
reproduction, and nothing is made to fail that has no defect. Reference:
`tiers.contained-lane` in [tiers.md](../core/method/tiers.md).

## The close-out spawns a librarian only when there is work for one

Every task still ends with a close-out. Five mechanical checks decide how deep it
goes: what the handbacks report, the pages that cite moved code, the status
register, new scripts in the diff, and the session's records. When all five come
back empty, the session records the outcome itself; when some name items, the
librarian gets a brief limited to them; anything else takes the full close-out.
Grow and graft close-outs are unchanged. Reference: `canonize.depth` in
[the canonize protocol](../protocols/canonize.md).

## The route is computed once

The brief composer already runs the router to choose a worker, and the worker used
to run the same calculation again. The brief now carries the result, bound to the
task line, the role and the state of the graph. The worker checks it with one call
that runs no router, loads the same whole notes, and routes itself when the check
fails or its work reaches beyond the route. Reference: the ROUTE block in
[graph-session-bootstrap.md](../templates/prompts/graph-session-bootstrap.md).

## The cycle driver names the next spawn

`cycle.py --next` prints, for each batch that is ready, the role, kind, label,
effort and model to brief it with, the files and specs its increments share, the
evidence it owes, the `brief.py` command with only the task line, route and task
text left to write, what to record after the handback, and whether the session
could make the change itself. Reference: [cycle.py](../tools/cycle.py).

## A recorded check is not run twice on the same inputs

`cycle.py evidence record|check` keeps the results of suite and gate runs, keyed on
the command, the environment and the bytes of every file involved, never on a
commit. A later run of the same check is skipped only when nothing it reads has
changed, the result is fresh, it did not depend on outside state, no failure was
recorded on the same inputs, and the author is not one the check must be
independent of. Reference: `delegation.evidence-reuse` in
[delegation-wave-integrity.md](../core/method/delegation-wave-integrity.md).

## Fewer false holds on planned work

A plan's design check used to hold every increment when a verdict or a date was
written into its decisions or risks table. A verdict that leaves a decision
standing, and a date, no longer hold anything. A refuted decision, or any change
the reader cannot place exactly, still holds every increment it governs.

## Measuring what a session costs

`brief.py --tokens-all <transcript dir>` records the token use of every worker of a
run in one call, and the worker time where the host stamps its records; `brief.py
--log` prints the sums. Worker time is information only: no rule acts on it.
`brief.py --files <start commit>` prints the delivery's two file lists from git.

## Two settings moved by the owner's decision

A worker that just handed back may continue for a contained correction of its own
diff, or the next increment of its own lane, when nothing it relied on has moved.
The reviewer's local re-check runs on the investigation class, except over a trust
path or wherever the trust reading is unclear. Both await their measurement, and
the patch to undo each is kept in `docs/plans/arms-9.0.0/`.
