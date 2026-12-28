#!/usr/bin/env python3
"""spec-lint: mechanical proof that "specs are executable" (kernel §3.1).

The spec rule says every functional contract names the evidence that proves
it: a `test` contract (and every contract of a legacy spec) maps to at least
one test, which reuses or covers the contract's stable UPPER_SNAKE_SLUG, and a
run, review or covered contract owes its declared evidence. Two passes make
that a gate instead of an aspiration:

  SHAPE — every spec on disk, whatever its status:
  - contract slugs are unique within the spec;
  - a §9 acceptance criterion that "maps to" a slug maps to a declared one;
  - a SIGNED spec (required signers ticked in §0) or a LIVE one
    has a §10 test-mapping row per contract — the specify exit condition,
    checked rather than promised;
  - a live spec carries its sign-offs, EXCEPT a back-written one, which had no promotion to sign and is refused if it carries them (a promotion nobody signed);
  - an `implemented` spec has no §10 row still `red` or `pending`.

  COVERAGE — live specs only (status active / implemented / back-written):
  - every contract must appear in >=1 test file, in its code: a test name,
    a case label, a string or a docstring. A slug only a comment carries is
    a WARN naming the file and never coverage (see comment_spans);
  - a slug appearing in tests but in no live spec is drift (renamed or
    retired contract still asserted somewhere) -> WARN;
  - live contracts + ZERO matching test files is a green lie
    (kernel §3.5) -> FAIL loudly, never a vacuous pass.

A draft is shape-checked and not counted for coverage: it turns active in
the change that lands its RED tests (test-first COMMIT), so a spec in
authoring never reports uncovered. Leaving it out is said out loud: the
headline names every draft it did not coverage-check, and a draft whose
slugs the tests already carry, and no live spec declares, is a WARN, because
its RED landed and the promotion did not. Status is read from frontmatter first —
the schema's single home — and from a body `**Status:**` only when the
frontmatter has none (the template's body line says "see frontmatter").

SLICE — `--slice SLUG...` is a reader, not a check. It prints only what one
contract needs, so a worker briefed on a slug loads that and not the whole
spec: the `### Contract:` or `### Failure:` block up to the next heading of
the same or a higher level, the slug's §10 row(s) each under its table
header, and with --refs `file:line` pointers to the §6/§7 headings the block
cites. --body adds matching §9 criteria and the bounded text of each
reference, once per source line. --lines prints `file:start-end` ranges
instead of text. Headings inside ``` or ~~~ fences are text (the CommonMark
fence rule grill-lint uses). A slug declared in several specs is sliced from
each, with a stderr note naming every file. If any one spec repeats a
requested slug, report the conflicting lines and omit that slug everywhere.
Exit 0 for all slugs found, 1 for missing or ambiguous slugs or misnamed
specs (unaffected slugs still print), 2 for usage errors.

FORM — a spec whose §0 reads `- **Contract form:** kinds` gives each contract
a `- **Check:**` line of kind test, run, review or covered, and each kind owes
its own evidence (see FORM_RE below). A test contract there is linked by a §10
Covers cell, not by its slug in test code. A spec with no Check line lints
exactly as described above; when any spec uses the form the run prints
`contracts by kind: ...`, counts only.

DISCOVERY — a spec is `specs/SPEC-*.md`. Every other Markdown file in the
specs directory, apart from its index and readme, is a misnamed spec: a FAIL
naming the file, because the pattern alone skipped it and reported a pass over
an empty set.

Installed at docs/graph/spec-lint.py by install.sh (like graph-lint.py).
Dependency-free. Set TEST_GLOBS for the project's layout.

Usage:
  python3 docs/graph/spec-lint.py           # gate: exit 1 on a defect
  python3 docs/graph/spec-lint.py --list    # dump contract -> tests map
  python3 docs/graph/spec-lint.py --warn    # report but always exit 0
  python3 docs/graph/spec-lint.py --slice [--refs [--body]] [--lines] SLUG...
"""
from __future__ import annotations

import posixpath
import re
import sys
from pathlib import Path

# ---- project configuration (edit these when installing) -------------------
# TEST_GLOBS is an owner fact, not a guess: the plant's owner confirms which
# directories hold its tests (grow asks it with the plant facts, under
# grow.plant-facts; graft puts it to the steward when the kept globs are still
# this default or miss a test directory). The default below reads only the
# conventional unit layouts and is deliberately narrow; a black-box directory
# of another name (end-to-end suites, shell checks) is added here per plant on
# the owner's word, never by widening this default for every plant.
TEST_GLOBS = [
    "tests/**/*.*", "test/**/*.*", "spec/**/*.*",
    "**/*_test.*", "**/*.test.*", "**/test_*.*",
]
# `back-written` is LIVE. It was added to this set after a review found that
# moving two specs to `back-written` silenced every check on them: the
# coverage pass skipped them ("0 live specs") and the SHAPE pass, gated on
# `is_signed or live`, skipped them too because a back-written spec is also
# unsigned. A status that means "written after the fact" must not also mean
# "exempt from its own contracts".
LIVE_STATUSES = {"active", "implemented", "back-written"}
# The full vocabulary. `LIVE_STATUSES` alone was an allow-list: any word outside
# it — `stable`, `retrofitted`, or `back_written`, a typo of the value the
# previous fix added — silenced every check on the spec and printed
# "0 live spec(s)". An unknown status is now a defect, not an exemption.
KNOWN_STATUSES = LIVE_STATUSES | {"draft", "superseded"}
# ----------------------------------------------------------------------------

HERE = Path(__file__).resolve().parent          # docs/graph/
ROOT = HERE.parent.parent                       # repo root
SPECS = HERE / "specs"
# The specs directory's own pages: not specs, and never misnamed ones.
SPEC_DIR_EXEMPT = {"index.md", "readme.md"}
SKIP_DIRS = {".git", "node_modules", ".venv", "venv", "__pycache__",
             "dist", "build", "target", ".next"}
