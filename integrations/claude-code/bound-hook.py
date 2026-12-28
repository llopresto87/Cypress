#!/usr/bin/env python3
"""bound-hook.py — a PreToolUse hook on the Bash tool that enforces bounded
execution.

Installed to `.claude/bound-hook.py` and wired in `.claude/settings.json`
under hooks.PreToolUse with `"matcher": "Bash"`, this runs before every
shell call. The host passes `{"tool_name": "...", "tool_input": {"command":
"..."}}` on stdin. A command that is blocking-prone — service control,
process signalling, package managers, installers, builds, followers — and
carries neither an explicit bound nor a detached launch is refused: the
reason and both accepted forms go to stderr and the hook exits 2, which
blocks the call and hands the model the reason.

This is a GUARD, so unlike the context-injecting hooks it is wired without
`|| true`: a hook that cannot block is not a guard. The failure model has
two halves. Inside the script every failure path exits 0: a call that is not
Bash, has no command or arrives as unparseable stdin is allowed with nothing on
stderr, and an internal error writes one line, so a bug here degrades to no
guard and can never brick a session by blocking everything. A script that is
missing is the wiring's case, not the script's: the settings command tests
that the file exists and, when it does not, allows the call with one stderr
line, because `python3 <missing>` exits 2 and would block every Bash call.
`install.sh <host> --check` reports the missing script (SPEC-0001
CHECK_REPORTS_A_MISSING_BLOCKING_HOOK_SCRIPT).

Exit 0 = allow (also: not Bash, no command, unparseable stdin, internal
error). Exit 2 = block, reason on stderr.
"""

import json
import re
import sys

# ---------------------------------------------------------------------------
# Blocking-prone commands. Each entry is
#   (name, match, exempt, boundable)
#     match      regex tried at a command-word position, already past any path
#                prefix — so `./install.sh` is tested as `install.sh`
#     exempt     regex tried on the whole command from that position; when it
#                matches, this occurrence is not a hit at all (the flag that
#                makes the command non-blocking is already there)
#     boundable  True when a bound or a detached launch makes the call
#                acceptable. False for the pattern-killers: their hazard is
#                signalling the wrong process — including the shell issuing
#                the kill — and no bound repairs that.
# Extending this list is a one-line change.
# ---------------------------------------------------------------------------
BLOCKING_PRONE = [
    # service control: waits on the unit manager, which waits on the unit
    ("systemctl", r"systemctl\b",
     r"systemctl\b(?:\s+--?\S+)*\s+(?:status|show|is-active|is-enabled|is-failed|is-system-running|cat|list-\S+|get-default|show-environment)\b",
     True),
    ("service", r"service\s", r"service\s+\S+\s+status\b", True),
    # log followers: by construction they never return
    ("journalctl -f", r"journalctl\b[^;|&]*(?:-f\b|--follow\b)", None, True),
    ("tail -f", r"tail\b[^;|&]*(?:-[fF]\b|--follow\b)", None, True),
    # pattern killers: the pattern can match the shell issuing the kill
    ("pkill", r"pkill\b", None, False),
    ("killall", r"killall\b", None, False),
    # signalling is by recorded pid or by a literal pid; a pattern is not a pid
    ("kill -", r"kill\s+-",
     r"kill\s+-\S+\s+(?:\d+|\$\(\s*cat\s+[^)]*pid[^)]*\)|`\s*cat\s+[^`]*pid[^`]*`)",
     False),
    # privilege escalation prompts for a password and then waits forever
    ("sudo", r"sudo\b", r"sudo\s+-n\b", True),
    # package managers: network, locks, and interactive confirmations
    ("apt", r"apt(?:-get)?(?![\w-])", None, True),   # not apt-cache / apt-mark / apt-key
    ("pacman", r"pacman\b", None, True),
    ("yay", r"yay\b", None, True),
    # an abbreviated subcommand, a module invocation or a drop-in for the same
    # tool is the same operation: npm i, python -m pip, uv pip, pnpm, yarn, bun
    ("pip install", r"(?:pip3?|(?:python[\d.]*|py)\s+-m\s+pip3?|uv\s+pip)\s+install\b", None, True),
    ("npm install", r"(?:(?:npm|pnpm|bun)\s+(?:install\b|i(?![\w-])|add(?![\w-]))|yarn\s+(?:install|add)\b)", None, True),
    ("npm ci", r"npm\s+(?:ci|ic|clean-install)\b", None, True),
    # containers: an attached run or an interactive exec holds the terminal
    ("docker run", r"(?:docker|podman|nerdctl)\s+(?:container\s+)?run\b",
     r"(?:docker|podman|nerdctl)\s+(?:container\s+)?run\b[^;|&]*\s(?:-d\b|--detach\b)", True),
    ("docker exec -it", r"(?:docker|podman|nerdctl)\s+(?:container\s+)?exec\b"
     r"(?:[^;|&]*-(?:it|ti)\b|(?=[^;|&]*\s(?:-i|--interactive)\b)(?=[^;|&]*\s(?:-t|--tty)\b))", None, True),
    # remote shells: without BatchMode they can sit on a prompt
    ("ssh", r"ssh\s", r"ssh\b[^;|&]*-o\s*BatchMode=yes", True),
    # installers and builds: unbounded by nature, and the ones most often left
    # to hang because "it usually finishes"
    ("install.sh", r"install\.sh\b", None, True),
    ("make", r"g?make\b", r"g?make\b[^;|&]*\s(?:-n|--dry-run|--just-print|-q|--question)\b", True),
    ("cargo build", r"cargo\s+(?:build|b)\b", None, True),
    ("cmake --build", r"cmake\s+--build\b", None, True),
    # a pipe into a shell runs whatever arrived: the installer case in disguise
    ("pipe to shell", r"(?:bash|sh|zsh|dash)(?:\s+-\S+)*\s*$", None, True),
]

