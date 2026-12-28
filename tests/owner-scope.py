#!/usr/bin/env python3
"""X989 — review the exact files in their own checkout. Run with python3 -IB tests/owner-scope.py."""

import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


SEED = Path(__file__).resolve().parents[1]
GREEN = "feat(core): ALPHA — implements SPEC-0001"
PLAN = """## 0. Metadata
- Design readiness: from 1
## 9. Implementation Plan
### Increment 1a — GREEN alpha
- Spec contracts: SPEC-0001/ALPHA
- Files touched: {files}
- Tests to write (RED): none
- Design: routine — preserve the output
- Rollback path: revert
- Effort: low
- Phase: GREEN
- Depends on: none
"""


def git(root, *args):
    return subprocess.run(["git", "-C", root, *args], check=True, capture_output=True, text=True).stdout.strip()


def snapshot(root, *paths, subject=None):
    """Build fixture history. Only the initial tree carries the GREEN subject."""
    git(root, "add", "--", *paths)
    parents = ["-p", "HEAD"] if subject else []
    rev = git(root, "commit-tree", git(root, "write-tree"), *parents, "-m", subject or GREEN)
    git(root, "update-ref", "HEAD", rev)
    return rev


def checkout(root):
    root.mkdir()
    git(root, "init", "-q", "--template=", "-b", "main")
    (root / "src").mkdir()
    (root / "src/a.py").write_text("original\n")
    (root / "single.txt").write_text(root.name)
    return snapshot(root, "src", "single.txt")