CONTRACT_RE = re.compile(r"^###\s+Contract:\s*([A-Z][A-Z0-9_]{2,})\s*$", re.M)
FAILURE_RE = re.compile(r"^###\s+Failure:\s*([A-Z][A-Z0-9_]{2,})\s*$", re.M)
FRONT_STATUS_RE = re.compile(r"^status:\s*([\w-]+)", re.M)
BODY_STATUS_RE = re.compile(r"\*\*Status:\*\*\s*([\w-]+)")
SECTION_RE = re.compile(r"^##\s+(\d+)\.\s*(.*)$", re.M)
SIGNOFF_RE = re.compile(r"\*\*Sign-offs:\*\*(.*)")
SLUG_RE = re.compile(r"(?<![A-Z0-9_])[A-Z][A-Z0-9_]{2,}(?![A-Z0-9_])")
SIGNERS = ("product", "architect", "tester")
STILL_OPEN = {"red", "pending"}
# A table's cell boundary: a pipe not escaped as `\|` (GFM). The delimiter
# row under a header is dashes with optional colons, one run per column.
PIPE_RE = re.compile(r"(?<!\\)\|")
DELIM_ROW_RE = re.compile(r"^\s*\|?\s*:?-+:?\s*(?:\|\s*:?-+:?\s*)*\|?\s*$")
# --slice reads the spec as headings rather than as text, because a block's
# end is the next heading of its level and a heading inside a fence is not one.
HEADING_RE = re.compile(r"^(#{1,6})\s+(.*?)\s*#*\s*$")
# The CommonMark fence opener, identical to grill-lint.py's FENCE_RE: at most
# three spaces of indent, then a run of three or more backticks or tildes.
FENCE_RE = re.compile(r"^ {0,3}(`{3,}|~{3,})")
NUMBER_RE = re.compile(r"^§?(\d+(?:\.\d+)*)\.?(?:\s|$)")
CITE_RE = re.compile(r"§\s?(\d+(?:\.\d+)*)")
REF_TOPS = ("6", "7")          # the template's data-shape and failure-mode sections
Head = tuple[int, int, str]    # (1-based line, level, text)
# CONTRACT FORM. A spec whose §0 reads `- **Contract form:** kinds` gives every
# contract a `- **Check:** <kind>` line, and each kind owes its own evidence:
#   test     a §10 risk row whose Covers cell names the contract, citing a
#            `path::name` the suite holds (the Covers cell is the link; the
#            slug in the test's code is not required);
#   run      a recorded command, and once the spec is live `→ <result>`;
#   review   `confirmed by reviewer spawn <id>` once live, `pending` before;
#   covered  `path::name` of an existing test that already asserts it.
# A spec without the form line is legacy: an unlabelled contract is kind test
# with the slug-in-test link, a labelled one owes its kind's evidence, and a
# spec with no Check line at all lints exactly as before.
FORM_RE = re.compile(r"^- \*\*Contract form:\*\*\s*kinds\s*$", re.M)
CHECK_RE = re.compile(r"^- \*\*Check:\*\*[ \t]*(.*)$", re.M)
# Older multi-slice specs also carry named value tables immediately
# beneath a contract. Their checks belong to that table alone.
VALUE_HEADING = r"(?:###[ \t]+Declared values|####[ \t]+Declared values,[ \t]*\S[^\n]*)[ \t]*$"
DECLARED_RE = re.compile(r"^" + VALUE_HEADING, re.M)
BLOCK_END_RE = re.compile(r"^(?:#{1,3}\s|" + VALUE_HEADING + ")", re.M)
KINDS = ("test", "run", "review", "covered")
# What creates a test (`test-first.proportionate-checks`). `design`, a test planned because a
# contract exists, is read on a row already written and refused on one that is not.
ORIGINS = ("flow", "bug", "security control", "invariant", "characterization", "design")
ROW_STATUSES = ("red", "green", "pending", "skipped")
# A §10 Test cell is `path::name`, the name running to the end of the cell: a
# Python function, `Class::method`, or a TypeScript or JavaScript test's title
# with its spaces. The worth check reads the cell the same way. A covered
# Check line names its test by one whitespace-free token.
TEST_REF_RE = re.compile(r"^([^\s`:|]+)::([^\s`|](?:[^`|]*[^\s`|])?)$")
TEST_TOKEN_RE = re.compile(r"^([^\s`:|]+)::([A-Za-z_][\w.\-]*)$")
# The id ends before punctuation. A sentence period is not part of it.
SPAWN_RE = re.compile(r"confirmed by reviewer spawn\s+([A-Za-z0-9](?:[\w.\-]*[\w\-])?)(?![\w\-/]|\.\w)")
# What may stand before it: nothing, a date, an opening bracket or the question
# the reviewer answered. "pending" and "not yet confirmed" are none of these.
CONFIRM_LEAD_RE = re.compile(r"(?:.*\?\s*)?(?:\d{4}-\d{2}-\d{2}[:,]?\s*)?\(?\s*")
RESULT_RE = re.compile(r"(?:→|->)\s*(\S.*?)\s*$")
_SUITE: list[set[Path]] = []   # the test files, globbed once on first use


def test_files() -> list[Path]:
    seen: set[Path] = set()
    for pattern in TEST_GLOBS:
        for p in ROOT.glob(pattern):
            if p.is_file() and not (set(p.parts) & SKIP_DIRS) and SPECS not in p.parents:
                seen.add(p)
    return sorted(seen)


# Where a slug counts. A slug counts as coverage where the test's code carries
# it: a test name, a decorator or case label, a string, a docstring. A slug
# only a comment carries is not coverage, because a comment asserts nothing:
# it is a WARN naming the file, and the contract stays uncovered. Comments are
# recognised by the test file's suffix; a file of a suffix not listed here is
# read whole as code rather than guessed at.
HASH_COMMENT = {".py", ".sh", ".bash", ".zsh", ".rb", ".pl", ".r", ".ps1",
                ".yml", ".yaml", ".toml", ".cfg", ".tf", ""}
SLASH_COMMENT = {".js", ".mjs", ".cjs", ".jsx", ".ts", ".tsx", ".java", ".kt",
                 ".kts", ".scala", ".groovy", ".cs", ".go", ".rs", ".swift",
                 ".c", ".h", ".cc", ".cpp", ".hpp", ".dart", ".php"}
DASH_COMMENT = {".sql", ".lua", ".hs"}


def comment_spans(text: str, suffix: str) -> list[tuple[int, int]]:
    """[(start, end)] character spans of `text` that are comments in a test
    file of `suffix`. Quotes are tracked, so a comment marker inside a string
    is text; Python's triple-quoted strings span lines, every other string
    ends with its line. A `#` opens a comment at the start of a line or after
    whitespace, as the shell reads it."""
    suffix = suffix.lower()
    if suffix in HASH_COMMENT:
        line_mark, block = "#", None
    elif suffix in SLASH_COMMENT:
        line_mark, block = "//", ("/*", "*/")
    elif suffix in DASH_COMMENT:
        line_mark, block = "--", ("/*", "*/")
    else:
        return []
    quotes = "'\"`" if suffix in SLASH_COMMENT else "'\""
    spans: list[tuple[int, int]] = []
    i, n, quote, triple = 0, len(text), None, None
    while i < n:
        c = text[i]
        if triple:
            if text.startswith(triple, i):
                i, triple = i + 3, None
            else:
                i += 2 if c == "\\" else 1
            continue
        if quote:
            if c == "\\":
                i += 2
                continue
            if c == quote or c == "\n":
                quote = None
            i += 1
            continue
        if suffix == ".py" and text.startswith(('"""', "'''"), i):
            triple, i = text[i:i + 3], i + 3
            continue
        if block and text.startswith(block[0], i):
            end = text.find(block[1], i + 2)
            end = n if end < 0 else end + 2
            spans.append((i, end))
            i = end
            continue
        if text.startswith(line_mark, i) and (
                line_mark != "#" or i == 0 or text[i - 1].isspace()):
            end = text.find("\n", i)
            end = n if end < 0 else end
            spans.append((i, end))
            i = end
            continue
        if c in quotes:
            quote = c
        i += 1
    return spans


def spec_paths() -> tuple[list[Path], list[Path]]:
    """(specs, misnamed): the `SPEC-*.md` files, and every other Markdown
    file in the specs directory apart from its index and readme. Discovery by
    the pattern alone skipped a misnamed spec and printed "PASS, 0 live
    spec(s)" over a directory of specs, a green over an empty set. A misnamed
    spec is now a defect named by file, never a silent skip."""
    if not SPECS.is_dir():
        return [], []
    specs = sorted(SPECS.glob("SPEC-*.md"))
    misnamed = sorted(p for p in SPECS.glob("*.md")
                      if p not in specs and p.name.lower() not in SPEC_DIR_EXEMPT)
    return specs, misnamed


def misnamed_message(p: Path) -> str:
    return (f"misnamed spec, not checked: {p.name} — a spec file is "
            f"SPEC-NNNN-<surface>.md; rename it, or it is never linted")


def status_of(text: str) -> str:
    """Frontmatter first (the single home); the body line only when the
    frontmatter has none, and never the template's "see frontmatter"."""
    if text.startswith("---"):
        head = text.split("\n---", 1)[0]
        m = FRONT_STATUS_RE.search(head)
        if m:
            return m.group(1).lower()
    m = BODY_STATUS_RE.search(text)
    return m.group(1).lower() if m and m.group(1).lower() != "see" else "unknown"


def sections(text: str) -> dict[int, str]:
    out: dict[int, str] = {}
    matches = section_matches(text)
    for i, m in enumerate(matches):
        end = matches[i + 1].start() if i + 1 < len(matches) else len(text)
        out[int(m.group(1))] = text[m.end():end]
    return out


def trust_declarations(metadata: str) -> list[str]:
    """The §0 trust declarations, ignoring the template's explanatory comment."""
    return [v.split("#", 1)[0].strip().lower() for v in re.findall(
        r"^[ \t]*-[ \t]*\*\*Trust path:\*\*([^\n]*)", metadata, re.M | re.I)]


def section_matches(text: str) -> list:
    """The numbered section headings outside code fences."""
    fenced: set[int] = set()
    headings(text.split("\n"), fenced)
    return [m for m in SECTION_RE.finditer(text)
            if text.count("\n", 0, m.start()) + 1 not in fenced]