# Split jobs on shell operators, keeping redirects (2>&1, &>log) intact.
# Grouping also starts command words, but keep e.g. $(cat job.pid) visible
# to the enclosing command's exemption.
# `>|` is a redirect that overrides noclobber, not a pipe.
SEPARATOR = re.compile(r"\|\||&&|\|&|[;\n]|(?<!>)\||(?<![<>])&(?!>)|\Z")
GROUP = re.compile(r"\$\(|[(){}`]")

# Words that stand in front of the real command without being it. `timeout`
# is one of them, and seeing it here is what marks the position as bounded.
PREFIX_WORD = re.compile(
    r"""(?:
        [A-Za-z_][A-Za-z0-9_]*=(?:"[^"]*"|'[^']*'|\S*)          # VAR=value
      | timeout(?:\s+--preserve-status)?
               (?:\s+-k\s*[0-9.]+[smhd]?)?
               (?:\s+-s\s*\S+)?\s+[0-9.]+[smhd]?                # timeout [-k N] N
      | nice(?:\s+-n\s*-?\d+)?
      | ionice(?:\s+-c\s*\d+)?
      | sudo(?:\s+-n)?
      | env | command | exec | setsid | nohup | time | bash | sh
      | then | else | do
    )(?=\s)""",
    re.X,
)

PATH_PREFIX = re.compile(r"(?:[A-Za-z0-9_.~${}+-]*/)+")

# Detached launch: hangup escaped, backgrounded, output durable, pid recorded.
REDIRECT = re.compile(r">[>|]?\s*(?![&\s|])[^\s;|&]+")
PID_OPTION = re.compile(r"--pid(?:file)?\b|\bpid[-_]?file\b")
PID_RECORDED = re.compile(r"\$!\s*>[>|]?\s*[^\s;|&]+")


# `bash -c "..."`, `sh -c '...'` and `eval "..."` run their payload: the payload
# is inspected in place of the wrapper, so a bound on the wrapper still counts.
# The wrapper may follow a launcher this guard does not parse (`flock`,
# `xargs`, `find -exec`); `run.sh -c` is that script's own option.
WRAPPER = re.compile(
    r"""(?<![\w.-])(?:(?:bash|sh|zsh|dash)\s+(?:-[A-Za-z]+\s+)*-c\s+|eval\s+)"""
)
PRINTER = re.compile(r"\s*(?:echo|printf)\b")
QUOTED = re.compile(r'"(?:[^"\\]|\\.)*"|\'[^\']*\'')


HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1[^\n]*\n")


def masked(cmd):
    """The command with every quoted string and every heredoc body blanked to
    spaces, same length, so separators and patterns are read only in the
    command text; a heredoc body is data the command reads."""
    out, pos = [], 0
    for m in HEREDOC.finditer(cmd):
        if m.start() < pos:
            continue
        end = re.compile(rf"^[ \t]*{re.escape(m.group(2))}[ \t]*$", re.M).search(cmd, m.end())
        stop = end.start() if end else len(cmd)
        out += [cmd[pos:m.end()], re.sub(r"[^\n]", " ", cmd[m.end():stop])]
        pos = stop
    cmd = "".join(out) + cmd[pos:]
    return QUOTED.sub(lambda m: " " * len(m.group(0)), cmd)


def segments(cmd):
    """Keep the original spelling beside each masked command and its terminator."""
    text = masked(cmd).replace("\\\n", "  ")
    start = 0
    for end in SEPARATOR.finditer(text):
        visible = text[start:end.start()]
        if visible.strip() and not visible.lstrip().startswith("#"):
            yield cmd[start:end.start()], visible, end.group()
        start = end.end()


def command_positions(cmd, detached):
    """Walk prefixes within this step. Only a launcher can use its log and pid."""
    starts = [0] + [m.end() for m in GROUP.finditer(cmd)]
    for start in starts:
        pos, bounded = start, False
        while True:
            while pos < len(cmd) and cmd[pos].isspace():
                pos += 1
            yield start, pos, bounded
            path = PATH_PREFIX.match(cmd, pos)
            if path:
                yield start, path.end(), bounded
            m = PREFIX_WORD.match(cmd, pos)
            if not m:
                break
            word = m.group().split()[0]
            if word == "timeout" or (detached and word in ("setsid", "nohup")):
                bounded = True
            pos = m.end()


