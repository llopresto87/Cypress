#!/usr/bin/env python3
"""The gate registry's own regression.

`tools/gate-registry.py` audits whether every gate is classified, and had
nothing auditing it. Its parser shipped seeing 4 of 8 ordinary invocation
spellings while reporting OK — the quietest possible false green, since a gate
it cannot see is not reported as unclassified, it is simply not there. That was
fixed twice, and both fixes were held in place by nothing.

Stdlib unittest, like every other suite here; no third-party imports.
"""

from __future__ import annotations

import contextlib
import importlib.util
import io
import os
import pathlib
import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
SEED = HERE.parent
TOOL = SEED / "tools" / "gate-registry.py"


def load_tool():
    spec = importlib.util.spec_from_file_location("gate_registry_under_test", TOOL)
    mod = importlib.util.module_from_spec(spec)
    sys.modules["gate_registry_under_test"] = mod
    spec.loader.exec_module(mod)
    return mod


class ParserTests(unittest.TestCase):
    """Every spelling a reviewer could construct must be visible.

    Each line below was, at some point, invisible to this parser while it
    reported OK. They are kept as one table because the defect is not any single
    spelling — it is the parser being narrower than the shell it reads.
    """

    SPELLINGS = {
        'bash "$ROOT/tests/test-plain.sh"': "test-plain.sh",
        'if [ -f x ]; then bash "$ROOT/tests/test-guarded.sh"; fi': "test-guarded.sh",
        '( cd "$ROOT" && bash "$ROOT/tests/test-subshell.sh" )': "test-subshell.sh",
        '( cd "$ROOT" && bash tests/test-relative.sh )': "test-relative.sh",
        'python3 -u "$ROOT/tools/test-flagged.py"': "test-flagged.py",
        '"$ROOT/tests/test-direct-exec.sh"': "test-direct-exec.sh",
        '$PY "$ROOT/tools/test-var-interp.py"': "test-var-interp.py",
        'python3.12 "$ROOT/tools/test-versioned.py"': "test-versioned.py",
        'bash "$ROOT/tests/test-with-args.sh" --some-arg': "test-with-args.sh",
    }

    def setUp(self):
        self.mod = load_tool()
        self.tmp = Path(tempfile.mkdtemp(prefix="cypress-gatereg-"))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)

    def _steps_for(self, lines):
        run_sh = self.tmp / "run.sh"
        run_sh.write_text("#!/usr/bin/env bash\nset -euo pipefail\n" + "\n".join(lines) + "\n")
        self.mod.RUN_SH = run_sh
        return self.mod.run_sh_steps()

    def test_every_invocation_spelling_is_seen(self):
        steps = self._steps_for(list(self.SPELLINGS))
        for line, expected in self.SPELLINGS.items():
            with self.subTest(line=line):
                self.assertIn(expected, steps,
                              f"parser did not see {expected!r} in: {line}")

    def test_a_line_continuation_is_joined(self):
        steps = self._steps_for(['bash \\', '    "$ROOT/tests/test-continued.sh"'])
        self.assertIn("test-continued.sh", steps)

    def test_comments_are_not_steps(self):
        steps = self._steps_for(['# bash "$ROOT/tests/test-commented.sh"',
                                 'bash "$ROOT/tests/test-real.sh"'])
        self.assertNotIn("test-commented.sh", steps)
        self.assertIn("test-real.sh", steps)

    def test_a_flag_distinguishes_two_runs_of_one_tool(self):
        steps = self._steps_for([
            'python3 "$ROOT/integrations/claude-code/agent-lint.py" --lint --dir "$ROOT/agents"',
            'python3 "$ROOT/integrations/claude-code/agent-lint.py" --eval --dir "$ROOT/agents"',
        ])
        self.assertIn("agent-lint.py --lint", steps)
        self.assertIn("agent-lint.py --eval", steps)

    def test_parsing_nothing_is_itself_a_failure(self):
        """A parser that matches no steps must not report a clean registry —
        that is the shape the original defect took."""
        run_sh = self.tmp / "empty-run.sh"
        run_sh.write_text("#!/usr/bin/env bash\necho nothing here\n")
        self.mod.RUN_SH = run_sh
        # Captured: this asserts a FAILURE, and letting its banner reach the
        # gate log puts the word FAIL in a clean run. A passing suite should not
        # print the thing a reader scans for.
        buf_out, buf_err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(buf_out), contextlib.redirect_stderr(buf_err):
            rc = self.mod.cmd_lint()
        self.assertNotEqual(rc, 0, "zero parsed steps must fail, not pass")
        self.assertIn("parsed zero steps", buf_err.getvalue() + buf_out.getvalue())


