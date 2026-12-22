---
id: method.contract-posture
tier: 2
kind: method
origin: seed
title: contract posture — fail loudly on missing input, reject out-of-domain values, own the unversioned contract, assert order and precision, honest errors, server-side authorization, visibility on every read surface, payload-free logs
owns:
  - contract-posture.required-input
  - contract-posture.domain
  - contract-posture.unversioned
  - contract-posture.ordering
  - contract-posture.errors
  - contract-posture.authorization
  - contract-posture.read-surfaces
  - contract-posture.logging
requires:
peers:
  - method.secrets-posture
  - method.release-posture
  - method.incident-posture
  - method.design-posture
  - protocol.specify
  - skill.holistic-editing
load_when:
  - "missing env var or required config, add a default or fail loudly at startup"
  - "invalid or malformed input, clamp coerce repair or reject it"
  - "validate before or after trimming or normalizing, the stored value differs from the checked one"
  - "the preflight passed but the tool failed, the preflight checked less than the tool reads"
  - "message format between two services with no schema registry, who owns the contract"
  - "field order, list ordering, or decimal rounding precision in a serialized payload"
  - "what should the error response say, status code, leaking a stack trace"
  - "authorization check, derive the acting user from the token not the request body"
  - "soft delete, visibility predicate on every read surface, cache key leak"
  - "what to log, correlation id, never payloads or tokens, an audit interceptor breaks a response"
  - "access scope from an ownership join or a reference, one spec differs from its siblings"
  - "a failed build left no log, discard stderr or keep the step's output"
  - "print external text into a CI log, log command injection, sanitize before printing"
  - "a producer field changed, update every consumer that reads it, one provisioning step depends on another"
prevents: Interfaces that accept anything and fail late — missing input read as empty, out-of-domain values coerced, and errors that tell the caller less than it needs to act.
est_tokens: 5247
---

# Contract posture

The promises a running system makes at its boundaries: what it accepts
and refuses, what it tells a caller, who it believes, what it shows, what
it writes about itself. Where validation and error handling *live* is
`method.design-posture` §6; this node owns what the contract must say.

## 1. Missing required input fails loudly, at one layer, naming the offender

Required configuration, credentials, and fields are validated once at
the earliest common layer, one schema-checked module every reader goes
through, and a missing one fails the run with a non-zero exit naming
every offender. A default added to silence the failure converts a loud
deploy failure into a silent wrong value in production; an interpolation
that substitutes blank is the same defect. A service whose security
depends on a supplied secret refuses to start without it and says which
one; a known sample or placeholder value is a boot failure; a
configuration that can disable a security control fails closed at
startup rather than trusting every deployment path to override it.
Optionality is declared ("optional" means the artifact works without
it), because a loader that tolerates a missing value says nothing about
whether the artifact still works; a field whose absence would bind a
silent zero in a non-nullable type is mandatory. The guard against a
fallback that substitutes a *value* is `protocol.verify`'s. A preflight
that predicts a tool's failure evaluates the scope the tool evaluates,
not the narrower scope the run means to act on: a tool that resolves its
whole configuration fails on a value missing for a component the run
never starts, and a preflight scoped to the deployed components passes
over it, a false green. Key material and configuration are validated at
startup, the one place the failure is loud: a validation wrapped in a
catch-all that returns false turns a newly thrown error into the same
denial the bug produced. A locked (authoritative) name is never also an
interpolation source, or the lock starves its own reader. Operator
overrides are explicit, enumerated and recorded in the run: one the run
cannot apply fails with `override <NAME>: not applied - <reason>`, a
malformed override payload exits 2 naming the entry by index (never a
silent skip), and an override of a security-relevant name is applied
with a warning naming the finding. A setting whose effect another knob
caps refuses or warns on a mismatch, because the effective value is the
minimum of the two.

## 2. Reject out-of-domain input rather than repairing it

A component that receives a value outside its domain refuses it and
persists nothing — never rounds, clamps, truncates, coerces, merges, or
substitutes — because downstream the repair is indistinguishable from
the measurement; refusal is non-destructive and retryable. Out of domain
means impossible: the value violates its arithmetic definition (a share
outside 0..100, a negative length), so the bound comes from the
arithmetic and needs no oracle. An implausible value (finite, valid,
unusual) is never rejected, because that rejects the population
being measured; a signed difference is unbounded and gets no check; a
field whose reference oracle is known wrong is exempt until fixed, with
the exemption recorded. Such a guard states its limit: it catches
impossible values, not mis-paired plausible ones. Validate the
value that will be persisted, not the value received: where a boundary
checks its input and then stores a transform of it (trimmed, normalized,
case-folded), the check holds only if what the validator accepts and
what the transform leaves unchanged agree on every input, and an input
in that gap passes the check and stores a value the check never saw;
validate after the transform, or prove the two agree. Schema-validate
every input at the boundary so nothing past it is untrusted; decide an
upload's type from its own bytes with a cheap pre-decode gate, because a
client-supplied label is attacker-controlled; a parser building
authoritative structure rejects ambiguous or repeated input rather than
merging it. Ignoring unknown properties buys forward compatibility and
pays in silent data loss; where that matters, a test asserts the literal
value arrived.

