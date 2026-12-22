# Tool: aggregating-gate-runner

> Project-agnostic capability notes, kept in the seed's tool corpus
> (`tool-corpus/README.md`). A blueprint with a complete implementation in two
> layers: a runner over independent gates, and a record grammar for a gate
> made of several steps. Both are stack-neutral bash; the gate list, the id
> pattern and the prose lint are the project's.

## 0. Identity

- **Category:** ops
- **Name:** aggregating-gate-runner
- **Language / runtime:** bash (3.2 or later) with coreutils; `timeout`,
  `gtimeout` or `perl` for the bound.
- **Stability:** **blueprint**: the implementation below is complete. It is
  generalized from a runner and a grammar proven in two projects, the grammar
  in a multi-step delivery gate. This copy ran a smoke in a
  scratch directory (two passing gates, one failing, one warning-level, one
  timing out under `timeout` and under the `perl` fallback, a grammar gate
  with a census, the prose ratchet in its three states). The seed's
  `tests/test-tool-corpus.sh` exercises declaration checks, log failures
  and cancellation. Build the remaining cases in §6 when adopting.

## 1. What it does

**Layer A, the runner.** Runs a list of independent gates, each under a hard
time bound, and prints one verdict line per gate, at most `MAX_IDS` failing-id
lines under a failure, and the path of its log. Every gate's full output goes
to a fresh ignored directory, `<state>/gate-logs/<run>/<gate>.log`. A failure
is read from the log, never re-run to see it. The last line is
`RESULT: PASS|FAIL (<gates>)`.

**Layer B, the record grammar.** A gate made of several steps (a delivery
gate that checks drift, then a registry, then a declaration) needs one way to
say what went wrong and how badly. The grammar gives every step one record
shape, lets the run continue through independent checks, and exits once, with
the most blocking class seen.

Both layers speak the durable-gate exit grammar `skills/toolcraft` names:

| exit | meaning |
|---|---|
| 0 | clean |
| 1 | the repository is wrong (a substantive finding, drift) |
| 2 | the declaration or configuration itself is invalid |
| 3 | could not run or could not answer (environment, access, tool, timeout) |
| 130 | cancelled by the operator |

`tool-corpus/ops/declared-consumer-link-generator.md` uses the same
vocabulary for one tool; this page carries it across a whole gate set.

## 2. Interface & invocation

```
run-gates.sh <gates-file>              # one line per gate: <name> <fail|warn|slow> <command...>
run-gates.sh --prose-ratchet <base>    # the prose ratchet, usable as one gate line
```

- **Gates file:** Check every declaration before starting work. Names must
  be unique and match `[A-Za-z0-9_][A-Za-z0-9_.-]*`. A log that cannot be
  opened is class 3, including for a warning or detached gate.
  `fail` gates decide the result; `warn` gates (the
  `WARN_ONLY=1` of a single-gate wrapper) print `WARN` with their first line
  on exit 1 and never change the exit, because a warning asks for an owner
  decision and is not a fault (a `warn` gate that could not run is class 3,
  and fails the run); `slow` gates (a whole-tree check that would not fit the
  bound) start detached with their own log. A slow gate is not part of
  `RESULT`; read its log.
- **Environment:** `GATE_TIMEOUT` (default 120 s), `MAX_IDS` (default 5),
  `GATE_ID_RE` (how a failing id looks in a log), `GATE_STATE_DIR` (default
  `.gate-state`, ignored by version control), `PROSE_LINT` (a command taking
  one file, printing one line per tell and exiting 0 or 1 when it could
  answer; a relative path in it resolves from the repository root) and `VERBATIM_RE` (directories of
  verbatim captures the ratchet skips).
- **Grammar:** a multi-step gate sources `gate-grammar.sh` and wraps each
  check in `step <name> <command...>`, or brackets several commands with
  `begin_step <name>` / `end_step`; a finding the step classifies itself is
  written with `report`. The command of `step` is an external program, never
  a shell function (errexit is off inside it, so its `report` calls are
  lost); use `begin_step`/`end_step` for functions. The script's last line is
  `end_gate`: an exit that never reached it is a death, counted as class 3.