def check_sections(text: str) -> list[int]:
    """Ambiguous sections must not silently replace earlier obligations."""
    numbers = [int(m[1]) for m in section_matches(text)]
    return sorted({n for n in numbers if numbers.count(n) > 1})


def confirmed(line: str, role: str) -> bool:
    """Require a tick and no open box. A line may preserve earlier rounds."""
    line = re.sub(r"~~.*?~~", "", line)
    line = re.split(r"(?:^|\s)#(?=\s|$)", line, maxsplit=1)[0]     # `#12` is no comment
    ticks = re.findall(rf"(?<![\w-]){role}\s*\[\s*(x?)\s*\]", line, re.I)
    return bool(ticks) and all(ticks)


def signed(text: str) -> tuple[bool, list[str]]:
    """(all three signers ticked, the ones that are not)."""
    lines = SIGNOFF_RE.findall(text)
    missing = [s for s in SIGNERS if len(lines) != 1 or not confirmed(lines[0], s)]
    return (not missing, missing)


def section_lines(text: str, num: int) -> list[tuple[int, str]]:
    """[(1-based line, text)] of section `num`'s body, the heading excluded,
    so a finding in it can name the line of the file."""
    matches = section_matches(text)
    for i, m in reversed(list(enumerate(matches))):   # the last wins, as in sections()
        if int(m.group(1)) != num:
            continue
        end = matches[i + 1].start() if i + 1 < len(matches) else len(text)
        first = text.count("\n", 0, m.start()) + 1
        body = text[m.end():end].split("\n")[1:]      # [0] is the heading's own rest
        return [(first + k, ln) for k, ln in enumerate(body, 1)]
    return []


def row_cells(line: str) -> list[str]:
    """A table line's cells, read as GFM reads them: the outer pipes are
    optional, and an escaped pipe `\\|` is text inside its cell, not a
    cell boundary."""
    ln = line.strip()
    if ln.startswith("|"):
        ln = ln[1:]
    if ln.endswith("|") and not ln.endswith("\\|"):
        ln = ln[:-1]
    return [c.strip() for c in PIPE_RE.split(ln)]


def table_entries(lines: list[tuple[int, str]]):
    """Yield the original line number, cells and header of each data row.
    Pre-table, standalone rows have no header. Literal pipes stay escaped."""
    i = 0
    while i < len(lines):
        n, ln = lines[i]
        nxt = lines[i + 1][1] if i + 1 < len(lines) else ""
        if PIPE_RE.search(ln) and "|" in nxt and DELIM_ROW_RE.match(nxt):
            header = row_cells(ln)
            i += 2                                  # the delimiter row is no row
            while i < len(lines) and PIPE_RE.search(lines[i][1]):
                yield lines[i][0], row_cells(lines[i][1]), header
                i += 1
            continue
        if ln.strip().startswith("|"):
            yield n, row_cells(ln), None
        i += 1


def table_rows(lines: list[tuple[int, str]]) -> list[tuple[int, list[str], int]]:
    return [(n, cells, len(header or cells)) for n, cells, header in table_entries(lines)]


def status_column(header: list[str] | None) -> int | None:
    if header is None:
        return -1  # pre-table legacy row
    return next((j for j, name in enumerate(header) if is_status(name)), None)


def is_status(name: str) -> bool:
    label = name.strip("*_` ").lower()
    return label == "state" or label.startswith("status")


def retired(status: str) -> bool:
    return bool(re.match(r"^(?:red|green|pending|skipped)\s+(?:[—–-]\s*)?"
                         r"(?:dropped|removed|merged into [^:]+):\s*\S", status, re.I))


def scope_tests(body: str, masked: str, closing: bool) -> str:
    """Freeze test obligations, ignoring only progress in a real status cell.
    Fences, adjacent columns and the reason for retiring a test stay in scope."""
    lines = body.splitlines(keepends=True)
    for i, cells, header in table_entries(list(enumerate(masked.splitlines()))):
        if header is not None and len(cells) != len(header):
            raise ValueError(f"§10 row {cells[0]!r} has the wrong cell count")
        j = status_column(header)
        if j is None and header and header[0].strip("*_` ").lower().startswith(("risk", "contract")):
            raise ValueError("missing §10 Status column")
        if j is None or len(cells) < 2:
            continue
        if header and sum(is_status(c) for c in header) != 1:
            raise ValueError("ambiguous §10 Status column")
        status = cells[j]
        if header and not status and any(re.match(r"accepted,?\s+untested\s*[—–-]+\s*\S", c, re.I)
                                         for c in cells):
            continue
        state = (re.match(r"\w+", status) or [""])[0].lower()
        if state not in ROW_STATUSES:
            if header:
                raise ValueError(f"unrecognized §10 status for {cells[0]!r}: {status!r}")
            continue
        if retired(status):
            continue  # never normalize away an approved drop, merge or removal
        if closing and (state != "green" or re.search(r"\b(?:red|pending|skipped)\b", status, re.I)):
            raise ValueError(f"unresolved §10 test {cells[0]!r}: {status}")
        # Keep the original delimiters, indentation and escaped literal pipes.
        pieces = PIPE_RE.split(lines[i])
        k = j % len(cells) + int(lines[i].lstrip().startswith("|"))
        if k == len(pieces) - 2 and not pieces[-1].strip() and status.lower() == state:
            pieces[k] = " status "  # stable with earlier final-column approvals
        else:
            pieces[k] = re.sub(r"^([ \t]*)\w+", r"\1status", pieces[k])
        lines[i] = "|".join(pieces)
    return "".join(lines)



def mapping_rows(lines10: list[tuple[int, str]]) -> dict[str, str]:
    """Legacy links use the declared Status column, last cell for old bare rows."""
    rows: dict[str, str] = {}
    for _, cells, header in table_entries(lines10):
        if len(cells) < 2 or set(cells[0]) <= set("-: "):
            continue
        j = status_column(header)
        # A column under another name still sits last, as in a bare row.
        rows[cells[0]] = cells[j if j is not None and j < len(cells) else -1].lower()
    return rows


def block_after(text: str, at: int) -> str:
    """The text from `at` to the next heading of level 1 to 3."""
    m = BLOCK_END_RE.search(text, at)
    return text[at:m.start() if m else len(text)]


def contract_checks(text: str) -> dict[str, str | None]:
    """Each contract's Check line value, or None when it has none."""
    out: dict[str, str | None] = {}
    for m in CONTRACT_RE.finditer(text):
        c = CHECK_RE.search(block_after(text, m.end()))
        out.setdefault(m.group(1), c.group(1).strip() if c else None)
    return out


def test_ref(cell: str) -> tuple[str, str] | None:
    """(path, name) of a §10 Test cell, or None when it is not `path::name`.
    The path is read normalised (`./tests/x.py` is `tests/x.py`), as the worth
    check matches it."""
    m = TEST_REF_RE.match(cell)
    return (posixpath.normpath(m.group(1)), m.group(2)) if m else None


def test_exists(path: str, name: str) -> bool:
    """`name` is in the code (not a comment) of `path`, a file of the suite;
    for `Class::method`, the method's name."""
    name = name.rsplit("::", 1)[-1]
    if not _SUITE:
        _SUITE.append(set(test_files()))
    f = (ROOT / path).resolve()
    if f not in _SUITE[0]:
        return False
    try:
        body = f.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return False
    spans = comment_spans(body, f.suffix)
    return any(not any(s <= m.start() < e for s, e in spans) for m in re.finditer(
        rf"(?<![A-Za-z0-9_]){re.escape(name)}(?![A-Za-z0-9_])", body))