class RefusalTests(unittest.TestCase):
    """The registry refuses in both directions, and both were proved by hand
    once. This is what keeps them proved."""

    def setUp(self):
        self.mod = load_tool()
        self.tmp = Path(tempfile.mkdtemp(prefix="cypress-gatereg2-"))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)

    def _lint_with(self, lines, gates=None):
        """Run cmd_lint against a fixture run.sh AND a fixture GATES dict.

        Leaving the real 34-entry GATES in place while pointing RUN_SH at a
        two-line fixture made every clean `bash tests/run.sh` print thirty
        "registry lists X but run.sh no longer runs it" lines and a
        `gate-registry: FAIL` banner as routine noise. That is not a false green
        — the suite still turns genuinely red — but a passing run that prints
        FAIL teaches a reader to skim past the word, and defeats any `grep FAIL`
        someone wraps around the gate. The fixture gets a fixture roster.
        """
        run_sh = self.tmp / "run.sh"
        # A fixture runner is still a runner: `cmd_lint` holds the shell
        # contract as well as the roster, so the fixture carries the same
        # options the real one must.
        run_sh.write_text("#!/usr/bin/env bash\nset -euo pipefail\n"
                          + "\n".join(lines) + "\n")
        self.mod.RUN_SH = run_sh
        self.mod.GATES = gates if gates is not None else {}
        # the partial-run declarations follow the fixture roster too
        self.mod.ALWAYS, self.mod.READS, self.mod.COST = frozenset(self.mod.GATES), {}, {}
        buf_out, buf_err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(buf_out), contextlib.redirect_stderr(buf_err):
            rc = self.mod.cmd_lint()
        return rc

    def test_an_unclassified_step_is_refused(self):
        rc = self._lint_with(['bash "$ROOT/tests/test-classified.sh"',
                              'bash "$ROOT/tests/test-brand-new-unclassified.sh"'],
                             gates={"test-classified.sh": ("x", "fixtures", "none", "")})
        self.assertNotEqual(rc, 0, "a step with no registry entry must fail")

    def test_a_registered_step_that_no_longer_runs_is_refused(self):
        """A documented gate that does not run is the plainest false green
        there is."""
        rc = self._lint_with(['bash "$ROOT/tests/test-still-there.sh"'],
                             gates={
                                 "test-still-there.sh": ("x", "fixtures", "none", ""),
                                 "test-retired-but-still-listed.sh": ("y", "fixtures", "none", ""),
                             })
        self.assertNotEqual(rc, 0, "an entry for a step not in run.sh must fail")

    def test_a_fully_matching_pair_passes(self):
        """The other direction, so the two refusals above are not just a tool
        that always fails."""
        rc = self._lint_with(['bash "$ROOT/tests/test-only.sh"'],
                             gates={"test-only.sh": ("x", "fixtures", "none", "")})
        self.assertEqual(rc, 0, "a run.sh and registry that agree must pass")


