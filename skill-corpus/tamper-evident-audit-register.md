---
name: tamper-evident-audit-register
description: Build an append-only audit register whose entries are sealed into a hash chain that verifies after pruning and erasure, by sealing outside the business transaction under one advisory-locked sealer, recomputing the payload hash, covering every stored column, and storing hashed values as exact text. Invoke when designing a tamper-evident audit log, or when a chain verifier reports breakage on untouched data.
id: skill.tamper-evident-audit-register
tier: 2
kind: skill
title: tamper-evident-audit-register, a hash-chained audit log that still verifies after prune and erasure
owns:
  - tamper-evident-audit-register.seal-outside-transaction
  - tamper-evident-audit-register.verify-after-prune
  - tamper-evident-audit-register.fingerprint-coverage
requires:
load_when:
  - "build a tamper-evident audit log, hash-chain the audit register"
  - "the integrity verifier reports the chain breaks on an entry nobody touched"
  - "retain and prune an append-only audit register under an erasure duty"
prevents: An audit register's integrity verifier reports tampering on every run because a normalizing column type rewrote the bytes it hashed, or a row is covered by nothing because the hasher returned early, so the register teaches everyone to ignore it.
est_tokens: 1810
---

# Suggested skill: tamper-evident-audit-register

> Optional procedure, the design of an append-only audit register whose
> entries are sealed into a verifiable hash chain that survives pruning and
> lawful erasure. Composes `core/method/contract-posture.md` (append-only
> state, payload-free logging, the statutory-retention override:
> `contract-posture.logging`, `contract-posture.read-surfaces`) and
> `skill-corpus/erase-a-subject-across-stores.md` (the erasure this register
> must coexist with). It adds the chaining, sealing, and verification rules
> those do not carry.

## When to apply

- A system needs an audit trail a reviewer can trust was not altered after the
  fact: a hash chain over append-only entries, verifiable on demand.
- A chain verifier is reporting breakage, and the question is whether the data
  was tampered with or the design is crying wolf.

## Seal the chain, correctly

- **Seal outside the business transaction.** Taking the chain head inside every
  business transaction serializes every write in the application onto one row,
  across replicas, with deadlock risk against the business locks. Seal in a
  separate step; the price is that recent entries stay unsealed for a window,
  and the verifier **reports that window rather than hiding it**.
- **One sealer, under an advisory lock.** Two concurrent sealers would write
  conflicting rings for the same sequence; an advisory lock keeps sealing to one
  instance.

## Verify so it survives pruning

- **Seed verification from the recorded prev-hash, not from null.** After the
  first prune, the oldest surviving entry points at a ring that no longer
  exists, so a null seed fails verification permanently from the first prune
  onward. Seed from the prev-hash recorded on the first entry in range, and rest
  continuity with pruned data on a checkpoint that is **never** removed.
- **Recompute each retained payload's hash.** Record authorized erasure
  in an append-only event tied to the affected version. A redacted version
  has its own digest. A missing payload without an authorized event fails
  verification. After erasure, report that the original bytes are unavailable
  even if the remaining chain verifies.
- **The fingerprint covers every stored column.** A hasher that returns early
  for an entry with no changed fields leaves that row covered by nothing: it
  could be deleted and verification would not notice. Return a null fingerprint
  only when there is genuinely nothing stored, and pin the property that
  *removing any component changes the fingerprint*.
- **Store hashed values as exact text, never a normalizing JSON column type.**
  Observed in practice on at least one relational engine: a parsed-JSON column
  reorders keys, strips whitespace, and rewrites the text, so the string read
  back is not the string that was hashed and the verifier reports tampering on
  every run, the worst outcome, because a verifier that cries wolf teaches
  everyone to ignore it. Store the hashed value as text that round-trips
  byte-for-byte; a column queried only to be displayed and hashed wants its
  bytes back unchanged. (Confirm the normalization behaviour against the
  engine's own documentation before relying on this for a given store.)

## Retain and prune without breaking the chain or the law

- **Prune the immutable core by detaching partitions,** not by row deletion (the
  triggers that make the core append-only correctly refuse a `DELETE`). Keep
  **deletable payload in separate tables** so lawful erasure can `DELETE` there
  while the core is pruned by dropping a month.
- **A shorter-retention category** cannot be pruned by dropping a whole month
  (that would take every other category), so delete only its payload on its own
  schedule and let the pseudonymous core follow the general window, stated in
  the code, the spec, and the docs together.
- **Create partitions before the writes that need them, at startup.** A row
  whose timestamp falls outside every partition is refused by the engine, and
  under fail-closed business writes that stops the application at the start of a
  month. **Never run the purge at startup**, though: that would delete data on
  every restart (and, in a test harness, prune under other tests' feet). Create
  partitions at startup; let the purge wait for its first scheduled tick.
- **Erasure and reads record the fact, not the data.** Erasure and retention
  write that they acted, not what they destroyed, and reads of personal data are
  themselves recorded, and only those.

## Writing from outside the application

A hand-run data change bypasses the code that keeps the chain and the business
rows consistent. It is owner-ordered only, and it is a reviewed script, not an
interactive session.

- **Pin every input** by version, id and content digest, and rebuild its stored
  hash first as a positive control. On a mismatch, stop with a precondition
  error and write nothing; a second run of an applied script then refuses.
- **One transaction, as the application's role** (on PostgreSQL,
  `SET LOCAL ROLE <app role>`), so grants, checks and triggers apply. Write
  exactly the rows the application writes, the computed next version, the
  audit event and the chain link included, with an operator-script id as the
  actor, never a person.
- **Verify before commit:** `SET CONSTRAINTS ALL IMMEDIATE`, re-verify hashes
  and links, and require `pg_stat_xact_user_tables` to show the expected
  inserts and nothing else.
- **Undo by writing forward;** append-only tables take no delete.
- **Rehearse on a physical copy:** apply, apply again (it must refuse), verify,
  start the application, revert. On live, compare the script's SHA-256 with the
  reviewed copy, and run it detached with an exit-status file.

## Reference files

- `core/method/contract-posture.md` (owns append-only state, payload-free
  logging, and the retention override this register observes)
- `skill-corpus/erase-a-subject-across-stores.md` (the erasure this chain must
  survive after separate payloads are erased)
