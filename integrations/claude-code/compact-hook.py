#!/usr/bin/env python3
"""Claude main-session recovery. Keep file references, never prompts or transcripts.

The route ledger records suggestions and is correctly reset at compaction.
This separate, disposable record follows successful reads across those resets.
"""
import importlib.util
import json
import os
from pathlib import Path
import re
import secrets
import stat
import sys
import time

sys.dont_write_bytecode = True
HERE = Path(__file__).absolute().parent  # keep the plant side of --symlink
ROOT = HERE.parent.resolve()
GRAPH = ROOT / "docs/graph"
STYLE = ".claude/output-styles/orchestrator.md"
LIMIT = 9500  # Claude caps additionalContext at 10,000 characters
MAX_FILES = 32
MAX_PATH = 160
SUMMARY = (
    "Preserve the user's current request, decisions, exceptions and authorization limits. "
    "Keep the active tier, protocol and step, spec and plan paths, increment, open holds, "
    "spawn IDs, work lanes, handbacks, outstanding checks and review verdicts with revisions. "
    "Name any additional instructions, section selectors and Markdown files still needed, "
    "including those read through shell commands. Preserve unresolved questions as open."
)
RECOVER = (
    "CYPRESS recovery after compaction. Before acting, confirm the active request, permissions, "
    "tier and protocol. If the orchestrator instructions are missing, read the current role below. "
    "Reopen applicable files listed below or in the summary, including scoped rules. "
    "For gaps, rerun graph-lint.py --plan on the original task and read the required nodes. "
    "Check the plan, holds, handbacks and revision-bound evidence before resuming. "
    "Cite the highest spawn ordinal from brief.py --log before the next dispatch. "
    "Pause affected work if a required instruction or decision is unavailable."
)
COMPOSE = "python3 docs/graph/agent_compose.py --role orchestrator"


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


def allowed(path):
    if not isinstance(path, str) or not path.endswith(".md") or len(path.encode()) > MAX_PATH:
        return False
    if not re.fullmatch(r"[\w./ -]+", path) or any(
            x in ("", ".", "..", ".git", ".cypress") for x in path.split("/")):
        return False
    if path.startswith((".claude/rules/", ".claude/skills/")):
        return True
    # Claude reloads the project root kernel itself. Hidden state and host
    # configuration never enter the recovery record.
    return path != "CLAUDE.md" and not any(part.startswith(".") for part in path.split("/"))


def instruction(path):
    return (path.startswith((".claude/rules/", "docs/graph/method/", "docs/graph/protocols/",
                             "docs/graph/skills/", ".claude/skills/")) or path.endswith("/CLAUDE.md"))


def observed(data):
    if data["hook_event_name"] == "InstructionsLoaded":
        if data.get("memory_type") not in ("Local", "Project") or data.get("load_reason") not in (
                "nested_traversal", "path_glob_match", "include"):
            return None
        name = data.get("file_path")
    else:
        inputs = data.get("tool_input") or {}
        if data.get("tool_name") == "Read":
            name = inputs.get("file_path")
        elif data.get("tool_name") == "Skill":
            skill = inputs.get("skill")
            if not isinstance(skill, str) or not re.fullmatch(r"[\w-]+", skill):
                return None
            name = str(ROOT / ".claude/skills" / skill / "SKILL.md")
        else:
            return None
    if not isinstance(name, str):
        return None
    path = Path(name)
    if not path.is_absolute():
        path = Path(data.get("cwd") or ROOT) / path
    # macOS may report /var/... for a project installed under /private/var/...
    try:
        rel = path.relative_to(ROOT).as_posix()
    except ValueError:
        original = Path(os.environ["CLAUDE_PROJECT_DIR"])
        if not path.is_relative_to(original):
            return None
        rel = path.relative_to(original).as_posix()
    return rel if allowed(rel) else None