class ProseFloorPerFileTests(unittest.TestCase):
    """SPEC-0004 PROSE_FLOOR_HELD_PER_FILE: one prose-lint step per file, named
    by its path from the repository root, so one file's excess cannot hide in
    another's slack and two files with one basename cannot merge into one step.
    """

    PROSE = 'add_step python3 "$ROOT/tools/prose-lint.py"'

    def setUp(self):
        self.mod = load_tool()
        self.tmp = Path(tempfile.mkdtemp(prefix="cypress-gatereg3-"))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)

    def _run_sh(self, lines):
        run_sh = self.tmp / "run.sh"
        run_sh.write_text("#!/usr/bin/env bash\nset -euo pipefail\n"
                          + "\n".join(lines) + "\n", encoding="utf-8")
        self.mod.RUN_SH = run_sh
        return run_sh

    def _lint_classified(self):
        """cmd_lint with every parsed step classified, so the only refusal
        left to fire is the one under test."""
        self.mod.GATES = {s: ("x", self.mod.REAL, "coverage", "")
                          for s in self.mod.run_sh_steps()}
        buf_out, buf_err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(buf_out), contextlib.redirect_stderr(buf_err):
            rc = self.mod.cmd_lint()
        return rc, buf_err.getvalue() + buf_out.getvalue()

    def test_prose_lint_one_step_per_file(self):
        """PROSE_FLOOR_HELD_PER_FILE: each invocation is its own step, named
        `prose-lint.py --file <path>`; and the real tests/run.sh has one step
        for README.md and one for DOCUMENTATION.md."""
        self._run_sh([f'{self.PROSE} --file "$ROOT/README.md"',
                      f'{self.PROSE} --file "$ROOT/DOCUMENTATION.md"'])
        steps = self.mod.run_sh_steps()
        self.assertIn("prose-lint.py --file README.md", steps)
        self.assertIn("prose-lint.py --file DOCUMENTATION.md", steps)
        real = load_tool().run_sh_steps()
        self.assertIn("prose-lint.py --file README.md", real,
                      "the real tests/run.sh must run prose-lint over README.md alone")
        self.assertIn("prose-lint.py --file DOCUMENTATION.md", real,
                      "the real tests/run.sh must run prose-lint over DOCUMENTATION.md alone")

    def test_prose_lint_multi_file_refused(self):
        """PROSE_FLOOR_HELD_PER_FILE and §7 BLENDED_PROSE_STEP: a line passing
        two --file arguments makes --lint exit 1 naming the line."""
        self._run_sh(['bash "$ROOT/tests/test-other.sh"',
                      f'{self.PROSE} --file "$ROOT/README.md" --file "$ROOT/DOCUMENTATION.md"'])
        rc, text = self._lint_classified()
        self.assertEqual(rc, 1, "a prose-lint line with two --file arguments must be refused")
        self.assertIn("run.sh:4", text, "the refusal must name the offending line")
        # The `--file=PATH` spelling is the same two files on one line; the
        # parser once read only `--file PATH`, so this form passed --lint.
        self._run_sh(['bash "$ROOT/tests/test-other.sh"',
                      f'{self.PROSE} --file="$ROOT/README.md" --file="$ROOT/DOCUMENTATION.md"'])
        rc, text = self._lint_classified()
        self.assertEqual(rc, 1, "two --file= arguments on one prose-lint line must be refused")
        self.assertIn("run.sh:4", text, "the refusal must name the offending line")

    def test_prose_lint_other_argument_forms_refused(self):
        """PROSE_FLOOR_HELD_PER_FILE: a prose-lint step names its one file as
        `--file PATH`. `--file=`,
        `--root` and `--glob` each let a line scan files its step name does not
        show, so each is refused on any prose-lint line."""
        for arg in ('--file="$ROOT/README.md"',
                    '--root "$ROOT/docs"',
                    '--glob "*.md" --file "$ROOT/README.md"',
                    # a bare flag with no value: the name must still show it
                    '--root',
                    '--file "$ROOT/README.md" --root'):
            with self.subTest(arg=arg):
                self._run_sh([f'{self.PROSE} {arg}'])
                rc, text = self._lint_classified()
                self.assertEqual(rc, 1, f"a prose-lint line with {arg} must be refused")
                self.assertIn("run.sh:3", text, "the refusal must name the offending line")

    def test_prose_lint_same_name_refused(self):
        """PROSE_FLOOR_HELD_PER_FILE and §7 PROSE_STEP_NAME_COLLISION: two
        prose-lint lines resolving to one step name make --lint exit 1 naming
        both lines, instead of merging the second into the first; README.md and
        integrations/example/README.md are two steps (AC-29)."""
        self._run_sh([f'{self.PROSE} --file "$ROOT/README.md"',
                      f'{self.PROSE} --file "$ROOT/README.md"'])
        rc, text = self._lint_classified()
        self.assertEqual(rc, 1, "two prose-lint lines with one step name must be refused")
        self.assertIn("run.sh:3", text, "the refusal must name the first line")
        self.assertIn("run.sh:4", text, "the refusal must name the second line")
        self._run_sh([f'{self.PROSE} --file "$ROOT/README.md"',
                      f'{self.PROSE} --file "$ROOT/integrations/example/README.md"'])
        steps = self.mod.run_sh_steps()
        self.assertIn("prose-lint.py --file README.md", steps)
        self.assertIn("prose-lint.py --file integrations/example/README.md", steps)
        rc, text = self._lint_classified()
        self.assertEqual(rc, 0, f"two distinct prose steps must lint clean: {text}")


