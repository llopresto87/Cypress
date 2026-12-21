---
name: explain-simply
description: "Owner-opened only (/explain-simply [decision], eli5 this decision, or in own words asking for one explained): explains a pending decision under eight fixed headings for a reader who never saw the thread, facts read in this turn. Never on the agent's own initiative, nor in a worker."
disable-model-invocation: true
argument-hint: "[which decision; empty = every pending decision]"
id: skill.explain-simply
tier: 2
kind: skill
origin: seed
title: explain-simply (eli5) — the owner-opened, fixed-structure explanation of a decision the owner must take
owns:
  - explain-simply.invocation
  - explain-simply.pending
  - explain-simply.structure
  - explain-simply.rules
requires:
peers:
  - protocol.deliver
  - method.decision-economy
  - skill.humanizer
load_when:
  - "the owner opens /explain-simply, eli5 this, eli5 the decision"
  - "eli5: explain this decision, explain what I am deciding, explain it properly"
  - "eli5: I don't understand what I'm deciding, what is the question"
  - "eli5: what does this option mean, what changes if I say yes"
prevents: A decision put to the owner as a terse bullet in internal ids, then re-explained by analogy, so the owner asks again and again and finally answers a question they could not read, on facts nobody checked that turn.
est_tokens: 2170
---

# explain-simply

A decision put to the owner as a terse bullet, in internal ids, cannot be answered. `protocol.deliver` owns the explanation a choice gets when it is first asked, its numbering, and the exact identifiers it names (`deliver.numbered-decisions`). This skill is the full form, used when the owner asks for it. It adds four things: who opens it, which decisions count as pending, the eight headings, and the verify-first rules.

## Only the owner opens it (`explain-simply.invocation`)

- The owner opens it in one of two ways. One is typing `/explain-simply` where the host has commands, or the trigger word ("eli5 this decision"), optionally followed by which decision. The other is asking in their own words for a decision to be explained ("explain it properly", "what am I deciding"). The second is the moment `protocol.deliver` calls an explanation that fell short; answer it in this structure. Every `load_when` phrase above carries the skill's own name or its trigger word, so the router never selects it from a passing phrase: an own-words opening is the session's act on the owner's request, not a router match.
- An agent never opens it on its own initiative, even when its own explanation was poor. When the agent puts a decision to the owner, `protocol.deliver` applies, not this skill.
- A worker never applies it. A worker has no owner in its loop: it returns the decision in its handback, and the session explains it when asked.
- The harness field `disable-model-invocation` (frontmatter above) stops the harness from opening the skill by itself, the session's own call included: on an owner request that is not the slash command, the session reads this node's file and answers from it. The field rides in this node because the projection is a verbatim copy (`install.sh` `project_skills`); a field placed only in the projection is lost on the next install. It does not stop the graph router: a router load in the main session counts as an opening only when the owner asked.

## Which decisions are pending (`explain-simply.pending`)

With a named decision, explain that one. With no argument, explain every decision awaiting the owner, most recent first, found in these three places and no others:

1. Every choice this session put to the owner that has no answer yet. That includes a choice relayed from a worker's handback (an open question, a `recommended_next` that needs a go).
2. Every material assumption the session took in the owner's place (`method.decision-economy`). The owner never saw it, so it is a decision still owed.
3. When earlier context was compacted, or the session is new: the newest "Paused state" block of the newest record in `docs/graph/plans/sessions/`.

When none is found, say so in one line that names the three places checked, and ask the owner to name the decision. "Nothing pending" without the places is not an answer.

## The structure (`explain-simply.structure`)

One self-contained block per decision. The same headings, in this order, every time. Each block repeats its own context; none points at another. Each heading answers its own question for a reader who has seen nothing else. A heading that does not apply says why in one sentence ("Nothing outside this file changes"). It is never dropped, and never filled by restating another heading.

