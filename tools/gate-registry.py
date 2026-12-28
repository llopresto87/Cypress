#!/usr/bin/env python3
"""gate-registry: what each gate asserts, what it reads, and which kind of
false green it defends against.

A gate's verdict is only worth what its INPUT SET is worth. `tests/run.sh` runs
its steps and exits 0; that sentence is what a reader takes away, and it is
not the same claim as "the seed complies with everything it checks". Six of the
suites read only `tests/fixtures/`: they prove a linter works and say nothing
about whether the tree it ships obeys it. That difference was invisible because
nothing recorded it.

So each gate declares the false-green class it is exposed to:

  coverage        it reads fewer inputs than its name implies
  scope           it reads fixtures, not the shipped artifact
  self-reference  it scores an artifact against data co-authored with it
  representation  its fixture does not represent the real case
  evidence        it can pass without the evidence it claims to check
  semantic        it checks syntax where the property is meaning
  none            its input set is the artifact it certifies

The registry is DERIVED, not maintained: `--lint` parses tests/run.sh and fails
when a step has no entry, or an entry names a step that no longer runs. Adding a
gate without saying what it can miss is itself a defect, and this is the check
that says so.

Every classification above is worth nothing if the runner cannot fail.
Deleting the `e` from `set -euo pipefail` was measured to take a run with three
FAIL lines in its log — a 9 744-byte kernel, over budget — to EXIT=0, without
touching a single numeric literal, so `ratchet-lint` never fired either; that
`set` line is held by `check_run_sh_shell_contract` in tests/seed-lint.py.
Suffixing one gate line with `|| true` does the same to that gate, and the step
parser stops its tail group at `|`, so the registry went on counting it. That
token is not a number, a step name or a registry entry, so this tool refuses it.

Usage:
    python3 tools/gate-registry.py --lint      # every run.sh step is classified
    python3 tools/gate-registry.py --table     # markdown, for documentation
    python3 tools/gate-registry.py --summary   # counts by class and scope
    python3 tools/gate-registry.py --select STEPS [--changed [REF]] [--shard I/N]
        # what tests/run.sh --changed / --shard call: narrow a steps file

No third-party dependencies.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUN_SH = ROOT / "tests" / "run.sh"

# scope: what the gate actually reads.
#   real-tree     the shipped artifact itself
#   fixtures      tests/fixtures/ only
#   temp-install  a disposable install of the real seed
FIXTURES, REAL, TEMP = "fixtures", "real-tree", "temp-install"

# The directories a gate may live in. One home: `run_sh_steps()` scans these and
# `runner_contract_problems()` refuses a gate placed outside them, so the two
# cannot drift into a gate that runs and is invisible here.
RUN_SH_STEP_DIRS = ("tests", "tools", "integrations", "templates")

# step key -> (asserts, scope, false-green class, note)
# The key is the basename of the script, or the tool plus its distinguishing
# flag where one script is run more than once.
GATES: dict[str, tuple[str, str, str, str]] = {
    "test-unified-graph-install.sh": (
        "every knowledge artifact lands under one docs/graph/ root", TEMP, "none", ""),
    "test-spec-lint.sh": (
        "the spec linter finds shape defects", FIXTURES, "scope",
        "proves the linter works against planted fixtures; the seed's own "
        "docs/specs/ are swept by the spec-lint.py step below"),
    "spec-lint.py": (
        "the seed's own two specs carry no fabricated sign-off, no invented "
        "status, and no live spec without contracts; uncovered and "
        "comment-only contracts each stay at a ratcheted budget", REAL, "coverage",
        "the coverage half is enumerated debt, not a pass: the budgets only stop "
        "those numbers RISING. A slug only a comment carries is a WARN and not "
        "coverage; SPEC_COMMENT_ONLY_BUDGET holds their count so it can only "
        "fall, but the ones already counted stay green on that weaker link; and a slug in a docstring or string still counts "
        "whatever the string says, verified: three contracts once became "
        "'covered' when a docstring in tests/seed-lint.py happened to name "
        "them, and the count fell 23 -> 20 with no test written. A contract whose §10 row cites a "
        "test that asserts something adjacent also still reads as covered. "
        "seed-lint's check_spec_rows_name_their_contract is the stricter "
        "companion: it requires the slug in the test the ROW cites"),
    "test-grill-lint.sh": (
        "the plan-of-record linter finds shape defects", FIXTURES, "scope",
        "proves the linter works; the seed's own active plan is swept by the "
        "grill-lint.py step below, and no other plan is"),
    "grill-lint.py": (
        "the seed's active plan of record is well formed: every increment has its "
        "fields, its dependencies exist and come first, and every contract and "
        "decision it names is filed", REAL, "coverage",
        "reads only the one plan ACTIVE_PLAN names in run.sh; every other plan "
        "under docs/plans/, frozen or not, is not linted. The linter prints SKIP "
        "and exits 0 when the plan file is missing, so an ACTIVE_PLAN left pointing "
        "at a renamed or deleted plan reads green"),
    "test-full-install.sh": (
        "every adapter delivers the runtime machinery it promises", TEMP, "coverage",
        "checks presence and the command roster, not the placement contract "
        "(test-install-placement.sh owns that)"),
    "test-install-placement.sh": (
        "M1/M2/M3/M7/M8/M9 over every destination an install writes", TEMP,
        "coverage",
        "discovers the destination set from a real install, so a destination "
        "added later is covered without anyone remembering — but discovery "
        "cannot see a destination the installer STOPPED writing, which is why "
        "the M1 completeness check walks the seed's own inventory instead. "
        "Classified `none` until a reviewer patched place_file to skip one "
        "protocol and watched the suite stay green"),
    "test-plant-state.sh": (
        "S1-S12: owner decisions survive, record agrees with disk", TEMP, "none", ""),
    "test-install-kernel-modes.sh": (
        "K1-K6: one kernel body, copy isolates, symlink is live", TEMP,
        "coverage",
        "K3 exercises one adapter and K5 re-runs under --copy, so neither saw "
        "the multi-adapter --symlink case where the pair flipped on every run "
        "and backups grew without bound. That case now lives in "
        "test-install-placement.sh's M3 section"),
    "test-install-adoption.sh": (
        "an install into a target that is not pristine: existing instructions, "
        "a partial install, a path in the way, a read-only target", TEMP, "coverage",
        "covers the failure shapes that were actually observed; a target can be "
        "non-pristine in ways nobody has thought of yet, and only those are here"),
    "test-prompt-hooks.sh": (
        "SPEC-0003 per-prompt injection: route-hook.py, status-hook.py and the "
        "Prime Agent extensions inject what the contract says and fail open",
        FIXTURES, "representation",
        "the shipped hooks run in a synthetic temp plant on synthetic prompt "
        "envelopes, not a real host session; the Prime extension's event-bus cases run the "
        "real extension and core against a simulated host and need a TypeScript runtime "
        "(Node with type stripping or Bun), so without one they print SKIPPED-PART and the "
        "gate workflow's opencode-plugin job, which installs one, requires them"),
    "test-codex.sh": (
        "Codex native roles, skill projections, commands, hook envelopes, drift and adaptation",
        FIXTURES, "representation",
        "runs installed hook commands in a temp project, without host trust, a live model or user config"),
    "test-opencode-plugin.sh": (
        "the OpenCode 2 plugin runs the three hook cores with no shell and under a timeout, "
        "hands back their text and refusal byte for byte, and fails open", FIXTURES, "representation",
        "a stub host context in a temp plant, not a live OpenCode 2 session; without bun on PATH "
        "only the structural half runs, the fixture half prints SKIPPED-PART and the gate summary "
        "names the step as passed in part. The gate workflow's opencode-plugin job installs a "
        "pinned, checksummed bun and sets CYPRESS_REQUIRE_BUN=1, so there the fixture half runs "
        "or the job fails"),
    "test-code-anchor.sh": (
        "SPEC-0003 code anchor: code-anchor.py records and compares branch, "
        "commit and uncommitted work", FIXTURES, "representation",
        "runs against Git repositories built from synthetic files, not a real "
        "governed repository"),
    "test-source-index.sh": (
        "SPEC-0007 source index: source-index.py inventories the code of every "
        "governed repository, links it, walks the links for impact, affected "
        "tests and anchors, and keeps a self-ignored cache rebuilt on any key "
        "change", FIXTURES, "representation",
        "runs against Git plants built from synthetic files (and one temp "
        "install for the graft rebuild), not a real governed repository; the "
        "timings of SPEC-0007 §5 are measured once at verify, not here"),
    "test-brief.sh": (
        "the brief composer carries both bootstrap blocks verbatim with slots filled, and the handback block",
        TEMP, "representation",
        "a brief is checked against the templates it was built from, not against what a worker then does"),
    "test-delivery-rules.sh": (
        "a rule that must reach a role is in that role's loaded prompt after an install, a prompt "
        "without it is named by role and rule, and install.sh --check says so",
        TEMP, "representation",
        "reads the composed agent files, not what a worker then does with the rule"),
    "test-cycle.sh": (
        "the cycle driver prints the ready batches, the held increments with their condition, "
        "the expected-red list, RED-hash mismatches and whether a ruling pass is owed, "
        "and writes the batch record only through its two subcommands",
        TEMP, "representation",
        "runs on a hand-written plan in a fresh install with synthetic commits, not a real round's history"),
    "test-cycle-export.sh": (
        "the data-only cycle export agrees with the cycle report on every status they share, lists each "
        "git-derived status as unavailable instead of approximating it, reads only under the plant root "
        "without following a link, imports no plant code, stays within its size and read limits, and "
        "writes nothing",
        TEMP, "representation",
        "runs on the hand-written cycle fixture in a fresh install, not a real round's plan, record or "
        "ledger-form increment files"),
    "test-worth-check.sh": (
        "SPEC-0009 worth check: the placed worth-check.py flags each fixture read-back test in "
        "Python, TypeScript and JavaScript and spares the logic, regression and security "
        "fixtures and an adversarial table an independent tester wrote, lists an unread language "
        "or a parametrized test it cannot read as not checked, honours a keep line with a reason, "
        "and holds a baseline that only shrinks",
        TEMP, "representation",
        "a heuristic judged against a hand-written fixture suite in a fresh install, not a real "
        "plant's tests; it never runs over this repository's own suite"),
    "test-resume-hook.sh": (
        "the cold-resume guard refuses new work to an idle worker and fails open",
        FIXTURES, "representation",
        "the fixture is a synthetic transcript tree with set mtimes, not a real session's"),
    "test-bound-hook.sh": (
        "the bounded-execution guard blocks what it claims to", FIXTURES, "representation",
        "the fixture is a synthetic command line, not a real session's"),
    "test-graft-tools.sh": (
        "the graft audit classifies backups and finds buried customization",
        FIXTURES, "scope", "fixture plants only; totality against a real install "
        "is asserted by test-install-placement.sh's M8 arm of case_recover"),
    "test-nested-checkout.sh": (
        "the three upward walkers stop at the plant root: an ancestor "
        "checkout's linter, register and roster are all unreachable, and the "
        "plant's own artifacts at its own repo root still are", TEMP, "coverage",
        "asserts the boundary BEHAVIOUR that seed-lint's canonical-block check "
        "can only hold byte-identical — three copies of one WRONG rule pass "
        "that check and fail this one. It also covers a fourth upward walk, "
        "test_agent_lint.py's roster lookup. Its own residual: it exercises the "
        "walkers that exist, so an upward walk added later is covered by "
        "nothing until someone adds it here"),
    "test_frontmatter_contract.py": (
        "what the one frontmatter reader DOES — nesting, comment boundary, "
        "repeated keys, refusal of a continuation — asserted against every "
        "published copy", REAL, "coverage",
        "the truth half of a pair whose other half is sameness: seed-lint's "
        "FRONTMATTER_COPIES holds the three copies byte-identical, a tautology, "
        "and one-word mutations applied to every copy passed every gate before "
        "this existed. Its own residual: it asserts the shapes the seed's "
        "frontmatter actually uses, so a shape nobody writes yet is unbound"),
    "test-tool-help.sh": (
        "every shipped tool with a CLI answers --help on its own terms, "
        "discovered by walking the tool directories rather than by a list",
        REAL, "coverage",
        "it asserts --help exits 0 and prints something, not that what it "
        "prints is accurate or current. Hooks are excluded by shape: they are "
        "invoked by a harness with a payload on stdin, never by a person with "
        "flags"),
    "roster-justification.py --gaps": (
        "every machinery node can answer why it is on the roster",
        REAL, "semantic",
        "it checks each node carries a `prevents:` and at least one peer edge — "
        "presence, not truth. Two reference documents point readers here as the "
        "published home for the roster's justification, and an adversarial pass "
        "found eight shipped `prevents:` lines that are false or already "
        "prevented by another node, every one of which passes this step. It "
        "does now print routing demand per corpus class rather than summing it, "
        "which is the defect SPEC-0002 forbids for --eval and this tool escaped "
        "only because the spec scopes itself to --eval. Its OTHER residual was "
        "narrower and worse and is now closed: a node it could not read used to "
        "leave the denominator, so `chmod 000` on one agent turned '0 gaps, of "
        "60' into '0 gaps, of 59' at exit 0 — a smaller denominator presented "
        "as a clean bill. It names and fails on an unreadable node now "
        "(test-lint-audibility.sh case 5)"),
    "test_prepare_release.py": (
        "tools/prepare-release.py stages the right CHANGELOG.md section into "
        ".github/RELEASE_NOTES.md, and refuses loudly on a missing entry or an "
        "already-tagged version", REAL, "semantic",
        "it exercises the extraction and the CLI against disposable temp repos, "
        "never the seed's own CHANGELOG.md — so a real entry's prose drifting "
        "from what canonize's humanizer pass produced is out of scope here; "
        "that pass is asserted where it runs, in canonize's own gate. It also "
        "cannot execute .github/workflows/release.yml, which only GitHub "
        "Actions can run; seed-lint's check_workflows holds that file's "
        "shape structurally instead"),
    "test-growth-audit.sh": (
        "UNKNOWN rows are disclosed rather than silently dropped", FIXTURES, "scope", ""),
    "test-agnosticism-lint.sh": (
        "the agnosticism floor finds leaked host IPs and pinned CVEs",
        FIXTURES, "scope", "seed-lint.py runs the same scanner over the real corpora"),
    "agnosticism-lint.py": (
        "no file the seed tracks names a term on the steward's local forbid "
        "list (.cypress/forbid.txt, gitignored), past the list's own !allow "
        "exemptions", REAL, "coverage",
        "it reads the list only where the list is: a clone, a worktree and CI "
        "hold none, and there the step prints SKIPPED and exits 0, so its green "
        "there checked no term. The list is as complete as the steward keeps "
        "it, and a project name nobody wrote into it is not seen; the "
        "objective classes (host IPs, advisories, home paths) are left to "
        "seed-lint.py, which runs them over the corpora, because the seed's "
        "fixtures plant them on purpose"),
    "test-prose-lint.sh": (
        "the prose linter finds its nine violation classes", FIXTURES, "scope", ""),
    "test-lint-audibility.sh": (
        "V5: an unreadable input is named and is fatal, in four linters",
        FIXTURES, "none", "the input set IS unreadable files; fixtures are the "
        "only way to produce one"),
    "prose-lint.py --file README.md": (
        "README.md on its own meets the prose floor", REAL, "coverage",
        "1 of ~340 markdown files; documentation/*-reference.md are exempt by a "
        "recorded genre decision in run.sh"),
    "prose-lint.py --file DOCUMENTATION.md": (
        "DOCUMENTATION.md on its own meets the prose floor", REAL, "coverage",
        "1 of ~340 markdown files; documentation/*-reference.md are exempt by a "
        "recorded genre decision in run.sh"),
    "prose-lint.py --file templates/knowledge-graph/_schema.md": (
        "the schema template every plant installs meets the prose floor", REAL,
        "coverage", "1 template of the many installed; the others are unchecked"),
    "prose-lint.py --file templates/knowledge-graph/index.md": (
        "the router index template every plant installs meets the prose floor",
        REAL, "coverage", "1 template of the many installed; the others are unchecked"),
    "test-status-register.sh": (
        "the status vocabulary is controlled and queryable", FIXTURES, "scope", ""),
    "test-session-metrics.sh": (
        "session-metrics.py judges a delivery entry's Session metrics block "
        "(SPEC-0006) and reports every entry for harvest", FIXTURES, "scope",
        "one case (X413) reads the shipped protocols/deliver.md; no seed tree "
        "holds a plant changelog, so the lint role has no real-tree partner"),
    "test-status-migrate.sh": (
        "status migration is exact and idempotent", FIXTURES, "scope", ""),
    "test-spec-convert.sh": (
        "SPEC-0010 spec conversion: the dry run reports the mechanical part and writes "
        "nothing, --write needs the steward's flag and the path, writes only the form, "
        "trust and Check lines with one backup, names an unrecognised shape, and the "
        "backup is audited as a shape migration",
        FIXTURES, "scope",
        "a fixture plant with hand-written specs, not a real plant's; it proves the "
        "mechanical edit, not that the converted spec then passes the plant's gate"),
    "test-seed-lint.sh": (
        "the seed linter's own contract, and that every check_* in it is either "
        "exercised by a planted violation or declared unprotected", REAL, "scope",
        "the planted violations run against a hermetic COPY, so they prove the "
        "linter fires and say nothing about the shipped tree; the real-tree "
        "seed-lint.py step is each row's partner. A check_* with no row is "
        "covered only by that real-tree run"),
    "test-verify-ledger.sh": (
        "verify-ledger.py rebuilds a monolith from a ledger plan and its leaves "
        "and names the first byte that differs", FIXTURES, "scope",
        "proves the tool works on fixtures; no real ledger is verified by the gate"),
    "test-ratchet-lint.sh": (
        "ratchet-lint.py refuses a loosened ceiling and a regrown ledger",
        FIXTURES, "scope",
        "a mini tree with a synthetic source; the real tree is the "
        "ratchet-lint.py step"),
    "test-legal-lint.sh": (
        "the legal citability contract", FIXTURES, "scope", ""),
    "test_corpus_match.py": (
        "tools/corpus-match.py proposes the corpus pages each manifest kind "
        "matches by the SPEC-0001 §6 rule, names an unreadable manifest and "
        "skips it, and says so when nothing matches", FIXTURES, "scope",
        "runs against the synthetic manifests and corpus subset under "
        "tests/fixtures/corpus-placement/, so a real corpus page whose key or "
        "name the rule cannot reach is not seen here; the installer's use of "
        "the proposal is held by test-install-placement.sh's M15"),
    "test-tool-corpus.sh": (
        "a page claiming portable stability ships code that compiles and works",
        REAL, "representation",
        "one page's verifier calls `yaml.safe_load`, and PyYAML is not stdlib. "
        "This used to be `if python3 -c 'import yaml'` with a SKIP branch that "
        "still printed PASS — and the seed's CI has no `pip install`, so both "
        "legs took it and a mandatory check went unexecuted inside a green "
        "gate. The suite now supplies its own stdlib `safe_load` for its own "
        "two fixtures, so the check runs everywhere. The residual is what that "
        "trades: where PyYAML is absent the verifier is exercised over a "
        "simpler parser than the one a user would have, so a defect that needs "
        "real YAML — anchors, flow style, type coercion — is reachable here "
        "only on a host that happens to have PyYAML installed"),
    "test_graph_lint.py": (
        "the graph linter's CLI contract; and node routing, per corpus class, "
        "gated on the GRAPH_* ratchets over the graph a fresh install places "
        "(test_graph_eval_gates_per_class: the seed's corpus exits 0, one "
        "planted breach exits 1)", FIXTURES, "scope",
        "the corpus half is also self-reference: its contract rows are copied "
        "from the steward plant's curated router tables (the corpus header "
        "records it), so that class is a consistency check; the paraphrase "
        "rows are owner prompts kept held out by the overlap check, and the "
        "adversarial rows were written against the router they bait. A grown "
        "plant's graph is not measured here"),
    "agent-lint.py --lint": (
        "roster frontmatter, and can_delegate == (spawn tool in tools)", REAL, "none", ""),
    "agent-lint.py --eval": (
        "routing, per corpus class, gated on confident-wrong = 0", REAL, "self-reference",
        "the contract class is co-authored with the triggers it scores and is "
        "labelled a consistency check; the paraphrase class is the held-out one, "
        "and an overlap check keeps it held out. SLACK, stated rather than left "
        "to be discovered: EVAL_THRESHOLD 0.95 against a measured 0.984 (60 of "
        "61) still passes at 58 of 61, so TWO more contract rows can stop "
        "routing to their own agent with this green. That headroom is deliberate — adding an agent shifts "
        "df globally and can drop unrelated routes — but it is slack, not a "
        "measurement. PARAPHRASE_FLOOR and the adversarial budget now carry "
        "none"),
    "test_agent_lint.py": (
        "the router's CLI contract and the corpus-honesty rules", REAL, "scope",
        "ROSTER resolves to the seed's own agents/ and --eval runs against the "
        "shipped corpus, so this DOES bind the tree — but only the roster and "
        "the golden rows. Breaking a shipped agent's routing_triggers fails it; "
        "breaking anything else in the seed does not."),
    "test_router_reach.py": (
        "no routing vocabulary is unreachable by its own inflection, in either "
        "router", REAL, "coverage",
        "it enumerates the vocabulary exhaustively but probes ONE inflection "
        "rule per word — the regular plural. An irregular a charter starts "
        "using (analyses/analysis is already known) is not measured, and the "
        "STEM_IRREGULAR map is deliberately tiny rather than a lexicon"),
    "seed-lint.py": (
        "one home per fact; kernel, body and eager budgets; manifest agreement; "
        "SINGLE_WRITER derived from install.sh by count and shape",
        REAL, "semantic",
        "most checks here are structural and mean what they say, and four rounds "
        "of adversarial mutation have been spent making that true: the mirror "
        "checks now read EVERY view of each reference document (summary table, "
        "per-node section, edge table, grouping), fail on an ABSENT mirror "
        "rather than skipping it, refuse a row that does not parse, and bind a "
        "cited test to the FILE that cites it. Each of those closed a "
        "demonstrated false green — including three checks added in an earlier "
        "round that were themselves inert. The one "
        "exception is each machinery node's `prevents:` — the failure the node's "
        "absence produces. The linter can tell that it exists, is at least 60 "
        "characters long, and does not contain the tail of `title:` (the text "
        "after its last em dash). It cannot tell whether it is "
        "TRUE, and an adversarial pass found eight shipped `prevents:` lines "
        "that are false or already prevented by another node. A well-formed "
        "untrue one passes this gate; only a reader who knows the domain "
        "catches it. SINGLE_WRITER's derivation has its own residual, and this "
        "is where SPEC-0001 §4 says it lives: it reads shell with regexes, so a "
        "write under a non-python inline interpreter or under `eval` is invisible "
        "to it. Two shapes the spec used to list here — a write inside a command "
        "substitution, and one on the right of a pipe — were re-tested and are "
        "caught. A third residual is the bigger one: the four placers were "
        "exempted WHOLESALE until 7.16.0, so a raw write hidden inside "
        "`place_file` destroyed a file outside the target with this gate green. "
        "They are counted rows now, but the check still sees only writes it can "
        "attribute to a function it can find. SPEC-0004's front-door checks "
        "are two, the install section's target paths and the front-door "
        "anchors: they hold names and links, not whether the prose around "
        "them is true"),
    "ratchet-lint.py": (
        "no budget, threshold or debt ledger has been loosened since it was "
        "recorded", REAL, "evidence",
        "it compares the shipped values against tests/ratchets.json and cannot "
        "stop someone editing both in one commit — what it stops is a limit "
        "being loosened SILENTLY, inside a change that looks like it is about "
        "something else. A tripwire, not a vault"),
    "test_gate_registry.py": (
        "the registry's parser sees every invocation spelling, and refuses in "
        "both directions", REAL, "scope",
        "the parser is exercised against synthetic run.sh files, but the suite "
        "also reads the REAL tests/run.sh — adding an unclassified step to it "
        "fails this suite. Verified. The real "
        "one is exercised by the step below"),
    "test_gate_pool.py": (
        "the shared concurrency budget clamps to [4, 64] and its cross-process "
        "token pool caps TOTAL leaf subprocesses across every parallel suite to "
        "that budget", REAL, "coverage",
        "it exercises the clamp and the pool bound over synthetic scenarios "
        "(sleep + a slot count), which is the cpu_count**2 explosion the pool "
        "exists to prevent; it does not re-run the real suites, so a suite that "
        "parallelised its scenarios but dropped an assertion is out of scope — "
        "that is each suite's own row, and each suite carries a red-on-break "
        "check. The exit-code aggregation half is pinned next door in "
        "test_run_parallel.py, which drives the same dispatch path"),
    "test_run_parallel.py": (
        "the parallel dispatcher fails the whole run when ANY step fails, "
        "aggregates every exit code rather than only the first, and names each "
        "failed step", REAL, "coverage",
        "it exercises the aggregation and exit-code contract over synthetic "
        "step lists (true/false/exit N), which is the invariant a naive `cmd &` "
        "scheme loses; it does not re-run the real 45-gate batch, so a step that "
        "PASSES for the wrong reason is out of its scope — that is each gate's "
        "own row above. The dispatcher itself is documented in the NON_STEP "
        "GUARDS below, since it is the runner, not a gate"),
    "gate-registry.py --lint": (
        "every gate in tests/run.sh declares what it reads and what it can miss",
        REAL, "semantic",
        "it checks that a classification EXISTS, not that it is true: a step "
        "whose entry wrongly claims `real-tree` passes here. The entries are "
        "prose an author must keep honest, and this gate only keeps them "
        "present and in sync with the runner"),
    "legal-lint.py": (
        "every legal entry states its edition, or is in the dated debt ledger",
        REAL, "evidence",
        "45 entries predate the check and sit in an enumerated ledger that may "
        "only shrink; the gate passes while they are outstanding, by design"),
}


def _run_sh_lines(raw: str):
    """tests/run.sh as (line number, logical line) pairs: a backslash
    continuation is joined onto the line it continues, which keeps that line's
    number, so a finding can name where the step starts."""
    start, buf = None, ""
    for n, line in enumerate(raw.splitlines(), 1):
        if start is None:
            start, buf = n, line
        else:
            buf += " " + line.lstrip()
        if buf.endswith("\\"):
            buf = buf[:-1].rstrip()
            continue
        yield start, buf
        start, buf = None, ""
    if start is not None:
        yield start, buf


def run_sh_invocations() -> list[tuple[int, str]]:
    """Every gate invocation in tests/run.sh as (line, step name), in order,
    repeats kept.

    The parser is deliberately forgiving about SHAPE and strict about coverage.
    An earlier version anchored the interpreter to the start of the line and
    required a `$ROOT`-spelled path, and silently missed four ordinary
    spellings — a line continuation, a step inside a
    subshell, an interpreter flag before the path, and a relative path without
    `$ROOT` — returning 4 of 8 real invocations while reporting OK. A registry
    that cannot see a gate is precisely the false green it exists to prevent,
    and it fails in the quietest possible way: by finding nothing to complain
    about.

    So: join continuations, then scan for an interpreter anywhere on the line
    rather than at its start, and accept a path with or without `$ROOT`.
    """
    raw = RUN_SH.read_text(encoding="utf-8")
    found = []
    for n, line in _run_sh_lines(raw):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        line = re.sub(r"\s+#.*$", "", line)
        for path, name in step_names_in(line):
            found.append((n, name))
    return found


def step_names_in(line: str) -> list[tuple[str, str]]:
    """The (script path, step name) pairs one logical line of tests/run.sh, or
    one `$ROOT`-spelled step command, invokes. The one parser: `--lint` reads
    run.sh through it and `--select` reads the steps file through it, so the
    key a step is classified under is the key it is selected under."""
    found = []
    # `bash`/`python3` anywhere on the line (inside `( ... )`, after `&&`,
    # after an `if ...; then`), with optional interpreter flags, and a path
    # that may or may not be spelled through $ROOT.
    # Three more spellings a reviewer found still invisible: direct
    # execution relying on the executable bit with no interpreter word at
    # all (`"$ROOT/tests/x.sh"`), an interpreter reached through a variable
    # (`$PY "$ROOT/tools/x.py"`), and a versioned binary (`python3.12`).
    # None appear in run.sh today, which is exactly why they are worth
    # matching: the failure mode is a future line nobody classifies, and
    # this tool reporting OK about it.
    # `templates/` joined the path alternation when the seed started running
    # templates/knowledge-graph/spec-lint.py over its own specs: a gate that
    # lives where the SHIPPED linters live was invisible here, and the
    # registry said OK about a step it could not see.
    for m in re.finditer(
            r'(?:\b(?:bash|sh|python3(?:\.\d+)?)\b|\$\{?[A-Z_]+\}?)?'
            r'((?:\s+-[A-Za-z]+)*)\s*'
            r'"?(?:\$\{?ROOT\}?/)?((?:' + "|".join(RUN_SH_STEP_DIRS) + r')'
            r'/[A-Za-z0-9_./-]+\.(?:sh|py))"?([^;&|)]*)',
            line):
        path, rest = m.group(2), m.group(3)
        if path.startswith("/dev/"):
            continue
        # tests/run-parallel.py is the RUNNER that dispatches the steps
        # below — infrastructure, not a gate that asserts a property of the
        # seed. It is accountable in NON_STEP_GUARDS (its false green is
        # losing a sub-step's failure) and pinned by tests/test_run_parallel.py,
        # so it is skipped here exactly like the analogous run.sh EXIT trap
        # has no step line to parse. It must live under a scanned directory
        # (runner_contract_problems refuses a runner reached from outside
        # them), so it is named explicitly rather than hidden by shape.
        if path == "tests/run-parallel.py":
            continue
        # run.sh names itself in its usage line, and calls this tool with
        # `--select` to narrow a partial run: neither is a gate.
        if path == "tests/run.sh" or (path == "tools/gate-registry.py"
                                      and re.search(r"--select\b", rest)):
            continue
        name = Path(path).name
        # A tool with a reporting mode and a checking mode is two different
        # steps; only the checking mode is a gate, and the registry must be
        # able to tell them apart. `--gaps` joined --lint/--eval when
        # roster-justification.py was wired in.
        flag = re.search(r"--(lint|eval|gaps)\b", rest)
        if flag:
            name = f"{name} --{flag.group(1)}"
        elif name == "prose-lint.py":
            # Named by each `--file` argument's path from the repository
            # root (SPEC-0004 PROSE_FLOOR_HELD_PER_FILE), so README.md and
            # integrations/<host>/README.md can never share a step name
            # the way a basename rule would make them. Every path argument
            # is kept in the name with its own spelling (`--file=`,
            # `--root`, `--glob`), so prose_step_problems() can refuse the
            # forms that are not one `--file PATH`. A flag given no value
            # (`--root` last on the line, or followed by another flag)
            # keeps its bare name, so it is refused like the valued form.
            args = re.findall(r'--(file|root|glob)\b(?:(=|\s+)(?!-)"?(?:\$\{?ROOT\}?/)?'
                              r'([^"\s]+)"?)?', rest)
            name = " ".join([name] + [f"--{flag}" + (f"{'=' if sep == '=' else ' '}{value}"
                                                     if value else "")
                                      for flag, sep, value in args])
        found.append((path, name))
    return found


def run_sh_steps() -> list[str]:
    """The gate steps tests/run.sh actually executes, in order, each once."""
    steps = []
    for _n, name in run_sh_invocations():
        if name not in steps:
            steps.append(name)
    return steps


def prose_step_problems() -> list[str]:
    """SPEC-0004 PROSE_FLOOR_HELD_PER_FILE: one prose-lint step per file.

    prose-lint's dash allowance is a rate, so a line handing it two files lets
    one file's excess hide in the other's slack. And `run_sh_steps()` lists a
    name once, so a second line resolving to the same name would merge into
    the first and never be seen. Both are refused here. So is any path
    argument other than `--file PATH`: `--root` and `--glob` scan files the
    step name does not show, and `--file=PATH` is the spelling the parser once
    missed, which let two files pass as one step. The refusal is scoped to
    prose-lint; whether any other tool may appear twice is not decided.
    """
    problems, first = [], {}
    for n, name in run_sh_invocations():
        if not name.startswith("prose-lint.py"):
            continue
        other = re.findall(r"--(?:root|glob)\b|--file=", name)
        if other:
            problems.append(
                f"tests/run.sh:{n} passes {', '.join(dict.fromkeys(other))} to "
                f"prose-lint; a prose step names its one file as `--file PATH`")
        count = len(re.findall(r"--file[ =]", name))
        if count > 1:
            problems.append(
                f"tests/run.sh:{n} hands {count} --file arguments to one "
                f"prose-lint step; the dash rate is then held over the files "
                f"together, so give each file its own add_step line")
        if name in first:
            problems.append(
                f"tests/run.sh:{first[name]} and tests/run.sh:{n} both resolve "
                f"to the step '{name}'; the second would merge into the first "
                f"and never count as a step of its own")
        else:
            first[name] = n
    return problems


def runner_contract_problems() -> list[str]:
    """What the runner must be, for any verdict below it to mean anything.

    Two one-token routes to a green gate, neither of which the step parser can
    see, because it is looking at which gates are listed rather than at whether
    the shell will act on what they return (a weakened `set -euo pipefail` is
    the third, held by `check_run_sh_shell_contract` in tests/seed-lint.py):

      - a gate line suffixed `|| true` (or `|| :`, or `; true`): the step runs,
        is parsed, is classified, and cannot fail.
      - a gate under a directory outside the parser's own alternation: invisible
        on ADD, and caught on MOVE only because the old key disappears.
    """
    raw = RUN_SH.read_text(encoding="utf-8")
    problems = []
    dirs = "|".join(RUN_SH_STEP_DIRS)
    for n, line in enumerate(raw.splitlines(), 1):
        stripped = re.sub(r"\s+#.*$", "", line.strip())
        if not stripped or stripped.startswith("#"):
            continue
        has_gate = re.search(rf'(?:{dirs})/[A-Za-z0-9_./-]+\.(?:sh|py)', stripped)
        if has_gate and re.search(r"(?:\|\|\s*(?:true|:)|;\s*true)\s*$", stripped):
            problems.append(
                f"tests/run.sh:{n} ends a gate line with `|| true` — the step "
                f"runs, is classified here, and cannot fail: {stripped}")
        if not has_gate and re.search(
                r'(?:\bbash|\bsh|\bpython3(?:\.\d+)?)\s+"?(?:\$\{?ROOT\}?/)'
                r'[A-Za-z0-9_./-]+\.(?:sh|py)', stripped):
            problems.append(
                f"tests/run.sh:{n} runs a gate from a directory this parser "
                f"does not scan ({dirs}) — it would be invisible to the "
                f"registry: {stripped}")
    return problems


def cmd_lint() -> int:
    steps = run_sh_steps()
    if not steps:
        print("gate-registry: FAIL — parsed zero steps out of tests/run.sh; the "
              "parser and the runner have diverged", file=sys.stderr)
        return 1
    problems = runner_contract_problems() + prose_step_problems() + partial_problems()
    for s in steps:
        if s not in GATES:
            problems.append(
                f"tests/run.sh runs '{s}' with no registry entry — say what it "
                f"asserts, what it reads, and which false green it can still "
                f"produce")
    for k in GATES:
        if k not in steps:
            problems.append(
                f"registry lists '{k}' but tests/run.sh no longer runs it — a "
                f"documented gate that does not run is the plainest false green "
                f"there is")
    for k, (asserts, scope, cls, _note) in GATES.items():
        if scope not in (FIXTURES, REAL, TEMP):
            problems.append(f"{k}: unknown scope {scope!r}")
        if cls not in ("coverage", "scope", "self-reference", "representation",
                       "evidence", "semantic", "none"):
            problems.append(f"{k}: unknown false-green class {cls!r}")
        if not asserts:
            problems.append(f"{k}: does not say what it asserts")
    if problems:
        for p in problems:
            print(f"  !! {p}", file=sys.stderr)
        print(f"gate-registry: FAIL ({len(problems)} finding(s))", file=sys.stderr)
        return 1
    fixture_only = sum(1 for k in steps if GATES[k][1] == FIXTURES)
    print(f"gate-registry: OK — {len(steps)} gate(s) classified; "
          f"{fixture_only} read fixtures only")
    return 0


def cmd_table() -> int:
    print("| Gate | Asserts | Reads | False green it can still produce |")
    print("|---|---|---|---|")
    for s in run_sh_steps():
        asserts, scope, cls, note = GATES[s]
        detail = f"**{cls}** — {note}" if note else (
            "—" if cls == "none" else f"**{cls}**")
        print(f"| `{s}` | {asserts} | {scope} | {detail} |")
    return 0


def cmd_summary() -> int:
    steps = run_sh_steps()
    by_scope: dict[str, int] = {}
    by_class: dict[str, int] = {}
    for s in steps:
        _a, scope, cls, _n = GATES[s]
        by_scope[scope] = by_scope.get(scope, 0) + 1
        by_class[cls] = by_class.get(cls, 0) + 1
    print(f"gates: {len(steps)}")
    print("  by what they read:")
    for k, v in sorted(by_scope.items()):
        print(f"    {k:<14} {v}")
    print("  by the false green they can still produce:")
    for k, v in sorted(by_class.items(), key=lambda kv: (-kv[1], kv[0])):
        print(f"    {k:<14} {v}")
    return 0


# --- partial runs: which steps a change or a shard selects -------------------
#
# `bash tests/run.sh` with no argument is the release gate: every step, one
# process. Two opt-in modes run FEWER steps, and neither is a release gate:
#
#   --changed [REF]   the steps whose declared inputs a change since REF touched,
#                     plus the cheap whole-tree lints, which always run
#   --shard I/N       one of N disjoint slices that together are the full gate,
#                     for CI jobs that run in parallel
#
# A step's inputs are DECLARED here, beside its false-green class, not guessed at
# run time: READS maps a step to the path prefixes it reads (its own script is
# implied). The declaration can be narrower than what the step really opens, so
# `--changed` is a fast first look, never a verdict: the false green it adds is
# `coverage` ("a step whose input set is wider than its declaration is skipped
# after a change it would have caught"). tests/test_gate_registry.py holds the
# part a machine can hold: every step is placed in exactly one of ALWAYS or
# READS, and every `$ROOT/<dir>/` a step's script names is inside its READS.

# What an install copies out of the seed. Every suite that installs reads all of
# it, so a change anywhere in it selects them.
PAYLOAD = ("install.sh", "manifest.json", "core/", "protocols/", "skills/",
           "agents/", "templates/", "tools/", "integrations/", "library-corpus/",
           "skill-corpus/", "tool-corpus/", "legal-corpus/", "agent-corpus/",
           "documentation/", "INSTALL.md", "INSTALL_PROMPT.md", "GRAFT_PROMPT.md",
           "HARVEST_PROMPT.md")
# What every suite stands on: a change here selects every step.
EVERYTHING = ("tests/run.sh", "tests/run-parallel.py", "tests/gate_pool.py",
              "tests/helpers/", "tools/gate-registry.py")

# Steps that run on every `--changed`: the whole-tree lints and the registry's own
# checks. Each reads the tree at large (or is the check on the gate itself) and
# takes seconds, so skipping them would be the saving that costs the most.
ALWAYS = frozenset({
    "seed-lint.py", "legal-lint.py", "agnosticism-lint.py", "spec-lint.py",
    "grill-lint.py", "ratchet-lint.py", "roster-justification.py --gaps",
    "agent-lint.py --lint", "agent-lint.py --eval", "gate-registry.py --lint",
    "test_gate_registry.py", "test_run_parallel.py", "test_gate_pool.py",
    "test_frontmatter_contract.py", "test_router_reach.py",
    "test_prepare_release.py", "test-session-metrics.sh",
})

# step key -> path prefixes it reads beyond its own script (a trailing / is a
# directory). Anything not in ALWAYS needs a row.
_INSTALLER = PAYLOAD + ("tests/fixtures/",)
READS: dict[str, tuple[str, ...]] = {
    "test-full-install.sh": _INSTALLER,
    "test-codex.sh": _INSTALLER,
    "test-install-placement.sh": _INSTALLER,
    "test-plant-state.sh": _INSTALLER,
    "test-install-kernel-modes.sh": _INSTALLER,
    "test-install-adoption.sh": _INSTALLER,
    "test-unified-graph-install.sh": _INSTALLER,
    "test-nested-checkout.sh": ("agents/", "integrations/", "tests/test_agent_lint.py"),
    "test-spec-lint.sh": ("templates/knowledge-graph/", "tests/fixtures/"),
    "test-grill-lint.sh": ("templates/", "tests/fixtures/"),
    "test-verify-ledger.sh": ("tools/verify-ledger.py", "tests/fixtures/"),
    "test-legal-lint.sh": ("tests/legal-lint.py", "legal-corpus/",
                           "tests/fixtures/"),
    "test-agnosticism-lint.sh": ("tools/agnosticism-lint.py", "tests/fixtures/"),
    "test-prose-lint.sh": ("tools/prose-lint.py", "templates/", "tests/fixtures/"),
    "test-lint-audibility.sh": ("tools/", "templates/knowledge-graph/", "protocols/deliver.md",
                                "tests/fixtures/"),
    "test-ratchet-lint.sh": ("tools/ratchet-lint.py", "tests/seed-lint.py", "tests/fixtures/"),
    "test-status-register.sh": ("tools/status-register.py", "tests/fixtures/"),
    "test-status-migrate.sh": ("tools/status-migrate.py", "tools/status-register.py",
                               "tests/fixtures/"),
    "test-spec-convert.sh": ("tools/spec-convert.py", "tools/graft-audit.py",
                             "templates/knowledge-graph/", "tests/fixtures/"),
    "test-graft-tools.sh": _INSTALLER + ("docs/decisions/", "docs/plans/", "docs/specs/"),
    "test-growth-audit.sh": _INSTALLER,
    "test_graph_lint.py": ("templates/knowledge-graph/", "tests/fixtures/"),
    "test-bound-hook.sh": ("integrations/",),
    "test-resume-hook.sh": ("integrations/",),
    "test-brief.sh": _INSTALLER,
    "test-delivery-rules.sh": _INSTALLER,
    "test-cycle.sh": _INSTALLER + ("tests/cycle-integrity.py", "tests/owner-scope.py"),
    "test-cycle-export.sh": _INSTALLER,
    "test-prompt-hooks.sh": PAYLOAD + ("tests/fixtures/", ".git/refs/tags/"),
    "test-opencode-plugin.sh": ("integrations/", "templates/knowledge-graph/", "core/AGENTS.md"),
    "test-code-anchor.sh": ("tools/code-anchor.py",),
    "test-source-index.sh": ("tools/", "templates/", "tests/fixtures/"),
    "test-worth-check.sh": _INSTALLER,
    "test-tool-help.sh": PAYLOAD + ("docs/specs/",),
    "test-tool-corpus.sh": ("tool-corpus/", "library-corpus/", "tools/corpus-match.py"),
    "test_corpus_match.py": ("tools/corpus-match.py", "tools/plant_walk.py", "library-corpus/",
                             "tests/fixtures/"),
    "test_agent_lint.py": ("agents/", "integrations/", "tools/"),
    "test-seed-lint.sh": ("tests/seed-lint.py", "docs/", "README.md", "tools/"),
    "prose-lint.py --file README.md": ("README.md", "tools/prose-lint.py"),
    "prose-lint.py --file DOCUMENTATION.md": ("DOCUMENTATION.md", "tools/prose-lint.py"),
    "prose-lint.py --file templates/knowledge-graph/_schema.md": (
        "templates/knowledge-graph/_schema.md", "tools/prose-lint.py"),
    "prose-lint.py --file templates/knowledge-graph/index.md": (
        "templates/knowledge-graph/index.md", "tools/prose-lint.py"),
}

# Rough CPU-seconds each step costs (user+sys of one run on a 16-core Linux
# host), the weights `--shard` balances by. A step missing here weighs 1, so a
# new step is still sharded, only less evenly until someone measures it.
COST: dict[str, float] = {
    "test-full-install.sh": 81,
    "test-tool-corpus.sh": 10,
    "test-resume-hook.sh": 2,
    "test-source-index.sh": 29,
    "test-install-placement.sh": 103,
    "test-cycle.sh": 72,
    "test-brief.sh": 36,
    "test-graft-tools.sh": 57,
    "test-ratchet-lint.sh": 0,
    "test-agnosticism-lint.sh": 1,
    "test-verify-ledger.sh": 0,
    "test-legal-lint.sh": 3,
    "test-prose-lint.sh": 2,
    "test-grill-lint.sh": 14,
    "test-spec-lint.sh": 6,
    "test-seed-lint.sh": 17,
    "test-install-kernel-modes.sh": 11,
    "test-install-adoption.sh": 43,
    "test-unified-graph-install.sh": 15,
    "test-bound-hook.sh": 10,
    "test-prompt-hooks.sh": 9,
    "test-lint-audibility.sh": 0,
    "test-growth-audit.sh": 37,
    "test-plant-state.sh": 24,
    "test-delivery-rules.sh": 9,
    "test-worth-check.sh": 6,
    "test-cycle-export.sh": 3,
    "test_graph_lint.py": 15,
    "test_corpus_match.py": 2,
    "test_agent_lint.py": 10,
    "test_gate_pool.py": 0,
    "test_run_parallel.py": 0,
}


def _norm_line(line: str, root: Path) -> str:
    """A steps-file line (one `printf %q`-quoted command) as the `$ROOT`-spelled
    text step_names_in reads: quoting undone, the absolute root put back as $ROOT."""
    import shlex
    try:
        words = shlex.split(line)
    except ValueError:
        words = line.split()
    base = root.as_posix().rstrip("/") + "/"
    return " ".join(w.replace(base, "$ROOT/") if w.startswith(base) else w for w in words)


def step_key(line: str, root: Path = ROOT) -> tuple[str, str] | None:
    """(script path, step key) of one steps-file line, None for a line that names
    no gate."""
    found = step_names_in(_norm_line(line, root))
    return found[0] if found else None


def _under(path: str, prefix: str) -> bool:
    return path == prefix or (prefix.endswith("/") and path.startswith(prefix))


def step_inputs(key: str, script: str) -> tuple[str, ...]:
    return (script,) + READS.get(key, ())


def affected(key: str, script: str, changed: list[str]) -> bool:
    """Whether a change to any of `changed` (repo-relative posix paths) can alter
    this step's verdict, by its declared inputs."""
    if any(_under(c, e) for c in changed for e in EVERYTHING):
        return True
    if key in ALWAYS:
        return True
    return any(_under(c, i) for c in changed for i in step_inputs(key, script))


