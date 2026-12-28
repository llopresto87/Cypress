#!/usr/bin/env python3
"""The one composer of a role's effective instructions (SPEC-0001
ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES, ROLE_ADAPTATION_IS_COMPOSED_ONCE).

A role's system prompt is its charter, then each node its `always_loads:` names
under "## Always loaded: <id>" (frontmatter stripped, in the declared order),
then, when the plant bound one, the role's adaptation under
"## Plant adaptation of <agent id> (<node id>)". The prompt is the same bytes
on every spawn (a cache-friendly prefix). Claude Code's projection, opencode's
and Prime's `brief.py --charter` and status hook all call this module, so the
hosts cannot diverge in which nodes ride along or how a node is cut. The nodes
stay the only home: a composed file is generated, and `--check` compares it
with a fresh composition.

A role adaptation is a plant-owned `kind: method`, `origin: project` node in
docs/graph/method/ that carries the plant's behavioral delta for ONE existing
role (`_schema.md` "Role adaptations", rule 22):

    format: cypress.role-adaptation/1
    adapts: agent.implementer

A node is a CANDIDATE when `adapts` is present or `format` names the
`cypress.role-adaptation/` family. Every candidate needs both fields, the
supported format, an exact existing agent id, and none of the agent-only or
lifecycle fields; a malformed candidate is an error, never an ordinary method
and never an absent adaptation. Only `adapts`, spelled exactly, names the
target: any other key on a candidate is ordinary metadata that carries no
authority and is never read as a binding. A role has at most one adaptation,
and no `always_loads`, `requires` or `composes` may reach the node, so its one
activation path is this composition.

  python3 docs/graph/agent_compose.py --role implementer --inspect
  python3 docs/graph/agent_compose.py --role implementer --text

`--inspect` prints the resolved role, its base source, the ordered included
nodes, the adaptation (absent, bound or invalid) and the effective text; it
writes nothing. `--text` prints only the effective prompt body (the charter
body without frontmatter, then the composed sections), for a host that has no
agent type to carry it. Exit 0 composed; 1 an adaptation or a charter that
cannot be composed (named on stderr, nothing on stdout); 2 usage, or an
unknown or ambiguous role.

Library use: install.sh calls `node_bodies`, `sections`, `load_adaptations`
and `adaptation_parts`; brief.py and status-hook.py call `effective_text`.
Dependency-free like every tool here; it writes no bytecode.
"""

import argparse
import os
import re
import sys

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
# The reader sits beside this file in a plant (docs/graph/frontmatter.py) and in
# the seed's tools/; the seed's canonical copy is the fallback.
for _d in (os.path.join(os.path.dirname(_HERE), "templates", "knowledge-graph"), _HERE):
    if os.path.isfile(os.path.join(_d, "frontmatter.py")):
        sys.path.insert(0, _d)
from frontmatter import parse, FrontmatterError  # noqa: E402

GRAPH_DIRS = ("nodes", "protocols", "skills", "agents", "method")   # graph-lint's scan
ADAPTATION_HOME = "method"
ADAPTATION_FORMAT = "cypress.role-adaptation/1"
# The agent charter's own fields and the host capability fields: a role
# adaptation carries none of them, so its prose cannot change what the role may do.
PROHIBITED_FIELDS = ("name", "description", "tools", "model", "effort", "can_delegate",
                     "delegates_to", "max_spawn_depth", "routing_triggers", "always_loads",
                     "plant_knowledge", "permissions", "permissionMode", "disallowedTools",
                     "skills", "mcpServers", "hooks", "status")
# graph-lint.py carries this block byte for byte (seed-lint keeps them equal), so
# routing and composition recognise the same candidates.
# --- canonical role-adaptation candidate ---
ADAPTATION_FORMAT_FAMILY = "cypress.role-adaptation/"


