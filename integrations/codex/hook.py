#!/usr/bin/env python3
"""Adapt Codex SessionStart and UserPromptSubmit to the local CYPRESS graph."""

import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import selectors
import shlex
import signal
import stat
import subprocess
import sys
import time

sys.dont_write_bytecode = True
# Keep the path on the plant side when the adapter and its siblings are links.
HERE = Path(__file__).absolute().parent
ROOT = HERE.parent.resolve()
GRAPH = ROOT / "docs" / "graph"
SOURCES = ("startup", "resume", "clear", "compact", "fork")
STDIN_LIMIT = 128 * 1024
PROMPT_LIMIT = 32 * 1024
PLAN_LIMIT = 256 * 1024
ROLE_LIMIT = 64 * 1024
KERNEL_LIMIT = 8_200
STAMP_LIMIT = 64 * 1024
ROUTE_LIMIT = 8 * 1024
STATUS_TIMEOUT = 4
COMPOSE_TIMEOUT = 4
ROUTE_TIMEOUT = 12
RECOVERY_NODES = 8
RECOVERY_FILES = 16
READ_LIMIT = 128 * 1024
COMMAND_LIMIT = 2048
HISTORY_TIMEOUT = 2
ROLE_HEADER = "CYPRESS role context: orchestrator (current effective prompt)."
DISPATCH = (
    "For CYPRESS delegation in Codex, set `agent_type` to the registered role name. "
    "Its profile supplies the effective role instructions, so leave `--charter` "
    "unset and send only the brief from `docs/graph/brief.py`. If the role is unavailable, follow "
    "`delegation.harness-registration` and record any emulation with `--emulated`. "
    "Start each worker in a fresh context with `fork_turns: \"none\"` when available "
    "or `fork_context: false` on tools that expose that field. Keep the parent charter, "
    "status and recovery context in this thread.\n\n"
    "In the brief, bound the task, tool and path grants, owner-authorized actions, "
    "and any delegation allowlist and depth. Name the evidence and artifacts the worker "
    "owes, and require its HANDBACK on completion, failure or reaching the authority "
    "boundary. Keep the spawn ID with the returned handback.\n\n"
    "Use `brief.py --kind` to select the work's model class and effort. Resolve "
    "`opus` as authoring, `sonnet` as investigation, and `haiku` as investigation "
    "at low effort using the table under `## Codex` in `docs/graph/models.md`. Pass the resolved "
    "selector as `model` and the selected effort as `reasoning_effort` when the "
    "spawn tool supports them. For `inherit` or a missing or unfilled Codex entry, "
    "leave `model` unset and record the reason in the routing evidence. Surface an "
    "unresolved selector or a required setting the host cannot express before dispatch."
)
COMPOSE = "python3 docs/graph/agent_compose.py --role orchestrator"
ROLE_UNAVAILABLE = (
    "CYPRESS orchestrator context unavailable. Before orchestrating, run "
    f"`{COMPOSE} --inspect` and resolve any composition errors, then load "
    f"`{COMPOSE} --text`."
)
RECOVERY = (
    "CYPRESS recovery after compaction. Recover the active request and authorization "
    "limits from the conversation summary. Confirm the current tier and protocol step, "
    "reopen applicable AGENTS.md files and required graph nodes, and check the active "
    "spec and grill.md for open decisions, holds and revision-bound evidence. "
    "Use `python3 docs/graph/brief.py --log` to reconcile dispatches and handbacks "
    "before spawning. Re-run `docs/graph/graph-lint.py --plan` on the active task "
    "if work still depends on missing context."
)


def warn(message):
    print(f"codex-hook: {message}", file=sys.stderr)


def sibling(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}-hook.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def local_cwd(directory):
    """Refuse execution from another plant, including a nested checkout."""
    if not directory.is_dir() or not directory.is_relative_to(ROOT):
        return False
    while directory != ROOT:
        if os.path.lexists(directory / ".git") or (directory / ".cypress").is_dir():
            return False
        directory = directory.parent
    return True


