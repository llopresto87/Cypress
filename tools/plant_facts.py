"""Pure edit shared by install and the graft audit. Only the seed loads this file."""

import re

KEYS = ("environment_class", "commit_attribution", "deliverable_language", "comment_language")
HEADER = re.compile(r"plant:[ \t]*(?:#.*)?$")
FIELD = re.compile(r"(?P<pad>[ \t]+)(?P<key>\w+):(?P<space>[ \t]*)(?P<value>.*)")


class _Ambiguous(ValueError):
    """The map cannot be edited without guessing. Leave the file as it is."""


def _front(text):
    """Split at complete fences only. Keep the body and original line endings."""
    lines = text.splitlines(keepends=True)
    if not lines or lines[0].rstrip("\r\n") != "---":
        return [], text
    for i, line in enumerate(lines[1:], 1):
        if line.rstrip("\r\n") == "---":
            return lines[:i+1], "".join(lines[i+1:])
    raise _Ambiguous("unclosed index frontmatter")


def _block(front):
    """Only direct children of the one top-level plant map can supply facts.
    Every other line is the plant's: it is read past and never rewritten."""
    starts = [i for i, line in enumerate(front) if line.startswith("plant:")]
    if not starts:
        return None, {}
    start = starts[0]
    if len(starts) != 1 or not HEADER.fullmatch(front[start].rstrip("\r\n")):
        raise _Ambiguous("expected one plant: block with indented facts")
    fields = {}
    indent = None
    for i in range(start+1, len(front)):
        line = front[i].rstrip("\r\n")
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if line[0] not in " \t":
            if indent is None and line.startswith("-") and line.rstrip() != "---":
                raise _Ambiguous("plant: is a list")
            break
        if indent is None:
            indent = line[:len(line) - len(line.lstrip())]
            if line.lstrip().startswith("-"):
                raise _Ambiguous("plant: is a list")
        m = FIELD.fullmatch(line)
        if not m or m["pad"] != indent:
            continue
        key = m["key"]
        if key in fields:
            if key in KEYS:
                raise _Ambiguous(f"duplicate plant fact {key}")
            continue
        value = re.split(r"(?:^|[ \t]+)#", m["value"], maxsplit=1)[0].rstrip()
        fields[key] = (i, m, value)
    return start, fields


def _children(front, i, pad):
    """The lines that continue the field at line i: a list, a folded value or a
    nested map. Return the index of the last one, or i when there is none."""
    last = i
    scalar = front[i].partition(":")[2].lstrip().startswith(("|", ">"))
    for j in range(i+1, len(front) - 1):  # the closing fence is never a child
        line = front[j].rstrip("\r\n")
        body = line.lstrip(" \t")
        depth = len(line) - len(body)
        # "#" is text inside a block scalar and a comment anywhere else.
        if not body or body.startswith("#") and not (scalar and depth > len(pad)):
            continue
        if depth > len(pad) or depth == len(pad) and (body == "-" or body.startswith("- ")):
            last = j
            continue
        break
    return last


def fill(text, template, values):
    """Return the index with only missing fields or requested placeholders filled.
    A map too ambiguous to edit comes back unchanged, with the reason logged."""
    try:
        return _fill(text, template, values)
    except _Ambiguous as why:
        return text, [f"  plant facts not written: {why}. docs/graph/index.md is left "
                      f"as it is; keep one plant: block with one line per fact and re-run"], []


def _fill(text, template, values):
    front, body = _front(text)
    nl = "\r\n" if "\r\n" in text else "\n"
    if not front:
        front = ["---" + nl, "---" + nl]
        if not body.startswith(("\n", "\r")):
            body = nl + body
    start, fields = _block(front)
    if start is None:
        if not any(line.startswith("grown:") for line in front):
            front.insert(1, "grown: false" + nl)
        front.insert(-1, "plant:" + nl)
    defaults = _block(_front(template)[0])[1]
    log = ["  plant: block was missing — created it in docs/graph/index.md"] if start is None else []
    unset = []
    for pos, key in enumerate(KEYS):
        start, fields = _block(front)
        if key not in fields:
            prev = max([start] + [_children(front, fields[k][0], fields[k][1]["pad"])
                                  for k in KEYS[:pos] if k in fields])
            indent = next(iter(fields.values()))[1]["pad"] if fields else "  "
            if not fields:  # keep the depth the plant's other entries use
                for line in front[start+1:-1]:
                    body = line.lstrip(" \t")
                    if body.strip() and not body.startswith("#"):
                        indent = line[:len(line) - len(body)] or indent
                        break
            front.insert(prev + 1, f"{indent}{key}: {defaults[key][2]}{nl}")
            _, fields = _block(front)
        i, m, current = fields[key]
        want = values.get(key, "")
        nested = _children(front, i, m["pad"]) != i
        placeholder = (not nested and not current
                       or current.startswith("<") and current.endswith(">"))
        if nested and not placeholder:
            current = current or "a nested value"
        if want and placeholder:
            if len(want.splitlines(keepends=True)) != 1 or "\n" in want or "\r" in want:
                raise ValueError(f"expected a single line for {key}")
            a = m.start("value")
            tail = front[i][a+len(current):]
            if tail.startswith("#"):
                tail = " " + tail
            front[i] = front[i][:a] + ("" if m["space"] else " ") + want + tail
            log.append(f"  plant fact {key} set to {want}")
        elif want:
            log.append(f"  plant fact {key} already declared as {current}; "
                       f"--{key.replace('_', '-')} ignored")
        elif placeholder:
            unset.append(key)
    return "".join(front) + body, log, unset


def only_filled(before, after, template):
    """Replay the edit from the backup. Preserve every pre-existing declaration.
    Raises ValueError for an ambiguous map."""
    _, fields = _block(_front(after)[0])
    values = {k: fields[k][2] for k in KEYS if k in fields}
    return before != after and fill(before, template, values)[0] == after
