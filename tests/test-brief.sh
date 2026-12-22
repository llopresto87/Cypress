#!/usr/bin/env bash
# test-brief.sh — tools/brief.py composes a delegation brief from the plant's
# canonical templates: both bootstrap blocks byte-identical with their slots
# filled, the handback payload block, the charter body only on request, and a
# refusal for an unknown role or an unfilled slot.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PY="${PYTHON:-python3}"
T="$(mktemp -d)"; T2="$(mktemp -d)"; trap 'rm -rf "$T" "$T2"' EXIT
bash "$ROOT/install.sh" claude-code --project-dir "$T" >/dev/null 2>&1
cp -R "$T/." "$T2/"   # X517's plant: this install, copied before any case writes into it
B="$T/docs/graph/brief.py"
fail=0; ok() { echo "  $1 — OK"; }; bad() { echo "  $1 — FAIL: $2"; fail=1; }
[[ -f "$B" ]] && ok "installed at docs/graph/brief.py" || { bad "installed" "missing"; exit 1; }
printf 'Write the RED tests §10 names for increment 2.\n' > "$T/part.txt"
out="$(cd "$T" && "$PY" docs/graph/brief.py --role tester --spawn-id orchestrator.3.tester.1 \
      --task "write the RED tests for SPEC-0001 increment 2" --route "protocol.test-first RED names tester" \
      --effort "medium (row 3)" --part part.txt)" || { bad "composes" "exit $?"; exit 1; }
"$PY" - "$T" "$out" <<'PY' && ok "blocks byte-identical, slots filled, payload carried" || fail=1
import re, sys
root, out = sys.argv[1], sys.argv[2]
canon = open(f"{root}/docs/graph/templates/prompts/graph-session-bootstrap.md").read()
for name in ("GRAPH DISCIPLINE", "COMPANION"):
    block = re.search(r"```\n(" + name + r".*?)```", canon, re.S).group(1)
    skeleton = re.sub(r"\{\{.*?\}\}", "\x00", block, flags=re.S)
    parts = [re.escape(p) for p in skeleton.split("\x00")]
    if not re.search("(?s)" + ".+?".join(parts), out):
        sys.exit(f"  {name} block not carried byte-identical")
if "{{" in out.split("## Handback", 1)[0]:
    sys.exit("  an unfilled slot reached the brief (the handback fields are the worker's)")
for want in ("orchestrator.3.tester.1", "write the RED tests for SPEC-0001 increment 2",
             "protocol.test-first RED names tester", "Write the RED tests §10 names", "graph_route:", "gates:"):
    if want not in out:
        sys.exit(f"  missing: {want}")
for gone in ("produced_by:", "route_evidence:", "- effort:", "- spawn_id:"):
    if gone in out:
        sys.exit(f"  echo field still asked for: {gone}")
for want in ("compiled", "executed (", "statically inspected", "device-tested", "deferred (", "what it ran"):
    if want not in out:
        sys.exit(f"  missing: {want}")
PY
grep -q '^name: tester' <<<"$out" && bad "charter off by default" "frontmatter present" || ok "no charter unless asked"
rc=0; msg="$(cd "$T" && "$PY" docs/graph/brief.py --role tester --spawn-id s.0 --task t --route r --charter --part part.txt 2>&1 >/dev/null)" || rc=$?
[[ $rc -eq 2 ]] && grep -q "Prime Agent" <<<"$msg" \
  && ok "X501 CHARTER_FLAG_ONLY_FOR_PRIME_AGENT: --charter is refused where .claude/agents/ carries the role" \
  || bad "X501 CHARTER_FLAG_ONLY_FOR_PRIME_AGENT" "rc $rc: $msg"
# an opencode plant is refused the same way: its agent type carries the charter
O="$(mktemp -d)"; bash "$ROOT/install.sh" opencode --project-dir "$O" >/dev/null 2>&1
rc=0; msg="$(cd "$O" && "$PY" docs/graph/brief.py --role tester --spawn-id s.0 --task t --route r --charter --part "$T/part.txt" 2>&1 >/dev/null)" || rc=$?
[[ $rc -eq 2 ]] && grep -q "opencode" <<<"$msg" \
  && ok "X502 CHARTER_FLAG_ONLY_FOR_PRIME_AGENT: --charter is refused where .opencode/agents/ carries the role" \
  || bad "X502 CHARTER_FLAG_ONLY_FOR_PRIME_AGENT" "rc $rc: $msg"
rm -rf "$O"
mkdir -p "$T/.prime/agent"
out2="$(cd "$T" && "$PY" docs/graph/brief.py --role tester --spawn-id s.1 --task t --route r --charter --part part.txt)"
grep -q 'You are the test engineer' <<<"$out2" && ! grep -q '^routing_triggers:' <<<"$out2" \
  && ok "--charter carries the body without frontmatter" || bad "--charter" "body missing or frontmatter kept"
# X990 PRIME_CHILD_BRIEF_CARRIES_THE_EFFECTIVE_CHARTER (SPEC-0003): a Prime child's
# --charter carries the role's effective prompt, agent_compose.py's composition:
# the charter body, then its always_loads sections (the 9.4.0 brief carried the
# raw charter body only; this is the declared baseline correction), then the
# plant's adaptation of that role, once, and no other role's.
P3="$(mktemp -d)"; cp -R "$T2/." "$P3/"; mkdir -p "$P3/.prime/agent"
pb() { (cd "$P3" && "$PY" docs/graph/brief.py --spawn-id "$2" --task t --route r --charter --part "$T/part.txt" --role "$1"); }
x_eff=0; why=""
tb="$(pb tester p3.t.1)" || { x_eff=1; why="tester brief exit $?"; }
"$PY" - "$P3" "$tb" <<'PY' || { x_eff=1; why="${why} always_loads not carried"; }
import subprocess, sys
plant, brief = sys.argv[1], sys.argv[2]
eff = subprocess.run([sys.executable, "docs/graph/agent_compose.py", "--role", "tester", "--text"],
                     cwd=plant, capture_output=True, text=True, check=True).stdout.rstrip("\n")
assert "## Always loaded: method.contract-posture" in eff, eff[:300]
assert brief.count(eff) == 1, "the brief's charter is not the composed effective text"
PY
cat > "$P3/docs/graph/method/tester-delta.md" <<'MD'
---
id: method.tester-delta
tier: 2
kind: method
origin: project
format: cypress.role-adaptation/1
adapts: agent.tester
title: tester in this plant, the synthetic ledger fixture
owns:
  - tester-delta.role-delta
requires:
load_when:
  - "synthetic tester delta"
est_tokens: 110
---

Synthetic fixture: the tester names the quokka-ledger fixture in every RED report.
MD
printf -- '- method.tester-delta\n' >> "$P3/docs/graph/index.md"
tb="$(pb tester p3.t.2)" || { x_eff=1; why="${why} adapted tester brief exit $?"; }
ib="$(pb implementer p3.i.1)" || { x_eff=1; why="${why} implementer brief exit $?"; }
[[ $(grep -c '^## Plant adaptation of agent.tester (method.tester-delta)$' <<<"$tb") == 1 ]] \
  && [[ $(grep -c 'quokka-ledger fixture' <<<"$tb") == 1 ]] || { x_eff=1; why="${why} adaptation not carried once"; }
grep -q 'quokka-ledger\|Plant adaptation' <<<"$ib" && { x_eff=1; why="${why} implementer carries the tester's adaptation"; }
"$PY" - "$P3/docs/graph/method/tester-delta.md" <<'PY'
import sys; p = sys.argv[1]; t = open(p).read()
open(p, "w").write(t.replace("cypress.role-adaptation/1", "cypress.role-adaptation/2"))
PY
rc=0; so="$(cd "$P3" && "$PY" docs/graph/brief.py --spawn-id p3.t.3 --task t --route r --charter --part "$T/part.txt" --role tester 2>"$P3/err")" || rc=$?
[[ $rc -eq 2 && -z "$so" ]] && grep -q 'method/tester-delta.md: role adaptation' "$P3/err" \
  || { x_eff=1; why="${why} invalid adaptation: rc $rc, stdout ${#so} bytes, $(head -c 300 "$P3/err")"; }
rm -rf "$P3"
[[ $x_eff == 0 ]] && ok "X990 PRIME_CHILD_BRIEF_CARRIES_THE_EFFECTIVE_CHARTER: --charter carries the charter, its always_loads and the role's adaptation once, no other role's; an invalid adaptation exits 2 with nothing on stdout" \
  || bad "X990 PRIME_CHILD_BRIEF_CARRIES_THE_EFFECTIVE_CHARTER" "$why"
# X991 PRIME_CHILD_BRIEF_READS_THE_CHARTER_THE_COMPOSER_READS (SPEC-0003): the
# charter's `name:` read through the composer's parser. A quoted spelling the
# composer accepts is found here too and the emitted charter is the
# `agent_compose.py --text` bytes; an id is not a name (the name-keyed rules
# stay), and two charters of one name stop the brief with exit 2, stdout empty.
P4="$(mktemp -d)"; cp -R "$T2/." "$P4/"; mkdir -p "$P4/.prime/agent"
x4=0; why=""
sed -i.o 's/^name: tester$/name: "tester"/' "$P4/docs/graph/agents/04-tester.md"; rm -f "$P4/docs/graph/agents/04-tester.md.o"
grep -q '^name: "tester"$' "$P4/docs/graph/agents/04-tester.md" || { x4=1; why="the quoted-name fixture was not written"; }
pq() { (cd "$P4" && "$PY" docs/graph/brief.py --spawn-id "$2" --task t --route r --charter --part "$T/part.txt" --role "$1"); }
rc=0; qb="$(pq tester p4.1 2>"$P4/err")" || rc=$?
[[ $rc -eq 0 ]] || { x4=1; why="${why} quoted name: exit $rc: $(head -c 200 "$P4/err")"; }
"$PY" - "$P4" "$qb" <<'PY' || { x4=1; why="${why} the brief's charter is not the composed text"; }
import subprocess, sys
plant, brief = sys.argv[1], sys.argv[2]
eff = subprocess.run([sys.executable, "docs/graph/agent_compose.py", "--role", "tester", "--text"],
                     cwd=plant, capture_output=True, text=True, check=True).stdout.rstrip("\n")
assert brief.count(eff) == 1
PY
rc=0; so="$(pq agent.tester p4.2 2>"$P4/err")" || rc=$?
[[ $rc -eq 2 && -z "$so" ]] && grep -q "no agent charter named 'agent.tester'" "$P4/err" \
  || { x4=1; why="${why} an id was accepted as a name: rc $rc"; }
sed -i.o 's/^name: reviewer$/name: "tester"/' "$P4/docs/graph/agents/03-reviewer.md"; rm -f "$P4/docs/graph/agents/03-reviewer.md.o"
rc=0; so="$(pq tester p4.3 2>"$P4/err")" || rc=$?
[[ $rc -eq 2 && -z "$so" ]] && grep -q "2 agent charters are named 'tester'" "$P4/err" \
  || { x4=1; why="${why} an ambiguous name: rc $rc, stdout ${#so} bytes"; }
rm -rf "$P4"
[[ $x4 == 0 ]] && ok "X991 PRIME_CHILD_BRIEF_READS_THE_CHARTER_THE_COMPOSER_READS: a quoted name composes to the --text bytes, an id is refused, an ambiguous name exits 2 with nothing on stdout" \
  || bad "X991 PRIME_CHILD_BRIEF_READS_THE_CHARTER_THE_COMPOSER_READS" "$why"
ptr="$(cd "$T" && "$PY" docs/graph/brief.py --role tester --spawn-id orchestrator.3.tester.1 \
      --task "write the RED tests for SPEC-0001 increment 2" --route "protocol.test-first RED names tester" \
      --part part.txt --out docs/graph/plans/u/briefs/orchestrator.3.tester.1.md)"
[[ $(wc -l <<<"$ptr") -le 3 ]] && grep -q 'docs/graph/plans/u/briefs/orchestrator.3.tester.1.md' <<<"$ptr" \
  && ! grep -q 'GRAPH DISCIPLINE' <<<"$ptr" \
  && grep -q 'GRAPH DISCIPLINE' "$T/docs/graph/plans/u/briefs/orchestrator.3.tester.1.md" \
  && ok "--out writes the brief to the file and prints only a pointer" || bad "--out" "pointer or file wrong"
L="$T/docs/graph/plans/spawns.jsonl"
"$PY" - "$L" <<'PY' && ok "X492 SPAWN_LOG_RECORDS_THE_ATTRIBUTION: each composed brief is logged: spawn_id, role, route, effort" || fail=1
import json, sys
rows = [json.loads(l) for l in open(sys.argv[1])]
r = next(r for r in rows if r["spawn_id"] == "orchestrator.3.tester.1")
assert r["role"] == "tester" and r["route"] == "protocol.test-first RED names tester" and r["effort"] == "medium (row 3)", r
PY
(cd "$T" && "$PY" docs/graph/brief.py --log) | grep -q '^- orchestrator.3.tester.1 — produced_by: tester — route: protocol.test-first RED names tester' \
  && ok "X492 SPAWN_LOG_RECORDS_THE_ATTRIBUTION: --log prints the delivery's attribution lines" || bad "--log" "line missing"
