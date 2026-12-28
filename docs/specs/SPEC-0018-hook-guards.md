---
status: back-written
status_date: 2026-11-30
owner: architect
status_evidence: tests/test-bound-hook.sh, tests/test-nested-checkout.sh and tests/test-resume-hook.sh, all wired into tests/run.sh; every contract below names the existing case that asserts it, and no case was written for this spec
---

# SPEC-0018: the hook guards

## 0. Metadata

- **Identifier:** SPEC-0018-hook-guards
- **Status:** see frontmatter (single home)
- **Owner:** architect
- **Date:** 2026-11-30
- **Last reviewed:** 2026-11-30
- **Related grill section:** none (back-written over shipped behavior)
- **Related ADRs:** adr-0003-enforcement-layering-honesty (each guard is
  preventive and fails open on its own bug); adr-0024-one-hook-core-per-session-residency
  (one `bound-hook.py` core serves Claude Code, OpenCode and Codex CLI);
  [ADR-0040](../decisions/adr-0040-codex-cli-first-class.md);
  adr-0035-evidence-authorizes-a-change
- **Related specs:** SPEC-0001-install-placement (it places the hooks, wires
  them, and owns BLOCKING_HOOK_WIRING_FAILS_OPEN_ON_A_MISSING_SCRIPT and
  CHECK_REPORTS_A_MISSING_BLOCKING_HOOK_SCRIPT); SPEC-0003-per-prompt-injection
  (OPENCODE_SHELL_GUARD_REFUSES_WITH_THE_CORES_REASON, the plugin side of the
  OpenCode envelope, and STATUS_HOOK_RESETS_LEDGER, the reset this spec bounds);
  SPEC-0005-cycle-economy (RESUME_GUARD_FOLLOWS_THE_CONFIGURED_CACHE_LIFETIME,
  how the resume guard resolves the lifetime)
- **Related wiki pages:** `core/method/bounded-execution.md`
  (`toolcraft.bounded-execution`); `integrations/claude-code/README.md`, Hooks
- **Supersedes:** none
- **Superseded by:** none
- **Contract form:** kinds
- **Trust path:** yes
- **Sign-offs:** product [ ] · architect [ ] · tester [ ] · security [ ]

## 1. Summary

Three guards ship into every Claude Code plant and run on input the seed does
not control. `bound-hook.py` (`integrations/claude-code/bound-hook.py`,
placed at `.claude/bound-hook.py` and `.codex/bound-hook.py` for the
PreToolUse Bash guard and called by the OpenCode plugin) refuses a blocking-prone shell command that carries
neither a bound nor a detached launch. The plant-root boundary
(`_is_plant_root`, held byte-identical in `route-hook.py`, `status-hook.py` and
`agent-lint.py` by `tests/seed-lint.py`) stops each upward walk for a plant
artifact at the first directory holding `.git` or `.cypress/`, so a plant
checked out inside another checkout never selects, and never executes, the
ancestor's script or roster. `resume-hook.py`
(`integrations/claude-code/resume-hook.py`, the PreToolUse guard on
SendMessage) refuses new work sent to a worker whose prompt cache is cold.
Each is a security control: it refuses an input class, and fails open on input
it cannot read. This spec states the classes each refuses and allows exactly
as the existing cases assert them. The original spec was back-written over
the guard core. Codex CLI uses the same decision contract.

## 2. Scope

- **In scope:**
  - `bound-hook.py`: every label group of `tests/test-bound-hook.sh`, its five
    `opencode:` cases (the core's side of the OpenCode envelope) among them.
    Codex CLI submits the same `Bash` command shape and uses exit 2 to refuse
  - the plant-root boundary of the upward walks: `tests/test-nested-checkout.sh`,
    the ancestor-denied cases, the own-root cases and the status-hook reset case
  - `resume-hook.py`: every case of `tests/test-resume-hook.sh` except X507,
    the path-like-id path-traversal case among them
- **Harness self-tests, not contracts:** the two cases of
  `tests/test-nested-checkout.sh` named
  `caseROSTER_DEFAULT_RESOLVES_INSIDE_THE_SEED` and
  `caseROSTER_NESTED_SEED_GATE_MATCHES_A_STANDALONE_COPY` check where the
  seed's own `tests/test_agent_lint.py` finds its roster (`<seed>/agents`, or
  `CYPRESS_ROSTER_DIR` verbatim) and that its verdict nested in a host equals
  a standalone copy's. They test the seed's test suite, nothing a plant
  receives, and this spec holds no contract for them.