## 3. Own an unversioned contract in one document and validate on both sides

Where no schema registry or consumer-driven contract test exists, one
frozen document owns the contract: named owner, numbered amendment log.
Only its named owner edits it; an implementer who disagrees escalates,
and the owner settles it by an attributed amendment, so the contract
never forks into local readings. A resolution order is stated step by
step as normative, because a short-circuit such as
`if len(xs)==1: return xs[0]` skips the clause that an undeclared key
must raise. It carries one worked example per
distinct contract shape, precise enough that a wrong rule contradicts
it, and derived from the consuming code, because a live instance shows
one producer's behaviour and the contract covers every producer.
Producer and consumer each assert exact literal values at the boundary
(the producer defines validity, the consumer keeps a backstop against
any producer version it may meet), and each assertion names the defect
it would have caught. A check that derives a value from a source and
compares it with that same source is an echo and catches nothing: gate a
join between two independently maintained records instead. Where a
guarantee holds over a class of contracts and one member legitimately
differs, the exception is stated on that member and every other member
asserts the negative, the stronger claim, because an exception written
on the class makes every other member's contract false. Which items a
guarantee covers is decided by a property a gate can read from the
artifact (its form), never by an assigned category label. A change lands
only after the real producers and consumers are enumerated by name, the
unknown ones that could still be affected stated, the change classified
against them with its reversibility, and the ADR question argued either
way. A contract binds dormant call sites too: removing a flag in four
places does not stop a fifth, so assert the outcome computed from the
whole estate. A consumer that reads a changed producer field (the provisioned
login user, read back by the connection settings) changes in the same
change set, and a preflight compares the two before anything acts on
them, because a consumer left reading the old value fails only when it
next uses it. A breaking change to a published contract ships once, as
one coordinated release with written notice, never as a defective old
version kept alive behind a version segment. Cross-service references
are opaque identifiers whose integrity lives in code and tests, not the
store; a format hardens once clients you do not deploy in lockstep
persist it, so keep it opaque. A rename crossing a serialization, wire,
or process boundary is a contract change (`skill.holistic-editing`).

## 4. Where order or precision carries meaning, it is an asserted contract

Ordering, layout, and numeric precision are first-class data, not
formatting reconstructed at render time. Where the consuming platform
gives order meaning, generate in declaration order, compare ordered
rather than as a set (a set comparison passes a silent reorder),
preserve order by filtering in place, surface name collisions, and treat
any reordering as a deliberate change; where a multi-step convergence
can strand an operator midway, step order is a documented safety
contract with exact-match counts at the finalizing step; where one
provisioning step depends on another having run, that dependency is an
assertion gate before the downstream step, never an assumption carried
by the order the steps happen to be written in. Numeric precision is
specified uniformly at the wire boundary, with decimal rounding
semantics stated explicitly rather than inherited from the language's
binary-float rounding, which silently violates documented midpoint
behaviour. Reported precision does not exceed measurement uncertainty:
a derived metric is published beside the instrument's minimal detectable
change.

## 5. An error honestly describes what failed

An error carries its cause and a type or status that truthfully
describes what happened; a convenient but wrong type is a latent trap for
future callers. Where a platform limit or permission was hit, the failure
text carries the upstream's verbatim refusal, so a refusal is
distinguishable from an input error at the point of failure; the raw
text is often what later disproves an assumed cause. A status reports
exactly the acceptance that happened: misstated partial acceptance
produces client retry loops that re-send committed work; a batch
endpoint returns per-item outcomes as a machine-readable body, never
prose, with 202 whenever anything was accepted and 409 only when nothing
was. Internal errors become one bounded envelope only at the API
boundary, where an unknown failure returns a generic code and leaks
nothing. Error codes are one closed set with one code-to-status map: a
new code extends both together, and specs cite the registry, never
restate codes. A downstream failure is classified by a decoded body
discriminator, not by status alone, because clients map the status to
an exception before parsing; classify by protocol markers on the
response (a path segment, `WWW-Authenticate`), never by a vendor host
literal; do not split statuses the server cannot tell apart (one failure
mode, one recovery); anything unmatched is a generic fault, and the
classifier never throws.