(cd "$T" && "$PY" docs/graph/brief.py --role security --spawn-id o.9.security.1 --task t --route r --emulated "no registered type" --part part.txt >/dev/null && "$PY" docs/graph/brief.py --log) \
  | grep -q '^- o.9.security.1 — produced_by: security — route: r — effort: high (security path) — role-emulated (no registered type)$' \
  && ok "X492 SPAWN_LOG_RECORDS_THE_ATTRIBUTION: an emulated spawn is logged and printed as such" || bad "--emulated" "not in the log"
rc=0; msg="$(cd "$T" && "$PY" docs/graph/brief.py --role architect --spawn-id orchestrator.3.tester.1 --task t --route r --part part.txt 2>&1 >/dev/null)" || rc=$?
[[ $rc -eq 2 ]] && grep -q "already logged for role 'tester'" <<<"$msg" && ok "X492 SPAWN_LOG_RECORDS_THE_ATTRIBUTION: a spawn_id reused for another role is refused" || bad "re-mint" "rc $rc: $msg"
sec="$(cd "$T" && "$PY" docs/graph/brief.py --role security --spawn-id o.9.security.2 --task t --route r --part part.txt)"
"$PY" - "$T/docs/graph/method/security-controls.md" "$sec" "$out" <<'PY' && ok "X495 TRUST_PATH_TAKES_THE_SECURITY_PASS: a security brief carries the SECURITY PATH block byte for byte; no other role's does" || fail=1
import re, sys
block = re.search(r"```\n(SECURITY PATH\n.*?)```", open(sys.argv[1]).read(), re.S)
if not block:
    sys.exit("  no SECURITY PATH block in method/security-controls.md")
if block.group(1) not in sys.argv[2]:
    sys.exit("  the security brief lacks the SECURITY PATH block")
if "SECURITY PATH" in sys.argv[3]:
    sys.exit("  a tester brief carries the SECURITY PATH block")
PY
red="$(cd "$T" && "$PY" docs/graph/brief.py --role tester --spawn-id o.9.tester.3 --task t --route r --security-path --part part.txt)"
"$PY" - "$T/docs/graph/method/security-controls.md" "$red" "$sec" <<'PY' && ok "X498 SECURITY_CONTRACTS_CARRY_ADVERSARIAL_RED_CONTROLS: a tester brief with --security-path carries the block; it asks one negative control per class, a test per path to a gated effect, and the pass confirms them" || fail=1
import re, sys
block = re.search(r"```\n(SECURITY PATH\n.*?)```", open(sys.argv[1]).read(), re.S).group(1)
if block not in sys.argv[2]:
    sys.exit("  a tester brief with --security-path lacks the SECURITY PATH block")
for want in ("one negative control per class", "n/a: <why>", "import or alias", "helper", "factory",
             "string-built", "comment", "U+2028", "unpinned value", "path to the action's effect",
             "the effect's callers", "confirm", "every input channel", "assistive technology",
             "every state change", "recreation"):
    if want not in block:
        sys.exit(f"  the SECURITY PATH block lacks: {want}")
PY
# X500 PLAN_ROLE_LEAVES_OUT_THE_ROLES_OWN_PROMPT: step 1 routes with the
# worker's role, and the caller hears when a task line routes no expertise
grep -q -- '--plan "write the RED tests for SPEC-0001 increment 2" --role tester' <<<"$out" \
  && ok "X500 PLAN_ROLE_LEAVES_OUT_THE_ROLES_OWN_PROMPT: step 1 carries --role <role>" || bad "X500 --role" "step 1 lacks --role tester"
err="$(cd "$T" && "$PY" docs/graph/brief.py --role implementer --spawn-id o.9.implementer.1 \
      --task "make the increment 15 tests pass (GREEN)" --route r --part part.txt 2>&1 >/dev/null)"
grep -q "routes no expertise" <<<"$err" \
  && ok "X500 BRIEF_WARNS_ON_A_ROUTE_WITHOUT_EXPERTISE: a generic task line is named to the caller" \
  || bad "X500 BRIEF_WARNS_ON_A_ROUTE_WITHOUT_EXPERTISE" "no warning: $err"
printf -- '---\nid: expertise.widget\ntier: 2\nkind: expertise\norigin: project\ntitle: widget\nowns:\n  - widget.applicability\nload_when:\n  - "widget toolkit screen"\nest_tokens: 100\n---\n\nWidget.\n' \
  > "$T/docs/graph/nodes/expertise.widget.md"
err="$(cd "$T" && "$PY" docs/graph/brief.py --role implementer --spawn-id o.9.implementer.2 \
      --task "make the widget toolkit screen tests pass" --route r --part part.txt 2>&1 >/dev/null)"
grep -q "routes no expertise" <<<"$err" \
  && bad "X500 BRIEF_WARNS_ON_A_ROUTE_WITHOUT_EXPERTISE" "warned on a task line that routes expertise.widget: $err" \
  || ok "X500 BRIEF_WARNS_ON_A_ROUTE_WITHOUT_EXPERTISE: a task line that routes expertise composes quietly"
rm -f "$T/docs/graph/nodes/expertise.widget.md"
# X502 BRIEF_DERIVES_THE_SPAWN_EFFORT: the role and task kind (and the
# increment's label) give the spawn's effort, printed to the caller and logged
eff() { (cd "$T" && "$PY" docs/graph/brief.py --spawn-id "o.9.eff.$1" --task t --route r --part part.txt "${@:2}" 2>&1 >/dev/null) || return $?; }
x502=0
for row in "1|effort: low (reviewer recheck)|--role reviewer --kind recheck" \
           "2|effort: medium (implementer increment, label hard)|--role implementer --kind increment --label hard" \
           "2e|effort: medium (implementer increment, label medium-hard)|--role implementer --kind increment --label medium-hard" \
           "2f|effort: low (implementer increment, label medium)|--role implementer --kind increment --label medium" \
           "2g|effort: low (implementer increment)|--role implementer --kind increment" \
           "2b|effort: high (tester red, label hard)|--role tester --kind red --label hard" \
           "2c|effort: medium (implementer flow)|--role implementer --kind flow" \
           "2d|effort: low (implementer fix)|--role implementer --kind fix" \
           "2h|effort: medium (implementer trust, over fix)|--role implementer --kind trust,fix" \
           "2i|effort: medium (implementer trust)|--role implementer --kind trust" \
           "2k|effort: medium (implementer security path; capped at medium)|--role implementer --kind trust --security-path" \
           "2l|effort: medium (reviewer recheck-wide)|--role reviewer --kind recheck-wide" \
           "2j|effort: low (tester amend, over red-trust)|--role tester --kind red-trust,amend" \
           "3|effort: low (implementer increment, label medium-low)|--role implementer --kind increment --label medium-low" \
           "4|effort: medium (architect ruling)|--role architect --kind ruling" \
           "5|effort: high (security path)|--role tester --kind red --security-path" \
           "5b|effort: medium (tester findings)|--role tester --kind findings --security-path" \
           "5c|effort: high (security path)|--role security --kind findings" \
           "6|effort: medium (tester definition default)|--role tester"; do
  IFS='|' read -r n want args <<<"$row"
  # shellcheck disable=SC2086
  got="$(eff "$n" $args)" || true
  grep -qF "$want" <<<"$got" || { bad "X502 BRIEF_DERIVES_THE_SPAWN_EFFORT" "fixture $n: want '$want', got: $got"; x502=1; }
done
"$PY" - "$T/docs/graph/plans/spawns.jsonl" <<'PY' || { bad "X502 BRIEF_DERIVES_THE_SPAWN_EFFORT" "derived effort not logged"; x502=1; }
import json, sys
rows = {r["spawn_id"]: r for r in map(json.loads, open(sys.argv[1]))}
assert rows["o.9.eff.1"]["effort"] == "low (reviewer recheck)", rows.get("o.9.eff.1")
PY
rc=0; msg="$(eff 7 --role reviewer --kind sweep)" || rc=$?
[[ $rc -eq 2 ]] && grep -q "recheck" <<<"$msg" || { bad "X502 BRIEF_DERIVES_THE_SPAWN_EFFORT" "unknown kind: rc $rc: $msg"; x502=1; }
[[ $x502 == 0 ]] && ok "X502 BRIEF_DERIVES_THE_SPAWN_EFFORT: role, kind and label give the effort, printed and logged; an unknown kind is refused"
# X503 REVIEW_BRIEF_NAMES_THE_SECURITY_PASS: a reviewer brief over a trust
# path tells the caller the security pass is owed, and --log blocks until a
# security spawn follows that review
printf -- '---\nid: crosscut.gate\ntier: 2\ntrust: true\nkind: crosscut\norigin: project\ntitle: gate\nowns:\n  - gate.menu\nload_when:\n  - "app/trusted/**"\nest_tokens: 100\n---\n\nGate.\n' \
  > "$T/docs/graph/nodes/crosscut.gate.md"
mkdir -p "$T/app/trusted" "$T/app/ui"
printf 'class Session:\n    pass\n' > "$T/app/trusted/session.py"; printf 'class Page:\n    pass\n' > "$T/app/ui/page.py"
git -C "$T/app" init -q && git -C "$T/app" add -A && git -C "$T/app" -c user.email=t@t -c user.name=t commit -qm base
printf 'class Gate:\n    pass\n' > "$T/app/trusted/gate.py"
printf 'Review the diff; the session is app/trusted/session.py.\n' > "$T/rev.txt"
printf 'Review app/ui/page.py.\n' > "$T/rev-ui.txt"
x503=0
err="$(cd "$T" && "$PY" docs/graph/brief.py --role reviewer --kind first --spawn-id o.9.reviewer.1 --task t --route r --part rev.txt 2>&1 >/dev/null)" || true
grep -q "SECURITY PASS REQUIRED after this review: app/trusted/gate.py, app/trusted/session.py" <<<"$err" \
  && grep -qF "effort: high (reviewer first-trust)" <<<"$err" \
  || { bad "X503 REVIEW_BRIEF_NAMES_THE_SECURITY_PASS" "no or wrong line: $err"; x503=1; }
rm "$T/app/trusted/gate.py"
err="$(cd "$T" && "$PY" docs/graph/brief.py --role reviewer --kind first --spawn-id o.9.reviewer.2 --task t --route r --part rev-ui.txt 2>&1 >/dev/null)" || true
grep -q "SECURITY PASS" <<<"$err" && { bad "X503 REVIEW_BRIEF_NAMES_THE_SECURITY_PASS" "named for a non-trust diff: $err"; x503=1; }
rc=0; msg="$(cd "$T" && "$PY" docs/graph/brief.py --log 2>&1 >/dev/null)" || rc=$?
[[ $rc -eq 1 ]] && grep -q "BLOCK: o.9.reviewer.1 reviewed trust-path files" <<<"$msg" \
  || { bad "X503 REVIEW_BRIEF_NAMES_THE_SECURITY_PASS" "--log without the security spawn: rc $rc: $msg"; x503=1; }
(cd "$T" && "$PY" docs/graph/brief.py --role security --spawn-id o.9.security.3 --task t --route r --part rev.txt >/dev/null 2>&1) || true
rc=0; (cd "$T" && "$PY" docs/graph/brief.py --log >/dev/null 2>&1) || rc=$?
[[ $rc -eq 0 ]] || { bad "X503 REVIEW_BRIEF_NAMES_THE_SECURITY_PASS" "--log still blocks after the security spawn: rc $rc"; x503=1; }
[[ $x503 == 0 ]] && ok "X503 REVIEW_BRIEF_NAMES_THE_SECURITY_PASS: a trust-path review names the pass; --log blocks until a security spawn follows"
# X957 TRUST_REVIEW_KEEPS_ITS_DEFINITION_CLASS: a recheck whose kind row names a
# cheaper class keeps the reviewer's own class over a trust path, and takes the
# row's class off it
x957=0
err="$(cd "$T" && "$PY" docs/graph/brief.py --role reviewer --kind recheck --spawn-id o.9.reviewer.57 --task t --route r --part rev.txt 2>&1 >/dev/null)" || true
grep -q '^model:' <<<"$err" && x957=1
err2="$(cd "$T" && "$PY" docs/graph/brief.py --role reviewer --kind recheck --spawn-id o.9.reviewer.58 --task t --route r --part rev-ui.txt 2>&1 >/dev/null)" || true
grep -q '^model: sonnet (reviewer recheck' <<<"$err2" || x957=1
err3="$(cd "$T" && "$PY" docs/graph/brief.py --role reviewer --kind recheck --spawn-id o.9.reviewer.59 --task t --route r --part part.txt 2>&1 >/dev/null)" || true
grep -q '^model:' <<<"$err3" && x957=1                      # no path known: the stronger class stays
mkdir -p "$T2/src"; echo x > "$T2/src/a.py"; printf 'Re-check src/a.py.\n' > "$T2/rc.txt"
err4="$(cd "$T2" && "$PY" docs/graph/brief.py --role reviewer --kind recheck --spawn-id o.9.reviewer.60 --task t --route r --part rc.txt 2>&1 >/dev/null)" || true
grep -q '^model:' <<<"$err4" && x957=1                      # a plant that marks no trust path: the stronger class stays
rm -rf "$T2/src" "$T2/rc.txt"; rm -f "$T2/docs/graph/plans/spawns.jsonl"
# the trust-path recheck owes the security pass, as any trust-path review does
(cd "$T" && "$PY" docs/graph/brief.py --role security --spawn-id o.9.security.57 --task t --route r --part rev.txt >/dev/null 2>&1) || x957=1
[[ $x957 == 0 ]] && ok "X957 TRUST_REVIEW_KEEPS_ITS_DEFINITION_CLASS: a recheck over a trust path, over no known path, or in a plant that marks no trust path prints no cheaper class; off a marked trust path, the row's class" \
  || bad "X957 TRUST_REVIEW_KEEPS_ITS_DEFINITION_CLASS" "trust: $err / ui: $err2"
