"""Preserve unrelated project hook groups and check the installed CYPRESS bindings."""
import json
from pathlib import Path
import re
import sys

SOURCE = Path(__file__).with_name("hooks.json")


def project_bindings(path):
    if path.is_symlink():
        target = path.resolve()
        if target != SOURCE.resolve() and not target.is_relative_to(path.parents[1].resolve()):
            raise ValueError(".codex/hooks.json is a symlink leaving the target")
    if not path.exists():
        return {}, {}
    if not path.is_file():
        raise ValueError(f"{path}: expected a regular hooks file")
    config = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(config, dict) or not isinstance(config.get("hooks", {}), dict):
        raise ValueError(f"{path}: expected an object with a hooks table")
    local, managed = {}, {}
    for event, groups in config.pop("hooks", {}).items():
        if not isinstance(groups, list):
            raise ValueError(f"{path}: expected a list for {event}")
        for group in groups:
            if not isinstance(group, dict) or not isinstance(group.get("hooks"), list):
                raise ValueError(f"{path}: malformed {event} hook group")
            keep = []
            for hook in group["hooks"]:
                if not isinstance(hook, dict):
                    raise ValueError(f"{path}: malformed {event} hook")
                cmd = hook.get("command", "")
                owned = isinstance(cmd, str) and cmd.startswith("root=$(git rev-parse --show-toplevel ") and any(
                    f"$root/.codex/{name}" in cmd for name in ("hook.py", "bound-hook.py", "durable-hook.py")
                )
                if owned:
                    managed.setdefault(event, []).append({**group, "hooks": [hook]})
                else:
                    keep.append(hook)
            if keep or not group["hooks"]:
                local.setdefault(event, []).append({**group, "hooks": keep})
    if local:
        config["hooks"] = local
    return config, managed


def expected(interpreter):
    return json.loads(SOURCE.read_text().replace("python3 -I", interpreter + " -I"))["hooks"]


def verify(path):
    _, managed = project_bindings(path)
    match = re.search(r"\b(python3(?:\.\d+)?) -I -B ", json.dumps(managed))
    if not match or managed != expected(match[1]):
        raise ValueError(f"STALE or missing {path}")
    return match[1]


def prepare(path, dest, interpreter):
    config, _ = project_bindings(path)
    if not config:
        return  # The installer can use the stock file, including in symlink mode.
    hooks = config.setdefault("hooks", {})
    for event, groups in expected(interpreter).items():
        hooks.setdefault(event, []).extend(groups)
    dest.write_text(json.dumps(config, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    if sys.argv[1:] in (["--help"], ["-h"]):
        print("Usage: wiring.py PROJECT_HOOKS_JSON STAGED_OUTPUT PYTHON_NAME")
        print("Installer helper. Keep local hooks and stage a merged config only when needed.")
        sys.exit(0)
    if len(sys.argv) != 4:
        sys.exit("Use install.sh codex or wiring.py --help")
    try:
        prepare(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3])
    except (ValueError, OSError) as exc:
        sys.exit(f"Review project Codex hooks before installing: {exc}")