def check_evidence(value: str, live: bool) -> tuple[str, str | None, str]:
    """(kind, what is missing or None, what the evidence reads) of a Check value."""
    kind = (re.match(r"\w+", value) or [""])[0].lower()
    rest = value[len(kind):].strip().lstrip("—–-:").strip()
    if kind not in KINDS:
        return kind, (f"has kind {kind or value!r}; a Check line reads one of "
                      f"test|run|review|covered"), ""
    if kind == "run":
        cmd = re.search(r"`([^`]+)`", rest)
        if not cmd:
            return kind, ("has kind run but names no command; add the command "
                          "in backticks on its Check line"), ""
        res = RESULT_RE.search(rest[cmd.end():])
        if live and not res:
            return kind, ('has kind run but no recorded result; add "→ pass '
                          '(<date>)" after the run on its Check line'), ""
        if live and re.search(r"^(?:fail(?:ed|ure)?|pending|red|skipped|not run|error|timeout|interrupted)\b"
                              r"|\b(?:exit(?: code)?[:= ]+[-+]?[1-9]\d*|[1-9]\d* (?:failed|errors?))\b",
                              res[1], re.I):
            return kind, f"has kind run with unresolved result {res[1]!r}", ""
        return kind, None, (f"run: `{cmd.group(1)}` → {res.group(1)}" if res
                            else f"run: `{cmd.group(1)}` (planned)")
    if kind == "review":
        rest = rest.removeprefix(",").lstrip()
        spawn = SPAWN_RE.search(rest)
        if spawn and CONFIRM_LEAD_RE.fullmatch(rest[:spawn.start()]):
            return kind, None, f"review: confirmed by reviewer spawn {spawn.group(1)}"
        if live:
            return kind, ('has kind review but no reviewer spawn id; add '
                          '"confirmed by reviewer spawn <id>" once the reviewer '
                          'confirms it'), ""
        if not re.match(r"pending\b", rest, re.I):
            return kind, ('has kind review and reads neither "pending" nor '
                          '"confirmed by reviewer spawn <id>"'), ""
        return kind, None, "review: pending"
    if kind == "covered":
        ref = TEST_TOKEN_RE.match(rest.split()[0].strip("`")) if rest else None
        if not ref:
            return kind, ("has kind covered but names no test; add "
                          "path::name of the test that asserts it"), ""
        if not test_exists(ref.group(1), ref.group(2)):
            return kind, (f"has kind covered but test {ref.group(0)} does not "
                          f"exist"), ""
        return kind, None, f"covered: {ref.group(0)}"
    return kind, None, ""


def risk_rows(lines10: list[tuple[int, str]]) -> list[dict]:
    """The rows of every §10 table headed `| Risk ... | Covers | ...`."""
    out: list[dict] = []
    i = 0
    while i < len(lines10):
        ln = lines10[i][1]
        nxt = lines10[i + 1][1] if i + 1 < len(lines10) else ""
        head = [("status" if is_status(c) else c.strip("*_` ").lower())
                for c in row_cells(ln)] if PIPE_RE.search(ln) else []
        if not (head and head[0].startswith("risk") and "covers" in head
                and "|" in nxt and DELIM_ROW_RE.match(nxt)):
            i += 1
            continue
        col = {k: next((j for j, c in enumerate(head) if c.startswith(k)), None)
               for k in ("test", "covers", "origin", "status")}
        i += 2
        while i < len(lines10) and PIPE_RE.search(lines10[i][1]):
            cells = row_cells(lines10[i][1])
            get = lambda k: (cells[col[k]] if col[k] is not None and col[k] < len(cells)
                             else "").strip()
            out.append({"line": lines10[i][0], "risk": cells[0], "test": get("test").strip("`").strip(),
                        "covers": get("covers"), "origin": get("origin"),
                        "status": get("status")})
            i += 1
    return out


def read_form(spec: Path, text: str, status: str, secs: dict[int, str],
              fails: list[str]) -> dict:
    """The kinds of a spec's contracts and their evidence. `uses` is False for
    a legacy spec with no Check line, which then lints exactly as before."""
    kinds_spec = bool(FORM_RE.search(secs.get(0, "")))
    checks = contract_checks(text)
    form = {"uses": kinds_spec or any(v is not None for v in checks.values()),
            "kinds_spec": kinds_spec, "kind": {}, "display": {}, "refs": {},
            "rows": set(), "declared": [], "risk_table": False, "confirmations": [], "missing": []}
    if not form["uses"] and not DECLARED_RE.search(text):
        return form
    live = status in LIVE_STATUSES
    declarations = list(DECLARED_RE.finditer(text))
    titles = [m[0].lstrip("#").strip().casefold() for m in declarations]
    if len(titles) != len(set(titles)):
        fails.append(f"{spec.name}: multiple Declared values sections")
    for m in (*CONTRACT_RE.finditer(text), *declarations):
        values = CHECK_RE.findall(block_after(text, m.end()))
        if len(values) <= 1:
            continue
        # A legacy contract can name several existing tests. Check them all.
        if m.re is CONTRACT_RE and all(re.match(r"covered\b", v, re.I) for v in values):
            for value in values[1:]:
                _, missing, _ = check_evidence(value, live)
                if missing:
                    fails.append(f"{spec.name}: contract {m[1]} {missing}")
        else:
            fails.append(f"{spec.name}: conflicting Check lines under {m[0].strip()}")
    for slug, value in checks.items():
        if value is None:
            if kinds_spec:
                fails.append(f"{spec.name}: contract {slug} has no Check line in a "
                             f"spec that declares Contract form: kinds; add "
                             f'"- **Check:** test|run|review|covered"')
            else:
                form["kind"][slug] = "legacy-test"
            continue
        kind, missing, shown = check_evidence(value, live)
        if missing:
            fails.append(f"{spec.name}: contract {slug} {missing}")
        if kind in KINDS:
            form["kind"][slug] = kind
            form["display"][slug] = shown
            if kind == "review" and live and not missing:
                form["confirmations"].append((slug, SPAWN_RE.search(value)[1]))
    for m in declarations:
        c = CHECK_RE.search(block_after(text, m.end()))
        if not c:
            fails.append(f"{spec.name}: the declared-values table has no Check "
                         f'line; add "- **Check:** run|review" under it')
        else:
            kind, missing, _ = check_evidence(c.group(1).strip(), live)
            if kind in ("run", "review"):
                form["declared"].append(kind)
                if kind == "review" and live and not missing:
                    form["confirmations"].append((None, SPAWN_RE.search(c[1])[1]))
                if missing:
                    fails.append(f"{spec.name}: the declared-values table {missing}")
            else:
                fails.append(f"{spec.name}: the declared-values table has kind "
                             f"{kind or c.group(1).strip()}; the table is checked "
                             f"as a whole by one run or review Check line, and a "
                             f"value that holds logic is a contract of kind test")
    known = set(checks) | set(FAILURE_RE.findall(text))
    rrows = risk_rows(section_lines(text, 10))
    # A converted spec keeps its legacy §10 until the architect designs one by
    # risk: with no risk table, a test contract keeps the legacy link.
    form["risk_table"] = bool(rrows)
    for row in rrows:
        where = f"{spec.name}:{row['line']}"
        covers = [t.strip().strip("`").strip() for t in row["covers"].split(",")]
        covers = [t for t in covers if t and not t.startswith("DV:")]
        for t in covers:
            if t not in known:
                fails.append(f"{where}: §10 Covers cell names {t}, which is not a "
                             f"contract or failure of this spec")
        if re.match(r"accepted,?\s+untested\b", row["test"], re.I):
            if not re.search(r"untested\s*[—–-]+\s*\S", row["test"]):
                fails.append(f"{where}: §10 accepted, untested row gives no reason; "
                             f'write "accepted, untested — <why>"')
            continue                          # covers nothing
        ref = test_ref(row["test"])
        if not ref:
            fails.append(f"{where}: §10 Test cell {row['test']!r} is not file::name")
        if row["origin"].lower() not in ORIGINS:
            fails.append(f"{where}: §10 Origin {row['origin']!r} is not one of "
                         f"{', '.join(ORIGINS)}")
        st = (re.match(r"\w+", row["status"]) or [""])[0].lower()
        if st not in ROW_STATUSES:
            fails.append(f"{where}: §10 Status {row['status']!r} is not one of "
                         f"{', '.join(ROW_STATUSES)}")
        if st == "pending" and row["origin"].lower() == "design":
            fails.append(f"{where}: §10 plans a test because a contract exists; name a concrete risk "
                         f"and its origin ({', '.join(ORIGINS[:-1])}), or use a run or review where enough")
        if not covers:
            fails.append(f"{where}: §10 row covers nothing; name the contracts "
                         f"it tests in its Covers cell")
        if retired(row["status"]) or not ref:
            continue                          # a dropped or removed case covers nothing
        if status == "implemented" and st in STILL_OPEN:
            fails.append(f"{spec.name}: implemented, but the §10 row for "
                         f"{row['test']} is `{st}`")
        present = live and test_exists(*ref)
        if live and not present:
            form["missing"].append(row["test"])
        for t in covers:
            form["rows"].add(t)
            if present:
                form["refs"].setdefault(t, []).append("::".join(ref))
    return form


