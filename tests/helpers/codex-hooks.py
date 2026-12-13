#!/usr/bin/env python3
"""Exercise the installed adapter in a disposable Codex-only plant."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import uuid

PRIVATE = "CYPRESS-HOOK-FIXTURE-PRIVATE"
PROMPT = f"Design a failing regression test for test-first evidence. {PRIVATE}"
ROUTE_POINTER = "Route first: the kernel's FIRST MOVE"


def run(root, payload, script="hook.py", cwd=None, diagnostic=None):
    result = subprocess.run(
        [sys.executable, "-B", str(root / ".codex" / script)],
        cwd=cwd or root,
        input=payload if isinstance(payload, bytes) else json.dumps(payload).encode(),
        capture_output=True, timeout=20,
    )
    assert result.returncode == 0, (result.returncode, result.stderr)
    assert PRIVATE.encode() not in result.stdout + result.stderr
    if diagnostic:
        assert diagnostic.encode() in result.stderr, result.stderr
    if not result.stdout:
        return ""
    response = json.loads(result.stdout)
    assert set(response) == {"hookSpecificOutput"}, response.keys()
    specific = response["hookSpecificOutput"]
    assert set(specific) == {"hookEventName", "additionalContext"}, specific.keys()
    assert specific["hookEventName"] == payload["hook_event_name"]
    return specific["additionalContext"]


def envelope(cwd, sid, event, **fields):
    data = {
        "hook_event_name": event,
        "cwd": str(cwd),
        "session_id": sid,
        "transcript_path": f"/{PRIVATE}/session.jsonl",
        "model": "fixture",
        "permission_mode": "default",
    }
    if event == "SessionStart":
        data["source"] = "startup"
    elif event == "UserPromptSubmit":
        data.update(turn_id="fixture-turn", prompt=PROMPT)
    return {**data, **fields}


def normal_plant(root):
    help_text = subprocess.check_output(
        [sys.executable, "-B", str(root / ".codex" / "hook.py"), "--help"],
        cwd=root, stdin=subprocess.DEVNULL, text=True, timeout=5,
    )
    assert help_text.startswith("usage:") and "JSON on stdin" in help_text
    session_id = "codex-fixture-" + uuid.uuid4().hex
    ledger = root / ".cypress" / "session" / f"{session_id}.json"
    adaptation = root / "docs" / "graph" / "method" / f"{session_id}.md"
    command = root / "docs" / "graph" / "agent_compose.py"
    marker = "Codex fixture local instruction for the orchestrator."

    def fire(event="SessionStart", working=None, **fields):
        cwd = working or root
        return run(root, envelope(cwd, session_id, event, **fields), cwd=cwd)

    with adaptation.open("x", encoding="utf-8") as file:
        file.write(
            f"---\nid: method.{session_id}\nkind: method\norigin: project\n"
            "format: cypress.role-adaptation/1\nadapts: agent.orchestrator\n---\n\n"
            f"{marker}\n"
        )
    try:
        expected = subprocess.check_output(
            [sys.executable, "-B", str(command), "--role", "orchestrator", "--text"],
            cwd=root, text=True, timeout=10,
        ).strip()
        assert marker in expected
        startup = fire()
        _, role_header, role_context = startup.partition("CYPRESS role context: orchestrator")
        assert role_header, startup
        assert expected in startup
        dispatch = " ".join(role_context.split(expected, 1)[0].split())
        for term in ('`agent_type`', "registered role", "send only the brief", "`--charter` unset",
                     'fork_turns: "none"', "fork_context: false", "owner-authorized actions",
                     "HANDBACK", "## Codex", "docs/graph/models.md", "`model`", "`reasoning_effort`"):
            assert term in dispatch, term
        assert "Status register:" in startup and "Code anchor:" in startup
        assert not ledger.exists()

        route_event = "UserPromptSubmit"
        full = run(root, envelope(root, None, route_event), script="route-hook.py")
        assert full.startswith(ROUTE_POINTER) and "(reminder)" not in full
        assert fire(route_event) == full
        reminder = fire(route_event)
        assert "(reminder)" in reminder and "CYPRESS role context" not in reminder
        before = ledger.read_bytes()
        for event in ("SessionStart", route_event):
            assert fire(event, agent_id="child") == ""
            assert fire(event, agent_type="tester") == ""
        assert fire("SubagentStart", agent_id="child", agent_type="tester") == ""
        assert fire("PostCompact", trigger="auto") == ""
        assert fire(route_event, prompt="thanks") == ""
        assert fire(source={"not": "a source"}) == ""
        assert fire(session_id=f"../{PRIVATE}") == ""
        assert ledger.read_bytes() == before

        doc = json.loads(before)
        assert doc["surfaced"], full
        for source in ("resume", "compact", "fork", "clear", "startup"):
            context = fire(source=source)
            assert expected in context
            assert "Status register:" in context
            reset = json.loads(ledger.read_bytes())
            assert reset["last_reset"]["source"] == source
            assert reset["prompt_count"] == 0 and not reset["surfaced"] and not reset["peers_seen"]
            if source == "compact":
                assert context.startswith("CYPRESS recovery after compaction")
                assert "brief.py --log" in context and doc["surfaced"][0] in context
            else:
                assert "Earlier route suggestions" not in context
            assert fire(route_event) == full

        with tempfile.TemporaryDirectory(prefix="codex hook cwd ", dir=root) as work:
            subdir = Path(work)
            assert "CYPRESS role context" in fire(working=subdir)
            (subdir / ".git").mkdir()
            previous = ledger.read_bytes()
            assert fire(working=subdir) == ""
            assert fire(route_event, working=subdir) == ""
            assert ledger.read_bytes() == previous

        for raw in (b"{", b"[]", b"\xff", b"[" * 150 + b"]" * 150, b" " * (128 * 1024 + 1)):
            assert run(root, raw) == ""
        assert fire(route_event, prompt=PRIVATE * 1800).startswith(ROUTE_POINTER)
        assert ledger.read_bytes() == previous
    finally:
        adaptation.unlink()
        ledger.unlink(missing_ok=True)


def compaction(root):
    session_id = "codex-compaction-" + uuid.uuid4().hex
    key = hashlib.sha256(session_id.encode("ascii")).hexdigest()
    history = root / ".cypress" / "session" / f"compact.codex-{key}.reads"

    def bash(cwd, command, output, **fields):
        return run(root, envelope(cwd, session_id, "PostToolUse", tool_name="Bash",
                                  tool_use_id="fixture-call", turn_id="fixture-turn",
                                  tool_input={"command": command}, tool_response=output, **fields))

    try:
        with (
            tempfile.TemporaryDirectory(prefix="codex read fixture ", dir=root) as temp,
            tempfile.TemporaryDirectory(prefix="codex knowledge fixture ", dir=root / "docs" / "graph") as knowledge,
        ):
            subdir = Path(temp)
            rel = (subdir / "AGENTS.md").relative_to(root).as_posix()
            spec = Path(knowledge) / "spec.md"
            spec_rel = spec.relative_to(root).as_posix()
            body = f"# Local rules\n\n{PRIVATE}\n"
            (subdir / "AGENTS.md").write_text(body)
            (subdir / "unscoped.md").write_text(body)
            spec.write_text(body)
            (subdir / "other").mkdir()
            (subdir / "other" / "AGENTS.md").write_text(body)
            (subdir / "link").symlink_to(subdir / "other", target_is_directory=True)

            assert bash(subdir, "cat AGENTS.md", body, agent_id="child") == ""
            assert bash(subdir, "cat AGENTS.md", body, tool_target_is_remote=True) == ""
            assert bash(subdir, "cat AGENTS.md", "cat: AGENTS.md: permission denied") == ""
            assert bash(subdir, "cat AGENTS.md; echo extra", body) == ""
            assert bash(subdir, "cat link/AGENTS.md", body) == ""
            assert bash(subdir, "cat unscoped.md", body) == ""
            assert not history.exists()

            # Hook cwd is the workspace, while the event cwd is the tool workdir.
            assert bash(subdir, "sed -n '3,3p' -- AGENTS.md", PRIVATE) == ""
            saved = history.read_text()
            assert json.loads(saved)["files"] == [rel]
            assert PRIVATE not in saved and "sed -n" not in saved
            assert bash(root, f'head -n 1 "{rel}"', "# Local rules") == ""
            assert bash(subdir, "tail -n 1 other/AGENTS.md", PRIVATE) == ""
            assert bash(root, f'cat "{spec_rel}"', body) == ""
            alternate = f"{subdir.relative_to(root)}/other/AGENTS.md"
            assert json.loads(history.read_text())["files"] == [spec_rel, alternate, rel]

            for trigger in ("manual", "auto"):
                event = envelope(root, session_id, "PreCompact", trigger=trigger, turn_id="fixture-turn")
                assert run(root, event) == ""
                assert run(root, {**event, "agent_type": "worker"}) == ""
            start = envelope(root, session_id, "SessionStart", source="compact")
            recovered = run(root, start)
            assert all(f"- {path}\n" in recovered for path in (rel, alternate, spec_rel))
            different = run(root, {**start, "session_id": "an-unrelated-fork"})
            assert rel not in different and alternate not in different

            (subdir / "other" / "AGENTS.md").unlink()
            recovered = run(root, start)
            assert rel in recovered and alternate not in recovered
            assert "Read references are incomplete" in recovered
            assert rel not in run(root, {**start, "source": "clear"})
            assert not history.exists()
            assert rel not in run(root, start)
            history.write_text("{", encoding="utf-8")
            assert run(root, event, diagnostic="recent read references unavailable") == ""
            assert "Read references are incomplete" in run(root, start)
    finally:
        history.unlink(missing_ok=True)


def kernel_delivery(root):
    stamp = root / ".cypress" / "seed.json"
    path = root / ".codex" / "cypress-kernel.md"
    heading = "CYPRESS kernel (compose mode)"
    fixture = "# Codex compose kernel fixture\n"
    body = fixture + "x" * (8200 - len(fixture) - 2) + "é"
    start = envelope(root, "kernel", "SessionStart")
    path.write_bytes(body.encode("utf-8"))
    assert heading not in run(root, start)

    stamp.write_text('{"kernel_mode":"compose"}', encoding="utf-8")
    for source in ("startup", "resume", "fork", "clear", "compact"):
        context = run(root, {**start, "source": source})
        assert f"{heading}\n\n{body}" in context and "CYPRESS role context" in context
        assert context.count(heading) == 1
    assert run(root, {**start, "agent_id": "worker"}) == ""
    assert run(root, {**start, "agent_type": "worker"}) == ""
    assert run(root, envelope(root, "kernel", "SubagentStart", agent_id="worker")) == ""
    assert heading not in run(root, envelope(root, "kernel", "UserPromptSubmit"))

    path.write_bytes(body.encode("utf-8") + b"x")
    assert heading not in run(root, start, diagnostic="compose kernel unavailable")
    path.write_bytes(b"\xff")
    assert heading not in run(root, start, diagnostic="compose kernel unavailable")
    path.unlink()
    assert heading not in run(root, start, diagnostic="compose kernel unavailable")
    source = Path(__file__).resolve().parents[2] / "core" / "AGENTS.md"
    path.symlink_to(source)
    assert source.read_text(encoding="utf-8") in run(root, start)
    assert source.read_text(encoding="utf-8") in run(root, {**start, "source": "compact"})

    for no_compose in ('{"kernel_mode":"replace"}', '{}', '[]', '{'):
        stamp.write_text(no_compose, encoding="utf-8")
        assert heading not in run(root, start)
        assert heading not in run(root, {**start, "source": "compact"})
    path.unlink()
    stamp.unlink()


def synthetic_plant(installed):
    """Use owned shims so failure tests never replace installed plant files."""
    with tempfile.TemporaryDirectory(prefix="codex hook failures ", dir=installed) as temp:
        root = Path(temp).resolve()
        hooks = root / ".codex"
        hooks.mkdir()
        for name in ("hook.py", "route-hook.py", "status-hook.py", "compact-hook.py"):
            (hooks / name).symlink_to(installed / ".codex" / name)
        (root / ".cypress").mkdir()
        graph = root / "docs" / "graph"
        graph.mkdir(parents=True)

        composer = graph / "agent_compose.py"
        register = graph / "status-register.py"
        anchor = graph / "code-anchor.py"
        router = graph / "graph-lint.py"
        start = envelope(root, "fixture", "SessionStart", source="compact")
        prompt = envelope(root, "fixture", "UserPromptSubmit")
        composer.write_text("print('Fixture orchestrator instructions.')\n")
        kernel_delivery(root)
        composer.write_text(f"import sys\nraise RuntimeError({PRIVATE!r})\n")
        register.write_text(
            "import json\nprint(json.dumps({'counts': {'open': 2}, "
            f"'oldest_attention': [{{'owner': {PRIVATE!r}}}]}}))\n"
        )
        anchor.write_text(f"print('Code anchor: not recorded ({PRIVATE})')\n")
        router.write_text(f"import sys\nsys.stderr.write({PRIVATE!r})\nsys.exit(1)\n")
        context = run(root, start)
        assert "CYPRESS recovery after compaction" in context and "context unavailable" in context
        assert "2 open, 0 hotfix, 0 deferred" in context and "Code anchor: not recorded." in context
        assert run(root, prompt).startswith(ROUTE_POINTER)

        composer.write_text(f"print({PRIVATE!r} * 5000)\n")
        assert "context unavailable" in run(root, start)
        composer.write_text(f"import time\nprint({PRIVATE!r}, flush=True)\ntime.sleep(30)\n")
        context = run(root, start)
        assert "context unavailable" in context and "2 open, 0 hotfix, 0 deferred" in context
        router.write_text(f"print({PRIVATE!r} * 20000)\n")
        assert run(root, prompt).startswith(ROUTE_POINTER)
        router.unlink()
        assert "No knowledge graph found" in run(root, prompt)
        assert not (root / ".cypress" / "session").exists()


if __name__ == "__main__":
    plant = Path(sys.argv[1]).resolve(strict=True)
    normal_plant(plant)
    compaction(plant)
    synthetic_plant(plant)
    print("Codex hook fixtures passed")
