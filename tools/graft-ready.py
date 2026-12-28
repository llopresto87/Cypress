#!/usr/bin/env python3
"""Check the workflow actually installed in a trusted plant, after grow or graft.

Read-only by default. After a ratified install with --keep-diverged, pass
--adopt-engines-from REF with the pre-install ledger base to reconcile all
three engines and refresh the derived index. No edits to project knowledge,
plans, evidence or prompts. Run the rest of the Phase 7 gates separately.
"""
import argparse
import ast
from contextlib import redirect_stdout
import io
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
engine = runpy.run_path(str(HERE / "graft-graph-engine.py"))
audit = runpy.run_path(str(HERE / "graft-audit.py"))
shapes = runpy.run_path(str(HERE / "graft-shapes.py"))
HOSTS = {"claude-code", "opencode", "prime-agent", "codex", "github-copilot"}


def workflow_files(stamp):
    yield from audit["delivered_tools"](stamp).items()
    for node in ("delegation-cycle-economy", "delegation-wave-integrity", "tiers",
                 "delegation-light-variants", "decision-economy", "vcs-posture"):
        name = f"method/{node}.md"
        yield name, "core/" + name
    for name in ("specify", "specify-joint-pass", "grill", "test-first", "grow", "graft"):
        path = f"protocols/{name}.md"
        yield path, path
    for skill in ("test-first", "suite-design", "spec-author"):
        name = f"skills/{skill}/SKILL.md"
        yield f"skills/{skill}.md", name
    for brief in ("graph-session-bootstrap", "clean-context-validation-brief",
                  "growth-author-brief", "growth-scout-brief", "investigation-brief",
                  "node-authoring-brief"):
        path = f"templates/prompts/{brief}.md"
        yield path, path


def split_engine(text, name):
    """Compare ordered source, allowing changes only at literal config assignments."""
    tree = ast.parse(text, name)
    lines = text.splitlines(keepends=True)
    config = {}
    for node in tree.body:
        if not isinstance(node, ast.Assign) or len(node.targets) != 1:
            continue
        target = node.targets[0]
        if not isinstance(target, ast.Name) or target.id not in engine["ENGINE_PRESERVE"][name]:
            continue
        key = target.id
        if key in config or not lines[node.lineno-1].startswith(key + " "):
            raise ValueError(f"{name}: ambiguous {key}")
        value = ast.literal_eval(node.value)
        expected = {"KINDS": set, "SKIP_DIRS": set, "ROOT_ID": str,
                    "KIND_PREFIX": dict, "TEST_GLOBS": list}[key]
        if not isinstance(value, expected) or not all(isinstance(s, str) for s in value):
            raise ValueError(f"{name}: unsupported {key} value")
        config[key] = value
        # The reason above the value travels with it. Never mask a second
        # statement sharing a config line.
        end = lines[node.end_lineno-1].encode()[node.end_col_offset:].strip()
        if end and not end.startswith(b"#"):
            raise ValueError(f"{name}: extra statement after {key}")
        start = node.lineno - 1
        while start and lines[start-1].startswith("#"):
            start -= 1
        lines[start:node.end_lineno] = [f"<config {key}>\n"] + [""] * (node.end_lineno - start - 1)
    return "".join(lines), config


def prepare(path, seed, base):
    """Use the canonical merger in scratch. Check old and new values before publishing."""
    name = path.name
    rel = "templates/knowledge-graph/" + name
    src = seed / rel
    wanted, defaults = split_engine(src.read_text(), name)
    before = path.read_bytes()
    body, values = split_engine(before.decode(), name)
    expected = dict(defaults)
    for key, value in values.items():
        expected[key] = value | defaults[key] if isinstance(value, set) else value
    if body == wanted and values == expected:
        return None
    if not base:
        raise ValueError(f"{name}: stale or locally changed. Reconcile from the pre-install ledger base")
    old = subprocess.run(["git", "-C", seed, "show", f"{base}:{rel}"],
                         capture_output=True, text=True)
    if body != wanted and (old.returncode or body != split_engine(old.stdout, name)[0]):
        raise ValueError(f"{name}: local logic or unknown base. Preserve it for Phase 3 review")
    with tempfile.TemporaryDirectory() as tmp:
        staged = Path(tmp) / name
        staged.write_bytes(before)
        subprocess.run([sys.executable, "-I", "-B", HERE / "graft-graph-engine.py",
                        staged, src], check=True, stdout=subprocess.PIPE)
        if split_engine(staged.read_text(), name) != (wanted, expected):
            raise ValueError(f"{name}: cannot verify merged code and config. Review in Phase 3")
        return path, before, staged.read_bytes()


def publish(changes):
    stamp = time.strftime("%Y%m%d-%H%M%S")
    for path, before, _ in changes:
        if path.is_symlink() or path.read_bytes() != before:
            raise ValueError(f"{path} changed during reconciliation")
        backup = path.with_name(path.name + ".bak-" + stamp)
        with backup.open("xb") as f:
            f.write(before)
        backup.chmod(path.stat().st_mode & 0o777)
        print(f"backup {backup}", flush=True)
    for path, before, content in changes:
        with tempfile.TemporaryDirectory(dir=path.parent) as tmp:
            new = Path(tmp) / path.name
            new.write_bytes(content)
            new.chmod(path.stat().st_mode & 0o777)
            if path.is_symlink() or path.read_bytes() != before:
                raise ValueError(f"{path} changed after backup")
            os.replace(new, path)
            print(f"adopted {path.name}, plant config retained", flush=True)


