---
id: method.incident-posture
tier: 2
kind: method
origin: seed
title: incident posture — smallest reversible containment, forensic trail kept intact, remediation sequenced by exposure, residuals owned
owns:
  - incident-posture.containment
  - incident-posture.closure
  - incident-posture.evidence
  - incident-posture.sequencing
  - incident-posture.residuals
  - incident-posture.register-closure
requires:
peers:
  - method.secrets-posture
  - method.release-posture
  - method.contract-posture
  - protocol.recover
  - protocol.canonize
load_when:
  - "production is broken, fix forward or roll back, restore the database"
  - "incident postmortem, what actually closes the incident"
  - "contain an outage without wiping what explains it, forensic trail"
  - "prioritize the remediation backlog, which vulnerability or exposure first"
  - "out of scope finding, park it as a residual with an owner and a trigger"
  - "risk register row, accepted risk, can this risk be closed"
  - "new defect found during a fix, new finding id or widen the old one"
  - "a request widens the increment in flight, defer it or do it now"
  - "a user reports a failure in their client, but the server looks healthy"
  - "diagnose a failure, competing hypotheses and the test that tells them apart"
prevents: Containment that destroys the evidence, remediation sequenced by what is easy rather than by exposure, and residual risk nobody owns.
est_tokens: 2543
---

# Incident posture

What to do while something is broken, what makes it closed, and how the
leftovers are carried. `protocol.recover` owns the failure classes and the
three-attempt boundary for a failed worker or gate; this node owns the
operational choice once a failure has reached a running system, and the
register discipline that outlives the incident.

## 1. Prefer the smallest reversible containment or forward fix

Fix-forward is the default: on a failure the first move is the smallest
forward fix or the smallest reversible containment. Classify the failure
before reversing it (`protocol.recover`): a configuration fault takes the
non-destructive path; take the lossless path whenever it recovers the
fault, and treat the destructive data-restore path as a separate,
separately approved last resort ("do not restore a database to fix a
configuration problem"). Reversal is a considered choice measured against
fixing forward, and it runs only on an explicit confirmation that names
the resource and the intent (kernel §4): a tool proposes and stops. Record
why reversal was chosen and who approved it: how often reversal was needed
is process telemetry for the plan of record, not just recovery history.
When a later problem surfaces in earlier work that still serves the goal,
build on top rather than revert. A cheap containment ships ahead of the
structural mechanism only if it demonstrably closes the exposure and makes
the mechanism cheaper to land; shape a tactical fix so the structural one
becomes a deletion of call sites, and schedule the root-cause lever in the
same plan so relief never becomes the whole fix. Under `real-production` a
containment that leaves the improper state standing is `status: hotfix`
with an owner, never `closed`.

## 2. An incident closes with its protection and a durable rule

Incident follow-up produces the protection `test-first.known-bug` chooses (the
check that should have caught it corrected or extended first), a new gate only
where `protocol.verify-new-gates` owes one, and a generalized prevention rule
promoted into the system's durable invariants through `protocol.canonize` as a
graph fact or a spec contract, because the story is the least durable part of
the record. When the same accident recurs, the one-off note becomes a
documented invariant of the system: twice is why a hazard is a fact. The
incident's status row reads `closed` only with `status_evidence` (the check,
the gate run, the node it landed in), which `docs/graph/status-register.py`
checks; a closure without evidence is `hotfix` wearing a green badge.

## 3. Contain without destroying the evidence

Stop the unsafe process and keep the state that explains what happened. Capture
time, environment, build or artifact reference, correlation identifiers, and
redacted logs — never credentials, tokens, or sensitive payloads
(`method.secrets-posture` names-only; `method.contract-posture` for what a log
may carry). Facts the record does not carry (contacts, notification thresholds,
regulatory timelines) are marked not recorded rather than implied. Recovery is
declared against the automated gate that owns the property (the smoke or
contract gate re-run), because a dashboard glance is not a recovery claim.

Diagnose with at least two hypotheses, each with its supporting and
counter-evidence and the cheapest test that would change its rank; a test that
contradicts the leader lowers its confidence, a second failed theory changes the
method (`protocol.recover`), and a cause named without reproducing the failure
where it was observed is a hypothesis, recorded as one. Before a discriminating
test, write what each hypothesis predicts it will show, and record each
observation apart from the inference drawn from it. A probe sent from the device
under test proves only the device-originated path: record the source address
and the client paths not tested. Locate a client-reported
failure before changing the server: first read the access log of each edge the
client should reach, filtered to that client (its address, its user agent); no
API request from it puts the fault on the client side (an untrusted certificate,
mixed content, a cached old bundle), where no server change can reach it.

## 4. Sequence remediation by live exposure and by what it unblocks