- **Exit codes:** the table in §1. The runner maps a gate's own exit: 0, 1, 2
  and 3 pass through, a timeout (124) is class 3, any other code is class 3
  ("could not run (exit N)"). A foreground exit 130 cancels the run
  immediately. No further gates start. Otherwise the most blocking wins,
  2 > 3 > 1 > 0.

## 3. Approach / algorithm

### Layer A: the runner

- **The bound.** `timeout`, else `gtimeout` (coreutils on macOS through a
  package manager), else `perl -e 'alarm shift; exec @ARGV or exit 127'`.
  `timeout` sends `TERM` and, ten seconds later, `KILL` (`-k 10`, exit 137).
  The perl route dies of `SIGALRM` (exit 142), which the runner maps to 124.
  Both are reported as "timed out after Ns".
- **A shell function cannot run under `timeout`**: `timeout` execs its
  argument, a function is not a program, and the result is exit 127. Run the
  function as a child: `bounded 60 bash -c "$(declare -f fn); fn \"\$@\"" _
  arg1 arg2`.
- **The verdict line** is the last log line matching `PASS|FAIL|OK|flagged`,
  else the last non-blank line, else `(no output)`.
- **Failing ids** are grepped from the log by `GATE_ID_RE` and capped at
  `MAX_IDS`; the log path follows them.
- **The prose ratchet.** Run the prose lint only on Markdown changed since a
  base revision: the tracked diff plus untracked files, excluding verbatim
  capture directories. A new file must pass outright. A tracked file may keep
  the strong tells it had at the base (counted on `git show <base>:<file>`)
  but gain none. With nothing changed it prints
  `armed, not satisfied` and passes: a gate with nothing to check says so
  instead of a bare pass.

### Layer B: the record grammar

- **Closed vocabulary**, the table in §1. Each wrapped step records its class
  with `record_finding <class>`; the run continues through the independent
  checks after it.
- **An EXIT trap prints the census**, one line counting every class seen, and
  exits with the most blocking. The trap, not a final `exit`, is what makes
  a step that dies under `set -e` still counted: an open `begin_step` at EXIT
  is marked `INCOMPLETE` ("nothing after it ran") and counted as class 3, and
  so is any exit before `end_gate`. The exit status cannot say it: bash 3.2
  hands the trap status 0 after an unbound variable.
  Step authors call `record_finding` or `report`, never a bare `exit`.
- **Streams.** Every grammar line (the relayed child diagnostic, the record,
  the `fix:` line, the census of a non-clean run) goes to stderr; banners,
  per-step success and `--help` go to stdout. A clean run writes nothing to
  stderr. A caller that captures with `2>&1` merges the two, buffers them and
  loses the child's exit code, so capture the streams apart.
- **The record shape.** The child's output first, then
  `ERROR   [<tag>] <subject>  <what happened> (exit N): <consequence>`, then
  exactly ONE indented `fix:` line. Two remedies are a choice the reader then
  makes under pressure.
- **Tags.** A class-1 tag is per finding: `[stale]` carries a runnable
  regenerate command, `[reality]` must not (regenerating would hide a real
  disagreement). A check scanning the whole output for `"stale" in line`
  fires on the tag itself, so token checks are scoped to the tag.
- **Class 3 stays class 3.** An `[environment]` or `[access]` record never
  names a repository file as its remedy, and exit 3 is never turned into a
  SKIPPED: that fail-open makes every gate optional on an under-provisioned
  machine. A candidate list (first existing wins) none of whose entries
  resolves is an environment fact.
- **Order of checks.** A malformed declaration exits 2 before any drift check
  runs. A record names the declared artifact and never composes its path from
  a template. In a language with exceptions, the could-not-run exception
  subclasses the tool's error base and is caught first.
- **Clean output is host-independent**: no absolute paths, no host names, no
  timings, so two machines' clean runs compare equal.

### The runner