A gate's verdict is equally honest. Tags exist so that a distinction a
machine wants to branch on does not become a new exit code: the
environment class means "the check could not run or could not answer",
and tags split its remedies (`[access]`: grant or reach;
`[environment]`: install or provision). A malformed declaration is
reported as invalid, never as staleness, which sends the maintainer to
regenerate when the fix is to correct the declaration. A soft limit that
hard-fails the build is not soft, and advisory text in a gate's clean
stdout breaks pinned output. In a first-existing-wins candidate list, a
candidate absent here is no evidence it is wrong; a remedy that says
"update the list" silently narrows CI. `|| true` around a
multi-resource command erases the failure of each resource. Never write
a partial result file carrying a status field, because a file travels
and its exit code does not: abort and write nothing. An empty failure
list can mean a skipped walk (a renamed field), so the result records
how its coverage was derived.

A failure also stays readable after the fact. A step that does work
(builds, pulls, scans, runs a step, pushes) writes its output to a
durable place a later reader can reach, even when the step is allowed to
fail or swallows its own exit status, because the log a failure leaves
is how its cause is found; a failure with no log costs a full blind run
each time where one read would have named the cause. A query whose
parsed stdout is the result, and whose failure already surfaces as a
named outcome, may discard its stderr, and so may housekeeping; the line
is drawn by what the process does, since the same tool can be a query in
one call and work in the next. The retained output passes through the
same redaction as any log (§8).

## 6. Authorize server-side from the verified credential, once, and reuse it

The acting identity is derived server-side from the verified credential
at every trust boundary — never from a body, parameter, or header the
caller controls; a client-supplied identifier is input to be authorized,
not a claim of who is acting, and knowing an identifier confers no
permission. Authorization is enforced once in the service layer, per
operation and resource, and every surface reuses that check: the UI is a
navigation affordance, never the guard; hiding a path from documentation
is not authorization; where only URL-pattern rules exist, the gap is
recorded as a weaker-than-baseline posture. A denial does not disclose
existence: a resource the caller may not see answers not-found, and
authentication and visibility denials share one response shape and
timing class. A service-to-service caller is a narrowly scoped,
short-lived machine identity admitted by the same rules, never a widened
guard or trusted network position. An access rule fails closed on input
it cannot classify: scope access by a declared property every record
itself carries, such as a class mapped totally to its rule (a test keeps
the map total over the class's values, and an unclassified record
answers not-found like a missing one; a map total over the code enum is
not total over storage when the enum is persisted as an int with no
CHECK constraint), never by the references that
point at it (a record cited by a subject is not owned by it) and never
by a join that is empty for some records and ambiguous for shared ones,
because such a join denies shared material and lets the empty case
through in the same change. A proposed ownership join is checked in both
failure directions, records with no single owner and records with no
owner at all, and states what the gate does when it cannot decide. A
guard in front of authentication refuses a shape it cannot parse; one
that answers "not mine" hands every shape its grammar lacks to the layer
behind it, and a parse stricter than that layer's reads as defensive in
review while it works as a bypass. Derive such a guard's acceptance rule
from the code of the layer behind it, pin the version measured, and hold
the match with the evidence `test-first.proportionate-checks` chooses;
never derive it from the RFC alone. Scope a
pre-authentication admission cap to a class that excludes the legitimate
caller and key it on a value the caller cannot set, because otherwise an
attacker can lock real callers out. Every decision, rejections included,
is audited with a closed outcome vocabulary, and the audit call sits
before anything that can throw: one placed after the decision or the
query is skipped when the handler throws and the request leaves no
record, so either audit first or record the unwind as denied with a
reason. An authorization
dependency that cannot answer returns 5xx, audited as unavailable; never
not-found, which hides an outage as a denial, and never 200.

## 7. Visibility, deletion, and retention apply to every read surface

Decide visibility rules before building the surfaces that expose data,
and apply them as an explicit predicate on every write and every read
path (pages, APIs, search indexes, feeds, notifications, media
delivery, caches, background jobs) so the rule survives any engine; a
record removed from one surface but reachable from another is a leak.
Deletion is a state change applied uniformly across every surface and
retained for audit, with a soft-delete grace window before hard purge
and released identifiers held unusable for at least that window. Every
new store of personal data registers in the erasure inventory, enforced
by a contract test, so deletion coverage cannot fall behind the schema,
and the inventory lists persisted parameter maps and logs too. Erasure
removes a unit by its anchor (with a stated fallback chain), never by
following value-search hits; each store's erasure key exists on every
historical record, older points and renamed collections included, or
the gap becomes a register row; erasure status and each store's purge
outcome are separate visible fields; one lock serializes the purge job
and erasure against writers. Use an allowlisted error code and a correlation ID.
Even the first driver error line can expose personal data. Include retained
diagnostics in erasure. Audit redaction as a new version with its own digest.
A prior digest describes only the original bytes. Retain it only if permitted.
Where a statutory retention duty overrides erasure, redact the personal
fields and stamp the record, citing the provision. Retention is set per
record class by accountability value, not one global window, and
retention periods are data changed only by migrations; a rotation
cap on a log volume is a retention policy whether or not anyone chose
it. A cache key encodes the visibility scope of what it stores; object
keys for user content are opaque, non-enumerable, and never publicly
listable. A retention bound needs a timer, because lazy expiry keeps data while
traffic is idle. A capability URL with a long cache keeps serving after
visibility narrows: serve restricted bytes through an authorizing route or
re-key them, and name the cache residue that cannot be revoked. A stored
idempotent reply is replayed only while the caller is still eligible for the
target, and lives no longer than the content it holds.

