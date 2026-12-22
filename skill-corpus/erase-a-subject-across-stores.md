---
name: erase-a-subject-across-stores
description: Erase a subject's records across a primary database and the external stores keyed off it (object storage, a message bus, an identity provider) with a durable work queue and idempotent retries after commit. Invoke when a right-to-erasure or retention sweep must delete across more than one store, or when a cross-store delete left objects orphaned or a record half-gone.
id: skill.erase-a-subject-across-stores
tier: 2
kind: skill
title: erase-a-subject-across-stores, recoverable cross-store erasure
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

## Commit deletion and pending work together

1. **Capture the minimum needed to retry.** Under the same lock as deletion,
   resolve each external object, identity and recipient to an unambiguous,
   non-recycled identifier. Pin object versions where keys can be reused.
   Give each operation a stable, opaque idempotency key.
2. **In one primary transaction**, insert one protected outbox row per
   operation and delete the subject's rows. Keep outbox rows outside deletion
   cascades. Include the operation, target handle, idempotency key and retry
   state. Restrict access, encrypt sensitive handles and set a retention
   policy for them. If either write fails, roll back both. A retention sweep
   follows the same rule for each independently committed category.
3. **Dispatch only committed work.** A worker claims pending rows with an
   expiring lease. It deletes the pinned objects, revokes identities and
   publishes events, acknowledging each operation separately after verifying
   the result. Consumers deduplicate by operation ID. A lost acknowledgement
   can cause another delivery. If a target cannot safely repeat an operation,
   reconcile the outcome before retrying.
4. **Report residuals.** Retry transient failures with bounded backoff.
   Report overdue, exhausted or ambiguous operations for reconciliation and
   keep them visible until resolved. A committed deletion alone leaves the
   request pending. Remove protected handles promptly after verified
   completion and retain only the permitted completion evidence.

## The post-commit phase

- **Use a worker lifetime independent of the request.** Closing the browser
  must leave pending work recoverable. Distinguish cancellation from a
  dependency failure in the log.
- **Bound work by remaining shutdown grace.** For example, take half the
  remaining time as a shared deadline for this attempt. If that is too short
  for a safe call, leave the work pending. Do not rely on graceful shutdown
  for correctness.
- **Test every interruption boundary.** Kill and restart before and after
  commit, after claiming work, after each external effect and before and
  after recording its acknowledgement. Check that rollback produced no
  external effect, expired leases are recovered, duplicate delivery is safe
  and every committed operation completes or remains visible. Include a
  failed publish, a reused object key and a shutdown grace under five seconds.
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
  erasures, reconcile pending operations against the protected recovery
  record, then run the retention job. Restoring an older outbox can lose
  work or replay completed operations. Keep traffic closed while unresolved
  gaps could expose erased data.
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

## Log only a correlation ID

- Log an opaque operation ID, phase and allowlisted result code. Keep target
  handles and payloads out of logs. A short hash of an address can be guessed
  or collide and cannot reconstruct an arbitrary object key. Recovery uses
  the protected work record.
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
- **Separate immutable evidence from erasable payload.** Record a redaction
  as a new version with its own digest. Verify surviving bytes against their
  own digests and record which originals are no longer available. Act only
  on the inventory of registered stores.

## Reference files

- `core/method/contract-posture.md` (owns the erasure inventory, the per-surface
  deletion rule, and the statutory-retention override this procedure runs under)
- `skill-corpus/tamper-evident-audit-register.md` (the audit chain whose
  immutable record is separate from deletable payload)
- `skill-corpus/close-a-cross-owner-exposure.md` (the sibling authorization
  remediation, where a 404-not-403 discipline likewise withholds existence)