```bash
#!/usr/bin/env bash
# run-gates: run independent gates, each under a hard bound, and print one
# verdict line per gate. A failure is read from its log, never re-run to see it.
#   run-gates.sh <gates-file>             gates-file lines: <name> <fail|warn|slow> <command...>
#   run-gates.sh --prose-ratchet <base>   the prose-lint ratchet, usable as a gate
# Exit (the durable-gate grammar): 0 clean; 1 a gate found something; 2 a gate
# reported its declaration invalid, or the gates file is; 3 a gate could not
# run (timeout, missing tool, unknown exit); 130 cancelled. Most blocking wins:
# 2 > 3 > 1 > 0.
set -uo pipefail
case "$-" in *x*) echo "run-gates: refusing to run under xtrace" >&2; exit 3 ;; esac

BOUND=${GATE_TIMEOUT:-120}             # seconds per gate
MAX_IDS=${MAX_IDS:-5}                  # failing-id lines printed per gate
ID_RE=${GATE_ID_RE:-'[A-Za-z0-9_./-]+:[0-9]+'}   # how a failing id looks in a log
STATE=${GATE_STATE_DIR:-.gate-state}   # must be ignored by version control
PROSE_LINT=${PROSE_LINT:-}             # command taking one file; prints one line per tell
VERBATIM_RE=${VERBATIM_RE:-'^(raw|captures)/'}   # verbatim-capture dirs the ratchet skips

# Run a command under a bound: timeout, else gtimeout, else perl's alarm.
# A shell function cannot be the command (timeout execs it: exit 127); run it
# as a child: bounded 60 bash -c "$(declare -f fn); fn \"\$@\"" _ arg1 arg2
bounded() {
  local s=$1; shift
  if command -v timeout >/dev/null 2>&1; then timeout -k 10 "$s" "$@"
  elif command -v gtimeout >/dev/null 2>&1; then gtimeout -k 10 "$s" "$@"
  else perl -e 'alarm shift; exec @ARGV or exit 127' "$s" "$@"
       local rc=$?; [ "$rc" -eq 142 ] && return 124; return "$rc"   # SIGALRM
  fi
}

# The verdict line: the last line naming a verdict, else the last line.
summary() {
  local l
  l=$(grep -E 'PASS|FAIL|OK|flagged' "$1" | tail -n 1)
  [ -n "$l" ] || l=$(grep -v '^[[:space:]]*$' "$1" | tail -n 1)
  printf '%s\n' "${l:-(no output)}"
}

strong_tells() {   # count of strong tells; 3 when the lint could not answer
  local out rc
  out=$($PROSE_LINT "$1" 2>&1); rc=$?
  [ "$rc" -le 1 ] || return 3
  case $out in *"Traceback (most recent call last)"*) return 3 ;; esac   # a crash also exits 1
  printf '%s\n' "$out" | grep -c 'strong' || true
}

# Ratchet: only Markdown changed since <base>; a new file must pass outright,
# a tracked file may keep the strong tells it had at <base> but gain none.
prose_ratchet() {
  local base=$1 f n b bad=0 tmp files
  [ -n "$PROSE_LINT" ] || { echo "prose ratchet: set PROSE_LINT" >&2; return 2; }
  cd "$(git rev-parse --show-toplevel)" && git rev-parse -q --verify "$base^{commit}" >/dev/null ||
    { echo "prose ratchet: cannot read base $base" >&2; return 3; }
  local changed new g=0
  changed=$(GIT_LITERAL_PATHSPECS=0 git -c core.quotePath=false diff --name-only "$base" -- '*.md') &&
    new=$(GIT_LITERAL_PATHSPECS=0 git -c core.quotePath=false ls-files --others --exclude-standard -- '*.md') ||
    { echo "prose ratchet: cannot list changes since $base" >&2; return 3; }
  files=$(printf '%s\n%s\n' "$changed" "$new" | grep -Ev "$VERBATIM_RE") || g=$?
  [ "$g" -le 1 ] || { echo "prose ratchet: VERBATIM_RE is not a valid regex" >&2; return 2; }
  files=$(printf '%s\n' "$files" | sed '/^$/d' | sort -u)
  if [ -z "$files" ]; then
    echo "prose ratchet: armed, not satisfied (no Markdown changed since $base)"
    return 0
  fi
  tmp=$(mktemp)
  while IFS= read -r f; do
    [ -f "$f" ] || continue                       # deleted since base
    n=$(strong_tells "$f") || { rm -f "$tmp"; echo "prose ratchet: lint failed on $f" >&2; return 3; }
    if git cat-file -e "$base:$f" 2>/dev/null; then
      git show "$base:$f" > "$tmp"
      b=$(strong_tells "$tmp") || { rm -f "$tmp"; echo "prose ratchet: lint failed on $base:$f" >&2; return 3; }
    else
      b=0
    fi
    if [ "$n" -gt "$b" ]; then echo "$f:1 FAIL $n strong tells, $b at $base"; bad=1; fi
  done <<< "$files"
  rm -f "$tmp"
  [ "$bad" -eq 0 ] && echo "prose ratchet: PASS" || echo "prose ratchet: FAIL"
  return "$bad"
}

if [ "${1:-}" = --prose-ratchet ]; then
  [ -n "${2:-}" ] || { echo "usage: run-gates.sh --prose-ratchet <base>" >&2; exit 2; }
  prose_ratchet "$2"; exit $?
fi
[ "$#" -ge 1 ] || { echo "usage: run-gates.sh <gates-file> | --prose-ratchet <base>" >&2; exit 2; }
GATES_FILE=$1
[ -f "$GATES_FILE" ] && [ -r "$GATES_FILE" ] || { echo "run-gates: cannot read $GATES_FILE" >&2; exit 2; }

cancel() { echo "RESULT: CANCELLED"; exit 130; }
trap cancel INT TERM
seen="" names="" declared=""
gate_names=() kinds=() commands=()
while read -r name kind cmd || [ -n "$name" ]; do
  case "$name" in ''|'#'*) continue ;; esac
  [[ $name =~ ^[A-Za-z0-9_][A-Za-z0-9_.-]*$ ]] ||
    { echo "run-gates: invalid gate name '$name'" >&2; exit 2; }
  case " $declared " in *" $name "*) echo "run-gates: duplicate gate '$name'" >&2; exit 2 ;; esac
  case "$kind" in fail|warn|slow) ;; *)
    echo "run-gates: $GATES_FILE: gate '$name' has kind '$kind' (fail|warn|slow)" >&2; exit 2 ;; esac
  [ -n "$cmd" ] || { echo "run-gates: gate '$name' has no command" >&2; exit 2; }
  declared="$declared $name"
  gate_names+=("$name"); kinds+=("$kind"); commands+=("$cmd")
done < "$GATES_FILE"
[ -n "$declared" ] || { echo "run-gates: $GATES_FILE declares no gate" >&2; exit 2; }
mkdir -p "$STATE/gate-logs" && logdir=$(mktemp -d "$STATE/gate-logs/run.XXXXXXXX") ||
  { echo "run-gates: cannot create log directory" >&2; exit 3; }
for i in "${!gate_names[@]}"; do
  name=${gate_names[i]}; kind=${kinds[i]}; cmd=${commands[i]}
  log="$logdir/$name.log"
  exec 3>"$log" || { echo "run-gates: cannot open $log" >&2; exit 3; }
  if [ "$kind" = slow ]; then        # a whole-tree check runs outside the bound
    nohup bash -c "$cmd" >&3 2>&1 3>&- < /dev/null &
    exec 3>&-
    printf '%-6s %-20s started detached; log: %s\n' "BG" "$name" "$log"
    continue
  fi
  names="$names $name"
  bounded "$BOUND" bash -c "$cmd" >&3 2>&1 3>&- < /dev/null
  rc=$?
  exec 3>&-
  if [ "$rc" -eq 0 ]; then
    printf '%-6s %-20s %s\n' PASS "$name" "$(summary "$log")"; continue
  fi
  if [ "$kind" = warn ] && [ "$rc" -eq 1 ]; then   # asks for an owner decision, not a fault
    printf '%-6s %-20s %s\n' WARN "$name" "$(grep -v '^[[:space:]]*$' "$log" | head -n 1)"
    continue
  fi
  case "$rc" in
    124|137) class=3; verdict="timed out after ${BOUND}s" ;;
    1|2|3) class=$rc; verdict=$(summary "$log") ;;
    130) cancel ;;
    *) class=3; verdict="could not run (exit $rc): $(summary "$log")" ;;
  esac
  seen="$seen $class"
  printf '%-6s %-20s %s\n' FAIL "$name" "$verdict"
  grep -Eo "$ID_RE" "$log" | sort -u | head -n "$MAX_IDS" | sed 's/^/         /'
  printf '         log: %s\n' "$log"
done
[ -n "$names" ] || echo "run-gates: only slow gates; nothing is in RESULT" >&2

worst=0
for c in 2 3 1; do case " $seen " in *" $c "*) worst=$c; break ;; esac; done
[ "$worst" -eq 0 ] && echo "RESULT: PASS ($names )" || echo "RESULT: FAIL ($names )"
exit "$worst"
```