def scope_evidence(spec: Path, text: str, root: Path, closing: bool) -> dict:
    """Check declared obligations for a single cycle snapshot. The installed
    reader owns the suite globs, even when loaded from a seed template."""
    global ROOT, SPECS, _SUITE
    ROOT, SPECS, _SUITE = root, spec.parent, []
    fails = [f"duplicate section §{n}" for n in check_sections(text)]
    secs = sections(text)
    form = read_form(spec, text, "active" if closing else "draft", secs, fails)
    if closing and form["missing"]:
        fails.append("§10 names a missing test: " + form["missing"][0])
    if form["uses"]:
        legacy = mapping_rows(section_lines(text, 10))
        for slug, kind in form["kind"].items():
            if kind != "test":
                continue
            if slug not in form["rows"] and ((form["kinds_spec"] and form["risk_table"]) or slug not in legacy):
                fails.append(f"no §10 test covers {slug}")
    if fails:
        raise ValueError(fails[0])
    return form



def shape(spec: Path, text: str, status: str, fails: list[str], warns: list[str]) -> dict:
    for n in check_sections(text):
        fails.append(f"{spec.name}: duplicate section §{n}")
    secs = sections(text)
    form_fails: list[str] = []
    form = read_form(spec, text, status, secs, form_fails)
    kind = form["kind"]
    slugs = CONTRACT_RE.findall(text)
    for dup in sorted({s for s in slugs if slugs.count(s) > 1}):
        fails.append(f"{spec.name}: contract {dup} is declared twice")
    declared = set(slugs)
    for ln in secs.get(9, "").splitlines():
        if "maps to" not in ln:
            continue
        mapped = ln.split("maps to", 1)[1]
        for m in SLUG_RE.finditer(mapped):
            slug = m.group()
            # `AC-P23` is a criterion's label, not the contract `P23`.
            if slug.startswith("AC_") or mapped[:m.start()].endswith("-"):
                continue
            if slug not in declared:
                fails.append(f"{spec.name}: §9 maps to {slug}, which is not a `### Contract:` of this spec")
    metadata = re.sub(r"<!--.*?-->", "", secs.get(0, ""), flags=re.S)
    is_signed, missing = signed(metadata)
    if status not in KNOWN_STATUSES:
        fails.append(f"{spec.name}: unknown status {status!r} — a status outside "
                     f"{sorted(KNOWN_STATUSES)} exempts the spec from every check "
                     f"below, so it is refused rather than honoured")
    live = status in LIVE_STATUSES
    if (form["kinds_spec"] and "tester" in missing and "test" not in kind.values()
            and trust_declarations(metadata) in ([], ["no"])):
        missing.remove("tester")
        is_signed = not missing
    # `back-written` means the spec was written AFTER the behaviour, so there
    # was no promotion for anyone to sign. Demanding signatures there is what
    # produced a fabricated sign-off line in this repository once already —
    # someone wrote "signed when its RED landed" to clear this check, and no
    # RED had landed. The status carries the disclosure; the contracts below
    # are still held. Every OTHER live status must be signed.
    if live and missing and status != "back-written":
        fails.append(f"{spec.name}: status {status} but unsigned by {', '.join(missing)} — a promotion nobody signed")
    if status == "back-written" and is_signed:
        fails.append(f"{spec.name}: status back-written but carries sign-offs — "
                     f"a back-written spec had no promotion to sign, so a "
                     f"signature on one is a record of something that did not happen")
    if live and not declared:
        fails.append(f"{spec.name}: live spec with no `### Contract:` at all — "
                     f"a spec that contracts nothing passes every coverage check "
                     f"vacuously, which is the shape of a false green")
    # A §10 row whose cell count differs from its table's header reads its
    # status from the wrong column, and nothing downstream can tell.
    lines10 = section_lines(text, 10)
    for n, cells, width in table_rows(lines10):
        if len(cells) != width:
            fails.append(f"{spec.name}:{n}: §10 row has {len(cells)} cells and its "
                         f"header has {width}; its status is read from the wrong column")
    if (is_signed or live) and declared:
        rows = mapping_rows(lines10)
        # A legacy row is owed by each unlabelled contract; a labelled test
        # owes a legacy row or a Covers row; run, review and covered owe none.
        owed = declared if not form["uses"] else {
            s for s in declared if kind.get(s) == "legacy-test"}
        for slug in sorted(declared):
            if kind.get(slug) == "test" and slug not in form["rows"] and (
                    (form["kinds_spec"] and form["risk_table"]) or slug not in rows):
                form_fails.append(
                    f"{spec.name}: contract {slug} has kind test but no §10 row "
                    f"covers it; add a row whose Covers cell names {slug}")
        for slug in sorted(owed - set(rows)):
            fails.append(f"{spec.name}: contract {slug} has no §10 test-mapping row"
                         f" ({'signed' if is_signed else status} — how it is proved is owed: give the contract `- **Check:** run — <command>`, or the row of the test it already has)")
        if status == "implemented":
            for slug, st in sorted(rows.items()):
                state = (re.match(r"\w+", st) or [""])[0]
                if state in STILL_OPEN and slug in declared and not retired(st):
                    # Legacy mapping cells may be an append-only history.
                    # Surface the ambiguity here. Closing a governed spec
                    # still requires a current GREEN through scope_tests.
                    if state == "red" and re.search(r"(?<!not )\bgreen\b", st):
                        warns.append(f"{spec.name}: §10 row {slug} has mixed RED and GREEN history. "
                                     "Confirm the current state before reuse.")
                    else:
                        fails.append(f"{spec.name}: implemented, but §10 row {slug} is `{st}`")
        if not FAILURE_RE.search(text):
            warns.append(f"{spec.name}: no `### Failure:` mode — a happy-path-only spec is half a spec")
    fails.extend(form_fails)
    return form


def headings(lines: list[str], fenced: set[int] | None = None) -> list[Head]:
    """Find headings and optionally record fenced line numbers for §9/§10.
    The fence rule is grill-lint.py's mask_fences, ported rather than
    imported because the two linters install
    as separate files; keep them identical. A fence closes only on a run of
    its own character at least as long as the opener with nothing after it,
    and an unclosed fence runs to the end, as CommonMark reads it. A toggle on
    any fence line once let a `~~~` inside a ``` block close it, which sliced
    the fenced example and made the real heading after it unsliceable."""
    out: list[Head] = []
    fence = ""                                  # the opening run, while inside
    for n, ln in enumerate(lines, 1):
        m = FENCE_RE.match(ln)
        if not fence and m:
            fence = m.group(1)
        elif fence and m and m.group(1).startswith(fence) and not ln[m.end():].strip():
            fence = ""
        elif not fence:
            if h := HEADING_RE.match(ln):
                out.append((n, len(h.group(1)), h.group(2)))
            continue
        if fenced is not None:
            fenced.add(n)
    return out


def section_end(heads: list[Head], head: Head, nlines: int) -> int:
    """Last line of head's section: before the next heading of its level or higher."""
    return next((n - 1 for n, level, _ in heads if n > head[0] and level <= head[1]), nlines)


def numbered(heads: list[Head]) -> dict[str, Head]:
    """Section number -> its heading ("6.2 The record" -> "6.2")."""
    out: dict[str, Head] = {}
    for h in heads:
        if m := NUMBER_RE.match(h[2]):
            out.setdefault(m.group(1), h)
    return out


