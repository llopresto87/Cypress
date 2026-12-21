# The English corpus

Use the 350 English training passages by 31 authors from 34 works. These
are historical texts attributed to named writers in Project Gutenberg.
The source frame contains 500 English passages from 50 works by 45 authors.
A seeded selection within authors and works produced 350 training, 75
development and 75 reserved passages. Each training record is 120–260
words taken from complete paragraphs. Editions and alternate names were
kept together. Original spelling and punctuation remain subject to
transcription errors. See the source identifiers and SHA-256 hashes in
each record. Rights metadata refers to the US.

The 12 passages in the close reading have 12 different authors. O01–O09
in corpus-observations.json give the exact support. O02 distinguishes
the limits of a claim from a personal doubt, O07 separates speech and
private response, O08 connects a reply to a decision and O09 shows why
explicit directions can help. These are examples. Never import facts,
period assumptions or vocabulary into a current piece.

The training file is in the seed checkout only, never in a plant, so the two
commands below work only there. From the skill directory, run python3 -B scripts/passage.py en to list
the nine topics. Add a topic for a verified example. For targeted retrieval
use python3 -B scripts/prose_tools.py select --language en --count 1.
The training file is assets/training-excerpts.jsonl. Consult
training-profiles.json only for a genre-specific question. Expository and
travel examples each have only one training author. Sentence boundaries
are approximate. No profile prescribes a style or proves authorship.