def read_command(script, args, limit, timeout):
    """Read bounded UTF-8 output without passing through child diagnostics."""
    if not script.is_file():
        return ""
    deadline = time.monotonic() + timeout
    try:
        with subprocess.Popen(
            [sys.executable, "-I", "-B", "-S", str(script), *args],
            cwd=ROOT, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL, start_new_session=True,
        ) as child, selectors.DefaultSelector() as selector:
            data = bytearray()
            try:
                selector.register(child.stdout, selectors.EVENT_READ)
                while len(data) <= limit:
                    remaining = deadline - time.monotonic()
                    if remaining <= 0 or not selector.select(remaining):
                        break
                    chunk = os.read(child.stdout.fileno(), min(8192, limit + 1 - len(data)))
                    if not chunk:
                        if child.wait(timeout=max(0, deadline - time.monotonic())) == 0:
                            return data.decode("utf-8").strip()
                        return ""
                    data.extend(chunk)
            finally:
                # Descendants may inherit the pipe while a graph tool is running.
                if child.returncode is None:
                    try:
                        os.killpg(child.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
    except (OSError, ValueError, subprocess.SubprocessError):
        pass
    return ""


def context_ok(text, limit):
    return len(text.encode("utf-8")) <= limit and all(
        char in "\n\t" or char.isprintable() for char in text
    )


def read_bounded_file(path, limit, *, follow_symlinks=False):
    """Read whole, small regular files, including intentional kernel links."""
    flags = os.O_RDONLY | os.O_NONBLOCK
    if not follow_symlinks:
        flags |= os.O_NOFOLLOW
    try:
        with os.fdopen(os.open(path, flags), "rb") as stream:
            info = os.fstat(stream.fileno())
            if stat.S_ISREG(info.st_mode) and info.st_size <= limit:
                body = stream.read(limit + 1)
                if len(body) <= limit:
                    return body
    except OSError:
        pass
    return b""


def kernel_context():
    stamp = ROOT / ".cypress" / "seed.json"
    if stamp.parent.is_symlink():
        return ""
    try:
        record = json.loads(read_bounded_file(stamp, STAMP_LIMIT))
    except (ValueError, RecursionError):
        return ""
    if not isinstance(record, dict) or record.get("kernel_mode") != "compose":
        return ""
    try:
        kernel = read_bounded_file(HERE / "cypress-kernel.md", KERNEL_LIMIT,
                                   follow_symlinks=True).decode("utf-8")
    except UnicodeError:
        kernel = ""
    if kernel.strip() and context_ok(kernel, KERNEL_LIMIT):
        return "CYPRESS kernel (compose mode)\n\n" + kernel
    warn("compose kernel unavailable")
    return ""


def role_context():
    text = read_command(
        GRAPH / "agent_compose.py",
        ("--role", "orchestrator", "--text", "--graph", str(GRAPH)),
        ROLE_LIMIT, COMPOSE_TIMEOUT,
    )
    if text and context_ok(text, ROLE_LIMIT):
        return f"{ROLE_HEADER}\n{DISPATCH}\n\n{text}"
    return ROLE_UNAVAILABLE


def status_context():
    """Project only the register's counts and the anchor's comparison state."""
    status = sibling("status")
    text = read_command(
        ROOT / status.CANDIDATES[0], ("--summary", "--json", "--root", "docs/graph"),
        8192, STATUS_TIMEOUT,
    )
    counts = ""
    if text:
        try:
            statuses = json.loads(text)["counts"]
            debt = {key: statuses.get(key, 0) for key in ("open", "hotfix", "deferred")}
            if all(type(n) is int and 0 <= n <= 1_000_000_000 for n in debt.values()):
                counts = "Status register: " + ", ".join(f"{n} {key}" for key, n in debt.items()) + "."
        except (ValueError, KeyError, TypeError, AttributeError, RecursionError):
            pass
    anchor = read_command(ROOT / status.ANCHOR_CANDIDATES[0], ("--compare",), 4096,
                          min(status.ANCHOR_TIMEOUT, STATUS_TIMEOUT))
    if anchor.startswith("Code anchor: code changed since the last canonize."):
        comparison = (
            "Code anchor: inspect changed or unverified paths with "
            "`python3 docs/graph/code-anchor.py --compare`."
        )
    elif anchor.startswith("Code anchor: no code changed since the last canonize"):
        comparison = "Code anchor: no code changed since the last canonize."
    elif anchor.startswith("Code anchor: not recorded"):
        comparison = "Code anchor: not recorded. Facts about code in the graph are unverified."
    else:
        comparison = status.ANCHOR_NOT_CHECKED
    return "\n".join(filter(None, (counts, comparison)))


def reset(route, session_id, source):
    try:
        route.reset_ledger(session_id, source)
    except (OSError, route.LedgerUnusable):
        warn("session ledger reset failed")


def before_compact_reset(route, session_id):
    """Reuse a few validated graph IDs as hints for the immediate continuation."""
    if route.LINT is None:
        return ""
    try:
        fd = route.open_session_dir(create=False)
        if fd is None:
            return ""
        try:
            ledger = route.read_ledger(fd, session_id, time.time())
        finally:
            os.close(fd)
    except (OSError, route.LedgerUnusable):
        return ""
    if not ledger or not ledger["surfaced"]:
        return ""
    ids = ledger["surfaced"]
    hint = "Earlier route suggestions to check for relevance: " + ", ".join(ids[:RECOVERY_NODES])
    return hint + (" (partial list)." if len(ids) > RECOVERY_NODES else ".")


def is_reference(compact, path):
    return compact.allowed(path) and (
        path.startswith("docs/graph/") or Path(path).name == "AGENTS.md" or path == "grill.md"
    )


def local_document(path, read=False):
    """Check a plant-relative reference without crossing symlinks or checkouts."""
    fd = os.open(ROOT, os.O_RDONLY | os.O_DIRECTORY)
    try:
        parts = Path(path).parts
        for part in parts[:-1]:
            subdir = os.open(part, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=fd)
            os.close(fd)
            fd = subdir
            for marker in (".git", ".cypress"):
                try:
                    os.stat(marker, dir_fd=fd, follow_symlinks=False)
                except FileNotFoundError:
                    continue
                return None
        leaf = os.open(parts[-1], os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=fd)
        with os.fdopen(leaf, "rb") as stream:
            info = os.fstat(leaf)
            if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
                return None
            if not read:
                return ""
            if info.st_size <= READ_LIMIT:
                raw = stream.read(READ_LIMIT + 1)
                if len(raw) <= READ_LIMIT:
                    return raw.decode("utf-8")
    except (OSError, ValueError):
        pass
    finally:
        os.close(fd)
    return None


def read_selection(program, options):
    """Return a line slice for a deliberately small, literal Bash read grammar."""
    if program == "cat" and not options:
        return slice(None)
    if program in ("head", "tail"):
        if not options:
            count = 10
        elif len(options) == 2 and options[0] == "-n" and re.fullmatch(r"[1-9][0-9]{0,4}", options[1]):
            count = int(options[1])
        else:
            return None
        return slice(None, count) if program == "head" else slice(-count, None)
    if program == "sed" and len(options) == 2 and options[0] == "-n":
        span = re.fullmatch(r"([1-9][0-9]{0,4})(?:,([1-9][0-9]{0,4}))?p", options[1])
        if span:
            first, last = span.groups()
            return slice(int(first) - 1, int(last or first))
    return None


def bash_reference(compact, data, cwd):
    if data.get("tool_name") != "Bash" or data.get("tool_target_is_remote", False) is not False:
        return None
    inputs = data.get("tool_input")
    command = inputs.get("command") if isinstance(inputs, dict) else None
    output = data.get("tool_response")
    if not isinstance(command, str) or not isinstance(output, str):
        return None
    if len(command) > COMMAND_LIMIT or "\n" in command or "\r" in command:
        return None
    try:
        words = shlex.split(command)
    except ValueError:
        return None
    if len(words) < 2:
        return None
    program, *options, name = words
    if options and options[-1] == "--":
        options.pop()
    selection = read_selection(program, options)
    if selection is None or name.startswith("-"):
        return None
    # Keep lexical components so the file check can refuse a symlink at any
    # level. relative_to only strips the validated plant prefix.
    path = cwd / name
    if not path.is_relative_to(ROOT):
        return None
    rel = path.relative_to(ROOT).as_posix()
    if not is_reference(compact, rel):
        return None
    body = local_document(rel, read=True)
    if body is None:
        return None
    # Current Codex passes model-facing text without a trusted exit status.
    # Require the selected contents to be visible before calling it a read.
    expected = "".join(body.splitlines(keepends=True)[selection]).strip()
    return rel if expected and output.strip() == expected else None


def history_timeout(_signal, _frame):
    raise TimeoutError("read history timed out")


def read_history(event, session_id, data, cwd):
    """Use the shared reference ledger under a Codex-specific session key."""
    previous = signal.signal(signal.SIGALRM, history_timeout)
    signal.setitimer(signal.ITIMER_REAL, HISTORY_TIMEOUT)
    try:
        compact = sibling("compact")
        key = "codex-" + hashlib.sha256(session_id.encode("ascii")).hexdigest()
        envelope = {"session_id": key}
        if event == "PostToolUse":
            ref = bash_reference(compact, data, cwd)
            if ref:
                compact.history(envelope, ref)
        elif event == "clear":
            compact.history({**envelope, "source": "clear"})
        else:
            # PreCompact checks the handoff ledger. Codex has no PreCompact
            # output field for summary instructions or model-visible context.
            files, overflow = compact.history(envelope)
            if event == "compact":
                valid = [path for path in files if is_reference(compact, path)
                         and local_document(path) is not None]
                incomplete = overflow or len(valid) != len(files) or len(valid) > RECOVERY_FILES
                return valid[:RECOVERY_FILES], incomplete
    except Exception:
        warn("recent read references unavailable")
        return [], True
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, previous)
    return [], False


