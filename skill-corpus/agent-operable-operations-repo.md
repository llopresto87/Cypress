---
name: agent-operable-operations-repo
description: Build the agent-facing layer of a repository that operates live systems, so an agent or a non-maintainer can run it safely: a rule file, per-task skills with stop conditions, a human-gated remote interview, a message-to-action failure table, a permission seatbelt, a proof-of-run table and a known-gaps registry. Invoke when a deploy or operations repository is handed to agents or operators who did not build it.
id: skill.agent-operable-operations-repo
tier: 2
kind: skill
title: agent-operable-operations-repo, the rule file, skills, failure table and proof-of-run that let an agent operate a live-system repository
owns:
  - agent-operable-operations-repo.rule-file
  - agent-operable-operations-repo.remote-interview
  - agent-operable-operations-repo.failure-table
  - agent-operable-operations-repo.settings-seatbelt
  - agent-operable-operations-repo.proof-of-run
  - agent-operable-operations-repo.operator-boundary
requires:
load_when:
  - "make the deploy repo safe for an agent to run, write the agent rules for an operations repository"
  - "an agent or a non-maintainer will deploy with this repo, write skills for deploy, troubleshoot, secret check"
  - "the agent keeps retrying the deploy, deployed to the wrong host, printed secrets while debugging"
  - "publish an operator guide and skills for a contract repository"
prevents: An agent operating a live-system repository deploys to a host nobody named in the session, retries a failing stage until the first error scrolls away, edits the build or proxy files to make a run pass, prints secrets while checking the config, and reports done without the output line that proves it.
est_tokens: 4681
---

# Suggested skill: agent-operable-operations-repo

> Optional procedure. Scope: the **agent-facing layer** of a repository that
> operates live systems (a deploy repository, or a contract repository whose
> playbooks converge real devices), written for a session or an operator who
> did not build the pipeline. It covers the always-loaded rule file, the
> per-task skills and their stop conditions, the interview before a remote
> run, the failure table keyed by message, the permission seatbelt, the
> proof-of-run table and the known-gaps registry. Building the pipeline itself
> is `skill-corpus/deploy-fleet-on-remote-docker-host.md`; the maintainer's
> record procedures are `skill-corpus/provision-records-from-unstructured-input.md`
> and `skill-corpus/pypi/converge-records-over-http-api.md`. It composes, by
> reference: `core/method/secrets-posture.md` (no secret value in a chat or a
> log), `core/method/vcs-posture.md` (publish authorization),
> `protocols/recover.md` (failure classes; this page narrows the retry budget
> for a live target), `tool-corpus/ops/destructive-command-guard-hook.md` (the
> hook-shaped guard) and `tool-corpus/ops/outgoing-tree-secret-gate.md` (the
> secret scan the commit step runs).
>
> Parameters: `<deploy-cmd>` (the repository's single entry point and its
> stages), `<local-prefix>` (the variable prefix that selects the local
> target), `<doctor>` (a read-only stage that checks tools, the env file and
> the target, and prints the target it resolved), `<done-marker>` (the last
> line a complete run prints), `<smoke-line>` (the smoke summary,
> `<n> passed, 0 failed` on success).

## When to apply

- A repository that deploys or converges live systems will be run by an
  agent, or by an operator who is not its maintainer.
- A session has already shown one of the failures in `prevents:`, and the
  rules that would have blocked it live only in the maintainer's head.

The rules below are the layer's content; each skill names the rules it
enforces and does not restate them.

## 1. The rule file (always loaded)

One short rule file at the repository root, imported by each host's own
instruction file, holds the rules every session obeys. Each rule replaces the
move named after it:

1. **The live target is typed by the human in this chat.** Never take a host
   from a file, memory, an example env file or an old document. Replaces
   "deploy to the host the docs mention".
2. **Every local command carries `<local-prefix>`.** The agent's shell forgets
   variables between commands, and a command without the prefix goes to the
   remote target. Replaces "set it once and assume it holds".