def is_adaptation_candidate(meta) -> bool:
    """A node that writes `adapts` or the role-adaptation format family ANYWHERE
    among its top-level fields, even where a later duplicate won the value."""
    occ = getattr(meta, "occurrences", {})
    fmt = meta.get("format")
    fmts = [f for f in (fmt if isinstance(fmt, list) else [fmt]) if isinstance(f, str)]
    fmts += [raw for _ln, raw in occ.get("format", ())]
    return ("adapts" in meta or "adapts" in occ
            or any(ADAPTATION_FORMAT_FAMILY in f for f in fmts))
# --- end canonical role-adaptation candidate ---


class ComposeError(Exception):
    """A charter or an adaptation that cannot be composed; the message names it and why."""


class RoleError(ComposeError):
    """A role name that resolves to no charter or to several."""


def _display(sub, name):
    return f"docs/graph/{sub}/{name}"


def _listing(directory):
    return [n for n in sorted(os.listdir(directory))
            if n.endswith(".md") and not n.startswith("_") and n != "index.md"
            and os.path.isfile(os.path.join(directory, n))] if os.path.isdir(directory) else []


def load_records(graph):
    """(records, problems): every node under docs/graph/{nodes,protocols,skills,
    agents,method}/ as {path, dir, meta, body}, in graph-lint's scan order; and
    one problem line for each file that cannot be read but looks like a role
    adaptation (the rest are graph-lint's to report)."""
    records, problems = [], []
    for sub in GRAPH_DIRS:
        d = os.path.join(graph, sub)
        for name in _listing(d):
            f = os.path.join(d, name)
            text = open(f, encoding="utf-8", errors="replace").read()
            try:
                meta, body = parse(text, f)
            except FrontmatterError as e:
                # a key at the start of a line, as frontmatter writes it; prose
                # that names the format (graft.md, _schema.md) is not a candidate
                if re.search(rf"(?m)^(adapts:|format:\s*{re.escape(ADAPTATION_FORMAT_FAMILY)})", text):
                    problems.append(f"{_display(sub, name)}: looks like a role adaptation but its "
                                    f"frontmatter cannot be read ({e}); fix the frontmatter.")
                continue
            records.append({"path": _display(sub, name), "dir": sub, "meta": meta, "body": body})
    return records, problems


def _as_list(value):
    if value is None or value == "":
        return []
    return value if isinstance(value, list) else [value]


def _has_text(rendered):
    """True when the rendered adaptation holds a line that is neither blank, a
    heading nor an HTML comment. No length or suitability is judged."""
    body = re.sub(r"(?s)<!--.*?-->", "", rendered)
    return any(ln.strip() and not ln.lstrip().startswith("#") for ln in body.split("\n"))


IDENTITY_FIELDS = ("id", "kind", "origin", "format", "adapts", "name")


def _occ(record):
    return getattr(record["meta"], "occurrences", {})


def _claimed_ids(record):
    """Every id the record writes, not only the one that won: a repeated `id`
    must not let a record hide from the collision checks behind its last value."""
    ids = {raw.strip().strip("\"'") for _ln, raw in _occ(record).get("id", ())}
    if isinstance(record["meta"].get("id"), str):
        ids.add(record["meta"]["id"])
    return {i for i in ids if i}


def _written(record, key):
    return "; ".join(f"line {ln}: {raw or '(empty)'}" for ln, raw in _occ(record).get(key, ()))