rm -rf "$T/app" "$T/docs/graph/nodes/crosscut.gate.md"
# X505 TOKEN_LEDGER_RECORDS_HOST_USAGE: host usage per spawn_id, beside the
# spawn log, stored as given or `not recorded`; refusals leave it unchanged
x505=0; TL="$T/docs/graph/plans/tokens.jsonl"
tok() { (cd "$T" && "$PY" docs/graph/brief.py "$@"); }
out="$(echo '{"input": 12, "cache_write": 300, "cache_write_5m": 200, "cache_write_1h": 100, "cache_read": 9000, "output": 40, "model": "m-1", "source": "usage file"}' \
  | tok --tokens o.9.reviewer.1 --usage - 2>&1)" || { bad "X505 TOKEN_LEDGER_RECORDS_HOST_USAGE" "full usage: $out"; x505=1; }
[[ "$out" == "tokens: o.9.reviewer.1 — m-1 — input 12, cache write 300 (5m 200, 1h 100), cache read 9000, output 40 — source: usage file" ]] \
  || { bad "X505 TOKEN_LEDGER_RECORDS_HOST_USAGE" "stdout: $out"; x505=1; }
echo '{"output": 7, "model": "m-2"}' > "$T/partial.json"
tok --tokens o.9.reviewer.2 --usage partial.json >/dev/null 2>&1 || { bad "X505 TOKEN_LEDGER_RECORDS_HOST_USAGE" "partial refused"; x505=1; }
echo '{}' | tok --tokens o.9.security.3 --usage - >/dev/null 2>&1 || { bad "X505 TOKEN_LEDGER_RECORDS_HOST_USAGE" "empty refused"; x505=1; }
"$PY" - "$TL" <<'PY' || { bad "X505 TOKEN_LEDGER_RECORDS_HOST_USAGE" "ledger rows"; x505=1; }
import json, sys
rows = [json.loads(l) for l in open(sys.argv[1])]
keys = ["spawn_id", "model", "input", "cache_write", "cache_write_5m", "cache_write_1h", "cache_read", "output", "source"]
assert all(sorted(r) == sorted(keys) for r in rows), rows
by = {r["spawn_id"]: r for r in rows}
assert by["o.9.reviewer.1"]["cache_write_1h"] == 100 and by["o.9.reviewer.1"]["input"] == 12, by
NR = "not recorded"
assert by["o.9.reviewer.2"]["output"] == 7 and by["o.9.reviewer.2"]["input"] == NR and by["o.9.reviewer.2"]["source"] == NR, by
assert all(by["o.9.security.3"][k] == NR for k in keys[1:]), by
PY
before="$(cat "$TL")"
for row in "unknown|nobody.1|{}|not in the spawn log" "again|o.9.reviewer.1|{}|already" \
           "frac|orchestrator.3.tester.1|{\"input\": 1.5}|whole number" "key|orchestrator.3.tester.1|{\"price\": 3}|price"; do
  IFS='|' read -r n sid js want <<<"$row"
  rc=0; msg="$(echo "$js" | tok --tokens "$sid" --usage - 2>&1)" || rc=$?
  [[ $rc -eq 2 ]] && grep -q "$want" <<<"$msg" || { bad "X505 TOKEN_LEDGER_RECORDS_HOST_USAGE" "$n: rc $rc: $msg"; x505=1; }
done
[[ "$(cat "$TL")" == "$before" ]] || { bad "X505 TOKEN_LEDGER_RECORDS_HOST_USAGE" "a refusal changed the ledger"; x505=1; }
[[ $x505 == 0 ]] && ok "X505 TOKEN_LEDGER_RECORDS_HOST_USAGE: full, partial and empty usage stored as given or not recorded; refusals leave the ledger unchanged"
# X506 TOKEN_LEDGER_READS_A_CLAUDE_CODE_TRANSCRIPT: one count per message id
# (its last record), the 5m and 1h writes apart, a synthetic record ignored
x506=0
u() { printf '{"type":"assistant","message":{"id":"%s","model":"%s","usage":{"input_tokens":%s,"cache_creation_input_tokens":%s,"cache_read_input_tokens":%s,"output_tokens":%s,"cache_creation":{"ephemeral_5m_input_tokens":%s,"ephemeral_1h_input_tokens":%s}}}}\n' "$@"; }
{ echo '{"type":"user","message":{"role":"user","content":"go"}}'
  u m1 claude-x 2 100 0 5 100 0; u m1 claude-x 2 100 0 551 100 0
  u m2 claude-x 3 10 100 20 0 10; u s1 '<synthetic>' 0 0 0 0 0 0; } > "$T/agent-a1.jsonl"
out="$(tok --tokens orchestrator.3.tester.1 --transcript agent-a1.jsonl 2>&1)" || { bad "X506 TOKEN_LEDGER_READS_A_CLAUDE_CODE_TRANSCRIPT" "$out"; x506=1; }
[[ "$out" == "tokens: orchestrator.3.tester.1 — claude-x — input 5, cache write 110 (5m 100, 1h 10), cache read 100, output 571 — source: claude-code transcript" ]] \
  || { bad "X506 TOKEN_LEDGER_READS_A_CLAUDE_CODE_TRANSCRIPT" "stdout: $out"; x506=1; }
(cd "$T" && "$PY" docs/graph/brief.py --role tester --spawn-id o.9.tester.7 --task t --route r --effort "low (x)" --part part.txt >/dev/null 2>&1) || true
echo '{"type":"user","message":{"role":"user","content":"go"}}' > "$T/agent-a2.jsonl"
out="$(tok --tokens o.9.tester.7 --transcript agent-a2.jsonl 2>&1)" || { bad "X506 TOKEN_LEDGER_READS_A_CLAUDE_CODE_TRANSCRIPT" "$out"; x506=1; }
[[ "$out" == "tokens: o.9.tester.7 — not recorded — input not recorded, cache write not recorded (5m not recorded, 1h not recorded), cache read not recorded, output not recorded — source: claude-code transcript" ]] \
  || { bad "X506 TOKEN_LEDGER_READS_A_CLAUDE_CODE_TRANSCRIPT" "no usage: $out"; x506=1; }
[[ $x506 == 0 ]] && ok "X506 TOKEN_LEDGER_READS_A_CLAUDE_CODE_TRANSCRIPT: one count per message id, 5m and 1h apart, no usage is not recorded"
# X951 TOKEN_LEDGER_RECORDS_A_UNIT_IN_ONE_CALL: every logged spawn with a
# transcript naming it once gets its row in one call; one with none, or with
# several, stays unrecorded and is named, and a second call adds nothing
x951=0
mkdir "$T/tr"
for n in 61 62 63; do (cd "$T" && "$PY" docs/graph/brief.py --role tester --spawn-id o.9.tester.$n --task t --route r --effort "low (x)" --part part.txt >/dev/null 2>&1) || true; done
{ printf '{"type":"user","message":{"role":"user","content":"You are `tester`, a CYPRESS specialist. spawn_id: o.9.tester.61"}}\n'; u m1 claude-x 2 100 0 5 100 0; } > "$T/tr/agent-b1.jsonl"
{ printf '{"type":"user","message":{"role":"user","content":"You are `tester`, a CYPRESS specialist. spawn_id: o.9.tester.62"}}\n'; u m1 claude-x 1 0 0 1 0 0; } > "$T/tr/agent-b2.jsonl"
{ printf '{"type":"user","message":{"role":"user","content":"You are `tester`, a CYPRESS specialist. spawn_id: o.9.tester.62"}}\n'; u m1 claude-x 1 0 0 1 0 0; } > "$T/tr/agent-b3.jsonl"
{ printf '{"type":"user","message":{"role":"user","content":"You are `reviewer`, a CYPRESS specialist. spawn_id: o.9.reviewer.99. Read the handback of spawn_id: o.9.tester.61"}}\n'; printf '{"type":"user","message":{"role":"user","content":"more"}}\n'; u m1 claude-x 1 0 0 1 0 0; } > "$T/tr/agent-b4.jsonl"
out="$(tok --tokens-all tr 2>&1)" || { bad "X951 TOKEN_LEDGER_RECORDS_A_UNIT_IN_ONE_CALL" "$out"; x951=1; }
grep -q '"spawn_id": "o.9.tester.61"' "$TL" && ! grep -q '"spawn_id": "o.9.tester.62"' "$TL" && ! grep -q '"spawn_id": "o.9.tester.63"' "$TL" || x951=1
grep -q 'o.9.tester.62 (several transcripts)' <<<"$out" && grep -q 'o.9.tester.63 (no transcript)' <<<"$out" || x951=1
out2="$(tok --tokens-all tr 2>&1)"; grep -q '^tokens: recorded 0 of ' <<<"$out2" && grep -q '^tokens: recorded 1 of ' <<<"$out" || x951=1
[[ $x951 == 0 ]] && ok "X951 TOKEN_LEDGER_RECORDS_A_UNIT_IN_ONE_CALL: one call records every spawn a transcript names once; the others are named, never estimated" \
  || bad "X951 TOKEN_LEDGER_RECORDS_A_UNIT_IN_ONE_CALL" "$out / $out2"
# X952 BRIEF_RECORDS_DIRECT_EXECUTION_AS_THE_SESSION: a unit the session
# executed itself is logged under role `session` with its file, printed as
# produced_by: session and counted apart from every spawn; a file on a trust path
# is refused; --log blocks until a reviewer spawn follows the direct edit
x952=0
printf -- '---\nid: crosscut.gate\ntier: 2\ntrust: true\nkind: crosscut\norigin: project\ntitle: gate\nowns:\n  - gate.menu\nload_when:\n  - "app/trusted/**"\nest_tokens: 100\n---\n\nGate.\n' \
  > "$T/docs/graph/nodes/crosscut.gate.md"
sp0="$(cd "$T" && "$PY" docs/graph/brief.py --log 2>/dev/null | grep '^- Spawns:' | sed 's/^- Spawns: \([0-9]*\) .*/\1/' || true)"
out="$(cd "$T" && "$PY" docs/graph/brief.py --direct "rename the retry flag in ci.yml" --why "one declarative file, off trust paths, no spec" --file ci.yml 2>&1)" || x952=1
[[ "$out" == "direct.1 — produced_by: session — route: direct: one declarative file, off trust paths, no spec" ]] || x952=1
rc=0; log="$(cd "$T" && "$PY" docs/graph/brief.py --log 2>"$T/err952")" || rc=$?
grep -q '^- direct.1 — produced_by: session — route: direct: one declarative' <<<"$log" || x952=1
grep -q "^- Spawns: $sp0 (.*session×1 direct, no spawn)" <<<"$log" || x952=1
[[ $rc -eq 1 ]] && grep -q '^BLOCK: direct.1 is a direct edit of ci.yml and no reviewer spawn follows it' "$T/err952" || x952=1
(cd "$T" && "$PY" docs/graph/brief.py --role reviewer --kind recheck --spawn-id o.9.reviewer.52 --task t --route r --part rev-ui.txt >/dev/null 2>&1) || x952=1
(cd "$T" && "$PY" docs/graph/brief.py --log 2>&1 >/dev/null) | grep -q '^BLOCK: direct.1' && x952=1
rc=0; err="$(cd "$T" && "$PY" docs/graph/brief.py --direct "edit the session" --why "w" --file app/trusted/session.py 2>&1)" || rc=$?
[[ $rc -eq 2 ]] && grep -q '^brief: --direct refused for app/trusted/session.py' <<<"$err" || x952=1
(cd "$T" && "$PY" docs/graph/brief.py --direct "x" --why " " --file ci.yml >/dev/null 2>&1) && x952=1
# the owner's own order opens a surface the session may not take by itself, and owes no reviewer
cp "$T/docs/graph/plans/spawns.jsonl" "$T/spawns.pre-order"
out="$(cd "$T" && "$PY" docs/graph/brief.py --direct "edit the session" --why "the owner said so" --file app/trusted/session.py \
       --owner-order "do it yourself" 2>&1)" || x952=1
grep -q 'owner order: do it yourself' <<<"$out" || x952=1
(cd "$T" && "$PY" docs/graph/brief.py --log 2>&1) | grep -q 'BLOCK: direct.[0-9]* is a direct edit of app/trusted/session.py' && x952=1
cp "$T/spawns.pre-order" "$T/docs/graph/plans/spawns.jsonl"
rm -f "$T/docs/graph/nodes/crosscut.gate.md"
[[ $x952 == 0 ]] && ok "X952 BRIEF_RECORDS_DIRECT_EXECUTION_AS_THE_SESSION: in-session work is logged under role session with its file and not counted as a spawn; a trust-path file is refused; --log blocks until a reviewer follows" \
  || bad "X952 BRIEF_RECORDS_DIRECT_EXECUTION_AS_THE_SESSION" "$out / $(cat "$T/err952")"

