#!/usr/bin/env python3
"""Must-reach and retired sentences (SPEC-0005
MUST_REACH_RULE_IS_IN_EACH_NAMED_ROLE_PROMPT,
FORBIDDEN_SENTENCE_IS_IN_NO_COMPOSED_PROMPT,
FORBIDDEN_SENTENCE_IS_IN_NO_METHOD_SOURCE; SPEC-0001
OPENCODE_CHECK_HOLDS_THE_MUST_REACH_RULES).

A rule that decides what a role does is worth nothing if the role's loaded
prompt lacks it, or if the prompt still carries the sentence it replaced.
MUST_REACH is one table: one row per rule, the sentence that proves the rule is
present, and the roles whose prompt must carry it. FORBIDDEN is the other: one
row per retired sentence, why it was retired, and the roles whose prompt must
not carry it ('any' for every role). Adding either is one row.

    delivery_rules.py AGENTS_DIR     check the projected agent files in a
                                     directory (a plant's .claude/agents or
                                     .opencode/agents); exit 1 on a finding.
    delivery_rules.py --tree ROOT    check the seed's method surface (agents/,
                                     protocols/, skills/, core/, templates/)
                                     for a retired sentence; exit 1 on one.
    delivery_rules.py --scan ROOT    check every Markdown file under ROOT (a
                                     plant's docs/graph/, its own nodes
                                     included) for a retired sentence, so a
                                     plant converting to the current doctrine
                                     finds the old rule wherever it restated
                                     it; exit 1 on one.

The seed (tests/test-delivery-rules.sh) and a plant (install.sh --check) read
the same tables, so a plant that recomposes or edits an agent is held to them
too. Matching ignores case and line breaks. Stdlib only.
"""
import os
import re
import sys

# The architect slices the plan from the kinds it set at specify, so it is the
# slicing role; the lead carries a two-line pointer, not the rule.
# (rule id, a sentence of the rule that must appear in the loaded prompt,
#  the roles, by callable name, whose loaded prompt must carry it). A role is
#  found by its callable name on every host: Claude Code keeps the ordering
#  prefix (`04-tester.md`), opencode names the file by the name alone
#  (`tester.md`), so one table serves both projections.)
MUST_REACH = [
    ("test-first.proportionate-checks",
     "Nothing to get wrong, no new test.",
     ("architect", "tester", "reviewer")),
    # the owner decided on 2026-11-30 that evidence, not a new test, authorizes
    # a change; every role that decides or writes a test carries the default
    ("test-first.proportionate-checks",
     "The default is no new test.",
     ("architect", "tester", "reviewer", "implementer")),
    ("engineering-posture.integration-over-patching",
     "The implementer owns correctness before independent review.",
     ("architect", "implementer", "reviewer")),
]
# The owner decided on 2026-11-11 that the sentences the 8.5.0 rule replaced
# leave every composed prompt. (retired sentence, why it was retired, the roles
# whose loaded prompt must not carry it, or "any"). Each sentence's wording is
# one no composed prompt and no method node holds after the rewrite.
FORBIDDEN = [
    ("is written only when a failing test asks for it",
     "only logic waits on a failing test; a declarative or presentational "
     "contract is proved by its declared run or review (method.engineering-posture §2)",
     "any"),
    ("the test name names the contract",
     "in a kinds-form spec the §10 Covers cell, not the test's name, links a "
     "test to its contracts (method.engineering-posture §2)",
     "any"),
    ("writes only production files",
     "on the merged path the implementer also writes the test it saw fail "
     "first (delegation.green-self-test)",
     "any"),
    ("the rule loaded above",
     "the always-loaded rule is composed below the charter; name it by "
     "position-free words",
     "any"),
    ("every increment begins with",
     "an increment whose contracts are run or review begins with no failing "
     "test (test-first.proportionate-checks)",
     "any"),
    ("is a separately authorized, RED-gated increment",
     "a run or review contract is authorized by its declared run or review, "
     "not a RED (rule.test-first)",
     "any"),
    ("for each contract in SPEC-0001",
     "test-first runs per increment and each contract by its kind, not a "
     "test per contract (test-first.proportionate-checks)",
     "any"),
    # The owner decided on 2026-11-30 that evidence authorizes a change and the
    # default is no new test; these sentences of the earlier rule leave every
    # composed prompt and method node.
    ("a failing test authorizes production logic",
     "evidence authorizes production code; a test, where one is owed, fails "
     "first (rule.test-first)",
     "any"),
    ("characterize untested code first",
     "characterization only where depended-on behavior is uncertain and "
     "unprotected (test-first.characterize-first)",
     "any"),
    ("characterize before every change",
     "characterization only where depended-on behavior is uncertain and "
     "unprotected (test-first.characterize-first)",
     "any"),
    ("every code change is authorized by a failing test",
     "a change is authorized by its evidence, a failing test where one is "
     "owed (rule.test-first)",
     "any"),
    ("the regression test stays in the suite forever",
     "regression protection stays while its contract stands, and may be a "
     "corrected or extended existing check (test-first.known-bug)",
     "any"),
    ("an escaped bug earns a regression test",
     "an escaped bug earns the cheapest protection that covers its "
     "recurrence, the missed check extended first (test-first.known-bug)",
     "any"),
    ("write a regression test, fix the code",
     "a bug is reproduced and fixed; its protection follows "
     "test-first.known-bug",
     "any"),
    ("regression cases added for any bug",
     "a bug an existing check exposed re-runs that check; no second test "
     "(test-first.known-bug)",
     "any"),
    ("when you cannot tell, the kind is `test`",
     "doubt names the failure; a victim no existing check or run shows makes "
     "it `test`, and on a trust path doubt makes it `test` (spec-author.contract-kind)",
     "any"),
    ("a test that passes on its first run has authorized nothing",
     "a first-run green is classified, never forced red (protocol.test-first, RED)",
     "any"),
    ("every functional contract maps to at least one test",
     "a contract owes the evidence its kind declares, a test only where one "
     "is owed (test-first.proportionate-checks)",
     "any"),
    ("every increment in those classes gets at least one mutant",
     "mutation is not a quota: each changed enforcement point gets a "
     "plausible mutant, survivors classified (delegation.mutation-at-end)",
     "any"),
]
METHOD_SURFACE = ("agents", "protocols", "skills", "core", "templates")
ORDER_PREFIX = re.compile(r"^\d+-")