### The grammar library

```bash
#!/usr/bin/env bash
# gate-grammar: the record grammar of a multi-step gate. Source it first:
#   . gate-grammar.sh
#   step "<name>" <command...>                 one wrapped external program,
#                                              never a shell function
#   end_gate                                   the script's last line
#   begin_step "<name>"; ...; end_step         several commands, under set -e
#   report <class> <tag> <subject> <what> <exit> <consequence> <fix>
# Classes: 1 the repository is wrong; 2 the declaration itself is invalid;
# 3 could not run or could not answer; 130 cancelled. The EXIT trap prints a
# census and exits with the most blocking class seen: 2 > 3 > 1 > 0.
# Streams: every grammar line on stderr; banners and per-step success on
# stdout. A clean run writes nothing to stderr. Step authors never call exit.
set -euo pipefail
_GG_SEEN="" _GG_STEP="" _GG_CANCELLED=0 _GG_DONE=0

record_finding() {   # an unknown class never reads as clean
  case $1 in 1|2|3) ;; 130) _GG_CANCELLED=1 ;; *) set -- 3 ;; esac
  _GG_SEEN="$_GG_SEEN $1"
}
end_gate() { _GG_DONE=1; }

# One record: the child's output first, then the ERROR line, then ONE fix.
report() {
  local class=$1 tag=$2 subject=$3 what=$4 code=$5 consequence=$6 fix=$7
  printf 'ERROR   [%s] %s  %s (exit %s): %s\n' "$tag" "$subject" "$what" "$code" "$consequence" >&2
  printf '        fix: %s\n' "$fix" >&2
  record_finding "$class"
}

begin_step() { _GG_STEP=$1; }
end_step()   { echo "ok      $_GG_STEP"; _GG_STEP=""; }

# Run one command as a step; its failure is recorded and the run continues.
# The command's own exit says the class: 1, 2, 3 or 130; anything else is 3.
step() {
  local name=$1 out rc class; shift
  _GG_STEP=$name
  if out=$("$@" 2>&1); then
    _GG_STEP=""; echo "ok      $name"; return 0
  else
    rc=$?
  fi
  _GG_STEP=""
  case $rc in 1|2|3|130) class=$rc ;; *) class=3 ;; esac
  [ -z "$out" ] || printf '%s\n' "$out" >&2
  report "$class" "$name" "$name" "failed" "$rc" "checks after it still ran" \
    "${GG_FIX:-read the output above; this step prints its own remedy}"
}

_gg_census() {
  local rc=$? worst=0 c n line=""
  trap - EXIT
  if [ -n "$_GG_STEP" ]; then
    printf 'INCOMPLETE  step "%s" died (exit %s): nothing after it ran\n' "$_GG_STEP" "$rc" >&2
    record_finding 3
  elif [ "$_GG_DONE" -eq 0 ] && [ "$_GG_CANCELLED" -eq 0 ]; then
    printf 'INCOMPLETE  the gate died outside a step (exit %s)\n' "$rc" >&2
    record_finding 3
  fi
  for c in 2 3 1; do
    n=$(printf '%s\n' $_GG_SEEN | grep -cx "$c" || true)
    [ "$n" -eq 0 ] || line="$line class$c=$n"
  done
  for c in 2 3 1; do case " $_GG_SEEN " in *" $c "*) worst=$c; break ;; esac; done
  [ "$_GG_CANCELLED" -eq 0 ] || worst=130
  if [ "$worst" -eq 0 ]; then echo "census: clean"; else echo "census:$line -> exit $worst" >&2; fi
  exit "$worst"
}
trap _gg_census EXIT
trap '_GG_CANCELLED=1; exit 130' INT TERM
```

