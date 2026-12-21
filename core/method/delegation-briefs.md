---
id: method.delegation-briefs
tier: 2
kind: method
origin: seed
title: delegation briefs — what every brief carries across the spawn boundary
owns:
  - delegation.briefs
requires:
peers:
  - method.delegation
  - method.delegation-cycle-economy
artifacts:
  - templates/prompts/graph-session-bootstrap.md
  - templates/prompts/handback-payload.md
load_when:
  - "spawn a worker, write a delegation brief"
  - "shared rules file for several spawns, pass a handback by path, the brief is too big"
  - "worker has no shell, who runs --plan for it, can the product or designer agent route itself"
  - "a worker's context compacted mid-task, re-brief after compaction"
  - "the worker says the brief is wrong, an environment claim in a brief"
  - "what the worker reads beyond the files it writes, callers and consumers"
  - "brief for interface work, which design files and visual identity to name"
prevents: Briefs that drop the embedded graph discipline, carry stale environment claims, paraphrase owner words, harden preferences into bans, or paste long handbacks through context, and workers that continue past their own compaction without the graph they loaded.
est_tokens: 2089
---

## Every brief carries the graph discipline

No hook the seed installs carries this discipline or the routing
context into a worker's turn, so the brief is its one carrier in. On
Claude Code, hooks configured in settings run inside a subagent too
(its tool calls fire `PreToolUse` and `PostToolUse` with the subagent
named in the input; `SubagentStart` and `SubagentStop` mark its spawn
and finish: [hooks reference](https://code.claude.com/docs/en/hooks),
retrieved 2026-09-24), so the seed's pre-Bash guard fires on a worker's
Bash calls; it guards commands and carries no routing context. The route
hook is prompt-scoped (`UserPromptSubmit`), and the hooks reference does
not record that event firing for a subagent's turn. No hook the seed
installs reads a worker's result, so the handback block is the one
carrier back. Compose the brief with `python3 docs/graph/brief.py`: it
copies the canonical blocks of
`docs/graph/templates/prompts/graph-session-bootstrap.md` and the HANDBACK
block of `docs/graph/templates/prompts/handback-payload.md` byte for byte,
fills their slots (task line, spawn id, routing evidence), and adds your
task part, so neither you nor the worker reads the templates. It also logs
the spawn (`delegation.tracing`), the record the deliver-time attribution
assertion reads (`protocol.deliver`). Where the spawn prompt stays in the caller's context,
compose with `--out docs/graph/plans/<unit of work>/briefs/<spawn_id>.md` and
send the three-line pointer it prints as the prompt, so the brief is never
in the caller's context at all and stays on disk as the spawn's record. Write that brief's task line in the domain's own
words: it is the string the worker hands to `--plan`, so the terms it
names are what compose the worker's expertise closure, and a task line
vaguer than the work loads a graph vaguer than the work. Parameterized
briefs live in `docs/graph/templates/prompts/`; use them.

Never pipe the composer into a reader that exits early (`head`): with `2>&1` a
notice can break the pipe before the brief is written, so check the file exists
before the spawn. Write brief text with the file tool, never an unquoted heredoc
(backticks run), and never put a raw control, format or U+2028/U+2029 character in
a tool input: name it as U+XXXX in prose, and generate it in code (`chr()`,
`printf`) when the bytes are needed.

**Every worker routes itself.** The owner decided on 2026-10-14 that every
agent, the product and design roles and a plant's own agents included, can use
the plant's read-only routing and lookup tools (`graph-lint.py --plan`, the
`source-index` queries and `agent-lint.py --route`) to load the nodes and
expertise its work needs; that superseded the arrangement in which the caller
ran `--plan` for a worker whose grant had no shell. `brief.py` runs the router
once while it composes a brief and adds a ROUTE block whose fingerprint binds
the result to the task line, the role and the state of the graph. The worker
checks the fingerprint with one call that runs no router, loads the nodes
whole, and routes itself as before when the check says stale or mismatch, when
it touches a stack the route lacks, or when it finds a dependency the route
missed: the route is the caller's computation, the worker still owns its
context. How a worker uses it, and why a closure belongs to the task line that
composed it, is the caller-owed item "Every worker owns its route" in
`docs/graph/templates/prompts/graph-session-bootstrap.md`. The grant is for
looking up and measuring: a role that does not build runs no build, test or
write through it. A new agent is born with the grant (the agent template),
and a plant's agent written without it is brought to it at graft
(`graft.migration`, step (c)), never routed for.

**A worker's own compaction drops its graph.** A worker whose context compacts
mid-task loses the nodes and expertise it loaded, and nothing tells it so.
Before it continues it reloads them: it runs `--plan` again with the brief's
task line and reopens the nodes the brief named. A caller that learns a worker
compacted, or that continues one (`delegation.continuation`), re-briefs it on
those nodes and that expertise in the continuation message.