class OwnerScope(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        scratch = tempfile.TemporaryDirectory(prefix="owner-scope-")
        cls.addClassCleanup(scratch.cleanup)
        cls.base = Path(scratch.name).resolve()
        for key in list(os.environ):
            if key.startswith("GIT_"):
                del os.environ[key]
        os.environ.update(GIT_OPTIONAL_LOCKS="0", GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull,
                          GIT_CEILING_DIRECTORIES=str(cls.base), GIT_AUTHOR_NAME="Fixture",
                          GIT_AUTHOR_EMAIL="fixture@example.invalid", GIT_COMMITTER_NAME="Fixture",
                          GIT_COMMITTER_EMAIL="fixture@example.invalid")
        # A copy without a host projection. No seed or project checkout is a test target.
        tools = cls.base / "tools"
        tools.mkdir()
        for name in ("cycle.py", "cycle-export.py"):
            shutil.copyfile(SEED / "tools" / name, tools / name)
        templates = cls.base / "templates/knowledge-graph"
        templates.mkdir(parents=True)
        shutil.copyfile(SEED / "templates/knowledge-graph/grill-lint.py", templates / "grill-lint.py")
        spec = importlib.util.spec_from_file_location("cycle", tools / "cycle.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        cls.cycle = module
        cls.parent = checkout(cls.base / "plant")
        cls.child = checkout(cls.base / "plant/app")

    def setUp(self):
        self.top = self.base / self._testMethodName
        shutil.copytree(self.base / "plant", self.top)
        self.app = self.top / "app"
        self.file = self.app / "src/a.py"
        self.plan = self.top / "docs/graph/plans/grill.md"
        (self.plan.parent / "u").mkdir(parents=True)

    def row(self, files, rev, security=None, verdict="accepted"):
        self.plan.write_text(PLAN.format(files=files))
        (self.plan.parent / "u/batch-record.txt").write_text(
            f"review 1a r reviewer {rev} {verdict}\nreview 1a s security {security or rev} accepted\n")
        return self.cycle.Cycle(self.plan, "u")

    def check(self, files, rev, current):
        c = self.row(files, rev)
        self.assertIn("1a", c.committed)  # exercise the acceptance check, never an empty set
        checks = c.review_checks("1a")
        self.assertEqual(list(checks), ["reviewer", "security"])
        for reason, outcome in checks.values():
            self.assertEqual((not reason, outcome is not None), (current, current), (files, checks))
        return c

    def install_brief(self):
        graph = self.plan.parent.parent
        for src in ("tools/brief.py", "tools/cycle.py", "tools/agent_compose.py",
                    "templates/knowledge-graph/frontmatter.py", "templates/knowledge-graph/grill-lint.py",
                    "agents/02-implementer.md", "agents/03-reviewer.md", "agents/04-tester.md",
                    "agents/05-security.md", "core/method/security-controls.md", "core/method/delegation-model-classes.md",
                    "templates/prompts/graph-session-bootstrap.md", "templates/prompts/handback-payload.md"):
            dest = graph / (src.removeprefix("core/") if src.startswith(("agents/", "core/", "templates/prompts/"))
                            else Path(src).name)
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(SEED / src, dest)
        return graph

    def dispatch(self, files, role="implementer"):
        """Run the actual author brief in a minimal, disposable installation."""
        graph = self.install_brief()
        self.plan.write_text(PLAN.format(files=files).replace("- Design readiness: from 1", ""))
        proc = subprocess.run([sys.executable, "-IB", graph / "brief.py", "--role", role,
                               "--spawn-id", "author", "--task", "increment 1a", "--route", "fixture",
                               "--kind", "increment", "--effort", "low", "--unit", "u",
                               "--increments", "1a", "--part", "-"], cwd=self.top, input="Make the change",
                              capture_output=True, text=True)
        self.assertEqual(proc.returncode, 0, proc.stderr)
        return json.loads(self.plan.with_name("spawns.jsonl").read_text())

    def handback(self, established=True):
        ok, lines = self.cycle.Cycle(self.plan, "u").scope("1a", "author")
        self.assertEqual(ok, established, lines)
        if not established:
            self.assertTrue(lines[0].startswith("scope: NOT ESTABLISHED"), lines)
        return "\n".join(lines)

    def test_child_handback(self):
        (self.top / ".git/info").mkdir(exist_ok=True)
        (self.top / ".git/info/exclude").write_text("/app/\n")
        (self.app / "before.txt").write_text("already dirty")
        row = self.dispatch("app/src/a.py")
        self.assertEqual(row["base_head"], self.child)
        self.assertEqual(row["base_dirty"], ["app/before.txt"])
        self.file.write_text("within scope")
        (self.app / "single.txt").write_text("outside scope")
        snapshot(self.app, "src/a.py", "single.txt", subject="child changes")
        (self.top / "parent-only").write_text("different checkout")
        (self.app / "extra file").write_text("untracked")
        report = self.handback()
        self.assertIn("2 changed file(s) outside", report)
        self.assertIn("app/extra file, app/single.txt", report)
        self.assertIn("dirty before the brief was composed: app/before.txt", report)
        self.assertNotIn("parent-only", report)

    def test_child_handback_without_umbrella_git(self):
        (self.top / ".git").rename(self.top / ".old")
        self.dispatch("app/src/new.py", "tester")
        (self.app / "src/new.py").write_text("new file")
        self.assertIn("every attributable", self.handback())
        git(self.app, "mv", "single.txt", "moved.txt")
        self.assertIn("app/moved.txt, app/single.txt", self.handback())
        snapshot(self.app, "src/new.py")  # unrelated history
        self.handback(False)

    def test_handback_requires_one_original_owner(self):
        self.dispatch("app/src/a.py, single.txt")
        self.handback(False)
        self.plan.write_text(PLAN.format(files="app/src/a.py"))
        self.handback(False)

    def test_legacy_handback_baseline_is_umbrella_only(self):
        self.plan.write_text(PLAN.format(files="src/a.py"))
        row = dict(spawn_id="author", role="implementer", unit="u", increments=["1a"],
                   base_head=self.parent, base_dirty=[])
        self.plan.with_name("spawns.jsonl").write_text(json.dumps(row) + "\n")
        (self.top / "single.txt").write_text("changed")
        self.assertIn("single.txt", self.handback())
        self.plan.write_text(PLAN.format(files="app/src/a.py"))
        self.handback(False)

    def test_owner_and_unrelated_changes(self):
        files = "`app/src/a.py`"
        indexes = [p / ".git/index" for p in (self.top, self.app)]
        before = [p.read_bytes() for p in indexes]
        self.check(files, self.parent, False)
        c = self.check(files, self.child, True)
        self.assertEqual(c.review_scope("1a"), (self.app, ["src/a.py"]))
        self.check("app/src/a.py, app/single.txt", self.child, True)
        self.assertEqual(c.report(accepted_only=True)[1], 0)
        self.assertEqual([p.read_bytes() for p in indexes], before)
        (self.top / "src/a.py").write_text("different parent\n")
        (self.app / "single.txt").write_text("unrelated\n")
        snapshot(self.app, "single.txt", subject="unrelated")
        self.check(files, self.child, True)
        self.check("app/src/a.py, app/single.txt", self.child, False)
        self.file.write_text("changed\n")
        self.check(files, self.parent, False)
        report, code = self.check(files, self.child, False).report(accepted_only=True)
        self.assertEqual(code, 1)
        self.assertIn("app/src/a.py has changed since", "\n".join(report))
        snapshot(self.app, "src/a.py", subject="changed later")
        self.check(files, self.child, False)

    def test_parent_and_bare_names(self):
        self.check("src/a.py", self.child, False)
        self.check("src/a.py", self.parent, True)
        (self.top / "src/a.py").write_text("unrelated\n")
        self.check("`single.txt`", self.parent, True)
        (self.top / "single.txt").write_text("changed\n")
        self.check("single.txt", self.parent, False)
        (self.top / "src/a.py").write_text("original\n")
        self.check("src/a.py, single.txt", self.parent, False)

    def test_mixed_and_ambiguous(self):
        other = checkout(self.top / "other")
        for paths in ("app/src/a.py, src/a.py", "app/src/a.py, single.txt", "app/src/a.py, other/src/a.py"):
            for rev in (self.parent, self.child, other):
                with self.subTest(paths=paths, rev=rev):
                    self.check(paths, rev, False)
        self.check("app/src/a.py", other, False)
        for paths in ("", "none", "app/src/", "app/src/*.py", "app/../app/src/a.py", "/src/a.py"):
            with self.subTest(paths=paths):
                self.check(paths, self.child if paths.startswith("app/") else self.parent, False)

    def test_missing_untracked_deleted_and_moved(self):
        path = "app/src/new.py"
        self.check(path, self.child, False)
        new = self.top / path
        new.write_text("new\n")
        self.check("app/src/a.py, " + path, self.child, False)
        later = snapshot(self.app, "src/new.py", subject="add file")
        self.check(path, self.child, False)
        self.check(path, later, True)
        new.rename(self.app / "moved.py")
        self.check(path, later, False)
        self.check("app/moved.py", later, False)
        git(self.app, "rm", "--cached", "src/a.py")
        self.check("app/src/a.py", self.child, False)
        self.file.unlink()
        self.check("app/src/a.py", self.child, False)
        deleted = snapshot(self.app, "single.txt", subject="delete file")
        self.check("app/src/a.py", deleted, False)

    def test_symlinks(self):
        (self.top / "alias").symlink_to(self.app)
        self.check("alias/src/a.py", self.parent, False)
        (self.app / "src").rename(self.app / "original")
        (self.app / "src").symlink_to("original")
        self.check("app/src/a.py", self.child, False)
        (self.app / "src").unlink()
        (self.app / "original").rename(self.app / "src")
        self.file.rename(self.app / "real")
        self.file.symlink_to("../real")
        link = snapshot(self.app, "src/a.py", subject="link")
        self.check("app/src/a.py", link, False)

    def test_aliased_or_double_owner(self):
        blob = git(self.top, "rev-parse", "HEAD:src/a.py")
        git(self.top, "update-index", "--add", "--cacheinfo", f"100644,{blob},app/src/a.py")
        self.check("app/src/a.py", self.child, False)
        git(self.top, "update-index", "--force-remove", "app/src/a.py")
        (self.app / ".git").rename(self.app / ".old")
        (self.app / ".git").symlink_to(".old")
        c = self.row("app/src/a.py", self.child)
        self.assertIn("1a", c.unknown)
        self.assertIsNone(c.review_checks("1a")["reviewer"][1])
        (self.app / ".git").unlink()
        (self.app / ".git").write_text("gitdir: ../.git\n")
        self.check("app/src/a.py", self.parent, False)

    def test_restoring_only_the_worktree_does_not_restore_review(self):
        self.file.write_text("changed\n")
        git(self.app, "add", "src/a.py")
        self.file.write_text("original\n")
        self.check("app/src/a.py", self.child, False)
        snapshot(self.app, "single.txt", subject="changed in HEAD")
        git(self.app, "add", "src/a.py")
        self.check("app/src/a.py", self.child, False)

    def test_revision_and_working_bytes(self):
        files = "app/src/a.py"
        side = git(self.app, "commit-tree", "HEAD^{tree}", "-m", "unmerged")
        for rev in (side, git(self.app, "rev-parse", "HEAD^{tree}"), "0" * 40):
            self.check(files, rev, False)
        checks = self.row(files, self.child, self.parent).review_checks("1a")
        self.assertEqual(checks["reviewer"][0], "")
        self.assertIsNone(checks["security"][1])
        blocked = self.row(files, self.child, verdict="blocked implementation:case")
        self.assertEqual(blocked.review_checks("1a")["reviewer"][1]["verdict"], "blocked")
        git(self.app, "update-index", "--assume-unchanged", "src/a.py")
        self.file.write_text("changed\n")
        self.check(files, self.child, False)
        self.assertIsNone(blocked.review_checks("1a")["reviewer"][1])

    def current(self):
        return self.cycle.Cycle(self.plan, "u")

    def candidate(self):
        graph = self.install_brief()
        self.plan.write_text(PLAN.format(files="app/src/a.py").replace("ALPHA", "BETA"))
        self.file.write_text("candidate\n")
        git(self.app, "add", "src/a.py")
        tree = git(self.app, "write-tree")
        self.review_tree(graph, tree)
        self.assertNotIn("1a", self.current().committed)
        return tree

    def review_tree(self, graph, tree, suffix=""):
        for role in ("reviewer", "security"):
            sid = role + suffix
            proc = subprocess.run([sys.executable, "-IB", graph / "brief.py", "--role", role,
                                   "--spawn-id", sid, "--task", "review", "--route", "fixture",
                                   "--unit", "u", "--increments", "1a", "--part", "-", "--revision", tree,
                                   "--effort", "high"], cwd=self.top, input="Review app/src/a.py",
                                  capture_output=True, text=True)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            self.current().record_review("1a", sid, tree, "accepted", [])

    def test_tree_review_survives_landing_only_on_its_paths(self):
        tree = self.candidate()
        self.assertTrue(all(not why for why, _ in self.current().review_checks("1a").values()))
        snapshot(self.app, "src/a.py", subject=GREEN.replace("ALPHA", "BETA"))
        self.assertEqual(git(self.app, "rev-parse", "HEAD^{tree}"), tree)
        self.assertIn("1a", self.current().committed)
        self.assertEqual(self.current().acceptance_holds(), [])
        original = self.plan.read_text()
        self.plan.write_text(original.replace("app/src/a.py", "app/src/a.py, app/single.txt"))
        self.assertTrue(self.current().acceptance_holds())
        self.plan.write_text(original)
        self.review_tree(self.plan.parent.parent, tree, ".recheck")
        self.assertEqual(self.current().acceptance_holds(), [])
        (self.app / "single.txt").write_text("elsewhere")
        snapshot(self.app, "single.txt", subject="later")
        self.assertEqual(self.current().acceptance_holds(), [])
        git(self.app, "config", "core.filemode", "false")
        self.file.chmod(0o755)
        self.assertTrue(self.current().acceptance_holds())
        self.file.chmod(0o644)
        self.file.write_text("different")
        git(self.app, "add", "src/a.py")
        self.file.write_text("candidate\n")
        self.assertTrue(self.current().acceptance_holds())
        git(self.app, "add", "src/a.py")
        self.assertEqual(self.current().acceptance_holds(), [])
        git(self.app, "update-index", "--assume-unchanged", "src/a.py")
        self.file.write_text("different")
        self.assertTrue(self.current().acceptance_holds())

    def test_repair_of_landed_row_waits_for_exact_tree(self):
        self.candidate()
        snapshot(self.app, "src/a.py", subject=GREEN.replace("ALPHA", "BETA"))
        self.file.write_text("repaired\n")
        git(self.app, "add", "src/a.py")
        tree = git(self.app, "write-tree")
        self.review_tree(self.plan.parent.parent, tree, ".repair")
        c = self.current()
        self.assertTrue(c.acceptance_holds())
        self.assertIn("commit", c.review_handoff("1a", c.review_checks("1a"), {}))
        snapshot(self.app, "src/a.py", subject="land the repair")
        self.assertEqual(self.current().acceptance_holds(), [])

    def test_tree_review_needs_the_actual_candidate_on_the_branch(self):
        tree = self.candidate()
        git(self.app, "commit-tree", tree, "-p", "HEAD", "-m", "unmerged")
        (self.app / "single.txt").write_text("changed before landing")
        snapshot(self.app, "single.txt", subject=GREEN.replace("ALPHA", "BETA"))
        self.assertNotEqual(git(self.app, "rev-parse", "HEAD^{tree}"), tree)
        self.assertIn("1a", self.current().committed)
        self.assertTrue(self.current().acceptance_holds())

    def test_tree_binding_is_per_request_and_requires_the_index(self):
        tree = self.candidate()
        (self.app / "single.txt").write_text("not in the reviewed tree")
        git(self.app, "add", "single.txt")
        with self.assertRaisesRegex(self.cycle.Refusal, "differs from the index"):
            self.current().review_candidate("1a", tree)
        git(self.app, "restore", "--staged", "single.txt")
        snapshot(self.app, "src/a.py", subject=GREEN.replace("ALPHA", "BETA"))
        log = self.plan.with_name("spawns.jsonl")
        reviewer, security = map(json.loads, log.read_text().splitlines())
        del security["review_trees"]
        log.write_text(json.dumps(reviewer) + "\n" + json.dumps(security) + "\n")
        checks = self.current().review_checks("1a")
        self.assertEqual(checks["reviewer"][0], "")
        self.assertIsNone(checks["security"][1])

    def test_grouped_duty_survives_a_changed_trust_map(self):
        self.plan.write_text(PLAN.format(files="app/src/a.py"))
        c = self.current()
        from types import SimpleNamespace
        c._brief_mod = SimpleNamespace(trust_reasons=lambda paths, **kwargs: [])
        c.spawns = [dict(role="reviewer", increments=["1a", "1b"], unit="u",
                         trust_by_increment={"1a": ["app/src/a.py"]})]
        self.assertIn("security", c.review_roles("1a"))
        self.assertNotIn("security", c.review_roles("1b"))

    def test_requests_supersede_by_issue_order_and_scope(self):
        self.plan.write_text(PLAN.format(files="app/src/a.py"))

        def issue(sid, role="reviewer", unit="u", ids=("01a",), rev=self.child):
            with self.plan.with_name("spawns.jsonl").open("a") as out:
                print(json.dumps(dict(spawn_id=sid, role=role, unit=unit, increments=ids,
                                      review_revision=rev)), file=out)

        def reply(sid, rev=self.child):
            self.current().record_review("1a", sid, rev, "accepted", [])

        def held(*roles):
            checks = self.current().review_checks("1a")
            self.assertEqual([role for role, (why, _) in checks.items() if why], list(roles), checks)

        issue("r")
        reply("r")
        issue("s", "security")
        reply("s")
        issue("other", unit="v")
        issue("sibling", ids=["1b"])
        held()
        issue("s2", "security")
        held("security")
        issue("r2", ids=["1a", "1b"])
        held("reviewer", "security")
        reply("r2")
        reply("s2")  # requested before r2, even though its verdict came after
        held("security")
        issue("s3", "security")
        reply("s3")
        held()
        issue("older")
        issue("latest")
        issue("early", "security")
        reply("early")
        reply("latest")
        held("security")
        issue("fresh", "security")
        reply("fresh")
        reply("older")
        held()
        self.assertEqual(self.current().review_checks("1a")["reviewer"][1]["spawn"], "latest")
        later = snapshot(self.app, "single.txt", subject="another valid commit")
        issue("mismatch", "security", rev=later)
        reply("mismatch", later)
        held("security")

    def test_submodule_and_non_git_umbrella(self):
        # A gitlink in the parent and an initialized child with a gitfile.
        git(self.top, "update-index", "--add", "--cacheinfo", f"160000,{self.child},app")
        link = snapshot(self.top, "single.txt", subject="pin child")
        (self.app / ".git").rename(self.top / ".git/app-data")
        (self.app / ".git").write_text("gitdir: ../.git/app-data\n")
        self.check("app/src/a.py", self.child, True)
        self.check("app/src/a.py", link, False)
        self.check("app", link, False)
        (self.app / ".git").unlink()
        (self.top / ".git/app-data").rename(self.app / ".git")
        (self.top / ".git").rename(self.top / ".old")
        self.check("app/src/a.py", self.child, True)
        self.check("src/a.py", self.parent, False)  # legacy landing can still find the child's subject

    def test_export_without_git(self):
        self.row("app/src/a.py", self.child)
        exported = subprocess.check_output([sys.executable, "-IB", self.base / "tools/cycle-export.py",
                                            "--plant", self.top, "--unit", "u"], text=True)
        self.assertIn("acceptance", json.loads(exported)["unavailable"])

    def test_legacy_landing_without_review(self):
        self.plan.write_text(PLAN.format(files="src/a.py").replace("- Design readiness: from 1", ""))
        (self.top / ".git").rename(self.top / ".old")
        legacy = self.cycle.Cycle(self.plan, "u")
        self.assertEqual(legacy.committed, {"1a"})  # unqualified history still includes the child
        self.assertEqual(legacy.review_queue(), {})
        (self.app / ".git").rename(self.app / ".old")
        self.assertEqual(self.cycle.Cycle(self.plan, "u").unknown, ["1a"])


if __name__ == "__main__":
    unittest.main()