1. The decision: one sentence at the top, a yes/no or A/B question answerable in one word. It names the thing itself, not its id.
2. What this is: plain words. Every term, tool, file, pipeline and id is defined where it first appears.
3. Where it lives and what it touches: the system, file, pipeline or environment, and who else sees or depends on it. Add one line on what it does NOT touch.
4. How it works today: one concrete example with real values taken from the code, spec or record.
5. If yes / if no: what concretely happens, or what the owner will see, under each option, in sentences.
6. Cost and risk of each: honest, no cheerleading. Say whether each option can be undone later, and at what cost.
7. Recommendation: one or two sentences, with the reason.
8. Reply with: the exact words to answer, and what the agent does next on each. Say what happens if the owner does not answer: what waits, or which state stays in place.

Before sending, reread each block as the owner. Having read only this block, could you reply in one word and say what will change? If not, a heading falls short of its question. Fix it before sending.

## The rules (`explain-simply.rules`)

- **Write for a stranger.** The reader has not followed the thread and has never seen the internal names. A finding or row label, "the second one" or "as above" appears only restated in full on the spot.
- **Verify before explaining, within a bound.** The facts that carry the decision sit in headings 3, 4 and 5: where it lives, what it does today, what changes. Read each one in this turn from its one authoritative source: the spec contract, the code lines, or the record (`method.decision-economy`). One read per fact. A subagent's report, a summary, earlier conversation and the worked example below are leads, never facts to relay.
- **`not verified` is narrow.** It marks a fact whose one read did not settle it. It names the source that would settle it and why that was not read now. It never covers a fact that one read of a named file would settle.
- **When the core cannot be verified, say so.** If heading 4 or the change in heading 5 is not verified, open the block with "I cannot explain this decision reliably yet". Name the missing fact and the read that settles it, and give no recommendation.
- **Concrete first.** An analogy may follow the concrete explanation. It never replaces it.
- **No table** unless it compares options on identical axes.
- **Length follows completeness, never a target.** There is no word count to reach. A block far under 150 words usually misses an element. One far over 350 usually hides a second decision, which becomes its own block.
- Decision numbering and the reply-by-number habit stay where they live (`deliver.numbered-decisions`); this skill explains an item, it does not renumber it.

## Worked example (an illustration of shape, not a template)

Its wording belongs to this one decision; never copy its phrases into another. Its facts were true of one project on the day they were read and are not evidence now: a later explanation of the same kind of decision reads its own sources again.

The failure that created this skill: a decision was offered as one terse bullet in internal ids ("evidence pack: name the tool images and pin state in the provenance file"), then "explained" with an analogy, and the owner had to ask for it three times. The same decision in the structure:

> **The decision.** Should the release evidence folder list which scanner image ran each check? Yes or no.
>
> **What this is.** The evidence folder is what the customer reads after a security-checking pipeline run. One file in it, the provenance file, says what was scanned and with what. A scanner image is the container that runs one checking tool.
>
> **Where it lives and what it touches.** Only the provenance file and its machine-readable twin in that folder. The customer reads them. It does not change what is scanned or any result.
>
> **How it works today.** The file lists each scanned repository's commit, the deployed stack and the toolbox. It does not list the scanners.
>
> **If yes / if no.** Yes: one line per scanner image, with its id and whether it is pinned, so the customer can see which scanner version produced a result. No: that stays only in the internal run records.
>
> **Cost and risk.** Yes costs a small change to the file generator and its tests, and shows the customer any unpinned images. No costs nothing now, but a customer question about a result needs the internal records. Either choice can be reversed later by one more small change.
>
> **Recommendation.** Yes: an audit claim should name the tool that made it.
>
> **Reply with.** "yes": I add the lines and their test. "no": I leave the file as it is. No answer: the file stays as it is and the question stays open.

## Neighbours

- `protocol.deliver`: owns decision numbering, exact identifiers and the first explanation of a choice.
- `method.decision-economy`: when a question is the owner's to decide; one authoritative read per fact.
- `skill.humanizer`: when the explanation still reads machine-written.
