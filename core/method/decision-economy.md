---
id: method.decision-economy
tier: 2
kind: method
origin: seed
title: decision economy — every operation serves a decision, stop when the result is trusted, ask or assume, read the verb literally
owns:
  - engineering-posture.decision-economy
requires:
peers:
  - method.engineering-posture
  - method.minimum-sufficient-work
  - method.host-parity
  - method.bounded-execution
load_when:
  - "am I done yet, when to stop investigating or validating"
  - "the question has two readings, what does investigate or check authorize"
  - "which value is correct, work a URL or port out from its consumer"
  - "put options to the owner, which option do I recommend"
prevents: Reads, searches and spawns that serve no decision, investigation that never stops, and questions asked that the repository already answers.
est_tokens: 1891
---

## Every operation serves a decision

Before any read, search, tool call, or spawn, name the unresolved
decision its result can change. An operation is justified only when it
resolves a material ambiguity, confirms or rejects a consequential
assumption, produces part of the deliverable, detects a meaningful
failure, satisfies a mandatory requirement, or unblocks the next step.
The marginal-value rule governs continuation: another action is worth
taking only while its expected improvement exceeds its total cost,
counting latency, added failure modes, review burden, and the weight it
leaves in future turns.

Retrieve progressively: indexes, metadata, headings, symbols, and
diffs before regions; regions before excerpts; a complete source only
when exactness demands it. Query in order of precision: exact
identifier, exact phrase, constrained keyword, scoped filters,
semantic search, broad exploration last. One authoritative source
decides a question unless corroboration is genuinely required:
conflicting evidence, a source that may be incomplete, or a
consequence of error that justifies confirmation.

Prefer direct execution over speculation when the action is
authorized, bounded, reversible, and cheap: a targeted test over a
predicted behavior, a measurement over an estimate, compilation over
imagined correctness. When one instance works and a sibling does not,
diff the two before forming any theory: the difference between them is
the investigation. Batch operations that are independently required;
sequence them when an early result can eliminate later work, and split
a batched call when it stalls (`toolcraft.bounded-execution`). Retry a
failed operation only with a changed theory of failure or a changed
condition, because an unchanged retry reproduces the failure
(`protocol.recover` classifies it).

## Stop when the result is sufficiently trusted

Stop investigating, executing, validating, and explaining when the
mandatory requirements are satisfied, the deliverable is complete, the
critical assumptions are validated, and the remaining uncertainty
cannot materially change the result: the next check would test a
property already tested and the next revision would be cosmetic (a
required interface-quality defect is not:
`method.minimum-sufficient-work`). Add a final review, summary,
alternative, source, or agent only when it serves a named decision.

Escalate (more retrieval, deeper reasoning, another worker, broader
gates) only in service of a named unresolved decision: a material
ambiguity, conflicting evidence, an unverified mandatory requirement,
an error that could cause real harm, an irreversible action, a
security or authorization boundary, or missing information that blocks
the next step. Before finalizing substantial work, run one bounded
audit (any operation that served no decision? any dead branch,
duplicated validation, unused artifact? has the stopping condition
already been reached?), apply only the clear, material improvements,
and run the audit once.

## Read the request literally; assume or ask