def slice_rows(lines10: list[tuple[int, str]], slug: str) -> list[tuple[int, list[int]]]:
    """Group §10 rows by header line. A standalone row is its own anchor."""
    groups: dict[int, list[int]] = {}
    previous = None
    for n, cells, header in table_entries(lines10):
        # table_entries shares a header across its rows. Its first row follows
        # the header and delimiter, even if it belongs to a different slug.
        if header is None:
            start, covers = n, None
        elif header is not previous:
            start = n - 2
            head = [c.strip("*_` ").lower() for c in header]
            covers = (head.index("covers") if head[0].startswith("risk")
                      and "covers" in head else None)
        previous = header
        if covers is not None:
            named = cells[covers].split(",") if covers < len(cells) else []
            if slug not in [t.strip().strip("`").strip() for t in named]:
                continue
        elif len(cells) < 2 or cells[0].strip("`").strip() != slug:
            continue
        groups.setdefault(start, []).append(n)
    return list(groups.items())


def slice_table(name: Path, lines: list[str], start: int, rows: list[int]) -> list[str]:
    header = lines[start - 1:start + 1] if start != rows[0] else []
    return ["", f"<!-- §10 {name}:{start} -->", *header, *(lines[n - 1] for n in rows)]


def criterion_names(line: str, slug: str) -> bool:
    """Use the gate's explicit targets, or exact names in legacy prose."""
    prose, _, targets = line.partition("maps to")
    # "maps to a value" can be ordinary prose without a target slug.
    for text in (targets, prose):
        names = {m.group() for m in SLUG_RE.finditer(text)
                 if not text[:m.start()].endswith("AC-")}
        if names:
            return slug in names
    return False


def cited_refs(block: str, nums: dict[str, Head]) -> list[Head]:
    """Headings of the §6/§7 sections a block cites. §6.3.1 with no heading of
    its own falls back to §6.3, then §6."""
    refs: list[Head] = []
    for m in CITE_RE.finditer(block):
        parts = m.group(1).split(".")
        if parts[0] not in REF_TOPS:
            continue
        while parts and ".".join(parts) not in nums:
            parts.pop()
        if parts and nums[".".join(parts)] not in refs:
            refs.append(nums[".".join(parts)])
    return sorted(refs)


def reference_body(lines: list[str], start: int, end: int, seen: set[int]) -> list[str]:
    """A parent may stop partway through a cited child. Suppress only the
    source lines already printed and flag each gap in the excerpt."""
    out = []
    for i in range(start, end):
        if i not in seen:
            out.append(lines[i])
        elif i == start or i - 1 not in seen:
            out.append("# shown above")
    seen.update(range(start, end))
    return out


def slice_specs(slugs: list[str], refs: bool, as_lines: bool, body: bool = False) -> int:
    """--slice: print each slug's block, §10 rows and, with refs, pointers.
    A heading is matched by the same CONTRACT_RE / FAILURE_RE the gate uses,
    but the two do not read the same text: the reader skips headings inside
    fences, and the coverage gate matches over the whole file, fences
    included. A contract heading shown only inside a fenced example is
    counted by the gate and is unsliceable here.
    A slug declared in more than one spec is sliced from each, and stderr
    names the slug and every file, so no one block is taken for the only one."""
    # Only the worker's body read is a set. Line reports retain a separate
    # binding for each slug, even when two slugs share a mapping row.
    if refs and body and not as_lines:
        slugs = list(dict.fromkeys(slugs))
    batch = refs and body and not as_lines and len(slugs) > 1
    out: list[str] = []
    found_in: dict[str, list[str]] = {slug: [] for slug in slugs}
    specs, misnamed = spec_paths()
    for p in misnamed:
        print(f"spec lint: {misnamed_message(p)}", file=sys.stderr)
    # A later file can invalidate an earlier match. Resolve all requested
    # slugs before collecting shared rows, criteria or cited sections.
    ambiguous: set[str] = set()
    sources = []
    for spec in specs:
        lines = spec.read_text(encoding="utf-8", errors="replace").splitlines()
        fenced: set[int] = set()
        heads = headings(lines, fenced)
        name = spec.relative_to(ROOT) if ROOT in spec.parents else spec
        declared: dict[str, tuple[str, Head]] = {}
        for h in heads:
            head_line = lines[h[0] - 1]
            for kind, rx in (("contract", CONTRACT_RE), ("failure", FAILURE_RE)):
                if not (m := rx.match(head_line)) or m.group(1) not in found_in:
                    continue
                slug = m.group(1)
                if slug in declared:
                    ambiguous.add(slug)
                    first = declared[slug][1][0]
                    print(f"spec lint: ambiguous {slug} in {name} at lines {first} and {h[0]}. "
                          "Resolve the duplicate headings before using this key.", file=sys.stderr)
                else:
                    declared[slug] = (kind, h)
        if declared:
            sources.append((name, lines, heads, declared, fenced))

    slugs = [slug for slug in slugs if slug not in ambiguous]
    missing = set(slugs)
    for name, lines, heads, declared, fenced in sources:
        nums = numbered(heads)
        # Keep blank boundaries between tables and the original source offsets.
        lines10 = []
        if sec := nums.get("10"):
            lines10 = [(n, "" if n in fenced else lines[n - 1])
                       for n in range(sec[0] + 1, section_end(heads, sec, len(lines)) + 1)]
        # Key by source positions within this spec, never by similar text
        # across contracts or by a line number from a different spec.
        tables: dict[int, set[int]] = {}
        shown_sections: set[int] = set()
        shown_lines: set[int] = set()
        criteria: set[int] = set()
        for slug in slugs:
            if slug not in declared:
                continue
            missing.discard(slug)
            found_in[slug].append(str(name))
            kind, h = declared[slug]
            end = section_end(heads, h, len(lines))
            while end > h[0] and not lines[end - 1].strip():
                end -= 1                # trailing blank lines are not the block
            rows = slice_rows(lines10, slug)
            if as_lines:
                out.append(f"{name}:{h[0]}-{end}\t{slug} {kind} block")
                for header, ns in rows:
                    if header != ns[0]:
                        out.append(f"{name}:{header}-{header + 1}\t{slug} §10 table header")
                    out += [f"{name}:{n}-{n}\t{slug} §10 row" for n in ns]
            else:
                if out:
                    out.append("")
                out.append(f"<!-- {name}:{h[0]}-{end} -->")
                out += lines[h[0] - 1:end]
                for header, ns in rows:
                    if batch:
                        tables.setdefault(header, set()).update(ns)
                    else:
                        out += slice_table(name, lines, header, ns)
            if not rows:
                out.append(f"# note: {slug} has no §10 test-mapping row in {name}")
            if refs:
                for n, level, text in cited_refs("\n".join(lines[h[0] - 1:end]), nums):
                    out.append(f"{name}:{n}\t{'#' * level} {text}")
                    if body and not as_lines:   # the cited section itself, bounded, so no second lookup is owed
                        if n in shown_sections:
                            out.append("# body shown above")
                            continue
                        shown_sections.add(n)
                        last = section_end(heads, (n, level, text), len(lines))
                        shown = min(last, n + BODY_CAP - 1)
                        out += reference_body(lines, n, shown, shown_lines)
                        if shown < last:
                            out.append(f"# … {last - shown} more line(s) of this section: {name}:{shown + 1}-{last}")
            if body and not as_lines and nums.get("9"):
                crit = [i for i in range(nums["9"][0], section_end(heads, nums["9"], len(lines)))
                        if i + 1 not in fenced and criterion_names(lines[i], slug)]
                if batch:
                    criteria.update(crit)
                elif crit:
                    out += ["", f"<!-- §9 acceptance criteria naming {slug} -->"] + [lines[i] for i in crit]
        if criteria:
            out += ["", f"<!-- §9 {name} -->"] + [lines[i] for i in sorted(criteria)]
        for header, ns in sorted(tables.items()):
            out += slice_table(name, lines, header, sorted(ns))
    for slug in slugs:
        if slug in missing:
            print(f"spec lint: no `### Contract: {slug}` or `### Failure: {slug}` "
                  f"heading in {SPECS}", file=sys.stderr)
        elif len(found_in[slug]) > 1:
            print(f"spec lint: note — {slug} is declared in {len(found_in[slug])} "
                  f"specs, each sliced: {', '.join(found_in[slug])}",
                  file=sys.stderr)
    if out:
        print("\n".join(out))
    return 1 if ambiguous or missing or misnamed else 0


