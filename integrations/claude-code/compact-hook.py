#!/usr/bin/env python3
"""Claude main-session recovery. Keep file references, never prompts or transcripts.

The route ledger records suggestions and is correctly reset at compaction.
This separate, disposable record follows file references across those resets.
"""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import secrets
import shlex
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
MAX_COMMAND = 8192
MAX_SOURCE = 1024 * 1024  # larger documents remain explicit reopen requests
SUMMARY = (
    "Preserve the user's current request, decisions, exceptions and authorization limits. "
    "Keep the active tier, protocol and step, spec, plan and brief paths and revisions, increment, open holds, "
    "spawn IDs, work lanes, handbacks, outstanding checks and review verdicts with revisions. "
    "Name any additional instructions, section selectors and Markdown files still needed, "
    "including those read through shell commands. Preserve unresolved questions as open."
)
RECOVER = (
    "CYPRESS recovery after compaction. Before acting, confirm the active request, permissions, "
    "tier and protocol. If the orchestrator instructions are missing, read the current role below. "
    "Reopen applicable files listed below or in the summary, including scoped rules. "
    "For gaps, rerun graph-lint.py --plan on the original task and read the required nodes. "
    "Recheck the active plan and brief, required sources, holds, handbacks and evidence against "
    "their approved revisions. Reconcile changes before resuming. "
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


def authority(path):
    """Instructions can share a plan or brief name but never take its slot."""
    if instruction(path):
        return None
    file = Path(path)
    if "briefs" in file.parts or file.name in ("brief.md", "active-brief.md"):
        return "brief"
    if file.name in ("grill.md", "plan.md", "active-plan.md"):
        return "plan"
    return None


def recent(files, *, claude):
    if len(files) <= MAX_FILES:
        return files
    preferred = [f for f in files if instruction(f)][:MAX_FILES // 2]
    if claude:
        for kind in ("plan", "brief"):
            preferred += [f for f in files if authority(f) == kind][:1]
    keep = set(list(dict.fromkeys(preferred + files))[:MAX_FILES])
    return [f for f in files if f in keep]


def relative(name, cwd):
    """Keep lexical components for the descriptor walk. Never resolve a tool path."""
    if not isinstance(name, str) or name.endswith("/"):
        return None
    path = Path(cwd) / name
    # macOS may report /var/... for a project installed under /private/var/...
    for root in (ROOT, Path(os.environ["CLAUDE_PROJECT_DIR"])):
        if path.is_relative_to(root):
            rel = path.relative_to(root).as_posix()
            return rel if allowed(rel) else None
    return None


def operands(words):
    """Literal reader arguments only. Patterns, counts and scripts are never paths."""
    program, *args = words
    program = re.sub(r"^/(?:usr/)?bin/", "", program)
    if program in ("timeout", "gtimeout") and len(args) > 1 and re.fullmatch(r"\d+[smh]?", args[0]):
        program = re.sub(r"^/(?:usr/)?bin/", "", args[1])
        args = args[2:]
    if program in ("cat", "nl"):
        flags = r"-[benstuvAET]+" if program == "cat" else r"-b[ant]"
        if args and re.fullmatch(flags, args[0]):
            args.pop(0)
    elif program in ("head", "tail"):
        if args[:1] == ["-n"]:
            args.pop(0)
            if not args or not re.fullmatch(r"[+]?[1-9]\d*", args.pop(0)):
                return None
        elif args and re.fullmatch(r"-(?:n\+?)?[1-9]\d*", args[0]):
            args.pop(0)
    elif program == "sed" and args[:1] == ["-n"]:
        args.pop(0)
        if args[:1] == ["-e"]:
            args.pop(0)
        if not args or not all(re.fullmatch(r"[1-9]\d*(?:,(?:[1-9]\d*|\$))?p", span.strip())
                               for span in args.pop(0).split(";")):
            return None
    elif program in ("rg", "grep"):
        flags = r"-[niwFHE]+" if program == "grep" else r"-[niwFH]+"
        while args and args[0].startswith("-") and args[0] not in ("--", "-e"):
            option = args.pop(0)
            if option in ("-A", "-B", "-C"):
                if not args or not args.pop(0).isdigit():
                    return None
            elif not re.fullmatch(flags + r"|--line-number|--fixed-strings|-[ABC]\d+", option):
                return None
        if args[:1] in (["--"], ["-e"]):
            args.pop(0)
        if not args:
            return None
        args.pop(0)  # the search expression, even when it names a real file
    else:
        return None
    if args[:1] == ["--"]:
        args.pop(0)
    return None if any(a.startswith("-") for a in args) else args


def shell_paths(data, cwd):
    """Observe a small literal grammar on completed local Bash events, never run it."""
    inputs = data.get("tool_input")
    command = inputs.get("command") if isinstance(inputs, dict) else None
    if (not isinstance(command, str) or len(command) > MAX_COMMAND or re.search(r"[\x00-\x08\x0b-\x1f]", command)
            or inputs.get("run_in_background") or data.get("tool_target_is_remote", False) is not False):
        return []
    response = data.get("tool_response")
    if not isinstance(response, (dict, str, type(None))):
        return []
    for fields in (data, response if isinstance(response, dict) else {}):
        if (any(fields.get(k) for k in ("interrupted", "is_error", "isError", "error", "stderr",
                                        "backgroundTaskId", "timed_out", "timedOut", "cancelled"))
                or fields.get("status") in ("error", "failed", "cancelled", "interrupted")
                or fields.get("success", True) is not True
                or any(fields.get(k, 0) not in (0, "0") for k in ("exitCode", "exit_code", "returncode", "exit_status"))):
            return []
    # Keep quoted separators inside their argument. Reject substitutions,
    # redirects, comments, unknown commands and partial parses as a unit.
    command = command.strip(" \n\t")
    paths = []
    start = 0
    piped = False
    conditional = False
    for match in re.finditer(r"""'[^'\n]*'|"[^"\n]*"|&&|[;&|<>()#\n'"\\$`]|$""", command):
        op = match.group()
        if len(op) >= 2 and op[0] in "'\"":
            if op[0] == '"' and any(c in op for c in "$`\\"):
                return []
            continue
        if op not in ("", "&&", "|", ";", "\n"):
            return []
        # A successful final AND-list reached each reader. An earlier one
        # can short-circuit silently and have its status hidden by the next list.
        if op == "&&":
            conditional = True
        elif conditional and op in (";", "\n"):
            return []
        words = shlex.split(command[start:match.start()])
        start = match.end()
        if not words:
            return []
        if words[0] == "cd" and not piped and op == "&&" and len(words) == 2:
            target = Path(words[1])
            # Claude's hook cwd follows a `cd`: it may already name the target.
            if target.is_absolute() or Path(cwd).parts[-len(target.parts):] != target.parts:
                cwd = Path(cwd) / target
            continue
        names = operands(words)
        if names is None or (piped and names) or (not piped and not names):
            return []
        paths.extend(rel for name in names if (rel := relative(name, cwd)))
        piped = op == "|"
    return paths


def observed(data):
    cwd = data.get("cwd") or ROOT
    if data["hook_event_name"] == "InstructionsLoaded":
        if data.get("memory_type") not in ("Local", "Project") or data.get("load_reason") not in (
                "nested_traversal", "path_glob_match", "include"):
            return []
        name = data.get("file_path")
    else:
        inputs = data.get("tool_input") or {}
        if data.get("tool_name") == "Read":
            name = inputs.get("file_path")
        elif data.get("tool_name") == "Bash":
            return shell_paths(data, cwd)
        elif data.get("tool_name") == "Skill":
            skill = inputs.get("skill")
            if not isinstance(skill, str) or not re.fullmatch(r"[\w-]+", skill):
                return []
            name = str(ROOT / ".claude/skills" / skill / "SKILL.md")
        else:
            return []
    rel = relative(name, cwd)
    return [rel] if rel else []


def history(data, path=None):
    """Keep the shared Codex single-path API and record format."""
    files, overflow, _ = references(data, {path: None} if path else {}, claude=False)
    return files, overflow


def references(data, updates=None, *, claude=True, truncated=False):
    """Merge a whole tool event under one lock in the route hook's safe directory."""
    import fcntl
    route = module("route", HERE / "route-hook.py")
    sid = data.get("session_id")
    if not route.valid_session_id(sid) or route.ROOT.resolve() != ROOT:
        raise ValueError("unscoped session")
    try:
        directory = route.open_session_dir(create=bool(updates))
    except route.LedgerUnusable:
        # A concurrent first Read can win exclusive creation of .gitignore.
        # Retry without creating anything. The same safety checks still apply.
        if not updates:
            raise
        directory = route.open_session_dir(create=False)
        if directory is None:
            raise
    if directory is None:
        return [], False, {}
    name = "compact." + sid + ".reads"
    try:
        fcntl.flock(directory, fcntl.LOCK_EX)
        if not updates and data.get("source") == "clear":
            route._remove(directory, name)
            return [], False, {}
        files, overflow, revisions = [], False, {}
        try:
            fd = os.open(name, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW, dir_fd=directory)
        except FileNotFoundError:
            if updates:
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
                    revisions = record.get("revisions", {})
                    if (record["session"] != sid or not isinstance(files, list)
                            or len(files) > MAX_FILES or not all(map(allowed, files))
                            or len(files) != len(set(files))
                            or not isinstance(revisions, dict) or not revisions.keys() <= set(files)
                            or not all(re.fullmatch(r"[a-f0-9]{64}", digest) for digest in revisions.values())
                            or type(overflow) is not bool or time.time() - info.st_mtime > route.LEDGER_TTL):
                        raise ValueError("expired or invalid record")
                except (KeyError, TypeError, ValueError, RecursionError):
                    if not updates:
                        raise
                    files, overflow, revisions = [], True, {}
        if updates:
            overflow |= truncated
            files = list(updates) + [f for f in files if f not in updates]
            if len(files) > MAX_FILES:
                # A burst of ordinary document reads must not evict the rules
                # governing them. Keep at least half the slots for recent rules.
                overflow = True
                files = recent(files, claude=claude)
            revisions.update(updates)
            revisions = {f: revisions[f] for f in files if revisions.get(f)}
            record = dict(session=sid, files=files, overflow=overflow)
            if revisions:
                record["revisions"] = revisions
            tmp = route.TEMP_PREFIX + secrets.token_hex(8)
            fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600, dir_fd=directory)
            try:
                with os.fdopen(fd, "w", encoding="utf-8") as out:
                    json.dump(record, out)
                os.replace(tmp, name, src_dir_fd=directory, dst_dir_fd=directory)
            finally:
                route._remove(directory, tmp)
        return files, overflow, revisions
    finally:
        os.close(directory)


def current(rel):
    """Fingerprint and examine the same bounded, local revision."""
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
            if info.st_size > MAX_SOURCE:
                return None, b""
            body = src.read(info.st_size + 1)
            if len(body) != info.st_size or os.fstat(leaf).st_mtime_ns != info.st_mtime_ns:
                raise ValueError("changed during read")
            return hashlib.sha256(body).hexdigest(), body
    finally:
        os.close(fd)


def declared(raw):
    """Look for explicit project-relative reading lists outside fenced code."""
    fenced = False
    in_list = False
    for line in raw.decode().splitlines():
        if line.lstrip().startswith(("```", "~~~")):
            fenced = not fenced
            in_list = False
        if fenced:
            continue
        if in_list and line.lstrip().startswith(("- ", "* ")):
            names = line.lstrip()[2:]
        else:
            label, sep, names = line.partition(":")
            in_list = False
            if not sep or label.strip(" -*").lower() not in (
                    "required reads", "required files", "required context", "required sources",
                    "read first", "read", "plan", "spec", "brief", "rules"):
                continue
            in_list = not names.strip(" *")
        for name in names.split(","):
            rel = name.strip(" `*")
            if allowed(rel):
                yield rel


def source_lines(sources, files):
    """These leads are separate from observed reads. Never inject their bodies."""
    if not sources:
        return []
    lines = ["Check sources named by the recent plan or brief in scope (current SHA-256 prefixes)."]
    for rel in sources:
        if len(lines) + len(files) > MAX_FILES:
            lines.append("Reopen the plan and brief for further sources.")
            break
        try:
            digest, _ = current(rel)
        except (OSError, ValueError):
            lines.append("A declared source is unavailable or unsafe. Check the original list.")
            continue
        lines.append("- " + rel + (" @ " + digest[:12] if digest else " (revision unverified, reopen)"))
    return lines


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
        files, overflow, revisions = references(data)
    except Exception:
        files, overflow, revisions = [], True, {}
    if not files:
        lines.append("No usable read history. Reconstruct the active file set from the summary and task.")
    if overflow:
        lines.append("Incomplete history. Recover older references before continuing.")
    if files:
        lines.append("Recent session references, newest first. Before the next edit, dispatch or review, "
                     "read applicable files missing from context. Only apply rules in their own scope.")
    seen = set()
    sources = {}
    for rel in files:
        if adaptation and rel == adaptation["path"]:
            continue
        try:
            kind = authority(rel)
            latest = kind and kind not in seen
            if latest:
                seen.add(kind)
            digest, raw = current(rel)
            body = raw.decode() if instruction(rel) and len(raw) <= LIMIT else ""
            if latest:
                for path in declared(raw):
                    if path not in files:
                        sources[path] = None
                        if len(sources) > MAX_FILES:
                            break
            if body and rel.startswith("docs/graph/method/"):
                meta, _ = composer.parse(body, rel)
                if composer.is_adaptation_candidate(meta):
                    continue  # role-only delivery, including other roles
        except Exception:
            lines.append("Unavailable or unsafe: " + rel)
            continue
        label = rel
        if not digest or rel not in revisions:
            label += " (revision unverified, reopen)"
        elif revisions[rel] != digest:
            label += f" (Changed since observation: {revisions[rel][:12]} → {digest[:12]})"
        if body:
            bodies.append((len(lines), label, body))
        lines.append("- " + label)
    lines.extend(source_lines(sources, files))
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
        # Bound disk reads even for a long command with repeated operands.
        paths = list(dict.fromkeys(reversed(observed(data))))
        updates = {}
        for path in recent(paths, claude=True):
            try:
                digest, _ = current(path)
            except (OSError, ValueError):
                if data.get("tool_name") == "Bash":
                    continue  # never persist an unverified shell operand
                digest = None  # still report unavailable direct reads
            updates[path] = digest
        if updates:
            references(data, updates, truncated=len(paths) > MAX_FILES)
    elif event == "SessionStart":
        if data.get("source") == "clear":
            references(data)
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
