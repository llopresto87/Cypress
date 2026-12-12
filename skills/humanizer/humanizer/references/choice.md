# Choose between complete drafts

For a question about subtext, go straight to **What a reader can infer**.

Use the comparison below for competing versions, a blind editorial choice,
or a more intensive drafting pass. Skip this procedure for small repairs.
The user decides what can change. If alternatives are already supplied,
evaluate those versions directly.

For substantial new writing, create two complete alternatives from the
same brief, register, language, facts and available sample. Give one writer
the ordinary composition procedure. Give the other the alternative in
[the composition exercise](composition.md). Where independent contexts
are available, neither writer sees the other draft. An editor can see the
task and both plain texts, with order randomized and their methods hidden.
Do not show any source target, author's identity, judge votes or expected
winner. If using a single context, treat this as ordinary self-editing.
Never claim a blind assessment in that case.

## What a reader can infer

Use this when asked to test what comes across, even in a single draft.
Keep the author's intended meaning and any question meant to stay open
on a separate page. Give a fresh reader just the passage. Ask what they
think happened and which words led them there. Let them be unsure.
Use a separate reader for each version. If you already know the answer
and have no fresh reader, describe your own reading as such.

Read the response before deciding what to change. Suppose the author wants
us to realise the boy can read, but to wonder how long he's kept it quiet.

> “I thought you said there wasn't any pudding.”
>
> His mother folded the menu.

He might have seen a plate go by. Give him a difficulty he could only
have with the print.

> “What's the B doing in ‘lamb’?”
>
> His mother folded the menu.

Leave the menu folded. We still have no idea how long he's been reading.

When a reading misses the point, find the smallest detail that separates
it from the intended one. In nonfiction the source must supply that
detail. A reader's guess supplies no evidence.
If both readings belong in the piece, leave room for both.

### Optional local files

Run from the skill folder with UTF-8 text files and a new folder. The last
argument can be one passage or several separate files.

```sh
python3 -B scripts/first_read.py prepare readings intent.txt passage.txt
python3 -B scripts/first_read.py reveal readings
```

Between commands give each fresh context only the contents of its own
randomly named JSON file. Keep `private.json` and `answers.json` to yourself.
Record each response verbatim beside its ID in `answers.json`. The second
command checks the packets and returns the readings in input order alongside
the intent. The tool sends nothing and cannot ensure reader independence.
Keep private work local. Deliver only what the user asked for.

## When the user wants genuinely different versions

Read the accounts with the names covered. What does each speaker notice
first, what do they do about it, and where do they leave the reader?
Two wedding toasts can both open on a missing ring, send the same uncle
under a table and end on the same pun. Changing the uncle makes little
difference. If invention is allowed, a guest who kept the couple talking
during the search may have quite a different story to tell. In a factual
toast keep the documented events. Change the emphasis only as far as the
evidence and the occasion allow.

For a close check of several versions, run the optional offline comparison
on UTF-8 files. A voice sample can occupy one text slot when checking for
accidental quotation. Keep it separate from the brief.

```sh
python3 -B scripts/echoes.py brief.txt first.txt second.txt
```

The output pairs texts in input order, starting at 1. It locates shared
five-word sequences absent from the brief and repeated digit strings
absent there too. Punctuation, case and spacing are ignored. Overlapping
matches are merged within each text. Read the originals at those word
positions. Keep necessary terms and deliberate refrains. The tool misses
paraphrased events and can flag ordinary phrasing. Never revise to a score.

## Optional local handoff

From the skill folder, give the tool three UTF-8 files in the order shown.
Include all relevant requirements and the permitted voice sample in the brief.
Use a fresh, private output folder. This step only prepares files.

```sh
python3 -X utf8 scripts/compare_drafts.py prepare brief.txt ordinary.txt alternative.txt review-dir
```

Provide only the contents of `review-dir/editor.json` to a fresh editor.
Keep `private.json` and the writers' identities separate. The editor
reports A, B or tie and flags any needed correction. With a tie the tool
selects the ordinary draft. Substitute the returned choice for B below.

```sh
python3 -X utf8 scripts/compare_drafts.py resolve review-dir B
```

The tool checks that the packet is unchanged and prints the selected
draft. Review every flagged detail before delivery. The tool neither
sends material elsewhere nor makes any editorial judgment.

## Editorial decision

1. Compare each candidate to the brief in both directions. Inspect every
   assertion that became more specific. Place the claim beside the supplied
   evidence. A new spatial relation, narrower time span, implied intention
   or casual promise can change an otherwise faithful sentence. Eliminate
   the version with the more consequential content problem. If both need
   repair, accept neither as ready to send.
2. Read beside the intended reader. At the point where the message,
   perception or argument turns, decide whether the reader can follow it
   without a gloss. Prefer the version whose speaker has a reason to say it
   that way. Check the sentence before and the one after. A striking phrase
   that breaks the relationship or viewpoint costs more than it adds.
3. If a sample is supplied, match the relationship and register when relevant.
   Reject borrowing of its events or distinctive wording. Do not let the
   subject matter, archaic spelling or a conspicuous mannerism decide.
4. When there is no clear advantage, call a tie and keep the ordinary draft.
   Pick a complete version before editing. Avoid a composite assembled from
   appealing lines in both. Correct only a named remaining defect, check
   the facts once more and deliver only what the user requested.

For research, lock the preferred version before looking at previous scores.
Count ties under a fixed rule. A retrospective choice among old outputs is
exploratory and needs a fresh comparison before becoming a default.

## A second reading of alternatives

Use this extra pass only when asked to look closely at competing drafts.
Start with the line that made you favour one. What would have to be true
for the writer to say it? Try to imagine the evidence exactly as supplied,
with that line false. If you can, the line needs a source, a qualification
or a different way of making its point.

A photograph shows a row of empty hooks under children's names. “By June
they'd all learnt to hang up their own coats” would make a lovely last
line. The hooks would look just the same on the first morning of term.
When only the photograph is available, the names may be the more interesting
fact. Give the reader time to notice that each empty place belongs to someone.

In fiction, turn the question around. What lets the reader know? If two
scenes show a woman turning over a desk at auction and finding her initials,
the same discovery happens twice, even if one set of initials is in pencil.
For a genuinely different version, change how the knowledge comes out.

> The porter gave the drawer another tug.
>
> “Lift it a little on the left,” she said, from the back of the room.

Knowing a drawer's trick suggests familiarity. It cannot establish ownership
if the plot requires proof. Weigh the clue against what this reader must
understand. Preserve any uncertainty the author wants. Explain your choice
only to the extent requested.
