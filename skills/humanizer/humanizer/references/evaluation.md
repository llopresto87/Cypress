# Reconstruction and evaluation

- [Scope](#define-what-the-experiment-can-establish)
- [Data separation](#keep-authors-and-references-separate)
- [Briefs](#build-two-brief-types)
- [Controlled comparison](#run-a-controlled-comparison)
- [Origin classification](#test-origin-separately)
- [Calibration and content review](#calibrate-judgments-and-review-content-consistently)
- [Editing restraint](#check-editing-restraint)
- [Outcomes](#record-separate-outcomes)
- [Acceptance and revision](#acceptance-and-revision)
- [Research basis](#research-basis)
- [Development rounds](#recorded-development-rounds)

## Define what the experiment can establish

Evaluate English independently. Separate period reconstructions, current
writing from detailed notes, sparse requests and editing. Fix acceptable
errors and a preference threshold per group before collecting results.
An English gain can be deployed here alone. A weak group keeps its own
prior method. Never project results from another language onto English.
If a subgroup emerged after inspection, test it on fresh work before
claiming an improvement. Verify the final installed version in context.


Treat reconstruction as writing from a brief while preserving content and
matching specified stylistic properties. A brief does not uniquely determine
the original wording. Exact lexical reconstruction can reward copying or
memorization. Keep content fidelity, style alignment, naturalness, correctness,
and lexical overlap separate. Do not call their weighted average a probability
of human authorship.

Distinguish editorial heuristics inherited from the source skills, descriptive
observations from the training corpus, hypotheses about instruction changes,
measured outcomes on locked comparisons, and human-reader validation. Use the
last label only when independent human readers actually participated.

The human-only corpus establishes examples and ranges. It cannot alone identify
features characteristic of AI relative to humans. Use generated drafts matched
on language, genre, task, and approximate length to make that comparison.

## Keep authors and references separate

Use the recorded split: 350 training, 75 development, and 75 test passages per
language. Keep the same primary author, aliases, and editions in one split.
Use training data for examples and rule design; use development data for
iteration. Keep test targets out of retrieval and instruction writing. Once a
test target affects a revision, relabel that evaluation as development or
acquire a new held-out set.

Author-disjoint splitting controls this project's example leakage. It does
not establish that a model has never encountered a public-domain work during
pretraining. Do not claim a clean pretraining holdout or proof of generalization
to unseen literature. Keep primary-author attribution and embedded quotations
distinct.

## Build two brief types

For each target, have a target-aware annotator record language, audience,
genre, viewpoint, the claims or events, exact protected details, uncertainty,
authorized invention, and a length range. Rewrite facts without copying
distinctive phrases. Omit title, author, source link, and recognizable opening.
Audit the brief against the target before generation.

| Brief type | Information supplied |
| --- | --- |
| Content-only | Facts/events, purpose, audience, viewpoint, coarse genre/register, length |
| Abstract reconstruction | Content-only fields plus paragraph movement, narrative distance, explanation density, and broad syntactic behavior |

Do not compare a content-only baseline with a richer reconstruction prompt and
attribute the difference entirely to the skill. Give every compared condition
the same brief. Treat brief adequacy separately: a draft cannot be blamed for
omitting a fact the annotator omitted from its instructions.

## Run a controlled comparison

Freeze the skill version and the brief before generation. Record model identity
when exposed, run date, available generation settings, context restrictions,
and output hashes. Never fabricate a sampling temperature or random seed when
the interface does not expose it.

Start fresh generator contexts that contain only the task brief and the
assigned condition. Prohibit target lookup and access to source records.
Include a minimal writing instruction when estimating the skill's added value
over basic prompting. Retain the previous selected version when testing a
revision, and the original language-specific skill when claiming improvement
over the attachments. State which contrasts a round omits. For attribution to
individual changes, remove one component at a time; a block deletion also
changes instruction length and salience.

Lock all outputs before comparison with the target. Randomize opaque A/B/C
labels separately for each item before independent judging. Do not tell judges
which draft used which skill or what the expected winner is. For direct
naturalness comparisons, include the exact human passage as another anonymous
candidate with the same concise reading context and coarse genre as every
version. Keep the full content brief and scoring units in a separate content
task when isolating naturalness. Do not label the original as human or
modernize it. Reserve labeled source inspection for a separate source-only
brief review. Keep faithfulness to supplied requirements separate from
similarity to target details the brief did not supply.

If the task normally provides a sample of the intended voice, test four
conditions. Cross earlier and revised instructions with the presence or
absence of a separate voice sample. Keep the notes identical. Use a different
passage and check for repeated source wording. Never draw examples from the
test split. Report the sample condition as a study of supplied context, since
it deliberately shares authorship with the target. Keep the no-sample
condition separate. Treat notes as evidence and preserve uncertainty.

## Test formatting, punctuation and pace independently

For composition, withhold the original paragraph count when the writer
should choose the breaks. For editing, include already good controls and
protect literal values. Compare changed words and changed whitespace
separately. To isolate a formatting effect, keep all the words and marks
fixed, then compare the passage with one break moved, added or removed.
Keep unchanged outputs in the denominator. Randomize order and rate ease
of visual navigation separately from the rhythm of the reading.

For a restoration study, mask only the target marks. Retain numeric
punctuation. Require exact alignment and report hits, extras and misses.
Editorial equivalence cannot be decided by matching a particular edition.
Describe any windowing rule that filters the size of source paragraphs.

## Test origin separately

Use fresh origin-classification contexts containing individual texts, without
briefs, source metadata, condition labels, competing versions or announced
class balance. Do not show two versions of one selected passage in a context.
Declare whether isolation is by passage, work or author; do not silently treat
these as interchangeable. Prespecify the generation subset before seeing
outputs, and match language, genre, task and approximate length across origins.

Record a probability estimate, an uncertain option, confidence, a short textual
basis and specific source recognition. Treat these as subjective judgments,
not certified probabilities. Preserve raw predictions. Average repeated
exposures within source before scoring, and give the human and generated
classes equal weight. Repeating one human passage does not create new human
sources. Report accuracy, threshold conventions, AUC, inverted discrimination,
false alarms, misses, abstention and recognition separately.

Report prespecified sensitivities excluding recognized or substantially
overlapping sources without deleting primary observations. A recognition-
negative self-report does not establish a clean pretraining holdout. Keep
human-derived editing outputs out of claims about newly composed prose.

Match era, editorial treatment and excerpt completeness when isolating stylistic
origin cues. Preserve original historical text in an archival comparison, but
report spelling, punctuation and unresolved excerpt references as possible
confounds. If recognition exclusions remove every source in one language,
mark that language and any required balanced-language estimate undefined.
Do not replace the missing evidence with more ratings of the remaining texts.
For a claim about contemporary writing, collect documented contemporary human
texts for the same task population; historical reconstructions alone cannot
establish that claim. Keep the future evaluation set outside instruction design.

## Calibrate judgments and review content consistently

Prepare and independently audit controls before generation: exact human prose,
faithful paraphrases, isolated semantic changes and mechanical versions that
preserve meaning. Keep calibration gold and provenance out of judging packets.
Use separate, unambiguous human/model controls for origin classification;
do not assign a pure-origin label to a mixed human-derived edit.

Freeze required control performance before judging. Retain every panel and
all failures. Do not discard unfavorable panels, change gold after seeing
scores, or repeat judgments until they pass. Define how both candidate-level
and case-level semantic flags enter calibration. Keep failed-calibration
outcomes visible and block the claims that depend on those checks.

Prespecify symmetric content-review coverage. A full three-panel design can
rate every condition, generation and human anchor under new labels, using the
full brief and units but no prior judgments or condition mapping. Count
positive panels, not the number of listed issues, for consensus error flags.
Report affected texts and distinct source passages separately. Keep all
original statuses and any-panel, majority and unanimous sensitivities.

Review proposed defective units separately against the frozen source, brief
and annotation only, without generated texts, condition labels or scores. A
rejected proposal changes no original status. Apply a confirmed narrow
annotation exclusion consistently to every version and retain an all-unit
sensitivity. A defect that would change the writing task blocks that release
decision; do not repair the task after seeing its outputs. Keep calibration
gold and false-alarm rules frozen. Do not convert content review into a new
style vote.

## Check editing restraint

Test both intact prose and matched inputs with documented stylistic defects.
Audit that planted defects preserve substantive meaning before asking for
edits. Permit an unchanged result. Record new semantic errors, unnecessary
changes, exact preservation, and whether the actual defects disappeared.
Do not count a superficial phrase replacement as successful repair when the
underlying redundancy or empty explanation remains. Keep editing and new
composition outcomes separate.

## Record separate outcomes

| Dimension | Record |
| --- | --- |
| Content fidelity | Supported claims retained, material omissions, contradictions, invented details, altered qualifications |
| Style alignment | Viewpoint, distance, register, information density, paragraph function, sentence movement, ending behavior |
| Naturalness | Idiom, coherence, plausible emphasis and rhythm for this genre |
| Correctness | Actual grammar, agreement, tense, and reference errors |
| Lexical overlap | Longest exact token span and 4-/8-gram overlap, interpreted as possible copying/memorization |
| Across-output repetition | Reused openings, paragraph templates, stock transitions, endings |
| Origin discrimination | Separate individual-text judgments, uncertainty, source recognition and classifier error |

Use a simple anchored 1–5 scale for subjective dimensions only when needed:
1 = pervasive failure, 2 = major defects, 3 = mixed but usable, 4 = strong with
minor defects, 5 = consistently effective. Require a concrete example for an
extreme rating. Report material fidelity errors independently; a high style
rating cannot erase one.

Use `scripts/prose_tools.py compare` for transparent descriptive measurements.
Do not treat punctuation, lexical diversity, or sentence-length similarity as
sufficient measures of style. A long exact span warrants review, not an
automatic accusation. Shared names and necessary technical phrases can explain
some overlap. Thresholds used for review are operational choices, not validated
authorship boundaries.

Report item counts, author/work counts, languages, genres, and exclusions. For
larger studies, analyze paired differences and uncertainty at the author level;
passages from one author are correlated. Separate language and genre results.
Do not announce improvement from a small unblinded internal pilot.

For successive rounds, retain the previous version as a frozen comparison.
Define the release guard before generation. A target-aware annotator may
partition the brief into explicit content units before outputs exist; judges
then mark equivalent preservation, alteration, omission, and contradiction.
Keep these annotations out of generator inputs. Report unsupported additions
and material errors separately, and do not silently discard inconvenient
annotation defects after judging. Use two independent blinded ratings when
feasible and report disagreement. Keep all original ratings when obtaining
an additional blind review of disputed material errors.

## Acceptance and revision

Reject a draft with a material contradiction, fabricated nonfiction detail,
or changed obligation until corrected. Check length and required format.
Use style defects to propose the smallest instruction change, then freeze the
next version and repeat on fresh development items. Keep failures in the record.
Do not repeatedly tune on the same test examples.

Treat a small development round as an implementation check and a source of
failure cases. Passing an operational release guard does not validate all
1,000 reconstructions, prove
improvement over the source skills, or establish that output is indistinguishable
from human writing. Actual human-reader judgments and broader contemporary
genres remain separate evidence requirements.

For a low-discrimination claim, define the reader/model population, task,
language scope, equivalence margin, uncertainty procedure and required
non-abstention before measurement. Require the relevant uncertainty interval
to lie wholly inside the chosen equivalence region. An interval containing
chance, a nonsignificant difference, or a judge that mostly abstains does not
establish equivalence. Report the scope of any finite-test result. Do not
promote an operational cutoff from one development round into a universal
human-perception threshold. Model judgments do not substitute for collected
independent human-reader evidence when the claim is about human readers.

## Research basis

- [Mir et al., 2019](https://aclanthology.org/N19-1049/): separate style,
  content preservation, and naturalness; the paper's task is sentiment transfer,
  not validation of this skill.
- [Wegmann and Nguyen, 2021](https://aclanthology.org/2021.emnlp-main.569/):
  content-controlled style evaluation and limits of shallow measures.
- [Jacovi et al., 2023](https://aclanthology.org/2023.emnlp-main.308/):
  publicly available benchmarks and opaque pretraining complicate contamination
  claims.
- [Liang et al., 2023](https://arxiv.org/abs/2304.02819): detector errors on
  tested non-native English writing. Do not generalize to other populations.

## Recorded development rounds

Read [the English decisions](development-record.md) for local choices
and limits. The older bilingual instructions are archived separately
with the research evidence and have no role in composing an English piece.

## Testing English accounts of what happened

Before reading the answers, list who made each claim, who heard it if
known, and what the speaker can still be unsure about. Check the indirect
object of each reporting verb. A person can report the result without
having told the narrator personally. Score the truth of the report and
the clarity of its reference separately. Include cases in which naming
a person again helps a reader after a paragraph break.

Compare all attempts for the same request. Keep necessary repetition in
portable labels distinct from unrequested agreement on an event. A second
blind reader sees the reverse order. Use the same candidate texts against
both the earlier method and the request alone. Drop a whole request at a
time when checking how much a single topic affects the result.