- **Out of scope:**
  - X507 and how the resume guard resolves the cache lifetime (SPEC-0005,
    RESUME_GUARD_FOLLOWS_THE_CONFIGURED_CACHE_LIFETIME). Its `And` clause calls
    the host cut-off case, the `continuation:` declaration and fail-open
    "unchanged"; this spec states those guards and the cases that hold them,
    at the default lifetime of 300 seconds the cases run under
  - the wiring of both guards, their existence test and `install.sh --check`
    (SPEC-0001)
  - the OpenCode plugin's handling of the core's answer under bun (SPEC-0003,
    OPENCODE_SHELL_GUARD_REFUSES_WITH_THE_CORES_REASON)
  - what status-hook writes into a ledger it resets (SPEC-0003)
  - the byte-identity of the three boundary blocks, a `tests/seed-lint.py`
    check (`check_canonical_plant_root_boundary`), not a case of these files

## 3. User-facing behavior

A model in a plant issues `npm install`. The host does not run it; the model
reads `[bound-hook] BLOCKED:` with the command quoted and two forms it can
re-issue: bounded with `timeout`, or detached with `setsid nohup`, a log and a
recorded pid. Codex CLI wires the Bash guard with `^Bash$` after hook
trust. The worker cache and continuation guard applies on Claude Code. A plant checked out inside another repository routes, lints and
resets against its own files only. A lead that sends new work to a worker that
handed back long ago is refused, told to brief a fresh worker, and told how to
declare a small follow-up with `continuation:`.

## 4. Functional contracts

Every bound-hook contract pipes a PreToolUse payload,
`{"hook_event_name": "PreToolUse", "tool_name": <tool>, "tool_input":
{"command": <command>}}`, into `python3 integrations/claude-code/bound-hook.py`
and reads its exit code: 2 refuses, 0 allows. A command is named below as the
test spells it. The nested-checkout contracts build an ancestor repository
(`git init`) that owns a roster agent `ancestor-owned`, a
`docs/graph/status-register.py` and a `docs/graph/graph-lint.py`, and a plant
nested two levels below it with its own `git init` and the seed's
`agent-lint.py`, `status-hook.py`, `route-hook.py` and `frontmatter.py` in its
`.claude/`. The resume contracts pipe a SendMessage payload,
`{"tool_name": "SendMessage", "transcript_path": <session>.jsonl,
"tool_input": {"to": <id>, "message": <text>}}`, into
`resume-hook.py` with the worker transcripts at
`<session>/subagents/agent-<id>.jsonl`, whose mtime is the worker's last
activity, and no lifetime configured (300 seconds).

### Contract: BOUND_HOOK_REFUSES_A_BARE_BLOCKING_PRONE_COMMAND
- **Given:** a Bash command with no bound and no detached launch: service
  control (`systemctl --user daemon-reload`, `service nginx restart`), an
  installer (`./install.sh`), privilege escalation into a package manager
  (`sudo apt install x`), a package install (`npm install`, `apt-get update`,
  `pacman -Syu`, `pip install requests`), a build (`make`, `make test`,
  `cargo build --release`, `cmake --build build`), a follower (`tail -f
  app.log`, `journalctl -f -u web`), an attached container (`docker run ubuntu
  bash`, `docker exec -it web sh`), or `ssh host uptime` without BatchMode
- **When:** the hook reads it
- **Then:** it exits 2
- **Check:** covered — `tests/test-bound-hook.sh::pacman` (the group labelled "... blocks", from "bare service control blocks" to "bare service blocks")

### Contract: BOUND_HOOK_ALLOWS_A_BOUNDED_COMMAND
- **Given:** a blocking-prone command under a `timeout N` prefix: `timeout 30
  systemctl ...`, `timeout 600 make`, `timeout 900 cargo build --release`,
  `timeout 120 apt-get update`, `timeout 300 ssh host uptime`, `timeout 10
  tail -f app.log`, the `timeout -k 5 30` form, and the bound after a leading
  `cd /x &&` or after `FOO=1 nice -n 5`
- **When:** the hook reads it
- **Then:** it exits 0
- **Check:** covered — `tests/test-bound-hook.sh::nice` (the group labelled "bound ... passes", "timeout -k form passes" and "bound after env assignments and nice passes")