def adaptations(records):
    """(by_target, errors). `by_target` maps an agent id to the one record that
    adapts it; `errors` is every finding over every candidate and every
    incoming reference, so one run names them all."""
    errors = []
    agents = {r["meta"].get("id"): r for r in records
              if r["dir"] == "agents" and r["meta"].get("kind") == "agent"
              and isinstance(r["meta"].get("id"), str)}
    known = ", ".join(sorted(agents)) or "none"
    cands = [r for r in records if is_adaptation_candidate(r["meta"])]
    by_target, ids = {}, {}
    for r in cands:
        meta, where = r["meta"], r["path"]
        bad = lambda why: errors.append(f"{where}: role adaptation: {why}")  # noqa: E731
        for key in IDENTITY_FIELDS:   # a repeated field would collapse to its last value
            if len(_occ(r).get(key, ())) > 1:
                bad(f"`{key}` is written {len(_occ(r)[key])} times ({_written(r, key)}); a binding "
                    f"field is written once, so keep the one you mean")
        nid = meta.get("id")
        if not isinstance(nid, str) or not nid:
            bad("no `id`")
        else:
            ids.setdefault(nid, []).append(where)
        if r["dir"] != ADAPTATION_HOME:
            bad(f"lives in docs/graph/{r['dir']}/; an adaptation is a node of docs/graph/{ADAPTATION_HOME}/")
        if meta.get("kind") != "method":
            bad(f"kind is {meta.get('kind')!r}; an adaptation is `kind: method`")
        if meta.get("origin") != "project":
            bad(f"origin is {meta.get('origin')!r}; an adaptation is plant-owned, `origin: project`")
        fmt = meta.get("format")
        if fmt != ADAPTATION_FORMAT:
            if fmt is None:
                near = sorted(k for k in meta if k.startswith("adapt") and k != "adapts")
                bad(f"has `adapts` but no `format: {ADAPTATION_FORMAT}`"
                    + (f" (the key {', '.join(near)} is not read as a binding)" if near else ""))
            elif isinstance(fmt, list):
                bad(f"format is a list ({', '.join(map(str, fmt))}); an adaptation's format is one "
                    f"value, `format: {ADAPTATION_FORMAT}`")
            elif isinstance(fmt, str) and fmt.startswith(ADAPTATION_FORMAT_FAMILY):
                bad(f"format {fmt!r} is not supported by this tool, which reads {ADAPTATION_FORMAT}; "
                    f"install the machinery that reads it or author {ADAPTATION_FORMAT}")
            else:
                bad(f"format {fmt!r} is not {ADAPTATION_FORMAT}")
        target = meta.get("adapts")
        if "adapts" not in meta:
            near = sorted(k for k in meta if k.startswith("adapt"))
            bad(f"has `format: {fmt}` but no `adapts: <agent id>`"
                + (f" (the key {', '.join(near)} is not read as a binding)" if near else ""))
        elif not isinstance(target, str) or not target.strip():
            bad("`adapts` is one agent id such as `agent.implementer`, not "
                + ("a list" if isinstance(target, list) and target else "empty"))
        elif target not in agents:
            holders = [o["path"] for o in records if target in _claimed_ids(o)]
            bad(f"`adapts: {target}` names no agent node; the agents are {known}"
                + (f" (the id is carried by {', '.join(holders)}, which is not a `kind: agent` "
                   f"charter in docs/graph/agents/)" if holders else ""))
        else:
            owners = [o for o in records if target in _claimed_ids(o)]
            if len(owners) != 1 or any(len(_occ(o).get(k, ())) > 1 for o in owners for k in ("id", "kind")):
                bad(f"`adapts: {target}` has {len(owners)} competing owners "
                    f"({', '.join(o['path'] for o in owners)}); exactly one `kind: agent` charter in "
                    f"docs/graph/agents/ may carry that id, so no name, file name or order decides it")
            else:
                by_target.setdefault(target, []).append(r)
        for key in PROHIBITED_FIELDS:
            if key in meta:
                bad(f"`{key}` is an agent or lifecycle field; an adaptation changes how a role works, "
                    f"never its tools, model, effort, delegation, identity or status")
        if _as_list(meta.get("requires")):
            bad("`requires` must be empty; an adaptation is delivered through its role, not loaded as expertise")
        if "composes" in meta:
            bad("`composes` is not allowed; an adaptation is never eager expertise")
        if not r["body"].strip():
            bad("the body is empty; the node carries the role's behavioral delta")
        elif not _has_text(composed(r["body"], [])[0]):
            bad("the body renders to no instruction: once `## Neighbours` and reference-only sections "
                "are cut, only headings, comments or blank lines remain, and a reference list is not an "
                "obligation; write the obligation as text outside them")
    for nid, files in ids.items():
        taken = [r["path"] for r in records if nid in _claimed_ids(r)]
        if len(taken) > 1:
            errors.append(f"{nid}: declared by {len(taken)} files ({', '.join(taken)}); ids are unique")
    effective = {}
    for target, rs in by_target.items():
        if len(rs) > 1:
            errors.append(f"{target}: adapted by {len(rs)} nodes ({', '.join(x['path'] for x in rs)}); "
                          f"a role has at most one adaptation, so merge them into one or retire one")
        effective[target] = rs[0]
    for r in records:
        if r in cands:
            continue
        for key in ("requires", "composes", "always_loads"):
            for entry in _as_list(r["meta"].get(key)):
                base = str(entry).partition("#")[0].strip()
                if base in ids:
                    errors.append(f"{r['path']}: `{key}` names {entry!r}, a role adaptation; an adaptation "
                                  f"reaches a role only through its `adapts:` binding, so drop the reference "
                                  f"(graph-lint.py --show {base} reads it)")
    for r in cands:   # a candidate reaching another candidate or itself
        for key in ("requires", "composes", "always_loads"):
            for entry in _as_list(r["meta"].get(key)):
                if str(entry).partition("#")[0].strip() in ids:
                    errors.append(f"{r['path']}: `{key}` names {entry!r}, a role adaptation")
    return effective, errors