def history(data, path=None):
    """Serialise concurrent Read completions under the route hook's safe directory."""
    import fcntl
    route = module("route", HERE / "route-hook.py")
    sid = data.get("session_id")
    if not route.valid_session_id(sid) or route.ROOT.resolve() != ROOT:
        raise ValueError("unscoped session")
    try:
        directory = route.open_session_dir(create=bool(path))
    except route.LedgerUnusable:
        # A concurrent first Read can win exclusive creation of .gitignore.
        # Retry without creating anything. The same safety checks still apply.
        if not path:
            raise
        directory = route.open_session_dir(create=False)
        if directory is None:
            raise
    if directory is None:
        return [], False
    name = "compact." + sid + ".reads"
    try:
        fcntl.flock(directory, fcntl.LOCK_EX)
        if not path and data.get("source") == "clear":
            route._remove(directory, name)
            return [], False
        files, overflow = [], False
        try:
            fd = os.open(name, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW, dir_fd=directory)
        except FileNotFoundError:
            if path:
                # The route ledger's collector deliberately ignores non-ledger files.
                with os.scandir(directory) as entries:
                    for n, entry in enumerate(entries):
                        if n >= route.GC_SCAN_MAX:
                            break
                        if (re.fullmatch(r"compact\.[\w-]+\.reads", entry.name)
                                and entry.is_file(follow_symlinks=False)
                                and time.time() - entry.stat(follow_symlinks=False).st_mtime > route.GC_MAX_AGE):
                            route._remove(directory, entry.name)
        else:
            with os.fdopen(fd, "rb") as stream:
                info = os.fstat(fd)
                if (not stat.S_ISREG(info.st_mode) or route._refused_by_mode(info)
                        or info.st_nlink != 1 or info.st_size > route.LEDGER_MAX_BYTES):
                    raise ValueError("unsafe record")
                try:
                    record = json.loads(stream.read(route.LEDGER_MAX_BYTES))
                    files, overflow = record["files"], record["overflow"]
                    if (record["session"] != sid or not isinstance(files, list)
                            or len(files) > MAX_FILES or not all(map(allowed, files))
                            or len(files) != len(set(files))
                            or type(overflow) is not bool or time.time() - info.st_mtime > route.LEDGER_TTL):
                        raise ValueError("expired or invalid record")
                except (KeyError, TypeError, ValueError, RecursionError):
                    if not path:
                        raise
                    files, overflow = [], True
        if path:
            files = [path] + [f for f in files if f != path]
            if len(files) > MAX_FILES:
                # A burst of ordinary document reads must not evict the rules
                # governing them. Keep at least half the slots for recent rules.
                overflow = True
                preferred = [f for f in files if instruction(f)][:MAX_FILES // 2]
                victim = next(f for f in reversed(files) if f not in preferred)
                files.remove(victim)
            tmp = route.TEMP_PREFIX + secrets.token_hex(8)
            fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600, dir_fd=directory)
            try:
                with os.fdopen(fd, "w", encoding="utf-8") as out:
                    json.dump(dict(session=sid, files=files[:MAX_FILES], overflow=overflow), out)
                os.replace(tmp, name, src_dir_fd=directory, dst_dir_fd=directory)
            finally:
                route._remove(directory, tmp)
        return files, overflow
    finally:
        os.close(directory)


def current(rel):
    """Read only complete local rule files. Other Markdown stays a reference."""
    fd = os.open(ROOT, os.O_RDONLY | os.O_DIRECTORY)
    try:
        for part in Path(rel).parts[:-1]:
            child = os.open(part, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=fd)
            os.close(fd)
            fd = child
            for marker in (".git", ".cypress"):
                try:
                    os.stat(marker, dir_fd=fd, follow_symlinks=False)
                except FileNotFoundError:
                    continue
                raise ValueError("nested checkout")
        leaf = os.open(Path(rel).name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=fd)
        with os.fdopen(leaf, "rb") as src:
            info = os.fstat(leaf)
            if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
                raise ValueError("unsafe file")
            if instruction(rel) and info.st_size <= LIMIT:
                body = src.read(LIMIT + 1)
                if len(body) <= LIMIT:
                    return body.decode()
    finally:
        os.close(fd)
    return ""


