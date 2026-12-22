#!/usr/bin/env python3
"""Reject model-selected volatile destinations before the tool runs.

Shared by the file, patch and shell adapters. Never execute, expand a
command substitution, log the payload or redirect into a different file.
This policy inspects tool inputs. It cannot mediate the system calls made
inside arbitrary programs. A build may still use its own temporary files.
"""
import json
import os
import re
import shlex
import sys

ROOTS = ("/tmp", "/private/tmp", "/var/tmp", "/private/var/tmp",
         "/var/folders", "/private/var/folders", "/dev/shm", "/run/user")
REFUSAL = ("CYPRESS blocked a volatile write. A restart can erase that work. "
           "Save it in the project at its intended path and record progress in "
           "docs/graph/plans/sessions/. For disposable scratch use a project-local "
           "ignored directory such as ./tmp/, never /tmp or $TMPDIR.")
PATCH = re.compile(r"^\*\*\* (?:Add File|Update File|Delete File|Move to): (.+)$", re.M)
TEMP_VAR = re.compile(r"\$(?:\{)?(?:TMPDIR|TEMP|TMP)\b")
VARIABLE = re.compile(r"\$(?:\{(\w+)\}|(\w+))")
# Also catch literal paths inside a quoted shell/interpreter program.
LITERAL = re.compile(r"""(?:^|[\s:=({\[,;<>'"`|&])((?:/|~/?|\.\.?/)[^\s'"`;,()|&<>]*)""")
READ = {"cat", "ls", "wc", "head", "tail", "less", "more", "stat", "du",
        "file", "grep", "egrep", "fgrep", "diff", "cmp", "readlink", "realpath",
        "echo", "printf", "pwd", "test", "[", "[[", "type", "which", "basename",
        "dirname", "md5sum", "sha256sum", "shasum"}
FILES = {"Write", "Edit", "NotebookEdit", "MultiEdit"}
# A quoted, non-expanding cat heredoc written directly to a file is data.
# Keep the header (and its redirect) in the command stream.
DATA = re.compile(r"""^(cat[ \t]+<<(['"])(\w+)\2[ \t]*>{1,2}[ \t]*[\w./-]+[ \t]*)\n.*?^\3$""", re.M | re.S)


def volatile(value, cwd):
    if not value or "\0" in value or TEMP_VAR.search(value):
        return True
    path = os.path.join(cwd, os.path.expanduser(value))
    # File tools can normalize '..' before resolving links. A shell normally
    # follows the links first. Test both orders, including nonexistent leaves.
    for p in (os.path.normpath(path), os.path.realpath(path),
              os.path.realpath(os.path.normpath(path))):
        p = "/" + p.lstrip("/").casefold()
        if any(p == root or p.startswith(root + "/") for root in ROOTS):
            return True
    return False


def program(text, cwd):
    """Literal destinations inside opaque commands. False positives are possible."""
    return TEMP_VAR.search(text) or re.search(r"\b(?:tempfile\.|mktemp\b)", text) or any(
        volatile(m[1], cwd) for m in LITERAL.finditer(text))


def git_read(args):
    """Recognize inspection commands, including a repository under a temp root.
    Allow only known read options. Git accepts abbreviated option names.
    Redirections are checked separately, before this classification.
    """
    while args:
        if args[0] == "-C" and len(args) > 1:
            args = args[2:]
        elif args[0] in ("--no-pager", "--no-optional-locks"):
            args = args[1:]
        else:
            break
    if not args or args[0] not in ("status", "diff", "show", "log", "ls-files", "ls-tree"):
        return False
    for arg in args[1:]:
        if arg == "--":
            break
        if arg.startswith("-") and not re.fullmatch(
                r"-(?:[sbpuazrltv]+|n?\d+|U\d+)|--(?:short|branch|porcelain(?:=v[12])?|"
                r"untracked-files(?:=all|=normal|=no)?|no-index|name-only|name-status|stat|"
                r"cached|staged|check|quiet|exit-code|no-color|no-ext-diff|no-textconv|"
                r"oneline|patch|no-patch|all|pretty(?:=.*)?|format=.*|max-count=\d+)", arg):
            return False
    return True