def shard_of(keys: list[str], index: int, count: int) -> list[str]:
    """The keys shard `index` of `count` (1-based) runs. Longest-processing-time
    greedy over COST, ties broken by key: deterministic from the registry alone,
    so N jobs that each call it agree, every key lands in exactly one shard, and
    nothing is left to a job that happened not to start."""
    load = [0.0] * count
    homes: dict[str, int] = {}
    for k in sorted(keys, key=lambda k: (-COST.get(k, 1.0), k)):
        i = min(range(count), key=lambda j: (load[j], j))
        load[i] += COST.get(k, 1.0)
        homes[k] = i
    return [k for k in keys if homes[k] == index - 1]


def _vcs(*args: str) -> str:
    import subprocess
    r = subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, text=True)
    if r.returncode != 0:
        raise SystemExit(f"gate-registry: git {' '.join(args)} failed: {r.stderr.strip()}")
    return r.stdout


def changed_files(base: str | None) -> list[str]:
    """Paths changed since `base` (committed, staged, unstaged) plus untracked
    ones. `base` None is the merge base with origin/main, else HEAD."""
    if base is None:
        try:
            base = _vcs("merge-base", "HEAD", "origin/main").strip() or "HEAD"
        except SystemExit:
            base = "HEAD"
    out = _vcs("diff", "--name-only", "-z", base).split("\0")
    out += _vcs("ls-files", "--others", "--exclude-standard", "-z").split("\0")
    return sorted({p for p in out if p})