def recovery(data):
    try:
        composer = module("composer", GRAPH / "agent_compose.py")
        role = composer.effective(str(GRAPH), "orchestrator")
    except Exception:
        return (RECOVER + "\nRole unavailable. Pause orchestration and repair composition using "
                + COMPOSE + " --inspect. Then recompose the agents and restart.")
    try:
        style = (ROOT / STYLE).read_text(encoding="utf-8")
        settings = json.loads((HERE / "settings.json").read_text(encoding="utf-8"))
        fresh = (isinstance(settings, dict) and settings.get("outputStyle") == "orchestrator"
                 and style.partition("\n---\n")[2].strip("\n") == role["text"])
    except (OSError, ValueError):
        fresh = False
    source = STYLE if fresh else (
        "Output style stale, missing or unselected. Use " + COMPOSE + " --text. "
        "Check outputStyle, refresh with install.sh claude-code --recompose-agents and restart.")
    lines = [RECOVER, source, "Role sources: " + role["base"] + " → "
             + ", ".join(entry[0] for entry in role["entries"])]
    bodies = []
    adaptation = role["adaptation"]
    if adaptation:
        lines.append("Local role rule: " + adaptation["path"] + " (use " + COMPOSE + " --text if absent below)")
        bodies.append((None, None, role["parts"][-1]))
    try:
        files, overflow = history(data)
    except Exception:
        files, overflow = [], True
    if not files:
        lines.append("No usable read history. Reconstruct the active file set from the summary and task.")
    if overflow:
        lines.append("Incomplete history. Recover older references before continuing.")
    if files:
        lines.append("Recent session references, newest first. Before the next edit, dispatch or review, "
                     "read applicable files missing from context. Only apply rules in their own scope.")
    for rel in files:
        if adaptation and rel == adaptation["path"]:
            continue
        try:
            body = current(rel)
            if body and rel.startswith("docs/graph/method/"):
                meta, _ = composer.parse(body, rel)
                if composer.is_adaptation_candidate(meta):
                    continue  # role-only delivery, including other roles
        except Exception:
            lines.append("Unavailable or unsafe: " + rel)
            continue
        if body:
            bodies.append((len(lines), rel, body))
        lines.append("- " + rel)
    # Reserve room for every reference. Include only whole sections/files.
    room = LIMIT - len("\n".join(lines).encode())
    included = []
    for index, rel, body in bodies:
        chunk = "\n\n" + ("Current file " + rel + "\n" if rel else "") + body
        if len(chunk.encode()) <= room:
            included.append(chunk)
            room -= len(chunk.encode())
            if index is not None:
                lines[index] = ""
    return "\n".join(filter(None, lines)) + "".join(included)


def main():
    data = json.loads(sys.stdin.buffer.read(2_000_000))
    if (data.get("agent_id") is not None or data.get("agent_type") not in (None, "", "orchestrator")
            or Path(os.environ["CLAUDE_PROJECT_DIR"]).resolve() != ROOT):
        return
    event = data["hook_event_name"]
    if event == "PreCompact":
        print(SUMMARY)
    elif event in ("PostToolUse", "InstructionsLoaded"):
        path = observed(data)
        if path:
            history(data, path)
    elif event == "SessionStart":
        if data.get("source") == "clear":
            history(data)
        elif data.get("source") == "compact":
            text = recovery(data)
            if len(text.encode()) > LIMIT:
                text = RECOVER + "\nOversized recovery list. Recheck all sources with " + COMPOSE + " --inspect."
            print(json.dumps({"hookSpecificOutput": {"hookEventName": event, "additionalContext": text}}))


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"compact-hook: recovery incomplete ({type(exc).__name__})", file=sys.stderr)
