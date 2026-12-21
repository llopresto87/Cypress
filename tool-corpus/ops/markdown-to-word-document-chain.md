# Tool: markdown-to-word-document-chain

> Project-agnostic capability notes, kept in the seed's tool corpus
> (`tool-corpus/README.md`). Orientation for a reusable tool chain,
> **interface only**: the three links of the chain, the stop-don't-guess rule,
> the layout rules and the verifier's checks are stack-neutral; the letterhead,
> the manifest, the document codes and the locale are the project's.

## 0. Identity

- **Category:** ops
- **Name:** markdown-to-word-document-chain
- **Language / runtime:** a generator in any language with a word-processing
  document library; an office suite installed for the headless re-open; a
  verifier that reads the produced document's structure.
- **Stability:** **blueprint, interface only**: the chain ran in practice to
  produce signable documents, and the incidents below were measured there; no
  implementation ships here. A converter of this kind was observed being
  rebuilt from scratch several times in another project and lost each time,
  which is why the contract is kept.

## 1. What it does

Turns Markdown sources into word-processing documents that someone will sign
or send, through a chain of three links, each catching what the others cannot:

1. **Generator:** converts a fixed Markdown subset into the document, on the
   project's letterhead, and **stops** on anything outside the subset.
2. **Headless re-open:** opens every produced file in an office suite without
   a display, to prove the file opens.
3. **Structural verifier:** reads the produced document and compares its
   structure with the source.

A file can pass the generator and the re-open while it has lost content: a
missing letterhead, a broken image placeholder, a table running past the
margin, fewer tables than the source. Only the verifier sees those, so it is
mandatory, never an optional third step.

## 2. Interface & invocation

```
doc-generate <source.md> --manifest <manifest> [--build-date <yyyy-mm-dd>] [--footer <text>] [--owner <name>] --out <doc>
doc-reopen   <doc> [<doc> ...]
doc-verify   <doc> --source <source.md> [--footer <text>] [--owner <name>]
```

- **Title and document code come from a manifest**, looked up by the source's
  file name: never passed on the command line and never inferred from the
  text. A source with no manifest row stops; the remedy is to add the row.
- **`--build-date`** makes a resumed round reproduce the same document.
- **Footer and owner flags pair:** each one the generator takes has a twin on
  the verifier, and the verifier checks the pair in both directions (a flag
  given and absent from the document; a value in the document with no flag),
  each with its own code.
- **Exit codes:** the durable-gate grammar (`skills/toolcraft`): 0 clean, 1
  finding, 2 declaration or usage invalid, 3 could not run, 130 cancelled; the
  failure class is a tag in the message, and the chain stops at the first
  non-zero link.

## 3. Approach / algorithm

**The supported subset:** headings, paragraphs, bold, inline code, bullet
lists, fenced blocks and tables. The generator **stops** on everything else:
numbered lists, block quotes, horizontal rules, links, images, raw HTML,
italics, strikethrough, a table with ragged rows or without a separator row,
and a source that produces no paragraph at all. When a stop names a value, the
cause is nearly always the value itself (square brackets read as a link, for
instance), and the remedy is to wrap it in backticks. The generator is never
widened to swallow the case, and the check is never dropped: a signable
document missing a line is worse than a failed conversion.

**Layout:**

- page size, margins and usable width in DXA (twentieths of a point); tables
  sized in DXA and summing exactly to the usable width, never in percentages;
- header and footer on every page;
- brand images: a missing image stops the run; images are re-extracted from
  the reference letterhead document and checked byte for byte against it;
- consecutive prose lines merge into one paragraph, and a blank line closes
  it;
- spacing comes from one table in the generator (for example 6 pt after a
  paragraph, 3 pt between list items, 10 pt after a table);
- **never two tables back to back:** the word processor merges adjacent
  tables and imposes the first one's columns on the second, so the generator
  always emits a paragraph between them.

**Headless re-open:** open every produced file with the office suite in
headless mode and fail on a non-zero exit. Observed in practice on Windows:
launch the suite's **console launcher** (`soffice.com`), not the GUI binary
(`soffice.exe`); the GUI binary detaches at once, converts nothing and returns
an empty exit code, so a check built on it passes without checking. Confirm
the launcher names against the office suite's command-line help when
adopting; no fetch confirmed them for this page.

**Structural verifier:** check the letterhead is present, no image is a broken
placeholder, every table fits within the margin, and the counts it reads
(tables first among them) match the Markdown source.

**Templates and placeholders:** substitute values on copies of templates,
never in place. At the end of a round, search every produced document for an
unresolved placeholder; the search must find nothing.

## 4. Portable vs blueprint

- **Portable (carry over):** the three-link chain; the subset and the stop
  rule; manifest-sourced title and code; the build-date flag; paired flags
  checked in both directions; DXA layout; the paragraph between tables; image
  re-extraction with a byte check; the console launcher for the re-open; the
  verifier's structural checks; copy-then-substitute and the end-of-round
  placeholder search.
- **Fill in per project:** the letterhead and its images; the manifest; the
  document codes; the spacing table; the locale; the verifier's failure codes.

## 5. Pitfalls and sharp edges

- **Generate and re-open both pass on a damaged document.** The verifier is
  the only link that compares against the source.
- **Two adjacent tables become one** with the first one's columns.
- **The GUI launcher's empty exit code** reads as success.
- **Widening the generator to clear a stop** converts the next malformed
  value silently.
- **Substituting in a template in place** corrupts the template for every
  later document.

## 6. Tests that cover it

Nothing was mined. Build, with the implementation: one source per
out-of-subset construct, each asserting the stop and its message; a source
with no manifest row; two tables in a row (a paragraph between them in the
output); a table whose widths sum to the usable width; a document with the
letterhead removed, an image replaced by a placeholder, a table widened past
the margin and a table dropped, each failing the verifier and passing the
generator; a footer flag given to the generator but not the verifier, and the
reverse; a leftover placeholder found by the end-of-round search.

- **How to run the tests:** `<the plant's test command for its implementation>`

## 7. References & neighbours

- **Related tools:** `tool-corpus/ops/csv-to-self-contained-html-report.md`
  (the HTML counterpart for a report many hands write).
- **Seed agents:** `agent-corpus/report-editor.md` (re-cuts a finished report
  for another reader).
- **Sources:** distilled from practice; no external URL.

## 8. Changelog

- 2026-11-20: created as an interface-only blueprint from a document chain
  that produced signable documents, with the incidents it measured, and
  corroborated by a converter another project rebuilt several times.
