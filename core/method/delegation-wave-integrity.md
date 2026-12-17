---
id: method.delegation-wave-integrity
tier: 2
kind: method
origin: seed
title: wave integrity — the written lane table, a hash baseline diffed after the wave, and output that survives an interruption
owns:
  - delegation.lane-table
  - delegation.wave-baseline
  - delegation.durable-output
  - delegation.evidence-reuse
requires:
peers:
  - method.delegation-sequencing
  - method.delegation-briefs
load_when:
  - "lane table for a parallel wave, which paths may each worker write"
  - "a write is needed outside the lane's paths"
  - "hash baseline before a wave, prove nobody wrote outside their lane"
  - "an interrupted spawn left nothing on disk, in-progress output file"
  - "run the same check again, can a green result from earlier be reused, the batch-tip run repeats a worker's gate"
prevents: An out-of-lane write that nobody detects, a shared file split across two lanes, an accepted uncommitted edit reverted as if a lane had made it, and an interrupted worker that leaves nothing on disk.
est_tokens: 872
---

# Running a parallel wave

`delegation.lanes` (in `method.delegation-sequencing`) sets the rule: one
writer per file set. This node is how a wave of parallel lanes is set up before
dispatch and checked after it hands back.

## The lane table (`delegation.lane-table`)

**A parallel wave runs from a written lane table.** Before dispatch the caller
writes the wave's lanes as a table: one row per worker, with the paths it may
write and, in a separate column, the paths it must treat as read-only (the
shared inputs it reads and the files another lane holds). Beside the table
goes the list of shared files that force the wave's order: a file several
lanes would need to write, such as an index, a registry, a golden corpus or the
plan, is never split across rows; it belongs to one lane, waits for a later
wave, or reaches its holder as handback rows. Each brief carries its worker's
row and names the concurrent writers (`delegation.briefs`). A worker that finds
it needs a write outside its row stops there and hands back with the edit it
needs instead of making it in passing, because a fix in passing is a second
writer the lane holder does not know about. A brief that lets a worker clean
up on a shared host limits removal to what the spawn created and named
itself (a name carrying the lane and spawn id, run with auto-removal), never
by prefix or pattern, because a pattern also matches what other writers or
the owner run there.

## The baseline, diffed after the wave (`delegation.wave-baseline`)

**Baseline the tree before a wave and diff it after.** Before dispatch, record
a content hash of every file the wave must not change, which is everything
outside the union of the table's writable columns. A file that already carries
an accepted uncommitted edit goes into the baseline as it stands, so the
comparison does not read that edit as a lane's write and nobody reverts it.
Hash the content: a status listing already shows a dirty file as dirty, so it
cannot show a second write to it. After the wave hands back, hash again and
diff: a changed file outside every row is an out-of-lane write, named before
anything commits. Take baselines without
moving the shared tree: hash the files, copy them, or read
`git show HEAD:<path>`, and run no `git stash`, `checkout`, `restore` or
`reset`, because those move other writers' uncommitted files. The
orchestrator commits each lane by pathspec.

Two cheap signs show that a race between lanes did damage: an orphaned leaf
that no node references, and a heading duplicated inside a node two lanes
touched. Check for both after lanes that shared a neighbourhood return, beside
the baseline diff.

## Output that survives an interrupted worker (`delegation.durable-output`)

**A worker's file deliverable survives its interruption.** A worker whose
deliverable is a file creates that file first, with an in-progress status
marker at its top, appends each finding as it is found and flushes it to disk,
and changes the marker to complete as its last write. A worker stopped by a
usage limit, a host restart or a stall then leaves durable partial output,
marked as partial, that the resumed or the next worker continues from; one that
writes only at the end leaves nothing. The report body's overflow note follows
the same rule (`templates/prompts/handback-payload.md`).

## Reusing a check result (`delegation.evidence-reuse`)

Two runs of one check against the same inputs prove the same thing once. The
session records each suite or gate run it makes itself with `python3
docs/graph/cycle.py evidence record --unit U --command CMD --tree --env E --by
session --result pass|fail --fresh-for SECONDS` (or `--external` when the result
depends on external state, time, credentials, a deployment or nondeterminism,
which is never reused). `--tree` covers Git-visible files outside
`docs/graph/plans/`. It refuses gitlinks and direct child checkouts.
Name the complete inputs with repeated `--input` if needed, including
the caller, tests and expected data. Bind runtime, dependencies and hidden
inputs in `--env`. The tool also binds the interpreter and platform.

Use `evidence check` for explicit records. Skip only on `reuse`. Gates use
`cycle.py gate N` or `precheck N` with `--by` the running role. A brief may
offer one precheck for its assigned GREENs. Each row keeps its own gate,
scope and answers. Automatic reuse needs the same plan row, tree and sheet
and, for behavior, proof a test ran. A timeout, interruption or unreadable
result records nothing. Rerun every time (`--rerun`) when dependencies,
deeper ignored roots or other inputs escape that identity. A check with no `--env` tries the environments
recorded for that command against this interpreter and platform. Any recorded
failure or external result on the identity, a stale or unknown-author record,
or a malformed ledger answers `run`.

Reuse never stands in for assurance that must be independent. An independent
review, the security pass and an adversarial check name `--not-by implementer`,
and also `--not-by session` when the session authored the change (a `direct`
row in the spawn log), so the author's own run never satisfies them.