A gate built on it:

```
. ./gate-grammar.sh
echo "== delivery gate"
step "declaration" ./check-declaration.sh     # exits 2 on a malformed file
step "drift" ./check-drift.sh                 # exits 1 on drift
step "registry" ./check-registry.sh           # exits 3 when unreachable
end_gate                                      # without it the run is class 3
```

## 4. Portable vs blueprint

- **Portable (carry over):** the bound with its two fallbacks; the
  verdict-line summarizer; one log per gate under an ignored, stamped
  directory; warning-level gates that never change the exit; the ratchet's
  new-file and tracked-file rules; the closed exit vocabulary and its
  precedence; the EXIT-trap census; the stream contract; the single `fix:`
  line.
- **Fill in per project:** the gates file (`<gates>`), the failing-id
  pattern, the prose lint command, the verbatim-capture directories, and the
  tags and remedies of the project's own steps.

## 5. Pitfalls and sharp edges

- **Re-running a gate to see why it failed** doubles the cost and can change
  the answer; the log is already on disk.
- **A gate with nothing to check passes vacuously.** Print
  `armed, not satisfied` so a reader can tell it from a real pass.
- **A citation gate on a copy whose source repositories are symlinks** fails
  every anchor; run it on the real checkout.
- **A slow whole-tree check inside the bound** times out on a large tree and
  reads as class 3 every run; run it detached with its own log.
