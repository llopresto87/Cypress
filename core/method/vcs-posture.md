---
id: method.vcs-posture
tier: 2
kind: method
origin: seed
title: vcs posture — local commits rest, publishing is authorized by the owner, one working tree, plant-declared commit settings
owns:
  - vcs-posture.local-resting-state
  - vcs-posture.publish-authorization
  - vcs-posture.no-worktrees
  - vcs-posture.plant-settings
requires:
peers:
  - method.engineering-posture
  - method.design-posture
  - method.stewardship-posture
  - protocol.deliver
load_when:
  - "should I push this or commit locally"
  - "open a PR, publish the branch, merge to the default branch"
  - "who authorizes a push, a deploy, or lifting a no-change rule"
  - "standing grant for repeated test-side pushes and pipeline runs"
  - "git worktree, parallel checkout, second clone for the same task"
  - "a worktree just to measure a baseline across two commits"
  - "two workstreams in one uncommitted tree, split a working tree into two commits, rework a dirty tree"
  - "abandon the old branch, re-derive the work on a new branch, unmerged commits left behind"
  - "test an unmerged branch in CI without merging, per-run source ref override"
  - "commit trailer, co-authored-by line, who signs the commit"
  - "which language for code comments or the deliverable"
prevents: Work published without the owner's authorization, several working trees drifting apart, and commit identity decided per session.
est_tokens: 2452
---

# VCS posture

How in-flight work rests, who may publish it, how many trees hold it,
and which commit and language facts the plant, not the doctrine,
decides. The kernel's §4 boundaries are the parent rule; this node is
their version-control instance.

## 1. The local commit is the resting state of work

Work on a branch. Commit locally at every verified-green increment,
green by `protocol.verify`'s gates, committed as the last step of the
`protocol.test-first` loop. A local commit is what in-flight work looks
like when nobody is touching it: reversal is a reset to a known-good
state, a handoff points at a sha, and nothing has left the machine.
Green work left uncommitted at session end is a lapse; a red tree left
uncommitted is a lapse with no known-good state to return to.

Parking work is the same discipline seen sideways: record the pin commit, keep
the patch outside the tree, verify the tree is byte-identical to the pin
afterwards, and say where the work went. A commit made only to steer one run
(retarget an environment, narrow a step) is recorded when it is made, as an open
thread "revert before any PR" with its sha, and the PR checklist reads that
thread; otherwise it lands in the main line with the feature.

Splitting one uncommitted tree into two commits is the same rule under load.
Split a mixed tree when each half must build or bisect on its own, as code
must. A documentation-only tree whose shared append-only records interleave
several workstreams may land as one commit whose message lists what it carries:
splitting it costs surgery and yields no commit that works on its own. An
uncommitted tree is a shared mutable surface: two unrelated workstreams left in
it couple silently, and every day they stay there widens the entanglement. So a
large rework never starts in a tree that already holds pending edits:
checkpoint them first, as their own commit or parked patch, so the rework's
diff shows only the rework. The split is a method, not a guess. Back up the
shared files first. Strip the other workstream's blocks by exact content match,
never by line number, because in interleaved work the first removed block moves
every line number after it. Commit the first half, restore the shared files
from the backup, and commit the second half. Then **prove every shared file
byte-identical to its backup** before anything is published. Without that proof
the two commits are a claim; with it they are a measurement.

## 2. Publishing is a separate authorization

Each of the following happens only on an **explicit owner authorization,
in the conversation, that names the act**:

- pushing to a shared remote, any branch;
- changing the default branch, by push, merge, rebase, or force;
- deploying;
- restarting, reloading or stopping a running service;
- killing a process the agent did not start;
- touching a workload that is serving live traffic;
- lifting a standing no-change rule (a doc-only phase, a frozen module,
  a "do not touch X" instruction).

An authorization covers the acts it names and the steps those acts plainly
need. "Fix it and deploy" authorizes the build, the deploy, the restart, the
check, and another attempt after a failed one. "Open the PR" authorizes the
push of its branch. What it does not reach is a different target or a
different kind of act: "go ahead with the fix" is not a push, and a deploy to
the test host is not a deploy to production. Green tests authorize nothing by
themselves. Local commits never need asking (§1), within project and host authority; when only the fix was asked for, the work rests as a local commit and the
delivery says so in one line (`protocol.deliver`).

Record each authorization in the plan's §4 when given, across sessions
and compactions. Quote the owner, date and source. Name who may act,
the actions, exact repository, branch or service and environment, limits,
and expiry (unit completion unless explicitly extended). A scoped standing
grant may cover repeated named non-production actions within those bounds.
Read §4 and later owner instructions before acting or asking again. Record
revocation or replacement with date and source, preserving the old record.
A withdrawal takes effect immediately. Recheck scope and conditions on every
retry. If expired, superseded or unclear, stop the affected act until settled.
Stricter project and host controls still apply.