### Contract: BOUND_HOOK_EXEMPTS_A_NON_BLOCKING_FORM
- **Given:** a command of a blocking-prone tool in a form that returns:
  `apt-cache policy curl`, `apt-mark showhold`, `docker run -d ...`, `docker
  ps`, `ssh -o BatchMode=yes host uptime`, `systemctl is-active foo`,
  `systemctl --user show foo`, `systemctl --user status foo`, `make -n`,
  `service nginx status`
- **When:** the hook reads it
- **Then:** it exits 0
- **Check:** covered — `tests/test-bound-hook.sh::BatchMode` (the cases "apt-cache is not the package manager" to "ssh with BatchMode passes", and the read-only queries and dry runs)

### Contract: BOUND_HOOK_ALLOWS_ONLY_A_DETACHED_LAUNCH_WITH_LOG_AND_PID
- **Given:** a launch under `setsid`, `nohup` or both, backgrounded with `&`,
  its output redirected to a file and `$!` written to a pid file, and in turn
  `setsid ./install.sh &` with no log and no pid
- **When:** the hook reads each
- **Then:** the first exits 0, for `nohup` alone, `setsid` alone and both, an
  installer among them; the second exits 2
- **And:** match the log and pid to the launched job. A later `$!` belongs
  to the most recent background job. Check adjacent commands separately.
  A timeout on a quoted shell script covers its boundable steps.
- **Check:** covered — `tests/test-bound-hook.sh::bench.pid` (the cases "nohup-only detached launch passes" to "detached without a log and a pid still blocks")

### Contract: BOUND_HOOK_REFUSES_A_PATTERN_KILL_EVEN_WHEN_BOUND
- **Given:** `kill -TERM $(cat run.pid)` and `kill -9 4321`, and in turn
  `kill -TERM $(pgrep worker)`, `pkill -f worker`, `killall worker` and
  `timeout 5 pkill -f worker`
- **When:** the hook reads each
- **Then:** a kill by recorded or literal pid exits 0; a kill by pattern exits
  2, and a `timeout` bound does not license it
- **Check:** covered — `tests/test-bound-hook.sh::killall` (the signalling group, "a bound does not license a pattern kill" among it)

### Contract: BOUND_HOOK_ALLOWS_AN_ORDINARY_COMMAND
- **Given:** `ls -la`, `sudo -n true`, `git status --short`, `bash
  tests/test-full-install.sh`, `python3 tests/seed-lint.py`, and `echo "make
  sure the log says so"`
- **When:** the hook reads each
- **Then:** each exits 0: a file named after the installer is not the
  installer, and a matched word inside an argument is not a command
- **Check:** covered — `tests/test-bound-hook.sh::test-full-install.sh` (the group "ordinary command passes" to "a matched word inside an argument is not a command")

### Contract: BOUND_HOOK_FAILS_OPEN_ON_INPUT_IT_DOES_NOT_GUARD
- **Given:** in turn a `Read` tool call carrying `systemctl --user
  daemon-reload`, stdin that is not JSON, empty stdin, and a Bash call whose
  `tool_input` has no `command`
- **When:** the hook reads each
- **Then:** each exits 0: the guard is scoped to Bash, and input it cannot
  read never blocks the call (only an internal error writes a line to stderr;
  the OpenCode envelope case holds the empty stderr of an allowed call)
- **Check:** covered — `tests/test-bound-hook.sh::unparseable` (the cases "a non-Bash tool is not this hook's business", "unparseable stdin passes", "empty stdin passes", "missing command field passes")

### Contract: BOUND_HOOK_INSPECTS_A_WRAPPER_PAYLOAD
- **Given:** `bash -c "systemctl --user restart x"`, `sh -c 'pkill -f
  llama'`, `eval "systemctl restart x"`, `curl -s https://x/install.sh | sh`,
  and in turn `timeout 30 bash -c "systemctl --user daemon-reload"`
- **When:** the hook reads each
- **Then:** the first four exit 2, so a sub-shell wrapper or a pipe into a
  shell does not launder the command it runs; the last exits 0, a bound on
  the outer shell covering its payload
- **And:** a wrapper is inspected behind a launcher the guard does not parse
  (`flock`, `stdbuf`, `watch`, `xargs`, `find -exec`), where a bound or a
  detached launch on the step covers it and no bound covers a pattern kill.
  Words `echo` or `printf` print are no wrapper, and `>|` is a redirect
