# Tool: csv-to-self-contained-html-report

> Project-agnostic capability notes, kept in the seed's tool corpus
> (`tool-corpus/README.md`). Orientation for a reusable tool, **interface
> only**: the input form, the value rules, the run contract, the reader and
> writer rails and the page-security rules are stack-neutral; the report's
> block types, vocabularies, stylesheet and components are the project's.

## 0. Identity

- **Category:** ops
- **Name:** csv-to-self-contained-html-report
- **Language / runtime:** any language with a strict CSV reader, a SHA-256
  and an atomic file replace; the source tool was a stdlib-only Python program.
- **Stability:** **blueprint, interface only**: the source tool ran in
  practice and its design was recorded in decisions and a spec, but it shipped
  without tests by an owner waiver, so the seed carries the contract and the
  algorithm, not code it cannot call proven. §6 states the cases an adopting
  build starts from.

## 1. What it does

Builds a **single, self-contained HTML report page** from CSV files that
people, or subagents, write by hand. Authors never write HTML: they fill rows
in a long-form CSV, briefed from one reference page, and the generator owns
every byte of markup, the stylesheet and the security headers. The page opens
from `file://`, makes no external request, and can be mailed or attached as
one file.

The problem it solves is a report that many hands write: hand-written HTML
drifts in structure, smuggles markup, and cannot be checked; a CSV of
(block, field, value) rows can be validated cell by cell, and the generator
can refuse what it does not understand.

## 2. Interface & invocation

```
report-build <page.csv> [<page.csv> ...] --index <index.csv> --out <report.html>
report-build --check-fidelity <page.csv> <report.html>
```

**Input form.** One CSV per page, in long form, with the header exactly
`block type, block id, field, value`:

- one row sets one field of one block; a block's rows are contiguous;
- page order is the order of each block's first row;
- rows wider than four cells exist only for table header and table row cells;
- the index page is a CSV of the same form.

**Value rules** (the reference page states them for authors):

- a value is plain text with four inline markups: code, bold, italic, and a
  link whose target is `https`, `http`, an in-page anchor or a relative path;
- a blank line separates paragraphs; lines starting `- ` or `1. ` are lists;
- an optional field left empty vanishes from the page; a required field left
  empty is an error whose remedy says "write 'not recorded'";
- anchors are `f-<ID>`, with every character outside `[A-Za-z0-9_-]` replaced
  by `-`; a link to an anchor no block defines is an error;
- a field with a vocabulary (a severity, a status) takes exactly one of its
  values.

A **quoting table** on the reference page tells hand-writers when a value must
be quoted (it contains a comma, a newline, or starts with `"`), and warns
that a spreadsheet in a locale whose list separator is `;` exports with `;`
between cells.

**Run contract and exit codes:**

- **0:** the page was written; the run prints its counts (pages, blocks,
  findings per class).
- **1:** the CSV has errors. The run lists **all** of them, each with row,
  field, problem and remedy, and writes nothing.
- **2:** usage, an unreadable file, a refused output path, an unreadable or
  invalid reference page, or a refused stylesheet.
- **3:** the page could not be written.
- A misplaced quote stops the checking of later rows (the reader cannot know
  where the next row starts) and says so.
- A leading byte-order mark is accepted silently; blank lines are ignored;
  duplicate section titles get distinct anchors; markup outside the four
  inline forms stays literal text and earns a warning.

**Fidelity check** (`--check-fidelity`): every value of the CSV is present in
the page, defined over the page's **visible text**: text nodes outside
comments and outside `script`, `style`, `title`, `template`, `noscript`,
`noembed`, `noframes` and `hidden` subtrees; a value that exists only as a
link target is searched in attributes. It is a presence check only.

## 3. Approach / algorithm

**Schema from one reference page.** The block types, their fields, which are
required, and each vocabulary live in marked tables on one reference page,
which the generator parses on every run. A missing marker or an unknown
column is exit 2 before any CSV is read. Authors and the generator read the
same page, so the brief and the parser cannot drift.

**Reader:**

- strict UTF-8; one leading byte-order mark removed;
- the CSV reader in strict mode, with its cell-size limit set explicitly;
- a record cap and a byte cap checked before parsing;
- CR and CRLF inside a cell normalised to LF;
- a refused-character check reporting the code-point position;
- a linear-time inline-markup parser (no backtracking regex over author text).