def shell(command, cwd):
    values = {"PWD": cwd, "HOME": os.path.expanduser("~")}
    command = DATA.sub(r"\1", command)
    lex = shlex.shlex(command, posix=True, punctuation_chars=";&|()<>\n")
    lex.whitespace = " \t\r"
    lex.whitespace_split = True
    lex.commenters = ""
    # Newline is a command separator, even when adjacent to redirections.
    words = []
    try:
        for token in lex:
            if re.fullmatch(r"[;&|()<>\n]+", token):
                words.extend(re.findall(r">[>|&!]*|<+|[;&|()\n]", token))
            else:
                words.append(token)
    except ValueError:
        return bool(program(command, cwd))

    args = []
    output = False
    for word in [*words, ";"]:
        if output:
            if word.isdigit() or word == "-":  # file descriptor duplication
                output = False
                continue
            if volatile(VARIABLE.sub(lambda m: values.get(m[1] or m[2], m[0]), word).lstrip("!"), cwd):
                return True
            output = False
            continue
        if word.startswith(">"):
            output = True
            continue
        if word not in (";", "&", "|", "(", ")", "\n"):
            args.append(VARIABLE.sub(lambda m: values.get(m[1] or m[2], m[0]), word))
            continue
        if not args:
            continue
        part, args = args, []
        while part and re.match(r"^\w+=", part[0]):
            key, val = part.pop(0).split("=", 1)
            values[key] = val
            if key in ("TMPDIR", "TMP", "TEMP") and volatile(val, cwd):
                return True
        if not part:
            continue
        name = os.path.basename(part[0])
        rest = part[1:]
        if name in ("cd", "pushd") and rest:
            cwd = values["PWD"] = os.path.join(cwd, os.path.expanduser(rest[-1]))
            continue
        simple = not any("`" in x or "$(" in x for x in part)
        if simple and name == "git" and git_read(rest):
            continue
        if simple and name in READ:
            if name in ("printf", "echo") and word == "|" and program(" ".join(rest), cwd):
                return True  # piped text can become the destination of xargs or a shell
            continue
        if simple and name == "rg" and not any(a.startswith("--pre") for a in rest):
            continue
        if simple and name == "sed" and rest[:1] == ["-n"] and len(rest) > 1 and re.fullmatch(
                r"\d+(?:,(?:\d+|\$))?p", rest[1]):
            continue
        if simple and name in ("cp", "mv") and len(rest) >= 2 and not rest[-2].startswith("-") and all(
                re.fullmatch("-[Rrpav]+", a) for a in rest[:-2]):
            # Allow recovering an existing file into durable storage.
            rest = rest[-1:]
        if name == "mktemp":
            paths = [a for a in rest if a and not a.startswith("-")]
            if not paths or "-t" in rest or not ("/" in paths[0] or "-p" in rest):
                return True
        if volatile(cwd, cwd):
            return True
        for arg in rest:
            value = re.sub(r"^(?:--?[\w-]+=|\w+=|-[a-zA-Z]*[foOC](?=/))", "", arg)
            if value and (volatile(value, cwd) or program(value, cwd)):
                return True
        if name != "mktemp" and program(part[0], cwd):
            return True
    return False


def deny(event):
    tool, args = event["tool_name"], event["tool_input"]
    cwd = args.get("workdir") or args.get("cwd") or event.get("cwd") or os.getcwd()
    if not os.path.isabs(cwd):
        cwd = os.path.join(event.get("cwd") or os.getcwd(), cwd)
    if tool in FILES:
        paths = [args[k] for k in ("file_path", "notebook_path", "path") if k in args]
        return not paths or any(volatile(p, cwd) for p in paths)
    if tool == "apply_patch":
        paths = PATCH.findall(args["command"])
        return not paths or any(volatile(p.strip(), cwd) for p in paths)
    if tool == "Bash":
        return shell(args["command"], cwd)
    return False


if __name__ == "__main__":
    try:
        if deny(json.load(sys.stdin)):
            print(REFUSAL, file=sys.stderr)
            sys.exit(2)
    except Exception:
        print("CYPRESS could not check the project write destination. Fix the tool input or guard.", file=sys.stderr)
        sys.exit(2)
