#!/usr/bin/env python3
"""status-hook.py — a SessionStart hook that surfaces the plant's lifecycle
status register and its code anchor ONCE per session, and resets the session
ledger that its sibling route-hook.py keeps. The sibling runs on every prompt:
this one runs when a session starts and injects the output of
`status-register.py --summary` — how many items are open / hotfix / deferred
and the oldest of them — so standing debt is in front of the model before it
plans, deterministically, without a line in any brief or a step the model must
remember. It ends the injection with what `code-anchor.py --compare` prints:
whether the code moved since the last canonize recorded the anchor, so the
model knows which facts about code to check (SPEC-0003, 7.32.0). No prompt
and no pre-tool hook runs the anchor; this is its one run per session.

Installed to `.claude/status-hook.py` and wired in `.claude/settings.json`
under hooks.SessionStart. The host passes `{"session_id", "hook_event_name",
"source"}` on stdin; whatever `additionalContext` this returns is injected as a
prepended message. As a SessionStart hook it is not recorded to reach a
subagent's turn (docs/graph/method/delegation-briefs.md, delegation.briefs), so a
bounded worker reads one node's frontmatter when it needs one item's status.
Prime Agent's `status-extension.ts` runs the same file from
`.prime/agent/hooks/` on its session events with the argv envelope
(`--session-id=`, `--source=`, `--depth=`, one element each; any argument that
begins `--` selects it, and stdin is not read). A child session (`--depth`
above 0) gets nothing and its parent's ledger is not reset.

`--role-context=orchestrator` is Prime Agent's opt-in to its role prompt: the
envelope run then leads its context with the orchestrator's effective prompt as
docs/graph/agent_compose.py composes it (charter, always_loads nodes, the plant's
role adaptation), so a Prime parent session carries what Claude Code's output
style and opencode's primary agent carry. It is delivered only for a session
whose `--depth=0` was reported: a missing depth is an unknown identity, named in
the context and never read as the orchestrator. A composition that fails is named
in the context with its repair, the status lines still follow, and the session
is not reported adapted. Without the option the output is what it always was.

The reset runs on every source (startup, resume, clear, compact, fork, and
anything else), because each one can leave the model without context the
ledger says it was shown. The ledger has one owner: `reset_ledger` is loaded
from the sibling route-hook.py, and this file carries no copy of its path
rule or session-id pattern (SPEC-0003).

It never blocks: a missing register, a missing graph, a timeout, or a broken
register degrades to silence, and a reset that cannot run, stdin nested past
route-hook.py's STDIN_NESTING_MAX, or an argv element outside the envelope costs one stderr
line. The anchor fails toward inclusion
instead: an absent, failing, silent or slow `code-anchor.py` gives the
not-checked line, and no stderr line. Exit 0 always. Context injection REQUIRES
JSON on stdout — plain text is not injected by Copilot.
"""

import importlib.util
import json
import re
import subprocess
import sys
from pathlib import Path

# Each lists the one path the installer writes (the CANDIDATES rule in route-hook.py).
CANDIDATES = (Path("docs") / "graph" / "status-register.py",)
ANCHOR_CANDIDATES = (Path("docs") / "graph" / "code-anchor.py",)
ANCHOR_TIMEOUT = 5                                # s; the hook's wait for code-anchor.py (SPEC-0003 §6)
ANCHOR_NOT_CHECKED = ("Code anchor: not checked this session (the comparison did not run). "
                      "Facts about code in the graph are unverified.")
ARGV_OPTIONS = ("session-id", "source", "depth", "role-context")
ROLE_CONTEXTS = ("orchestrator",)                 # the roles an envelope may ask for
COMPOSER_CANDIDATES = (Path("docs") / "graph" / "agent_compose.py",)
CHILD_DEPTH = re.compile(r"^0*[1-9][0-9]*$")      # a decimal integer above 0, as in route-hook.py


# --- canonical plant-root boundary ---
def _is_plant_root(p) -> bool:
    """True where an upward walk must stop, that directory INCLUDED.

    Unbounded, these walks ascend seven or eight levels from both the cwd and
    the script's own directory and take the first artifact they find. A plant
    checked out inside another checkout therefore used the ANCESTOR's — a file
    the plant does not own, chosen by directory nesting. Reproduced from a git
    repo at `outer/sub/child` with no roster of its own: `agent-lint.py --route`
    returned the ancestor repository's agent at HIGH confidence, score 36, and
    `--lint` printed OK over that foreign roster.

    Callers test their candidate BEFORE calling this, so a plant whose artifact
    sits at its own repo root is still found; only the step BEYOND the root is
    denied.
    """
    return (p / ".git").exists() or (p / ".cypress").is_dir()
