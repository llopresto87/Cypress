"""X510 / X989. Real CLI, two consumers, six GREENs and one integrated behavior."""
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest

CYCLE = Path(__file__).resolve().parents[1] / "tools/cycle.py"
api = runpy.run_path(str(CYCLE))
Gate = "python3 -IB -m unittest discover -s . -p test_retry.py"


def increment(n, slugs, path, phase="GREEN", dep="none"):
    refs = ", ".join("SPEC-0001/" + s for s in slugs)
    return f"""
### Increment {n} — {phase} {slugs[0]}
- Spec contracts: {refs}
- Files touched: `{path}`
- Tests to write (RED): {"test_retry" if phase == "RED" else "none"}
- Design: routine — keep the default local
- Rollback path: revert
- Effort: low
- Phase: {phase}
- Depends on: {dep}
"""


class Integrity(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.top = Path(tmp.name).resolve()
        self.graph = self.top / "docs/graph"
        self.plan = self.graph / "plans/grill.md"
        self.plan.parent.mkdir(parents=True)
        self.log = self.plan.with_name("spawns.jsonl")
        self.git("init", "--template=", "-q")
        self.base = "## 0. Metadata\n- Design readiness: from 1\n## 9. Implementation Plan\n"
        self.spec = self.graph / "specs/SPEC-0001-test.md"
        self.spec.parent.mkdir()
        slugs = self.slugs = ["RETRY", "ADAPTER", "COUNT", "DELAY", "RESET", "REPORT"]
        self.spec.write_text("---\nstatus: active\n---\n## 0. Metadata\n- **Trust path:** no\n"
                             "- **Sign-offs:** product [x] · architect [x] · tester [x]\n"
                             "## 4. Functional contracts\n" +
                             "".join(f"### Contract: {slug}\n- **Then:** honor zero\n" for slug in slugs))
        self.base += increment(1, ["RETRY"], "test_retry.py", "RED")
        for i, slug in enumerate(slugs, 2):
            self.base += increment(i, (["RETRY"] if i == 3 else []) + [slug], f"mod{i}.py",
                                   dep="increment 1" if i <= 3 else "none")
            (self.top / f"mod{i}.py").write_text("value = 5\n")
        self.plan.write_text(self.base)
        self.test = self.top / "test_retry.py"
        self.test.write_text("import unittest, mod2\nclass T(unittest.TestCase):\n"
                             "    def test_zero(self): self.assertEqual(mod2.value, 0)\n")
        self.git("add", ".")
        self.git("commit", "-qm", "open")
        self.finish = ["complete-spec", "SPEC-0001", "--gate", Gate]

    def git(self, *args):
        return subprocess.check_output(["git", "-c", "user.name=Fixture", "-c",
                                        "user.email=fixture@example.invalid", *args],
                                       cwd=self.top, text=True).strip()

    def cli(self, *args, rc=0):
        proc = subprocess.run([sys.executable, "-IB", CYCLE, *args, "--unit", "u", "--plan", self.plan],
                              cwd=self.top, capture_output=True, text=True)
        self.assertEqual(rc, proc.returncode, (args, proc.stderr, proc.stdout))
        return proc.stdout + proc.stderr

    def cycle(self):
        return api["Cycle"](self.plan, "u")

    def start(self):
        self.cli("start-spec", "SPEC-0001", "--approval", "owner-1", "--gate", Gate)
        self.cli("record-red", "1", "--file", "test_retry.py", "--test", "test_zero")

    def accept(self, n, suffix="", root="."):
        rev = self.git("-C", root, "rev-parse", "HEAD")
        for role in ("reviewer", "security"):
            ident = f"{role}.{n}{suffix}"
            with self.log.open("a") as out:
                print(json.dumps(dict(role=role, unit="u", review_revision=rev, spawn_id=ident,
                                      review_inputs={n: self.cycle()._review_inputs(n)}, increments=[n])),
                      file=out)
            self.cycle().record_review(n, ident, rev, "accepted", [])

    def land(self, *slugs):
        paths = [f"mod{self.slugs.index(slug) + 2}.py" for slug in slugs]
        for path in paths:
            (self.top / path).write_text("value = 0\n")
        self.git("commit", "-qm", "feat(core): " + ", ".join(slugs) + " — implements SPEC-0001",
                 "--", *paths)

    def test_stale_batch_writer_preserves_the_other_observation(self):
        first, late = self.cycle(), self.cycle()
        first.record_tip([], [["2", "test_bad"]])
        args = ("1", [str(self.test)], ["test_zero"], None, None)
        with self.assertRaisesRegex(api["Refusal"], "retry"):
            late.record_red(*args)
        self.cycle().record_red(*args)
        current = self.cycle()
        self.assertIn(("2", "test_bad"), current.fails)
        self.assertIn("test_retry.py", current.red["1"])
        # A later snapshot update must also see an intervening replacement.
        with self.assertRaisesRegex(api["Refusal"], "retry"):
            first.record_tip([], [])

    def test_approval_cannot_overtake_a_record_or_assignment(self):
        early = self.cycle()
        self.cycle().record_red("1", [str(self.test)], ["test_zero"], None, None)
        with self.assertRaisesRegex(api["Refusal"], "retry"):
            early.start_spec("SPEC-0001", "owner-1", Gate)
        self.assertFalse((early.unit_dir / "spec-scope.json").exists())
        other = api["Cycle"](self.plan, "other")
        self.log.write_text(json.dumps(dict(role="tester", unit="other", spawn_id="t", increments=["1"])))
        with self.assertRaisesRegex(api["Refusal"], "retry"):
            other.start_spec("SPEC-0001", "owner-2", Gate)
        self.assertFalse((other.unit_dir / "spec-scope.json").exists())

    def test_runner_evidence_needs_a_verdict(self):
        for report, ordinary, integrated in [
                ("ok done", "not-demonstrated", None),
                ("Tests: 1 passed, 2 total", "incomplete", None),
                ("Tests  1 passed | 1 skipped (2)", "pass", "incomplete"),
                ("Tests  3 passed (2)", "incomplete", None),
                ("pkg | FAILED (errors=1)\nRan 1 test\nOK", "fail", None),
                ("test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s",
                 "pass", None),
                ("test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.01s\n"
                 "Ran 1 test\nOK", "pass", "incomplete"),
                ("ok 1 - smoke # SKIP", "not-demonstrated", None),
                ("ok\tpkg/helpers\t(cached)", "pass", None),
                ("ok   pkg/util  0.017s [no tests to run]", "no-tests", None),
                ("Ran 1 test", "incomplete", None),
                ("Ran 2 tests\nOK (skipped=2)\nRan 1 test\nOK", "pass", "incomplete"),
                ("testInterruptedSave (T) ... ok\nRan 1 test in 0.001s\nOK", "pass", None),
                ("1 failed, 1 passed in 0.04s\nRan 1 test\nOK", "fail", None),
                ("1 passed, 1 warning in 0.02s", "pass", None),
                ("unit-1 | === 1 failed in 0.02s ===\nRan 1 test\nOK", "fail", None),
                ("Test Suites: 1 failed, 1 passed, 2 total\nTests: 2 passed, 2 total", "fail", None),
                ("Test Files  1 failed | 1 passed (2)\nTests  1 passed (1)", "fail", None),
                ("FAILED t.py::test_zero - AssertionError\nRan 1 test\nOK", "fail", None),
                ("Tests run: 1, Failures: 0, Errors: 0, Skipped: 2", "incomplete", None),
                ("2 tests completed, 1 failed\n1 passed in 0.02s", "fail", None)]:
            with self.subTest(report=report):
                res = dict(rc=0, timed_out=False, summary=report)
                self.assertEqual(ordinary, api["gate_status"](res, False)[0])
                self.assertEqual(integrated or ordinary, api["gate_status"](res, False, integration=True)[0])

    def test_cancelling_the_gate_stops_its_child(self):
        import os
        import signal
        import time

        # A separate process group may outlive the driver without explicit
        # cancellation. A pipe closes once *all* writer processes are gone.
        command = "python3 -IB running.py"
        self.plan.write_text(self.base.replace("- Files touched: `mod2.py`",
                             f"- Files touched: `mod2.py`\n- Gate: `{command}`"))
        (self.top / "running.py").write_text(
            "from pathlib import Path\nimport time\n"
            "with open('active', 'wb') as out:\n"
            "    out.write(b'1')\n    out.flush()\n    time.sleep(8)\n")
        pipe = self.top / "active"
        os.mkfifo(pipe)
        fd = os.open(pipe, os.O_RDONLY | os.O_NONBLOCK)
        self.addCleanup(os.close, fd)
        with subprocess.Popen([sys.executable, "-IB", CYCLE, "gate", "2", "--unit", "u",
                               "--plan", self.plan], cwd=self.top, start_new_session=True,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE) as proc:
            import select
            self.assertTrue(select.select([fd], [], [], 6)[0])
            self.assertEqual(os.read(fd, 1), b"1")
            proc.send_signal(signal.SIGTERM)
            proc.communicate(timeout=4)
            self.assertNotEqual(proc.returncode, 0)
            self.assertTrue(select.select([fd], [], [], 2)[0], "gate child is still running")
            self.assertEqual(os.read(fd, 1), b"")
        self.assertFalse((self.plan.parent / "u/evidence.jsonl").exists())

    def test_only_evidence_can_change_under_approval(self):
        designed = self.spec.read_text().replace("## 4.", "- **Contract form:** kinds\n## 4.")
        reviewed = "- **Check:** review — pending"
        designed = designed.replace("honor zero", "honor zero\n" + reviewed)
        designed = designed.replace(reviewed, "- **Check:** test", 1)
        # A slice can carry its own values table below a contract. Neither
        # table's reviewer nor the preceding contract may settle the other.
        designed += ("#### Declared values, slice B\n| Window | 1 |\n- **Check:** review, pending\n"
                     "### Declared values\n| Retry | 5 |\n- **Check:** run — `echo 'x → y'`\n"
                     "## 10. Tests\nRisk | **Status** | Test | Covers | Origin\n---|---|---|---|---\n"
                     "retry \\| disabled | red | test_retry.py::test_zero | RETRY | bug\n")
        self.spec.write_text(designed)
        self.start()
        self.land(*self.slugs)
        for n in "234567":
            self.accept(n)
        closed = designed.replace("| red |", "| green |").replace("y'`", "y'` → pass")
        for n in "34567":
            closed = closed.replace("review — pending", f"review — confirmed by reviewer spawn reviewer.{n}", 1)
        closed = closed.replace("review, pending", "review, confirmed by reviewer spawn reviewer.2")
        wrong = closed.replace("reviewer.2", "stale.2")
        self.spec.write_text(wrong)
        self.assertIn("no current accepted reviewer stale.2", self.cli(*self.finish, rc=1))
        for changed in [closed.replace("Window | 1", "Window | 2"),
                        closed.replace("review, confirmed by reviewer spawn reviewer.2", "review, pending"),
                        closed.replace("Retry | 5", "Retry | 9"),
                        closed.replace("x → y", "x → z"),
                        closed.replace("test_zero", "test_missing"),
                        closed.replace("→ pass", "→ failed"),
                        closed.replace("→ pass", "→ 1 failed, 2 passed"),
                        closed.replace("→ pass", "→ exit 1"),
                        closed.replace("reviewer.7", "reviewer.7/retry"),
                        closed.replace("confirmed by reviewer spawn reviewer.3", "pending"),
                        closed.replace("| green |", "| green on A, red on B |"),
                        closed.replace("| green |", "| red not dropped: required |"),
                        closed.replace("| green |", "| skipped — offline |"),
                        closed.replace("| green |", "| red |")]:
            self.spec.write_text(changed)
            self.cli(*self.finish, rc=2)
        self.assertFalse((self.plan.parent / "u/gates").exists())
        self.spec.write_text(closed.replace("reviewer.7", "reviewer.3"))
        self.assertIn("REPORT", self.cli(*self.finish, rc=1))
        self.spec.write_text(closed)
        self.assertIn("6 governed", self.cli(*self.finish))

    def test_conflicting_declarations_do_not_authorize_dispatch(self):
        text = self.spec.read_text()
        for changed in [text.replace("product [x]", "not-product [x]"),
                        text.replace("product [x]", "product [ ] · product [x]"),
                        text.replace("product [x]", "~~product [x]~~"),
                        text.replace("## 4.", "## 4. Other obligations\n## 4."),
                        text.replace("honor zero", "honor zero\n- **Check:** run"),
                        text.replace("honor zero", "honor zero\n- **Check:** test\n- **Check:** review — pending")]:
            self.spec.write_text(changed)
            with self.assertRaises(api["Refusal"]):
                self.cycle()._approved_inputs("SPEC-0001", False)


    def test_planned_deletion_is_reviewed_as_deleted(self):
        files = "- Files touched: `mod4.py`"
        both = "- Files touched: `mod4.py`, `dead.py`"
        planned = self.base.replace(files, both + "\n- Files deleted: `dead.py`")
        dead = self.top / "dead.py"
        dead.write_text("x = 1\n")
        self.plan.write_text(planned)
        self.git("add", ".")
        self.git("commit", "-qm", "plan")
        self.start()
        self.assertIsNotNone(self.cycle().review_scope("2"))
        with self.assertRaisesRegex(api["Refusal"], "still present: dead.py"):
            self.cycle().review_scope("4")
        (self.top / "mod4.py").write_text("value = 0\n")
        dead.unlink()
        self.git("add", "-A", "mod4.py", "dead.py")
        self.git("commit", "-qm", "feat(core): COUNT — implements SPEC-0001")
        self.accept("4")
        self.assertEqual([], self.cycle().acceptance_holds())
        # The verdict is bound to the deletion: bringing the file back ends it.
        dead.write_text("x = 1\n")
        self.assertTrue(self.cycle().acceptance_holds())
        self.git("add", "dead.py")
        self.git("commit", "-qm", "restore")
        dead.unlink()
        self.assertTrue(self.cycle().acceptance_holds())
        self.git("commit", "-qam", "delete again")
        self.assertEqual([], self.cycle().acceptance_holds())

    def test_unplanned_missing_file_is_refused(self):
        files = "- Files touched: `mod4.py`"
        for block, why in [
                (files + ", `dead.py`", "missing or linked review file: dead.py"),
                (files + ", `typo.py`\n- Files deleted: `typo.py`", "never tracked: typo.py"),
                (files + "\n- Files deleted: `mod5.py`", "not in Files touched: mod5.py")]:
            with self.subTest(why=why):
                self.plan.write_text(self.base.replace(files, block))
                with self.assertRaisesRegex(api["Refusal"], why):
                    self.cycle().review_scope("4")

    def test_route_and_group_names_can_be_reviewed(self):
        names = ["app/[id]/page.py", "app/(auth)/page.py", "app/$id.py", "(auth)/page.py", "[id]/page.py"]
        files = "- Files touched: `mod4.py`"
        self.plan.write_text(self.base.replace(files, "- Files touched: " + ", ".join(f"`{n}`" for n in names)))
        for name in names:
            (self.top / name).parent.mkdir(parents=True, exist_ok=True)
            (self.top / name).write_text("value = 0\n")
        self.git("add", ".")
        self.git("commit", "-qm", "routes")
        self.assertEqual(sorted(names), sorted(self.cycle().review_scope("4")[1]))
        for bad in ["app/*/page.py", "app/[id]/../$id.py", "app/?id.py", "app\\$id.py"]:
            with self.subTest(bad=bad):
                self.plan.write_text(self.base.replace(files, f"- Files touched: `{bad}`"))
                with self.assertRaises(api["Refusal"]):
                    self.cycle().review_scope("4")
        (self.top / "app/[x]").symlink_to("[id]")
        self.plan.write_text(self.base.replace(files, "- Files touched: `app/[x]/page.py`"))
        with self.assertRaises(api["Refusal"]):
            self.cycle().review_scope("4")

    def verdicts(self, report):
        res = dict(rc=0, timed_out=False, summary=report)
        return api["gate_status"](res, False)[0], api["gate_status"](res, False, integration=True)[0]

    def test_empty_targets_beside_real_tests(self):
        def rust(passed, filtered=0):
            return (f"test result: ok. {passed} passed; 0 failed; 0 ignored; 0 measured; "
                    f"{filtered} filtered out; finished in 0.00s")
        no_files = "?   \texample.com/x/cmd\t[no test files]"
        for report, expected in [
                (rust(3) + "\n" + rust(0), ("pass", "pass")),
                (rust(0) + "\n" + rust(3), ("pass", "pass")),
                (rust(0), ("not-demonstrated", "incomplete")),
                (rust(0) + "\n" + rust(0), ("not-demonstrated", "incomplete")),
                (rust(3) + "\n" + rust(0, 2), ("pass", "incomplete")),
                (no_files + "\nok  \texample.com/x/lib\t0.3s", ("pass", "pass")),
                (no_files, ("not-demonstrated", "incomplete")),
                (" Test Files  1 passed (1)\n      Tests  2 passed | 1 expected fail (3)", ("pass", "pass")),
                ("      Tests  1 expected fail (1)", ("pass", "pass")),
                ("      Tests  2 passed | 1 expected fail (4)", ("incomplete", "incomplete"))]:
            with self.subTest(report=report):
                self.assertEqual(expected, self.verdicts(report))

    def test_log_lines_do_not_veto_a_passing_run(self):
        for line in ["handled: total = 10, 2 errors retried",
                     "Tests verify that 2 errors are raised",
                     "simulated 3 failed logins in 0.5s",
                     "== summary of 2 failed jobs fixture",
                     "x == 2 failed, as the fixture expects",
                     "Tests: the 1 failed upload is retried",
                     "ERROR my_crate::db: connection retried"]:
            with self.subTest(line=line):
                self.assertEqual(("pass", "pass"), self.verdicts(line + "\n=== 4 passed in 1.0s ==="))
        for line in ["unit | === 1 failed, 3 passed in 0.02s ===", "== 2 errors in 1.00s ==",
                     "== 1 failed ==", "api: == 1 failed, 1 passed, 1 snapshot failed in 61.00s (0:01:01) ==",
                     "1 failed in 0.02s", "[api] 1 passed, 2 errors in 0.5s",
                     "web | Tests:       1 failed, 1 passed, 2 total", "Test Suites: 1 failed, 1 of 3 total",
                     "Test Suites: 2 skipped, 1 failed, 3 total",
                     "ui  Test Files  1 failed | 1 passed (2)", "ui | Tests  1 failed (1)",
                     "ci | FAILED tests/t.py::test_zero - AssertionError", "ERROR tests/t.py::test_zero"]:
            with self.subTest(line=line):
                self.assertEqual(("fail", "fail"), self.verdicts(line + "\nRan 1 test\nOK"))

    def test_recording_a_result_keeps_the_design(self):
        gl = self.cycle().gl

        def norm(value):
            return api["_without_results"](gl, "- **Check:** " + value)

        for planned, recorded in [
                ("run `make a` on linux", "run `make a` on linux → pass (2026-12-28)"),
                ("run `make a` and `make b`", "run `make a` and `make b` → pass"),
                ("run `pytest a`", "run `pytest a` (2026-12-01) → 3 passed"),
                ("run `pytest a`", "run `pytest a`->pass `3 passed`"),
                ("run — `make a`", "run — `make a` → pass (2026-12-28)"),
                ("Run: `make a` there", "Run: `make a` there -> pass"),
                ("review pending", "review confirmed by reviewer spawn r.1"),
                ("review — pending", "review — confirmed by reviewer spawn r.1"),
                ("Review, pending", "Review, confirmed by reviewer spawn r.1")]:
            with self.subTest(recorded=recorded):
                self.assertEqual(norm(planned), norm(recorded))
        for before, after in [("run `echo 'x → y'`", "run `echo 'x → z'`"),
                              ("run `make a` and `echo 'x -> y'`", "run `make a` and `echo 'x -> z'`"),
                              ("run `make a` on linux → pass", "run `make a` on macos → pass"),
                              ("run `make a` and `make b`", "run `make a` and `make c`")]:
            with self.subTest(after=after):
                self.assertNotEqual(norm(before), norm(after))

    def test_quick_gate_follows_these_tests(self):
        gate = runpy.run_path(str(CYCLE.with_name("gate-registry.py")))
        for name in ("tests/cycle-integrity.py", "tests/owner-scope.py"):
            self.assertTrue(gate["affected"]("test-cycle.sh", "tests/test-cycle.sh", [name]), name)

    def test_changed_red_says_what_to_do(self):
        self.cli("record-red", "1", "--file", "test_retry.py", "--test", "test_zero")
        self.test.write_text(self.test.read_text() + "# a later planned case\n")
        with self.assertRaisesRegex(api["Refusal"], "RED 1 changed: test_retry.py.*record-red 1 .*--ruling"):
            self.cycle().check_red_inputs("2")

    def test_a_repeated_legacy_review_row_is_one_dispatch(self):
        self.start()
        self.land(*self.slugs)
        for n in "234567":
            self.accept(n)
        original = self.log.read_text()
        first = json.loads(original.splitlines()[0])  # reviewer.2

        def repeat(**changed):
            self.log.write_text(original + json.dumps(dict(first, **changed)) + "\n")

        # An older brief.py logged one dispatch twice. brief.py counts it once.
        repeat(at="later", base_dirty=["x"], notice="again")
        self.assertEqual([], self.cycle().acceptance_holds())
        self.assertIn("6 governed", self.cli(*self.finish))
        for changed in (dict(task="another"), dict(composition_sha256="0" * 64)):
            with self.subTest(changed=changed):
                repeat(**changed)
                if "composition_sha256" in changed:
                    self.log.write_text(self.log.read_text() + json.dumps(dict(first, **changed)) + "\n")
                self.assertIn("ambiguous reviewer assignment", " ".join(self.cycle().acceptance_holds()))
        # A pending request repeated the same way still takes its verdict.
        rev = self.git("rev-parse", "HEAD")
        row = dict(role="reviewer", unit="u", review_revision=rev, spawn_id="again", increments=["2"],
                   review_inputs={"2": self.cycle()._review_inputs("2")})
        self.log.write_text(original + json.dumps(row) + "\n" + json.dumps(dict(row, at="later")) + "\n")
        self.cycle().record_review("2", "again", rev, "accepted", [])

    def test_partial_and_changed_scope(self):
        self.assertIn("0 landed", self.cli("--accepted"))
        self.cli(*self.finish, rc=2)
        self.start()
        self.cli("start-spec", "SPEC-0001", "--approval", "owner-1", "--gate", Gate, rc=2)
        self.assertIn("not landed", self.cli(*self.finish, rc=1))
        self.land("RETRY", "ADAPTER", "COUNT", "DELAY", "RESET")
        for n in "23456":
            self.accept(n)
        self.assertIn("5 landed", self.cli("--accepted"))
        self.assertIn("increment 7", self.cli(*self.finish, rc=1))
        self.assertFalse((self.plan.parent / "u/gates").exists())
        self.plan.write_text(self.base.split("### Increment 7")[0])
        self.cli(*self.finish, rc=2)
        self.plan.write_text(self.base)
        self.land("REPORT")
        self.assertIn("no recorded reviewer", self.cli(*self.finish, rc=1))
        self.accept("7")
        self.cli(*self.finish[:-1], "touch unexpected", rc=2)
        self.assertFalse((self.top / "unexpected").exists())
        self.assertIn("6 governed", self.cli(*self.finish))
        self.spec.write_text(self.spec.read_text().replace("honor zero", "ignore zero"))
        self.cli(*self.finish, rc=2)

    def test_shared_red_and_review_after_release(self):
        self.start()
        self.land("RETRY")
        self.assertTrue(self.cycle().lane_live("1"))
        self.assertEqual([], self.cycle().state()[6])
        self.accept("2")
        with self.log.open("a") as out:
            print(json.dumps(dict(role="reviewer", unit="u", review_revision=self.git("rev-parse", "HEAD"),
                                  spawn_id="delayed", increments=["2"],
                                  review_inputs={"2": self.cycle()._review_inputs("2")})), file=out)
        original = self.test.read_text()
        self.test.unlink()
        with self.assertRaisesRegex(api["Refusal"], "RED 1 changed"):
            self.cycle().check_red_inputs("3")
        self.test.write_text(original)
        self.land("RETRY", "ADAPTER", "COUNT", "DELAY", "RESET", "REPORT")
        self.assertFalse(self.cycle().lane_live("1"))
        for n in "34567":
            self.accept(n)
        self.assertIn("awaiting reviewer outcome for delayed", self.cli("--accepted", rc=1))
        self.accept("2", ".renewed")
        self.cli("--accepted")
        self.test.write_text(original + "# new test basis\n")
        self.assertIn("RED 1 changed", self.cli("--accepted", rc=1))
        self.cli("record-red", "1", "--wrong", "lost", rc=2)
        self.cli("record-red", "1", "--file", "test_retry.py", "--test", "test_zero", "--ruling", "R2")
        with self.assertRaisesRegex(api["Refusal"], "unbound since dispatch"):
            self.cycle().record_review("2", "delayed", self.git("rev-parse", "HEAD^"), "accepted", [])
        self.git("commit", "-qam", "test: replacement")
        stale = self.cycle().acceptance_holds()
        self.assertEqual({"2", "3"}, {x.split(":")[0].split()[1] for x in stale})
        for n in "23":
            self.accept(n, ".again")
        self.cli(*self.finish)
        good = self.test.read_text()
        self.test.write_text("raise Exception()\n")
        self.git("commit", "-qam", "test: broken in HEAD")
        self.test.write_text(good)
        self.assertIn("committed or staged", self.cli(*self.finish, rc=1))
        self.git("commit", "-qam", "test: restore")
        (self.top / "mod2.py").write_text("value = 5\n")
        self.cli(*self.finish, rc=1)
        self.git("commit", "-qam", "regression")
        self.accept("2", ".bad")
        self.assertIn("integration fail", self.cli(*self.finish, rc=1))

    def test_closed_assignment_is_occurrence_specific(self):
        row = json.dumps(dict(role="implementer", spawn_id="old", task="increment 2")) + "\n"
        self.log.write_text(row * 2)
        keys = [x.split("assignment ")[1].split()[0] for x in self.cli("lanes").splitlines()]
        self.assertEqual(2, len(set(keys)))
        for key in keys:
            cmd = ["close-lane", "2", "--assignment", key, "--outcome", "returned", "--evidence"]
            self.cli(*cmd, "pending", rc=2)
            self.cli(*cmd, "handback-2")
            self.cli(*cmd, "handback-2", rc=2)
            self.assertEqual("2" in self.cycle().state()[3], key == keys[0])
        self.assertEqual([], api["Cycle"](self.plan, "new").lanes())
        self.log.write_text(row * 3)
        self.assertEqual(1, len(self.cycle().lanes()))

    def test_signed_draft_can_start_but_cannot_claim_completion(self):
        draft = self.spec.read_text().replace("status: active", "status: draft")
        self.spec.write_text(draft.replace("tester [x]", "tester [ ]"))
        self.assertIn("tester", self.cli("start-spec", "SPEC-0001", "--approval", "R1",
                                         "--gate", Gate, rc=2))
        self.spec.write_text(draft)
        self.start()
        self.assertIn("still draft", self.cli(*self.finish, rc=2))
        self.spec.write_text(draft.replace("status: draft", "status: active"))
        self.assertIn("not landed", self.cli(*self.finish, rc=1))

    def test_scope_and_execution_are_not_retroactive(self):
        self.spec.write_text(self.spec.read_text() + "\n## 10. Tests\n| retry | test_retry.py | RETRY | bug | red |\n")
        original = self.spec.read_text()
        self.test.write_text(self.test.read_text().replace("    def test_zero", "    @unittest.skip('off')\n    def test_zero")
                             + "    def test_smoke(self): pass\n")
        self.git("commit", "-qam", "skipped")
        self.start()
        self.land("RETRY", "ADAPTER", "COUNT", "DELAY", "RESET", "REPORT")
        for n in "234567":
            self.accept(n)
        self.spec.write_text(original.split("## 10")[0])
        self.assertIn("scope", self.cli(*self.finish, rc=2))
        self.spec.write_text(original.replace("| red |", "| green |"))
        self.assertIn("incomplete", self.cli(*self.finish, rc=1))
        (self.plan.parent / "u/spec-scope.json").unlink()
        self.assertIn("fresh unit", self.cli("start-spec", "SPEC-0001", "--approval", "R2",
                                              "--gate", Gate, rc=2))

    def test_scope_and_live_eligibility_at_issue(self):
        self.cli("start-spec", "SPEC-0001", "--approval", "owner-1", "--gate", Gate)
        brief = runpy.run_path(str(CYCLE.with_name("brief.py")))["governed_dispatch"]

        # Seed fixtures have no installed nodes directory. The plant test covers real trust routing.
        brief.__globals__["trust_reasons"] = lambda paths, **kwargs: []

        def authorize():
            return brief(self.plan, "u", "2", "implementer", "increment", "", False)

        with self.assertRaisesRegex(SystemExit, "ready"):
            authorize()  # RED is still owed
        self.cli("record-red", "1", "--file", "test_retry.py", "--test", "test_zero")
        *_, decision = authorize()
        original = self.spec.read_text()
        # The file changed after the readiness read, while composing a brief.
        self.spec.write_text(original.replace("honor zero", "ignore zero"))
        place = brief.__globals__["record_spawn"]
        with self.assertRaisesRegex(brief.__globals__["LogError"], "during composition"):
            place(self.plan, {"spawn_id": "obsolete"}, expected_rows=0, decision=decision)
        self.assertFalse(self.log.read_text().strip())
        for old, new in (("product [x]", "product [ ]"), ("honor zero", "ignore zero")):
            self.spec.write_text(original.replace(old, new))
            self.cli("--next", rc=2)
            with self.assertRaises(SystemExit):
                authorize()
        self.spec.write_text(original)
        self.assertTrue(authorize()[0])

    def test_repair_respects_other_writers(self):
        self.plan.write_text(self.base.replace("`mod5.py`", "`mod4.py`"))
        self.start()
        self.log.write_text(json.dumps(dict(role="implementer", kind="increment", unit="u",
                                           spawn_id="live", increments=["4"])))
        brief = runpy.run_path(str(CYCLE.with_name("brief.py")))["governed_dispatch"]
        with self.assertRaisesRegex(SystemExit, "live writers"):
            brief(self.plan, "u", "5", "implementer", "fix", "", False)

    def test_precheck_needs_a_current_assignment_before_running(self):
        self.plan.write_text(self.base.replace("- Files touched: `mod4.py`",
                             "- Files touched: `mod4.py`\n- Gate: `touch .git/ran && echo '1 passed in 0.1s'`"))
        row = dict(role="implementer", kind="increment", unit="u", spawn_id="author", increments=["4"],
                   base_head=self.git("rev-parse", "HEAD"), base_dirty=[])
        ran = self.top / ".git/ran"
        for label, rows in (("missing", []), ("wrong role", [dict(row, role="reviewer")]),
                            ("duplicate", [row, row]), ("incomplete", [dict(row, base_head="")]),
                            ("replaced", [row, dict(row, spawn_id="later")])):
            with self.subTest(label):
                self.log.write_text("".join(json.dumps(r) + "\n" for r in rows))
                text = self.cli("precheck", "4", "--spawn", "author", rc=1)
                self.assertIn("scope: NOT ESTABLISHED", text)
                self.assertFalse(ran.exists())
        self.log.write_text(json.dumps(row) + "\n")
        for i in range(10):
            (self.top / f"stray-{i}").touch()
        out = self.cli("precheck", "4", "--spawn", "author")
        self.assertTrue(ran.is_file())
        for i in range(10):
            self.assertIn(f"stray-{i}", out)
        ran.unlink()
        key = self.cli("lanes").split("assignment ")[1].split()[0]
        self.cli("close-lane", "4", "--assignment", key, "--outcome", "cancelled", "--evidence", "stopped")
        self.assertIn("scope: NOT ESTABLISHED", self.cli("precheck", "4", "--rerun", rc=1))
        self.assertFalse(ran.exists())

    def test_closed_during_precheck_stops_before_second_command(self):
        first = "mv .git/closure docs/graph/plans/lane-closures && echo '1 passed in 0.1s'"
        self.plan.write_text(self.base.replace("- Files touched: `mod4.py`",
            f"- Files touched: `mod4.py`\n- Gate: `{first}` and `touch .git/late && echo '1 passed in 0.1s'`"))
        row = dict(role="implementer", kind="increment", unit="u", spawn_id="author", increments=["4"],
                   base_head=self.git("rev-parse", "HEAD"), base_dirty=[])
        self.log.write_text(json.dumps(row) + "\n")
        key = self.cli("lanes").split("assignment ")[1].split()[0]
        self.cli("close-lane", "4", "--assignment", key, "--outcome", "returned", "--evidence", "stopped")
        closure = self.plan.parent / "lane-closures"
        closure.rename(self.top / ".git/closure")
        out = self.cli("precheck", "4", "--spawn", "author", rc=1)
        self.assertTrue(closure.exists())
        self.assertIn("scope: NOT ESTABLISHED", out)
        self.assertFalse((self.top / ".git/late").exists())
        self.assertFalse((self.plan.parent / "u/evidence.jsonl").exists())

    def test_failed_integration_vetoes_matching_passes(self):
        cmd = "test ! -f .git/STOP && " + Gate
        plan = self.base
        for n in "23":
            files = f"- Files touched: `mod{n}.py`"
            plan = plan.replace(files, f"{files}\n- Gate: `{cmd}`")
        self.plan.write_text(plan)
        self.cli("start-spec", "SPEC-0001", "--approval", "owner-1", "--gate", cmd)
        self.cli("record-red", "1", "--file", "test_retry.py", "--test", "test_zero")
        self.land(*self.slugs)
        for n in "234567":
            self.accept(n)
        for n in "23":
            self.cli("gate", n)
        (self.top / ".git/STOP").touch()
        self.assertIn("integration fail", self.cli(*self.finish[:-1], cmd, rc=1))
        (self.top / ".git/STOP").unlink()
        for n in "23":
            self.assertIn("pass:", self.cli("gate", n))

    def test_integration_cannot_discharge_a_different_gate(self):
        cmd = "test ! -f .git/STOP && " + Gate
        self.plan.write_text(self.base.replace("- Files touched: `mod2.py`",
                             f"- Files touched: `mod2.py`\n- Gate: `{cmd}`"))
        self.start()
        self.land("RETRY", "ADAPTER", "COUNT", "DELAY", "RESET", "REPORT")
        for n in "234567":
            self.accept(n)
        self.assertIn("--row-gate", self.cli(*self.finish, rc=1))
        self.cli(*self.finish, "--row-gate", "touch surprise", rc=2)
        self.assertFalse((self.top / "surprise").exists())
        self.assertIn("verified", self.cli(*self.finish, "--row-gate", cmd))
        self.cli("gate", "2")
        self.assertIn("reused", self.cli(*self.finish))
        (self.top / ".git/STOP").touch()
        self.assertIn("row-gate-1 fail", self.cli(*self.finish, "--row-gate", cmd, rc=1))
        self.assertIn("recorded failure", self.cli(*self.finish, rc=1))

    def test_other_inputs_must_match_the_tested_tip(self):
        dep = self.top / "other.py"
        dep.write_text("value = 0\n")
        self.git("add", "other.py")
        self.git("commit", "-qm", "imported default")
        cmd = Gate + " && echo changed >> other.py"
        self.cli("start-spec", "SPEC-0001", "--approval", "owner-1", "--gate", cmd)
        self.cli("record-red", "1", "--file", "test_retry.py", "--test", "test_zero")
        self.land("RETRY", "ADAPTER", "COUNT", "DELAY", "RESET", "REPORT")
        for n in "234567":
            self.accept(n)
        dep.write_text("value = 1\n")
        self.assertIn("other.py", self.cli(*self.finish[:-1], cmd, rc=1))
        self.assertEqual(dep.read_text(), "value = 1\n")
        dep.write_text("value = 0\n")
        self.assertIn("changed during", self.cli(*self.finish[:-1], cmd, rc=1))
        self.assertIn("changed", dep.read_text())

    def test_long_integration_keeps_earlier_results(self):
        # A wrapper exits like the last component. Its first report has
        # already left the bounded display when the last test passes.
        cmd = "python3 -IB components.py"
        (self.top / "components.py").write_text(
            "from pathlib import Path\n"
            "print(Path('first').read_text())\n"
            "print('Ran 1 test\\nOK\\n' * 31)\n")
        first = self.top / "first"
        first.write_text("Ran 1 test\nOK")
        self.git("add", "components.py", "first")
        self.git("commit", "-qm", "multiple suites")
        self.cli("start-spec", "SPEC-0001", "--approval", "R1", "--gate", cmd)
        self.cli("record-red", "1", "--file", "test_retry.py", "--test", "test_zero")
        self.land("RETRY", "ADAPTER", "COUNT", "DELAY", "RESET", "REPORT")
        for n in "234567":
            self.accept(n)
        for report, reason in [
                ("Ran 1 test\nOK (skipped=1)", "incomplete"),
                ("Ran 1 test\nFAILED (failures=1)", "fail"),
                ("== 1 failed ==", "fail"),
                ("1 failed in 0.02s", "fail"),
                ("Ran 1 test", "incomplete"),
                ("Ran 0 tests\nOK", "incomplete"),
                ("KeyboardInterrupt", "interrupted"),
                ("Ran 1 test\nOK", "pass")]:
            with self.subTest(report=report):
                first.write_text(report)
                self.git("commit", "-qam", "runner report")
                out = self.cli(*self.finish[:-1], cmd, rc=0 if reason == "pass" else 1)
                self.assertIn("integration " + reason, out)

    def test_other_spec_and_cross_unit_writer(self):
        self.spec.with_name("SPEC-0002-other.md").write_text(self.spec.read_text().replace("product [x]", "product [ ]"))
        self.plan.write_text(self.base.replace("SPEC-0001/REPORT", "SPEC-0001/REPORT, SPEC-0002/REPORT"))
        self.assertIn("product", self.cli("start-spec", "SPEC-0001", "--approval", "R1",
                                          "--gate", Gate, rc=2))
        self.log.write_text(json.dumps(dict(role="implementer", spawn_id="active",
                                             kind="increment", unit="another", increments=[7])) + "\n")
        self.assertIn("7", self.cycle().state()[3])
        self.assertNotIn("7", self.cycle().state()[5]["GREEN"])

    def test_active_phase(self):
        for phase in ("RED, then GREEN", "GREEN,", "build", ""):
            self.plan.write_text(self.base.replace("Phase: GREEN", "Phase: " + phase, 1))
            self.assertIn("increment 2", self.cli(rc=2))
        self.plan.write_text(self.base.replace("from 1", "from 3").replace("Phase: GREEN", "Phase: build", 1))
        self.cli()
        self.cli("start-spec", "SPEC-0001", "--approval", "owner-1", "--gate", Gate, rc=2)

    def test_reopened_contract_needs_new_work_in_its_own_file(self):
        self.land("RETRY")
        self.assertEqual({"1", "2"}, self.cycle().committed)  # historical report
        self.cli("start-spec", "SPEC-0001", "--approval", "owner-1", "--gate", Gate)
        self.assertEqual(set(), self.cycle().committed)
        self.assertIn("1", self.cycle().state()[5]["RED"])
        self.assertIn("after approval", self.cli("--next"))
        self.git("checkout", "-qb", "another")
        (self.top / "other").mkdir()
        (self.top / "other/mod2.py").write_text("unrelated = True\n")
        self.git("add", "other")
        self.git("commit", "-qm", "feat(core): RETRY — implements SPEC-0001")
        self.assertNotIn("2", self.cycle().committed)
        (self.top / "mod2.py").write_text("value = int('0')\n")
        self.git("commit", "-qam", "fix(core): RETRY — fixes SPEC-0001")
        self.assertEqual({"1", "2"}, self.cycle().committed)
        self.assertEqual({"1", "2"}, api["Cycle"](self.plan, "history").committed)

    def test_approval_excludes_an_older_side_branch_even_after_merge(self):
        self.git("branch", "side")
        self.land("COUNT")
        self.start()
        self.git("checkout", "-q", "side")
        self.land("DELAY")
        self.assertIn("return to the approved history", self.cli("--next", rc=2))
        self.git("checkout", "-q", "-")
        self.git("merge", "-q", "--no-edit", "side")
        self.assertEqual(set(), self.cycle().committed)
        self.assertEqual({"4", "5"}, api["Cycle"](self.plan, "history").committed)

    def test_shared_subject_needs_each_siblings_change(self):
        self.plan.write_text(self.base + increment(8, ["COUNT"], "api/render.py", dep="increment 4")
                             + increment(9, ["COUNT"], "api/other.py"))
        self.start()
        self.land("COUNT", "DELAY")
        self.assertEqual({"4", "5"}, self.cycle().committed)
        self.accept("4")
        self.assertIn("8", self.cycle().state()[5]["GREEN"])
        self.assertIn("increment 8: GREEN has not landed", self.cli(*self.finish, rc=1))
        (self.top / "api").mkdir()
        for path in ("render.py", "other.py"):
            (self.top / "api" / path).write_text("value = 0\n")
        self.git("add", "api")
        self.git("commit", "-qm", "feat(api): COUNT — implements SPEC-0001")
        self.assertEqual({"4", "5", "8", "9"}, self.cycle().committed)

    def test_approval_follows_the_child_checkout(self):
        self.plan.write_text(self.base.replace("mod4.py", "app/mod4.py"))
        app = self.top / "app"
        app.mkdir()
        self.git("-C", "app", "init", "--template=", "-q")
        (app / "mod4.py").write_text("value = 3\n")
        self.git("-C", "app", "add", "mod4.py")
        subject = "feat(api): COUNT — implements SPEC-0001"
        self.git("-C", "app", "commit", "-qm", subject)
        self.start()
        self.land("COUNT")  # same suffix, wrong owner
        self.assertNotIn("4", self.cycle().committed)
        (app / "mod4.py").write_text("value = 0\n")
        self.git("-C", "app", "commit", "-qam", subject)
        self.assertIn("4", self.cycle().committed)
        self.accept("4", root="app")
        self.assertEqual([], self.cycle().acceptance_holds())

    def test_dependency_without_a_red_writer(self):
        self.plan.write_text(self.base.replace("(RED): test_retry", "(RED): none")
                             + increment(8, ["COUNT"], "api/consumer.py", dep="increment 1"))
        self.land("RETRY")
        cycle = self.cycle()
        self.assertEqual("none", cycle.test_owner("1"))
        self.assertTrue(cycle.satisfied("1", "3"))  # own GREEN owes no observation
        self.assertFalse(cycle.satisfied("1", "8"))
        self.plan.write_text(self.plan.read_text().replace("- Design readiness: from 1", ""))
        self.assertTrue(self.cycle().satisfied("1", "8"))  # legacy dependency

    def test_a_landing_does_not_cut_the_prerequisite_chain(self):
        # 2 → 4 → 5. Increment 6 is independent. A report can share
        # one observation, but the next report must see the revision change.
        self.plan.write_text(self.base
                             .replace(increment(4, ["COUNT"], "mod4.py"),
                                      increment(4, ["COUNT"], "mod4.py", dep="increment 2"))
                             .replace(increment(5, ["DELAY"], "mod5.py"),
                                      increment(5, ["DELAY"], "mod5.py", dep="increment 4")))
        self.start()
        self.land("RETRY", "COUNT")
        self.accept("2")
        self.accept("4")
        self.cli("record-tip", "--fail", "2", "test_zero")
        held, _, _, _, _, ready, *_ = self.cycle().state()
        self.assertIn("with increment 2", held["4"])
        self.assertIn("with increment 4", held["5"])
        self.assertNotIn("5", ready["GREEN"])
        self.assertIn("6", ready["GREEN"])
        self.cli("record-tip")
        cycle = self.cycle()
        self.assertIn("5", cycle.state()[5]["GREEN"])
        (self.top / "mod2.py").write_text("value = 5\n")
        self.assertNotIn("5", cycle.state()[5]["GREEN"])
        self.assertIn("6", cycle.state()[5]["GREEN"])

    def test_dependency_needs_current_required_verdicts(self):
        self.plan.write_text(self.base + increment(8, ["COUNT"], "api/direct.py", dep="increment 2")
                             + increment(9, ["REPORT"], "api/via_red.py", dep="increment 1"))
        self.start()
        self.land("RETRY")

        def ready(released):
            cycle = self.cycle()
            self.assertEqual(released, cycle.satisfied("2", "8"))
            self.assertEqual(released, cycle.satisfied("1", "9"))
            self.assertEqual(list("3456789" if released else "34567"), cycle.state()[5]["GREEN"])
            self.assertEqual(0 if released else 1, cycle.report(accepted_only=True, show_next=True)[1])

        ready(False)
        self.accept("2")
        ready(True)
        self.cli("record-tip", "--fail", "2", "test_zero")
        blocked = self.cycle().state()[5]["GREEN"]
        self.assertNotIn("8", blocked)
        self.assertNotIn("9", blocked)
        self.cli("record-tip")
        ready(True)
        rev = self.git("rev-parse", "HEAD")
        for role in ("reviewer", "security"):
            with self.log.open("a") as out:
                print(json.dumps(dict(role=role, unit="u", review_revision=rev, spawn_id=role,
                                      increments=["2"])), file=out)
            self.cycle().record_review("2", role, rev, "blocked", ["implementation:wrong"])
            ready(False)
            self.accept("2", "." + role)
            ready(True)
        (self.top / "mod2.py").write_text("value = 5\n")
        ready(False)


if __name__ == "__main__":
    unittest.main()