def cmd_select(steps_file: str, changed: str | None, use_changed: bool,
               shard: str | None) -> int:
    """Rewrite the steps file run.sh built down to the selected steps, and say so.
    `--changed` filters first, then `--shard` slices what is left, so shards of a
    changed run still partition it."""
    lines = [ln for ln in Path(steps_file).read_text(encoding="utf-8").splitlines() if ln.strip()]
    parsed = []
    for ln in lines:
        k = step_key(ln)
        if k is None:
            print(f"gate-registry: FAIL - a step line names no classified gate: {ln}",
                  file=sys.stderr)
            return 1
        parsed.append((ln, k[0], k[1]))
    keep = parsed
    note = []
    if use_changed:
        files = changed_files(changed)
        keep = [t for t in keep if affected(t[2], t[1], files)]
        note.append(f"--changed: {len(files)} changed path(s) select {len(keep)} of "
                    f"{len(parsed)} step(s)")
    if shard:
        m = re.fullmatch(r"(\d+)/(\d+)", shard)
        if not m or not (1 <= int(m.group(1)) <= int(m.group(2))):
            print(f"gate-registry: --shard wants I/N with 1 <= I <= N, got {shard!r}",
                  file=sys.stderr)
            return 2
        mine = set(shard_of([t[2] for t in keep], int(m.group(1)), int(m.group(2))))
        keep = [t for t in keep if t[2] in mine]
        note.append(f"--shard {shard}: {len(keep)} step(s)")
    Path(steps_file).write_text("".join(t[0] + "\n" for t in keep), encoding="utf-8")
    print("gate-registry: PARTIAL GATE, not the release gate (" + "; ".join(note) + ")")
    return 0