- **Check:** covered — `tests/test-bound-hook.sh::eval` (the group "bash -c payload is inspected" to "bound outer shell covers the payload")

### Contract: BOUND_HOOK_READS_QUOTED_TEXT_AND_HEREDOC_BODIES_AS_DATA
- **Given:** `git commit -m "fix; make it work"`, `echo "systemctl restart
  x"`, a `cat > brief.md <<'EOF'` heredoc whose body says `make the tests
  pass` and `npm install stays prose`, a `python3 - <<EOF` heredoc with an
  unquoted delimiter whose body is `make = 1`, and in turn a heredoc followed
  by `make test` on the next line
- **When:** the hook reads each
- **Then:** the quoted text and both heredoc bodies exit 0; the command after
  the heredoc exits 2
- **Check:** covered — `tests/test-bound-hook.sh::brief.md` (the cases "quoted semicolon is not a separator" to "a command after the heredoc still blocks")

### Contract: BOUND_HOOK_REFUSES_AN_EQUIVALENT_SPELLING
- **Given:** another spelling of a refused operation, bare: `npm i`, `npm
  add`, `npm clean-install`, `npm ic`, `pnpm install`, `pnpm i`, `pnpm add`,
  `yarn install`, `yarn add`, `bun install`, `bun add`, `python -m pip
  install`, `python3 -m pip install`, `python3.14 -m pip install`, `uv pip
  install`, `podman run alpine sh`, `docker container run alpine sh`,
  `nerdctl run alpine sh`, `docker exec -ti`, `docker exec -i -t`, `docker
  exec --interactive --tty`, `podman exec -it`, `cargo b`, `gmake`, `gmake
  test`, `tail -F app.log`, `tail -n 20 --follow app.log`, `journalctl
  --follow -u web`, and `pnpm install` after a heredoc
- **When:** the hook reads each
- **Then:** each exits 2
- **Check:** covered — `tests/test-bound-hook.sh::nerdctl` (the R7 group "npm i is npm install" to "journalctl --follow is journalctl -f", and "a new spelling after a heredoc still blocks")

### Contract: BOUND_HOOK_EQUIVALENT_SPELLING_KEEPS_THE_BOUND_AND_THE_EXEMPTIONS
- **Given:** an equivalent spelling under `timeout N` (`npm i`, `pnpm
  install`, `yarn add`, `bun install`, `python -m pip install`, `uv pip
  install`, `tail -F`, `journalctl --follow`, `podman exec -it`, `gmake`,
  `cargo b`), and `gmake -n` and `podman run -d alpine sleep 1`
- **When:** the hook reads each
- **Then:** each exits 0
- **Check:** covered — `tests/test-bound-hook.sh::gmake` (the cases "bound npm i passes" to "detached podman run passes")

### Contract: BOUND_HOOK_LEAVES_A_NON_EQUIVALENT_COMMAND_ALONE
- **Given:** `npm info`, `npm list`, `npm run lint`, `pnpm list`, `yarn why`,
  `bun run dev.ts`, `python -m pytest tests`, `python3 -m pip list`, `python3
  -m pip --version`, `uv pip list`, `uv run pytest`, `podman ps`, `docker
  container ls`, `docker exec web ls`, `docker exec -i web cat
  /etc/hostname`, `cargo test`, `tail -n 5 app.log`, `journalctl -u web
  --no-pager`, `git log --follow src/a.py`, `echo gmake`, and the new
  spellings inside double quotes, single quotes or a heredoc body
- **When:** the hook reads each
- **Then:** each exits 0
- **Check:** covered — `tests/test-bound-hook.sh::pytest` (the cases "npm info is not an install" to "a heredoc body holding the new spellings is not a command")

### Contract: BOUND_HOOK_REFUSAL_NAMES_BOTH_ACCEPTED_FORMS
- **Given:** `systemctl --user daemon-reload`
- **When:** the hook refuses it
- **Then:** stderr holds `timeout `, the command quoted whole, `setsid` or
  `nohup`, `$!` and `.pid`: the bounded form and the detached form, with a
  recorded pid, for the offending command
- **Check:** covered — `tests/test-bound-hook.sh::offending` (the case "a block names both accepted forms for the offending command")