def load_adaptations(graph):
    """The adaptations of `graph` by agent id; ComposeError naming every
    finding when any candidate or reference is invalid, so a host publishes
    nothing from a graph whose bindings cannot be trusted."""
    records, problems = load_records(graph)
    found, errors = adaptations(records)
    errors = problems + errors
    if errors:
        raise ComposeError("role adaptation invalid:\n  " + "\n  ".join(errors))
    return found


def node_bodies(graph):
    """id -> body for every node under docs/graph/{method,skills,protocols}/,
    except a role adaptation, which no `always_loads:` may carry."""
    home = {}
    for sub in ("method", "skills", "protocols"):
        d = os.path.join(graph, sub)
        for name in sorted(os.listdir(d)) if os.path.isdir(d) else []:
            f = os.path.join(d, name)
            if not (name.endswith(".md") and os.path.isfile(f)):
                continue
            try:
                meta, body = parse(open(f, encoding="utf-8").read(), f)
            except (FrontmatterError, UnicodeDecodeError):
                continue
            if isinstance(meta.get("id"), str) and not is_adaptation_candidate(meta):
                home.setdefault(meta["id"], body)
    return home


def _section_chunks(body):
    """Yield the preamble, then each section. Headings in fenced examples are text."""
    chunk, fence = [], ""
    for line in body.strip("\n").splitlines(keepends=True):
        marker = re.match(r"^ {0,3}(`{3,}|~{3,})", line)
        if fence:
            if marker and marker[1].startswith(fence) and not line[marker.end():].strip():
                fence = ""
        elif marker:
            if marker[1][0] != "`" or "`" not in line[marker.end():]:
                fence = marker[1]
        elif line.startswith("## "):
            yield "".join(chunk)
            chunk = []
        chunk.append(line)
    yield "".join(chunk)


def composed(body, wanted):
    """Compose the preamble and selected sections, trimming reference lists.
    A heading can carry both a number and a backticked slug. Either selects
    the section once. Return the text and any selectors with no such heading."""
    chunks = _section_chunks(body)
    pre = [next(chunks)]
    keep, seen = [], set()
    for c in chunks:
        lines = c.split("\n")
        num = re.match(r"## (\d+)\.", lines[0])
        slug = re.search(r"\(`([\w.-]+)`\)\s*$", lines[0])
        keys = {m[1] for m in (num, slug) if m}
        seen.update(keys)
        if lines[0].strip() == "## Neighbours" or (len(lines) > 1 and lines[1].strip() == "<!-- reference-only -->"):
            # the heading and its list go; text after the list (a plant's own line) stays
            n = 1
            while n < len(lines) and (not lines[n].strip() or lines[n].startswith(("- ", "  "))
                                      or lines[n].strip() == "<!-- reference-only -->"):
                n += 1
            rest = "\n".join(lines[n:])
            if rest.strip():
                keep.append("\n" + rest)
            continue
        if wanted and keys.isdisjoint(wanted):
            continue
        keep.append(c)
    if wanted and not any(w.isdigit() for w in wanted):
        pre = []   # a section picked by its slug travels alone, without the node's preamble
    text = "".join(pre + keep).strip("\n")
    return text, [n for n in wanted if n not in seen]