# X953 BRIEF_BINDS_A_PRECOMPUTED_ROUTE: a brief carries the router's result once,
# bound by a fingerprint to the task line, the role and the graph; --route-check
# says ok for the same task, role and graph and names stale or mismatch otherwise
x953=0
TASK="write a python test for retry backoff in retry/backoff.py"
brief953="$(cd "$T" && "$PY" docs/graph/brief.py --role tester --spawn-id o.9.tester.70 --task "$TASK" --route r --effort "low (x)" --part part.txt 2>/dev/null)"
fp="$(sed -n 's/^- fingerprint: \([0-9a-f]\{16\}\)$/\1/p' <<<"$brief953")"
[[ -n "$fp" ]] && grep -q '^- load: .*protocol.test-first' <<<"$brief953" || x953=1
rc() { (cd "$T" && "$PY" docs/graph/brief.py --route-check "$1" --task "$2" --role "$3" 2>&1); }
[[ "$(rc "$fp" "$TASK" tester)" == "route ok" ]] || x953=1
grep -q '^route mismatch' <<<"$(rc "$fp" "another task" tester)" || x953=1
grep -q '^route mismatch' <<<"$(rc "$fp" "$TASK" reviewer)" || x953=1
grep -q '^route stale: no spawn' <<<"$(rc 0123456789abcdef "$TASK" tester)" || x953=1
printf '\nA new line.\n' >> "$T/docs/graph/protocols/test-first.md"
grep -q '^route stale: the graph changed' <<<"$(rc "$fp" "$TASK" tester)" || x953=1
"$PY" - "$T/docs/graph/plans/spawns.jsonl" <<'PY' || x953=1
import json, sys
rows = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
r = [x for x in rows if x["spawn_id"] == "o.9.tester.70"][0]
assert len(r["route_fp"]) == 16 and "protocol.test-first" in r["route_load"]
PY
# A nested plan writes beside itself. Follow the emitted route-check, not
# a guessed default log. A graph change must still invalidate the route.
"$PY" - "$T" <<'PY' || x953=1
import json, pathlib, re, shlex, subprocess, sys
root = pathlib.Path(sys.argv[1])
plan = "docs/graph/plans/team one's/grill.md"
task = "write a python test for retry backoff in retry/backoff.py"
def invoke(*args):
    return subprocess.run([sys.executable, *args], cwd=root, capture_output=True, text=True)
p = invoke("docs/graph/brief.py", "--role", "tester", "--spawn-id", "nested", "--task", task,
           "--route", "r", "--effort", "low (x)", "--part", "part.txt", "--plan", plan)
assert p.returncode == 0, p.stderr
line = next(line for line in p.stdout.splitlines() if "brief.py --route-check" in line)
args = shlex.split(line.split("`")[1].replace("<exact task line>", task))
assert args[:2] == ["python3", "docs/graph/brief.py"]
assert "--plan" in args and args[args.index("--plan")+1] == plan, line
assert invoke(*args[1:]).stdout.strip() == "route ok"
with (root/"docs/graph/protocols/test-first.md").open("a") as f:
    f.write("\nChange after composition.\n")
assert invoke(*args[1:]).stdout.startswith("route stale: the graph changed")
PY
[[ $x953 == 0 ]] && ok "X953 BRIEF_BINDS_A_PRECOMPUTED_ROUTE: the brief carries one fingerprinted route; a changed task line, role or graph is named and sends the worker back to its own route" \
  || bad "X953 BRIEF_BINDS_A_PRECOMPUTED_ROUTE" "$fp"
# X950 TOKEN_LEDGER_READS_A_REAL_SUBAGENT_TRANSCRIPT: the reader's sums over a
# redacted real Claude Code subagent transcript (13 records, 7 messages, one
# message streamed as up to three records) equal the totals computed apart from
# the tool: last record per message id, ids, model and usage only
x950=0
cp "$ROOT/tests/fixtures/brief-log/real-subagent-transcript.jsonl" "$T/agent-real.jsonl"
(cd "$T" && "$PY" docs/graph/brief.py --role tester --spawn-id o.9.tester.50 --task t --route r --effort "low (x)" --part part.txt >/dev/null 2>&1) || true
out="$(tok --tokens o.9.tester.50 --transcript agent-real.jsonl 2>&1)" || { bad "X950 TOKEN_LEDGER_READS_A_REAL_SUBAGENT_TRANSCRIPT" "$out"; x950=1; }
[[ "$out" == "tokens: o.9.tester.50 — claude-sonnet-5-5 — input 14, cache write 41153 (5m 41153, 1h 0), cache read 225501, output 4384 — source: claude-code transcript" ]] \
  || { bad "X950 TOKEN_LEDGER_READS_A_REAL_SUBAGENT_TRANSCRIPT" "stdout: $out"; x950=1; }
[[ $x950 == 0 ]] && ok "X950 TOKEN_LEDGER_READS_A_REAL_SUBAGENT_TRANSCRIPT: the sums over a real subagent transcript equal the independently computed totals"
# X505/X506 malformed input: a transcript line that is not an object is
# skipped; a ledger line that is not JSON refuses --tokens with one line, exit 2
x507=0
for i in 8 9; do (cd "$T" && "$PY" docs/graph/brief.py --role tester --spawn-id o.9.tester.$i --task t --route r --effort "low (x)" --part part.txt >/dev/null 2>&1) || true; done
{ echo '5'; echo '[1]'; u m3 claude-x 2 0 0 1 0 0; } > "$T/agent-a3.jsonl"
rc=0; out="$(tok --tokens o.9.tester.8 --transcript agent-a3.jsonl 2>&1)" || rc=$?
[[ $rc -eq 0 ]] && grep -q '^tokens: o.9.tester.8 — claude-x — input 2,' <<<"$out" \
  || { bad "X506 TOKEN_LEDGER_READS_A_CLAUDE_CODE_TRANSCRIPT" "non-object line: rc $rc: $out"; x507=1; }
held="$(cat "$TL")"; printf '{"spawn_id": "o.9.x"\n' >> "$TL"
rc=0; out="$(echo '{}' | tok --tokens o.9.tester.9 --usage - 2>"$T/err")" || rc=$?
[[ $rc -eq 2 && -z "$out" && $(wc -l <"$T/err") -eq 1 ]] && grep -q '^brief: .*tokens.jsonl.* line ' "$T/err" \
  || { bad "X505 TOKEN_LEDGER_RECORDS_HOST_USAGE" "malformed ledger: rc $rc: $(cat "$T/err")"; x507=1; }
printf '%s\n' "$held" > "$TL"
[[ $x507 == 0 ]] && ok "X505/X506 malformed input: a non-object transcript line is skipped; a malformed ledger line refuses with one line, exit 2"
# X515 BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS: the Spawns, Serial waits and
# Tokens lines from a hand spawn log and ledger, byte for byte, and they pass
# session-metrics.py unchanged beside the lead's own lines
x515=0; FB="$ROOT/tests/fixtures/brief-log"; E5="$T/docs/graph/plans/e5"
mkdir -p "$E5"; cp "$FB/spawns.jsonl" "$FB/tokens.jsonl" "$E5/"
rc=0; got="$(cd "$T" && "$PY" docs/graph/brief.py --log --plan "$E5/grill.md" 2>&1)" || rc=$?
[[ $rc -eq 0 && "$got" == "$(cat "$FB/log.out")" ]] || { bad "X515 BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS" "rc $rc: $got"; x515=1; }
{ printf '# Changelog\n\n## T2 delivery — e5 — 2026-11-10\n\n### Session metrics\n'
  printf -- '- Tier: T2 covered (reclassified: none)\n- Route bands: GREEN×1 HIGH×1 — overrides: none\n'
  printf -- '- Retries: none\n- Gates: 3 run, 0 failed\n- Full-suite runs: 1 (0 red)\n- Overflow notes: none\n'
  printf -- '- Quality: review Critical 0, Major 0; no mutation pass\n'
  grep -E '^- (Spawns|Serial waits|Tokens):' <<<"$got"; } > "$T/e5-changelog.md"
m="$(cd "$T" && "$PY" docs/graph/session-metrics.py --since 2026-11-10 --changelog e5-changelog.md 2>&1)" \
  && grep -q '^session metrics: PASS' <<<"$m" || { bad "X515 BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS" "reader: $m"; x515=1; }
rm "$E5/tokens.jsonl"
got="$(cd "$T" && "$PY" docs/graph/brief.py --log --plan "$E5/grill.md" 2>/dev/null | tail -1)"
[[ "$got" == "- Tokens: not recorded: no spawn has a record in the token ledger tokens.jsonl" ]] \
  || { bad "X515 BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS" "no ledger: $got"; x515=1; }
printf '{"spawn_id": "orchestrator.1"\n' > "$E5/tokens.jsonl"
got="$(cd "$T" && "$PY" docs/graph/brief.py --log --plan "$E5/grill.md" 2>/dev/null | tail -1)"
[[ "$got" == "- Tokens: not recorded: tokens.jsonl line 1 is not a JSON record" ]] \
  || { bad "X515 BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS" "bad ledger: $got"; x515=1; }
rc=0; got="$(cd "$T" && "$PY" docs/graph/brief.py --log --plan "$T/docs/graph/plans/e5none/grill.md" 2>&1)" || rc=$?
[[ $rc -eq 1 && "$got" == "brief: no spawns logged at $T/docs/graph/plans/e5none/spawns.jsonl" ]] \
  || { bad "X515 BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS" "empty log: rc $rc: $got"; x515=1; }