BODY_CAP = 80       # lines of a cited section `--body` prints before pointing at the rest
PLAN_FIELD_RE = re.compile(r"^- (Spec contracts|Tests to write \(RED\)):(.*)$", re.M)


def run_proved(slugs: set[str]) -> set[str]:
    """The live contracts the plan judged to need no test.

    grill.increment-shape asks of every increment whether it needs a test; a
    no reads `Tests to write (RED): none — <why>; proved by <run>`, and the
    contracts that increment names are covered by that run. `none —
    consolidation` covers nothing: its contracts keep their tests. Reads
    plans/grill.md and its ledger, plans/grill/**/*.md."""
    plans = SPECS.parent / "plans"
    proved: set[str] = set()
    tested: set[str] = set()     # contracts some increment plans a real test for
    for f in [plans / "grill.md", *sorted((plans / "grill").glob("**/*.md"))]:
        if not f.is_file():
            continue
        for block in re.split(r"^#+ Increment\b", f.read_text(encoding="utf-8", errors="replace"), flags=re.M):
            fields = dict(PLAN_FIELD_RE.findall(block))
            tests = fields.get("Tests to write (RED)", "").strip()
            named = set(re.findall(r"[A-Z][A-Z0-9_]*", fields.get("Spec contracts", ""))) & slugs
            if re.match(r"none\b", tests, re.I):
                if re.search(r"proved by\s+\S", tests, re.I):
                    proved |= named
            elif tests:
                tested |= named
    # A `none — proved by` row cannot vouch for a contract another increment
    # plans a test for: a stub naming every contract it surfaces passed them
    # all before any test existed.
    return proved - tested