def partial_problems() -> list[str]:
    """The declarations above agree with tests/run.sh: every step is in ALWAYS or
    has READS, nothing names a step that does not run, and each READS prefix
    matches a tracked file."""
    if RUN_SH.resolve() != (ROOT / "tests" / "run.sh").resolve():
        return []          # a fixture runner (the registry's own tests) has no declarations
    steps = set(run_sh_steps())
    out = []
    for k in sorted(steps):
        if k not in ALWAYS and k not in READS:
            out.append(f"'{k}' is neither in ALWAYS nor in READS: say which inputs "
                       f"select it under --changed")
        if k in ALWAYS and k in READS:
            out.append(f"'{k}' is in both ALWAYS and READS")
    for k in sorted((set(ALWAYS) | set(READS) | set(COST)) - steps):
        out.append(f"'{k}' is declared for partial runs but tests/run.sh no longer runs it")
    try:
        tracked = _vcs("ls-files").splitlines()
    except SystemExit:
        tracked = []
    for k, prefixes in sorted(READS.items()):
        for pre in prefixes:
            if tracked and not pre.startswith(".git/") and not any(_under(t, pre) for t in tracked):
                out.append(f"READS['{k}'] names '{pre}', which matches no tracked file")
    return out


# Guards that are NOT steps in tests/run.sh and are therefore invisible to the
# parser above — but which can still produce a false green, which is what this
# file exists to record. A run-level EXIT trap is still a gate; it just has no
# line for `cmd_lint` to find, so it had no row here at all.
NON_STEP_GUARDS = {
    "gate_pool.py (shared concurrency budget + scenario dispatcher)": (
        "the gate's ONE concurrency knob ($GATE_JOBS clamped to [4,64], else "
        "the I/O-oversubscribed auto default clamp(cpu*2, 8, 64)) "
        "and its cross-process token pool, so the TOTAL leaf subprocesses across "
        "every parallel suite stay <= the budget (never cpu_count**2), plus the "
        "grouped-output / exit-code aggregation every internally-parallel suite "
        "and run-parallel.py share",
        "coverage",
        "NOT a gate: it asserts nothing about the seed, it RUNS the scenarios "
        "that do. Invisible to the step parser because no run.sh line names it — "
        "the suites call it internally. Its false green is the `cmd &` one — a "
        "failing scenario reported green — pinned by tests/test_run_parallel.py "
        "(which drives this module's dispatch/aggregation) and by every suite's "
        "own red-on-break check. BLIND TO: whether a scenario passed for the "
        "right reason (each suite's own asserts own that), and it takes no seed "
        "snapshot — the whole-run _seed_digest EXIT trap stays the single "
        "integrity guard."),
    "run-parallel.py (tests/run.sh step dispatcher)": (
        "every gate step run.sh hands it runs, its exit code is aggregated, and "
        "a single red step fails the whole gate (exit 1) with the step named — "
        "so parallelising the run did not weaken `set -euo pipefail`'s abort",
        "coverage",
        "NOT a gate: it asserts nothing about the seed, it RUNS the gates that "
        "do, so the step parser skips it by name. Its false green is the one a "
        "`cmd &` scheme has — a failing step reported green — and that is pinned "
        "by tests/test_run_parallel.py, a real step above. BLIND TO: whether a "
        "step passed for the right reason (each gate's own row owns that), and "
        "it takes no seed snapshot of its own — the whole-run _seed_digest EXIT "
        "trap remains the single integrity guard, unchanged."),
    "run.sh --changed / --shard (partial runs)": (
        "a slice of the gate runs: --changed the steps whose DECLARED reads a "
        "change touched plus the whole-tree lints, --shard one of N disjoint "
        "slices whose union is every step",
        "coverage",
        "NOT a gate, and never the release gate: both print PARTIAL GATE and the "
        "unflagged `bash tests/run.sh` is untouched. --changed is blind to a "
        "read the declaration omits (READS in this file is hand-kept; "
        "tests/test_gate_registry.py holds only that every step is placed and "
        "that the directories a step's script names are inside its READS), and to "
        "a step whose verdict moves with something no file records (the date, "
        "the network, a tag). --shard is blind to nothing by itself, but a CI "
        "matrix that drops a leg runs less than the gate: the gate workflow's "
        "gate-complete job needs every leg for that reason."),
    "_seed_digest (tests/run.sh EXIT trap)": (
        "the gate did not modify the seed it was testing — type, mode, path, "
        "bytes (sha256) and link target, over the tree and over .git",
        "coverage",
        "BLIND TO: (1) .git/objects and .git/logs, pruned because they churn on "
        "any read — a file written into either is invisible; (2) mtime-only "
        "changes, deliberately, since a read can touch them; (3) bytecode under "
        "__pycache__/*.pyc, deliberately, since a gate run creates it; (4) "
        "workspace/.build, the gitignored native build cache, pruned because it "
        "holds tens of GB a workspace build rewrites and the seed never ships "
        "it. A git read that would refresh .git/index is kept from writing it by "
        "GIT_OPTIONAL_LOCKS=0, so that read is not reported as a suite write. It is NO "
        "LONGER blind to a stray .pyc outside __pycache__ (the 7.13.1 "
        "regression), nor to a same-length content edit — cksum was a 32-bit "
        "affine CRC and a collision was constructed on demand; sha256 "
        "replaced it at a measured cost of 2ms over 482 files. It is also no "
        "longer GNU-only: `find -printf` and `sha256sum` are absent on macOS, "
        "so this died on its first line under `set -e` with zero diagnostic and "
        "the mac leg of the CI matrix executed no gates at all. The walk is "
        "python3 now, which every suite here already requires."),
    ".github/workflows/gate.yml": (
        "the seed's own gate runs on every push and pull request, on two "
        "platforms, with no `pip install` step — so a third-party import in a "
        "default-gate test fails there even where it passes locally",
        "evidence",
        "NOT a step in tests/run.sh, and nothing in the gate asserts the "
        "workflow exists: deleting the file leaves every suite green, which is "
        "why `check_workflows` in tests/seed-lint.py now holds its shape. "
        "What no check can hold is whether a run ever went GREEN — the file is "
        "untracked as of 7.16.0 and has never executed, so the macOS leg in "
        "particular is configured rather than demonstrated. Its opencode-plugin "
        "job is the one place the OpenCode plugin's fixture half is required "
        "to run; check_workflows holds that the job names the test, the "
        "checksum and CYPRESS_REQUIRE_BUN=1, not that GitHub ran it."),
}