def delivery(meta):
    """How a charter's `always_loads:` entries reach the prompt: [(entry, id,
    selectors)] in order. An entry with no selector delivers the whole node; one
    with selectors delivers only those sections, so the node's remainder is
    still the router's to load (graph-lint.py's --role leaves out only whole
    nodes)."""
    out = []
    for entry in _as_list(meta.get("always_loads")):
        i, _, sel = str(entry).partition("#")
        out.append((str(entry), i, [n.strip() for n in sel.split(",") if n.strip()]))
    return out


def sections(meta, name, home):
    """The "## Always loaded: <id>" sections a charter's `always_loads:` names,
    in order; [] for a charter that names none. `name` is the charter's file
    name, for the error. Raises ComposeError for an id no node carries or a
    selector no section answers."""
    ids = meta.get("always_loads") or []
    if not isinstance(ids, list) or not ids:
        return []
    out = []
    for entry in ids:
        i, _, sel = str(entry).partition("#")
        if i not in home:
            raise ComposeError(
                f"docs/graph/agents/{name}: always_loads names {i!r}, which no node in "
                f"docs/graph/{{method,skills,protocols}}/ carries.")
        part, missing = composed(home[i], [n.strip() for n in sel.split(",") if n.strip()])
        if missing:
            raise ComposeError(
                f"docs/graph/agents/{name}: always_loads entry {entry!r}: {i} has no "
                f"section {', '.join(missing)}.")
        head = f"## Always loaded: {i}" + (f" (sections {', '.join(sel.split(','))})" if sel else "")
        out.append(head + "\n\n" + part)
    return out


def adaptation_parts(meta, found):
    """[the adaptation section] for the charter `meta` when `found` (from
    load_adaptations) binds one to its id, else []."""
    rec = found.get(meta.get("id"))
    if rec is None:
        return []
    text, _ = composed(rec["body"], [])
    return [f"## Plant adaptation of {meta['id']} ({rec['meta']['id']})\n\n{text}"]


# --- resolution and the CLI ---------------------------------------------------

def _charters(graph):
    """[(file name, text, meta, body)] for each readable charter, in file order."""
    out = []
    d = os.path.join(graph, "agents")
    for name in _listing(d):
        text = open(os.path.join(d, name), encoding="utf-8").read()
        try:
            meta, body = parse(text, name)
        except FrontmatterError:
            continue
        # A misplaced candidate is diagnosed by load_adaptations. Its name
        # must not make a real charter ambiguous before validation runs.
        if not is_adaptation_candidate(meta):
            out.append((name, text, meta, body))
    return out


def resolve_role(graph, role):
    """The one charter `role` names, by its exact `id` or its exact `name`;
    ComposeError for none or several. No fuzzy or filename match."""
    hits = [c for c in _charters(graph) if role in (c[2].get("id"), c[2].get("name"))]
    if not hits:
        names = ", ".join(sorted(str(c[2].get("name")) for c in _charters(graph))) or "none"
        raise RoleError(f"no agent charter has the id or name {role!r}; the roles are {names}")
    if len(hits) > 1:
        raise RoleError(f"{role!r} names {len(hits)} charters ({', '.join(c[0] for c in hits)}); "
                           f"use a full id")
    return hits[0]