def main() -> int:
    list_mode = "--list" in sys.argv
    warn_mode = "--warn" in sys.argv

    # `--specs DIR` (and `--root DIR`) exist because this linter ships INTO a
    # plant at docs/graph/ and resolves its paths from its own location, which
    # means that in the SEED — where it lives at templates/knowledge-graph/ —
    # it looked for `templates/knowledge-graph/specs`, printed
    # "SKIP — no docs/graph/specs/ directory", and exited 0. The seed's own two
    # specs were therefore checked by nothing at all: the fabricated sign-off
    # line this remediation calls its worst product could be put straight back
    # with the whole gate green, and so could an invented `status:` value or a
    # spec with no contracts. The override is what lets the seed run its own
    # linter over its own specs.
    specs, root = SPECS, ROOT
    for flag, target in (("--specs", "specs"), ("--root", "root")):
        if flag in sys.argv:
            i = sys.argv.index(flag)
            if i + 1 >= len(sys.argv):
                print(f"spec lint: FAIL — {flag} needs a directory", file=sys.stderr)
                return 1
            chosen = Path(sys.argv[i + 1]).resolve()
            if target == "specs":
                specs = chosen
            else:
                root = chosen
    if specs is SPECS and root is not ROOT:
        specs = root / "docs" / "graph" / "specs"     # `--root` alone moves the specs with it
    if "--specs" in sys.argv and not specs.is_dir():
        # An override naming a directory that is not there must FAIL. Reusing
        # the SKIP below would turn a typo into a pass, which is the shape of
        # the defect this flag exists to close.
        print(f"spec lint: FAIL — --specs {specs} is not a directory", file=sys.stderr)
        return 1
    if "--root" in sys.argv and not root.is_dir():
        print(f"spec lint: FAIL — --root {root} is not a directory", file=sys.stderr)
        return 1
    globals()["SPECS"], globals()["ROOT"] = specs, root

    if "--slice" in sys.argv:
        valued = {"--specs", "--root", "--uncovered-budget", "--comment-only-budget"}
        slugs = [a for i, a in enumerate(sys.argv[1:], 1)
                 if not a.startswith("--") and sys.argv[i - 1] not in valued]
        if not slugs:
            print("spec lint: usage — --slice [--refs [--body]] [--lines] SLUG...", file=sys.stderr)
            return 2
        return slice_specs(slugs, "--refs" in sys.argv, "--lines" in sys.argv, "--body" in sys.argv)

    if not SPECS.is_dir():
        print(f"spec lint: SKIP — no {SPECS} directory")
        return 0

    fails: list[str] = []
    warns: list[str] = []
    contracts: dict[str, str] = {}          # slug -> spec file (live only)
    drafts: dict[str, list[str]] = {}       # draft spec file -> its slugs
    live_specs = 0
    spec_list, misnamed = spec_paths()
    fails.extend(misnamed_message(p) for p in misnamed)
    kinds_live: dict[str, tuple[str, str, str, list[str]]] = {}  # slug -> (spec, kind, evidence, test refs)
    by_covers: dict[str, list[str]] = {}    # labelled tests of a legacy spec a Covers row proves
    by_kind = {k: 0 for k in (*KINDS, "legacy-test")}
    any_form = False
    draft_scan: list[str] = []              # draft slugs read by the slug-in-test link
    for spec in spec_list:
        text = spec.read_text(encoding="utf-8", errors="replace")
        status = status_of(text)
        form = shape(spec, text, status, fails, warns)
        kind = form["kind"]
        any_form = any_form or form["uses"]
        for slug in CONTRACT_RE.findall(text):
            k = kind.get(slug, "legacy-test")
            if k in by_kind:
                by_kind[k] += 1
        for table_kind in form["declared"]:
            by_kind[table_kind] += 1
        if status == "draft":
            drafts[spec.name] = CONTRACT_RE.findall(text)
            if not form["kinds_spec"]:
                draft_scan += drafts[spec.name]
        if status not in LIVE_STATUSES:
            continue
        live_specs += 1
        for slug in CONTRACT_RE.findall(text):
            k = kind.get(slug, "legacy-test")
            if k == "legacy-test" or (k == "test" and not (form["kinds_spec"] and form["risk_table"])):
                contracts[slug] = spec.name
                if form["refs"].get(slug):
                    by_covers[slug] = form["refs"][slug]
            elif k in KINDS:
                kinds_live[slug] = (spec.name, k, form["display"].get(slug, ""),
                                    form["refs"].get(slug, []))
    if any_form:
        # Counts, not a judgment: printed only when a spec uses the form.
        print("contracts by kind: " + ", ".join(f"{k} {n}" for k, n in by_kind.items()))
    # A test contract of a new-form spec is covered by its Covers row alone.
    kinds_uncovered = sorted(s for s, (_, k, _, refs) in kinds_live.items()
                             if k == "test" and not refs)
    need_files = len(contracts) + sum(1 for v in kinds_live.values()
                                      if v[1] in ("test", "covered"))
    # A draft is left out of coverage, and a headline that says so only by
    # omission read "PASS — no live contracts to cover" over a spec already in
    # implementation, which a report then quoted as zero findings. Every
    # headline names what it did not check.
    unchecked = f"; not coverage-checked: {', '.join(drafts)} (draft)" if drafts else ""

    def finish(headline: str, rc: int) -> int:
        for w in warns:
            print(f"  WARN {w}")
        if fails:
            print(f"spec lint: {'WARN' if warn_mode else 'FAIL'} — {len(fails)} shape defect(s):")
            for f in fails:
                print(f"  - {f}")
            rc = 1
        else:
            print(headline)
        return 0 if warn_mode else rc

    draft_slugs = set(draft_scan)
    files = test_files() if contracts or draft_slugs or need_files else []
    if need_files and not files:
        print(f"spec lint: FAIL — {need_files} live contract(s) but the "
              f"test globs matched ZERO files. A coverage check over an "
              f"empty set is a green lie; fix TEST_GLOBS or write the tests.")
        finish("", 0)
        return 0 if warn_mode else 1

    # Draft slugs are scanned too, never counted: a test already carrying one
    # means the RED landed and the promotion did not.
    hits: dict[str, list[str]] = {slug: [] for slug in draft_slugs | set(contracts)}
    comment_hits: dict[str, set[str]] = {}
    # Boundary-guarded and longest-first: a bare substring scan let a
    # prefix slug steal the match from PARSE_JSON_STRICT and let an
    # UNREGISTERED extension (PARSE_JSON_V2 in a test) credit PARSE_JSON.
    slug_union = re.compile(
        "(?<![A-Z0-9_])(?:"
        + "|".join(re.escape(s) for s in sorted(hits, key=len, reverse=True))
        + ")(?![A-Z0-9_])")
    # The test-first naming rule's snake-case form (`test_<slug>` in a language
    # whose names are lower case) names the contract too, under the same
    # guards: preceded by `_` or a non-word, never followed by a word part.
    lower_union = re.compile(
        "(?<![a-z0-9])(?:"
        + "|".join(re.escape(s.lower()) for s in sorted(hits, key=len, reverse=True))
        + ")(?![a-z0-9_])")
    by_lower = {s.lower(): s for s in hits}
    for f in (files if hits else []):       # no slug to look for: nothing to scan
        try:
            body = f.read_text(encoding="utf-8", errors="replace")
        except OSError as e:
            # `errors="replace"` already tolerates bad encoding, so reaching
            # this except means the file could not even be opened
            # (permissions, or something removed it mid-scan). Skipping it
            # silently let a coverage run vouch for a slug it never actually
            # searched for; it is now a shape defect like any other, so it
            # fails the run through the same `fails` list, and the reason
            # goes to stderr, where a CI log gets read from.
            print(f"  !! {f}: unreadable ({e})", file=sys.stderr)
            fails.append(f"{f.relative_to(ROOT)}: unreadable test file ({e})"
                         f" — coverage cannot vouch for a file it never read")
            continue
        spans = comment_spans(body, f.suffix)
        rel = str(f.relative_to(ROOT))
        found = [(m.start(), m.group(0)) for m in slug_union.finditer(body)]
        found += [(m.start(), by_lower[m.group(0)]) for m in lower_union.finditer(body)]
        for at, slug in found:
            if any(s <= at < e for s, e in spans):
                comment_hits.setdefault(slug, set()).add(rel)
            else:
                hits[slug].append(rel)
    # A draft slug a live spec also declares is skipped: the test carrying it
    # proves the live contract, and says nothing about the draft's promotion.
    for name, slugs in drafts.items():
        if tested := [s for s in slugs if hits.get(s) and s not in contracts]:
            warns.append(f"{name}: draft, but tests already carry {', '.join(tested)} — "
                         f"its RED landed and its promotion to active did not "
                         f"(test-first COMMIT), so its coverage is not checked")

    if not contracts and not kinds_live:
        return finish(f"spec lint: PASS — no live contracts to cover "
                      f"({live_specs} live spec(s)){unchecked}", 0)

    proved = {s for s in run_proved(set(contracts)) if not hits[s]}
    for slug, refs in by_covers.items():    # a Covers row with an existing test
        hits[slug] = hits[slug] or refs
    spec_of = {**contracts, **{s: v[0] for s, v in kinds_live.items()}}
    # Three states, not two. Code carries the slug: covered. Only a comment
    # carries it: a WARN, never counted as covered, and not failed as
    # uncovered either, because a suite that names its contracts in a comment
    # above the case that asserts them is a weak link, not a missing test.
    # Neither: uncovered.
    comment_only = sorted(s for s in contracts
                          if not hits[s] and s not in proved and s in comment_hits)
    for slug in comment_only:
        warns.append(f"{slug} ({contracts[slug]}): only a comment carries it, in "
                     f"{', '.join(sorted(comment_hits[slug])[:3])} — a comment asserts "
                     f"nothing, so it is not counted as coverage; name the contract in "
                     f"the test's code (its name, a case label, a string)")
    uncovered = sorted(s for s in contracts
                       if not hits[s] and s not in proved and s not in comment_hits)
    covered = (len(contracts) - len(uncovered) - len(comment_only)
               + len(kinds_live) - len(kinds_uncovered))
    uncovered = sorted(uncovered + kinds_uncovered)
    total = len(contracts) + len(kinds_live)
    # `--comment-only-budget N` ratchets the comment-only count the way
    # `--uncovered-budget` ratchets the uncovered one: a WARN alone let the
    # count grow with nothing failing. Above N fails; below N fails until the
    # record is lowered, so the count can only fall.
    comment_budget, comment_verdict = None, ""
    if "--comment-only-budget" in sys.argv:
        i = sys.argv.index("--comment-only-budget")
        try:
            comment_budget = int(sys.argv[i + 1])
        except (IndexError, ValueError):
            print("spec lint: FAIL — --comment-only-budget needs a number", file=sys.stderr)
            return 1
        if len(comment_only) > comment_budget:
            comment_verdict = (
                f"spec lint: FAIL — {len(comment_only)} live contract(s) carried only by "
                f"a comment, above the recorded budget of {comment_budget}: name each "
                f"new one in its test's code (its name, a case label, a string)")
        elif len(comment_only) < comment_budget:
            comment_verdict = (
                f"spec lint: FAIL — {len(comment_only)} live contract(s) carried only by "
                f"a comment against a recorded budget of {comment_budget}. The count "
                f"SHRANK and the record did not: lower the budget, or the next "
                f"comment-only contract is absorbed silently.")

    def comment_gate(rc: int) -> int:
        if not comment_verdict:
            return rc
        print(comment_verdict)
        return 0 if warn_mode else 1

    if list_mode:
        for slug in sorted(spec_of):
            if slug in kinds_live and slug not in contracts:
                _, k, shown, refs = kinds_live[slug]
                where = (shown if k != "test" else
                         ", ".join(sorted(set(refs))[:3]) or "UNCOVERED")
                print(f"  {slug}  ({spec_of[slug]})  ->  {where}")
                continue
            where = (", ".join(sorted(set(hits[slug]))[:3])
                     or ("proved by a run (plan)" if slug in proved else "")
                     or (f"COMMENT ONLY, not coverage: {', '.join(sorted(comment_hits[slug])[:3])}"
                         if slug in comment_hits else "UNCOVERED"))
            print(f"  {slug}  ({contracts[slug]})  ->  {where}")

    if uncovered:
        # `--uncovered-budget N` separates the two things this linter checks.
        # SHAPE defects — a fabricated sign-off, an invented status, a live spec
        # with no contracts — are always fatal, because each asserts something
        # that did not happen. COVERAGE is enumerated debt: the seed's own two
        # specs are back-written over behaviour that already shipped, so most
        # contracts have no test carrying their slug, and that gap is real but
        # is not a lie. Ratcheting it is what makes it shrink: the budget lives
        # in tests/ratchets.json and may only fall, so a contract losing its
        # test fails the gate even while the honest backlog stands.
        budget = None
        if "--uncovered-budget" in sys.argv:
            i = sys.argv.index("--uncovered-budget")
            if i + 1 >= len(sys.argv):
                print("spec lint: FAIL — --uncovered-budget needs a number",
                      file=sys.stderr)
                return 1
            budget = int(sys.argv[i + 1])
        over = budget is None or len(uncovered) > budget
        label = "WARN" if (warn_mode or not over) else "FAIL"
        print(f"spec lint: {label} — "
              f"{len(uncovered)}/{total} live contract(s) have no test"
              + (f" (recorded budget {budget})" if budget is not None else "")
              + unchecked + ":")
        for slug in uncovered:
            print(f"  - {slug}  ({spec_of[slug]})")
        if budget is not None and len(uncovered) < budget:
            print(f"spec lint: FAIL — {len(uncovered)} uncovered against a "
                  f"recorded budget of {budget}. The debt SHRANK and the record "
                  f"did not: lower the budget in tests/ratchets.json, or the "
                  f"next contract to lose its test is absorbed silently.")
            finish("", 0)
            return 0 if warn_mode else 1
        finish("", 0)
        if not over:
            return comment_gate(1 if fails else 0)
        return 0 if warn_mode else 1

    by_run = f"; proved by a run per the plan: {', '.join(sorted(proved))}" if proved else ""
    recorded = f"; recorded budget {comment_budget}" if comment_budget is not None else ""
    by_comment = (f"; {len(comment_only)} more of {total} carried only by a "
                  f"comment (WARN, not coverage{recorded})" if comment_only else "")
    if comment_verdict:
        finish("", 0)
        return comment_gate(0)
    return finish(f"spec lint: PASS — {covered} live contract(s) covered "
                  f"across {len(files)} test file(s){by_comment}{by_run}{unchecked}", 0)


if __name__ == "__main__":
    sys.exit(main())