Before planning a fix from an audit or a finding register, re-verify each
finding, claim by claim, against the code at a named commit: a register drifts
(the fix file cited as the bug site, line numbers moved, items already closed on
the branch), and implementing a stale finding re-fixes closed items and can
re-open a path that now fails closed. Order a backlog of known problems by
confirmed reachability and risk concentration, not by effort or by how untidy
something looks: an exposed credential outranks everything; a working-but-untidy
configuration outranks nothing. For a confirmed-reachable critical
vulnerability, ship the fastest fully reversible override immediately and pursue
the durable upstream fix in parallel (a layered schedule of stopgap, durable and
estate-wide fixes, not a set of ranked alternatives), and sequence within the
exploit chain so each fix makes the next one meaningful. Also rank by what
unblocks the most downstream work, and say explicitly when a ranking is
blocking-rank rather than execution order, so a reader does not serialize
parallelizable items. Run each item as its own reviewable increment; batching
hides priority differences and enlarges the reversible unit. Recurrence is a
scheduling signal: a deferred fix whose failure mode happens a third time is
promoted ahead of its batch.

## 5. Carry an out-of-scope finding as a named residual with an owner

Work discovered outside the current scope is filed as a named residual or
forward risk with its blast radius, the trigger that restarts it, and the
owner who carries it: in frontmatter as `status: deferred` with `owner`
and `reopen_when` (schema §Lifecycle status), so `status-register.py
--deferred` can list it and the plan's open-questions section
(`protocol.grill` §12) can point at it rather than restate it. Scope a
work group by what it can finish; every excluded item is a named, owned
residual.

A request that would widen an increment in flight is the same case:
answer it in a sentence or two (what it touches, why it can wait), record
the deferral with its `reopen_when` (`not recorded` when no date was
given), and finish the increment before any question of who owns the new
work. Dropping a capability from scope is an explicit decision with an
owner's confirmation; the same outcome reached by omission is a defect.

A legitimate-but-unneeded option is recorded deferred with its trigger, not
rejected on principle, so the case is not re-argued later; a deferral records
the condition that changed, the evidence that makes deferring safe, and the
trigger that restarts the work. After a remediation pass, publish the residual:
each item with why it remains, what would close it, and the cost, so the
remaining exposure is a decision rather than an oversight. A transitional
contract carries a retirement trigger and is deleted when its premise ends,
never relaxed to keep a suite green (`protocol.verify`'s self-expiring exception
is the mechanism). A time-boxed carve-out is retired once its cause is removed
at the source, not at its expiry; the first real, unbypassed run turns its row
green, and the record claims only "removed at source" and names the residual
path. A contested version or configuration choice records a named fallback and
the exact gate result that triggers it. Known hazards live only on the owning
node, as dated, individually titled sharp edges; other nodes link to them.

## 6. A risk register row is closed only by evidence

Every row carries its severity, an explicit disposition, an owner, and
the specific check that would prove the mitigation worked; a register is
done when every row carries all four. A risk closes only against a
quotable, written human attestation held in the repository (`closed` with
`status_evidence`); an open risk does not become an accepted one because
nobody looked. Resolved rows stay visible with what closed them;
corrections are appended, not deleted; a fix that changed the shape of a
problem without removing it is recorded as "still open, different shape".

A defect found during a fix is raised under a new register id, with a
`caused_by` link where one exists (a pre-existing cause, or the commit that
introduced it), because folding it into a neighbouring finding, as a silent
scope extension or a reopen of the nearest row, hides who created the defect and
how. Ids are minted against the register itself, because an id from memory can
collide. A collision found after an id has been cited is recorded, not silently
renamed, because renaming a cited id is the owner's call.

An owner's declined fix is an accepted residual: dated, with its reachability
argument and the escalation that fires if the reason stops holding; where the
acceptance is standing, it is a `deviation` node with `ends_when`, so a later
reader sees a decision rather than an oversight. An exposure opened outside what
the deploy manages (a sidecar or port forward started by hand, a host-level
rule) is not removed by the next deploy or teardown of the project, so its
record names the command that removes it beside its end condition and states
what an environment promotion does to it. A list of settled decisions that
reviews may not re-raise is legitimate, bounded by its counter-rule: you cannot
accept a risk you were never shown. A control gap that has not yet caused harm
is a latent gap with its confirmed negative, closed before the next event rather
than after. Once remediation SLAs are published they bind the team; a change to
remediation capacity is a compliance decision, not only an engineering one.
`status-register.py --open --hotfix` at close-out (`protocol.canonize`) is the
mechanical ask.

## Neighbours

- `method.release-posture`: the rehearsed reversal and restore point
  this node's containment relies on; cross when the reversal path itself
  is in doubt.
- `method.secrets-posture`: the remediation order for an exposed
  credential; cross when the incident is a leak.
- `method.contract-posture`: honest errors and payload-free logs that
  make evidence usable; cross when the trace is the problem.
- `protocol.recover`: classify the failure before any move; cross
  first, always.
- `protocol.canonize`: the close-out that persists the durable rule and
  runs the register ask; cross when the incident is ending.