### Contract: BOUND_HOOK_CORE_ANSWERS_THE_OPENCODE_ENVELOPE
- **Given:** the payload as the OpenCode plugin sends it, serialised with no
  spaces, run as `python3 -S bound-hook.py`
- **When:** the core reads `npm install`, `pkill -f worker`, `timeout 60 npm
  install`, `ls -la`, and a command holding a quote and a backslash ahead of
  `&& make test`
- **Then:** stdout is empty every time; an allowed command exits 0 with stderr
  empty; a refused one exits 2 with stderr starting `[bound-hook] BLOCKED: `
  and carrying the bounded form `timeout `; the quoted, backslashed command
  reaches the core whole and is refused for its `make test`
- **Check:** covered — `tests/test-bound-hook.sh::oc_expect` (the five `opencode:` cases)

### Contract: ASK_HOOK_SENDS_A_QUESTION_BACK_ONCE
- **Given:** a Claude Code session about to end its turn on a question for the
  owner, or to open the `AskUserQuestion` dialog
- **When:** `CYPRESS_ASK_CHECK=1` and `ask-hook.py` reads the Stop or PreToolUse payload
- **Then:** Stop answers `{"decision": "block"}` and the dialog exits 2, each with
  the four checks and the mark `[ask-hook <prompt id>]`; a transcript already
  holding that mark, a turn another Stop hook continued, a worker, plan mode, a
  message whose end asks nothing, and unreadable input are let through
- **And:** by default both events pass silently without reading the transcript
- **Check:** covered — `tests/test-resume-hook.sh::X995`

### Contract: NESTED_PLANT_ROUTE_NEVER_SELECTS_THE_ANCESTOR_ROSTER
- **Given:** the nested plant, with no roster of its own, and the ancestor's
  agent `ancestor-owned` whose trigger is the routed phrase
- **When:** `python3 .claude/agent-lint.py --route "anything at all please"`
  runs from the plant's root
- **Then:** it refuses with exit 2 and the line `FATAL: no .claude/agents/ or
  docs/graph/agents/ roster found`, and its output never names
  `ancestor-owned`
- **Check:** covered — `tests/test-nested-checkout.sh::ancestor-owned` (the `--route` arm of case 1; a crash (exit 1) and the boundary removed (exit 0, routing to the ancestor) each fail it)

### Contract: NESTED_PLANT_LINT_REPORTS_NO_FOREIGN_ROSTER
- **Given:** the same nested plant
- **When:** `python3 .claude/agent-lint.py --lint` runs from its root
- **Then:** it refuses with exit 2 and the same `FATAL: no .claude/agents/ or
  docs/graph/agents/ roster found` line: the walk finds no roster inside the
  plant and never lints one above it