# --- end canonical plant-root boundary ---


def find_tool(candidates):
    # Resolve the installation directory. A linked file points into the seed.
    # After the normal seven candidates, only probe known installation
    # ancestors. A closer checkout ends both searches, even from a deep cwd.
    here = Path(__file__).absolute().parent.resolve()
    for start in (Path.cwd(), here):
        for depth, p in enumerate((start, *start.parents)):
            if depth < 7 or p in here.parents:
                for rel in candidates:
                    if (p / rel).is_file():
                        return p / rel, p
            if _is_plant_root(p):
                return None, Path.cwd()
    return None, Path.cwd()


def find_register():
    return find_tool(CANDIDATES)


def emit(text: str, event: str) -> None:
    if not text:
        return
    print(json.dumps({
        "hookSpecificOutput": {
            "hookEventName": event or "SessionStart",
            "additionalContext": text,
        }
    }))


_ROUTE_HOOK = []


def load_route_hook():
    """The sibling route-hook.py as a module, loaded once. It owns the ledger
    and the stdin nesting limit; any failure to load it raises."""
    if not _ROUTE_HOOK:
        sibling = Path(__file__).absolute().with_name("route-hook.py")
        spec = importlib.util.spec_from_file_location("cypress_route_hook", sibling)
        if spec is None or spec.loader is None:
            raise ImportError(f"cannot load {sibling.name}")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        _ROUTE_HOOK.append(module)
    return _ROUTE_HOOK[0]


def reset_session_ledger(data: dict) -> None:
    """Reset this session's ledger through the sibling route-hook.py, its one
    owner. Any failure, the sibling missing included, is one stderr line and
    leaves the summary to run. That line carries the sibling's LedgerUnusable
    message, which is safe as it is, and only the type name of anything else,
    whose text can hold a file name and so the raw session id."""
    route_hook = None
    try:
        route_hook = load_route_hook()
        route_hook.reset_ledger(data.get("session_id"), data.get("source"))
    except Exception as e:                        # noqa: BLE001 — a reset never blocks the session
        safe = route_hook is not None and isinstance(e, getattr(route_hook, "LedgerUnusable", ()))
        why = f"{type(e).__name__}: {e}" if safe else type(e).__name__
        print(f"status-hook: session ledger not reset ({why})", file=sys.stderr)


def status_summary() -> str:
    """The register's summary line, or "" when there is none: a missing or
    broken register is silence."""
    register, root = find_register()
    if register is None:
        return ""
    try:
        out = subprocess.run(
            [sys.executable, "-S", str(register), "--summary", "--root", str(root / "docs" / "graph")],
            capture_output=True, text=True, timeout=15, cwd=str(root),
        )
    except Exception:                             # noqa: BLE001 — a broken register is silence,
        return ""                                 # output that does not decode included
    summary = (out.stdout or "").strip()
    if out.returncode not in (0, 1) or not summary:
        return ""
    return ("Status register (lifecycle debt in this plant, read from frontmatter; "
            "use these counts as settled): " + summary)


def code_anchor() -> str:
    """What `code-anchor.py --compare` prints, run from the plant root; the
    not-checked line when the tool is absent, exits non-zero, prints nothing,
    runs past ANCHOR_TIMEOUT or prints what does not decode. Never empty and
    never a stderr line: a comparison that did not run is said, not hidden."""
    tool, root = find_tool(ANCHOR_CANDIDATES)
    if tool is None:
        return ANCHOR_NOT_CHECKED
    try:
        out = subprocess.run(
            [sys.executable, "-S", str(tool), "--compare"],
            capture_output=True, text=True, timeout=ANCHOR_TIMEOUT, cwd=str(root),
        )
    except Exception:                             # noqa: BLE001: every failure is the not-checked line
        return ANCHOR_NOT_CHECKED
    line = (out.stdout or "").strip()
    if out.returncode != 0 or not line:
        return ANCHOR_NOT_CHECKED
    return line


# The argv envelope's `--role-context=` and `--depth=`, set by read_envelope's
# argv path alone: a stdin envelope never reaches it, so no stdin key opts in.
ROLE_REQUEST = {}