## 8. Log structured facts and identifiers, never payloads

Emit structured logs to a single stream with a correlation identifier on
every request, job, and delegation (the `spawn_id` of
`delegation.tracing` in `method.delegation-bounds`), carrying outcome
and reason (actor handle, result, rejection reason, size) and never the
payload, credential, token, or private field that caused it: persist
and log an allow-listed subset of a message's parameters, never the
whole map, and never email a credential in cleartext. When fixing a
leaking pipeline, fix both ends and record which end is not fixed.
Application
code logs only through that structured stream, so every line carries the
correlation id and passes redaction; tracing uses a vendor-neutral API
so the backend stays swappable; redaction applies to traces and
operational inspection exactly as to logging, because a trace is a data
sink like any other. A cross-cutting interceptor that serializes request
or response payloads anyway (an audit trail, a metric) is a second
serialization contract on every endpoint it wraps: it can fail on a
payload the primary serializer accepts, and one that rethrows turns an
observability fault into a user-facing failure. It contains its own
failure, redacts before the payload leaves the process (credentials are
scrubbed at the producer, before an audit payload is built), and is exercised
against every payload-returning endpoint when it lands. Any mechanism
that displaces a human-supplied value announces the name and the
displacing mechanism before the value is lost (one value-free line per
overridden name, silent when nothing changed), with a provenance view
separating supplied from effective values. A diagnostic capture window
is anchored to the event under investigation: a window that can hold
more than one occurrence yields a sample, not a trace. A log level is
not a redaction control: where the call sites that write a sensitive
value already emit at or above the shipped default, no verbosity setting
at or below that default silences them, and a level high enough to drop
them also drops the trail operators need. Count the offending call sites
by level before proposing a level as the control; the fix is redaction
at the call site or in the one structured stream. A redactor that
errors falls back to the masked form, never the raw value: a raw
`toString` fallback fails open at every sink.

Where a log is also a command channel, printing is an input to it. Some
CI runners interpret specially marked output lines as instructions (set
a variable, change the step's result, prepend a path), so externally
controlled text printed there hands that channel to whoever controls the
text: a leading newline can forge a whole line, mark a failing gate as
passed, alter later steps, or, on a non-ephemeral runner, move toward
code execution; ANSI escapes and other C0 control characters spoof what
the log shows even where no line is interpreted. Neutralize every
printed identifier before it is printed, not only the one field a gate
happened to validate, with a control shaped by where the data comes
from. Data read from a server passes through an allowlist at one choke
point (a non-conforming value becomes a fixed placeholder plus its
length), because a false positive there costs only a placeholder. Data
declared in the repository, usually transcribed from the same external
system and so carrying the same adversaries' text, is checked by a
narrower safety predicate that refuses when unsafe and substitutes
nothing, because a false positive there refuses the run. Do not
harmonize the two predicates: the stricter rule may sit on the friendlier
input, ordered by the cost of being wrong. The refusal runs ahead of any
check that prints, so a hostile value never reaches a printer; the
safety comes from that ordering, not from today's data. Audit by listing
every print sink (every identifier on every fault, drift and success
line, stdout included), because a predicate's pass count covers only the
fields it iterates over, and withholding holds across the whole batched
output: a line that withholds a key is undone by a sibling check that
prints it raw. A reader whose capture excludes CR/LF (`(\S+)`) limits the
channel to ANSI/C0 spoofing, not line forgery: classify it that way, do
not dismiss it. An output
grammar an adversary can forge is not a security control. Log text
copied into files agents later load as context is persistent prompt
injection, so the same neutralization applies before it is filed. The
platform's own marker syntax and which of its steps already neutralize
it belong on that platform's library page.

## Neighbours

- `method.design-posture` — where validation and errors live; cross for placement.
- `method.secrets-posture` — the secret a startup check needs; cross when it is one.
- `method.incident-posture` — evidence a log must support; cross when a trace failed.
- `method.release-posture` — both sides compatible on release; cross when it ships.
- `protocol.specify` — the contract as an executable spec; cross when none exists.
- `skill.holistic-editing` — a rename crossing a wire boundary; cross before renaming.
