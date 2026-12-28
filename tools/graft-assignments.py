"""Read the plant's spawn history as data, with the seed's own reference parser.

Positions are one-based among nonblank records, like cycle.py lanes. Never
renumber an old spawn, guess which one a ledger entry pays, or end a live
assignment during installation. A reviewed closure belongs to the plan.
"""
from collections import defaultdict
import hashlib
import json
from pathlib import Path
import runpy


def summary(plant):
    path = plant / "docs/graph/plans/spawns.jsonl"
    if path.resolve() != path:
        raise ValueError("linked spawn ledger, review assignments before graft")
    if not path.exists():
        return {}
    if not path.is_file():
        raise ValueError("expected a regular spawn ledger")
    parser = runpy.run_path(str(Path(__file__).resolve().parents[1] /
                                "templates/knowledge-graph/grill-lint.py"))
    seen = defaultdict(list)
    legacy = {}
    digest = hashlib.sha256()
    count = 0
    with path.open("rb") as stream:
        for index, raw in enumerate(stream, 1):
            digest.update(raw)
            if not raw.strip():
                continue
            try:
                row = json.loads(raw)
                if not isinstance(row, dict):
                    raise ValueError
            except ValueError as exc:
                raise ValueError(f"spawns.jsonl:{index}: invalid assignment, preserve and reconcile") from exc
            count += 1
            label = row.get("spawn_id")
            if not isinstance(label, str) or not label.strip():
                raise ValueError(f"spawns.jsonl:{index}: missing spawn_id, reconcile before appending")
            seen[label].append(count)
            if (row.get("role") in ("implementer", "tester") and
                    (not row.get("unit") or not row.get("increments"))):
                refs = parser["increment_refs"](str(row.get("task", "")))
                if refs:
                    legacy[str(count)] = sorted(refs, key=parser["inc_key"])
    # Do not export task strings or free-form historical identifiers.
    return dict(sha256=digest.hexdigest(), rows=count,
                repeated_id_rows=[rr for rr in seen.values() if len(rr) > 1],
                legacy_author_references=legacy)


def notice(info):
    if info and (info["repeated_id_rows"] or info["legacy_author_references"]):
        return (f"assignments: {len(info['repeated_id_rows'])} repeated IDs, "
                f"{len(info['legacy_author_references'])} legacy author references. "
                "Review row numbers in the shapes report and run cycle.py lanes --unit U. "
                "No closure, verdict or cost attribution inferred.")
    return ""