def role_context() -> str:
    """The effective prompt of the role the argv envelope asked for, led by one
    header line; "" when it asked for none. Only a session reported at depth 0 is
    the orchestrator: an unknown depth is named, not assumed. A composer that is
    missing or fails is named with its repair, and never raises."""
    role = ROLE_REQUEST.get("role")
    if not role:
        return ""
    if not re.fullmatch(r"0+", ROLE_REQUEST.get("depth") or ""):
        return (f"Role context: not delivered. This session did not report depth 0, so it is not "
                f"treated as the {role}; its role prompt is whatever the host loaded.")
    tool, root = find_tool(COMPOSER_CANDIDATES)
    repair = (f"Run python3 docs/graph/agent_compose.py --role {role} --inspect, repair what it names, "
              f"then start a new session.")
    if tool is None:
        return (f"Role context: unavailable. docs/graph/agent_compose.py is missing, so the {role} prompt "
                f"was not composed and this session is not adapted. Re-run install.sh prime-agent, "
                f"then start a new session.")
    try:
        sys.dont_write_bytecode = True            # the composer writes nothing into the plant's graph
        spec = importlib.util.spec_from_file_location("cypress_agent_compose", tool)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        text = module.effective_text(str(root / "docs" / "graph"), role)
    except Exception as e:                        # noqa: BLE001 — a failed composition is named, never fatal
        why = " ".join(str(e).split())[:400] if hasattr(e, "args") and type(e).__name__ in (
            "ComposeError", "RoleError") else type(e).__name__
        return (f"Role context: unavailable. The {role} prompt could not be composed ({why}); this "
                f"session is not adapted and a base-only prompt would miss what the plant bound to it. {repair}")
    return (f"CYPRESS role context: {role}. This is the effective prompt for this session, composed by "
            f"docs/graph/agent_compose.py from the charter, its always_loads nodes and the plant's role "
            f"adaptation; it replaces any earlier copy in this conversation.\n\n{text}")


def read_envelope():
    """The session start as a stdin-shaped dict (`session_id`, `source`,
    `hook_event_name`), or None when nothing at all is owed: a child session,
    or an argv element outside the envelope (one stderr line naming it)."""
    args = sys.argv[1:]
    if any(a.startswith("--") for a in args):     # the argv envelope; stdin is not read
        options = {}
        for arg in args:
            name, eq, value = arg.partition("=")
            if not (eq and name.startswith("--") and name[2:] in ARGV_OPTIONS):
                print(f"status-hook: option {name[:64]} is outside the argv envelope; "
                      f"nothing injected", file=sys.stderr)
                return None
            options[name[2:]] = value
        if CHILD_DEPTH.fullmatch(options.get("depth", "")):
            return None
        if options.get("role-context", ROLE_CONTEXTS[0]) not in ROLE_CONTEXTS:
            print(f"status-hook: --role-context names a role outside {ROLE_CONTEXTS}; nothing injected",
                  file=sys.stderr)
            return None
        envelope = {key: options[opt] for key, opt in (("session_id", "session-id"), ("source", "source"))
                    if opt in options}
        if "role-context" in options:
            ROLE_REQUEST.update(role=options["role-context"], depth=options.get("depth"))
        return envelope
    try:
        route_hook = load_route_hook()
    except Exception:                             # noqa: BLE001 — the reset names it; the parser guards alone
        route_hook = None
    nested = False
    try:
        if route_hook is not None:                # the sibling's count, on any Python
            data = route_hook.read_stdin(sys.stdin)
            nested = data is route_hook.NESTED
        else:
            data = json.load(sys.stdin)
    except RecursionError:                        # a parser that still raises it: the second guard
        nested = True
    except Exception:                             # noqa: BLE001 — not JSON, empty stdin included: silent
        data = {}
    if nested:                                    # nested past the limit: no session to reset
        print("status-hook: stdin nested past the nesting limit; no reset", file=sys.stderr)
        data = {}
    return data if isinstance(data, dict) else {}


def main() -> int:
    data = read_envelope()
    if data is None:
        return 0
    event = data.get("hook_event_name") or data.get("hookEventName") or "SessionStart"
    reset_session_ledger(data)
    parts = [p for p in (role_context(), status_summary(), code_anchor()) if p]
    emit("\n".join(parts), event)
    return 0


if __name__ == "__main__":
    sys.exit(main())