def logged_jobs(steps):
    """Match a pid write to the latest background job, even across a foreground step."""
    recorded = set()
    pending = None
    for i, (step, _, end) in enumerate(steps):
        if pending is None and end != "&":
            continue
        # Quoted filenames count as words. Redirects inside quoted data do not.
        words = QUOTED.sub(lambda m: "$!" if m.group() == '"$!"' else "_", step)
        if pending is not None and PID_RECORDED.search(words):
            recorded.add(pending)
            pending = None
        if end == "&":
            # A new job replaces $! even if it has no log of its own.
            pending = None
            if REDIRECT.search(words):
                if PID_OPTION.search(words):
                    recorded.add(i)
                else:
                    pending = i
    return recorded


def wrapper_body(step, pos):
    wrapper = WRAPPER.match(step, pos)
    quoted = QUOTED.match(step, wrapper.end()) if wrapper else None
    if not quoted:
        return None
    body = quoted.group()[1:-1]
    if quoted.group()[0] == '"':
        body = re.sub(r"\\(.)", r"\1", body)
    return body


def encloses(text, start, pos):
    """Whether the group opening at `start` is still open at `pos`."""
    if not start:
        return True
    level = 0
    for char in text[start:pos]:
        level += (char in "({") - (char in ")}")
        if level < 0:
            return False
    return text[start - 1] in "({"


def first_hit(cmd, inherited=False, depth=0):
    """Return the first unexcused (command, name, boundable) in source order."""
    steps = list(segments(cmd))
    recorded = logged_jobs(steps)
    piped = False
    for i, (step, text, end) in enumerate(steps):
        positions = list(command_positions(text, i in recorded))
        for start, pos, bounded in positions:
            covered = inherited or bounded
            # A shell runs the entire quoted script under its own bound.
            # Flattening it would lose that bound at the first separator.
            body = wrapper_body(step, pos) if depth < 5 else None
            if body is not None:
                hit = first_hit(body, covered, depth + 1)
                if hit:
                    return hit
                continue
            tail = text[pos:]
            for name, match, exempt, boundable in BLOCKING_PRONE:
                if boundable and covered:
                    continue
                if name == "pipe to shell" and not piped:
                    continue
                if not re.match(match, tail) or (exempt and re.match(exempt, tail)):
                    continue
                group = GROUP.search(text, pos)
                segment = step[start:group.start() if group else None]
                return segment.strip(), name, boundable
        # Wrappers that are not at a command position above.
        if depth < 5 and not PRINTER.match(text):
            seen = {pos for _, pos, _ in positions}
            for wrapper in WRAPPER.finditer(text):
                at = wrapper.start()
                body = None if at in seen else wrapper_body(step, at)
                if body is None:
                    continue
                covered = inherited or any(
                    bounded for start, pos, bounded in positions
                    if pos <= at and encloses(text, start, at))
                hit = first_hit(body, covered, depth + 1)
                if hit:
                    return hit
        piped = end in ("|", "|&")
    return None


def reason(seg, name, boundable):
    tag = re.sub(r"[^A-Za-z0-9]+", "-", name).strip("-") or "job"
    lines = [
        "[bound-hook] BLOCKED: `%s` is blocking-prone (%s) and carries no bound."
        % (seg, name),
        "Every foreground command carries an explicit bound; work that may exceed it "
        "is launched detached, logged and pid-recorded. Use one of these two forms:",
        "  (a) bounded:  timeout 30 %s" % seg,
        "  (b) detached: setsid nohup %s > %s.log 2>&1 & echo $! > %s.pid"
        % (seg, tag, tag),
    ]
    if not boundable:
        lines[1] = (
            "A process is stopped by its recorded pid or process group, never by a "
            "pattern that can match the shell issuing the kill. Use one of these forms:"
        )
        lines[2] = "  (a) by recorded pid:  kill -TERM $(cat %s.pid)" % tag
        lines[3] = "  (b) by literal pid:   kill -TERM <pid>   (after timeout 5 ...)"
    return "\n".join(lines)


def main():
    try:
        raw = sys.stdin.read()
    except Exception:
        return 0
    try:
        payload = json.loads(raw)
        if not isinstance(payload, dict):
            return 0
    except Exception:
        return 0
    if payload.get("tool_name") != "Bash":
        return 0
    cmd = (payload.get("tool_input") or {}).get("command")
    if not isinstance(cmd, str) or not cmd.strip():
        return 0
    hit = first_hit(cmd)
    if hit is None:
        return 0
    sys.stderr.write(reason(*hit) + "\n")
    return 2


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:  # a guard bug must never brick a session
        sys.stderr.write("[bound-hook] internal error, allowing: %s\n" % exc)
        sys.exit(0)