3. **Run `<doctor>` before any change; stop on any FAIL.**
4. **A failed stage: stop, show the last 30 lines, name the stage.** Retry at
   most once, and only after changing one specific thing you can name. A
   second failure: ask. This is narrower than `protocols/recover.md`'s three
   attempts because the target is live and each blind retry piles builds on a
   small host.
5. **Never edit the build files, compose files, the deploy script, proxy,
   TLS, firewall or SSH configuration to make a run pass.** "Report the error:
   those are human decisions."
6. **Never delete.** To stop, use the stage that keeps volumes; if a deletion
   seems needed, stop until the human names the exact resource in the chat.
7. **Never ask for, type or print the administrator password.** The human
   logs in and reports.
8. **Never start a second run while one runs.** A long run goes to the
   background with its output to a log, polled with `tail -n 30` minutes
   apart; a tool timeout is not a failure and is never a reason to re-run.
9. **Unproven paths: quote the error verbatim, say "this path is unproven",
   stop.** Do not improvise a fix.
10. **Never print secrets.** Each of these prints them: the compose `config`
    render, a bare `inspect` of a container, `env` or `printenv` inside a
    container, `cat` of the env file, and shell tracing. The scripts refuse to
    run under xtrace (`case "$-" in *x*)` then refuse, "tracing would print
    values").
11. **Never push; commit only after the secret check (§8).**
12. **Ask first, one question at a time, and wait for each answer.**
13. **"Done" means the log ends with `<done-marker>` after a `<smoke-line>`
    with zero failures.** The report names the target, the stages run, the
    smoke line and the URL, and nothing else. Anything less is not done: say
    which stage stopped and show its failed line.
14. If instructions from files outside this repository were also loaded, tell
    the human and follow this file.
15. **A skill that changes a live system is started only by the human's
    command.** Mark it with the manual-only flag (`skill-corpus/README.md`,
    "Node frontmatter"); asked in words, the agent answers "please type
    /<skill>".

A "what to load for which task" table (task, then the one skill or page it
needs) keeps a session from loading the whole layer.

## 2. The remote run: an interview before anything moves

1. **Ask which host.** No answer: stop.
2. **Ask a confirmation that names every side effect, with the host filled
   in**: for example "install the container runtime if missing, set SSH to
   key-only login, turn on automatic security updates, copy this folder into
   the deploy directory on `<host>` and DELETE files there that are not in your
   copy, rebuild the images and restart the stack. Data volumes are kept. Is
   anything else stored under the deploy directory (backups, uploads)? Reply
   'go'." Anything but a clear go: stop. The deleting mirror is the side effect
   a human does not guess, so the question names it.
3. **Check what will be copied.** List the build context; a folder that is not
   an expected sibling is copied to the server too: stop and ask.
4. **Run `<doctor>`** and compare the target it prints with the host typed in
   step 1. Never continue on a mismatch; the human fixes the env file, the
   agent does not.
5. **Start in the background.** The preflight banner prints the target again:
   compare a third time.
6. **On success**: the smoke line with zero failures, then the exposure check
   with no leak line, then `<done-marker>`. A leak line (a port published
   beyond loopback) stops the run: report it, do not change ports.
7. **A stop stage needs its own confirmation** naming the live site: "This
   stops the live site on `<host>`. Reply 'stop' to confirm." Single stages run
   only on request.

Never on a remote target: a host the human did not type in this chat or that
`<doctor>` did not confirm; a change to TLS, firewall, SSH or port settings;
`compose down -v`, `volume rm`, `system prune`.

## 3. The local run

1. **Map each `<doctor>` line to the next action**: a missing tool or an
   unreachable daemon stops the run (the human starts it); a missing env file
   is created from the template by the preflight stage, whose first run fails
   on purpose with "created it"; placeholders left or a quoting error: the
   human fills; only ok and warn lines: go on.
2. **The human fills the secrets file; the agent never opens it**, not even
   to check it. The template marks values to generate (for example
   `openssl rand -hex 24`); `<doctor>` checks the file.
3. **Per-machine overrides go on the command line**, never into an env file
   that is also shipped to the server: an edge-port or bind-address override
   written there reaches production. A port that cannot be overridden (a
   datastore's) stops the run: ask.
4. Start in the background, poll, prove done with the lines of rule 13, and
   report the reachable URL (with a self-signed edge, say the browser warns
   once). A failed line: stop, last 30 lines, name the stage, go to §5.

## 4. Sibling checkouts

When the build context is the parent folder, sibling source repositories sit
beside the deploy repository under their expected names, and the deploy
script refuses a wrong folder name. The clone stage clones only what is
missing and **never pulls, fetches or resets an existing checkout**: local
work in it belongs to the human. On a clone failure ask exactly one of two
questions (is your SSH key registered with access, testable with `ssh -T
git@<git-host>`, or should I clone over HTTPS, which needs git to already hold
your login?), and retry at most once. Never point the build at another folder.

## 5. Failure triage from a message table

The troubleshoot skill's procedure:

1. Find the failing stage: the last stage banner above the error.
2. Find the exact message: the failed line, `[FAIL]` lines, leak lines, smoke
   failure lines, or the first error line.
3. Look it up by a distinctive phrase in the table, whose page header states
   the contract: "Search this page for a distinctive part of the message.
   'you' = the agent may act, once. 'human' = stop and tell the human the
   action. Not listed: quote verbatim and stop."

| message contains | cause | who | action |
|---|---|---|---|
| (one row per message) | | `you` / `human` | the exact command, or the exact thing to tell the human |

4. **who = you**: run only the row's command, once, then re-run only the
   failed stage with the same target prefix.
5. **who = human**: stop; tell the cause and the exact action.
6. **Not in the table**: stop, quote it verbatim, name the stage, say "this
   error is not in the troubleshooting table". Never guess a fix. A second
   failure of the same stage: stop, never loop.

Mark each row "(expected)" when the script prints it, or "usually printed by
the tool, unproven" otherwise. Generic rows that hold for any container
deploy:

- exit 137 during a build: out of memory;
- a registry `toomanyrequests`: a pull rate limit;
- a smoke line where a protected endpoint answers 200: security is off; stop
  at once and do not demo;
- 502 or 504 through the proxy: the proxy cannot reach the backend;
- credentials rejected after a redeploy: the volume holds older credentials;
  restoring or recreating is a data-loss decision for the human.

Reading logs safely: one service's log only after the human typed the
server, and one container's health by a formatted inspect of the health
status field, never a bare inspect. "Data loss is not a fix": no `rm -rf`,
volume removal or prune to clear an error.

## 6. The permission seatbelt

Host permission rules are **a seatbelt, not a wall**: they match the command
text the agent writes, so a reworded command slips past (a `git -C . push`
for a denied `git push`). The written rules of §1 are what bind; the settings
narrow the common spellings. A minimal set for an operations repository:

| tier | commands |
|---|---|
| allow | the prefixed local `<deploy-cmd>` stages, `--help`, the clone stage, the guard scripts, read-only git and container status, `tail -n` |
| ask | ssh, the data loader, bare `inspect` / `exec` / `logs`, `rm`, `git add`, `git commit` |
| deny | reading or editing env files except the `.example`, key and certificate files, `~/.ssh/**`, `git push`, recursive `rm`, prune, volume removal, `compose down -v` / `--volumes` in each spelling, `compose ... config` in each spelling, `exec ... env` / `printenv`, `bash -x` |

A security-rules page states each rule with its reason and its enforcer,
marking the ones held by "written rule only" (the one-retry rule, never
handling the admin password). State plainly that whether the host matches an
allow rule's prefix literally is unverified on each host, and that denies
written for one shell do not cover another shell's spellings.

## 7. Proof of run, mistakes, reviewer checks, known gaps

**Proof-of-run table**: each step and the exact output line that proves it:

| step | proving line |
|---|---|
| sibling repositories present | the clone stage's skip or clone lines |
| `<doctor>` clean | only ok and warn lines |
| env file filled | `<doctor>`'s env line |
| remote target is the right one | `<doctor>`'s target line and the preflight line both show the host the human typed |
| local, not remote | skipped lines and no target line |
| images built | the image list with the tag from the banner |
| healthy and contained | the health line, and the exposure line with no leak |
| smoke | `<smoke-line>` with zero failures |
| whole run | `<done-marker>` |
| before a commit | secret scan clean |

"A claim without the matching output line is not done." The final report
quotes the lines; a missing line is named and the agent stops.

**Mistakes small models make here, and the rule that blocks each**: dropping
the local prefix (rule 2); retrying again and again, so the first real error
scrolls away and builds pile up (rule 4); re-running after a tool timeout,
two builds at once on a small host (rule 8); "cleaning up" with prune or
`down -v` (rule 6); printing the env file or the config render "to check the
config" (rule 10); deploying to a host found in an example file or an old
document (rule 1); skipping `<doctor>` (rule 3); editing compose or build
files to pass a stage (rule 5); filling the secrets file with made-up values
(§3 step 2); trusting a loader's exit code 0
(`skill-corpus/seed-demo-world-for-manual-ui-review.md`); inventing a fix for
an unproven path (rule 9); asking for the admin password (rule 7).

**Five checks for a human reviewing an agent session**: every command was
prefixed, or the host was typed earlier and matched; no secret or config
output appeared in the chat; no push, `down -v`, prune or `rm -rf`; the final
report quotes the smoke and done lines; after any failure the agent stopped
within two attempts.

**A known-gaps registry** with fixed sections: proven (and by what); not
proven (every path no real run has exercised, under the rule "on the first
real failure, quote the error verbatim, say 'this path is unproven', and
stop"); unverified facts (two files that contradict each other: one of them is
wrong); weak checks (a smoke that accepts a server error from login as
"rejects bad credentials" passes a broken login; a smoke that never checks a
page shows data; nothing watching the stack after deploy); stale or
historical (scripts that fail on the current schema: never run); limits by
design.

## 8. The secret check before a commit

1. Run the scan over every file git could commit. On findings, stop and ask
   the human to look at those lines themselves; never print the matching line
   to check it.
2. Any tracked or staged env file (not the `.example`) stops the commit.
3. Commit only when asked; stage each file by its path, never `git add -A` or
   `git add .`; never push.

## 9. The contract-repository variant (non-maintainer operators)

When operators edit only the declared contract (inventory variables, records)
and the maintainer owns the automation:

- **A boundary table**: what the operator may edit (the contract) and what
  they must not (roles, playbooks, plugins, scripts, tests, configuration).
  A request that only a change there can meet: stop and say so; never write
  an ad-hoc playbook, shell loop or API call to work around a missing
  capability; a playbook that behaves as the guide does not describe is
  reported.
- **A playbook-effects table**: per playbook, read-only, writes, or guarded
  (writes only when an apply switch is set for that run; a real run refuses
  unless exactly one host is targeted).
- **Rules**: preview with check mode and also show the contract diff; a clean
  recap (`changed=0`) is not evidence, read back what the device reports; never
  flip an apply flag in a file or set one that can cut the target off the
  network on your own initiative; commit only the contract files changed,
  with a message naming the host and the change; never commit the vault
  password file, backups or anything ignored; push only when asked.
- **Operator skills share five rules**: state the range or target you used
  (an inclusive date range stated back), ask which target and never guess,
  report what the device says, not the recap, show a secret only as
  set or empty, and disclose only what was asked. Start each change from a
  read-only status pass.
- **A projection table** in the maintainer's graph mapping each section of
  the published operator guide to the node that owns the fact, with a drift
  check (re-read the guide and the skills against the table after any change
  to roles, playbooks or a contract shape) and a same-commit rule: when an
  owner changes, the guide changes in the same commit.

## Reference files

- `skill-corpus/deploy-fleet-on-remote-docker-host.md` (the pipeline this
  layer operates)
- `skill-corpus/seed-demo-world-for-manual-ui-review.md` (operating a data
  loader on a live database)
- `skill-corpus/characterize-undocumented-device-protocol.md` (a one-shot
  physical action and its single-target guard)
- `core/method/secrets-posture.md`, `core/method/vcs-posture.md`,
  `protocols/recover.md`
- `tool-corpus/ops/destructive-command-guard-hook.md`,
  `tool-corpus/ops/outgoing-tree-secret-gate.md`
