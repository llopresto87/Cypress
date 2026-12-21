---
name: erase-a-subject-across-stores
description: Erase a subject's records across a primary database and the external stores keyed off it (object storage, a message bus, an identity provider) in the one order that cannot lose data or leave a ghost, logging a recomputable selector rather than the data. Invoke when a right-to-erasure or retention sweep must delete across more than one store, or when a cross-store delete left objects orphaned or a record half-gone.
id: skill.erase-a-subject-across-stores
tier: 2
kind: skill
title: erase-a-subject-across-stores, cross-store erasure ordering that neither loses data nor leaves a ghost
owns:
  - erase-a-subject-across-stores.commit-ordering
  - erase-a-subject-across-stores.post-commit-phase
  - erase-a-subject-across-stores.handle-not-data
requires:
load_when:
  - "erase a subject across the database and object storage and the message bus"
  - "right to erasure deletes across more than one store, GDPR erasure ordering"
  - "a cross-store delete orphaned objects or left a record half-erased"
prevents: An erasure deletes external objects before the database commit and loses them when the commit fails, or runs its external phase on a cancellable request token and skips revocation while logging a healthy dependency as failed, or logs the subject's identifier in the clear.
est_tokens: 2205
---

# Suggested skill: erase-a-subject-across-stores

> Optional procedure, the ordering and logging discipline for erasing one
> subject's records across a primary transactional database and the external
> stores keyed off it (object storage, a message bus, an identity provider).
> Composes `core/method/contract-posture.md`, which owns the erasure inventory,
> the per-surface deletion rule, and the statutory-retention override
> (`contract-posture.read-surfaces`); this page adds only the cross-store
> *ordering* and the handle-logging it does not carry. Parameterized by the
> primary store and the `<external stores>` keyed off it.

## When to apply

- An erasure (right-to-be-forgotten) or a scheduled retention sweep must delete
  a subject's data that lives in more than one store, where the database row is
  the only handle on the objects and messages the other stores hold.
- A cross-store delete has already gone wrong: objects orphaned when a commit
  failed, a revocation skipped, or the same keys counted twice on the next
  sweep.

## Ordering: capture, commit, then act

The row is the only handle on the external keys, so it must be read **while it
exists**, and the external stores must be touched **after** the commit returns.

1. **Capture the keys you will delete** from the row before anything is
   deleted (the object keys, the addresses to notify, the external identity)
   into an in-memory plan.
2. **Commit the database deletion.** Deleting the external objects first loses
   them for good when the commit then fails: the subject is left fully present
   with its attachments permanently gone, and a later retention sweep, finding
   the row still there, counts the same keys again.
3. **Execute the plan against the external stores after the commit returns.**
   The same inversion is corrected in the retention sweep, whose extra defect
   was that a category whose commit failed kept its rows, lost its objects, and
   recounted the keys next pass.

**Choose the publish-vs-commit order by failure direction.** Publishing an
erasure event before the commit, then failing the commit, puts an event on the
wire for an erasure that did not happen, a ghost erasure with visible,
wrong, user-facing effects. Committing first, then finding the bus
unavailable, leaves the work incomplete but **detectable, logged, and
re-runnable**. Prefer the second: a publish after commit is at-most-once with a
named, logged residual.

## The post-commit phase

- **Run it on a token the caller cannot cancel.** The work after the commit must
  not ride the request's cancellation token: an administrator closing a tab or a
  proxy read-timeout then skips the identity revocation and the integration
  events, each logged as though the dependency had failed. Give the phase its
  own token.
- **Distinguish cancellation from a dependency failure in the log.** A line that
  sends an operator to diagnose a healthy dependency is worse than no line at
  all: catch cancellation separately and name the phase and the subject in a
  distinct message.
- **Bound it below the host's shutdown timeout.** The phase is one object-store
  step, one publish, and the per-recipient identity calls, each with its own
  timeout; derive an unconfigurable budget below the host's shutdown grace (for
  example `max(5s, shutdownTimeout − 5s)`) so a shutdown cannot sever it
  mid-flight.
- **Before trusting a framework's transactional outbox, enumerate every publish
  site against the save that would flush it.** A dependency-injected, process-
  global outbox replaces the publish endpoint with one that stages messages into
  the database context and relies on a *subsequent* save on that **same**
  context to flush them; any publish not followed by such a save is then
  **silently never delivered**: no exception, no log. A message staged from a
  post-save dispatch can never be flushed by the save that just completed. Walk
  the table of publish sites and mark which save flushes each before flipping
  that switch.

## A restore brings erased rows back

A database restore resurrects erased personal rows.

- **Keep the record of erasures outside the database**, or the restore rolls it
  back with them.
- **Before the application or its proxy comes back**, re-apply the recorded
  erasures, then run the retention job.
- **Prefer re-applying all of them.** A listed row that is present has
  returned, nobody has to pass a cut-off by hand, and a second restore is safe,
  provided the record names rows by identifiers that are never issued twice
  (random ids, or the id plus its creation time). A restore rewinds sequences,
  so a bare sequence number can name a new subject, and an address can be
  registered again. When a selection is unavoidable, select by commit order (a
  sequence position serialized by a lock held until commit), never by `now()`
  timestamps: those record when the transaction started, so an erasure begun
  before the dump and committed after it looks older than the dump and is
  still missing. Observed in practice: a dry run showed a timestamp selection
  missing exactly such a straddling erasure.
- **Report first.** Apply only on an explicit flag, and exit non-zero while any
  erased row remains.
- **Declare the window after the last external record** as uncovered.
- **Record a re-erasure as its own kind**, never as a new erasure or an expiry.

## Log a selector, never the data

- **The handle is a selector, not an archive.** Log a short, one-way hash of the
  normalized identifier (for example the first bytes of a hash of the lower-
  cased, trimmed address), never the address itself. Recovery re-drives by
  recomputing the same hash in the surviving store's query language, so a failed
  publish after the rows are gone is still re-runnable from a value that is not
  the personal data.
- **A count may understate what is gone, never overstate it.** Report fewer than
  were deleted rather than claim more.
- **Erasure and retention records state the fact, not the data destroyed.**
  Retention periods are data written only by migrations.

## Traps the ordering does not cover alone

- **Independent category commits hide a latent referential failure.** When
  categories commit independently, a no-action foreign key onto a table nothing
  writes fails one category's purge quietly, forever. Delete the dependent rows
  rather than add a cascade onto a table nothing writes: a cascade preserves a
  table that should simply be emptied.
- **Give ownerless data a negative contract.** Data with no owner column (a
  store keyed only by uploader) gets an explicit "erasure does not touch X" so
  no later change "fixes" the residual with a heuristic: a false positive
  destroys business records; a false negative is a residual the runbook can
  disclose.
- **Serialize the job and erasure against writers** with one advisory lock
  (shared for ordinary writers, exclusive for the sweep and for erasure), so a
  concurrent write cannot slip a record past a pass.
- **Redact evidence, do not delete it**, so its hash stays verifiable
  (`skill-corpus/tamper-evident-audit-register.md`); **erasure never follows a
  value-search hit**, acting only on the inventory of registered stores.

## Reference files

- `core/method/contract-posture.md` (owns the erasure inventory, the per-surface
  deletion rule, and the statutory-retention override this procedure runs under)
- `skill-corpus/tamper-evident-audit-register.md` (the audit chain whose
  evidence is redacted rather than erased)
- `skill-corpus/close-a-cross-owner-exposure.md` (the sibling authorization
  remediation, where a 404-not-403 discipline likewise withholds existence)