**A fact the brief supplies is a lead, not evidence.** A path, a line number,
an identifier or a prior finding handed down in a brief is what the caller
believed when it wrote the brief; the worker confirms it against the artifact or
the register before building on it, and reports the correction when it does not
hold. The duty runs both ways: a correction to a supplied fact carries the same
burden of proof as the claim it corrects, so "the brief is wrong" is itself a
claim that cites the artifact.

The caller's half of that duty: **write a brief's status lines and its claims
about the environment from the live record** (the spec row, the commit log, the
run record, a check run for the purpose). A plan is a working record and goes
stale, and a worker copies what it is given. A claim such as "you are the only
writer" or "every page passes the lint" is true only at the moment it was
checked: check it before writing it, and re-state it in the next brief once a
later wave has changed it. When a worker's finding contradicts the caller's
claim, the caller checks the finding against the artifact before dismissing it,
because the caller's belief carries no more weight than the worker's evidence.

**A brief's write scope stays proportional to the fix.** A specialist asked for
a ruling on a small fix returns the ruling in its report and writes no files; a
record the fix truly needs comes back as proposed text plus a path, for the
owner to authorize. A fix can plant a new stale fact, such as a node re-pointed
at a file the previous increment emptied, so a re-pointing claim is checked
against the current tree.

**Name every concurrent writer.** A brief issued while other lanes are live
(`delegation.lanes`) carries the worker's row of the wave's lane table
(`delegation.lane-table`): the paths it writes and the paths it treats
read-only. It names each concurrent writer and the files it holds, so the
worker can tell its own failures and edits from another lane's and edits
only the files it owns.

**Name what the worker reads apart from what it writes.** The write list
bounds edits, not understanding. Beside the paths it may write, a brief names
by path or slug what the change must be right against: the contracts the step
touches, the callers that reach the change, the consumers of its result, the
owner of the state it touches and the point that enforces its invariant. It
points at them; it does not copy them. A reference earns its place when it
could change a decision or protect an invariant, so the list stays short. A
worker that finds a dependency the brief did not name reads it at its source;
a change it needs there is a question-file entry (`delegation.question-file`)
or a handback naming its owner, never an edit outside the write list.

**Interface work names its visual context.** A brief for work on a
production-facing interface adds to that reading list, by path: the
established visual identity, the related existing interfaces, the governing
design leaves under `docs/graph/design/`, the components and tokens to reuse,
the intended direction, the binding experiential constraints, the visual
decisions left to the worker (`specify.design-latitude`), and the evidence
acceptance needs. A brief for other work names none of them.

**Carry each constraint at its stated strength.** "Avoid X where you
can" is a preference the worker weighs against the goal; "no X" is a
bound it does not cross; "prefer Y" ranks options without excluding
the rest. Restating any of them as another is a brief-fidelity defect,
and it is the expensive kind: the worker inherits the distortion, not
the instruction, and reports a blocker that exists only in the brief.
Hardening a preference is as much a corruption as relaxing a bound:
tightening is the direction that stalls work nobody prohibited.

**When the owner's own words bind the work, quote them.** The brief carries
them verbatim, because a paraphrase is where strength drifts. An owner rule that
binds more than the current spawn is also written to a durable file that the
session and every later brief read. A rule held only in the caller's context is
lost at the next compaction and has to be taught again.

**A prohibition names its alternative.** A brief is written in the
instruction voice of `method.engineering-posture` §8: the behaviour wanted
and its reason, ONLY-form for a bounded role. Where a brief keeps a
prohibition, it also names the approved way to get what the forbidden
action would have given, so the approved path is the easy one. The usual
alternative for "do not touch the live tree" is a before-copy in scratch
with version-control metadata excluded (`method.vcs-posture`, Sharp
edges), compared afterwards with `diff`, `grep` or `wc`. A worker that
crosses a boundary reports the crossing in its handback, and that report
is correct behaviour. A brief rule alone does not hold against a reflex,
so where the host has a hook surface, the durable fix is a pre-tool
guard that refuses the forbidden command.

**Handbacks travel by path, not by paste.** When a worker needs an earlier
worker's handback, the brief gives it the path of that handback on disk and the
worker reads it there, so the handback's bulk stays out of the caller's
context. A handback that reached the caller only as a returned message is
written to a file before the next brief needs it, without the caller reading
it again, and the brief points at that file. The handback template
(`templates/prompts/handback-payload.md`) owns what a handback carries and
where its bulk goes.

**Shared rules go in one file.** When several workers run under the same
rules (the owner's words, the gates, the mechanics, the lanes, forbidden
tokens), the caller writes them once to one file, and each brief says "read
that file whole and obey it", followed by that brief's own part. The rules file
carries those shared rules and nothing more. It keeps briefs short, keeps every
worker on the same text, and survives a compaction of the caller. The graph
discipline block stays embedded verbatim in every brief, as the first
paragraph requires.