class RealTreeTests(unittest.TestCase):
    def test_a_neutralized_gate_line_is_refused(self):
        """`|| true` leaves a parsed, classified step unable to fail."""
        mod = load_tool()
        raw = mod.RUN_SH.read_text(encoding="utf-8")
        line = next(l for l in raw.splitlines()
                    if re.search(r'bash "\$ROOT/tests/[a-z0-9-]+\.sh"$', l.strip()))
        self._assert_refused(mod, raw.replace(line, line + " || true"),
                             "|| true")

    def test_a_gate_outside_the_scanned_directories_is_refused(self):
        """A gate outside the scanned directories runs unseen by the registry."""
        mod = load_tool()
        raw = mod.RUN_SH.read_text(encoding="utf-8")
        self._assert_refused(mod, raw + '\nbash "$ROOT/scripts/newgate.sh"\n',
                             "does not scan")

    def _assert_refused(self, mod, mutated_run_sh, expected_fragment):
        with tempfile.TemporaryDirectory() as td:
            path = pathlib.Path(td) / "run.sh"
            path.write_text(mutated_run_sh, encoding="utf-8")
            original, mod.RUN_SH = mod.RUN_SH, path
            try:
                problems = mod.runner_contract_problems()
            finally:
                mod.RUN_SH = original
        self.assertTrue(
            any(expected_fragment in p for p in problems),
            f"expected a {expected_fragment!r} finding, got {problems}")