[[ $x515 == 0 ]] && ok "X515 BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS: Spawns, Serial waits and Tokens print from the log and ledger and pass the reader unchanged"
# X516 BRIEF_NOTICES_AN_UNDERSIZED_BATCH: one notice, logged, only for an
# undersized batch while more of its phase is ready; never a refusal
x516=0; FC="$ROOT/tests/fixtures/cycle"; mkdir -p "$T/tests"; cp "$FC"/files/tests/* "$T/tests/"
e6() {  # e6 DIR ROLE INCREMENTS [extra flags] -> stderr of the composition
  local d="$T/docs/graph/plans/$1"; mkdir -p "$d"; [[ -f "$d/grill.md" ]] || cp "$FC/grill.md" "$d/grill.md"
  (cd "$T" && "$PY" docs/graph/brief.py --role "$2" --spawn-id "$1.$2" --task "the batch" --route r --effort "low (x)" \
     --part part.txt --plan "$d/grill.md" --unit u --increments "$3" "${@:4}" 2>&1 >/dev/null)
}
notice() { grep '^brief: batch notice' <<<"$1" || true; }
n="$(notice "$(e6 e6a tester 1)")"
[[ "$n" == "brief: batch notice — increment 1 is 1 of the batch table's 7 for RED low; ready to join it: 2, 8 (delegation.effort-scale)" ]] \
  || { bad "X516 BRIEF_NOTICES_AN_UNDERSIZED_BATCH" "undersized: $n"; x516=1; }
"$PY" - "$T/docs/graph/plans/e6a/spawns.jsonl" "$n" <<'PY' || { bad "X516 BRIEF_NOTICES_AN_UNDERSIZED_BATCH" "not logged"; x516=1; }
import json, sys
r = [json.loads(l) for l in open(sys.argv[1])][-1]
assert r["notice"] == sys.argv[2][len("brief: "):], r
PY
[[ -z "$(notice "$(e6 e6b tester 1,2,8)")" ]] || { bad "X516 BRIEF_NOTICES_AN_UNDERSIZED_BATCH" "exact batch noticed"; x516=1; }
mkdir -p "$T/docs/graph/plans/e6c"; cp "$FC/grill.md" "$T/docs/graph/plans/e6c/grill.md"
(cd "$T" && "$PY" docs/graph/cycle.py record-red 1 --unit u --plan docs/graph/plans/e6c/grill.md --file tests/test_alpha.sh --test a.1 >/dev/null \
  && "$PY" docs/graph/cycle.py record-red 2 --unit u --plan docs/graph/plans/e6c/grill.md --file tests/test_beta.sh --test b.1 >/dev/null) \
  || { bad "X516 BRIEF_NOTICES_AN_UNDERSIZED_BATCH" "record-red"; x516=1; }
cp -R "$T/docs/graph/plans/e6c" "$T/docs/graph/plans/e6d"
[[ -z "$(notice "$(e6 e6c implementer 3 --security-path)")" ]] || { bad "X516 BRIEF_NOTICES_AN_UNDERSIZED_BATCH" "security batch of one noticed"; x516=1; }
[[ -z "$(notice "$(e6 e6d implementer 3 --alone concurrency)")" ]] || { bad "X516 BRIEF_NOTICES_AN_UNDERSIZED_BATCH" "concurrency batch of one noticed"; x516=1; }
mkdir -p "$T/docs/graph/plans/e6e"; cp "$FC/grill.md" "$T/docs/graph/plans/e6e/grill.md"
(cd "$T" && "$PY" docs/graph/cycle.py record-red 1 --unit u --plan docs/graph/plans/e6e/grill.md --file tests/test_alpha.sh --test a.1 >/dev/null)
rc=0; msg="$(e6 e6e implementer 3)" || rc=$?
[[ $rc -eq 0 && -z "$(notice "$msg")" ]] || { bad "X516 BRIEF_NOTICES_AN_UNDERSIZED_BATCH" "nothing else ready: rc $rc: $msg"; x516=1; }
! grep -q '"notice"' "$T/docs/graph/plans/e6e/spawns.jsonl" || { bad "X516 BRIEF_NOTICES_AN_UNDERSIZED_BATCH" "an empty notice was logged"; x516=1; }
rc=0; msg="$(e6 e6f tester 99)" || rc=$?
[[ $rc -eq 0 ]] && grep -q '^brief: batch notice skipped — ' <<<"$msg" || { bad "X516 BRIEF_NOTICES_AN_UNDERSIZED_BATCH" "unknown increment blocked: rc $rc: $msg"; x516=1; }
[[ $x516 == 0 ]] && ok "X516 BRIEF_NOTICES_AN_UNDERSIZED_BATCH: an undersized batch with more ready notices once and logs it; exact, security, concurrency and nothing-else-ready do not"
# X545 BRIEF_NAMES_THE_EVIDENCE_A_RUN_OR_REVIEW_OWES: an increment whose §9 row
# carries Run: or Review: puts the evidence it owes under the handback block
x545=0; d="$T/docs/graph/plans/e7"; mkdir -p "$d"
"$PY" - "$FC/grill.md" "$d/grill.md" <<'PY'
import sys
t = open(sys.argv[1]).read()
t = t.replace("- Phase: GREEN", "- Run: `make build && grep -c Send dist/index.html`\n- Phase: GREEN", 1)
t = t.replace("- Phase: prose", "- Review (names what the reviewer confirms): the guide's wording\n- Phase: prose", 1)
t = t.replace("### Increment 8 ", """### Increment 7b2 — check the guide
- Files touched: `docs/guide.md`
- Spec contracts: none
- Run: `make build && grep -c Send dist/index.html`
- Review: the guide's wording
- Gate: `make docs`
- Phase: prose
- Depends on: none

### Increment 8 """)
open(sys.argv[2], "w").write(t)
PY
ev() { (cd "$T" && "$PY" docs/graph/brief.py --role "$1" --spawn-id "e7.$1.$2" --task t --route r --effort "low (x)" \
     --part part.txt --plan "$d/grill.md" --unit u --increments "$2" 2>/dev/null); }
got="$(ev implementer 3)"
[[ "$(sed -n '/^## Handback/,$p' <<<"$got" | grep -c '^## Evidence this hand-back owes')" == 1 ]] \
  && [[ $(grep -cF 'make build && grep -c Send' <<<"$got") == 1 ]] \
  && grep -qxF 'evidence: Tests to write: none — increment 1 wrote them' <<<"$got" \
  && grep -qF -- '- increment 3 runs `make build && grep -c Send dist/index.html`: put that command and its result under `gates:` executed' <<<"$got" \
  || { bad "X545 BRIEF_NAMES_THE_EVIDENCE_A_RUN_OR_REVIEW_OWES" "run: $(tail -4 <<<"$got")"; x545=1; }
got="$(ev reviewer 7)"
grep -qF -- "- increment 7 is reviewed for the guide's wording: confirm it, or name what fails it, in the report body" <<<"$got" \
  || { bad "X545 BRIEF_NAMES_THE_EVIDENCE_A_RUN_OR_REVIEW_OWES" "review: $(tail -4 <<<"$got")"; x545=1; }
! grep -q 'Evidence this hand-back owes' <<<"$(ev tester 1)" || { bad "X545 BRIEF_NAMES_THE_EVIDENCE_A_RUN_OR_REVIEW_OWES" "a RED increment got the section"; x545=1; }
# The same value on two rows still binds twice. A row with only Run and Review
# must never say it has no evidence. Standalone sheets have no handback.
got="$(ev implementer 3,7,7b2)"
[[ $(grep -cF 'make build && grep -c Send' <<<"$got") == 2 && $(grep -cF "the guide's wording" <<<"$got") == 2 ]] \
  && grep -q '^[-] increment 3 runs ' <<<"$got" && grep -q '^[-] increment 7 is reviewed for ' <<<"$got" \
  && grep -q '^[-] increment 7b2 runs ' <<<"$got" && grep -q '^[-] increment 7b2 is reviewed for ' <<<"$got" \
  && ! grep -q 'evidence: the row names none' <<<"$got" \
  || { bad "X545 writer evidence per row" "$(tail -12 <<<"$got")"; x545=1; }
sheet="$(cd "$T" && "$PY" docs/graph/cycle.py sheet 7b2 --unit u --plan "$d/grill.md")"
grep -q '^evidence: Run: .*Send dist/index.html.*; Review: the guide' <<<"$sheet" \
  || { bad "X545 standalone evidence" "$sheet"; x545=1; }
# An earlier engine can leave the handback empty or return a different
# field. The cycle still projects the plan through the installed template.
gl="$T/docs/graph/grill-lint.py"; mv "$gl" "$T/grill.saved"
got="$(ev implementer 7b2)"
grep -qxF "$(grep '^evidence:' <<<"$sheet")" <<<"$got" && ! grep -q '^## Evidence' <<<"$got" \
  || { bad "X545 no handback evidence" "$(tail -10 <<<"$got")"; x545=1; }
cp "$T/grill.saved" "$gl"
cat >> "$gl" <<'PY'
del pack
def fields(block):
    return {"Run": "`make build`"} if "make docs" in block else {}
PY
got="$(ev implementer 3,7b2)"
mv "$T/grill.saved" "$gl"
grep -q '^[-] increment 7b2 runs `make build`:' <<<"$got" \
  && [[ $(grep -c '^evidence: .*Run: .*Send dist/index.html' <<<"$got") == 2 ]] \
  && grep -qxF "$(grep '^evidence:' <<<"$sheet")" <<<"$got" \
  || { bad "X545 partial handback evidence" "$(tail -15 <<<"$got")"; x545=1; }
[[ $x545 == 0 ]] && ok "X545 BRIEF_NAMES_THE_EVIDENCE_A_RUN_OR_REVIEW_OWES: a Run: or Review: increment's brief names the evidence its hand-back owes; a RED increment's does not"
# A shared contract gets one read per worker. The row-specific obligations
# and independent review remain visible, including non-spec work in a batch.
"$PY" - "$d/grill.md" <<'PY'
from pathlib import Path
import sys
p = Path(sys.argv[1])
p.write_text(p.read_text().replace("SPEC-0001/BETA", "SPEC-0001/ALPHA, SPEC-0001/BETA"))
PY
for role in implementer tester reviewer security; do
    case "$role" in tester) nums=1,2;; *) nums=3,4;; esac
    got="$(ev "$role" "$nums")"
    [[ $(grep -c 'spec-lint.py --slice --refs --body ' <<<"$got") == 1 ]] \
        && grep -q 'spec-lint.py --slice --refs --body ALPHA BETA$' <<<"$got" \
        && ! grep -q 'spec-lint.py --slice .*GAMMA' <<<"$got" \
        || bad "batch contracts $role" "$(grep 'contracts:' <<<"$got")"
    case "$role" in
      reviewer|security) ! grep -q '^authored part:' <<<"$got" || bad "review independence" "$role" ;;
      *) [[ $(grep -c '^build sheet: increment' <<<"$got") == 2 && $(grep -c '^gate:' <<<"$got") == 2 ]] \
        || bad "batch retains both gates" "$role" ;;
    esac
done
got="$(ev reviewer 3,7)"
grep -q 'contracts: .*--body ALPHA$' <<<"$got" && grep -q 'increment 7.*none' <<<"$got" \
    && grep -q "is reviewed for the guide's wording" <<<"$got" || bad "mixed batch" "$(tail -12 <<<"$got")"

# X517 BRIEF_DERIVES_THE_MODEL_CLASS: the class table beside the effort table
# reproduces each role's `model:`, so every role and kind composes the brief it
# composed before the table existed (hashes captured from the prior tip); a row
# changed to another class adds one Model line
x517=0
printf 'Do the task.\n' > "$T2/part.txt"
"$PY" - "$T2/docs/graph/brief.py" "$ROOT/tests/fixtures/brief-class/before.sha256" "$T2" "$PY" <<'PY' || x517=1
import hashlib, importlib.util, subprocess, sys
b, want, root, py = sys.argv[1:]
s = importlib.util.spec_from_file_location("brief", b); m = importlib.util.module_from_spec(s); s.loader.exec_module(m)
rows = m.effort_rows()
classes = m.class_rows() if hasattr(m, "class_rows") else {}
for role, kind in sorted(rows):
    if classes.get((role, kind)) is None:
        print(f"  X517 BRIEF_DERIVES_THE_MODEL_CLASS — FAIL: no class row for {role} {kind}")
        sys.exit(1)
got = []
for role, kind in sorted(rows):
    r = subprocess.run([py, "docs/graph/brief.py", "--role", role, "--kind", kind, "--label", "medium",
                        "--spawn-id", f"o.c.{role}.{kind}", "--task", "t", "--route", "r", "--part", "part.txt"],
                       cwd=root, capture_output=True, text=True)
    out = r.stdout + r.stderr + ("" if r.returncode == 0 else f"exit {r.returncode}\n")
    got.append(f"{hashlib.sha256(out.encode()).hexdigest()}  {role} {kind}")
exp = open(want).read().split("\n")[:-1]
diff = sorted(set(got) ^ set(exp))
if diff:
    print("  X517 BRIEF_DERIVES_THE_MODEL_CLASS — FAIL: output changed for " + "; ".join(diff))
    sys.exit(1)
PY
N="$T2/docs/graph/method/delegation-model-classes.md"; cp "$N" "$T2/node.bak"
"$PY" - "$N" <<'PY' || x517=1
import re, sys
p = sys.argv[1]; t = open(p).read()
t, n = re.subn(r"^\| implementer \| `fix` \| opus \|$", "| implementer | `fix` | sonnet |", t, flags=re.M)
open(p, "w").write(t)
sys.exit(0 if n == 1 else 1)
PY
err="$(cd "$T2" && "$PY" docs/graph/brief.py --role implementer --kind fix --spawn-id o.x517.m --task t --route r \
       --part part.txt --out docs/graph/plans/x517.md 2>&1 >/dev/null)" || x517=1
[[ "$(grep -c '^Model: sonnet (implementer fix, definition default opus)$' "$T2/docs/graph/plans/x517.md" 2>/dev/null)" == 1 ]] \
  && [[ "$(grep -c '^model: sonnet' <<<"$err")" == 1 ]] \
  || { bad "X517 BRIEF_DERIVES_THE_MODEL_CLASS" "changed row: want one Model line; stderr: $err"; x517=1; }
cp "$T2/node.bak" "$N"
[[ $x517 == 0 ]] && ok "X517 BRIEF_DERIVES_THE_MODEL_CLASS: every role and kind composes its prior brief byte for byte; a changed class row adds one Model line" \
  || bad "X517 BRIEF_DERIVES_THE_MODEL_CLASS" "see above"
# X570 to X575 (SPEC-0008): who writes the test. A low-band increment off trust
# paths composes one implementer brief (`--kind merged`); a trust path, a label
# above the band, stateful or concurrent code and a bug reproduction owe a tester
d="$T/docs/graph/plans/e8"; mkdir -p "$d" "$T/docs/graph/specs"
"$PY" - "$FC/grill.md" "$d/grill.md" <<'PY'
import sys
t = open(sys.argv[1]).read()
t = t.replace("- Files touched: `tests/test_delta.sh`\n- Tests to write (RED): delta.case_one\n- Rollback path: delete the test\n- Effort: low",
              "- Files touched: `tests/test_delta.sh`\n- Tests to write (RED): delta.case_one\n- Rollback path: delete the test\n- Effort: medium-low", 1)
inc = lambda n, title, slug, files, tests, effort, phase, dep: (
    f"### Increment {n} — {title}\n- Spec contracts: {slug}\n- Files touched: `{files}`\n- Tests to write (RED): {tests}\n"
    f"- Rollback path: revert\n- Effort: {effort}\n- Phase: {phase}\n- Depends on: {dep}\n\n")
extra = (inc(9, "RED vault", "SPEC-0001/VAULT", "tests/test_vault.sh", "vault.case_one", "low", "RED", "none")
         + inc(10, "GREEN vault", "SPEC-0001/VAULT", "app/vault/lock.py", "none — increment 9 wrote them", "low", "GREEN", "increment 9")
         + inc(11, "RED retry", "SPEC-0009/RETRY_IS_IDEMPOTENT", "tests/test_retry.sh",
               'SPEC-0009 §10 rows: "Retry after timeout double-charges"', "medium-low", "RED", "none")
         + inc(12, "reproduce and fix the empty-input crash", "none — contained lane (tiers.contained-lane)",
               "tests/test_parse.sh` and `app/parse.py", "parse.empty_input_regression", "low", "RED and GREEN", "none")
         + inc(13, "reproduce and fix the stale lock", "none — contained lane (tiers.contained-lane)",
               "tests/test_lock.sh` and `app/vault/lock.py", "lock.stale_regression", "low", "RED and GREEN", "none")
         + inc("12b3", "RED suffix", "SPEC-0001/ALPHA", "tests/test_suffix.sh",
               "suffix.case_one", "low", "RED", "none")
         + inc(14, "flip the stateful cache flag", "SPEC-0001/CACHE_FLAG", "app/cache.py",
               "none — run contract; proved by `make check`", "medium", "GREEN", "none"))
import re as _r
for k in (5, 6):      # above the band, whatever the band is moved to below `hard`
    t = _r.sub(rf"(### Increment {k} .*?- Effort: )[\w-]+", r"\1hard", t, count=1, flags=_r.S)
assert "### Increment 8" in t
open(sys.argv[2], "w").write(t.replace("## 15. Changelog", extra + "## 15. Changelog"))
PY
printf '# SPEC-0009\n\n## 10. Test mapping\n\n| Risk (what breaks, for whom) | Test (file::name, lowest level) | Covers | Origin | Status |\n|---|---|---|---|---|\n| Retry after timeout double-charges | tests/test_retry.sh::retry_is_idempotent | RETRY_IS_IDEMPOTENT | bug | pending |\n' \
  > "$T/docs/graph/specs/SPEC-0009-retry.md"
mg() {  # mg ID ROLE KIND INCREMENTS [extra] -> "rc|stderr" and the brief in $T/mg.out
  local rc=0 err
  err="$(cd "$T" && "$PY" docs/graph/brief.py --role "$2" --kind "$3" --spawn-id "e8.$1" --task t --route r \
         --part part.txt --plan "$d/grill.md" --unit u --increments "$4" "${@:5}" 2>&1 >"$T/mg.out")" || rc=$?
  printf '%s|%s' "$rc" "$err"
}
rc_of() { local g; g="$(mg "$@")"; printf '%s' "${g%%|*}"; }
WV="$T/docs/graph/nodes/crosscut.vault.md"
x571=0; got="$(mg 1 implementer merged 1,3)"
[[ "${got%%|*}" == 2 ]] && grep -q "increments 1,3 owe a tester RED spawn: the plant marks no trust path, so the doubt is read as one" <<<"$got" \
  || { bad "X571 TRUST_PATH_INCREMENT_OWES_A_TESTER" "no marking: $got"; x571=1; }
printf '# SPEC-0001\n\n## 0. Metadata\n- **Trust path:** no\n\n## 1. Summary\n' > "$T/docs/graph/specs/SPEC-0001-said.md"
[[ "$(rc_of 1b implementer merged 1,3)" == 0 ]] || { bad "X571 TRUST_PATH_INCREMENT_OWES_A_TESTER" "an unmarked plant ignores the spec's own Trust path: no"; x571=1; }
rm "$T/docs/graph/specs/SPEC-0001-said.md"
printf -- '---\nid: crosscut.vault\ntier: 2\ntrust: true\nkind: crosscut\norigin: project\ntitle: vault\nowns:\n  - vault.menu\nload_when:\n  - "app/vault/**"\nest_tokens: 100\n---\n\nVault.\n' > "$WV"
x570=0; got="$(mg 2 implementer merged 1,3)"
[[ "${got%%|*}" == 0 ]] && grep -qF "effort: low (implementer merged, label low)" <<<"$got" \
  && grep -q '^## One spawn: the test first, then the code' "$T/mg.out" \
  && grep -qF "write the test increment 1 cites and see it fail for the right reason before any code" "$T/mg.out" \
  && grep -qF "record both observations" "$T/mg.out" \
  || { bad "X570 LOW_BAND_INCREMENT_COMPOSES_ONE_IMPLEMENTER_BRIEF" "eligible: $got"; x570=1; }
"$PY" - "$d/spawns.jsonl" <<'PY' || { bad "X570 LOW_BAND_INCREMENT_COMPOSES_ONE_IMPLEMENTER_BRIEF" "merged not logged"; x570=1; }
import json, sys
r = [json.loads(l) for l in open(sys.argv[1])][-1]
assert r["spawn_id"] == "e8.2" and r["merged"] == [1, 3], r
PY
got="$(mg suffix implementer merged 12b3)"
[[ "${got%%|*}" == 0 ]] && grep -q 'increment 12b3' "$T/mg.out" && \
  "$PY" -c 'import json,sys; r=json.loads(open(sys.argv[1]).readlines()[-1]); assert r["increments"] == r["merged"] == ["12b3"]' "$d/spawns.jsonl" \
  || { bad "X570 lettered increment" "$got"; x570=1; }
got="$(cd "$T" && "$PY" docs/graph/brief.py --role implementer --kind merged --spawn-id e8.2b --task t --route r --part part.txt 2>&1 >/dev/null)" && rc=0 || rc=$?
[[ $rc == 2 ]] && grep -q "merged reads --increments" <<<"$got" || { bad "X570 LOW_BAND_INCREMENT_COMPOSES_ONE_IMPLEMENTER_BRIEF" "no increments: $rc $got"; x570=1; }
[[ $x570 == 0 ]] && ok "X570 LOW_BAND_INCREMENT_COMPOSES_ONE_IMPLEMENTER_BRIEF: a low-band increment off trust paths composes one implementer brief, RED seen first and both observations recorded, logged as merged"
got="$(mg 3 implementer merged 9,10)"
[[ "${got%%|*}" == 2 ]] && grep -q "increments 9,10 owe a tester RED spawn: on a trust path (app/vault/lock.py: crosscut.vault)" <<<"$got" \
  || { bad "X571 TRUST_PATH_INCREMENT_OWES_A_TESTER" "trust path: $got"; x571=1; }
got="$(mg 4 tester red 9 --label low)"
[[ "${got%%|*}" == 0 ]] && ! grep -q "one implementer spawn" <<<"$got" || { bad "X571 TRUST_PATH_INCREMENT_OWES_A_TESTER" "tester brief: $got"; x571=1; }
[[ $x571 == 0 ]] && ok "X571 TRUST_PATH_INCREMENT_OWES_A_TESTER: a trust-path increment, or any in a plant that marks no trust path, is refused the merged brief and composes a tester RED brief"
x572=0; got="$(mg 5 implementer merged 5,6)"
[[ "${got%%|*}" == 2 ]] && grep -q "increments 5,6 owe a tester RED spawn: label hard is above the low-risk band (low, medium-low, medium, medium-hard)" <<<"$got" \
  || { bad "X572 ABOVE_BAND_INCREMENT_OWES_A_TESTER" "medium: $got"; x572=1; }
[[ "$(rc_of 6 tester red 5 --label hard)" == 0 ]] || { bad "X572 ABOVE_BAND_INCREMENT_OWES_A_TESTER" "tester brief refused"; x572=1; }
[[ $x572 == 0 ]] && ok "X572 ABOVE_BAND_INCREMENT_OWES_A_TESTER: an increment above the low-risk band is refused the merged brief and composes a tester RED brief"
x573=0; got="$(mg 7 implementer merged 11)"
[[ "${got%%|*}" == 2 ]] && grep -q "increment 11 owes a tester RED spawn: its test reproduces a bug (SPEC-0009 §10 origin bug)" <<<"$got" \
  || { bad "X573 STATEFUL_CONCURRENT_OR_BUG_REPRODUCTION_OWES_A_TESTER" "bug: $got"; x573=1; }
got="$(mg 8 implementer merged 1,3 --alone "a shared counter")"
[[ "${got%%|*}" == 2 ]] && grep -q "increments 1,3 owe a tester RED spawn: stateful or concurrent (a shared counter)" <<<"$got" \
  || { bad "X573 STATEFUL_CONCURRENT_OR_BUG_REPRODUCTION_OWES_A_TESTER" "concurrent: $got"; x573=1; }
[[ "$(rc_of 9 tester red 11 --label medium-low)" == 0 ]] || { bad "X573 STATEFUL_CONCURRENT_OR_BUG_REPRODUCTION_OWES_A_TESTER" "tester brief refused"; x573=1; }
[[ $x573 == 0 ]] && ok "X573 STATEFUL_CONCURRENT_OR_BUG_REPRODUCTION_OWES_A_TESTER: a bug reproduction or a stateful or concurrent increment is refused the merged brief and composes a tester RED brief"
x574=0; EN="$T/docs/graph/method/delegation-cycle-economy.md"; cp "$EN" "$T/economy.bak"
[[ "$(rc_of 10 implementer merged 8)" == 0 ]] || { bad "X574 LOW_BAND_IS_READ_FROM_THE_EFFORT_SCALE_NODE" "medium-low refused under the default"; x574=1; }
"$PY" - "$EN" <<'PY' || { bad "X574 LOW_BAND_IS_READ_FROM_THE_EFFORT_SCALE_NODE" "no band line in the node"; x574=1; }
import sys
p = sys.argv[1]; t = open(p).read(); old = "**The low-risk band** is `low`, `medium-low`, `medium` and `medium-hard` ("
assert t.count(old) == 1, "band line"
open(p, "w").write(t.replace(old, "**The low-risk band** is `low` ("))
PY
got="$(mg 11 implementer merged 8)"
[[ "${got%%|*}" == 2 ]] && grep -q "increment 8 owes a tester RED spawn: label medium-low is above the low-risk band (low)" <<<"$got" \
  || { bad "X574 LOW_BAND_IS_READ_FROM_THE_EFFORT_SCALE_NODE" "moved band: $got"; x574=1; }
cp "$T/economy.bak" "$EN"
[[ $x574 == 0 ]] && ok "X574 LOW_BAND_IS_READ_FROM_THE_EFFORT_SCALE_NODE: the band is the effort-scale node's line; moving it there moves the brief"
# X749 (SPEC-0008): an increment that cites no §10 test owes no tester, whatever
# its label or wording; the merged brief sends it to a GREEN brief instead
x749=0; got="$(mg 12 implementer merged 14)"
[[ "${got%%|*}" == 2 ]] && grep -q "increments 14 cite no §10 test; brief the GREEN with --kind increment" <<<"$got" \
  && ! grep -q "owe.* a tester RED spawn" <<<"$got" \
  || { bad "X749 NO_TEST_INCREMENT_OWES_NO_TESTER" "above band, stateful, no test: $got"; x749=1; }
got="$(mg 12c tester red 14 --label low)"      # the tester path reads the same determination: no test cited, no RED writer
[[ "${got%%|*}" == 2 ]] && grep -q "cite no §10 test, so no RED writer is owed" <<<"$got" || { bad "X749 NO_TEST_INCREMENT_OWES_NO_TESTER" "tester for a no-test row: $got"; x749=1; }
[[ $x749 == 0 ]] && ok "X749 NO_TEST_INCREMENT_OWES_NO_TESTER: an increment above the band that cites no §10 test is sent to a GREEN brief, never to a tester"
# X994 BRIEF_ORDERS_THE_TESTS_AND_THEIR_SIZE: said before a test exists
x=0; body() { "$PY" docs/graph/brief.py --role implementer --unit e8 --plan "$d/grill.md" --task t --route r --part part.txt "$@" 2>/dev/null; }
o="$(cd "$T" && body --kind merged --increments 1,12b3 --spawn-id e8.94)"; grep -q 'Write the 2 tests the plan orders for increment 1, 12b3 and no others, about 80 lines in all' <<<"$o" || x=1
f="$(cd "$T" && body --kind fix --increments 1 --label low --spawn-id e8.95)"; grep -q 'Write no new test. Fix the cause' <<<"$f" || x=1
[[ $x == 0 ]] && ok "X994 BRIEF_ORDERS_THE_TESTS_AND_THEIR_SIZE: the brief gives the count and the total lines, and a fix writes none" \
  || bad "X994 BRIEF_ORDERS_THE_TESTS_AND_THEIR_SIZE" "$(grep -A3 'Tests to write (test' <<<"$o$f")"

x575=0; got="$(mg 12 tester red 1 --label low)"
[[ "${got%%|*}" == 2 ]] && grep -qF "brief: increment 1 is in the low-risk band off trust paths: one implementer spawn writes its test and code (--role implementer --kind merged; tiers.execution-paths); to brief a tester anyway, give --tester-reason" <<<"$got" \
  || { bad "X575 TESTER_BRIEF_NAMES_THE_MERGED_PATH" "eligible: $got"; x575=1; }
got="$(mg 12b tester red 1 --label low --tester-reason "the fixture is shared with two other suites")"
[[ "${got%%|*}" == 0 ]] && grep -qF "tester briefed because: the fixture is shared with two other suites" <<<"$got" \
  || { bad "X575 TESTER_BRIEF_NAMES_THE_MERGED_PATH" "with a reason: $got"; x575=1; }
[[ $x575 == 0 ]] && ok "X575 TESTER_BRIEF_NAMES_THE_MERGED_PATH: a tester brief for a low-band increment off trust paths is refused, naming the merged path, unless a reason is given; a trust-path one composes"
# X730 to X731 (SPEC-0008): a contained-lane defect (no spec contract over it)
# keeps one worker writing its reproduction test and the fix; a bug-origin §10
# row in a spec'd increment still owes a tester (X573)
x730=0; got="$(mg 13 implementer merged 12)"
[[ "${got%%|*}" == 0 ]] && grep -qF "write the test increment 12 cites and see it fail for the right reason before any code" "$T/mg.out" \
  || { bad "X730 CONTAINED_LANE_DEFECT_COMPOSES_ONE_IMPLEMENTER_BRIEF" "contained defect: $got"; x730=1; }
"$PY" - "$d/spawns.jsonl" <<'PY' || { bad "X730 CONTAINED_LANE_DEFECT_COMPOSES_ONE_IMPLEMENTER_BRIEF" "merged not logged"; x730=1; }
import json, sys
r = [json.loads(l) for l in open(sys.argv[1])][-1]
assert r["spawn_id"] == "e8.13" and r["merged"] == [12], r
PY
got="$(mg 14 tester red 12 --label low)"
[[ "${got%%|*}" == 2 ]] && grep -qF "brief: increment 12 is in the low-risk band off trust paths" <<<"$got" \
  || { bad "X730 CONTAINED_LANE_DEFECT_COMPOSES_ONE_IMPLEMENTER_BRIEF" "tester notice: $got"; x730=1; }
[[ $x730 == 0 ]] && ok "X730 CONTAINED_LANE_DEFECT_COMPOSES_ONE_IMPLEMENTER_BRIEF: a contained-lane defect composes one implementer brief that writes the reproduction test, sees it fail, then fixes"
x731=0; got="$(mg 15 implementer merged 13)"
[[ "${got%%|*}" == 2 ]] && grep -qF "increment 13 owes a tester RED spawn: on a trust path (app/vault/lock.py: crosscut.vault);" <<<"$got" \
  && ! grep -q "reproduces a bug" <<<"$got" \
  || { bad "X731 CONTAINED_LANE_DEFECT_KEEPS_THE_OTHER_REASONS" "trust path: $got"; x731=1; }
[[ $x731 == 0 ]] && ok "X731 CONTAINED_LANE_DEFECT_KEEPS_THE_OTHER_REASONS: a contained-lane defect on a trust path owes a tester for the trust path, never for the reproduction"
# X740 to X748 (SPEC-0008): the merged brief fails closed. A band, a trust-path
# claim or a §10 origin that cannot be read refuses it, naming what could not be
# read and what fixes it, and the tester brief still composes; a `design`-origin
# §10 row keeps the merged brief that a `bug`-origin row on the same increment
# refuses. Increments 1,3 (low, off the trust path crosscut.vault claims)
# compose the merged brief whenever every reading answers (X570).
"$PY" - "$d/grill.md" <<'PY'
import sys
p = sys.argv[1]; t = open(p).read()
inc = lambda n, title, slug, files, tests, phase, dep: (
    f"### Increment {n} — {title}\n- Spec contracts: {slug}\n- Files touched: {files}\n- Tests to write (RED): {tests}\n"
    f"- Rollback path: revert\n- Effort: low\n- Phase: {phase}\n- Depends on: {dep}\n\n")
extra = (inc(14, "RED ledger", "SPEC-0001/LEDGER", "`tests/test_ledger.sh`", "ledger.case_one", "RED", "none")
         + inc(15, "GREEN ledger", "SPEC-0001/LEDGER", "app/vault/ledger.py", "none — increment 14 wrote them", "GREEN", "increment 14")
         + inc(16, "RED tally", "SPEC-0001/TALLY", "the tally tests", "tally.case_one", "RED", "none")
         + inc(17, "RED render", "SPEC-0010/RENDER_IS_STABLE", "`tests/test_render.sh`", "render.case_one", "RED", "none"))
open(p, "w").write(t.replace("## 15. Changelog", extra + "## 15. Changelog"))
PY
refused() {  # refused LABEL CASE ID INCREMENTS WANT... -> the merged brief exits 2 naming each WANT; a tester brief composes
  local label="$1" case="$2" id="$3" incs="$4" got w; shift 4
  got="$(mg "$id" implementer merged "$incs")"
  [[ "${got%%|*}" == 2 ]] && grep -qF "owe" <<<"$got" && grep -qF "a tester RED spawn:" <<<"$got" \
    || { bad "$label" "$case: not refused: $got"; return 1; }
  for w in "$@"; do grep -qF -- "$w" <<<"$got" || { bad "$label" "$case: refusal lacks '$w': $got"; return 1; }; done
  [[ "$(rc_of "$id.t" tester red "${incs%%,*}" --label low)" == 0 ]] || { bad "$label" "$case: tester brief refused"; return 1; }
}
x740=0; cp "$EN" "$T/economy.bak"
"$PY" - "$EN" <<'PY'
import re, sys
p = sys.argv[1]; t = open(p).read()
open(p, "w").write(re.sub(r"^- \*\*The low-risk band\*\* is .*\n", "", t, count=1, flags=re.M))
PY
refused "X740 BAND_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "band line removed" 20 1,3 "the low-risk band cannot be read" "delegation-cycle-economy.md has no" \
  "restore the \`**The low-risk band** is ...\` line (delegation.effort-scale)" || x740=1
"$PY" - "$T/economy.bak" "$EN" <<'PY'
import sys
t = open(sys.argv[1]).read()
open(sys.argv[2], "w").write(t.replace("**The low-risk band** is `low`, `medium-low`, `medium` and `medium-hard` (", "**The low-risk band** is the owner's to set (", 1))
PY
refused "X740 BAND_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "band line naming no label" 21 1,3 "the low-risk band cannot be read" "names no label" || x740=1
rm -f "$EN"
refused "X740 BAND_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "effort-scale node missing" 22 1,3 "the low-risk band cannot be read" "delegation-cycle-economy.md" "restore" || x740=1
cp "$T/economy.bak" "$EN"
[[ "$(rc_of 23 implementer merged 1,3)" == 0 ]] || { bad "X740 BAND_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "the restored band refuses"; x740=1; }
[[ $x740 == 0 ]] && ok "X740 BAND_UNREADABLE_REFUSES_THE_MERGED_BRIEF (failure BAND_LINE_MISSING): a missing band line, a line naming no label and a missing node refuse the merged brief, naming the line to restore"
NG="$T/docs/graph/nodes"
x741=0; mv "$NG" "$T/nodes.away"
refused "X741 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "nodes directory missing" 24 1,3 "the trust-path claims cannot be read" "docs/graph/nodes/ is missing" "restore" || x741=1
mv "$T/nodes.away" "$NG"
[[ $x741 == 0 ]] && ok "X741 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF: a missing nodes directory is named apart from a plant that marks no trust path"
x742=0; printf -- '---\nid: crosscut.broken\nkind: crosscut\ntrust: true\nload_when:\n  - "src/**"\n' > "$NG/crosscut.broken.md"
refused "X742 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "unterminated frontmatter" 25 1,3 "the trust-path claims cannot be read" "crosscut.broken.md: unterminated frontmatter" \
  "repair it so graph-lint.py --trust-claims answers" || x742=1
rm -f "$NG/crosscut.broken.md"
[[ $x742 == 0 ]] && ok "X742 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF: a node whose frontmatter cannot be read refuses the merged brief, naming the node"
x743=0; printf -- '---\nid: crosscut.sealed\ntier: 2\ntrust: true\nkind: crosscut\norigin: project\ntitle: sealed\nowns:\n  - sealed.menu\nload_when:\n  - "src/**"\nest_tokens: 100\n---\n\nSealed.\n' > "$NG/crosscut.sealed.md"
chmod 000 "$NG/crosscut.sealed.md"
if [[ -r "$NG/crosscut.sealed.md" ]]; then
  ok "X743 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF: skipped, this user reads a mode-000 file"
else
  refused "X743 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "unreadable node" 26 1,3 "the trust-path claims cannot be read" "crosscut.sealed.md" || x743=1
  [[ $x743 == 0 ]] && ok "X743 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF: a node the composer cannot open refuses the merged brief, naming the node"
fi
chmod 644 "$NG/crosscut.sealed.md"; rm -f "$NG/crosscut.sealed.md"
x744=0; mkdir -p "$NG/vault"; mv "$WV" "$NG/vault/crosscut.vault.md"
refused "X744 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "trust crosscut below nodes/" 27 9,10 "nodes/vault/crosscut.vault.md" "move it up" || x744=1
mv "$NG/vault/crosscut.vault.md" "$WV"; rmdir "$NG/vault"
[[ $x744 == 0 ]] && ok "X744 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF: a trust crosscut below nodes/, which graph-lint.py reads no node from, refuses the merged brief"
x745=0; GL="$T/docs/graph/graph-lint.py"; mv "$GL" "$T/graph-lint.away"
refused "X745 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "graph-lint.py not answering" 28 1,3 "the trust-path claims cannot be read" "graph-lint.py --trust-claims did not answer" \
  "run it and repair what it names" || x745=1
mv "$T/graph-lint.away" "$GL"
[[ $x745 == 0 ]] && ok "X745 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF: graph-lint.py --trust-claims not answering refuses the merged brief, naming the fix"
x746=0
refused "X746 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "an unquoted trust path" 29 14,15 "on a trust path (app/vault/ledger.py: crosscut.vault)" || x746=1
refused "X746 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "no path named" 30 16 "increment 16 names no path under Files touched" "name the files it touches" || x746=1
[[ $x746 == 0 ]] && ok "X746 TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF: Files touched is read through grill-lint.py's path reader, and an increment naming no path refuses the merged brief"
x747=0; SL="$T/docs/graph/spec-lint.py"; mv "$SL" "$T/spec-lint.away"
refused "X747 BUG_ORIGINS_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "spec-lint.py missing" 31 11 "the §10 origins cannot be read" "spec-lint.py" "restore" || x747=1
mv "$T/spec-lint.away" "$SL"
S9="$T/docs/graph/specs/SPEC-0009-retry.md"; chmod 000 "$S9"
if [[ ! -r "$S9" ]]; then
  refused "X747 BUG_ORIGINS_UNREADABLE_REFUSES_THE_MERGED_BRIEF" "spec unreadable" 32 11 "the §10 origins cannot be read" "SPEC-0009-retry.md" || x747=1
fi
chmod 644 "$S9"
[[ $x747 == 0 ]] && ok "X747 BUG_ORIGINS_UNREADABLE_REFUSES_THE_MERGED_BRIEF: a §10 origin the composer cannot read refuses the merged brief, naming what to restore"
x748=0; S10="$T/docs/graph/specs/SPEC-0010-render.md"
printf '# SPEC-0010\n\n## 10. Test mapping\n\n| Risk (what breaks, for whom) | Test (file::name, lowest level) | Covers | Origin | Status |\n|---|---|---|---|---|\n| A page renders twice | tests/test_render.sh::render_is_stable | RENDER_IS_STABLE | design | pending |\n' > "$S10"
got="$(mg 33 implementer merged 17)"
[[ "${got%%|*}" == 0 ]] && grep -qF "write the test increment 17 cites" "$T/mg.out" \
  || { bad "X748 DESIGN_ORIGIN_ROW_KEEPS_THE_MERGED_BRIEF" "design origin refused: $got"; x748=1; }
"$PY" - "$S10" <<'PY'
import sys
p = sys.argv[1]; t = open(p).read(); open(p, "w").write(t.replace("| design |", "| bug |", 1))
PY
got="$(mg 34 implementer merged 17)"
[[ "${got%%|*}" == 2 ]] && grep -qF "increment 17 owes a tester RED spawn: its test reproduces a bug (SPEC-0010 §10 origin bug)" <<<"$got" \
  || { bad "X748 DESIGN_ORIGIN_ROW_KEEPS_THE_MERGED_BRIEF" "bug origin on the same increment: $got"; x748=1; }
[[ $x748 == 0 ]] && ok "X748 DESIGN_ORIGIN_ROW_KEEPS_THE_MERGED_BRIEF: a design-origin §10 row composes the merged brief; the same row of origin bug owes a tester"
rm -f "$WV"
rc=0; err="$(cd "$T" && "$PY" docs/graph/brief.py --role nobody --spawn-id s --task t --route r --part part.txt 2>&1 >/dev/null)" || rc=$?
[[ $rc -ne 0 ]] && grep -qF "no agent charter named 'nobody'" <<<"$err" \
  && ok "unknown role refused, naming the role" || bad "unknown role" "rc $rc: $err"
# X954 TOKEN_LEDGER_RECORDS_WORKER_TIME_FROM_HOST_TIMESTAMPS: a transcript whose
# records carry the host's timestamps stores the span as `seconds` and --log prints
# it as informational worker time; a transcript without timestamps stores no such key
x954=0
(cd "$T" && "$PY" docs/graph/brief.py --role tester --spawn-id o.9.tester.80 --task t --route r --effort "low (x)" --part part.txt >/dev/null 2>&1) || true
{ printf '{"type":"user","timestamp":"2026-12-04T10:00:00.000Z","message":{"role":"user","content":"go"}}\n'
  printf '{"type":"assistant","timestamp":"2026-12-04T10:02:05.000Z","message":{"id":"m1","model":"claude-x","usage":{"input_tokens":1,"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"output_tokens":1}}}\n'; } > "$T/agent-t.jsonl"
tok --tokens o.9.tester.80 --transcript agent-t.jsonl >/dev/null 2>&1 || x954=1
grep '"o.9.tester.80"' "$TL" | grep -q '"seconds": 125' || x954=1
grep '"o.9.tester.50"' "$TL" | grep -q '"seconds"' && x954=1
(cd "$T" && "$PY" docs/graph/brief.py --log 2>/dev/null) | grep -q '^- Worker time (informational): 125 s summed over 1 of .* not elapsed time' || x954=1
printf '{"spawn_id":"o.9.tester.81","role":"tester","task":"t","route":"r","effort":"low (x)","at":"2026-12-04T10:10:00+00:00"}\n' >> "$T/docs/graph/plans/spawns.jsonl"
(cd "$T" && "$PY" docs/graph/brief.py --log --per-increment 2>/dev/null) | grep -q '^- Span of the log (informational): [0-9]* s from the first composition .*no billed cost is computed' || x954=1
[[ $x954 == 0 ]] && ok "X954 TOKEN_LEDGER_RECORDS_WORKER_TIME_FROM_HOST_TIMESTAMPS: a timestamped transcript stores its span and --log prints it as informational worker time; one with no timestamps stores none" \
  || bad "X954 TOKEN_LEDGER_RECORDS_WORKER_TIME_FROM_HOST_TIMESTAMPS" "$(grep o.9.tester.80 "$TL")"
# X955 BRIEF_POINTS_A_WORKER_AT_THE_EVIDENCE_CHECK: an implementer or tester brief for a
# unit with recorded evidence carries the reuse paragraph; one without evidence, and
# another role, carry none
x955=0
mkdir -p "$T/docs/graph/plans/u955"
b0="$(cd "$T" && "$PY" docs/graph/brief.py --role implementer --spawn-id o.9.implementer.90 --task "edit a.py" --route r --effort "low (x)" --unit u955 --increments 1 --part part.txt 2>/dev/null || true)"
grep -q '^## Check reuse' <<<"$b0" && x955=1
echo '{}' > "$T/docs/graph/plans/u955/evidence.jsonl"
b1="$(cd "$T" && "$PY" docs/graph/brief.py --role implementer --spawn-id o.9.implementer.91 --task "edit a.py" --route r --effort "low (x)" --unit u955 --increments 1 --part part.txt 2>/dev/null || true)"
b2="$(cd "$T" && "$PY" docs/graph/brief.py --role reviewer --spawn-id o.9.reviewer.92 --task "review a.py" --route r --effort "low (x)" --unit u955 --increments 1 --part part.txt 2>/dev/null || true)"
grep -q 'evidence check --unit u955 .*--not-by implementer' <<<"$b1" || x955=1
grep -q '^## Check reuse' <<<"$b2" && x955=1
[[ $x955 == 0 ]] && ok "X955 BRIEF_POINTS_A_WORKER_AT_THE_EVIDENCE_CHECK: a worker brief for a unit with recorded evidence carries the reuse step; others carry none" \
  || bad "X955 BRIEF_POINTS_A_WORKER_AT_THE_EVIDENCE_CHECK" "${b1: -300}"
# X958 BRIEF_LISTS_THE_CHANGED_FILES_FROM_GIT: --files REF prints the delivery's two
# file lists from git, a docs/graph path under documentation, every other changed,
# staged or untracked path under files changed, each with its purpose slot
x958=0; G958="$T/g958"; cp -R "$T2" "$G958"
git -C "$G958" init -q && git -C "$G958" add -A \
  && git -C "$G958" -c user.email=t@t -c user.name=t -c gc.auto=0 -c maintenance.auto=false commit -qm base
base="$(git -C "$G958" rev-parse HEAD)"
mkdir -p "$G958/src"; echo x > "$G958/src/a.py"; echo n >> "$G958/docs/graph/index.md"
got="$(cd "$G958" && "$PY" docs/graph/brief.py --files "$base" 2>&1)" || x958=1
grep -qx -- '- src/a.py: <purpose>' <<<"$got" && grep -qx -- '- docs/graph/index.md: <what changed>' <<<"$got" || x958=1
[[ "$(grep -c '^## ' <<<"$got")" == 2 ]] || x958=1
rc=0; (cd "$G958" && "$PY" docs/graph/brief.py --files nosuchref >/dev/null 2>&1) || rc=$?; [[ $rc -eq 2 ]] || x958=1
rm -rf "$G958"
[[ $x958 == 0 ]] && ok "X958 BRIEF_LISTS_THE_CHANGED_FILES_FROM_GIT: the two delivery file lists come from git with only the purpose left to write; an unknown ref is refused" \
  || bad "X958 BRIEF_LISTS_THE_CHANGED_FILES_FROM_GIT" "$got"
# X959 GOVERNED_BRIEFS_NAME_THEIR_INCREMENTS: in a plan with a readiness floor a
# tester, implementer, reviewer or security brief names its increments, unless its
# kind spans a cycle or a reason is given; --log --per-increment groups spawns and
# tokens by the increments they name
x959=0; G9="$T/docs/graph/plans/g959"; mkdir -p "$G9"
"$PY" - "$FC/grill.md" "$G9/grill.md" <<'PY'
import sys
t = open(sys.argv[1]).read()
open(sys.argv[2], "w").write(t.replace("## 9. Implementation Plan", "## 0. Metadata\n- Design readiness: from 99\n\n## 9. Implementation Plan", 1))
PY
b9() { (cd "$T" && "$PY" docs/graph/brief.py --task t --route r --effort "low (x)" --part part.txt --plan "$G9/grill.md" "$@" 2>&1 >/dev/null); }
rc=0; err="$(b9 --role implementer --spawn-id g9.i.1)" || rc=$?
[[ $rc -eq 2 ]] && grep -q 'names its --increments and --unit' <<<"$err" || x959=1
b9 --role implementer --spawn-id g9.i.2 --no-increment "a whole-suite refactor" >/dev/null || x959=1
b9 --role tester --kind amend --spawn-id g9.t.1 >/dev/null || x959=1
b9 --role implementer --spawn-id g9.i.3 --increments 3 --unit u >/dev/null || x959=1
printf '{"spawn_id": "g9.i.3", "model": "m", "input": 10, "cache_write": 20, "cache_write_5m": 20, "cache_write_1h": 0, "cache_read": 30, "output": 5, "source": "x"}\n' > "$G9/tokens.jsonl"
pi="$(cd "$T" && "$PY" docs/graph/brief.py --log --per-increment --plan "$G9/grill.md" 2>/dev/null || true)"
grep -qx -- '- u 3: 1 spawn(s) (implementer×1), rework 0; input 10, cache write 20, cache read 30, output 5' <<<"$pi" || x959=1
grep -q '^- no increment named: 2 spawn(s)' <<<"$pi" || x959=1
b9 --role implementer --spawn-id g9.i.4 --increments 4 --unit u >/dev/null || x959=1                  # no ledger row: unavailable, not zero
pi="$(cd "$T" && "$PY" docs/graph/brief.py --log --per-increment --plan "$G9/grill.md" 2>/dev/null || true)"
grep -q -- '^- u 4: .*input unavailable, cache write unavailable.*1 of 1 spawn(s) with no ledger row' <<<"$pi" || x959=1
[[ $x959 == 0 ]] && ok "X959 GOVERNED_BRIEFS_NAME_THEIR_INCREMENTS: a governed brief without increments is refused unless its kind spans a cycle or a reason is given; --per-increment sums spawns and tokens by increment" \
  || bad "X959 GOVERNED_BRIEFS_NAME_THEIR_INCREMENTS" "$err / $pi"
# The brief gets both views of each row from one index snapshot. Compare
# against ordinary CLI queries, including an unresolved input and a change.
"$PY" - "$T2" <<'PY' || { bad "batch map parity" "source-index.py"; }
import json, pathlib, subprocess, sys
root = pathlib.Path(sys.argv[1])
def git(*args):
    subprocess.run(["git", *args], cwd=root, check=True)
git("init", "-q")
(root/"src").mkdir(exist_ok=True)
(root/"src/a.py").write_text("value = 1\n")
(root/"src/b.py").write_text("from a import value\n")
(root/"src/test_flow.py").write_text("from b import value\n")
git("add", "src/a.py", "src/b.py", "src/test_flow.py")
def answer(*args, groups=None):
    p = subprocess.run([sys.executable, "docs/graph/source-index.py", *args], cwd=root,
                       input=json.dumps(groups), text=True, capture_output=True)
    assert p.returncode == 0, p.stderr
    return json.loads(p.stdout)
groups = [["src/a.py"], ["src/b.py"], ["missing.py"], ["src/a.py", "src/b.py"]]
def maps():
    actual = answer("--brief-maps", groups=groups)
    assert len(actual) == len(groups)
    for paths, result in zip(groups, actual):
        for query, options, key in [("impact", ["--depth", "1"], "dependents"), ("affected-tests", [], "tests")]:
            reference = answer(query, *options, "--json", *paths)
            assert result[query] == {k:reference[k] for k in (key, "incomplete")}, (result, reference)
    return actual
prior = maps()
assert any(t["path"] == "src/test_flow.py" for t in prior[0]["affected-tests"]["tests"])
assert prior[2]["impact"]["incomplete"]
(root/"src/b.py").write_text("value = 2\n")
assert prior != maps()
# Check the consumer, too. Count launches at the process boundary, then
# substitute an older reader and a truncated response. Keep each row's map.
import importlib.util
from unittest.mock import patch
spec = importlib.util.spec_from_file_location("cycle", root/"docs/graph/cycle.py")
cycle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cycle)
plan = root/"docs/graph/plans/team one/order.md"
plan.parent.mkdir(parents=True, exist_ok=True)
plan.write_text("## 9. Implementation Plan\n" + "".join(f"""
### Increment {n} — GREEN owner
- Files touched: `{path}`
- Spec contracts: none
- Tests to write (RED): none — covered
- Effort: medium
- Phase: GREEN
- Depends on: none
- Rollback path: revert
""" for n, path in [("1", "src/a.py"), ("2", "src/b.py"), ("2b3", "src/a.py"), ("3", "src/b.py")]))
c = cycle.Cycle(plan, "u")
run = subprocess.run
def collect(mode):
    calls = []
    def trace(cmd, *args, **kw):
        if len(cmd) >= 3 and str(cmd[1]).endswith("source-index.py"):
            calls.append(cmd[2])
            if cmd[2] == "--brief-maps":
                if mode == "old":
                    raise subprocess.CalledProcessError(2, cmd)
                if mode == "partial":
                    return subprocess.CompletedProcess(cmd, 0, "[]")
        return run(cmd, *args, **kw)
    with patch.object(subprocess, "run", trace):
        maps = c.brief_maps([1, 2])
        rows = [c.projection(n, batch=True, maps=maps) for n in (1, 2)]
    assert calls == ["--brief-maps"] + (["impact", "affected-tests"] * 2 if mode else []), calls
    assert all(any(line.startswith("gate:") and "--plan 'docs/graph/plans/team one/order.md'" in line
                   for line in row) for row in rows)
    return rows
assert collect("") == collect("old") == collect("partial")
assert any("--plan 'docs/graph/plans/team one/order.md'" in l for l in c.next_actions() if "compose:" in l)

# X545: two interleaved groups, including a lettered row. Check the installed
# writer against each individual answer, not just the number of printed maps.
brief = cycle.HERE / "brief.py"
ids = ["2b3", "2", "1", "3"]
def writer(nums):
    p = run([sys.executable, str(brief), "--role", "implementer", "--spawn-id", "maps", "--task", "t",
             "--route", "r", "--part", "part.txt", "--plan", str(plan), "--unit", "u", "--increments", nums],
            cwd=root, capture_output=True, text=True, check=True)
    return p.stdout.split("## Build sheet", 1)[1]
batch = writer(",".join(ids))
rows = batch.split("build sheet: increment ")[1:]
assert len(rows) == len(ids)
for n, row in zip(ids, rows):
    assert row.startswith(n + " — ") and f"cycle.py gate {n} " in row and "authored part:" in row, row
    assert "change map: " + c.tokens[n][0] + "\n" in row and "Tests to write: none — covered" in row
assert "confirmed dependents: none found" in rows[0] and "covering tests: src/test_flow.py" in rows[1], rows
assert batch.count("confirmed dependents:") == 2 and batch.count("where to start reading") == 1, batch
assert "same results as increment 2b3" in rows[2] and "same results as increment 2\n" in rows[3], rows
assert "confirmed dependents: none found" in writer("1")  # no reference across briefs

# Equal-looking previews can hide different answers. Conversely, an identical
# long answer can yield distinct per-file commands to read the rest.
spec = importlib.util.spec_from_file_location("brief", brief)
composer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(composer)
def capped(last):
    return {"impact": {"dependents": [{"path": p, "link": "certain"} for p in list("abcdefgh") + [last]],
                       "incomplete": []}, "affected-tests": {"tests": [], "incomplete": []}}
with patch.object(c, "brief_maps", return_value={"1": capped("x"), "2b3": capped("y"), "2": capped("x")}) as request:
    preview = "\n".join(composer.build_sheet_section(plan, "u", "1,2b3,2", "tester", c))
request.assert_called_once_with(["1", "2b3", "2"])
assert preview.count("more: python3 docs/graph/source-index.py impact src/a.py") == 2, preview
assert preview.count("more: python3 docs/graph/source-index.py impact src/b.py") == 1, preview
PY
[[ "$fail" == 0 ]] && echo "test-brief: PASS" || { echo "test-brief: FAIL"; exit 1; }