def _norm(text):
    return re.sub(r"\s+", " ", text)


def _fold(text):
    return _norm(text).lower()


def _texts(prompts, role):
    """One prompt or all the projections sharing a callable name."""
    value = prompts.get(role, ())
    return [value] if isinstance(value, str) else value


def missing(prompts):
    """Return (rule id, role) if the role is absent or any projection lacks the rule."""
    out = []
    for rule, sentence, roles in MUST_REACH:
        for role in roles:
            texts = _texts(prompts, role)
            if not texts or any(_norm(sentence) not in _norm(text) for text in texts):
                out.append((rule, role))
    return out


def forbidden(prompts):
    """prompts: role -> loaded prompt text. Returns (sentence, why, role) per
    retired sentence a role's prompt still carries."""
    out = []
    for sentence, why, roles in FORBIDDEN:
        for role in sorted(prompts):
            if (roles == "any" or role in roles) and any(
                    _fold(sentence) in _fold(text) for text in _texts(prompts, role)):
                out.append((sentence, why, role))
    return out


def role_files(agents_dir):
    """Callable name -> paths for every agent file in the directory; backups and
    underscore files are not agents."""
    out = {}
    names = sorted(os.listdir(agents_dir)) if os.path.isdir(agents_dir) else []
    for fname in names:
        p = os.path.join(agents_dir, fname)
        if fname.endswith(".md") and not fname.startswith("_") and os.path.isfile(p):
            out.setdefault(ORDER_PREFIX.sub("", fname[:-3]), []).append(p)
    return out


def check_dir(agents_dir):
    """Findings (strings) for a directory of projected agent files."""
    prompts = {role: [open(p, encoding="utf-8").read() for p in paths]
               for role, paths in role_files(agents_dir).items()}
    out = [f"{agents_dir}: the loaded prompt of {role} lacks rule {rule}; "
           f"recompose it from its charter (always_loads) or restore the rule's home"
           for rule, role in missing(prompts)]
    out += [f"{agents_dir}: the loaded prompt of {role} carries the retired sentence "
            f"'{sentence}' ({why}); rewrite its home node and recompose"
            for sentence, why, role in forbidden(prompts)]
    return out


def check_tree(root, tops=METHOD_SURFACE, markdown_only=False):
    """Findings (strings) for retired sentences under ROOT's TOPS: the seed's
    method surface by default, or every Markdown file (--scan: tops=(".",))."""
    out = []
    for top in tops:
        for dirpath, dirnames, filenames in os.walk(os.path.join(root, top)):
            dirnames.sort()
            for fname in sorted(filenames):
                if markdown_only and not fname.endswith(".md"):
                    continue
                path = os.path.join(dirpath, fname)
                try:
                    text = _fold(open(path, encoding="utf-8").read())
                except (UnicodeDecodeError, OSError):
                    continue
                rel = os.path.normpath(os.path.relpath(path, root))
                out += [f"{rel}: carries the retired sentence '{sentence}' ({why})"
                        for sentence, why, _roles in FORBIDDEN if _fold(sentence) in text]
    return out


def main(argv):
    if len(argv) == 3 and argv[1] == "--tree":
        found = check_tree(argv[2])
    elif len(argv) == 3 and argv[1] == "--scan":
        found = check_tree(argv[2], tops=(".",), markdown_only=True)
    elif len(argv) != 2 or argv[1] in ("-h", "--help"):
        print(__doc__)
        return 0 if len(argv) == 2 else 2
    else:
        found = check_dir(argv[1])
    for f in found:
        print(f)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
