#!/usr/bin/env python3
"""Optional offline check against an installed Codex CLI. No threads, turns or account."""
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile

SEED = Path(__file__).resolve().parents[2]


def discover(root, env):
    """Call only the read-only app-server operations on a new temporary project."""
    with subprocess.Popen(["codex", "app-server"], cwd=root, env=env, text=True,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as server:
        try:
            def request(op, params, number=None):
                message = {"method": op, "params": params}
                if number is not None:
                    message["id"] = number
                server.stdin.write(json.dumps(message) + "\n")
                server.stdin.flush()
                if number is not None:
                    while True:
                        reply = json.loads(server.stdout.readline())
                        if reply.get("id") == number:
                            if "error" in reply:
                                raise RuntimeError(reply["error"])
                            return reply["result"]

            request("initialize", {"clientInfo": {"name": "cypress_check", "version": "1"},
                                   "capabilities": {"experimentalApi": True}}, 1)
            request("initialized", {})
            for number, name in enumerate(("skills", "hooks"), 2):
                info = request(name + "/list", {"cwds": [str(root)]}, number)["data"][0]
                assert not info["errors"] and not info.get("warnings"), info
                if name == "skills":
                    expected = {p.parent.name for p in (root / ".agents/skills").glob("*/SKILL.md")}
                    loaded = [row["name"] for row in info[name] if row["name"] in expected]
                    assert sorted(loaded) == sorted(expected), loaded
                    print(f"{len(loaded)} project skills, each discovered once")
                else:
                    hooks = [h for h in info[name] if h["source"] == "project"]
                    events = {h["eventName"] for h in hooks}
                    assert events == {"sessionStart", "userPromptSubmit", "preCompact",
                                      "preToolUse", "postToolUse"}, events
                    assert all(h["trustStatus"] == "untrusted" for h in hooks)
                    print(f"{len(hooks)} project hooks, awaiting separate owner approval")
        finally:
            server.terminate()


def main(mode):
    print(mode, flush=True)
    with tempfile.TemporaryDirectory() as work:
        base = Path(work).resolve()
        home, root = base / "home", base / "plant"
        home.mkdir()
        env = dict(PATH=os.environ["PATH"], HOME=str(home), CODEX_HOME=str(home),
                   PYTHONDONTWRITEBYTECODE="1")
        subprocess.run(["git", "init", "-q", str(root)], env=env, check=True)
        subprocess.run(["bash", str(SEED / "install.sh"), "codex", mode, "--project-dir", str(root)],
                       cwd=base, env=env, check=True, stdout=subprocess.DEVNULL, timeout=120)
        # The project is created above, never selected by the caller. Leave hook hashes untrusted.
        (home / "config.toml").write_text(f'[projects.{json.dumps(str(root))}]\ntrust_level = "trusted"\n')
        subprocess.run(["codex", "--version"], env=env, cwd=root, check=True)
        prompt = json.loads(subprocess.check_output(
            ["codex", "debug", "prompt-input", "offline discovery fixture"],
            env=env, cwd=root, timeout=30,
        ))
        agents = sorted(p.stem for p in (root / ".codex/agents").glob("*.toml"))
        tools = [item for item in prompt if item["type"] == "additional_tools"]
        assert agents and all(name + ": {" in str(tools) for name in agents), agents
        assert (root / "AGENTS.md").read_text().strip() in "\n".join(
            c.get("text", "") for item in prompt if item["type"] == "message" for c in item["content"])
        print(f"Kernel and {len(agents)} registered role choices in offline prompt")
        signal.signal(signal.SIGALRM, timeout)
        signal.alarm(40)
        try:
            discover(root, env)
        finally:
            signal.alarm(0)


def timeout(*_args):
    raise TimeoutError("Codex discovery did not finish")


if __name__ == "__main__":
    for flag in ("--copy", "--symlink"):
        main(flag)