# --- reviewed companion: one removable unit (with main()'s flag and inspect()'s
# `companion` argument) ---
COMPANION_PROMPT = "templates/prompts/graph-session-bootstrap.md"


def reviewed_companion(template, listing):
    """`template` with exactly the list items of `listing` appended at the end of
    its COMPANION block. Nothing else about the file may differ."""
    items = listing.read_text(encoding="utf-8").rstrip("\n").split("\n")
    if (not items[0].startswith("- ")
            or any(not line.startswith(("- ", "  ")) or not line.strip("- ") or "```" in line
                   for line in items)):
        raise ValueError(f"{listing}: want list items only (`- ` lines, indented continuations)")
    text = template.decode("utf-8")
    end = text.index("\n```\n", text.index("\n```\nCOMPANION:\n") + 5) + 1
    return (text[:end] + "\n".join(items) + "\n" + text[end:]).encode("utf-8")
# --- end reviewed companion ---


def inspect(plant, seed, ref=None, companion=None):
    if seed != HERE.parent or plant == seed:
        raise ValueError("use this tool's own seed checkout and a separate plant")
    graph = plant / "docs/graph"
    if graph.resolve() != graph or not graph.is_dir():
        raise ValueError("need a local docs/graph directory")
    stamp = json.loads((plant / ".cypress/seed.json").read_text())
    version = json.loads((seed / "manifest.json").read_text())["version"]
    if (not isinstance(stamp, dict) or stamp.get("version") != version
            or stamp.get("seed") != "cypress"):
        raise ValueError(f"install the seed {version} first and check .cypress/seed.json")
    tools = stamp.get("tools")
    hosts = tools.split() if isinstance(tools, str) else []
    if not hosts or set(hosts) - HOSTS:
        raise ValueError("confirm the installed hosts in .cypress/seed.json")
    # Use the same rule as the graft gate, including standing deviations.
    # An advanced stamp alone cannot prove the loaded instructions advanced.
    with redirect_stdout(io.StringIO()) as report:
        if not audit["_kernel_currency"](plant, seed):
            raise ValueError(report.getvalue().strip())
    wanted = {name: (seed / src).read_bytes() for name, src in workflow_files(stamp)}
    if companion:
        wanted[COMPANION_PROMPT] = reviewed_companion(wanted[COMPANION_PROMPT], companion)
    drift = [f"docs/graph/{name}" for name, body in wanted.items()
             if not (graph / name).is_file() or (graph / name).read_bytes() != body]
    prompt = plant / "EXPERT_SEED_INSTALL_PROMPT.md"
    if not prompt.is_file() or prompt.read_bytes() != (seed / "INSTALL_PROMPT.md").read_bytes():
        drift.append(prompt.name)
    if "claude-code" in hosts:
        # A pre-Bash hook can answer SessionStart even with today's matcher.
        # Claude also has a separately installed router and its own reader.
        for rel in (".claude/compact-hook.py", ".claude/agent-lint.py", ".claude/frontmatter.py"):
            target = plant / rel
            source = seed / audit["ADAPTER_MACHINERY"][rel]
            if not target.is_file() or target.read_bytes() != source.read_bytes():
                drift.append(rel)
    if drift:
        raise ValueError("missing or divergent workflow files: " + ", ".join(drift)
                         + ". Reconcile changes in Phase 3. Keep local work")
    base = None
    if ref:
        base = subprocess.check_output(["git", "-C", seed, "rev-parse", "--verify",
                                        "--end-of-options", ref + "^{commit}"], text=True).strip()
    changes = []
    for name in audit["ENGINE_FILES"]:
        path = graph / name
        if path.is_symlink() and (ref or path.resolve() != seed / "templates/knowledge-graph" / name):
            raise ValueError(f"switch {path} to a copy before reconciliation")
        change = prepare(path, seed, base)
        if change:
            changes.append(change)
    return hosts, changes


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("plant", type=Path)
    parser.add_argument("seed", type=Path)
    parser.add_argument("--adopt-engines-from", metavar="REF",
                        help="write only after ratification, using the original graft-ledger base")
    parser.add_argument("--reviewed-companion", metavar="FILE", type=Path,
                        help="the ratified list items appended to the brief's COMPANION block")
    args = parser.parse_args()
    if args.adopt_engines_from == "":
        parser.error("supply the original ledger base")
    plant, seed = args.plant.resolve(), args.seed.resolve()
    try:
        hosts, changes = inspect(plant, seed, args.adopt_engines_from, args.reviewed_companion)
        report = shapes["check"](plant)
        notice = runpy.run_path(str(HERE / "graft-assignments.py"))["notice"](report["assignments"])
        if notice:
            print(notice)
        if args.adopt_engines_from:
            publish(changes)
            inspect(plant, seed, companion=args.reviewed_companion)
            subprocess.run([sys.executable, "-I", "-B", "docs/graph/source-index.py", "build"],
                           cwd=plant, check=True, timeout=120, stdin=subprocess.DEVNULL)
        for host in hosts:
            subprocess.run(["bash", seed / "install.sh", host, "--check", "--project-dir", plant],
                           cwd=plant, check=True, stdin=subprocess.DEVNULL)
        if args.adopt_engines_from:
            shapes["check"](plant)
    except (OSError, ValueError, SyntaxError, subprocess.SubprocessError) as e:
        print(f"workflow BLOCK: {e}", file=sys.stderr)
        return 1
    print("workflow PASS: engines, record shapes, brief, cycle, source index, instructions and host checks. "
          "Run the separate Phase 7 plan and migration gates before handoff. Live activation is unverified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