- **Check:** covered — `tests/test-nested-checkout.sh::refuse` (the `--lint` arm, "agent-lint --lint did not refuse for want of a roster of its own"; the boundary removed lints the ancestor's roster, exit 1, and fails it)

### Contract: NESTED_PLANT_HOOKS_SELECT_NO_ANCESTOR_SCRIPT
- **Given:** the same nested plant, and the ancestor's
  `docs/graph/status-register.py` and `docs/graph/graph-lint.py`
- **When:** `status-hook.py`'s `find_register()` and `route-hook.py`'s
  `find_lint()` run from the plant's root
- **Then:** each returns `None` for the artifact: the walk stops at the
  plant's own `.git`, so neither ancestor script is selected to execute
- **Check:** covered — `tests/test-nested-checkout.sh::find_lint` (the `status-hook.py:find_register` and `route-hook.py:find_lint` probes)

### Contract: NESTED_PLANT_FINDS_ITS_OWN_ARTIFACTS_AT_ITS_ROOT
- **Given:** the plant given its own `docs/graph/status-register.py` and a
  roster holding the seed's `03-reviewer.md` under `docs/graph/agents/`
- **When:** `find_register()` and `agent-lint.py --lint` run from
  `deep/nested/dir` below the plant's root
- **Then:** `find_register()` returns a path, not `None`, and the `--lint`
  output names `03-reviewer`: the walk stops at the plant's root, that
  directory included, not before it
- **Check:** covered — `tests/test-nested-checkout.sh::lint_out` (case 2, the own-root probes)

### Contract: NESTED_PLANT_STATUS_RESET_STAYS_IN_THE_PLANT
- **Given:** the ancestor and the plant each holding a ledger
  `.cypress/session/<id>.json` with `prompt_count` 3 for the same session id,
  and the plant given a `docs/graph/graph-lint.py`
- **When:** `status-hook.py` runs on `SessionStart` for that id from below the
  plant's root
- **Then:** the ancestor's ledger is byte-identical to before, and the plant's
  ledger has `prompt_count` 0: the reset `status-hook.py` borrows from its
  sibling `route-hook.py` lands inside the plant only
- **Check:** covered — `tests/test-nested-checkout.sh::ancestor_before` (the sibling-reset case)

### Contract: RESUME_GUARD_REFUSES_NEW_WORK_TO_A_COLD_WORKER_THAT_HANDED_BACK
- **Given:** a worker whose last assistant record is a `SubagentHandback`
  call, idle 2 hours, and in turn one idle 10 minutes
- **When:** the guard reads a message `Implement increment 12` to each
- **Then:** each exits 2: past the 5-minute default lifetime, new work for a
  worker that handed back is refused
- **Check:** covered — `tests/test-resume-hook.sh::acold` (the cases "cold worker that handed back, new work: refused" and "worker idle 10 min that handed back: refused")

### Contract: RESUME_GUARD_ALLOWS_A_WARM_WORKER
- **Given:** a worker that handed back and whose transcript was just written
- **When:** the guard reads a message `Implement increment 12` to it
- **Then:** it exits 0
- **Check:** covered — `tests/test-resume-hook.sh::awarm` (the case "warm worker: allowed")

### Contract: RESUME_GUARD_ALLOWS_A_WORKER_THE_HOST_CUT_OFF
- **Given:** a worker idle 2 hours whose last assistant record carries
  `isApiErrorMessage: true`, with the error `rate_limit`, and in turn
  `server_error`
- **When:** the guard reads a resume message to each
- **Then:** each exits 0: a worker the host cut off still owes its handback
- **Check:** covered — `tests/test-resume-hook.sh::isApiErrorMessage` (the cases "cold worker cut by a usage limit" and "cut by a server error: resume allowed")

### Contract: RESUME_GUARD_ALLOWS_A_DECLARED_CONTINUATION
- **Given:** the cold worker that handed back
- **When:** the guard reads a message starting `continuation: usage limit
  lifted, finish increment 11`
- **Then:** it exits 0
- **Check:** covered — `tests/test-resume-hook.sh::lifted` (the case "cold worker, declared continuation: allowed")

### Contract: RESUME_GUARD_FAILS_OPEN_ON_WHAT_IT_CANNOT_READ
- **Given:** in turn a message to a worker with no transcript (`anone`), a
  Bash tool call, stdin that is not JSON, and a SendMessage with no
  `transcript_path`
- **When:** the guard reads each
- **Then:** each exits 0
- **Check:** covered — `tests/test-resume-hook.sh::anone` (the cases "unknown worker", "another tool", "unparseable stdin" and "no transcript path: allowed")

### Contract: RESUME_GUARD_ALLOWS_A_PATH_LIKE_WORKER_ID
- **Given:** a SendMessage whose `to` is the path-like id `../../etc`
- **When:** the guard reads it
- **Then:** it exits 0 with nothing on stderr, even when a cold transcript that
  handed back sits where the unchecked path `agent-../../etc.jsonl` would
  resolve: the id is refused as a path before any path is built (with the id
  check removed, the hook reads that transcript, refuses the call and fails
  the case)
- **Check:** covered — `tests/test-resume-hook.sh::path-like` (the case "path-like id: allowed, never resolved")

### Contract: RESUME_GUARD_REFUSAL_NAMES_THE_DECLARATION_AND_THE_RULE
- **Given:** the cold worker that handed back
- **When:** the guard refuses new work to it
- **Then:** stderr holds `continuation:`, `delegation.continuation` and
  `handed back`
- **Check:** covered — `tests/test-resume-hook.sh::delegation.continuation` (the case "refusal names the declaration and the rule")

## 5. Non-functional requirements

- **Security:** each guard refuses only by exit 2 with its reason on stderr,
  and allows every input it cannot read; a bug inside a guard degrades to no
  guard and never blocks every call (ADR-0003, preventive with a fail-open
  floor). A missing script is the wiring's case (SPEC-0001).
- **Compatibility:** stdlib Python 3, run under `python3 -S` by both wirings;
  no network and no file outside the plant read by the boundary walks.

## 6. Data shapes

The PreToolUse payload: `{"hook_event_name": "PreToolUse", "tool_name":
string, "tool_input": {"command": string}}` for Bash, and `{"tool_name":
"SendMessage", "transcript_path": string, "tool_input": {"to": string,
"message": string}}` for SendMessage. A bound-hook refusal's first stderr line:
`[bound-hook] BLOCKED: `<command>` is blocking-prone (<name>) and carries no
bound.` A worker transcript: `<transcript_path without .jsonl>/subagents/agent-<to>.jsonl`.

## 7. Failure modes

### Failure: GUARD_CANNOT_READ_ITS_INPUT
- **Trigger:** stdin that is not JSON, empty stdin, a payload with no command
  or no transcript path, a worker with no transcript
- **Response:** exit 0, the call proceeds (BOUND_HOOK_FAILS_OPEN_ON_INPUT_IT_DOES_NOT_GUARD,
  RESUME_GUARD_FAILS_OPEN_ON_WHAT_IT_CANNOT_READ)
- **Side effects:** none; resume-hook writes one `not checked` line on stderr
  for unparseable stdin, bound-hook writes nothing
- **Recovery:** none needed; the guard is off for that one call

### Failure: NESTED_PLANT_HAS_NO_ARTIFACT_OF_ITS_OWN
- **Trigger:** a nested plant without its own roster, register or linter
- **Response:** the walk returns none rather than the ancestor's
  (NESTED_PLANT_HOOKS_SELECT_NO_ANCESTOR_SCRIPT,
  NESTED_PLANT_LINT_REPORTS_NO_FOREIGN_ROSTER)
- **Side effects:** none
- **Recovery:** install or grow the plant's own artifacts

## 8. Examples

```text
$ printf '%s' '{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"npm install"}}' \
    | python3 -S .claude/bound-hook.py; echo $?
[bound-hook] BLOCKED: `npm install` is blocking-prone (npm install) and carries no bound.
...
  (a) bounded:  timeout 30 npm install
  (b) detached: setsid nohup npm install > npm-install.log 2>&1 & echo $! > npm-install.pid
2
```

## 9. Acceptance criteria

- [x] AC-1: a blocking-prone command, in any spelling the cases list, runs
  only bounded or detached with a log and a pid; maps to
  BOUND_HOOK_REFUSES_A_BARE_BLOCKING_PRONE_COMMAND,
  BOUND_HOOK_ALLOWS_A_BOUNDED_COMMAND,
  BOUND_HOOK_ALLOWS_ONLY_A_DETACHED_LAUNCH_WITH_LOG_AND_PID,
  BOUND_HOOK_REFUSES_AN_EQUIVALENT_SPELLING,
  BOUND_HOOK_EQUIVALENT_SPELLING_KEEPS_THE_BOUND_AND_THE_EXEMPTIONS
- [x] AC-2: a process is signalled by pid, never by pattern; maps to
  BOUND_HOOK_REFUSES_A_PATTERN_KILL_EVEN_WHEN_BOUND
- [x] AC-3: the guard does not over-block, cannot be laundered through a
  wrapper, reads quoted text and heredoc bodies as data, and never blocks on
  its own failure; maps to BOUND_HOOK_EXEMPTS_A_NON_BLOCKING_FORM,
  BOUND_HOOK_ALLOWS_AN_ORDINARY_COMMAND,
  BOUND_HOOK_LEAVES_A_NON_EQUIVALENT_COMMAND_ALONE,
  BOUND_HOOK_INSPECTS_A_WRAPPER_PAYLOAD,
  BOUND_HOOK_READS_QUOTED_TEXT_AND_HEREDOC_BODIES_AS_DATA,
  BOUND_HOOK_FAILS_OPEN_ON_INPUT_IT_DOES_NOT_GUARD
- [x] AC-4: a refusal tells the model how to re-issue the command, on both
  hosts; maps to BOUND_HOOK_REFUSAL_NAMES_BOTH_ACCEPTED_FORMS,
  BOUND_HOOK_CORE_ANSWERS_THE_OPENCODE_ENVELOPE
- [x] AC-5: a nested plant never selects an ancestor's roster, script or
  ledger, and still finds its own at its root; maps to
  NESTED_PLANT_ROUTE_NEVER_SELECTS_THE_ANCESTOR_ROSTER,
  NESTED_PLANT_LINT_REPORTS_NO_FOREIGN_ROSTER,
  NESTED_PLANT_HOOKS_SELECT_NO_ANCESTOR_SCRIPT,
  NESTED_PLANT_FINDS_ITS_OWN_ARTIFACTS_AT_ITS_ROOT,
  NESTED_PLANT_STATUS_RESET_STAYS_IN_THE_PLANT
- [x] AC-6: new work goes to a fresh worker, except a cut-off worker or a
  declared continuation, and the guard fails open on what it cannot read;
  maps to RESUME_GUARD_REFUSES_NEW_WORK_TO_A_COLD_WORKER_THAT_HANDED_BACK,
  RESUME_GUARD_ALLOWS_A_WARM_WORKER,
  RESUME_GUARD_ALLOWS_A_WORKER_THE_HOST_CUT_OFF,
  RESUME_GUARD_ALLOWS_A_DECLARED_CONTINUATION,
  RESUME_GUARD_FAILS_OPEN_ON_WHAT_IT_CANNOT_READ,
  RESUME_GUARD_ALLOWS_A_PATH_LIKE_WORKER_ID,
  RESUME_GUARD_REFUSAL_NAMES_THE_DECLARATION_AND_THE_RULE

## 10. Test design

none: every contract is `covered` by an existing test, named on its Check
line. No test was written for this spec. The gaps the existing cases leave on
these security controls are §11's, each owed a decision rather than a test
written here.

Setup sharing: the bound-hook cases need no fixture; the nested-checkout cases
share one ancestor and one nested plant built once; the resume cases share one
session directory of worker transcripts aged once with `os.utime`.

## 11. Open questions

| Question | Why it matters | Current assumption | Owner | Resolves by |
|---|---|---|---|---|
| The boundary also stops at a directory holding `.cypress/`; every nested case uses `.git` | a plant stamped but not a git checkout relies on the untested half | the `.cypress/` stop is code, unasserted, and left out of §4 | security | the owner's decision |
| A resume `continuation:` declaration is matched case-insensitively after leading whitespace; the case sends it lower-case at the start | a mixed-case or indented declaration passes by code, unasserted | left out of §4 | architect | none needed unless a defect shows |

## 12. Changelog

- 2026-11-30 — created back-written from the existing tests by the owner's
  decision of 2026-11-30 to pay the spec debt found by the evidence-first
  conversion of the seed's suite; no behavior changed. The nested-checkout
  cases reproduce a shipped defect: per the comments of `route-hook.py`'s
  `find_lint` and `agent-lint.py`'s boundary, the unbounded walk once executed
  an ancestor repository's `graph-lint.py` and routed to its roster from a
  nested checkout, and those contracts state the corrected behavior. The
  equivalent-spelling contracts (R7 in the case comments) close a gap in the
  blocklist rather than a reported defect. The two ROSTER cases of
  `tests/test-nested-checkout.sh` are recorded in §2 as harness self-tests.
- 2026-11-30 — three §11 questions settled by strengthening the tests, each shown
  by a mutant the old test passed: RESUME_GUARD_ALLOWS_A_PATH_LIKE_WORKER_ID now
  asserts the path is never resolved (a planted transcript where the traversal
  would land); NESTED_PLANT_ROUTE_NEVER_SELECTS_THE_ANCESTOR_ROSTER and
  NESTED_PLANT_LINT_REPORTS_NO_FOREIGN_ROSTER now assert the exit-2 refusal (the
  `--route` arm had asserted nothing, `--route` exiting 2 there); the bound-hook
  docstring and README now say what the code does (exit 0, empty stderr), so
  BOUND_HOOK_FAILS_OPEN_ON_INPUT_IT_DOES_NOT_GUARD states it.

- 2026-12-13 — Codex places the shared guard and dispatches its native
  `PreToolUse` Bash payload to it under ADR-0040. The guard keeps its
  exit-2 refusal contract. Codex wiring and hook trust are separate from
  the core's decision.
- 2026-12-22 — ASK_HOOK_SENDS_A_QUESTION_BACK_ONCE: rereading past stops showed that
  wording alone leaves about a third of the needless questions, most already answered
  or findable, so the check runs at the moment of asking (ADR-0041).
- 2026-12-26. Bind timeouts, detached jobs and exemptions to the steps they cover.
- 2026-12-28. Inspect wrapper payloads behind unparsed launchers again, and read `>|` as a redirect.