def effective(graph, role):
    """The effective composition of `role`: a dict with `id`, `name`, `base`
    (display path), `body` (charter body), `entries` [(entry, id, selectors,
    path)], `adaptation` (record or None), `parts` (the composed sections),
    and `text` (body, then parts). ComposeError on anything that cannot compose."""
    name, _text, meta, body = resolve_role(graph, role)   # an unknown role is exit 2 whatever the graph holds
    found = load_adaptations(graph)
    home = node_bodies(graph)
    parts = sections(meta, name, home) + adaptation_parts(meta, found)
    paths = {}
    for r in load_records(graph)[0]:
        if r["dir"] in ("method", "skills", "protocols") and isinstance(r["meta"].get("id"), str):
            paths.setdefault(r["meta"]["id"], r["path"])
    return {"id": meta.get("id"), "name": meta.get("name"), "base": _display("agents", name),
            "body": body.strip("\n"),
            "entries": [(e, i, s, paths.get(i, "?")) for e, i, s in delivery(meta)],
            "adaptation": found.get(meta.get("id")), "parts": parts,
            "text": "\n\n".join([body.strip("\n")] + parts)}


def effective_text(graph, role):
    return effective(graph, role)["text"]


def inspect(graph, role):
    """(report, ok) for `--inspect`. An invalid adaptation graph is reported as
    such, with every finding and the base charter's own sources; RoleError when
    the role resolves to nothing or to several; ComposeError when the charter
    itself cannot compose."""
    try:
        e = effective(graph, role)
    except RoleError:
        raise
    except ComposeError as err:
        if not str(err).startswith("role adaptation invalid"):
            raise
        name, _t, meta, _b = resolve_role(graph, role)
        return (f"role: {meta.get('id')} (name: {meta.get('name')})\nbase: {_display('agents', name)}\n"
                f"adaptation: INVALID (distinct from none; no effective text is composed)\n"
                f"{err}\nrepair: fix the named node, then re-run; graph-lint.py reports the same findings\n"), False
    lines = [f"role: {e['id']} (name: {e['name']})", f"base: {e['base']}"]
    if e["entries"]:
        lines.append("always_loads, in the order composed:")
        for n, (entry, i, sel, path) in enumerate(e["entries"], 1):
            how = f"sections {', '.join(sel)}" if sel else "whole node"
            lines.append(f"  {n}. {i} | {how} | {path}")
    else:
        lines.append("always_loads: none")
    a = e["adaptation"]
    if a:
        lines.append(f"adaptation: {a['meta']['id']} | {a['path']} | bound by `adapts: {e['id']}`")
    else:
        lines.append(f"adaptation: none (no node adapts {e['id']})")
    lines += ["composition: valid (every adaptation in the graph passed its checks)",
              "activation: not read here. Projection freshness is `install.sh <host> --check`; "
              "a running session keeps the prompt it loaded at its start.",
              "--- effective text ---", e["text"]]
    return "\n".join(lines) + "\n", True


def main(argv=None):
    ap = argparse.ArgumentParser(prog="agent_compose.py", description=__doc__.split("\n\n")[0])
    ap.add_argument("--role", required=True, help="an agent's exact name (implementer) or id (agent.implementer)")
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--inspect", action="store_true", help="print the resolved role, its sources and effective text")
    mode.add_argument("--text", action="store_true", help="print only the effective prompt body")
    ap.add_argument("--graph", default=_HERE, metavar="DIR", help="the docs/graph directory (default: beside this file)")
    a = ap.parse_args(argv)
    if not os.path.isdir(os.path.join(a.graph, "agents")):
        print(f"agent_compose: {a.graph} has no agents/ directory; run it from a plant's docs/graph/ "
              f"or pass --graph", file=sys.stderr)
        return 2
    try:
        if a.inspect:
            out, ok = inspect(a.graph, a.role)
        else:
            out, ok = effective_text(a.graph, a.role) + "\n", True
    except RoleError as e:
        print(f"agent_compose: {e}", file=sys.stderr)
        return 2
    except ComposeError as e:
        print(f"agent_compose: {e}", file=sys.stderr)
        return 1
    sys.stdout.write(out)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