def main() -> int:
    arg = sys.argv[1] if len(sys.argv) > 1 else "--lint"
    if arg in ("-h", "--help"):
        print(__doc__)
        return 0
    if arg == "--lint":
        return cmd_lint()
    if arg == "--table":
        rc = cmd_table()
        print()
        print("NON-STEP GUARDS (not parsed from run.sh; still able to go green wrongly):")
        for name, (asserts, cls, residual) in sorted(NON_STEP_GUARDS.items()):
            print(f"  {name}")
            print(f"    asserts : {asserts}")
            print(f"    class   : {cls}")
            print(f"    residual: {residual}")
        return rc
    if arg == "--select":
        import argparse
        ap = argparse.ArgumentParser(prog="gate-registry.py --select")
        ap.add_argument("steps_file")
        ap.add_argument("--changed", nargs="?", const="", default=None)
        ap.add_argument("--shard")
        a = ap.parse_args(sys.argv[2:])
        return cmd_select(a.steps_file, a.changed or None, a.changed is not None, a.shard)
    if arg == "--summary":
        rc = cmd_summary()
        print(f"  non-step guards recorded: {len(NON_STEP_GUARDS)} "
              f"(run --table for what each can still miss)")
        return rc
    print(f"unknown option {arg} (try --help)", file=sys.stderr)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