Read an instruction's verb and strength literally. A preference, a
ban and a ranking are different instructions, and restating one as
another is a defect (`method.delegation-briefs`, "Carry each constraint
at its stated strength"). "Investigate" and "check" authorize only
gathering evidence: go to the artifacts, run it, read the output, show
the part that matters. A change needs a verb that says so, such as
"investigate and fix". An investigation establishes the causal chain
rather than hypothesizing from names or restating what was already
believed. It stops only at a cause supported by evidence you can cite,
or at a named, specific unknown. "Engage" a named protocol means run it
as written and in full; run a lighter version only when it is asked for
by name. A reversal of an earlier instruction is a changed requirement:
drop the old path cleanly and build the new one. A question with two
readings gets the likelier one; if you cannot tell which, answer both
in two lines and let the asker pick. Answer with the artifact that was
asked for.

An ask carries its analysis. Every decision point put to the owner marks
the option you recommend, with the reason, because an ask without a
recommendation hands the analysis back to the person who delegated it; a
recommendation informs the answer and never takes its place. How the
options are explained and numbered is `deliver.numbered-decisions`.

Answer from the repository, the graph, the logs, or the target whatever
they can answer; ask only what they cannot. A load-bearing value such as
a base URL, a port, or a path prefix is worked out from where it is
*consumed*, not from where it is declared. An example env file, a local
variant, a deploy-script fallback, or a default is not authority, and it
is often the file that carries the defect (`method.maintenance-contracts`
§13: code decides facts about itself). Give the derivation with
`file:line`, what would falsify it, and a cheap command that settles it.

Where a request rests on a premise the evidence contradicts, say so in
the same turn, with the evidence and a corrected proposal, then proceed
only where the correction preserves authorized scope. Ask before changing it. Implementing a request whose stated premise
you have already disproved produces work that is correct against the
words and wrong against the goal.

Apply the kernel's "Ask, tell or just do" to each question before writing:

1. **Look first**: this conversation, the plan's §4 and §6, the newest session
   record, the code, the keys already present. Ask for access only after trying it.
2. **Read an order whole.** It covers its reads, checks, retries and follow-ups on
   the same target and the record edits it implies, never a recommendation that
   merely stood beside it. Any clear yes counts; ask for no sentence typed back.
3. **Take the recommendation** when it can be undone and is no ask case: build on
   it, mark it provisional, tell. Only resolve ambiguity yourself when both outcomes are
   immaterial and cheap to reverse. Consequential uncertainty takes precedence
   over cheap retries and routine bookkeeping. Expensive means a new dependency, a stored data format, an
   interface others use, or an approach days of work rest on. Ask about what users
   see or may do by default, dropping somebody's unmerged work, stopping something
   in use, and a branch, host or environment you cannot name for certain.
4. **Send what is left**, usually one question; list the choices you took as done.
   Accepting a record is no question. An open one stays a row in the plan
   (`protocol.grill`), and no hook, notification or new turn re-sends it.

The message before T3 work goes out before its spec, and is skipped only when the
owner already confirmed that scope or said not to ask. A finding from a reviewer or
a security pass is no licence to widen the scope: fix what is a defect in the
asked-for behavior, and record the rest as a residual.

A design that rests on an unproven fact about a device, a library or a service
is probed before it is argued: ten minutes of running it outranks another
review round on paper.

## Corroboration, batched instructions and owner rulings, in depth
<!-- reference-only -->

- **Corroboration counts only when it is independent.** A second
  verification, review or aggregation pass is independent only if it
  re-derives its conclusion from primary sources. Re-reading the artifact
  trail that produced the thing it checks (approvals, summaries, the
  narrative record) is a second vote from a reader fed the same evidence.
- A blanket instruction ("bump everything") does not cover an item a record
  marked decision-required: drop it from the batch and ask item by item, and
  plan a target for a hazardous item only as a proposal marked
  confirmation-required, never as a row a script will apply.
- Split a question so that the role able to measure rules the measurable
  parts and only naming or taste reaches the owner; settle a spelling now
  when it is "reversible until <increment>, expensive after". Recommend
  outright only the half that needs no domain answer: a change that is
  semantic rather than textual, such as a re-key that could re-parent data
  to the wrong subject, waits on the owner.
- A blocker inherited from a cited upstream ticket is re-verified against
  that source before it gates a plan; plan from the support end date, and
  re-test before the window closes.
- When a new owner statement contradicts an older owner ruling, the newer one
  wins. Act on it, record it beside the old one, and say in one line what it
  replaced.

## Neighbours

- `method.engineering-posture`: load when the question is sources of truth, how much context to load, whether structure earns its cost, integrating a change, or side effects at a boundary.
- `method.minimum-sufficient-work`: load when the question is how much work a task deserves, the owner's declared effort level, or how to cut increments.