def session_start(route, session_id, source):
    recovery = ""
    if source == "compact":
        files, incomplete = read_history(source, session_id, {}, ROOT)
        lines = [RECOVERY]
        if files:
            lines.append("Recent session reads. Reopen applicable files missing from context:")
            lines.extend("- " + path for path in files)
        if incomplete:
            lines.append("Read references are incomplete. Recover any missing files from the active task.")
        lines.append(before_compact_reset(route, session_id))
        recovery = "\n".join(filter(None, lines))
    elif source == "clear":
        read_history(source, session_id, {}, ROOT)
    reset(route, session_id, source)
    kernel = kernel_context()
    role = role_context()
    try:
        status = status_context()
    except Exception:  # The role and recovery still apply when status cannot load.
        warn("status unavailable")
        status = ""
    return "\n\n".join(filter(None, (recovery, kernel, role, status)))


def prompt_submit(route, session_id, prompt):
    if not isinstance(prompt, str):
        return ""
    prompt = prompt.strip()
    if not route.routed(prompt, None, None):
        return ""
    encoded = prompt.encode("utf-8")
    if len(encoded) > PROMPT_LIMIT or "\0" in prompt:
        return route.POINTER
    lint = GRAPH / "graph-lint.py"
    if route.LINT != lint:
        return route.NO_GRAPH

    # Share the plan contract, rendering and ledger. Capture the engine here
    # to enforce a byte budget and keep graph-engine errors out of hook output.
    output = read_command(lint, ("--plan-json=" + prompt,), PLAN_LIMIT,
                          min(route.ROUTER_TIMEOUT, ROUTE_TIMEOUT))
    try:
        plan = json.loads(output)
        if route.plan_problem(plan, hashlib.sha256(encoded).hexdigest()):
            return route.POINTER
        suggestion = route.suggest(plan)
        full = route.full_text(suggestion)
        if not context_ok(full, ROUTE_LIMIT):
            return route.POINTER
    except (ValueError, RecursionError):
        return route.POINTER

    try:
        text, note = route.inject_with_ledger(session_id, suggestion, full)
    except (OSError, route.LedgerUnusable):
        warn("session ledger unavailable; using full route")
        return full
    if note:
        warn("session ledger recovered")
    if not context_ok(text, ROUTE_LIMIT):
        reset(route, session_id, "route-overflow")
        return full
    return text