Three things stay outside every grant and are asked for when they come unless
the owner's order names them: production, a repository other people also work
in, and the kernel §4 destructive acts. A grant names its targets, because one
that said "the test side" in general would leave nobody able to check whether
an act fell inside it.

Publishing has the shape of the kernel §4's destructive cases: a pushed commit
is as hard to un-see as a dropped table is to un-drop.

## 3. One working tree, one compounding branch

Work in one tree, on one branch that compounds through local commits: no git
worktrees, no parallel checkouts of the same repository for the same task, no
second clone "to try something". State diverges silently between trees: each
looks clean and passes its own gates, and the divergence surfaces only at
merge, where the recovery cost exceeds any parallelism the second tree bought.
Parallel work that a task genuinely needs is serialized at the commit boundary
inside the one tree (`method.delegation-bounds` bounds the workers).

The ban also has a measurement rationale, and it is the sharper one. A second
tree does not only diverge in state, it *measures differently*: a test that
depends on a sibling checkout skips where that sibling is absent instead of
running, so a count taken in a worktree is not comparable to one taken in the
working directory, and comparing the two manufactures a regression that does
not exist. A worktree created *just to measure* is therefore the case the ban
most needs to cover, because a merge never happens, so nothing ever forces the
divergence into the open. When a before/after comparison is genuinely needed,
compare the identities of the failing checks in one tree, never counts across
two (`protocol.verify` owns the names-not-counts rule).

When work is re-derived onto a new branch instead of compounding on the old
one, the old branch is swept before it is left behind. A scope filter drawn on
the list of findings or tasks does not filter the branch: a fix committed there
and never merged is lost silently, and nothing in the new round's process will
notice. The sweep is mechanical. For every commit on the old branch that the
new one lacks, check ancestry against the new tip (`git merge-base
--is-ancestor <sha> HEAD`), then check whether the change it made, or an
independent twin of it, was re-implemented on the new branch. What remains is
the list of work actually still open, and it is usually far shorter than the
count of unmerged commits suggests. Record it rather than infer it.

## 4. Attribution and language are plant facts

Who a commit says wrote it, and which human language comments and
deliverables are written in, are facts only the plant's owner can assert.
They are declared once, in the `plant:` block of `docs/graph/index.md`:

| key | governs |
|---|---|
| `commit_attribution` | trailers and AI-authorship lines on every commit: `none`, or the exact trailer text |
| `comment_language` | code comments, docstrings, commit messages |
| `deliverable_language` | deliveries, reports, anything handed to a human |

Graph text (nodes, specs, ADRs, plans) is not a deliverable: its readers
are agents, so it is written in the language of the seed's machinery nodes
beside it, English, unless the owner declares otherwise; owner quotes and
user-visible strings it cites stay verbatim in their own language.

Doctrine reads these from the block, because a node that says "commits
carry trailer X" is a second home for a plant fact and lies the day the
owner changes it.

**Undeclared** (an adopted plant before the owner has answered, or no
plant at all): no attribution trailer, and match the language the
surrounding artifact already uses. The question belongs to grow
Phase 1 / adopt-existing, where the owner answers it once.

## Sharp edges

- A harness, hook, or IDE default that appends a `Co-Authored-By`-style
  trailer is an *assumption* about `commit_attribution`. Where the plant
  says `none`, the trailer comes off before the commit lands.
- "Push so CI can run it" is a push. Run the gates locally; a gate that
  exists only in CI is recorded as unexecuted in the delivery, not
  turned into an authorization.
- Opening a pull request publishes the branch: it needs the push
  authorization it implies. Merging to get code tested is publishing
  too (§2). To exercise an unmerged branch in CI, parameterize the run's
  source ref (the platform's per-run branch or repository override)
  and leave the default branch alone. Record the parameter recipe where
  the next session will find it; a run that depends on such an override
  is borrowed, not deployed (`method.release-posture` §1).
- A before-copy of a checkout in scratch excludes the version-control
  metadata. A plain recursive copy keeps it, so version-control commands
  run inside the copy still find a repository, and in a copy of a linked
  worktree that repository is the original.

## Neighbours

- `protocol.deliver`: the delivery states what rested locally and what
  was authorized; cross when writing the handoff.
- `method.engineering-posture`: production boundaries and how much
  work a task needs; cross when the question is scope, not publication.
- `method.design-posture` / `method.stewardship-posture`: the other
  postures; cross when the decision is design- or record-shaped.