**Refused characters.** Refuse, never strip: C0 controls except tab, LF and
CR; DEL and the C1 controls; zero-width characters; bidirectional controls and
isolates; U+FFF9 to U+FFFB (interlinear annotation); a byte-order mark
anywhere but first; the tag block; and the supplementary variation selectors,
keeping VS15 and VS16, which emoji presentation uses. The rule for admitting a
character to the set is "no legitimate use in this document class, and a
known smuggling use". Stripping is refused because a reordering control can
flip a verdict as it is displayed while the fidelity check still finds every
value present. Error text shows a refused character as `<U+XXXX>` and
truncates the quoted value at 60 characters.

**Writer** (the only code that writes to disk):

- the output name ends `.html`, its directory exists, and it is not an input
  (compared by real path and by same-file identity);
- write to an exclusive temporary file in the output's directory, mode 0600,
  fsync, then replace the output atomically; never read or remove a leftover
  temporary file from an earlier run;
- find the reference page and the stylesheet relative to the generator's own
  file, never the working directory.

**Page security:**

- a `Content-Security-Policy` meta element immediately after the charset:
  `default-src 'none'; style-src 'sha256-…'; script-src 'sha256-…'; base-uri 'none'; form-action 'none'`,
  with each hash computed from the exact text the generator emits;
- `<meta name="referrer" content="no-referrer">`;
- the stylesheet inlined verbatim; no inline `style=` attribute, no inline
  event handler, no `javascript:` URL anywhere;
- the stylesheet and scripts may carry no CR and no NUL, refused with exit 2:
  the source tool's reason is that the browser normalises line endings in the
  page before the policy hash is compared, so a CR in the emitted text breaks
  the hash (confirm against the current HTML standard when adopting).

**Derived-artifact policy:** the CSV is tracked and the HTML is not; output
bytes are deterministic for the same input; an external secret scanner runs
over the CSV and the HTML before commit. The generator has no check-only mode,
no `--force`, and no secret detection of its own.

## 4. Portable vs blueprint

- **Portable (carry over):** the long-form input; the value rules; the
  all-errors-or-nothing run contract; the reader rails; the refused set and
  refuse-never-strip; the writer rails; the CSP and referrer rules with hashes
  of the emitted text; the schema-from-reference-page rule; the fidelity
  check and its limits; the derived-artifact policy.
- **Fill in per project:** the block types and fields; the vocabularies; the
  stylesheet and components; the caps; the remedy text and its language.

## 5. Pitfalls and sharp edges

- **The fidelity check shares the reader.** A mis-parse drops or alters a
  value on both sides, and the check passes. It proves presence, never
  correctness, and it is no tamper check.
- **Abuse cases are framed by actor.** The outside actor is whoever wrote
  quoted text that reaches the CSV (a finding copied from a scan, a message):
  the refused set and the escaping are for them. The inside actor is the
  person running the generator. Not findings, by that framing: an output path
  the invoker can write anyway, a symlinked input, `../` in a relative link.
- **A misplaced quote hides later errors.** Fix the first reported row and
  re-run before trusting a short error list.
- **Review in a browser.** Open the page from `file://` and confirm the
  console shows no policy violation; a hash computed over text that differs
  from what was emitted blocks the stylesheet silently.

## 6. Tests that cover it

The source tool shipped without tests by owner waiver, so nothing was mined.
An adopting build starts from: one CSV per error class (required field empty,
dangling anchor, vocabulary miss, wide row outside a table, misplaced quote,
each refused character, a mid-file byte-order mark) asserting the error line
and that nothing was written; a clean CSV asserting byte-identical output on
two runs; a page whose CSP hashes match the emitted stylesheet and script; an
output path equal to an input (refused); a stylesheet with a CR (exit 2); a
fidelity run that finds a dropped value.

- **How to run the tests:** `<the plant's test command for its implementation>`

## 7. References & neighbours

- **Seed templates:** `templates/findings-report.template.*` (the report form;
  this tool is a generator for pages of that kind).
- **Seed agents:** `agent-corpus/report-editor.md` (re-cuts a finished report
  for another reader).
- **Related tools:** `tool-corpus/ops/outgoing-tree-secret-gate.md` (the
  secret scan run before commit).
- **To confirm when adopting:** the Unicode ranges of the refused set, the
  HTML standard's input-stream preprocessing, and the CSP hash-source form;
  the source tool's design states them, and no fetch confirmed them for this
  page.
- **Sources:** distilled from practice; no external URL.

## 8. Changelog

- 2026-11-20: created as an interface-only blueprint from a report generator
  whose design was recorded in decisions and a spec; it shipped without tests
  by owner waiver, so no code is carried and §6 states the cases to build.