def main():
    if sys.argv[1:] in (["-h"], ["--help"]):
        print("usage: hook.py [-h | --help]\n\n"
              "Read a Codex hook event as JSON on stdin. Handles SessionStart, "
              "UserPromptSubmit, PostToolUse, and PreCompact.")
        return
    raw = sys.stdin.buffer.read(STDIN_LIMIT + 1)
    if not raw or len(raw) > STDIN_LIMIT:
        return
    envelope = raw.decode("utf-8")
    route = sibling("route")
    if route.nested_past_limit(envelope):
        return
    data = json.loads(envelope)
    if not isinstance(data, dict):
        return
    event = data.get("hook_event_name")
    source = data.get("source")
    if event == "SessionStart":
        if source not in SOURCES:
            return
    elif event == "PreCompact":
        if data.get("trigger") not in ("manual", "auto"):
            return
    elif event not in ("UserPromptSubmit", "PostToolUse"):
        return
    # The documented SessionStart is root-only. UserPromptSubmit supplies
    # these fields for subagents. A worker can share its parent's session id.
    if "agent_id" in data or "agent_type" in data:
        return
    session_id = data.get("session_id")
    value = data.get("cwd")
    if not route.valid_session_id(session_id) or not isinstance(value, str) or not Path(value).is_absolute():
        return
    cwd = Path(value).resolve(strict=True)
    process_cwd = Path.cwd()
    if not local_cwd(cwd) or not local_cwd(process_cwd) or (cwd != process_cwd and event != "PostToolUse"):
        return
    if HERE.name != ".codex" or HERE.resolve() != ROOT / ".codex" or GRAPH.resolve() != GRAPH:
        return
    os.chdir(ROOT)
    # The shared hook discovers its graph at load time. Pin both of its
    # entry points to this plant after validating the installed command's cwd.
    route.ROOT = ROOT
    lint = GRAPH / "graph-lint.py"
    route.LINT = lint if lint.is_file() and not lint.is_symlink() else None
    if event == "SessionStart":
        text = session_start(route, session_id, source)
    elif event == "UserPromptSubmit":
        text = prompt_submit(route, session_id, data.get("prompt"))
    else:
        read_history(event, session_id, data, cwd)
        return
    if text:
        route.emit(text, event)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, RecursionError):
        pass
    except Exception:
        warn("hook unavailable")