class PartialRunTests(unittest.TestCase):
    """`tests/run.sh --changed` and `--shard` (tools/gate-registry.py, "partial
    runs"). Neither may become a way to a green release gate: the selection has
    to be derived from the same parser as the full run, refuse what it cannot
    place, and leave the unflagged gate untouched."""

    def setUp(self):
        self.mod = load_tool()
        self.tmp = Path(tempfile.mkdtemp(prefix="cypress-gatereg3-"))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.steps = [(k, p) for p, k in self._real_steps()]

    def _real_steps(self):
        """(script path, key) of every step run.sh adds, read the way the gate
        reads them: from the add_step lines, spelled as a steps file spells them."""
        out = []
        raw = self.mod.RUN_SH.read_text(encoding="utf-8")
        for line in raw.splitlines():
            if line.startswith("add_step "):
                found = self.mod.step_names_in(line)
                out.extend(found)
        return out

    def test_every_real_step_is_in_always_or_has_reads(self):
        self.assertEqual(self.mod.partial_problems(), [])

    def test_the_declarations_name_only_real_steps_and_paths(self):
        real = set(self.mod.run_sh_steps())
        for k in set(self.mod.ALWAYS) | set(self.mod.READS) | set(self.mod.COST):
            self.assertIn(k, real, k)

    def test_shards_partition_the_steps_exactly(self):
        keys = [k for k, _ in self.steps]
        self.assertGreater(len(keys), 40)
        for n in (1, 2, 3, 4, 7):
            with self.subTest(shards=n):
                parts = [self.mod.shard_of(keys, i, n) for i in range(1, n + 1)]
                flat = [k for part in parts for k in part]
                self.assertEqual(sorted(flat), sorted(keys), "a step lost or run twice")
                self.assertTrue(all(parts), "an empty shard")

    def test_shard_is_deterministic_and_order_independent(self):
        keys = [k for k, _ in self.steps]
        a = self.mod.shard_of(keys, 2, 3)
        b = self.mod.shard_of(list(reversed(keys)), 2, 3)
        self.assertEqual(sorted(a), sorted(b))

    def test_shards_are_balanced_by_cost(self):
        keys = [k for k, _ in self.steps]
        loads = [sum(self.mod.COST.get(k, 1.0) for k in self.mod.shard_of(keys, i, 3))
                 for i in (1, 2, 3)]
        biggest = max(self.mod.COST.get(k, 1.0) for k in keys)
        self.assertLessEqual(max(loads) - min(loads), biggest + 1e-9, loads)

    def _selected(self, changed):
        return {k for k, script in self.steps if self.mod.affected(k, script, changed)}

    def test_a_workspace_change_selects_only_the_always_lints(self):
        got = self._selected(["workspace/src/main.rs", "workspace/DEVELOPMENT.md", "CHANGELOG.md"])
        self.assertEqual(got, set(self.mod.ALWAYS) & {k for k, _ in self.steps})

    def test_a_change_to_a_step_script_selects_that_step(self):
        got = self._selected(["tests/test-brief.sh"])
        self.assertIn("test-brief.sh", got)
        self.assertNotIn("test-full-install.sh", got)

    def test_a_payload_change_selects_every_installing_suite(self):
        got = self._selected(["protocols/grow.md"])
        for k in ("test-full-install.sh", "test-install-placement.sh", "test-plant-state.sh",
                  "test-install-kernel-modes.sh", "test-brief.sh"):
            self.assertIn(k, got)
        self.assertNotIn("test-resume-hook.sh", got)

    def test_a_change_to_the_gate_itself_selects_everything(self):
        for path in ("tests/run.sh", "tests/gate_pool.py", "tests/helpers/plant.sh",
                     "tools/gate-registry.py"):
            with self.subTest(path=path):
                self.assertEqual(self._selected([path]), {k for k, _ in self.steps})

    def test_a_declared_read_selects_its_step(self):
        for k, script in self.steps:
            for pre in self.mod.READS.get(k, ()):
                if pre.startswith(".git/"):
                    continue
                probe = pre if not pre.endswith("/") else pre + "x"
                if any(probe == e or (e.endswith("/") and probe.startswith(e))
                       for e in self.mod.EVERYTHING):
                    continue
                with self.subTest(step=k, read=pre):
                    self.assertTrue(self.mod.affected(k, script, [probe]))

    def test_the_script_names_no_tree_directory_its_reads_omit(self):
        """The one part of the declaration a machine can hold: a `$ROOT/<dir>/` a
        step's own script spells out is something that step reads, so the
        declaration must cover it (or be a tests/ helper, which EVERYTHING and
        tests/fixtures/ already carry)."""
        tops = re.compile(r'(?:\$\{?ROOT\}?|\$\{?SEED(?:_ROOT)?\}?)/'
                          r'((?:protocols|skills|agents|core|templates|tools|integrations|'
                          r'library-corpus|skill-corpus|tool-corpus|legal-corpus|agent-corpus|'
                          r'documentation|docs)/[A-Za-z0-9_.-]+)')
        missing = []
        for k, script in self.steps:
            if k in self.mod.ALWAYS or not script.endswith(".sh"):
                continue
            text = (SEED / script).read_text(encoding="utf-8", errors="replace")
            for ref in sorted(set(tops.findall(text))):
                probe = ref if "." in ref.rsplit("/", 1)[-1] else ref + "/"
                covered = any(self.mod._under(probe, p) or self.mod._under(probe + "x", p)
                              or p.startswith(probe) for p in self.mod.step_inputs(k, script))
                if not covered:
                    missing.append(f"{k} names {ref} but READS omits it")
        self.assertEqual(missing, [])

    def _run_select(self, lines, *args):
        steps_file = self.tmp / "steps"
        steps_file.write_text("".join(l + "\n" for l in lines), encoding="utf-8")
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf), contextlib.redirect_stderr(io.StringIO()):
            rc = self.mod.cmd_select(str(steps_file), *args)
        return rc, steps_file.read_text(encoding="utf-8").splitlines(), buf.getvalue()

    def test_select_reads_a_steps_file_as_run_sh_writes_it(self):
        root = self.mod.ROOT.as_posix()
        lines = [f"bash {root}/tests/test-brief.sh", f"bash {root}/tests/test-resume-hook.sh",
                 f"python3 {root}/tools/prose-lint.py --file {root}/README.md"]
        rc, kept, out = self._run_select(lines, None, False, "1/2")
        rc2, kept2, _ = self._run_select(lines, None, False, "2/2")
        self.assertEqual((rc, rc2), (0, 0))
        self.assertEqual(sorted(kept + kept2), sorted(lines), "two shards must be the whole")
        self.assertIn("PARTIAL GATE", out)

    def test_select_refuses_a_line_that_names_no_gate(self):
        rc, _, _ = self._run_select(["echo hello"], None, False, "1/2")
        self.assertEqual(rc, 1)

    def test_select_refuses_a_malformed_shard(self):
        for bad in ("0/3", "4/3", "x", "1/0", "2"):
            with self.subTest(shard=bad):
                rc, _, _ = self._run_select(["bash %s/tests/test-brief.sh" % self.mod.ROOT.as_posix()],
                                            None, False, bad)
                self.assertEqual(rc, 2)


class RunShPartialFlagTests(unittest.TestCase):
    """The flags on the real runner, on the paths that stop before any step runs."""

    def _dry(self, *args):
        import subprocess
        return subprocess.run(["bash", str(SEED / "tests" / "run.sh"), *args],
                              capture_output=True, text=True, timeout=300)

    def test_an_unknown_flag_is_a_usage_error_not_a_full_run(self):
        r = self._dry("--bogus")
        self.assertEqual(r.returncode, 2, r.stderr)
        self.assertIn("usage:", r.stderr)

    def test_a_bad_shard_fails_before_any_step_runs(self):
        r = self._dry("--shard", "9/3")
        self.assertEqual(r.returncode, 2, r.stdout + r.stderr)
        self.assertNotIn("gate steps", r.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=1)