- **`perl`'s alarm exits 142, not 124.** Map it, or a timeout reads as an
  unknown exit. The perl route signals only its direct child and never sends
  `KILL`, so a gate that traps `ALRM` or leaves grandchildren outlives it.
- **`2>&1` capture** of a grammar gate loses the child's exit code and merges
  the record into the banners.
- **A gate red on every run** hides the next real failure. Fix it, demote it
  to `warn` with an owner decision, or remove it.

## 6. Tests that cover it

The cases to build before adopting:

- runner: a passing gate, a failing gate with ids in its log (verdict line,
  capped ids, log path), a `warn` gate that fails (WARN, exit unchanged), a
  gate that sleeps past the bound under `timeout` and with only `perl` on
  `PATH` (both "timed out", class 3), a gate exiting 127 (class 3), a gates
  file with an unknown kind or an unsafe or duplicate name (exit 2 before
  any launch), an unwritable log (exit 3 even for a warning), and a child
  exiting 130 (no subsequent gate starts);
- ratchet: no changed Markdown (`armed, not satisfied`, exit 0), a tracked
  file keeping its base count (pass), gaining one tell (fail), a new file
  with one tell (fail), a file under a verbatim directory (not read);
- grammar: a clean run (stderr empty, exit 0), findings of classes 1, 2 and 3
  in one run (exit 2), 1 and 3 (exit 3), a `begin_step` block dying under
  `set -e` (INCOMPLETE, class 3), every record followed by exactly one
  `fix:` line.

- **How to run the tests:** `<the plant's test command for shell tooling>`

## 7. References & neighbours

- **Doctrine:** `skills/toolcraft` (the durable-tool rules and the exit
  grammar this page implements).
- **Related tools:** `tool-corpus/ops/declared-consumer-link-generator.md`
  (the same exit vocabulary in one tool);
  `tool-corpus/testing/tiered-validation-ladder.md` and
  `tool-corpus/testing/long-stage-progress-runner.md` (running long gate
  sequences).
- **Sources:** distilled from practice; no external URL.

## 8. Changelog

- 2026-11-20: created from a harvest, with its implementation, from a gate
  runner and a multi-step record grammar proven in two projects; the exit
  grammar is the one the owner unified for every durable gate on this date;
  smoke-run in a scratch directory; the source projects' tests were not
  mined, so §6 states the cases to build.
