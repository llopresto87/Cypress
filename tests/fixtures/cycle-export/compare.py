"""Compare what cycle.py's report and cycle-export.py's JSON both state, field by field.

usage: compare.py REPORT.txt EXPORT.json
The report is the legacy text on a plant whose history lands nothing, so every
status the export carries is also one the report prints. Exit 0 and one summary
line when each shared field is equal, exit 1 and the first difference otherwise.
"""
import json
import re
import sys

report = open(sys.argv[1], encoding="utf-8").read().splitlines()
doc = json.load(open(sys.argv[2], encoding="utf-8"))

# 1. the hold conditions: the report's `held:` lines that name a condition of
#    delegation.waves are exactly the export's ruling_hold values.
legacy_holds = {}
for line in report:
    m = re.fullmatch(r"held: increment (\d+) — (condition .*)", line)
    if m:
        legacy_holds[int(m.group(1))] = m.group(2)
export_holds = {i["number"]: i["ruling_hold"] for i in doc["increments"] if i["ruling_hold"]}
assert legacy_holds == export_holds, f"hold conditions differ: report {legacy_holds} export {export_holds}"
assert legacy_holds, "the fixture must hold at least one increment, or this compares nothing"

# 2. the unruled questions and the ones touching no increment
legacy_unruled = []
for line in report:
    m = re.fullmatch(r"ruling pass: owed — unruled (.*?)(?:;.*)?", line)
    if m:
        legacy_unruled = [(x.split(" ")[0], "(provisional)" in x) for x in m.group(1).split(", ")]
export_unruled = [(q["id"], q["provisional"]) for q in doc["questions"]["unruled"]]
assert legacy_unruled == export_unruled, f"unruled differ: {legacy_unruled} vs {export_unruled}"
legacy_unattributed = [m.group(1) for line in report if (m := re.match(r"question: (Q\d+\.\d+) in .* touches no increment", line))]
assert legacy_unattributed == doc["questions"]["unattributed"], \
    f"unattributed differ: {legacy_unattributed} vs {doc['questions']['unattributed']}"

# 3. the tests recorded as not run
legacy_not_run = sorted(line[len("not run: "):] for line in report if line.startswith("not run: "))
assert legacy_not_run == doc["not_run"], f"not run differ: {legacy_not_run} vs {doc['not_run']}"

# 4. a RED file whose hash is no longer the recorded one: path, increment, recorded, now
legacy_mismatch = set()
for line in report:
    m = re.fullmatch(r"mismatch: (.+) — increment (\d+) recorded ([0-9a-f]{12}), now ([0-9a-f]{12}|missing)", line)
    if m:
        legacy_mismatch.add((int(m.group(2)), m.group(1), m.group(3), m.group(4)))
export_mismatch = {(i["number"], f["path"], f["recorded"], f["now"])
                   for i in doc["increments"] for f in i["red"]["files"] if f["state"] in ("mismatch", "missing")}
assert legacy_mismatch == export_mismatch, f"RED hash states differ: {legacy_mismatch} vs {export_mismatch}"
assert legacy_mismatch, "the fixture must change a RED file, or this compares nothing"

# 5. the counts the header prints that need no git
head = report[0]
m = re.search(r"— (\d+) increment\(s\): \d+ committed, (\d+) RED observed, \d+ in flight, (\d+) held", head)
assert m and int(m.group(1)) == doc["increment_count"], f"increment count: {head}"
assert int(m.group(2)) == sum(i["red"]["recorded"] for i in doc["increments"]), f"RED observed: {head}"

print(f"{len(legacy_holds)} holds, {len(legacy_unruled)} unruled, {len(legacy_unattributed)} unattributed, "
      f"{len(legacy_not_run)} not run, {len(legacy_mismatch)} RED hash states equal")
