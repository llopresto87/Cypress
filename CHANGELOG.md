# Changelog

## 14.2.0 — open SSH folders in the Workspace (2026-12-30)

CYPRESS Workspace 0.4.0 can save a folder on another machine as a project or a bookmark and open a terminal in it over SSH. The rest of CYPRESS is unchanged from 14.1.7.

- **Add SSH…** in Projects and Bookmarks saves a destination, a remote folder and what to start there: a shell, Claude Code, OpenCode, Codex or Prime Agent.
- A restored pane waits for **Start console**. If resume is on, it then asks the remote agent for its latest session in that folder. When several panes share the same destination, folder and agent, each starts fresh.
- tmux and GNU Screen are optional. Choose one to rejoin a terminal session that is still running on the remote host.
- If the connection or the folder fails, the pane says so and stays remote. It never falls back to a local terminal.

### Before you use it

Your system OpenSSH client must already trust the host and log in with a key that needs no prompt. The remote login shell must understand POSIX commands. Remote files do not open in the document inspector.

Saving the first SSH folder upgrades `workspace.json` to version 9, and older Workspace builds refuse that file. Back up `~/.cypress-workspace` (`%LOCALAPPDATA%\cypress-workspace` on Windows) first if you may go back.

### Verification limits

SSH was tested on Linux with a stand-in client, and with real tmux and GNU Screen sessions on the same machine. It has not been tested against a live remote host, or by hand on macOS or Windows.

## 14.1.7 — stop blocking finished work (2026-12-28)

A review of the changes since 14.0.0 found places where finished work could not be accepted, and one guard that had weakened. These are fixed.

- The shell guard again checks `bash -c`, `sh -c` and `eval` commands behind wrappers such as `flock`, `watch` and `xargs`.
- A replaced review no longer blocks delivery. Repeated spawn rows from older logs count once. A real ID collision can be cleared with `brief.py --reconcile ID --evidence REF`, which leaves the logs as they are.
- Runs with an empty Rust or Go test target can pass when other tests ran. Ordinary log lines no longer turn a passing run into a failure.
- An increment can delete a file if its row declares it under `Files deleted:`. Paths with brackets or parentheses can be reviewed.
- A re-install no longer stops halfway on a `plant:` block with lists or hyphenated keys.
- The spec and plan checks again catch open rows under a renamed status column, and accept punctuation, fenced headings and progress tables. Grafts accept ordinary spec index tables.
- Recovery after `cd` records the files that were read.
- CYPRESS Workspace: middle click pastes the newest selection on X11, Relocate keeps history with a folder that still exists, and several clipboard, file-watch and settings-loading faults are fixed.

### Upgrading

This is the first tagged release since 14.0.0. If you are coming from 14.0.0, also read the 14.1.0 to 14.1.6 entries in `CHANGELOG.md`.

Run the normal graft. A specification approved while a check result was recorded in it may report a changed scope once; approve it again. A wrapper that hides a test runner's exit code is now caught only when it prints a standard runner summary.

The Workspace changes were tested on macOS. The Linux and Windows code was type-checked at most, and nothing was run on either.

## 14.1.6 — route the work a specialist will do (2026-12-26)

A request for a threat model can now reach security even when the subject is a screen layout. A missing record of a settled decision can reach the docs librarian even when the decision concerns delegation. The router checks the requested work against the installed roles. When several roles claim it or the request is unclear, the full task still determines the ranking.

Use the actor named by the protocol when there is one. For unassigned work, confirm the suggestion against the complete request before spawning anyone.

### Upgrading

Refresh the installed `agent-lint.py` through the normal graft. Keep the project’s own routing baseline. These changes need no charter edits. The checks cover scripted requests and a staged plant. Live dispatch, implementation quality and API cost remain unmeasured.

## 14.1.5 — keep routes tied to the task (2026-12-26)

A full stop at the end of a request could cost a specialist the recommendation. Both routers now keep the last word intact. A word inside a compound can no longer hide a stronger match elsewhere in the same text.

A worker could receive an old list of nodes under a fresh fingerprint if someone edited the graph during routing. The brief now checks the router’s task and the graph around that call. When the evidence is missing or stale, the worker runs its own route. An unreadable graph also sends the worker back to routing.

The installer now fills missing facts inside the `plant:` block only. It saves the existing index before changing it. The graft audit reports `FACTS-FILLED` only if replaying that edit accounts for every byte. Comments on the block header and blank lines between fields no longer hide the facts from workers.

### Before resuming

If the graph changed while you were preparing work on an older version, reroute the affected task. Check the installed graph engine when grafting a plant with local routing changes. Unchanged graphs keep their fingerprints.

Checks used disposable plants and scripted responses. Live host behavior, model quality and API savings remain unmeasured.

## 14.1.4 — check the assignment before starting a gate (2026-12-26)

A single-row precheck now stops before launching a job if the named author has no current assignment or its Git baseline no longer holds. If the assignment changes during the job, reconcile the lane before retrying. The scope report lists every file that needs an explanation. When an integration command also checks individual rows, a failure invalidates earlier passes on the same inputs for each matching row.

The spec reader now follows the requested contract through escaped table separators and similar names. It skips examples inside fences and prints overlapping reference text once. The shell hook checks each step in a compound command. A detached job no longer excuses a separate foreground command. A timeout on a quoted script covers its steps.

### Before resuming

Check the current assignment with `cycle.py lanes`. Reopen any slice that may have shown another contract’s test. If a matching integration run failed on an older version, rerun the affected checks. The driver cannot reconstruct failures that the old ledger omitted.

The checks used disposable plants and scripted tool calls. Live host behavior, model quality and API savings remain unmeasured.

## 14.1.3 — keep a failed prerequisite visible across landings (2026-12-26)

If the first change in a chain loses its approval, a later change can no longer start just because the middle one landed. The driver checks a shared prerequisite once per report and checks again on the next request. Unrelated work can still proceed.

### Before resuming

- Rerun older automatic gates. The driver checks Rust test summaries, conflicting JavaScript totals and failures in prefixed unittest output. Interrupting a gate stops its process group. A malformed evidence record requires a new run.
- Check every host recorded by the plant after a partial upgrade. Readiness now catches missing tools and stale routers. Check for restored protocols even if the old stamp is missing.
- Review ambiguous usage before reporting costs. Bulk capture skips duplicate events it can identify across worker files. Inconsistent cache counts and incomplete model attribution no longer support a full breakdown.

### Session recovery

Prime keeps pending parent instructions through a session switch. OpenCode reserves recovery for the orchestrator and retries missing messages after a partial delivery.

The checks used disposable plants and scripted host events. Live model behavior, subscription usage and whole-spec API savings remain unmeasured.

## 14.1.2 — keep failed checks and project decisions visible (2026-12-26)

A wrapper could print a failed test summary, finish with a passing suite and leave reusable evidence. The driver now keeps the earlier failure. It reads quiet pytest output, pairs each unittest count with its verdict and requires a package and timing or cache result for Go. An older behavioral pass needs a fresh run.

### Before resuming a specification

Keep the original plan, evidence and approvals. An older approval may omit shared §4 instructions or declared values. If the driver reports a scope change, compare the approved spec with the current one and resolve the difference with the owner. Start any newly approved work in a fresh unit. Changing a real §10 status from red to green is progress. Changing the test or its coverage needs a new decision. An older mapping cell can record both RED and GREEN. Confirm its current state before closing a unit. Each slice’s declared values need their own check.

The driver checks review references against the accepted assignments for the named contracts. If another invocation changed the batch record, reread the unit before retrying. An overlapping update can no longer erase a failure. The plan reader also follows decisions into ledger leaves and keeps the final dependency in lists such as `1, 2, and 3`.

### Plant maintenance and delivery

- Check projection directories and kernel contents during upgrades. Reconcile a customized import before switching from compose to replace with `--keep-diverged`. A missing projection or a self-import now blocks adoption.
- Resolve duplicate coverage decisions and ambiguous adaptations before rewriting them. Spec conversion keeps previous backups. Migration preserves existing fields and can fill an empty status from the document.
- Linked installations can find the local graph from deep directories. A nested checkout stops the search. OpenCode and Prime retain pending parent instructions while session depth is unknown. A heading inside a fenced example no longer cuts off an assigned method section.
- The source index rechecks nested project boundaries and reports local HTTP tests even when another uncertain link surfaced first. Anchors distinguish child edits from changes to the revision selected by the parent.
- Missing usage stays visible for each token category. The metrics reader flags coverage above the number of spawns. Preserve old records separately when comparing totals.

These checks use disposable repositories, synthetic events and scripted verdicts. Live host behavior, costs and model quality remain unmeasured.

## 14.1.1 — keep the approved work, the review and the tested code together (2026-12-26)

A passing integration suite could hide a failed check named in the plan. `complete-spec` now requires current evidence for every declared GREEN gate. To run a missing check, inspect its command and supply it explicitly with `--row-gate`. A matching integration command runs once. Commit product inputs before verification. A dirty dependency or a change during the run can block the result.

### Planning and review

- Start new whole-spec work in a fresh unit. Older scope records lack the starting commits. Preserve those records and reconcile any work already done with the owner before resuming.
- The driver checks scope and sign-offs again before recommending an assignment. A matching subject in older history cannot land new work. A governed dependency needs current acceptance. Unrelated increments can proceed.
- Review an exact staged candidate with `git write-tree` in the owning checkout. The driver checks that the reviewed tree lands and the reviewed paths still match. A new review request needs a new verdict. Moving a file out of a trust path keeps the security requirement.

### Upgrading

Review the list of historical increments in the graft proposal. Exclude new and reopened work, including lettered increments, and split contradictory phases. Confirm local hook changes. On Claude Code, graft checks the recovery script as well as the matcher. Reading an instruction with the same filename as the active plan or brief no longer displaces that record.

Checks used disposable repositories, scripted verdicts and host events. Live model decisions, active host delivery, project outcomes and cost remain unmeasured.

## 14.1.0 — checking a whole specification before delivery (2026-12-26)

For an approved specification governed by the build plan, run `cycle.py start-spec` before implementation. It records the scope and the integration command without running tests. Before claiming completion, run `cycle.py complete-spec` with that same command. It checks every required increment and review, runs the integration tests afresh and checks that the evidence still holds. You still owe follow-up and sign-offs. `--accepted` covers only work that has landed and can succeed with nothing to check.

### Review and assignments

- Review follows the repository that owns the files. Split work across repositories so each review names the right paths and commit. A shared test or fixture stays under review through integration, even after the first change that uses it lands.
- The dispatch log matches security requests to the review’s unit, increments and revision. The cycle driver checks the verdict separately.
- Each new dispatch needs a unique ID. Use `brief.py --retry` to recover an identical brief. The log shows repeated historical IDs separately. Use `cycle.py lanes` to inspect reservations and `close-lane` with evidence when a writer has stopped.

### Before you upgrade

Review the graft report for missing planning boundaries, outdated status cells in the specification index, repeated IDs and older task references. Apply only the changes covered by the reviewed digest. Confirm the first new or reopened increment when planning resumes. From the first boundary, each increment needs one phase. Split mixed rows.

On Claude Code, graft can extend the original recovery matcher after review. It preserves local hooks. Recovery can flag changed files from supported shell reads and list sources from the recent plan and brief. Reopen required sources before resuming. A reference alone cannot establish what the session read or retained.

### Verification limits

A rehearsal on a disposable copy checked migration and preservation of local hooks. Live Claude Code recovery, actual worker behavior and production rollout remain unverified.

## 14.0.0 — independent tests and safer upgrades (2026-12-22)

When a change needs a new test, the tester writes it and shows how it fails. The implementer then changes the code and runs the relevant checks. An independent reviewer gives a verdict on each change, even when reviewing a batch. The full suite still runs once per integrated batch.

### What changes in your project

- Shipped defects, concurrency, stateful behavior and migrations require independent regression coverage. Only a low-risk mechanical change to one contract can combine test and code authorship, and the plan must opt in. If the implementer changes an independent test or fixture while its fix is pending, verification stops and the tester takes it back.
- A test can protect several requirements. Internal invariants and uncertain existing behavior can warrant tests too. Test size prompts a review of coverage and upkeep. It sets no quota.
- A one-line edit that adds a dependency or changes access still needs full planning. Around 40 contracts, check whether the specification covers separate goals before splitting it. A rejected design can hold a routine change until the underlying decision is resolved.
- “Do it yourself” assigns the edit to the session. Planned edits keep their review and security checks. Permissions carry their scope, expiry and any revocation. The Claude Code question reminder is off by default. Set `CYPRESS_ASK_CHECK=1` before launching Claude Code to try it.
- You can inspect Git history and compare files in temporary directories. The write guard still blocks temporary destinations. A baton pass leaves shared files and unrelated staged changes alone.

### Fixes

The cycle driver checks both the specification number and the contract when matching a commit. If the plan names a child repository, a matching commit in another repository no longer counts. Planning, execution and export agree on increment IDs. Duplicate execution fields stop the run.

The optional tools now replace a batch of secrets together, preserve existing branch changes on first publication and report a check that never started. The reference material covers recovery after an interrupted erasure, byte ranges in TypeScript buffers, timestamp conversion and the difference between legislation, guidance and consultation drafts.

### Before you upgrade

Use the [graft prompt](https://github.com/llopresto87/Cypress/blob/v14.0.0/GRAFT_PROMPT.md) from this version. Review pending tests, plan dependencies and worker assignments together, including on projects already using v13. Keep completed work and the original evidence for past decisions. Run both plan and specification checks alongside the [workflow readiness checks](https://github.com/llopresto87/Cypress/blob/v14.0.0/INSTALL.md#upgrading). If you copied optional tools, check your CI scripts against the [exit code changes](https://github.com/llopresto87/Cypress/blob/v14.0.0/tool-corpus/README.md#exit-code-changes-since-v11).

### Verification limits

We checked test assignment and review behavior in isolated projects. We have yet to measure the cost of the new split on a large feature. The write guard checks tool inputs and cannot see every file a running program writes. Projects adopting the erasure procedure still need to test recovery against their own stores.

## 13.0.0 — small changes are just made, and you are asked once (2026-12-22)

Projects running CYPRESS had become slow and needy. Small edits went through full planning, agents asked for approvals they already had or never needed, and workers ran the whole test suite at every step. This release changes those rules. [ADR-0041](docs/decisions/adr-0041-the-owner-decides-once-and-process-starts-low.md) has the evidence.

### Changed

- **Small changes are made directly.** If the agent can name the edit, one check proves it and a revert undoes it, the session changes the file, rebuilds or restarts, checks and stops. This includes settings, aliases and values written in a specification. Full planning now needs a stated reason, and being unsure is not one.
- **What you say about process is followed.** "Do it yourself" or "no spec for this" settles it.
- **You are asked when you would be unhappy to find out later**: your request could mean two things, the work has outgrown it, a wrong guess is expensive, your users would notice, it contradicts a decision of yours, the target is unclear or in use, or it involves money, production, publishing, accepting a risk or something irreversible. Each question is judged alone, so one real question no longer brings five others with it. An order covers its checks, retries and record updates. Agents look for a key or a setting before asking for it, delete their own temporary files, do not repeat an open question at every reminder, and never ask you to ratify a record or type a sentence back. Smaller reversible choices are made and listed at the end. Large work starts with one short message on what the agent understood, will build and will not, and waits for your yes.
- **A permission lasts for the whole piece of work** and covers the steps it needs. Production, shared repositories and deletions still have to be named.
- **Tests.** Workers run the smallest check that answers their question. One owner runs the full suite once, when the batch is done. Every worker's instructions say so.
- **Requirements no longer create tests.** In one project built entirely with CYPRESS, the agents that only write tests used 33% of all tokens, against 23% for the agents building the product. Every requirement in a specification owed a test, a separate agent designed them before any code existed, and each review finding and mutation check added more. Now only three events create a test: a user flow is finished, a defect that had shipped is fixed, or someone must be refused access, money or data. Everything else is proved by running the feature. The agent that builds a flow writes its one test. No agent is started to design tests or to turn findings into tests, and `spec-lint.py` rejects a planned test whose only reason is that a requirement exists. `cycle.py precheck` and `cycle.py test-size` show test code against product code.
- **Planning.** Routine work needs no separate design record. A decision about one contract no longer reopens every other approved design. A sign-off survives edits that do not affect it. Missing paperwork no longer sends finished work back.
- **Specifications** describe results, not code details. New scope gets a new specification, and one that passes about 40 contracts is split.
- One reviewer can check a whole batch.

### Added

- **A check before you are asked, on Claude Code.** When a session is about to stop on a question for you, it is sent back once to check: did you already answer, can it find out, is it only bookkeeping, can it take its own recommendation? It goes on with what that frees and sends only what is left. You still see the first message. It costs one extra turn, once for each message you send, and permits nothing by itself. Codex, OpenCode, Prime Agent and Copilot do not have it.
- `brief.py --direct ... --owner-order "<your words>"` records work you told the session to do itself. No tool checks that the words are yours.

### Fixed

- `grill-lint.py` told agents to cite text it could not read in older specifications. It now asks for the test name, and accepts a cell that lists several tests.

### Before you upgrade

Use the graft prompt. Once, it accepts decision records you had already answered, asks you about the rest in one message, and shows you any text in your project that still demands the old approvals. It drops planned tests whose only reason is a requirement, reports how large your tests are, and offers to trim them if they exceed your code. It deletes no test itself.

### Not tested

Three small requests were tried on a sample project against 12.1.0. A changed setting and a new alias were done directly, in 17 and 13 seconds with no workers. A small, fully described feature took 21 and 72 seconds in two runs, against 115 on 12.1.0, with fewer test lines. A room-booking feature built from specification to tests, once on each version by a single agent, had 5 tests instead of 11 and cost $0.68 instead of $1.14; its test code was still about as long as its product code. A large feature with separate agents and review rounds has not been built on this release. A wrong small change now reaches you after it is made. The asking rule was checked by agents reading 504 past stops. It still asks at about 182 of the 203 where a question was needed, and at about 135 of the 301 where it was not, where the first draft of this release's rule, judged on half of them, sent nearly twice as many needless questions. The readers saw the messages only, not the project. The new check before a question was right in eight simple live cases. In a replay of 184 past stops it resolved few of the needless ones and dropped 11 of 92 that were needed, so tell the agent if a question you wanted does not reach you. The instructions loaded in every session are 831 bytes longer on Claude Code and OpenCode, 67 896 in all.

The notes for 9.2.1 to 12.1.0 below were rewritten on 2026-12-22, at the owner's request, to be readable. The original text remains at each version's tag.

## 12.1.0 — two session skills, 23 new reference pages, and upgrade fixes (2026-12-21)

This release collects lessons from projects that run CYPRESS, with everything specific to those projects removed. It touches 273 files, most of them reference pages.

### Added

- **`/baton-pass`**: saves what exists only in the conversation before it is compacted or paused. It writes your decisions in your own words, corrections, facts from the chat and the point where work stopped into the session record, then commits.
- **`/explain-simply`** (also `eli5`): explains a decision waiting for you under eight fixed headings, for someone who has not read the thread. It runs only when you ask.
- **10 procedures**: running an operations repository with agents, closing an exposure owned by another team, deploying a throwaway test stack, erasing one person's data from several stores, judging a speed-up with an A/B test, recovering a device with no screen, writing a specification from existing code, keeping a tamper-evident audit register, applying changes with Ansible, and changing network devices.
- **4 optional agents**: `identity-and-session-engineer`, `media-ingest-engineer`, `moderation-and-audit-engineer`, `release-baseline-measurer`.
- **6 tool pages**: a linter for agent instructions, a runner that groups several gates, CSV to HTML report, publishing a generated branch, Markdown to Word, and an alarm for a specification that outgrows its scope.
- **2 legal pages**: the EU AI Act and the WP 248 guidance on data protection impact assessments. **1 library page**: Open-Meteo.

### Changed

- **Agents.** The devil's advocate has its full instructions written out: it checks a finished document's claims against primary sources and never reads the author's reasoning. Security must name the attacker before a review starts, so a review can end. Reliability must treat "could not find out" as its own answer. The reviewer reads a change split over several commits as one.
- **Rules.** New or tighter guidance on startup checks, release and rollback order, diagnosing incidents, rotating credentials, what scan results may be committed, long-running commands, and keeping your standing instructions from one session to the next.
- **Library pages** for databases, containers, security scanners, Git, Java, .NET, Python, Node and identity servers gained corrections and known pitfalls.
- **Legal.** The Italian Workers' Statute page names the act that amended Article 4 in 2016.

### Fixed

- `install.sh --keep-diverged` reported a file it had kept as overwritten, and stopped because that file had no backup. A project with two edited instruction files now keeps both.
- `graft-ledger.py` marks a file your project never had as `ABSENT` instead of treating it as your edit.
- `graft-audit.py` no longer mistakes an untouched template for your own work, and fails if its record is cut short.
- `cycle.py` refuses a gate whose text is not a command, before it runs anything, and reads coloured Vitest output.
- `spec-lint.py`, `prose-lint.py` and `graft-audit.py` now fail on a wrong folder, an unknown Git revision or a missing option instead of passing.
- `graph-lint.py` lets a finished exception be marked `closed`, and warns when a grown project still says `grown: false`.

### Removed

- The optional page `pre-compaction-session-save`, replaced by `/baton-pass`. Your copy stays in place. The installer warns about it, and `--check` fails on it, if your install stamp lists it.

### Before you upgrade

Two tool pages use new exit codes. In `chained-pipeline-run-driver-azure-devops`, "could not run" is 3 (it was 1). In `container-deploy-pipeline`, bad configuration is 2 and a failed command is 3. Cancelling is 130 in both. A copy already in your project keeps its old codes until you replace it.

### Not tested

The headless-device procedure comes from one project. Many library corrections come from documentation and were not all run. Speed, cost and quality were not measured.

## 12.0.0 — a guard on temporary files, safer upgrades, and reuse of test results (2026-12-17)

### Added

- **A guard against writing to temporary folders**, on Claude Code, Codex and OpenCode. Agents used to leave work in `/tmp`, where a restart deletes it. The guard blocks those writes, and the instruction file now tells agents to save work in the project and note how to resume. It cannot see what a program writes by itself.
- **`graft-shapes.py`**: before an upgrade, it reads your specifications, decisions, threat models and plans and lists which ones the new version could not read. It changes nothing until you approve the exact list, and backs up every file first.
- **Batch checks**: `cycle.py precheck` can check all the tasks given to one worker in a single call, and stops at the first failure.

### Changed

- A test result is reused only if the plan row, the worker's instructions and the whole code tree are unchanged, file permissions included. Results from before this release have to be run again once.
- `cycle.py` reads the plan and its specifications once per decision, not once per task.
- Tasks can be split without renumbering: `12` can become `12b` or `12b3`. A field written twice in one task is now an error.
- Commits that finish a piece of work name the specification contract they implement. In a folder that holds several repositories, `cycle.py` reads the history of all of them.
- When a bug needs two conditions at once, the plan can require one test that covers both, and `brief.py --first-case` points the implementer to it.

### Fixed

- A task mentioned in passing in a worker's assignment was counted as assigned.
- A specification that gives one name two meanings now shows both places instead of silently using one.
- Workers are told when a reference to a specification is incomplete.

### Before you upgrade

Use the graft prompt and review what `graft-shapes.py` lists. If you have your own `.claude/settings.json`, merge in the new rules that block temporary folders. You will be asked about any name or decision with two possible meanings.

### Not tested

The guard was tested offline. Whether these changes save time or tokens on a whole feature was not measured.

## 11.0.0 — Codex support returns, and sessions recover after compaction (2026-12-13)

### Added

- **Codex CLI**, as a fully supported tool. `install.sh all` now installs Claude Code, OpenCode, Prime Agent and Codex. Codex gets its agents in `.codex/agents/`, skills in `.agents/skills/`, commands such as `$cypress-initialize`, and hooks for routing, project status, recovery and commands that could hang. Your own Codex settings are not touched. [Codex guide](https://github.com/llopresto87/Cypress/blob/v11.0.0/integrations/codex/README.md)
- **Recovery after a compaction**, on Claude Code and OpenCode. The session is asked for a handoff before the conversation is compacted. Afterwards it reloads its instructions and gets the list of project files it had been reading. [Claude Code](https://github.com/llopresto87/Cypress/blob/v11.0.0/integrations/claude-code/README.md#recovery-after-compaction) · [OpenCode](https://github.com/llopresto87/Cypress/blob/v11.0.0/integrations/opencode/README.md#recovery-after-compaction)
- **`graft-ready.py`**: a last check that stops an upgrade, or the first growth, when a tool is outdated, a template is missing or a host check fails.
- `brief.py --first-case N` asks a worker to go through one agreed example before editing.

### Changed

- On sensitive code, the reviewer and the security agent both judge the same version before anyone fixes anything, so their findings are fixed together. Changed files are reviewed again. `cycle.py --next` shows which review is missing.
- A worker with several tasks reads their contracts once, with one command. The text shared by every worker's instructions is about 15% shorter.
- Reviewers no longer receive the author's notes on where to look.
- A test pass is reused only if the record shows that tests ran.

### Workspace

- Copy and Paste in the terminal's right-click menu, selection by dragging and double-clicking, and clipboard support on X11 and Wayland. [Copy and paste](https://github.com/llopresto87/Cypress/blob/v11.0.0/workspace/README.md#copy-and-paste)
- A paste of several lines asks for confirmation everywhere, including in agent consoles.
- Shortcut hints follow the shortcuts you set. Typed text can appear sooner.
- Review and security results are shown separately. They do not say which version of the code was reviewed.

### Before you upgrade

- Use the [graft prompt](https://github.com/llopresto87/Cypress/blob/v11.0.0/GRAFT_PROMPT.md), then start a new session. A plain reinstall leaves your old specification checker in place.
- On Claude Code, merge the new hooks into your own settings if you have any.
- If the project used Codex before, resolve duplicate skill files first, then approve the hooks inside Codex.
- Some tests will run again, because older passes lack the proof now required.

GitHub Copilot is still frozen.

### Not tested

Everything ran on sample projects. No live Codex session was used, and quality and cost were not measured.

## 10.0.1 — fixes for role adaptation (2026-12-13)

A review of 10.0.0 found four problems in the new role adaptations. If you do not use them, your files are identical to 10.0.0.

### Fixed

- **An agent could receive the wrong text.** An adaptation that names its agent twice, or names an agent defined in two files, is now refused, and the message lists each conflicting line. So is one with headings and no instructions.
- **A refresh could stop halfway.** `install.sh --recompose-agents` now checks every tool before it writes to any of them.
- **On Prime Agent, sessions could share instructions.** Each session now keeps its own, and a worker never gets the main session's.
- **Prime Agent could be reported as ready when it was not.** `install.sh prime-agent --check` now fails if a file is missing or the main prompt does not arrive, and says how to repair it.
- **An upgrade could miss an edit you made.** `graft-audit.py` now ignores only the exact text CYPRESS generated.

### Not tested

Prime Agent was tested with a simulated host, not a live session.

## 10.0.0 — adapt a standard agent to your project (2026-12-13)

### Added

- **Role adaptations.** You can give one of the standard agents an extra instruction for your project without editing its file. Copy `role-adaptation.template.md` into `docs/graph/method/`, set `adapts:` to the agent's name and write the instruction. Each agent can have one. It is added after the agent's own instructions on Claude Code, OpenCode and Prime Agent.
- **`agent_compose.py`**, installed in every project, shows exactly what an agent receives:

  ```sh
  python3 docs/graph/agent_compose.py --role reviewer --inspect
  ```

- `install.sh --recompose-agents` rewrites the agent files after you add, change or delete an adaptation. `--check` tells you when they are out of date.

### Changed

- On Prime Agent, workers now also get the notes their role always loads. Earlier versions left them out.
- On Prime Agent, the main session now gets the orchestrator's full instructions.
- The rule for filling a gap now has three answers: a note when an agent lacks knowledge, an adaptation when it should behave differently here, and a new agent when the job needs other tools or an independent view.
- Upgrades keep your adaptations as you wrote them, and stop if the new version cannot use one.

### Before you upgrade

Upgrade with graft before you write an adaptation, because older versions read the file as an ordinary note. Going back to an older version means removing or moving your adaptations first. Codex and GitHub Copilot do not support them in this release.

### Not tested

No live session was run. The full test run passed on Linux, with the OpenCode plugin part skipped, and was not run on macOS.

## 9.4.0 — a new writing skill for English, and one for Italian (2026-12-12)

### Added

- **English.** The `humanizer` skill, in every install, can now write from scratch as well as edit: letters, email, messages, articles, essays and stories. It comes with guides on voice, rhythm, revision, correspondence and historical prose among others, and scripts that compare drafts and find repeated phrasing.
- **Italian.** `humanizer-corpus-it` is a separate, optional skill with the same structure and its own guide to verbs, tense and agreement. The installer offers it when your project's `deliverable_language` is Italian. You can also ask for it with `install.sh --expertise`.
- A skill can now bring a folder of extra files. The installer copies it, tracks each file, and keeps it out of your code index.

### Unchanged

The check that a rewrite loses no facts (`prose-lint.py --against`), and every agent, protocol and instruction file. Two large files of historical excerpts stay in the CYPRESS repository. The skills work without them.

## 9.3.0 — first release of the Workspace app, and Rust support (2026-12-10)

### Added: CYPRESS Workspace 0.1.0

A desktop app that shows your agent sessions and terminals beside the project's specifications and decisions. It is optional, has its own version number and is never installed into your project.

- **Downloads**: a zip for Linux, macOS and Windows, an AppImage for Linux, and checksums, attached to this release.
- **Terminals**: split panes, several workspaces per window, restart, Shift+Enter for a new line, and files dropped onto a pane typed in as quoted paths.
- **Agent sessions**: the app recognises which tool runs in a pane and resumes its session. If it cannot, it opens a plain terminal in the project folder.
- **Pasting**: several lines pasted into an agent console no longer ask for confirmation. A plain shell still asks, because a line break there can run a command. A paste that fails says why.
- **Reader**: open a document in its usual app. Programs, scripts and files outside the project are refused.
- **Settings**: editable shortcuts, colours for title bars and outlines, bookmarks, and a power-saving mode that is off by default.
- **On macOS**: new terminals use zsh, and tools such as `claude` are found when the app is opened from the Dock. Redrawing only changed lines roughly halves the processor use of a busy terminal.

### Added: Rust

- The installer reads `Cargo.toml` and `Cargo.lock` and offers matching reference pages.
- 11 new pages: the Rust language, the crates `fltk`, `alacritty_terminal` and `portable-pty`, and seven on Linux display software and the Raspberry Pi 4.

### Added: for contributors

- `cycle-export.py` prints the state of a work cycle as JSON without changing anything. The Workspace uses it.
- `tests/run.sh --changed` runs only the tests your change affects, and `--shard I/N` splits the run. Every push runs the short version. The full one runs nightly on Linux and macOS.

### Changed

- The README was rewritten, and the Workspace has its own.
- Two project names were removed from an old planning document, `docs/plans/workspace-implementation.md`, by the owner's decision of 2026-12-10. The original text remains in earlier tags and in the history, which was not rewritten.

### Known limits

The downloads are not signed, so macOS and Windows warn on first launch. The app had not been tried interactively on Windows. Nothing changes in projects that do not use it.

## 9.2.1 — `spec-convert.py` warns before it breaks a plan (2026-12-05)

`spec-convert.py` moves older specifications to the current format. In one project it converted six without a warning and left 1,044 errors in the plan and 7 in the specifications.

### Changed

- It now prints a `plan:` line with the number of planned tasks the conversion would affect. If that work is already finished, wait until you reopen the specification.
- With `--write`, it runs your project's own specification and plan checks before and after, including rules you added. If one passed before and fails after, it exits with code 3 and names the check and the backup. It does not undo the conversion.
- The conversion guide tells you to read the `plan:` line first.

### Still open

The two new tests had not been reviewed by a second person.

## 9.2.0 — complete the mechanisms of 9.1 (2026-12-04)

Source-derived consolidation of 9.1.0, per the owner's brief of 2026-12-04. Every
change corrects an existing mechanism; no agent, protocol, ledger or review
document was added. Nothing here is measured: the efficiency effects below are
expected, and the corrections are demonstrated only by the tests named.

### What changed

- **Gate and precheck share the evidence ledger.** `cycle.py gate N` and `precheck N`
  reuse a recorded pass for the same command, tree and environment, record the
  runs they could interpret (never a timeout, an interruption or an unreadable
  result), and take `--rerun`, `--by`, `--not-by`, `--timeout`. The `--tree`
  identity reads a clean tracked file by its git blob id instead of its bytes.
  (Writing a gate log never invalidated evidence: plans are outside the tree.)
- **Exit 0 is not verification.** A run that executed only skips, printed no
  recognized summary, or collected nothing is `NOT ESTABLISHED`; a non-test gate
  says `non-test` in its `Gate:` line. Output streams to an exclusively created
  log under a timeout; failures beyond the shown ones are counted with the log
  named; unittest summaries are read. A failing run whose failures are all
  errors and none an assertion says the test may never have reached the contract,
  the mechanical sign of a wrong RED; other wrong-instrument causes, such as a
  locator matching too many elements, are not detectable and have no check.
- **Review keeps its judgment, drops the duplicate run.** The reviewer charter no
  longer says to re-run the gate: it judges the evidence's identity and
  sufficiency and requires a fresh run only where evidence is absent, stale or
  must be independent.
- **Substantive build sheets.** Empty or placeholder sections, a bare `none`,
  unclassified shared values, a user-facing interface with no `visual:` leaf and
  decisions that resolve to no §6 row or filed ADR hold the increment and refuse
  `record-design`; `n/a — <why>` is the justified exception. The skeleton drops the
  hand-written callees, which the change map derives. **Migration:** a 9.1 sheet
  that wrote a bare `none` is held until it says `n/a — <why>`.
- **One test-owner determination.** A sheet is owed for a RED/GREEN pair only
  where an independent tester is owed; a merged or no-test pair owes none for
  having two rows. A RED row that cites no test is not ready, and a tester RED
  brief for it needs `--tester-reason`.
- **A legacy design digest no longer authorizes a row whose sheet is required or
  written.** Rows with no sheet keep their approval.
- **The change map is derived.** `cycle.py sheet N` prints confirmed (`certain`)
  and inferred (`maybe`) dependents, covering tests and what the index could not
  resolve, from `source-index.py`, never stored; it is a starting point, not a
  read boundary.
- **Precheck scope is the worker's.** `brief.py` records the HEAD and dirty files
  at composition; `precheck` sorts changes since then into the row's own, dirty
  before, another live lane's and the rest, and says `NOT ESTABLISHED` when git
  cannot attribute them.
- **Acceptance is the recorded outcome.** The report prints `acceptance held:` for
  a blocked last pass, an accepted revision since changed, or a missing security
  outcome on a trust path; `--accepted` exits 1 while any landed governed GREEN
  lacks one; the review brief prints its own `record-review` command.
- **Telemetry says unavailable.** `--per-increment` marks a count a ledger row
  lacks as unavailable or partial instead of adding zero, and prints the log's
  wall-clock span apart from summed worker time, noting that cache reads are not
  uncached input and that no billed cost is computed.
- **A read aid in the worker brief.** The build-sheet section tells a worker that
  a file it already read stays current until git names it, and when a second read
  is warranted. It adds no per-file tracking.

- **One slice call returns what workers were searching for.** `spec-lint.py
  --slice --refs --body SLUG` prints the contract block, its §10 rows, the cited
  §6/§7 sections (bounded at 80 lines, with a pointer to the rest) and the §9
  criteria naming the slug; the build-sheet projection and the briefs print that
  invocation. Plain `--refs` is unchanged.
- **One home per shared value.** A sheet that gives a shared value to a different
  owner than another sheet of the unit holds its increment.

### From the recorded plant workload (71 sessions, regex-read, approximate)

Slicing was called twice; workers re-found spec sections by printing a heading
outline and pulling sections by number (the outline ran in at least eight
implementer and tester sessions), and manual spec searches asked mostly for a
contract's data shape, the section it cites and its §10 row. That plant predates
`cycle.py` and `brief.py`, so the underuse was missing tooling, not
noncompliance; `--body` answers the needs the searches showed. Of about 37
tester amendments, 15 followed design settled after the RED existed, 6 duplicate
ownership, 6 a wrong test instrument, 4 a real requirement change, 3 a pinned
implementation detail and 3 a misclassified shared value; about 16 of 40 later
architect rulings were interface shapes the plan had left undefined. The sheet's
substance checks and the single-owner check target the first three. Wrong test
instruments are not mechanically detectable and nothing was added for them.
Unnecessary reopens (288 with unknown region, 102 same region, against 10 needed)
and a median of 13 searches before the first implementer edit are the cost the
change map and the single slice call are meant to cut; whether they do is not
measured. The plant's graph held no entry-point, state-owner or existing-test map
for its subsystems; the change map derives the test inventory and dependents
mechanically, and the graph's growth protocols were left as they are.

### Disproved or already resolved

- Gate logs invalidating the whole-tree identity: they sit under `plans/`, which
  `--tree` already excluded.
- `grow`, `graft` and `harvest` are untouched; nothing they use changed.

### Not done, not measured

No before-and-after token or time comparison was run: the transcripts are of a
plant that predates these tools, so they give a baseline, recorded in
`docs/plans/baseline-9.2-recorded-workload.md`, and no paired measurement.
Per-increment attribution of architecture and close-out cost and a repeated-read
signal from the host were not added. Whether the state-owner cause and the remaining
wrong-instrument causes can be reduced by doctrine is untested.

## 9.1.0 — do each increment once (2026-12-04)

On a grown plant after its graft to 8.9.0, workers carried 86% of the cost, a
third of all spawns were rework (test amendments, fix rounds and their
re-checks), and thirteen more were rulings on questions raised after the tests
and code had started. The owner's plan of 2026-12-04
(`docs/plans/plan-9.1-worker-economy.md`) answers with design done before the
code, so the tester and the implementer build from one reading. A
devil's-advocate press of that plan changed its design before any code (its
Part H). Nothing here is measured yet.

### What changed

- **The build sheet** (`specify.build-sheet`). A plan whose §0 carries `Build
  sheets: from N` holds a consequential increment, and a RED whose GREEN goes to
  another worker, until its authored sheet is complete: the interfaces the spec
  fixes, the callees, each shared value with its owner and class, a pointer to
  the §6 row or ADR of each decision, the visual direction, and the acceptance
  checks. `cycle.py sheet N` prints the contracts to slice, the change map, the
  evidence and the gate at brief time and never stores them; `--init` writes the
  skeleton. The architect spawn before a cycle completes its sheets. A new plan
  carries the floor; an existing plan is unchanged until it adds the line.
- **One quiet gate call.** `cycle.py gate N` runs the row's gate, prints one line
  with its counts, fails a run that collected no test, and names each failure as
  an assertion or an error with the log's path.
- **The author's precheck.** `cycle.py precheck N` runs the gate, names every
  changed file the row does not, and lists the sheet's acceptance items for the
  handback. The reviewer treats it as the author's claim, reads the contracts from
  the spec itself, and says whether the sheet was faithful.
- **Shared values.** A test pins a value the contract fixes from the spec's §8
  cases and asserts behavior for a value the contract leaves free, so a changed
  value is not a test amendment.
- **Records that read per increment.** In a governed plan a tester, implementer,
  reviewer or security brief names its increments (or says why it spans none),
  and `brief.py --log --per-increment` sums spawns, rework and tokens by
  increment.
- **Fewer spawns no rule owes.** A tester brief for increments that owe no tester
  is refused without `--tester-reason`, and `cycle.py --next` proposes the merged
  spawn for them.

### Not done, and not measured

The fix round by the original author was dropped after the press: a cold
continuation costs more than a fresh fixer. The measurement is the plant's next
spec after a graft to 9.1.0, read per increment with the new records, against
the post-graft baseline in the plan's Part B, under the quality margins of its
Part A.

## 9.0.1 — the human documentation catches up with 9.0 (2026-12-04)

9.0.0 shipped with its tools, doctrine, spec and figures current, and several
pages a person reads still describing 8.9. This release changes no behavior. It
brings those pages in line with what 9.0 does.

### Corrected

- The canonize protocol's description and title, the docs-librarian charter,
  the protocols reference, the agents reference, the manual and a
  `manifest.json` role string said every task ends with one librarian spawn.
  They now say the close-out runs at the depth its five probes give, with a
  librarian where the work needs one.
- The manual, the protocols reference, the test-first protocol, the implementer
  charter and a `manifest.json` principle described the contained lane as
  authorized by a reproduction only. They now name the evidence for a change
  that is not a defect as well.
- The manual's token-accounting note, its brief section and its cycle-economy
  section now cover the one-call ledger, worker time, the ROUTE block,
  `cycle.py --next` and the evidence ledger. The skills reference describes the
  ROUTE block, and the Claude Code notes name the continuation cases.

### Added

- `documentation/whats-new-9.md`, a reader's guide to 9.0, linked from the
  README, the manual and the documentation index.
- The README says what the lighter paths are, that their savings are not
  measured, and which part of them a tool holds and which is the session's
  judgment.
- The manual's enforcement table gains a row for direct execution, and its
  canonize row now says the five probes are the session's own report.

## 9.0.0 — execution economy without weaker assurance (2026-12-04)

The owner's brief of 2026-12-04 asked for the execution economy of the early
generations, without their defects and without touching any quality doctrine.
[ADR-0037](docs/decisions/adr-0037-execution-economy-without-weaker-assurance.md)
records the decision. Growth, graft and harvest are unchanged, and whole nodes
still load whole. The owner released it as 9.0.0 on 2026-12-04 with its
measurements still to run: every saving below is unmeasured.

### What changed

- **The design fingerprint stops counting verdicts.** The readiness digest
  leaves out the Refutation and Date columns of the plan's §6 and §11. Before,
  a devil's-advocate verdict written there held every governed increment. A
  record made by 8.9.0 stays ready until its inputs change.
- **One call records tokens.** `brief.py --tokens-all DIR` fills the ledger for
  every logged spawn a subagent transcript names once, and names the rest
  without estimating them.
- **In-session work is attributed honestly.** `brief.py --direct` logs a unit
  the session executed as role `session`; the log prints it as `produced_by:
  session` and the Spawns line counts it apart from spawns.
- **Direct execution is defined** in `method.tiers` and
  `delegation.direct-execution`: deterministic operations on any tier, and a
  one-file mechanical contained-lane edit off every trust path under no spec.
  The independent review, the lane's run and the why-record stay.
- **The contained lane fits a non-defect.** The evidence is the state read, the
  authorized target and a check run after; no failing run is manufactured. A
  defect keeps its reproduction. The five entry conditions are unchanged.
- **The close-out scales with what the work found** (`canonize.depth`): five
  mechanical probes pick a mechanical close-out with no spawn, a librarian with
  a bounded brief, or the full flow. This adopts the T1 proposal of the 8.3.1
  owner notes. Grow and graft close-outs are unchanged.
- **The always-loaded surface shrank on Claude Code and opencode.** The new
  rules would have added about 3.6 KB; the orchestrator charter's brief list,
  routing examples and tier prose now point at the nodes that own them instead.
  On Claude Code and opencode the surface went from 67,027 to 66,949 bytes. The
  kernel grew 156 bytes, so the codex, Prime Agent and Copilot figures rose by
  that much.

- **A brief carries the router's result once.** `brief.py` runs the router
  while it composes and adds a ROUTE block, bound by a fingerprint to the task
  line, the role and the state of the graph. The worker checks it with
  `brief.py --route-check`, which hashes files and runs no router, loads the
  nodes whole, and runs its own route when the check says stale or mismatch or
  when its work widens. A router that cannot run leaves no block.
- **The cycle driver names the next spawn.** `cycle.py --next` prints, for each
  ready batch, the role, kind, label, effort, model class, shared files and
  specs, evidence owed, the `brief.py` command with only the task line, route
  and part left to fill, the record command for after the handback, the states
  the batch moves through, and whether `tiers.direct-execution` is ruled out
  (several increments, several files, a spec contract, a trust claim) or a
  candidate the lead confirms.
- **A check result can be reused on identical inputs.** `cycle.py evidence
  record|check` keys a result on the command, the environment and the bytes of
  every input, with a freshness, and refuses reuse of an external-state, failed
  or excluded-author result.
- **Worker time is an informational plant metric.** A transcript whose records
  carry the host's timestamps stores its span in the token ledger, and `brief.py
  --log` prints the sum as `Worker time (informational)`; no rule, gate or
  decision reads it, by the owner's decision of 2026-12-04. Elapsed time to
  accepted delivery is a seed-trial measure (`lever-trial.measures`).
- **The session consults the evidence ledger** before it repeats a check (`delegation.evidence-reuse`); an independent review, the security pass and an adversarial check exclude the author's own result.
- **Affinity packing is an opt-in arm.** `CYCLE_PACK_AFFINITY=1` packs a batch by common spec; the default is unchanged.
- **Fixes from a review of this round.** A `refuted` verdict in §6 or §11 still
  holds the governed increments; a trust-path review keeps its definition's class
  whatever its kind row says; `--tokens-all` reads a spawn's id only from the
  transcript's spawn prompt; the batch rule allows continuation case 3; the
  mechanical close-out keeps the librarian's reclassification check; the direct
  edit is reviewed before it is committed, because the trust check reads
  uncommitted changes. `cycle.py evidence --tree` takes the whole checkout as the
  input, and the worker's reuse step uses it, so a file nobody named cannot give
  a false reuse.
- **Routine handbacks are shorter.** A `complete` handback leaves out fields
  that are `none`; blocked, failed and review endings keep every caveat.

- **Two owner decisions of 2026-12-04 applied, unmeasured.** A worker may be
  continued for a contained correction of its own diff or the next increment of
  its own lane when nothing it relied on moved (`delegation.continuation`
  case 3), and the reviewer's `recheck` kind runs on the investigation class.
  The recheck kind alone moved, so the implementer's and the first review's
  classes stay as they were and the two nets are not both lowered. A worker brief
  for a unit with recorded evidence tells the worker to consult the evidence check
  before it repeats its own gate, excluding the author for independent checks.
- **The delivery's file lists come from git.** `brief.py --files REF` prints
  the Files changed and Documentation lists from the commits since REF and the
  uncommitted files; the session writes only each path's purpose.
- **Escalation, allocation and records.** The implementer decides a reversible
  choice inside its assignment and hands back only what the doctrine reserves;
  related questions are one entry. The model-class node says a tool's printed answer
  needs no model and that class follows the judgment, not the role name. The
  delivery says each fact is recorded once at its boundary and points at it.

The paths each kind of task takes at 8.9.0 and at 9.0.0, and the repeated work
the round removed, are traced in `docs/plans/execution-path-trace-9.0.0.md`.

### Fixes from an independent review

An authoring-class review of the round, briefed apart from the author, found no
critical defect and nine major ones; each is fixed and its test extended. The
evidence ledger records only a roster role or `session` as author, needs a
result and an environment, binds the interpreter and platform, refuses reuse on
any recorded failure or unknown author, and answers `run` on a malformed record;
the worker's reuse step now matches what the session records. The design digest
drops a Refutation or Date cell only in its exact non-reversing forms and hashes
a row with an escaped pipe whole. The cheaper `recheck` class is printed only
when the reviewed paths are known, the plant marks its trust paths and none is
claimed. Continuation case 3 checks a hash baseline taken at the handback, and
the kernel names the case. The mechanical close-out's first probe clears absent
handback fields only on a routine `complete` ending. `--direct` takes the file,
refuses a trust path or an unclear marking, and `--log` blocks a direct edit no
reviewer follows. `--next` leaves effort to composition on a trust path and
omits an unlabelled `--label`; `--tokens-all` matches the brief's header only.

### Held, and not measured

No before-and-after token or wall-clock figure exists, and no two-arm quality
trial was run. The direct-execution, close-out, route and handback changes rest
on the owner's decision, not on a trial. Continuation case 3, the `recheck` class, affinity packing and evidence reuse are
landed and unmeasured; the two patches in `docs/plans/arms-9.0.0/` are the
reverse arm for the trial. Every arm has its margins in
`docs/plans/owner-decisions-9.0.0-execution-economy.md`. The trial protocol
gained the execution-economy task kinds and the one-call ledger.

## 8.9.0 — interface quality is part of the result; design latitude bounds scope, not quality (2026-12-03)

The owner decided on 2026-12-03 to rebuild the method's rules where they kept
user-facing interfaces at prototype quality. The owner's principle: "Minimize
complexity, not quality. Constrain scope, not creativity. Prescribe the
standard of the outcome, not the aesthetic." This release replaces and
clarifies existing rules. It adds no agent, no stage, no gate and no test
doctrine, and it prescribes no look. [ADR-0036](docs/decisions/adr-0036-interface-quality-is-required-completeness.md)
records the decision and the chain of rules that produced the problem.

### The result's quality is fixed before the work is sized

`method.minimum-sufficient-work` §5 now fixes the required result, its quality
included, before it sizes the smallest work: efficiency optimizes the path and
never redefines the outcome downward. In the precedence list, a
production-facing interface's required quality ranks with reliable completion,
and optional polish stays last. A new section of the node states that quality:
usable and visually coherent, with clear hierarchy, intentional typography and
composition, professional presentation, fidelity to the established or chosen
direction, and the responsiveness and feedback the platform calls for. A
minimal interface can meet it. A wireframe or prototype the owner asked for
owes no production design work, and without that request nothing is quietly
downgraded to one. Work stops at a coherent, professional interface that fits
its context, not at perfection.

### Design latitude bounds scope, not visual quality

`specify.design-latitude` keeps its three values and now says what they
govern: functional scope, architecture and structural expansion. `simple`
asks for the smallest solution, not a simplistic visual experience, and its
table row now says so in its own cells: the press and every ruling refuse a
functional, architectural or structural addition outside the adopted scope,
never a reversible visual decision inside it. Inside the
approved scope, reversible visual decisions (typography, color, layout,
spacing, component appearance, iconography, interaction feedback, motion,
visual identity and the like) belong to the designer and, where the design
leaves them open, to the implementer, with no owner approval, ADR or spec
amendment. A visual decision becomes a scope question only when it materially
changes functionality, navigation, security, accessibility, privacy, an
architectural boundary, a dependency, operating cost or a recorded owner
constraint. The grill press, the architect's ruling pass, the orchestrator's
brief and the implementer point at that one statement.

### The designer sets a direction, and routing reaches it

`ui-ux-designer` is rewritten as the authority on how the product looks, reads
and responds. For a new identity or a substantial redesign it decides the
visual concept before any component, from the product, its audience, purpose,
environment and any existing identity, which it inherits or deliberately
evolves (`ui-ux-designer.direction`). No visual treatment is required; rounded
cards, gradients, dark mode, animation and the rest are instruments. It never
invents an identity, a claim, a statistic, a testimonial or a capability to
fill a composition. A design spec opens with its direction, because a list of
tokens and states is not a visual design. It gains the routing trigger
"establish the visual direction for a new interface".

The orchestrator used to route the designer only for an "unclear interface",
so clear requirements skipped design entirely. It now routes a missing visual
direction to the designer too, and keeps styling inside an established design
with the implementer. The designer's "When to invoke" holds the paths:
original design or substantial redesign to the designer before
implementation, design-system extension and local styling to the implementer,
mechanical changes on their usual path, a requested prototype scaled down. An
original design spawn runs at high effort (`--kind visual-original`, a row in
`method.delegation-model-classes`). That is a policy change on the owner's
decision, not yet measured; every other designer spawn keeps its default.

### Product, implementer, reviewer and briefs

- `product` owns the desired experience: audience, usage context, density,
  clarity, tone, trust, friction, consistency with related experiences. An
  acceptance criterion may name an experiential property, proved by review of
  the render, with no numeric threshold for taste. A spec with no aesthetic
  criterion still owes the default quality. The first slice is small in scope,
  not in quality.
- The implementer realizes the intended design rather than a functional
  equivalent, settles the details it leaves open, and uses existing styling
  before any new dependency. It looks at the render where its tools allow,
  fixes what it sees before handback, and says so when nothing can render;
  reading the code is not visual verification. It gains the trigger "apply a
  local styling fix inside the established design".
- The reviewer gains an interface-quality group: an unrealized design, weak
  hierarchy, inconsistent spacing or components, placeholder presentation,
  responsive failures, unclear affordances, missing feedback. Severity follows
  the consequence, not taste. A choice between valid palettes is no finding,
  and the review judges the experience once, with no rounds of redesign. The
  "smallest change" check now targets machinery and complexity.
- A brief for interface work names its visual context by path: identity,
  related interfaces, design leaves, reusable components and tokens,
  direction, binding constraints, delegated decisions, acceptance evidence.
- In the joint pass, the designer works beside the architect in step 2 where
  consequential visual decisions are open, and a field or state the design
  needs that no contract exposes goes to the architect.

### A plan row can name its visual design

A §9 row may carry an optional `Visual design:` field naming its leaves under
`docs/graph/design/`. Their bytes join the row's design fingerprint, so a
material change to the agreed design holds the dependent work until the design
is recorded again. Styling the implementer settles in code inside that design
does not touch the leaf and holds nothing.

### What it costs in context

Word counts (`wc -w`, 8.8.1 against 8.9.0) of the shipped nodes this release
touches rose by 1 828 words, most of it in the designer (+494), the joint pass
(+312), the implementer (+232), the minimum-sufficient-work node (+176), the
reviewer (+158) and product (+140). A composed session prompt grew by 495
words for the designer, 382 for the implementer, 158 for the reviewer, 148 for
the devils-advocate, 140 for product and 16 for the orchestrator. The orchestrator stays almost flat because it now composes only
§5 of `method.minimum-sufficient-work`, and two of its sentences that restated
nodes composed beside them became pointers. The always-loaded surface on
Claude Code and opencode moved from 66 813 to 67 027 bytes, inside the
recorded exemption of 67 065.

### What is measured and what is not

The changes are traced in the text: each rule that pushed interface work
downward now points at one statement that does not. Whether plants ship
better interfaces is not measured. No old-versus-new rendered comparison was
run, and no trial compared designer effort levels.

### Installing and updating

A plant adopts 8.9.0 through the normal install or update. The changes are
node text, routing triggers and one optional plan field, so nothing needs
converting. The design README template is placed only where a plant has none,
so an existing plant keeps its own; the direction a design spec opens with
reaches it through the designer's node. Project-owned visual identities, design leaves and overrides are
untouched, and nothing in this release asks for a redesign of an existing
interface.

### Specs and tests

SPEC-0005 0.28 holds the `Visual design:` field with three contracts in
`tests/test-cycle.sh`. The route corpus `agents/_routes.golden.tsv` gains four
rows: one contract row each for the new designer and implementer triggers, and
two adversarial rows. A new interface with clear requirements and no chosen
look goes to the designer, and a contained styling fix goes to the
implementer. No existing row changed.

## 8.8.1 — what a worker reads, how a plan slices, and what the review ratios leave out (2026-12-01)

A comparison of 8.8.0 against the first-pass correctness brief it came from
found gaps. Four of them need only code and prompts, and the owner decided on
2026-12-01 to close those four. This release adds no gate, no approval stage
and no increment field.

### What a worker reads is not what it may write

`method.delegation-briefs` now says the write list bounds edits, not
understanding. Beside the paths a worker may write, a brief names by path or
slug what the change must be right against: the contracts, the callers that
reach it, the consumers of its result, the owner of the state and the point
that enforces the invariant. A dependency the worker finds on its own is read
at its source. A change it needs there goes to the question file or to its
owner, never into an edit outside the write list. The implementer's
preconditions point at the rule.

### A plan slices by behavior

`grill.increment-shape` now says an increment is one coherent behavior: one
behavior is not split to make increments look smaller, and unrelated changes
are not packed together to save a spawn. When several increments build one
behavior, the last of them checks the composed behavior at its integration
boundary. An increment that leaves a planned transitional state says what it
keeps and what stays unexposed, and names the increment that completes it, so
the reviewer reads it as planned.

### Siblings outside the write scope are recorded

`protocol.recover` says a finding's sibling manifestation outside the fix's
write scope is recorded for its owner, as a plan §11 entry or a question-file
entry, rather than fixed by an edit outside that scope.

### The review ratios name what they leave out

In a plan with a readiness floor, the `cycle.py` report keeps its first-pass
ratios and adds three lines. It names every landed GREEN increment that has
no recorded reviewer outcome, rather than leaving it silently out of the ratio.
It counts the blocking passes per increment. It flags a cause first named
after an earlier blocking pass, because the fix may have brought it in. A
cause named again stays a recurrence and holds the increment, as in 8.8.0.

### What is measured and what is not

8.8.0 and 8.8.1 change the workflow. Neither is shown yet to raise first-pass
acceptance or lower correction cost. No plant's correction cycles were
surveyed for a baseline, and no trial has compared the lifecycle before and
after. The 8.8.0 effort change rests on the owner's decision, not on a
`docs/skills/lever-trial.md` run. Until such evidence exists, the improvement
is expected, not observed.

### Growth

A plant on 8.8.0 needs no conversion. The new report lines appear only in a
plan with `Design readiness`, and the doctrine changes are prose.

### Specs and tests

SPEC-0005 0.27 gains four contracts. Three are wording rules held by
`tests/seed-lint.py`, seen red before the text. The fourth,
CYCLE_DRIVER_NAMES_WHAT_THE_RATIOS_LEAVE_OUT, is X975 in `tests/test-cycle.sh`,
which killed four mutants of the new report code. Live contracts rose from 778
to 782. Plan increment 29.

## 8.8.0 — first-pass correctness: a reconciled design before the code, a reviewed diff before the review (2026-12-01)

The owner decided on 2026-12-01 to bring first-pass correctness into the seed.
Too much was found only at review, when a design question or a defect the
implementer could have caught costs a full round to fix. This release moves
that work earlier, where its owner can do it. It adds no gate, no universal
approval stage and no new test owed by a plant.

### A design is reconciled and recorded before the work it governs

- `specify.implementation-readiness` (in `protocols/specify-joint-pass.md`)
  says that before a spec is signed and a plan pressed, the specialists'
  constraints are reconciled into the contracts, design, plan and evidence. The
  architect traces each consequential path through its actual callers,
  authority, effects and recovery, and someone other than the author challenges
  it. That is the existing press, not an extra spawn.
- A plan opts in with `Design readiness: from N` in its §0. The grill template
  starts new plans `from 1`, and each RED or GREEN row from N names
  `Design: routine — <basis>` or `Design: consequential — <basis>`.
- `cycle.py record-design` records the reconciled design against a fingerprint
  of the plan row, the plan's shared design sections and the cited contracts.
  `cycle.py` holds an increment whose design is missing or stale, and
  `brief.py` refuses its implementer or tester brief. Ticking an acceptance
  criterion or recording a run's result does not make a design stale.
- `brief.py --revision` names the exact revision a reviewer reads, and
  `cycle.py record-review` records the verdict against it, with a stable cause
  key for each blocker. A cause that recurs at a second revision, or one from
  upstream of the code, holds the increment until its owner resolves it. The
  report counts recorded first passes by role.
- The new batch-record lines keep the one-fact-per-line form
  `delegation.green-self-test` gives every record line.

### The implementer reviews its own diff

The implementer owns correctness before independent review. It reads its diff,
and the callers and consumers the diff reaches, against `reviewer.checklist`
and fixes what it finds within its scope before it hands back. The sentence is
a delivery rule: `delivery_rules.py` refuses an architect, implementer or
reviewer prompt without it. A review finding goes to the owner of its cause,
grouped by mechanism (`protocol.recover`, "Review findings: correct the
cause").

### Effort for consequential work

The owner decided that the low implementer default of 2026-11-10 no longer
covers consequential work. Consequential designs, a new flow, a
trust-surface change, and an increment or fix set labelled medium-hard or hard
now run at medium, rather than relying on downstream review; settled work and
local fixes stay low. The next tuning compares the whole cycle's cost first. `trust` wins over `fix` for an implementer, a
security-path implementer stays at its medium cap, and a reviewer gains
`recheck-wide` for a correction that changes shared behavior or an accepted
assumption.

### Growth

A plant grown before 8.8.0 needs no conversion. A plan without
`Design readiness` is not governed, and a brief that names no increment is not
plan work, so nothing changes until the plant's next planning pass adds the
line. The always-loaded surface stays at 66 813 bytes.

### Specs and tests

SPEC-0005 gains seven contracts for design readiness and review outcomes
(X968 to X974), each shown by a mutant it kills, and its effort contract
changes with the owner's decision. Live contracts rose from 771 to 778.

### A correction to 8.7.2

The 8.7.2 entry says that `tools/brief.py` exits 1 for an unknown role while
its docstring promises 2. That was wrong: run, it exits 2 with one stderr
line, as documented. The claim was inferred from the code without running it.
The 8.7.2 entry stays as written.

## 8.7.2 — the seed's own suite, converted to evidence-first (2026-11-30)

The owner decided on 2026-11-30 to run 8.7.1's conversion skill,
`skill-corpus/evidence-first-conversion`, on the seed's own suite. This
release changes nothing a plant receives except the bound-hook documentation,
which is corrected below. It changes how the seed tests itself, and the specs
the seed owes for itself.

### The survey and the two lists

One read-only survey covered every gate step. The owner then confirmed two
numbered lists. The first held duplicate assertions and repeated setup, and
the second held what the survey found among the tests no spec mapped. Every
removal names the test or guarantee that still fails when the removed one
would have. That was shown by a mutant the survivor alone killed, or by a
tree diff for a merge. One confirmed removal was reverted, because it would
have left a SPEC-0007 routing clause with no evidence. Two proposed items were
dropped by the reason-to-exist check, since neither named anyone who would be
hurt.

- The gate runs 57 steps, down from 59. `tests/test-tier-lanes.sh` became two
  `ADOPTED_RULE_HOMES` entries in seed-lint, which also catch a moved rule, a
  case the old script passed. `tests/graph-route-eval.sh` retired into
  `test_graph_eval_gates_per_class`.
- Installs: three suites share one cached base per host, built under a lock,
  so a gate run does 9 base installs instead of 16.
- On one machine, the full gate took 254.7 s after the change against 582.2 s
  for the 8.7.1 release run. Both were single runs under different machine
  load, so treat the figure as indicative.

### Instruments that could not fail

- `PlanRoleTests` (X499) was defined after `unittest.main()` and had not run
  since 8.3.0. It runs now and passes.
- The gate pool's concurrency test counted slots where none are made, so it
  always saw 0. It now counts the held slots and requires at least one.
- K2 failed intermittently under load. macOS `bsdtar` closes the pipe before
  reading the archive's padding, and the writing `tar` then fails under
  `pipefail`. All three `tar` pipes in the suite now go through a file.
- The resume-hook path-traversal case passed with its guard removed. It now
  plants a transcript where the traversal would land.
- The nested-checkout `--route` arm asserted nothing, because `--route` exits
  2 there. Both its `--route` and `--lint` arms now require the exit-2 refusal.
- The bound-hook docstring and the Claude Code README said a fail-open path
  writes one line on stderr. The code writes none, and the docs now say so.

### The spec debt, paid

Eight back-written specs (SPEC-0012 to SPEC-0014, SPEC-0016 to SPEC-0018,
SPEC-0023 and SPEC-0026) now state behavior that
shipped tools already had and tests already asserted:

- SPEC-0012: the graft tools.
- SPEC-0013: the growth-audit coverage gate.
- SPEC-0014: status-migrate, status-register and verify-ledger.
- SPEC-0016: agent-lint's rules.
- SPEC-0017: the corpus gates. The corpus pages stay unspecced, as recorded.
- SPEC-0018: the hook guards.
- SPEC-0023: the plant lint engines.
- SPEC-0026: install behavior that SPEC-0001's form could not carry.

SPEC-0002, SPEC-0005 and SPEC-0001 gained contracts or rows. Every new
contract is `covered` by an existing test, so no test was written to pay the
debt. Live contracts went from 445 to 771. Each spec's §11 lists what no test
asserts and the disagreements between code and docs found while writing it.
Those wait for the owner's decision.

### Owed a decision

- `tests/gate_pool.py` holds up to twice `GATE_JOBS` slots when a run mixes CPU
  and I/O steps, while its docstring says `GATE_JOBS` caps the total.
- `tools/brief.py`'s docstring promises exit 2 for an unknown role, and the
  code exits 1.

## 8.7.1 — converting a plant grown before 8.7.0 (2026-11-30)

The owner decided on 2026-11-30 that a plant grown under the old test-first
rule is brought to the evidence-first doctrine of 8.7.0 as part of its growth,
and only where its base needs it.

### For plants

- The graft gains a fifth migration, "Evidence-first migration: pre-8.7.0 →
  8.7.0" (`protocols/graft.md`). It applies only when the plant's base, the
  version Phase 1 reads from its stamp, is older than 8.7.0. A plant grown at
  8.7.0 or later owes nothing, and a later graft, 8.7 to 8.8 say, never
  repeats it. The graft lists the plant pages that still carry the retired
  rule, proposes the conversion, and stops, because a graft leaves every test
  in place.
- A new suggested skill, `skill-corpus/evidence-first-conversion.md`, is the
  conversion. The owner places it with `install.sh <host> --expertise
  skill-corpus/evidence-first-conversion` and starts it as its own unit of
  work. It confirms the machinery, sweeps the old rule out of the plant's own
  pages, re-kinds each spec's contracts by the evidence that already proves
  them, and re-plans the open increments that no longer owe a test. It then
  surveys the suite once, read-only, and puts each proposed removal to the
  owner by name with its survivor. The confirmed removals land in one shrink
  increment that re-proves the suite. A contract's last evidence, a failing
  test, a security control, a test of §10 origin `bug` and a test no §10 row
  maps are never on that list.
- `tools/delivery_rules.py --scan ROOT` reads every Markdown file under a root,
  such as a plant's `docs/graph/`, for the retired sentences. It folds case and
  line breaks as `--tree` does, so the sweep finds a sentence a page wraps
  across two lines (SPEC-0005 FORBIDDEN_SENTENCE_IS_IN_NO_METHOD_SOURCE, X911
  extended).

### In the seed

- Plan increment 26 records the round. The seed's own gate changed only by the
  `--scan` case above.
- The skill-corpus catalog lists the new page under test-first and
  verification, and says it was written in the seed by the owner's decision,
  not harvested.

## 8.7.0 — evidence authorizes a change, and the default is no new test (2026-11-30)

The owner decided on 2026-11-30 that the doctrine the seed ships into a plant
moves from mandatory test-first to mandatory evidence-first, with test-first
where a test is owed
([ADR-0035](docs/decisions/adr-0035-evidence-authorizes-a-change.md)). Until
this release the kernel said that a failing test authorizes production logic
and that untested code is characterized first. A bug got a new regression test
even when an existing check had exposed it, and that test stayed for ever.
Mutation gave a mutant to every increment in a mandatory class, and nothing
classified a survivor. Now every change owes the cheapest evidence that would
show it wrong, and a new test is one kind of that evidence, written failing
first only where it earns its place. ADR-0035 amends ADR-0034 in part; the
architect still sets each contract's kind, the merged path for low-risk logic
stands, and a test that catches nothing is still removed.

This round changes what a plant receives. The seed's own development gate,
`tests/run.sh` and seed-lint, changed only where a shipped node or tool moved
and its existing check had to follow it.

The kernel is 7057 bytes (7043 in 8.6.0). The always-loaded surface measured
by seed-lint's `check_eager_surface` is 66 813 bytes on Claude Code and on
opencode (67 065 in 8.6.0), 24 109 on Codex (24 125), 18 445 on Prime Agent
(18 388) and 29 753 on GitHub Copilot (29 769). No budget moved.

### Evidence authorizes a change

- **The kernel's §3.4 anchor** now reads: "Evidence authorizes production
  code: an existing check, a declared run or review, or, only where one is
  owed, a new test that fails first (RED → GREEN → REFACTOR → COMMIT). The
  default is no new test." The T2 contained lane is pinned by a reproduction
  seen failing before the fix and a recorded why, where it used to be pinned
  by a RED test (`method.tiers`). When the spec is right and the code is
  wrong, the bug is filed, reproduced and fixed.
- **One decision procedure.** `test-first.proportionate-checks` in
  `skill.test-first` decides which evidence a change owes. It names the
  victim, reads the evidence that already exists, classifies the change by its
  consequence, picks the cheapest evidence that would show it wrong, and
  justifies a new test in one line of its spec §10 row. The burden of proof
  sits with the proposed test.
- **Three evidence paths** in `protocol.test-first` (`test-first.cycle`): an
  existing check, a named run or review, or a new test written failing first.
  An increment on the first two paths has no RED phase, no tester spawn and no
  exception to record.
- **Bugs.** A bug an existing check exposed is proved by that check, and no
  second test is written for it. An escaped bug is reproduced and seen failing
  before the fix, then gets the cheapest protection that covers its
  recurrence, the check that missed it corrected or extended first
  (`test-first.known-bug`). Regression protection stays while its contract
  stands.
- **Characterization** is owed only where the behavior a change depends on is
  uncertain and unprotected (`test-first.characterize-first`).
- **A spec turns `active`** in the change that lands the first evidence its
  contracts declare: its first RED for a `test` contract, or the first
  recorded run, review or covered check for a spec that owes no new test
  (`verify.status-evidence`).
- **The contract kind.** In doubt, the architect names the failure it fears: a
  victim no existing check or run would show makes the kind `test`, and so
  does doubt on a trust path (`spec-author.contract-kind`).
- **Who runs the gates.** In `protocol.verify` the session runs the
  deterministic gates itself, the batch tip included; a worker runs a gate
  only where it needs judgment, a host or a credential.
- **The security path.** A probe the security pass left that fails for the
  right reason is that finding's RED, and a fresh tester is spawned only for a
  finding that owes a test no probe pins.
- **Trust paths keep their rigor**: the independent tester, the adversarial
  controls aimed at the enforcement point, the security pass and its mutation
  pass.

### Two nodes split under the leaf ceiling

Two nodes passed the 170-line ceiling for a leaf, and part of each moved into
a new node verbatim. No key changed.

- **`skill.suite-design`** (`skills/suite-design/SKILL.md`) holds designing a
  spec's whole test set once, before any test, and shrinking only a suite no
  design produced, each deletion naming its survivor (`suite-design.set`,
  `suite-design.shrink`). The tester now requires it. The seed ships 16
  skills.
- **`method.mutation-economy`** (`core/method/mutation-economy.md`) holds
  `delegation.mutation-at-end`, which moved out of
  `method.delegation-cycle-economy`. Mutation measures whether the evidence
  can see a meaningful defect and is not a quota: each changed enforcement
  point in the mandatory classes gets a plausible mutant, and each survivor is
  classified before anything is written.

### The tools follow the rule

- **`tools/brief.py --kind merged`** sends an increment that cites no §10 test
  to a GREEN brief before it weighs any tester reason. An increment with no
  test, labelled above the low-risk band, was told it owed a tester RED spawn;
  it no longer is (SPEC-0008 NO_TEST_INCREMENT_OWES_NO_TESTER, case X749).
- **`tools/cycle.py`** lands a bug fix committed as
  `fix(<scope>): <slug> — fixes SPEC-NNNN`, the subject `test-first.cycle`
  defines, so a fix proved by the check that exposed it no longer has to claim
  a regression test it never added. The earlier `adds regression for` subject
  still lands (SPEC-0005, case X508 extended).
- **`tools/delivery_rules.py`**: `MUST_REACH` adds the sentence "The default is
  no new test." for the architect, the tester, the reviewer and the
  implementer, and the implementer now loads `test-first.proportionate-checks`
  through `always_loads:`. `FORBIDDEN` gains eleven sentences of the earlier
  rule, kept out of every composed prompt and method node.
- **The Codex example config** registers `suite-design`, so the snippet the
  installer writes for a Codex plant lists all 16 skills.

### What an existing plant does to receive this release

- **Re-install** places `skill.suite-design` and `method.mutation-economy`,
  fast-forwards the seed-owned kernel, charters, protocols, skills and method
  nodes, and places the new `brief.py` and `cycle.py`, keeping each replaced
  seed-owned file as a timestamped backup. The agent files are recomposed, so
  the implementer's prompt now carries the evidence rule.
- **Graft** reconciles the same seed-owned machinery. A plant that kept its
  own tester or implementer charter through graft adds `skill.suite-design` to
  the tester's `requires:` and `skill.test-first#test-first.proportionate-checks`
  to the implementer's `always_loads:`, then runs
  `install.sh <host> --recompose-agents` and `install.sh <host> --check`. The
  check exits non-zero while a composed prompt lacks the new default or keeps
  a retired sentence.
- **Shape:** nothing. No spec or plan form changed, a plant's records are
  untouched, and existing tests stay where they are.

### Not measured

What this changes in the number of tests a plant writes, and in the tokens it
spends, is not measured. `docs/skills/lever-trial.md` is the measure.

## 8.6.0 — the source index reads more languages, from a harvest (2026-11-11)

This release folds back what a grown plant learned. The largest part is the
source index: it now reads links in several languages that until now got only
`language-not-read`. The library, skill and legal corpora gain pages and
depth, two doctrine lines and one template note are new, and a graft-run race
that the round's gate found is fixed. The owner decided on 2026-11-11 that the
seed's test doctrine, and everything else about tests, comes first and stays
as it is. The harvest's test-related proposals were saved for a later decision
and none was implemented.

The kernel is still 7043 bytes, and no always-loaded file changed.

### The source index reads the stack languages

The owner decided on 2026-11-11 that the language readers a grown plant built
for its own copy of the index ship in the seed. This amends SPEC-0007, which
had said the index would never read other languages. The readers sit together
in one module with no CLI, `tools/source_readers.py`. `source-index.py` loads
it by path from beside itself, and its bytes are part of the cache key.

- **Links:** Java imports, same-package type references and classpath
  resource names; Thymeleaf `th:replace`, `th:insert` and `th:include`
  fragments and the Java strings that name a template; YAML scalars, with
  Compose `build`, bind-mount `volumes` and secret `file:` keys; Dockerfile
  `COPY` and `ADD` sources; and nginx `include` paths mapped through the
  Compose bind mounts. A reader links only a path the inventory holds, so a
  library import or a container path makes no record.
- **Symbols:** Java types and SQL `CREATE` names are read line by line and
  are `maybe`. A SQL file defines names and links nothing.
- **What stays unread:** a language with no reader, such as Go, Kotlin, C# or
  Ruby, still answers `language-not-read`. The next reader is a new module or
  a new section of this one, and it waits on the owner's decision.
- **Proof:** eight new SPEC-0007 contracts, each held by a case seen red with
  the module absent. The installer places the module at
  `docs/graph/source_readers.py`, and graft's audit counts it among the
  delivered tools. Two existing lines in the source index's test file moved
  with the tool: its list of sibling modules, and the copied text of the line
  that says what `symbols` read. What those cases check is unchanged.

### Corpus depth

- **Skill corpus:** a new page, `pre-compaction-session-save`. Before a
  compaction that comes ahead of close-out, the session writes what only the
  conversation holds into its session record by a fixed list: the facts no
  handback placed and the environment facts the owner gave. The write is
  pointer-only, has a size cap and can run twice safely, and the session
  rereads the record afterwards. `protocol.canonize` points at it. The skill
  corpus README lists it under a new heading, "Sessions and continuity".
- **Skill corpus:** `deploy-fleet-on-remote-docker-host` gains two traps
  observed in practice. A tar stream over ssh that a short timeout cuts stops
  without an error, so count the files on the host after each export. A
  background job that keeps ssh's output open makes the call hang, so detach
  it with every descriptor redirected and poll it in a second call.
- **Library corpus:** nine pages gain pitfalls and observed behaviours across
  the container, language, build-ecosystem and command-line keys. Each fact
  is marked as confirmed upstream or observed, and one is marked as read from
  a library's source without being run.
- **Legal corpus:** ten GDPR entries (material scope, five definitions, the
  Art. 6(4) compatibility test, the Art. 14(5) exceptions, the Art. 23(1)
  restriction objectives and the Art. 89(1) research safeguards); five
  case-law and regulator entries; and a new page for EDPB Guidelines 03/2026,
  a consultation draft, with six paragraph entries. Each was fetched again
  from its publisher this round and is marked UNREVIEWED, since no human has
  reviewed it yet. `legal-corpus/index.md` routes the new rows.

### Doctrine and templates

- **Cleanup on a shared host** (`delegation.wave-integrity`): a brief that
  lets a worker clean up on a shared host limits removal to what the spawn
  created and named itself. That means a name carrying the lane and spawn id,
  run with auto-removal, and never a prefix or a pattern, because a pattern
  also matches what other writers or the owner run there.
- **Design leaves:** `templates/docs/design/README.md` now says that a leaf
  there is never routed, even with node frontmatter, because graph lint scans
  only the node and machinery directories. The owning node reaches it through
  an `artifacts:` edge.

### graft-run survives Git's background repack

A commit in a plant can leave Git's detached auto-maintenance running, and
that maintenance can pack and delete loose objects while `graft-run` copies
the plant. When every copy error is a file under the plant's `.git` that
vanished, the copy now waits for Git's maintenance lock to clear (up to 30
seconds) and starts again, at most three times. Any other error is raised as
before. This was not a harvested lesson: the round's gate hit the race in an
existing graft-run case, and any graft run right after a commit could hit it.
It has no red case of its own, because adding one would change the seed's
tests, which the owner's ruling holds still. The existing case is its evidence.
`graft-run` runs from the seed and places nothing in a plant.

### What an existing plant does to receive this release

- **Re-install** places `source_readers.py` beside `source-index.py` and
  fast-forwards the seed-owned method and protocol nodes, keeping each
  replaced file as a timestamped backup.
- **Graft** brings `source_readers.py` as a delivered tool. A plant whose own
  copy of the index grew its own readers can drop them for the seed module.
- **Corpus pages** arrive by need: `--expertise skill-corpus/<name>` and the
  library page ids place a page, and `--legal-corpus yes` places the whole
  legal corpus again.
- **Shape:** nothing. The design README is a leaf the installer places only
  when it is missing, so an existing plant keeps its own copy, and no spec or
  plan form changed.

### Harvest log

```
# Harvest — from a grown plant — 2026-11-11
Harvested:   one tool module with its spec contracts and cases; two
             skill-corpus pages (one new); nine library-corpus pages;
             legal-corpus entries on two pages, one new page and its
             index rows; two
             doctrine and template rules. No plant identity.
Generalized: every plant name, domain, path, credential, host and port,
             every stack fingerprint and identifying count, every plant
             version and every security fact stripped; documented version
             facts about a library kept with their subject; test fixtures
             invented.
Rejected:    rows redundant with a home the seed already owns; owner
             preferences that are not project-agnostic rules; a question
             that cannot be stated without the plant's use case; library
             pages below the withdraw-ready bar; project scripts bound to a
             stack, a host or a project; a change with no seed need.
Deferred:    the test-related proposals, saved and not implemented, by the
             owner's ruling of 2026-11-11.
```

### Seed integrity gate (verdicts only)

- G1 agnosticism-floor: PASS
- G2 agnosticism-judgment: PASS
- G3 faithful-import: PASS
- G4 availability: PASS
- G5 plant-untouched: PASS
- G6 self-consistency: PASS
- G7 clean-install: PASS
- G8 prose: PASS, genre exception recorded for the legal pages
- G9 minimum-sufficient: PASS, ratified by the steward
- G10 provenance: PASS
- G11 no-loosened-limit: PASS
- Version bump: 8.5.1 → 8.6.0

## 8.5.1 — the worth check spares by what a plant declares (2026-11-11)

8.5.0 left five things short, and the owner asked on 2026-11-11 for each to be
closed in a point release. The worth check chose which tests to spare from the
words in a test's name, comments and identifiers, so a plainly named security
test could be flagged and a test whose name only claimed a regression passed.
A few loaded prompts and method lines still carried sentences the 8.5.0 rule
had replaced. On opencode no launch list named `legal`, so the architect's own
legal checkpoint could not spawn it. The OpenCode plugin's fixture cases ran in
no CI job. And the token ledger's transcript reader had been checked against
hand-written transcripts only. The plan of record is
`docs/plans/grill-8.5.1-follow-ups.md`.

The kernel is 7043 bytes, and the always-loaded surface on Claude Code and
opencode is 67065 bytes, as in 8.5.0; no always-loaded file grew. Measured on a
fresh install, the composed prompts are 41387 bytes for the architect (41589
in 8.5.0), 42944 for the tester (42960), 47902 for the reviewer (47914), 44845
for the orchestrator (unchanged) and 58985 for the implementer (58991).

### The worth check spares by declaration

The owner decided on 2026-11-11 that the worth check spares a test by what the
plant declares about it, and uses its word list only where the plant declares
nothing (SPEC-0009).

- **A §10 row decides first.** A test whose row has origin `bug` or
  `security control` is spared. A row with any other origin decides alone, so
  the test's name no longer spares a test a §10 row maps.
- **A marked trust path spares the tests that reach it.** A test that reads or
  imports a file on one of the plant's marked trust paths is spared. The check
  finds those files through the plant's source index and
  `graph-lint.py --trust-claims`. When it cannot consult them, the run prints
  `trust paths not consulted: <reason>` and falls back to the word list.
- **The word list is the fallback.** It applies to a test with no §10 row, and
  its security words only in a plant that marks no trust path. The words role,
  lockout, origin, allowed and jwt joined it as a stopgap.
- **What the check cannot see is `not judged`.** An assertion inside a helper,
  a comparison with a golden file and a snapshot were spared in 8.5.0 as
  documented limits. They are now listed as `not judged` and counted with the
  not checked, so the delivery record's `Not checked by worth check` count
  includes them.
- **The failure message offers the remedies first.** It names the keep line,
  strengthening the test, recording its §10 row and marking the trust path, and
  says that a trust-path, bug-origin or security-control test is never removed
  to clear a flag. It never leads with removal.
- **`--removal-list` holds every test back**, with the reason, when the plant's
  trust paths were not read in full or a spec could not be opened, because it
  cannot then tell which tests sit on a trust path.
- **An independent security review** of the change on 2026-11-11 found one
  blocking issue: the removal list offered a trust-path test for removal while
  the trust paths could not be read. It was fixed and re-verified; the
  re-verification found that an unreadable spec let the same thing through, and
  that was fixed too. The security sign is given.
- **Three limits are accepted.** A deleted baseline is written afresh by the
  next `--write-baseline`, and only the diff of the tracked file shows it
  (detective). A test the source index reaches only through its floor is
  spared, and its reason names the test's own path. In a plant that marks trust
  paths, a security test off those paths with no §10 row is flagged; the keep
  line, or its §10 row, is the remedy.
- **The spec lint reads a §10 Test cell as the worth check does.** It accepts
  a TypeScript title with spaces and a `./`-prefixed path; every existing spec
  lints byte for byte as before. `spec-lint.py` is a graph engine that only
  gains here, and it reaches an existing plant through graft's engine
  reconciliation alone, with nothing of the plant's for graft to preserve.

### Retired sentences leave every composed prompt

The owner decided on 2026-11-11 that the sentences the 8.5.0 rule replaced
leave every composed prompt. `method.engineering-posture` §2 now says that
logic waits on a failing test and that a declarative or presentational
contract is proved by its declared run or review.
`delegation.green-self-test` says the implementer writes production files
alone off the merged path. The tester's and the reviewer's charters name the
always-loaded rule without saying where it sits in the prompt. A search found
three more lines, in the architect's charter, `protocol.from-scratch` and
`protocol.test-first`, and each was rewritten.

A `FORBIDDEN` table in `tools/delivery_rules.py`, beside the must-reach table,
keeps the retired sentences out. `install.sh <host> --check` reads it over a
plant's agents, the seed's gate over the composed agents, and a `--tree` mode
over the seed's method source.

### `legal` is launchable on opencode

The method's legal checkpoint has the architect spawn `legal`, so the
architect's `delegates_to` now names it. A roster check in
`tools/roster-justification.py --gaps`, in the same gate step, fails an agent
that no list names unless its frontmatter says
`launched_by: none  # <reason>`.

An existing opencode plant receives the new list on re-install: the architect's
charter is seed-owned, so it is fast-forwarded with a backup, and
`.opencode/agents/` is regenerated. A plant that kept its own architect charter
through graft adds `legal` to that charter's `delegates_to` and runs
`install.sh opencode --recompose-agents`.

### The plugin's cases run in CI, and the gate names a part it skipped

The owner decided on 2026-11-11 that at least one CI job runs the plugin's
fixture cases. A new job, `opencode-plugin` in `.github/workflows/gate.yml`,
installs one bun release checked against a recorded checksum and runs the
plugin's behaviour cases with `CYPRESS_REQUIRE_BUN=1`, which fails the job
where bun is missing instead of skipping the cases. A gate step that skips part
of itself prints `SKIPPED-PART: ...`, and the gate summary names it
(`N passed in part: <step> (<what was skipped>)`). The job has not run on
GitHub yet: it was run by hand on Linux, and the cases passed under bun 1.3.14.
This is seed-only and places nothing in a plant.

### The token ledger's reader, checked on real transcripts

On 2026-11-11 the reader was run over three real Claude Code subagent
transcripts, of 7, 52 and 151 messages, and its sums equalled an independent
computation. A redacted real transcript is now a fixture (X950), seen red
against a reader that counts every record. The one-hour cache-write path was 0
in all three, so the hand-written case alone still covers it. Billing is not
verified. This is seed-only and places nothing in a plant.

### What an existing plant does to receive this release

- **Re-install** brings the charters, the method nodes, `worth-check.py` and
  the other placed tools, with each replaced seed-owned file kept as a
  timestamped backup.
- **Graft** brings `spec-lint.py`, whose one change is the Test cell rule above,
  through its engine reconciliation; `grill-lint.py` is unchanged.
- **Shape:** nothing. No spec or plan form changed, so no plant file needs a
  migration.

## 8.5.0 — a test is owed only where it can catch something (2026-11-10)

The seed already held that a test which only proves a change is present is not
worth writing (`test-first.proportionate-checks`). The roles that decide
whether a test exists never loaded that rule: after an install, the
architect's, the tester's and the reviewer's prompts carried none of its
sentences, and the tester's charter said every increment begins with a failing
test named after its contract. The gates asked for the same thing. The spec lint
wanted a test naming every live contract, the plan lint kept a test on any row
the planner could not call, and the implementer stopped when no failing test
existed. A worker that followed the text it loaded wrote the pointless test.

The owner decided on 2026-11-10 that the architect sets how each contract is
checked (`test`, `run`, `review` or `covered`) and the tester can challenge it;
that one implementer writes the test and the code for low-risk logic off trust
paths; that a test which catches nothing is removed, by the worker inside the
unit of work that wrote it and otherwise in a batch the owner confirms; that
graft and grow remove no test; and that these amend in part the decision of
2026-11-02 (tests are planned before they are written, not deduped after) and
the rule that a RED writer adds, merges or drops no case, which now allows
dropping and merging
([ADR-0034](docs/decisions/adr-0034-a-test-is-owed-only-where-it-can-catch-something.md)).
The owner answered the round's five open questions the same day: the low-risk
band is the two lowest effort labels, `low` and `medium-low`; in a spec of the
new form the §10 Covers cell links a test to its contracts, and the contract's
name in test code no longer does; the seed's own specs stay in the earlier form
and a later round labels single contracts; the worth check reads Python and
TypeScript or JavaScript; and a grafted plant's baseline only shrinks, with its
tests listed for the owner's confirmation when their spec is reopened
(clean as you touch). The notes are in
`docs/plans/owner-decisions-8.5.0-tester-surfaces.md`.

The owner decided three more findings on 2026-11-11, before the release: how a
re-install treats a plant's edited host settings, which agents the lead may
launch on opencode, and what an unknown tool name in a plant's agent does to the
opencode install. The same day the owner scoped who writes a bug's
reproduction, and ruled that a plant need blocks a fresh growth but not a
graft. The sections below describe the release as decided.

The kernel is 7043 bytes. The always-loaded surface on Claude Code and opencode
is 67065 bytes, against 67131 in 8.4.0; no budget moved. The composed prompts
are 41589 bytes for the architect, 42960 for the tester, 47914 for the
reviewer, 44845 for the orchestrator and 58991 for the implementer.

### The rule reaches the roles that decide

- **It is the first section of `skill.test-first`**, and the architect, the
  tester and the reviewer load it through `always_loads:` by slug. The agent
  composer now accepts a slug there and carries that one section.
- **The tester's description reads "Writes failing tests for logic
  contracts"**, so the router sends it the contracts that owe a test.
- **The lead carries a two-line pointer** to the rule. The architect slices the
  plan from the kinds it set at specify, so the lead does not need the rule
  itself. The routing hints and examples that an earlier draft of the round
  removed from the lead's charter are back.
- **A lint holds the delivery.** `tools/delivery_rules.py` keeps one table of
  the rules that must reach a role and the sentence that proves each one is
  present. The seed lint runs it over the composed agents, and
  `install.sh --check` runs it over a plant's `.claude/agents` and
  `.opencode/agents`, naming each role whose loaded prompt lacks a rule.
  It is a seed-side tool, run from the seed and placed in no plant.

### The gates ask for what the rule asks

- **Each contract has a kind.** A spec in the new form gives every §4 contract
  a `Check:` line. `test` is logic that can be wrong while the code is present,
  covered by a §10 row. `run` is a declarative change proved by a named command
  and its result. `review` is wording or presentation, confirmed by a reviewer
  spawn. `covered` names the existing test that already asserts it. When the
  architect cannot tell, the kind is `test`. A `Challenge` line records the
  tester's challenge and the architect's answer, and a kind the architect keeps
  against it goes to the owner before sign-off.
- **Declared values have a table of their own.** A label, a route, a flag or a
  key with nothing to get wrong is a row of §4's declared-values table, proved
  whole by one run or review, and is not a contract.
- **§10 is a risk-based test design.** The tester writes it once, after
  surveying the existing suite: one row per risk (what breaks, for whom), its
  lowest-level test, the contracts it covers, and its origin (`design`, `bug`
  or `security control`). A spec with no `test` or `covered` contract and no
  trust path gets no test-design spawn and no tester sign-off.
- **The spec lint reads evidence by kind** (SPEC-0008): a §10 Covers cell
  citing a test the suite holds, a recorded command and result, a reviewer's
  confirmation, or the existing test. A row marked `removed:` covers nothing.
- **The plan lint holds the increment fields to the kinds.** An increment cites
  the §10 rows of its `test` contracts, carries a `Run:` or `Review:` field for
  the others, and schedules no RED spawn when it holds no `test` contract.
- **The implementer starts from the evidence its contracts declare**: a failing
  test for each `test` contract, the plan's `Run:` or `Review:` for the others.
  With neither, it hands back naming the tester or the architect. The reviewer's
  first review checks that code under a `run` or `review` contract holds no logic.
- **Low-risk increments take the merged path.** An increment labelled `low` or
  `medium-low`, off trust paths, not stateful or concurrent and not a bug
  reproduction in a spec'd increment, goes to one implementer
  (`brief.py --kind merged`). It sees the test fail for the right reason, then
  writes the code, and its hand-back records both runs. Everything else keeps a
  separate tester RED. The composer fails closed: when it cannot read the
  band line of `delegation.effort-scale`, the plant's trust-path claims or the
  spec's §10 origins, it refuses the merged brief, names what it could not read
  and the fix, and the increment goes to a tester. An independent review found
  three readings that let a merged brief through, and this release closes them.
- **A bug reproduction owes a tester only in a spec'd increment**, one whose
  §10 row has origin `bug`. The owner decided on 2026-11-11 that a defect fix
  on the contained lane stays with one worker: the implementer writes the
  reproduction test, sees it fail before the fix, then fixes, and the test
  stays; the reviewer is a separate spawn. The composer no longer asks for a
  tester on a contained-lane defect because its title says bug.
- **A RED writer may drop or merge a designed case** that, on contact with the
  code, only reads back a value or duplicates another, with one line of reason
  in its §10 row. Only the design adds a case.
- **The worth check** (`docs/graph/worth-check.py`, placed in every plant,
  SPEC-0009) flags a test whose only assertions read back a literal the same
  change adds. It spares a test that feeds inputs to logic, a bug regression and
  a security negative control, honours a `worth-check: keep — <reason>` line, and
  reads Python and TypeScript or JavaScript; every other test file is listed as
  not checked. Older flags live in the plant's `docs/graph/worth-baseline.txt`,
  which only shrinks. The check never edits a test.
- **The worth check was reworked after an independent tester's review**, on
  2026-11-11:
  - A file that a setup hook's code writes counts as that code's output, so a
    test that reads it is spared. An imported TypeScript or JavaScript name
    counts as code under test.
  - A parametrized test (pytest `parametrize`, `test.each`, `it.each`) is read
    with each parameter's literal values. One whose table it cannot read is
    listed as `not checked (parametrized)`, and a computed title as
    `not checked (computed title)`. Both count in the not-checked figure, and
    the summary ends `(languages: ...; parametrized: N test(s))`.
  - The regression and security spares read the test's name, decorators,
    markers, comments and identifiers. Words inside string literals, colour
    codes and URLs count for neither.
  - A bare boolean compared for equality (`is False`, `toBe(false)`) is a
    read-back. A guard such as `!= ""`, `is not None` or a truthiness check
    spares a test only when it is the test's only kind of assertion. A
    `"".join` over literals and an inline snapshot are folded to their literal
    and flagged.
  - Five read-backs stay spared, as documented limits: an assertion inside a
    helper, a constant held equal to a golden file, a snapshot fixture,
    `toMatchSnapshot`, and a test whose name only claims to be a regression.
    One limit can flag a good test: a setup file named only in the runner's
    configuration is not read, and its author keeps the test with a keep line
    naming that file.
- **Removal follows the owner's rules.** A test that catches nothing (flagged by
  the worth check, or `survived-all` in the spec's mutation pass) is removed by
  the worker that wrote it, inside that unit of work. An older one stays until
  the owner confirms it by name; `worth-check.py --removal-list` prints the
  numbered batch, and `--spec SPEC-NNNN` the batch a reopened spec owes. A bug
  regression, a security control and a test no §10 row maps each wait for a
  decision of their own.
- **Session metrics count tests.** The deliver entry takes five optional
  count lines: tests written by origin, dropped at RED, refused by the worth
  check, removed, and not checked by the worth check (the `U not checked` of
  its summary). An entry without them passes as before.

### A spec shape change: what graft reads as the migration

A spec may now declare `- **Contract form:** kinds` and
`- **Trust path:** yes|no` in its §0. Each contract then says how it is checked,
on its `Check:` line. A spec in the earlier form lints unchanged: a contract
with no `Check:` line is read as `test`, linked by its §10 row and its name in
test code, and a spec in the earlier form may also label single contracts with
`Check:`. Plans in today's form keep linting, `none — <why>; proved by <run>`
included.

A plant converts a spec only as a shape migration. Graft proposes it, when the
spec is reopened or the worth check flags its tests, and the steward ratifies it
in the graft record. `tools/spec-convert.py --dry-run <spec>`, run from the seed,
shows the mechanical part: the two §0 lines and `Check: test` on each unlabelled
contract, with each contract's present mapping (SPEC-0010).
`--write --steward-ratified <spec>` writes only that part, keeps the spec as it
was in a timestamped backup, and leaves every contract `test`. Re-labelling a
contract `run`, `review` or `covered`, the declared values, the risk-based §10
and a trust path set to `yes` are the judgment of the plant's architect. A
converted spec keeps its earlier §10 link until it has a risk table. The tool is
seed-side, like the other graft tools.

### What a graft needs to know

- The changed `spec-lint.py` and `grill-lint.py` engines reach a plant only
  through graft's engine reconciliation, which keeps the plant's `TEST_GLOBS`
  and `SKIP_DIRS`.
- The graft that brings the worth check to a plant records the baseline once,
  with `worth-check.py --write-baseline`, and removes no test.
- Phase 5 now prints a `PLANT NEED` row for each fact a landed capability reads
  from the plant (SPEC-0011): gate output, cache lifetime and the model map, the
  token reader, trust paths, the test layout, and each language's testing idiom
  (`<slug>.testing-idiom` in its expertise node). The owner decided on
  2026-11-11 how they gate. A fresh growth fails on an open need
  (`UNGROWN plant need <id>`, and `HOLLOW` for a missing testing idiom) until
  the plant supplies it or the owner declines it. After a graft each is a
  `note:` line only: Phase 5 and `tools/graft-run.py` pass
  `growth-audit.py --after-graft`, and the delivery lists each one under
  "Grafted but not yet grown". No need blocks daily work; until it is grown
  its capability reports that it is not configured. The coverage rows that
  predate the needs (collections, agents, experts, inventory) still block
  after a graft as before, an open question in SPEC-0011 §11. `models.md` is
  the plant's own file, so copy the seed template's new billing section into
  it and fill it.
- The cycle driver reads the seed's template engine when a plant's
  `grill-lint.py` predates it, and names the engine it used; a plan whose §9
  holds no increments is refused with a line that says so.
- `install.sh --check` names a missing must-reach rule on Claude Code and on
  opencode. It says plainly when an older wiring, which runs a guard with no
  existence test, blocks the tool because the script is missing. For an
  `opencode.json` in the earlier shape it names both remedies, a re-install
  outside a graft and the reconciliation inside one.
- A plain re-install replaces seed-owned charters and host settings and keeps
  each earlier file as a timestamped backup; graft keeps an edited file instead.

### The installer decisions of 2026-11-11

An earlier draft of this entry listed three findings, D6 to D8, as open. The
owner decided all three on 2026-11-11, and this release implements them
(SPEC-0001; the notes are in
`docs/plans/owner-decisions-8.5.0-tester-surfaces.md`).

- **Edited host settings upgrade by graft (D6).** A plain re-install still
  replaces a plant-edited `.claude/settings.json` or `opencode.json` and keeps
  the earlier file as a timestamped backup. It now names each key path the
  plant's file had and the new one lacks, with the backup that holds it, and
  says that edited host settings upgrade by graft, which keeps the edited
  file. A merge on re-install, where the plant owns its keys and the seed adds
  its own, is recorded for a later round with its own spec.
- **The lead's launch list on opencode follows the plant's roster (D7).** The
  installer generates the lead's `subagent` allow list from the roster: the
  seed roster as the lead's charter names it, then each plant agent that passes
  the agent lint. It prints the added agents on one line and leaves a
  lint-dirty plant agent off with a named warning. `install.sh opencode
  --check` reports a list that differs from the roster, with the remedy
  `--recompose-agents`.
- **An unknown tool in a plant's agent is denied, not fatal (D8).** When a
  plant agent's `tools:` names a tool the opencode permission table lacks, that
  tool is denied, a warning names the file and the tool with the remedy (remove
  it from the charter, or the seed adds it to the table), and every agent
  installs. `install.sh opencode --check` fails until it is fixed. A seed
  charter with an unknown tool still stops the run, and a new check in
  `tests/seed-lint.py` (`check_opencode_tool_table`) fails the seed's gate on
  one.

### Not measured

This round did not measure the effect on the tests plants write or the tokens
they spend. The session-metrics counts above are where a later reading starts;
the owner can read this round's own counts in its session records.

## 8.4.0 — opencode is a first-class host, on OpenCode 2 (2026-11-10)

The owner decided on 2026-11-10 that opencode becomes a first-class host at
parity with Claude Code, and that the seed supports OpenCode 2 only
([ADR-0033](docs/decisions/adr-0033-opencode-first-class-on-opencode-2.md)). The
adapter keeps its name; the documents say which generation it means. Measured on
OpenCode 2.2.6 before any change, the 8.3.2 projection registered none of the
seed's specialists: a `tools:` list in an agent file makes the host drop the
file without a diagnostic, and every seed agent has one. This round makes the
adapter work there, in the host's own format, and records what is still
different from Claude Code. The kernel is 7049 bytes. By the owner's decision
of 2026-11-10 (below) opencode's always-loaded surface is now 67131 bytes,
recorded as a second `EAGER_EXEMPTIONS` entry; it was 24207. The budget itself
did not move.

### The round in brief

- **opencode is first-class.** The tier arrays, the lint, the host matrix and
  every document that states the tiers agree. `install.sh all` installs the
  same hosts in the same order. The `supported` tier stays defined and empty.
- **Specialists register in the host's native form.** Each agent is rendered
  as `.opencode/agents/<callable name>.md` with `description`, `mode`, `model`
  from the plant's model map and `permissions`; the seed's own frontmatter does
  not reach the host. The tool bound is deny-all followed by an allow per tool,
  from one table (`integrations/opencode/tool-permissions.json`) that stops the
  render on a tool name it does not know. `delegates_to` becomes the host's
  `subagent` rules. A map cell may end in `#<variant>`, which is how a plant
  expresses an effort on a model that has one. The composed agents carry their
  always-loaded nodes through the same function Claude Code's use
  (`tools/agent_compose.py`).
- **The config is OpenCode 2's.** `experimental.subagent_depth: 3` replaces the
  top-level key, which the host reports as an unsupported legacy setting and
  omits. The installer prints one line saying it targets OpenCode 2.
- **Route, status and bounded execution reach opencode.** One plugin,
  `.opencode/plugins/cypress.ts`, runs the same three Python cores Claude Code
  runs, placed under `.opencode/hooks/`. The route and status text arrive as
  synthetic messages ahead of the prompt, byte-identical to the cores' text; a
  child session gets none; a shell command the bound core refuses is denied with
  the core's reason. The plugin composes no text, writes no file and fails open.
  It loads with no install step and no network.
- **`--check` and `--recompose-agents` cover opencode.** `--check` names a
  drifted agent or skill, an `opencode.json` still in the earlier shape, a
  missing plugin and a missing core, each with a remedy and a non-zero exit.
  `--recompose-agents` takes `opencode` and rewrites only projections.
- **The lead plays the orchestrator.** The owner decided on 2026-11-10 that
  the orchestrator is opencode's default agent and that its surface is exempt
  from the budget. `opencode.json` sets `default_agent` to `orchestrator`; a
  new session starts in that `primary` agent, whose instructions are the
  charter and its always-loaded nodes. The host's built-in coding prompt does
  not apply to that agent, and the user can switch to `build`. OpenCode 2.2.6
  accepted the key with no warning and a new session started in the
  orchestrator.
- **`brief.py --charter` is refused on an opencode plant**, whose agent type
  carries the charter, as on Claude Code.

### Behaviour change for existing opencode plants

A re-install over a plant installed by an earlier seed succeeds. It moves each
numbered agent file (`02-implementer.md` and the rest) and the old
`opencode.json` to timestamped backups beside them, so a plant's edit is kept,
and writes the OpenCode 2 files. The plant then loads on OpenCode 2 with no
warning and passes `--check`. Nothing is promised for OpenCode 1 afterwards, and
the installer neither detects nor branches on it. Two placed tools change in every plant: `docs/graph/brief.py`
(its behaviour changes only on an opencode plant) and `docs/graph/source_paths.py`
(the source index leaves out the installer's opencode files).

### Verified live, and what is not

Observed on OpenCode 2.2.6: the agents list with their models, variants and
rules; an agent with neither edit nor shell loses its write tool; a launch
outside a coordinator's list is refused by the host and one inside it runs; three
nested launches run and a fourth is refused at the configured depth; the plugin
loads with no install; the route and status text reach the model once, ahead of
the prompt; a child gets nothing; a refused command's reason reaches the model.
Not verified live: the second-prompt reminder in one host process (held by fixtures; the owner closed it without a live check on 2026-11-10), slash commands, and whether the provider applies a model variant, which stays the user's choice through the model map. The procedure is
`docs/skills/opencode-live-verification.md`; the version it records is in
`integrations/opencode/verified-version`.

### Not landed: parity defects

There is no worker-continuation guard (the shared core reads Claude Code's
transcript layout), a compose-mode plant's opencode session does not see the
kernel, and there is no compaction reset; the owner accepted these on
2026-11-10 and asked for none to be built now. Prime Agent has no pre-tool
guard, which the owner set aside for this round. The host matrix records each with what
would close it; the decision notes are in
`docs/plans/owner-decisions-8.4.0-opencode-2.md`.

## 8.3.2 — a missing guard script no longer blocks, and fixes from an independent review (2026-11-10)

An independent review of 8.3.1 confirmed eight defects. This round reproduces
each, fixes it and adds a test that failed first. A plant installed without
changes behaves as before, except where a defect below says otherwise. The
kernel is 7049 bytes and the always-loaded figures of every host are the same
as 8.3.1's; the brief blocks did not change. The review's other findings change
a default the owner set, or need evidence this round could not produce; they
are written up for the owner and not landed.

### The round in brief

- **A missing guard script no longer blocks the tool it guards.** The Bash and
  SendMessage guards ran `python3 <script>` with no existence test, and
  `python3` exits 2 on a missing file, which the host reads as a refusal. The
  settings commands now test that the script is a regular file. When it is, the
  script runs and its exit code passes through, so exit 2 still blocks. When it
  is absent, a dangling link or a directory, the command exits 0 and prints
  `cypress: hook script missing: <path>; the guard is off. Re-run install.sh to
  restore it.` on stderr. Only the Claude Code adapter wires such a guard.
- **`--check` names a missing guard script.** It looked only at the two
  context hooks. It now fails with the event, matcher and path of a missing
  `PreToolUse` script and the remedy, and still runs no guard.
- **The hooks' documentation states the real failure model.** A bug inside a
  guard allows the call; a missing script is the wiring's case.
- **The source index describes the plant's code.** After an install it
  listed the installer's own hooks, agents, skills, commands, prompts and
  kernel files as the plant's code. The installer's stamp does not list the
  files it placed, and a directory rule would hide a file the plant wrote
  beside them, so the index now skips a list of the exact paths the installer
  places. A test installs every host and fails on a placed file the list lacks.
- **`--check` flags a drifted skill.** It compared the Claude Code agents with
  their nodes and left `.claude/skills/` unchecked, so an edit to a skill's
  node passed. It now names each skill projection that differs from its node.
  `install.sh claude-code --recompose-agents` re-projects skills as well as
  agents, backs up a projection it replaces, and writes no node.
- **The gate runs as uid 0.** Two cases depend on `chmod` denying access, which
  it does not for root. Each now prints one SKIPPED line there and is unchanged
  for any other user.
- **The bound hook treats equivalent spellings alike.** `npm i`, `npm add`,
  `pnpm`, `yarn` and `bun` installs, `npm clean-install`, `python -m pip
  install`, `uv pip install`, `podman` and `nerdctl` runs, `docker exec -ti`,
  `cargo b`, `gmake`, `tail -F` and the `--follow` forms are blocked as the
  commands they spell, and pass when bounded. Quoted text, heredoc bodies and
  commands that are not equivalent (`npm info`, `pip list`, `git log --follow`)
  stay allowed.
- **The front door states the whole measurement.** The README cost row read
  "11% more tokens". The record behind it also reports 20% more tool calls, 20%
  more wall-clock time, a defect that the run without the method found and the
  run with it missed, and that it was one task run once. The row now says all
  of it, and a seed-lint check holds each number to the record or the slice it
  cites.

### Also in this round

- Seven owner decision notes in
  `docs/plans/owner-decisions-8.3.2-review-fixes.md`, prepared and not adopted:
  the bound hook's scope, the interpreter floor, the knowledge rule, token
  estimates, copied code, undated corpus pages and the evidence for 8.3.0's
  figures.
- The test that pinned the unguarded `PreToolUse` command now pins the
  exit-preserving, missing-script-safe form.
- Not done: `--check` still does not compare skill projections of the other
  hosts (plan row 12.2).
- The plan of record is `docs/plans/grill-8.3.2-review-fixes.md`.

## 8.3.1 — token accounting, a cycle driver and opt-in cache settings (2026-11-10)

This round adds the instruments needed to measure what a build costs, and
the levers a later round can test with them. A plant installed without
opting in behaves as it did on 8.3.0. The kernel, the always-loaded surface
and the brief blocks are no larger than 8.3.0's. No saving was measured in
this round. To measure one, the owner composes briefs with the token ledger
on, then compares two arms under the trial protocol in
`docs/skills/lever-trial.md`.

### The round in brief

- **A token ledger.** `brief.py --tokens <spawn_id>` records each spawn's
  host-reported token counts in `tokens.jsonl` beside the spawn log, or
  `not recorded` with a reason when the host reports none. It reads the
  counts from a usage object or from a Claude Code subagent transcript.
  Deliver gains one optional Tokens line, summed from the ledger, and the
  log reader prints it.
- **The resume guard follows the worker cache lifetime.** `resume-hook.py`
  reads the configured worker lifetime. It counts a configured one-hour
  lifetime only when the worker's own transcript shows a one-hour cache
  write.
- **Cache lifetimes, documented and opt-in.** The Claude Code README and the
  capability matrix record the lead and worker lifetimes and their
  precedence. `install.sh claude-code --prompt-cache-ttl 1h` writes the lead
  setting and records the choice in `.cypress/seed.json`;
  `--prompt-cache-ttl default` removes it. The default install writes no
  cache setting.
- **A cycle driver.** `docs/graph/cycle.py`, placed in every plant, prints
  a build cycle's state in one read: ready batches, held increments with
  their condition, the expected-red list, RED-hash mismatches and whether a
  ruling pass is owed. It reads the plan, the spawn log, the batch record,
  the question files and git. An increment counts as landed when every
  contract slug its plan row names appears in a GREEN `feat`/`fix`
  commit subject on the branch, and the report says this is inferred. `record-red` and `record-tip` write the batch record. It spawns
  nothing and decides nothing.
- **Generated Session metrics lines.** `brief.py --log` prints the
  countable lines of the delivery's Session metrics block, so they are
  copied, not counted by hand. The Serial waits value is inferred from
  composition times and says so.
- **A batch-size notice.** `brief.py --increments N[,N] --unit <unit>`
  prints a notice when a batch is smaller than its effort scale allows;
  `--alone` records a security or concurrency GREEN batched alone on
  purpose.
- **Slow commands and gate output.** The rule for a command that outlasts
  the cache, and the rule for reading gate output, now live in the nodes
  that own them.
- **Model classes and a trial protocol.** `brief.py` derives a model class
  per role and task kind from a table that keeps today's defaults. The
  seed-only `docs/skills/lever-trial.md` says how to test a lever: two arms,
  a quality margin agreed before the first run, and a verdict that fails
  closed.

### Also in this round

- Eleven owner decision notes in
  `docs/plans/owner-decisions-8.3.1-token-efficiency.md`, prepared and not
  adopted.
- The light-variants section moved to its own node,
  `core/method/delegation-light-variants.md`.
- The plan of record is `docs/plans/grill-8.3.1-token-efficiency.md`.
- A placement test no longer depends on one platform's tools.
- `graft-audit.py` maps the placed cycle driver to its seed source.

## 8.3.0 — experimental: one implementer per increment, a security pass on trust paths, and fixes from a trajectory audit (2026-11-10)

This version is experimental. The owner decided on 2026-11-10 to close the
round on a branch of its own instead of the main line, so it carries no tag
and no published release. The round started from an audit of two grown
plants' trajectories and went on to change how work is split across workers,
how much reasoning each spawn gets, and how a change to a trust surface is
checked.

### Measured status

Measured on live builds against the previous release, an increment costs
about the same as it did on 8.2.0, and the security results are stronger:
more evasion paths are caught before a change lands. The round set out to
lower the cost per increment, and that target was not reached. Treat this
version as an experiment to learn from, not as the recommended seed.

### The round in brief

- **One implementer per increment.** The default shape gives one implementer
  the whole increment in one warm cache, and a test judged wrong goes
  straight back to the tester.
- **A security pass on trust paths.** A crosscut node can mark itself
  `trust: true` and claim paths. A change under such a path gets one
  `security` pass after the review; its findings go to a tester for RED and
  then to one implementer for GREEN. Graft and grow ask the owner to settle
  any node whose trust marker is left open.
- **Adversarial controls.** For each security contract, RED writes one
  negative control per evasion class and one test per path to a gated
  action, from the `method.security-controls` checklist.
- **Always-loaded method nodes.** Each role names its core method nodes in
  `always_loads:`, and on Claude Code `install.sh` composes them into the
  role's agent file, so the prompt is the same on every spawn and its cache
  holds.
- **Effort per task.** `brief.py` derives each spawn's reasoning effort from
  its role and task kind. Implementing runs at low effort, and at medium only
  for an increment labelled hard; the review, the security pass and the
  findings tester carry the quality.
- **Graft and grow fixes.** A graft keeps the files the plant edited, stops
  calling new seed nodes re-created, rows a new hook file, and offers a fix
  for a stale composed agent that keeps the node.
- **The orchestrator as output style.** On Claude Code the main session gets
  the orchestrator's charter and always-loaded nodes through a project output
  style, because the main session is no subagent.
- **A project-agnostic sweep.** Seed nodes state their evidence without
  naming the plants or hosts it came from.

### What changed, in the order it landed

The trajectories of two plants grown from scratch were audited: one on
Claude Code (seed 8.1.1, 971 worker spawns) and one on Prime Agent (seed
8.2.0, 59 child sessions). This release fixes what both showed.

- **Route hook: subagent hand-backs are no longer routed.** Claude Code
  hands the `UserPromptSubmit` hook a hand-back as the bare
  `<agent-message …>` frame, not under the "Another Claude session sent a
  message:" header the transcript shows. 966 of the Claude Code plant's
  1,210 route injections fell on hand-backs, 940 of them the "task too
  long to route" notice. `NON_HUMAN_MARKERS` gains `<agent-message `
  (SPEC-0003 §6, X171).
- **Specs, ADRs and plans are graph text.** Their readers are agents, so
  they are written in compact instruction language and get no humanizer
  pass and no prose-lint gate. The humanizer keeps the text people read:
  README and documentation, runbooks, delivery summaries, pull-request
  text, commit messages and what the owner is asked to decide. Owner text
  stays verbatim. The owner of the Claude Code plant ruled this on
  2026-10-31 and paid for a rewrite of about 450 files; the seed now
  starts there. `skill.spec-author` and `skill.adr-writer` drop their
  humanizer step and peer edge; `humanizer.scope` and
  `method.prose-posture` state the rule by consumer.
  The close-out librarian's prose-lint step is scoped the same way: in a
  live A/B run on the Prime Agent plant, 8.3.0 still ran prose-lint 21 times
  on graph text because `canonize` and the librarian charter said "every
  prose file" (76 runs on 8.2.0).
- **New work goes to a fresh worker.** Both owners had to correct a
  session that sent new tasks to old, uncached workers. The rule already
  lived in `delegation.continuation`, a node nothing routes at the moment a
  follow-up is sent, and the Prime Agent plant on 8.2.0 still broke it (307
  messages to children against 43 spawns). The kernel §1 now points at it in
  one line, and the Prime Agent overlay states it beside "collect handbacks
  by message". The overlay no longer tells the session to delete finished
  children: their sessions are the trajectory record an audit like this one
  is built from (the owner, 2026-11-02), and no orchestrator followed it (no
  deletion in 43 spawns on the Prime Agent plant).
- **A worker the host cut off is resumed; a finished one is not woken.** On
  Claude Code a new guard, `.claude/resume-hook.py` (PreToolUse on
  `SendMessage`), reads the target worker's transcript when it has been idle
  longer than a subagent's prompt cache lives (five minutes). A last record
  that is the host's API error (usage or rate limit, network or server
  error) means the worker was cut off mid-turn: the resume passes. Any other
  idle worker, one that handed back above all, is refused, because the
  message rewrites its whole context uncached: new work for an old context,
  or a nudge with nothing to resume. A caller with a real small follow-up,
  or a worker stopped with no error record, starts the message
  `continuation: <reason>`. Cache writes were the largest cost line in both
  plants (49% of the Prime Agent plant's spend), and calls after more than
  five idle minutes were most of them: in the Claude Code plant 531 worker
  calls after such a gap rewrote 135M tokens (44% of its cache writes), 94%
  of them on a worker that had finished its turn and was then messaged.
  Replayed over that plant's 405 messages to workers: 194 warm and 10
  host-cut sends pass, 201 are refused, and the refused sends' first calls
  alone rewrote 63M cache tokens.
- **The Prime Agent README names the cache-lifetime setting.** In the Prime
  Agent plant, the 213 calls that followed an idle gap of more than five
  minutes rewrote the whole context each (290K to 400K tokens) and cost about
  $359 of a $900 run. The README now describes `PI_CACHE_RETENTION=long`,
  which should request the one-hour cache, and how to confirm it on a given
  build, since its value is taken from the upstream library and not verified
  here.
- **Workers read a spec by contract.** `spec-lint.py --slice --refs SLUG`
  has existed since 7.30.0, yet the two plants used it 32 and 2 times. Workers
  instead paged through specs of 84K to 961K characters: about 3,200
  grep/sed/offset-read turns by testers, implementers, reviewers and security
  in one plant, whole-spec dumps in the other. The bootstrap block (step 5)
  now names the slicer, and `delegation.step-scope` has briefs name contract
  slugs instead of copying spec text. Over every contract of both plants (524
  on the Prime Agent plant, 427 in the Claude Code plant's three largest
  specs) the slice is a median of 950 to 1,920 characters, against specs of
  84K to 961K characters. In a controlled pair of workers given the same
  two-contract task on a copy of the Prime Agent plant, the 8.3.0 worker
  read 44% fewer cache tokens (84,576 against 149,804) with the same
  answer; one run per arm.
- **Handbacks carry the route as ids.** The graph-session bootstrap asked
  each worker to paste the router's command and output into its report,
  about 1,100 of a hand-back's 9,000 characters, re-read by the caller on
  every later turn. The route now goes in one `graph_route:` handback
  field: task line, loaded ids, skipped ids, widenings with their reason.
  The five brief templates carry the change byte-identical.
- **A hard-to-undo decision cannot skip its devil's advocate.** On a T3
  plan, grill sent every one-way door to `devils-advocate`, but nothing
  checked that it happened, and the Claude Code plant graded most
  hard-to-undo decisions `expensive`, which the press did not cover: four of
  its seven T3 passes ran none. On the Prime Agent plant the press never
  ran, though a decision there is one-way once real data exists. The owner
  decided on 2026-11-03 that `expensive` decisions are pressed too.
  `grill-lint.py` now fails a §6 row graded `one-way` or `expensive` (now or
  after a milestone) that carries no
  verdict: `could-not-refute`, `refuted`, or `waived by owner <date>`, in
  the row or on a plan line naming an ADR the row cites. The grill
  template's §6 gains a `Refutation` column for it. Of the seven plans on
  hand, the check flags the one missed press and passes the six that ran it.
- **Rulings, fix-ups and next steps go to a fresh worker.** On both plants,
  over 90% of what follow-up messages cost went to workers that had already
  handed back, and each such message replayed the worker's whole context to
  carry what was already a full brief. The two paths were a ruling pass sent
  to the spec's author and a fix-up sent to the worker that wrote the code.
  The ruling pass is now a fresh `architect` briefed by path (spec, question
  files, plan §6). A finished worker is continued only for a small change
  while its prompt cache is still warm (5 minutes on both hosts). Replayed
  over the recorded follow-ups, with a fresh worker's measured start-up cost
  in their place, this saves an estimated 17% of the Claude Code plant's
  cache writes and 22% of the Prime Agent plant's cost. One recorded ruling
  pass was replayed live on a clone of the Prime Agent plant at the commit
  before it: a fresh architect briefed by path gave the same verdict on all
  six parts and wrote 70K tokens to the cache where the idle author had
  rewritten 930K, $0.71 against $4.89 at the same token prices (one run, on
  a different host).
- **The plan linter prints the batches.** `grill-lint.py --batches` groups
  each wave's increments into spawns by the batch table, so batch size is
  read, not judged; on the 8.1.1 plant 54 of 85 RED spawns carried a single
  increment. Increments that write one file run one batch after another,
  each a fresh spawn. The test-first protocol no longer pulls the cycle
  rules into every tester's route; the session still loads them, and a
  tester's route is 15% smaller.
- **The orchestrator stops carrying the review and the brief.** A review
  finding goes to a fresh implementer and a fresh light reviewer of the fix
  diff; a testability return goes to a fresh architect. The kernel no longer
  lists `orchestrator` among the workers, and its description says the
  session plays it and never spawns it. `brief.py --out PATH` writes the
  brief to disk and prints a three-line pointer to send as the prompt: on
  Claude Code the composer's output otherwise reached the orchestrator twice
  per spawn, once as output and once as the prompt. The grill-lint press
  check also fails a §11 risk table with no verdict: the Claude Code
  plant pressed the top risk in none of its seven T3 passes. The
  mutation cadence, the gate-failure count and the close-out count each now
  have one home.
- **Handbacks state paths and gate numbers once.** Callers acted on three
  handback parts: `recommended_next`, `gates` and the paths of the work
  done. On the Claude Code plant the report body repeated the gate numbers
  (about 1,000 characters a handback) and the paths. The body now holds the
  verdict, the blockers and the findings to act on, and repeats a gate only
  when it failed. `next_route_evidence` is gone: 99% of its values were
  "not run", and the caller routes the next hop itself.
- **Workers stop echoing what their caller knows; `brief.py` logs the spawn.**
  The owner decided on 2026-11-03 that a handback carries nothing its caller
  already holds. Every composed brief appends one line to
  `docs/graph/plans/spawns.jsonl` (spawn_id, role, task, route, effort,
  emulation), and `brief.py --log` prints the delivery's
  attribution lines. A spawn_id already logged for another role is refused,
  and `--emulated "<reason>"` records a role emulation. The HANDBACK payload now
  starts at `status:`: `produced_by`, `spawn_id`, `route_evidence`, `effort` and
  `harness_override` are gone, and the deliver-time attribution assertion reads
  the log, so a hand-composed brief now shows up as a missing record. Prime
  Agent spawns each child with `name=<spawn_id>` so a reply pairs with its
  spawn the same way a Task result does on Claude Code. SPEC-0005 retires
  HANDBACK_CARRIES_EFFORT_AND_EXPERTISE_GAP and adds HANDBACK_STARTS_AT_STATUS
  and SPAWN_LOG_RECORDS_THE_ATTRIBUTION.
- **Smaller brief blocks.** The owner decided on 2026-11-03 to rewrite the
  blocks every brief carries compactly. The GRAPH DISCIPLINE, COMPANION and
  HANDBACK blocks went from 6,014 to 3,354 bytes per brief with the same seven
  steps and the same fields minus the echoes; SPEC-0003 moves its
  byte-identity baseline to this commit. Each charter's handback section is now
  a two-line pointer in the instruction voice (7,476 to 4,820 bytes across the
  roster).
- **Each close-out fact has one home (ADR-0032).** The owner decided on
  2026-11-03 to keep the session record and stop writing the same account in
  several places. The delivery is written once, as the plant `changelog.md`
  entry, with a pointer line in `grill.md` §15 and in the chat. The record's
  "Open threads" becomes "Paused state", for a live operation stopped
  mid-flight; progress and the next action stay in `grill.md` §15/§14, which a
  session now reads first when it resumes. Owner rules, corrected assumptions,
  harness migration and canonize status stay in the record, which every T2/T3
  unit still opens.
- **The seed's gate costs a third less CPU.** A profile of every step
  found the gate CPU-bound throughout: 5,748 Python runs and hundreds of
  installs, with shell tools costing next to nothing. The runner now gives
  CPU-bound work one token per core. It measures each step's CPU against its
  wall time into a cache outside the seed, and it starts the longest steps
  first. The install-heavy suites build each base install once and copy it.
  Cases that share a setup are folded together, and three suites stopped
  copying git-ignored files into their seed copies. Every changed case was
  first seen failing against a planted bug. `install.sh` starts its Python
  with `-S` and places files without a `dirname` subshell. All of a run's
  temporary files sit under one `*.noindex` directory, which Spotlight skips.
  On an M2 the full gate went from about 230 s of wall time and 1,280 CPU-s
  to 157 s and 855 CPU-s.
- **A graft catches the plan defects it introduces (`graft.gate.plans`).**
  `tools/graft-run.py` now runs the plant's `grill-lint.py` and
  `spec-lint.py` before the upgrade and again after it, and blocks on each
  defect that only the upgrade raised. In a live implementation run, this
  release's own press rule failed the grafted plant's existing plan: three
  unpressed `expensive` decisions and the top risk. The first work session met
  that failure at its gate and ran a planning press partway through
  implementation. On the same plant the graft now names those four items, so
  they go to the owner as numbered decisions before work starts.
- **Every session loads less.** An audit of each recurring instruction
  surface against both plants' trajectories cut what no agent acted on or what
  a tool now enforces. The kernel is 7,049 bytes (was 8,062): the role
  paragraph, the manual block-embedding instruction `brief.py` replaced and a
  map the FIRST MOVE already gives are gone; §4, the fresh-worker and
  no-orchestrator clauses and every lint-pinned anchor stay. The Prime Agent
  overlay is 3,332 bytes (was 5,182): its restatement of the kernel, a
  close-out section `skill.toolcraft` and `method.stewardship-posture` own,
  and the unused `goal`/heartbeat lines are gone. Every-session load is now
  24,207 bytes on Claude Code (8.2.0: 25,791) and 18,466 on Prime Agent
  (21,799).
- **`grill-planner` folds into `protocol.grill`.** Every rule the skill
  stated already had a home: append-only (kernel §3.3), stable section
  numbers and `[verify]` (grill-lint), increment shape and the press
  (`grill.increment-shape`, `grill.press`), the row discipline (the
  template). Only its consistency audit was its own, and that is now
  `grill.audit` in the protocol. Planning loads one node where it loaded two,
  and every session's always-loaded skill list is 454 bytes shorter. On the
  next graft, `install.sh --check` names a plant's copy RETIRED and graft
  migration (d) deletes it.
- **The release sweep for donor tokens fails closed.** A devil's-advocate
  press of the 8.2.0 plan's top risk, a project-identifying token reaching a
  seed file, returned `refuted`. Without the steward's local forbid list the
  gate step printed SKIPPED, exited 0 and was reported as PASS, so a
  checkout without the list checked nothing; file names were never scanned;
  and the release's "git status is empty" step invited committing local
  archives. `prepare-release.py` now refuses without the list and sweeps
  tracked and untracked-not-ignored files and their path names before it
  stages anything. The gate runner reports a skipped step as SKIP and counts
  it apart. The release procedure stages paths by name and keeps local
  evidence in `.git/info/exclude`.
- **A change to a trust surface takes one security pass
  (`test-first.security-path`).** A `crosscut` node may carry `trust: true`
  and claim paths, by its `repo:` or a file pattern in `load_when`, as the
  router's path tier reads them; `graph-lint.py --trust-claims PATH...` names
  the claims. When an increment writes under such a path, or §9 labels one of
  its contracts `security`, the session spawns `security` once after the
  reviewer, whatever the reviewer rated. The brief `brief.py --role security`
  composes carries the SECURITY PATH block byte for byte: a second path around
  a disabled action, a static rule evaded by alias, helper, factory,
  string-built name or comment, an unpinned value where one value is allowed,
  and line terminators other than `\n`. Every reviewer finding on the covered
  files goes with it. Its findings go to one fixer and one light re-check by
  `security`: one round, no loop. SPEC-0005 adds
  TRUST_PATH_TAKES_THE_SECURITY_PASS.
- **Graft and grow settle the trust marker.** `graph-lint.py
  --trust-unsettled` lists each crosscut node with no `trust:` field and each
  `trust: true` crosscut that claims no path, and the plain lint warns on the
  second. `tools/graft-run.py` prints them as judgment items before the gate
  table; the graft's Phase 8 entry and grow's delivery name each one left open
  and put it to the owner as a numbered decision. SPEC-0005 adds
  TRUST_MARKER_IS_SETTLED.
- **A repository nested in the plant claims its directory.** A subsystem
  whose `repo:` names a git directory inside the plant was never entered by a
  path: in a live run the app's one subsystem node, which owned its change
  flow, loaded only by lexical luck. `source_paths.repo_claim` now reads a
  nested repository as a folder, in the router and in `anchors` alike; the
  plant root still claims nothing. SPEC-0007's X459 arm and SPEC-0002
  GRAPH_ROUTE_NAMED_PATH_LOADS_ITS_OWNER follow. The other two routing defects
  that run found, a long-task notice a composed brief dropped and a library
  pin read as a path, live in brief machinery this release does not carry.
- **A test judged wrong goes straight to the tester.** A failing test judged
  wrong now goes to a fresh `tester` with the failure and the reason, ahead of
  any implementer fix round, because only a fix to the test makes it right
  (`delegation.green-self-test`).
- **One implementer builds the whole increment.** The cheapest measured run
  had one implementer build a whole increment in one warm cache.
  `protocol.test-first`'s GREEN now says the implementer keeps its context
  warm for the whole increment: a fresh worker taking over mid-increment re-reads
  the same code and writes it to the cache again, and a cache write costs about
  40 cache reads.
- **Security contracts carry adversarial RED controls.** In an A/B of four
  implementer runs on a static-rule contract, all four passed the spec's four
  planted controls, and all four rules were evadable by an import alias, a
  helper or factory call, a string-built class name, and the allowed shape
  inside a comment. In earlier runs a disabled action stayed reachable by
  paths no test covered. The SECURITY PATH block is now its own node,
  `method.security-controls`, the one checklist: for each security contract,
  RED writes one negative control per evasion class (or "n/a: <why>") and one
  test per path to a gated action's effect, found from the effect's callers. `brief.py --role tester
  --security-path` carries it to RED, and the security pass confirms the
  controls. The tester charter and `skill.spec-author` point to it. SPEC-0005
  adds SECURITY_CONTRACTS_CARRY_ADVERSARIAL_RED_CONTROLS.
- **Each role always loads its core method nodes.** In the cheapest measured
  run no worker loaded a single `method.*` node: the router's path tier
  returned only the code's owner, and no charter required one. Each charter
  now names its core nodes in `always_loads:`, a key apart from `requires:`
  so no route changes (the implementer: engineering,
  design and contract posture, minimum-sufficient work, holistic editing and
  the security controls; every role's list is in the agents reference). On
  Claude Code `install.sh` composes `.claude/agents/<role>.md` as the charter
  followed by each node's body under `## Always loaded: <id>`, frontmatter
  stripped, in a fixed order, so the role's system prompt is the same on every
  spawn and its cache holds. The nodes stay the only home: the composed file is
  generated: growth-audit and graft-run accept a composed file that begins
  with its charter, and `install.sh claude-code --check` names one whose
  composition drifted. Other
  hosts place the charter as before. SPEC-0005 adds
  ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES.
- **A graft no longer calls a new seed node re-created.** Grafting a plant on
  8.2.0 onto this release, `graft.gate.recreated-nodes` named three nodes the
  seed added since the base as re-created deletions and blocked the gate.
  `tools/graft-run.py` now leaves out each node the ledger classes SEED-NEW.
  SPEC-0001 adds GRAFT_RUN_RECREATED_LEAVES_OUT_SEED_NEW.
- **A graft keeps the files the plant edited.** The same graft replaced
  `method/tiers.md`, which both the plant and the seed had changed, and the
  plant's legal corpus index, losing 16 plant rows, while the customization
  and rootstock rows passed. `install.sh --keep-diverged` now leaves as the
  plant's each file `tools/graft-ledger.py` classes KEEP-PLANT or MERGE;
  `graft-run.py` installs that way, and its `graft.gate.kept-deltas` row
  blocks on a replaced file, naming its backup, and on a MERGE that lacks a
  line the seed added. SPEC-0001 adds INSTALL_KEEPS_DIVERGED_MACHINERY.
- **A STALE composed agent has a remedy that keeps the node.** When a
  steward restored a kept or merged always-loaded node, `--check` called the
  composed agent STALE and told them to re-run the install, which
  fast-forwarded the node again. `install.sh claude-code --recompose-agents`
  rewrites `.claude/agents/` from the nodes on disk and nothing else; the
  STALE line and graft Phase 7 name it. SPEC-0005 adds
  AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK.
- **The graft ledger rows a new hook file.** `.claude/resume-hook.py`, new in
  this release, got no ledger row in a plant that runs Claude Code, so the
  steward's table missed it. `tools/graft-ledger.py` now rows an adapter file
  the plant lacks as SEED-NEW when the plant carries the directory it goes
  into.
- **Growth puts an unsettled trust marker to the owner.** A crosscut a
  grower authored with no `trust:` stayed silent: plain graph-lint and
  growth-audit do not name it. `grow.gate.disclosure` now runs
  `graph-lint.py --trust-unsettled` as graft-run already does.
- **Graft and grow point at the new Claude Code machinery.** graft.md's
  projection-drift check said to `diff` each agent against its charter, which
  reports all 13 composed agents as drift; it now runs
  `install.sh claude-code --check`. graft.md, grow.md, INSTALL.md and the
  Claude Code README each point, in a line, at the `always_loads:`
  composition, the spawn log (`docs/graph/plans/spawns.jsonl`) and the resume
  hook where a steward or grower acts on them; seed-lint holds the pointers.
- **The reviewer names an overclaim.** A comment, label, doc string or test
  name that claims more than the code enforces is a finding on the
  reviewer's checklist (`reviewer.checklist`, Maintainability).
- **A handback files its evidence by kind.** `gates:` in the handback
  payload splits into compiled, executed (command and pass/fail counts),
  statically inspected, device-tested and deferred, so a green gate reads
  as what it ran. `brief.py` carries the block; test-brief holds the kinds.
- **A gated action's paths include every channel and state change.** The
  SECURITY PATH block counts every input channel (pointer, keyboard,
  assistive technology) and every state change between enabling and effect
  (resize, recreation) as a path that needs its own test.
- **The Claude Code main session plays the orchestrator.** The main session
  is no subagent, so `.claude/agents/00-orchestrator.md` and its
  `always_loads:` never reached it: in a live A/B run the session spawned five
  ruling passes where the charter's nodes allow one (about $4.10 of $31.94).
  `install.sh claude-code` now places the orchestrator's composition as the
  project output style `.claude/output-styles/orchestrator.md`, and
  `settings.json` selects it. An output style with `keep-coding-instructions:
  true` adds to Claude Code's own prompt and CLAUDE.md still loads, where the
  `agent` setting or `--agent` would replace the default prompt. `--check`
  names a drifted style and `--recompose-agents` rewrites it. A `claude -p`
  probe in a fresh plant quoted the charter's second sentence and an
  always-loaded heading, and quoted neither with the setting removed. Every
  Claude Code session now loads 69,117 bytes, recorded in `EAGER_EXEMPTIONS`.
  SPEC-0005 adds MAIN_SESSION_PLAYS_THE_ORCHESTRATOR.
- **Review findings on a trust path are fixed in the security pass.** In
  the same run a reviewer's trust-path findings went to their own RED and
  GREEN round while the security pass over those files was still owed:
  about $4.40, of which an estimated $2.50 bought a second round on the same
  surface. `protocol.test-first` now holds those findings for the security
  pass, whose one implementer fixes them with its own; when the RED predates
  the security path, the security spawn writes the missing controls.
- **A worker's route leaves out its own prompt and names missing
  expertise.** In the same run the implementer's task line, "make the
  increment tests pass (GREEN)", routed its own charter and holistic editing,
  both already in its system prompt, and no expertise node; it loaded its
  stack's expertise at call 143, after the code was written.
  `graph-lint.py --plan TASK --role R` now leaves out R's charter and its
  `always_loads:`, the bootstrap block's step 1 passes `--role` (the six brief
  templates carry it byte-identical), and `brief.py` tells the caller when the
  task line routes no `expertise.*` or `subsystem.*` node. SPEC-0005 adds
  PLAN_ROLE_LEAVES_OUT_THE_ROLES_OWN_PROMPT and
  BRIEF_WARNS_ON_A_ROUTE_WITHOUT_EXPERTISE.
- **The reviewer runs no build.** In the same run the reviewer built a
  simulation project and ran the full build itself; a ten-minute build
  let its prompt cache expire, and the rewrite cost $0.91 of the review's
  $4.13. The reviewer charter now reviews the diff and the gate evidence the
  builder reports, names a doubted gate as a finding with the run to make, and
  probes a bypass by its callers or in a scratch script. SPEC-0005 adds
  REVIEWER_RUNS_NO_BUILD.
- **`brief.py --charter` is for Prime Agent.** In the same run every brief
  repeated the charter the Claude Code agent type already loads, about 2,300
  tokens a worker. `brief.py` now refuses `--charter` in a plant whose
  `.claude/agents/` carries the roles and that has no `.prime/agent/`.
  SPEC-0005 adds CHARTER_FLAG_ONLY_FOR_PRIME_AGENT.
- **The bound hook reads a heredoc body as data.** In the same run
  `.claude/bound-hook.py` refused a command that wrote a brief through a
  heredoc, because a line of the brief began with "make". The hook now blanks
  each heredoc body before it looks for commands, and still checks the
  command line that opens the heredoc and every command after it
  (`tests/test-bound-hook.sh`, three cases, seen red first).
- **Each role composes only what it needs.** A composed agent carried
  whole nodes, so the implementer's system prompt cost about 16K tokens on
  each of about 180 calls an increment (about $1.60 an increment across the
  roles). The composition now drops each node's Neighbours section and any
  section marked `<!-- reference-only -->` (holistic editing's reference
  list), and an `always_loads:` entry `<id>#<n>,<n>` composes only those
  numbered sections. The implementer keeps engineering posture §1, 2, 4, 9
  and 12 (specs, tests, minimum context, integration, side effects) and design
  posture §2, 5, 6, 7, 10 and 11, and drops engineering §3, 8, 10 and 11
  (choosing late, structure's rent, the next maintainer, boring production
  path) and design §1, 3, 4 and 9 (smallest structure, cohesion, stable
  contracts, seams). The tester keeps the same engineering sections. Contract
  posture, minimum-sufficient work, holistic editing and the security
  controls stay whole, and every other role keeps whole nodes without their
  Neighbours. The implementer goes from 65,798 to 54,891 bytes (about 16.4K to
  13.7K tokens), the tester from 47,378 to 41,299, and the others shrink by
  2 to 5%. The Claude Code every-session load is 67,148 bytes. SPEC-0005 adds
  ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS.
- **A trust-path review names the security pass.** In a live run an
  increment's diff touched eight files its trust crosscut claims, and the
  session never spawned `security`: nothing mechanical said the pass was owed.
  `brief.py --role reviewer` now checks the changed files (uncommitted, in the
  plant and each repository under it) and the files the task part names with
  `graph-lint.py --trust-claims`, prints `SECURITY PASS REQUIRED after this
  review: <files>`, and logs them; `brief.py --log` exits 1 with a BLOCK line
  until a `security` spawn follows that review. SPEC-0005 adds
  REVIEW_BRIEF_NAMES_THE_SECURITY_PASS (X503).
- **Each spawn's effort follows its role and task kind.** The owner decided
  on 2026-11-09 that effort varies within a role by the kind and size of the
  task, pending measurement in the next A/B arm. `delegation.effort` holds a
  role and task kind table (an implementer's increment by its label, a fix
  set medium, a mechanical edit low; a tester's RED by label, a security or
  stateful RED high, one amended test low; a reviewer's first review medium,
  high on a trust surface, a re-check low; an architect's contract high, a
  ruling medium, wording low; the close-out librarian low; a product ruling
  low). `brief.py --kind KIND [--label LABEL]` derives the spawn's effort from
  it, prints `effort: <value> (<reason>)` and logs it, and the orchestrator
  passes it on every spawn: Claude Code takes it as the Agent tool's `effort`
  (v2.1.292+), Prime Agent as `thinking=`, which it already read from the
  brief. Agent frontmatter keeps its `effort:` as the role's default. The
  Claude Code every-session load is 67,131 bytes. SPEC-0005 adds
  BRIEF_DERIVES_THE_SPAWN_EFFORT (X502).
- **The implementer's effort is capped at medium, and a review-fix set runs
  at low.** The owner allowed the cap on 2026-11-09 if medium proved good
  enough. Replays measured a new flow's GREEN at 3/5 on low, 4/5 on medium and
  5/5 on high for 50% more cost, and a review-fix set at 4/5 on low ($1.19),
  4/5 on medium ($2.14) and 5/5 on high ($2.99). The implementer rows of
  `delegation.effort` become: an increment by its label but at most medium, a
  new flow and a trust-surface change medium, a fix set and a mechanical edit
  low. `brief.py` prints `capped at medium` when the cap applies; the other
  roles are unchanged.
- **A whole-increment GREEN defaults to low implementer effort; a hard
  increment runs at medium.** A delta replay of a whole increment with the
  implementer at low effort cost $8.17 against $12.68 at medium and graded
  17/24 against 14/24 by the same blind grader, while a single feature built
  alone dropped at low (3/5 against 4/5). The implementer's `increment` row
  of `delegation.effort` becomes low by default and medium when the hardest
  label is medium-hard or hard, still never above medium; flow and trust stay
  medium, fix and mechanical low (SPEC-0005, X502).
- **The implementer composes design posture whole again.** With design
  §1, 3, 4 and 9 (smallest structure, cohesion and coupling, stable contracts,
  variation at a seam) left out, the next run's implementer put every draft
  and send call into one shell-wide state holder and was graded down on
  architecture. The owner approved restoring them on 2026-11-09; the other
  section trims stand. The composed implementer is 58,769 bytes, and 59,273
  with the design note below.
- **The implementer writes a design note before coding a new flow.** For a
  new flow or a stateful contract it first names which component owns each
  piece of state (domain or authority, coordination or flow, presentation)
  and every transition (inputs and external events, rejection or failure,
  restart of the state holder, environment change) with its observable
  result, then codes to it; the reviewer checks the code against the note.
  Owner-approved on 2026-11-09 after a live run's architecture was graded
  down. SPEC-0005 adds IMPLEMENTER_WRITES_A_DESIGN_NOTE.
- **A test holds its evidence.** `skill.test-first`'s Test shape gains one
  rule: each path to an effect is tested, not one entry point; an assertion
  fails when its evidence is missing; assertions target the component under
  test; stateful behaviour is tested again after rebuilding the component
  that holds the state. Owner-approved on 2026-11-09. SPEC-0005 adds
  RED_TEST_HOLDS_ITS_EVIDENCE.
- **The reviewer checks domain and state, and platform correctness.** Its
  checklist gains Domain & state (one owner per piece of state, checked
  against the implementer's design note; every input, rejection and restart
  of the state holder with a defined result; stale or replayed actions
  rejected; the same behaviour for a fresh observer) and Platform correctness
  (lifecycle, concurrency and accessibility as the plant's expertise nodes
  define them). Its security section points at `method.security-controls` and
  the security pass that follows the review, and `security` leaves the
  reviewer's `delegates_to`. Owner-approved on 2026-11-09. SPEC-0005 adds
  REVIEWER_CHECKS_STATE_AND_PLATFORM.
- **A fix on a trust surface runs at low.** A measured run gave its
  follow-up and fix-round implementers medium effort because they touched a
  trust surface. Where several task kinds fit, `fix`, `mechanical` and
  `amend` now win over `trust` and `red-trust`, and `brief.py --kind
  trust,fix` reads low; a trust-surface GREEN stays medium (SPEC-0005, X502).
- **RED for a security pass's findings runs at medium.** A measured run's
  tester for those findings ran at high, since `--security-path` forced it.
  The tester gains a `findings` kind at medium that starts from the probe and
  control files the security pass wrote; `security` and a tester's RED of a
  security contract before GREEN stay high (SPEC-0005, X502).
- **A security pass's findings go to a tester, then an implementer.**
  `test-first.security-path` sent them to one implementer, which
  `delegation.green-self-test` keeps off test files. The route is now one
  tester writing their RED from the pass's probe and control files (medium),
  one implementer greening them (low), and the light `security` re-check.
  The security charter leaves its probe files in the tree and the tester
  charter starts from them (SPEC-0005, TRUST_PATH_TAKES_THE_SECURITY_PASS).
- **One low tester spawn after a ruling pass.** A measured run spent two
  tester spawns and medium effort around one ruling pass. A test change that
  follows a ruling is a tester `amend` (low); after the pass, one tester spawn
  carries all of its test amendments and the test questions held while it
  ran, and the implementer's follow-up is a `fix` (low)
  (`delegation.ruling-amendment`, SPEC-0005).
- **Implementing runs at low effort.** The owner decided on 2026-11-10 that
  every implementer kind (`flow`, `trust`, `fix`, `mechanical`) runs at low,
  and an `increment` at low unless its hardest label is hard, which runs at
  medium; the cap stays medium. The review, the high-effort security pass and
  the findings tester are the quality net for low-effort implementation
  (SPEC-0005, X502).

## 8.2.0 — a harvest folded back into the seed (2026-10-14)

This release comes from a harvest: what grown plants learned, made generic
and folded back into the seed. The seed now needs Python 3.14 and says so at
install time. Graft and grow commit the plant before they write. A team can
keep its own `AGENTS.md`. Generic skill pages reach a plant when its work
needs them, and every agent runs its own route. The corpora gain library,
tool, skill and legal pages. Project names that earlier records carried are
recast generically; the disclosure is below.

### Python 3.14

- The seed's minimum Python is 3.14, and SPEC-0005 §5 is the one home of
  that figure. Every script the installer places and every hook it wires
  runs on it.
- `install.sh` runs on `python3` when it is at 3.14 or newer, else on the
  first `python3.<n>` at or above it on `PATH`, and writes that name into
  every hook command, the Prime Agent extensions included. With none on
  `PATH` it refuses before writing anything, with the fix in one line. When
  `python3` itself is older, a NEXT STEP says so, because agent sessions run
  the graph tools as `python3 docs/graph/<tool>.py`.
- `install.sh --check` runs each wired hook on the interpreter the hook
  names. The CI gate runs on Python 3.14, and `tests/test-tool-help.sh`
  holds the installer's `PYTHON_FLOOR`, the spec line and the CI version
  equal.

### The installer

- A run that made backups ends with a BACKUPS block: every installer backup
  in the plant, one line per date with its count, and a reminder to stage
  by explicit path, never with `git add -A` or `git add .`.
- When the plant is its own Git repository and ignores `.cypress/seed.json`,
  the installer prints the `.gitignore` lines that keep the stamp and the
  coverage record tracked. It never edits `.gitignore`.
- A stamp key an earlier seed wrote and this one no longer reads is named
  and kept.
- `--kernel-mode compose` keeps a team's own `AGENTS.md` canonical: the
  installer never writes it, and `CLAUDE.md` imports it on its first line
  and carries the kernel after it. The cost, stated on every run: a host
  that reads only `AGENTS.md` (opencode, Prime Agent, Codex, Copilot) never
  sees the kernel. The mode is recorded in the stamp as `kernel_mode`;
  `--kernel-mode replace`, the default, returns to one shared kernel body.
  The installer refuses compose before writing when `AGENTS.md` is missing,
  a symbolic link, or a body the seed wrote. `graft-audit.py` reads a
  compose-mode plant.
- A crashed router is one line in the session, `No route: graph-lint.py
  exit <status>: <its last stderr line>`, and the prompt still goes through
  (SPEC-0003).
- `--expertise skill-corpus/<name>` places a generic skill page as the
  routable node `docs/graph/skills/<name>.md`. Every skill-corpus page now
  carries node frontmatter, and the installer refuses a page without it by
  name.
- A placed corpus page needs no row in the plant's `index.md`: the plant's
  `graph-lint.py` reads `origin: corpus@<version>` as an entry point
  (SPEC-0001 PLACED_CORPUS_PAGE_IS_REACHABLE).
- The matcher proposes the Microsoft Graph platform page for the Graph SDK
  packages.

### Graft, grow and harvest

- Graft makes the baseline commit itself before its first write, per the
  plant's version-control shape: one commit of the tree as found in the
  plant's own repository, staged by explicit path, or a `.gitignore` and
  `git init` where the plant has no repository of its own. It commits a
  checkpoint after a ratified flag flip, after the apply, after each remedy
  that re-runs the installer and at the end, and records each commit.
  Nested repositories stay read-only. It never fetches, switches or pushes.
- Graft lists the backups by date for the owner's decision on which to
  keep, offers compose mode to a plant that keeps its own hub, and records
  the owner's own words for a plant fact beside the value.
- Graft and grow read what the plant needs (its recurring procedures, the
  tools and services it drives) as well as what its manifests name, and
  propose the corpus page that serves each need with the path that shows
  it.
- `graft.gate.routes` records a plant's own adversarial routing baseline
  with `agent-lint.py --eval --record-baseline` at the graft that brings
  the routing corpus or changes the roster, and gates the plant on it. The
  seed's roster keeps its budget.
- Grow commits a baseline before its first write and a checkpoint at the
  close of every phase that wrote, and `grow.gate.write-scope` reads each
  phase against the commit that opened it. A corrections record takes what
  authors find after the evidence ledgers freeze, and outranks them. An
  owner-stated fact no file witnesses is recorded once, labelled, with the
  owner's words.
- Harvest's check that a plant was left untouched compares content hashes
  of dirty, untracked and read ignored files, so a write to a file that was
  already dirty is caught. A harvest that re-reads a plant it already read
  takes a fast path, and its agnosticism check takes `--forbid-file`.

### Doctrine

- Two new delegation leaves: `delegation-wave-integrity.md` (each worker's
  write set in a table, a wave baseline, output that survives an
  interrupted spawn) and `delegation-continuation.md` (when to resume an
  agent that already handed back, and when to brief a fresh one).
- Every worker runs its own route. Architect, product, devil's advocate,
  UI/UX designer and legal gain Bash, which their charters limit to lookup
  and measurement; legal's shell never reaches the network. A worker brief
  no longer carries a closure the caller routed.
- The graph-session bootstrap gains two steps: check the route against the
  files about to be touched, and leave shared git state alone.
- In an operations or verification pass, the tester lists each bug it
  finds, root-caused, and the fix waits for the owner's go-ahead. Outside
  such a pass the default stands.
- A project's own authorization levels and the seed's tiers are two axes;
  the stricter wins, and neither is translated into the other.
- Decision points offer numbered options with a recommendation. A spec's
  failing tests are planned as one wave, with mutation testing batched at
  the end.
- The release, secrets, contract, host-parity, version-control, design,
  incident and stewardship postures take the rollback, backup, credential,
  contract, reconcile and diagnosis rules plants had written for
  themselves.
- `skill.library-wiki` now holds the rule for which dependencies get a
  full page when adopting a project, and files a staged research-scout
  draft at close-out. The templates gain setup sharing in a spec's §10,
  rollback per unit, and a record of declined tool candidates.

### Corpora

- Library corpus: 27 new pages and 16 rewritten whole; seed claims the
  review found wrong were corrected against upstream sources. A page for a
  library in preview, or whose next major is a release candidate, says so.
- Tool corpus: 11 new pages and 9 integrated. The seed-data page says a
  demo password lives on disk only, in a file no model reads.
- Skill corpus: new generic and stack-keyed pages. `discardme` is now
  `change-review-report`: the report a reviewer accepts or rejects a
  substantial change from without reading the diff.
- Legal corpus: one new EU regulation page, and four more GDPR provisions
  from the publisher's current text.

### Tools and checks

- `source-index.py` answers `incomplete` with a named record where it used
  to give an empty answer or refuse: `language-not-read` for an input in a
  language it does not read, `reached-over-http` for a test that reaches
  the code only through a URL, and `repository-unnamed` for a work tree
  nested in the plant, while the rest of the moved list is answered.
- `session-metrics.py --all` names on stderr why it found no entry.
- `spec-lint.py` reports a contract slug that only a comment carries as a
  WARN, never as coverage, under a ratchet that may only fall
  (`--comment-only-budget`).
- `graft-audit.py --record` reads any heading that names a graft, in any
  case or position. An entry whose lists name no file fails; a graft that
  merged and kept nothing writes `- none`.
- `agnosticism-lint.py` takes `--forbid-file` (with `!allow` lines),
  `--optional-forbid-file`, `--tracked` and `--terms-only`. A new gate step
  lints every tracked file against the steward's local, gitignored
  `.cypress/forbid.txt`, and prints SKIPPED where that file is absent.
- The gate has 52 steps (`python3 tools/gate-registry.py --summary`).

### Upgrade notes

- **Install Python 3.14 first.** The installer finds `python3.14` and writes
  it into every hook; with no Python at 3.14 or newer on `PATH` it refuses
  before writing. Put a `python3` at 3.14 first on `PATH` for agent
  sessions as well.
- **Graft commits.** The next graft makes a baseline commit of the plant's
  own repository before it writes, then checkpoint commits. It names each
  untracked path and stages none you have not admitted.
- **Keep the stamp tracked.** If the installer prints `.gitignore` lines for
  `.cypress/`, put them in place of a rule that ignores the directory.
- **Decide on backups.** The BACKUPS block and graft list them by date;
  which to keep is your call.
- **Plant agents gain Bash.** A plant-authored agent without a shell is
  given one at the next graft, in a proposal you ratify.
- **Record the routing baseline.** A plant with its own specialists records
  its adversarial baseline at the next graft.
- **Spec coverage may drop.** A plant test that names a contract only in a
  comment no longer covers it; name the contract in the test's code.
- **Steward checkout.** The gate reads the local `.cypress/forbid.txt`; a
  release waits for that step to read PASS in the checkout that holds it.
- New rules in the protocols, method nodes, agents and templates reach an
  existing plant through graft.

### Identifying tokens recast (ADR-0031)

[ADR-0031](docs/decisions/adr-0031-donor-tokens-recast-generically.md)
amends ADR-0011: a token that identifies a project the seed was harvested
from is recast as a generic reference that keeps every fact, an ADR body
included. Under it, these records were edited to remove project names:

- `docs/plans/grill-8.1.0-source-index.md`
- `docs/plans/grill-8.1.2-tool-surfacing.md`
- `docs/decisions/adr-0029-source-index-is-derived-scratch.md`
- `docs/specs/SPEC-0007-source-index.md`
- the 8.1.2 entry of `CHANGELOG.md`
- `.github/RELEASE_NOTES.md`
- `tests/graph-routes.golden.tsv`
- `tests/test-install-adoption.sh`

The original text remains at the prior tags and in the repository's
history. History was not rewritten, no tag was moved, and the published
tags and Releases keep the original text.

### Harvest record

- Harvested: library, tool, skill and legal corpus pages; doctrine and
  template rules across the protocols, method nodes, skills and agents;
  installer and tool fixes for defects plants reported.
- Generalized: every plant name, domain, path, credential, host and port,
  every stack fingerprint and identifying count, every plant version and
  every security fact stripped; documented version facts about a library
  kept with their subject.
- Rejected: plant-specific procedures and configuration; rules the seed
  already owned.

### Seed integrity gate

- G1: PASS
- G2: PASS
- G3: PASS
- G4: PASS
- G5: PASS for every plant the round read but one, which changed by its own
  work during the round
- G6: PASS
- G7: PASS
- G8: PASS
- G9: PASS
- G10: PASS
- G11: PASS
- Version bump: 8.1.2 → 8.2.0

### Known limits

- Two reported defects wait on the owner: routing of task lines written in
  a language other than English, not yet reproduced, and the absolute link
  targets `--symlink` writes, which break when a project moves.
- A hook cannot tell which agent issued a shell command, so the lookup-only
  limit on the new Bash grants is charter text, not a mechanical guard.

## 8.1.2 — a plant is ready to go from the get-go (2026-10-09)

After an install, a graft or a grow, the source index is already built, and
the owner reads in one short report what is set up and what still needs a
fix. Nothing is left to do by hand that the report does not name. A session
finds the tool through a seed skill, the kernel names it, and a question
about a file the plant owns loads that skill beside the node that owns the
file.

### The build report

- `install.sh` runs `python3 docs/graph/source-index.py build` as its last
  step, on every install that places files and so on every graft, and prints
  the report under `source index build (advice, never a failure of the
  install; ...)`. The build runs in isolated mode (`-I -B`) with stdin
  closed and a 120-second bound. An install never fails on it: when the
  build does not finish, one line says so and gives the command to run by
  hand.
- `tools/growth-audit.py` prints the same report after its verdicts, at
  every grow and graft. It is advice, never a verdict, and never sets the
  exit code; `--json` appends it as `{"source_index_report": [...]}`.
  `graft-run.py` keeps both copies, in `install.log` and `coverage.txt`.
- The report holds the cache line, the counts and the build time, then one
  record per setup gap, each with a `fix:` line under it: a `repo:` value
  that names nothing on disk (`repo-unresolved`), a Git repository inside
  the plant that no node names (`repository-unnamed`, new), a missing or
  empty test declaration (`no-test-declaration`, `no-test-files`), and the
  rest. Hints name files that look like tests but sit outside `TEST_GLOBS`,
  files in the test class that do not look like tests, and patterns in
  `docs/graph/source-index.json` that match no file
  (`config-pattern-unmatched`, with its own fix line).
- The cache bound, `CACHE_MAX_BYTES`, rises from 64 MiB to 196 MiB.

### Finding the tool

- A new seed skill, `skill.source-index` (`skills/source-index/SKILL.md`),
  is placed and projected like every seed skill. It sends the four
  questions (what depends on a file, which tests a change reaches, which
  pages cite a file, where a name is defined) to the tool, says how to act
  on the build report, and states the limit: an answer is a recommendation,
  and a file missing from it is never proof that the file is unaffected
  ([ADR-0030](docs/decisions/adr-0030-a-seed-tool-is-surfaced-by-a-seed-skill.md)).
  The seed now ships 16 skills; the Codex config example registers the new
  one, and the always-loaded surface on Claude Code grows to 25 800 bytes.
- The kernel's "Where to look next" gains one line for code questions:
  `python3 docs/graph/source-index.py --help` and `skill.source-index`.
  The owner raised `KERNEL_BUDGET` from 8 000 to 8 200 bytes for it.
- verify, canonize, grow and graft list the skill as a peer.

### The router

- When a task names a file that a plant node owns and also holds a trigger
  phrase of a seed skill, the router loads that skill beside the owning
  node, at most two skills (`PATH_TIER_SKILL_CAP`); a task that holds the
  phrases of more loads the node alone. Only skills the seed ships are
  added this way (SPEC-0002, ADR-0026 "Amendment, 8.1.2").
- A file path or a code name inside a trigger phrase no longer breaks it.
  A path stands in for the phrase's word `file` and a code name
  (`save_order`, `saveOrder`) for `name`, so "what breaks if I change
  src/app.py" holds `what breaks if I change this file`. An ordinary word
  still breaks a phrase.

### Graft and build output

- A graft now names an outdated seed page left in a plant (a file under
  `protocols/` or `method/` that the seed no longer ships, such as
  `protocols/toolcraft.md`) as RETIRED, and ties the graph-lint errors it
  causes to that page. It deletes nothing: the steward removes the page by
  name (migration (d)). A test graft on a copy of a grown plant found the
  case.
- The build report's `Incomplete:` line stops at the row limit and ends
  with `and N more`; `--all` and `--json` show every row.
- Memory was measured near the 196 MiB cache bound: about 100,000 files,
  where a query needs about 1.3 GB.

### CI on macOS

- `tests/test-source-index.sh` checks how `repo:` values with different
  letter case are read only on a file system where case matters. It probes
  first and, on the macOS runner's case-insensitive disk, skips those two
  checks with a printed reason instead of failing.

## 8.1.1 — the gate checkout fetches full history (2026-10-07)

The CI gate cloned the seed without history or tags, so two tests that
read the v7.36.0 engine failed on GitHub since 7.37.0. The gate now
fetches the full history, and seed-lint requires it.

### Gate checkout

- `.github/workflows/gate.yml` fetches full history (`fetch-depth: 0`) on
  checkout, so gate tests can read git history and tags, such as
  `git show v7.36.0:...`.
- `tests/seed-lint.py` requires the full-history checkout, with
  `tests/test-seed-lint.sh` as its RED/GREEN test.

## 8.1.0 — the source index: what a change reaches, read from the code (2026-10-07)

A plant can now ask which code depends on a set of files, which tests a
change reaches, which graph pages cite a file, and where a name is defined,
and get the answer from the code without a model. The tool is
`docs/graph/source-index.py`. Verify, canonize, grow and adopt-existing each
call it once, at the step that needs it. It recommends; verify and tiering
still decide what runs and how much process a change gets.

A node's `repo:` value now decides what it claims on disk, the same way
everywhere the graph reads it. A folder or a file, named with or without a
trailing slash, claims the paths under it; a repository or the plant root
claims nothing. A plant that holds a `repo:` value naming a folder or file
without a slash, such as `src/` or a bare folder name, starts routing on
it after its next graft. A value that names nothing on disk is read as
before, and `anchors` now says so with a `repo-unresolved` note asking the
owner to correct it. The node template's comment states the rule: one
plant-relative path.

### Source index

- `tools/source-index.py` is placed at `docs/graph/source-index.py`. One
  reverse walk over file-to-file links answers three queries: `impact`, the
  code that depends on the inputs, nearest first; `affected-tests`, the same
  walk filtered to the plant's tests, plus an always-run set; and `anchors`,
  the graph pages that cite the inputs, with knowledge nodes kept apart from
  plans, specs and decisions. `build` forces a rebuild.
- `symbols <name>` lists every definition of a name, with path, line and
  kind, and never picks one when several files define it. A Python
  definition, read with `ast`, is `certain`. A shell function, or a
  TypeScript/JavaScript declaration at the top level of its file or
  exported, is read line by line and is `maybe`. A file the tool could not
  read makes the answer `incomplete`, with the action "search by hand".
- `--history` adds to `impact` and `affected-tests` the files that changed
  together with an input in past commits. Each is a `maybe` row in a
  `history` list of its own, with the number of commits the two files
  shared out of those that changed the input. History only adds rows. A
  shallow clone, or a repository with no history, makes the answer
  `incomplete`.
- `anchors --moved` takes its inputs from the moved list of
  `code-anchor.py`, the files changed since the anchor was recorded, so no
  paths are copied by hand. With no anchor, the answer is `incomplete`.
- Links come from Python imports, read with `ast` and never run; `python3`,
  `bash`, `sh` and `source` invocations; quoted path literals, whole or
  joined from segments; and TypeScript/JavaScript `import`, `export from`,
  `require()` and `import()`, resolved through `tsconfig` `paths` and
  `baseUrl`. A mention in Markdown is not a link.
- Each row is `certain` or `maybe`, and a `maybe` row names the reason and
  line of its weakest link. A file whose references cannot be pinned, such
  as a whole-tree walk or a dynamic import, gives `maybe` rows that every
  input reaches alike. These are the floor, listed once after the input's
  own rows. What the tool cannot answer makes the answer `incomplete`, with
  a reason and one action: check by hand, run the full suite, or review by
  hand. `affected-tests` never presents its list as the only tests to run.
- The tests are the plant's `TEST_GLOBS` in `docs/graph/spec-lint.py`. A
  plant can set `exclude`, `always_run` and `global_inputs` in
  `docs/graph/source-index.json`, which is its own file; the installer never
  places it.
- The index is derived scratch in `.cypress/source-index/`, beside an inner
  `.gitignore` of `*`. Any query rebuilds it when its key changes (a commit,
  an uncommitted code edit, a config edit, a graft that changes the tool,
  another Python version), and deleting it is safe. A graft rebuilds it and
  never carries it over.
  [ADR-0029](docs/decisions/adr-0029-source-index-is-derived-scratch.md)
  records the decision; the owner accepted it on 2026-10-07.
  [SPEC-0007](docs/specs/SPEC-0007-source-index.md) holds the contracts.
- The tool needs the Python standard library and `git`, nothing else.

### The protocols call it on demand

Each step below runs the tool once. No hook runs it, and nothing runs it
per prompt or per file access, the pattern ADR-0018 withdrew.

- `verify`: after GREEN and before the gates are chosen, `affected-tests`
  is the recommended floor of the focused tests. The session may run more,
  and never reads a test's absence from the list as proof that the change
  cannot reach it. An `incomplete` answer puts the change in the "affected
  scope genuinely uncertain" row.
- `canonize`: in flow step 1, before `code-anchor.py --record`, the session
  runs `anchors --moved` and hands the pages it names to the docs-librarian
  to re-check. Recording the anchor first would empty the list.
- `grow` and `adopt-existing`: before the scouts are briefed, the
  `inventory` from `build --json` is their file list. On a refresh,
  `impact` over the moved paths gives the blast radius.

### One home for the path rules

- `tools/source_paths.py`, placed at `docs/graph/source_paths.py`, holds the
  rules for what counts as code, which repositories a plant governs, where
  Git ends, the content hash, the atomic write under `.cypress/`, and how a
  page cites a path. `code-anchor.py` and `growth-audit.py` now use it; their
  behaviour is unchanged, and their existing tests prove it.
- `tools/plant_walk.py`, the walk over one plant's files that `graft-audit.py`
  already used, is now also placed, at `docs/graph/plant_walk.py`, because
  `source-index.py` loads it.

### Measured

The figures come from copies of each tree, at seed commit `17d4539`, before
the tool read paths joined from segments; nothing was written into a real
plant.

- On a temporary plant over a clone of the seed, `affected-tests` answered
  for 48 past commits that changed at most three source files, scored
  against the tests each commit edited, out of a set of 40. The full answer
  (tests, always-run and floor) found 0.989 of them, but named 38.0 of the
  40 tests on average: on the seed it suggests nearly the whole suite. The
  input rows alone (tests and always-run, no floor) found 0.880 at 21.7
  tests, and they are the useful part on the seed. The `certain` rows alone
  found 0.120, because most of the seed's links are path literals, which are
  `maybe`.
- A full build of the seed plant takes 0.67 to 0.76 s, and a cached query
  0.10 s. A TypeScript plant of 397 files builds in 0.66 s, and a llama.cpp
  clone of 4,320 files in 3.19 s.

### Checks

- The gate has 51 steps (`python3 tools/gate-registry.py --summary`).
- `tests/test-source-index.sh` holds the source index, on synthetic Git
  plants.

### Upgrade notes

- **New placed tools.** Every install now places
  `docs/graph/source-index.py`, `docs/graph/source_paths.py` and
  `docs/graph/plant_walk.py`, fast-forwarded like the other seed tools. The
  installer writes no index; the first query builds it.
- **Set `exclude` before reading an answer as a gate set.** A plant's
  `TEST_GLOBS` often match fixtures, helpers and a suite runner. List them
  under `exclude` in `docs/graph/source-index.json`.

### Known limits

- `symbols` says where a name is defined, not who uses it. A TS/JS class
  member, an indented declaration that is not exported, and a definition in
  a shell here-document are not read.
- History does not follow renames, and a CI checkout that holds one commit
  gives no history rows, so every `--history` answer there is
  `incomplete`.
- Hook commands written in host settings files, such as
  `.claude/settings.json`, are not read, so a hook script has no dependent
  in any answer.

## 8.0.0 — corpus pages placed on request, a deeper corpus, and sharper doctrine across the lifecycle (2026-10-05)

A plant can now ask the seed for the corpus pages that match its own stack,
one by one, and get version-aware library, skill and tool pages it can work
from without a research pass. The corpora are much larger. Planning,
delegation, the postures and the lifecycle protocols carry new rules. A
placed tool reads the session-metrics block of every full delivery. This
release is a major version because it adds a placed tool, a stamp key and
stricter checks that an existing plant meets on upgrade (see Upgrade notes).

### Install and selective placement

- `install.sh <host> --expertise propose` prints the library, tool and
  stack-keyed skill pages that the project's manifests match, one line per
  page with the manifest entry that matched, and writes nothing.
  `tools/corpus-match.py` does the matching; it runs from the seed and is
  never placed.
- `install.sh <host> --expertise <id>[,<id>...]` places exactly the pages
  named: library pages at `docs/graph/libraries/<name>.md` and tool pages at
  `docs/graph/tools/<name>.md` under a provenance line, and a stack-keyed
  skill page as the node `docs/graph/skills/<name>.md` with
  `origin: corpus@<seed version>`. The list is recorded in `.cypress/seed.json`
  under `expertise`, with the SHA-256 of each page written.
- Each later install refreshes the recorded pages nobody edited and names
  each edited page for graft. `--check` names a recorded page that is
  missing or stale.
- `grow` proposes the list, `graft` refreshes it, and `ingest-library` skips
  the scout for a placed page and pins only the version delta
  (`ingest-library.corpus-first`).

### Seed defects fixed

- The graft ledger takes an honest lineage base and accepts `--base-dir`.
  `graft-run` infers the adapters of an old stamp. graft re-checks at the end
  every file its record says it merged or kept.
- `status-migrate` keeps multi-line statuses and invents no dates.
  `growth-audit` declares grounding it could not check.
- graph-lint's artifact escape check is lexical, so a symlink install no
  longer reports false escapes. spec-lint and grill-lint refuse a misnamed
  spec instead of passing over it.
- A missing hook script prints one `cypress: hook script missing` line
  instead of nothing, and `install.sh --check` runs each wired context hook
  once. A harness agent or skill with no graph home is named RETIRED or
  ORPHAN; nothing is deleted.
- The hooks detect deeply nested input on any Python version. The installer
  resolves the legal jurisdiction once per run.
- Router triggers are sharper, and the adversarial ratchet is 2.

### Corpora

- The library corpus grows from 91 to 131 pages, with new `galaxy` and `pub`
  ecosystems. Pages state the version facts the library's own docs document
  (a minimum version, a version where behaviour changed) next to their
  subject, and a section per major line where the surface differs.
- The skill corpus grows from 12 to 33 pages. Stack-keyed pages live at
  `skill-corpus/<key>/<name>.md`, carry node frontmatter and a `stack:` field,
  and can be placed as routable skill nodes.
- The tool corpus grows from 24 to 40 pages, each with a self-test where the
  page claims portability. A tool page may carry the same `stack:` field.
- The agent corpus grows from 6 to 8 roles, including discipline roles on a
  stack-shaped surface.
- The legal corpus grows from 13 to 16 instrument pages: PSD2, the SCA
  technical standards and EDPB Guidelines 2/2023, plus two more provisions of
  the national data-protection code.
- Every corpus admits a page only at the withdraw-ready bar: a new plant
  could adopt it instead of running a research scout. Pitfalls, steps and
  rules from problems met in practice are written into the pages that own
  their subject.

### Doctrine

- Planning: a scoped standing grant for repeated non-production acts, asked
  for once at plan approval (`vcs-posture.publish-authorization`); a walking
  skeleton first for a new pipeline or deploy path, with a spec that grows one
  signed slice ahead of each RED; an environment-parity read for a plan that
  changes a deploy chain; an operational act that closes on evidence of the
  act, not of the tool that performs it.
- Delegation: an error signature is not a failure class; a provisional
  reading inside a contract keeps a worker going until the ruling pass; the
  run that gates the goal goes first; work split by area is routed area by
  area; a worker that hits a limit is resumed, not respawned.
- Postures: a control sits where the party it must stop cannot edit it; leak
  triage settles liveness by digest and verifies a rotation at the consumer;
  records a system already holds start unmanaged; a green dry run is
  structural evidence only, and a target selector is resolved to hosts before
  a mutating run; staging-only machinery refuses a production profile; a
  changed producer field updates its consumers in the same change.
- Lifecycle: grow treats an agent-operations system in the source as
  evidence; canonize keeps a harvest-candidate record from
  `docs/graph/plans/_harvest-candidates.template.md` and asks for missing tool
  and library pages at close-out; deliver requires the Session metrics block
  on the full form and records a production fault in the incident runbook; a
  ratified ADR takes an appended, dated Correction.
- The harvest protocol now takes knowledge whole. It generalizes a
  candidate instead of rejecting it, admits a stack-bound procedure as a
  stack-keyed page, and admits the version facts a library documents. It
  never states a plant's own version, and it leaves security warnings and
  CVE ids to scanners. Each fact carries a provenance class, candidates read
  from more than one project are consolidated first, a lesson goes into the surface that
  already owns its subject, and an independent reviewer reads each lane.
  [ADR-0028](docs/decisions/adr-0028-harvest-takes-knowledge-whole.md)
  records the decision.

### Session metrics

- `tools/session-metrics.py` is placed at `docs/graph/session-metrics.py`.
  deliver runs its lint role on the full-form entry it appends to
  `changelog.md`, and harvest reads its query role. It takes the block's
  labels from the plant's deliver node at run time.
  [SPEC-0006](docs/specs/SPEC-0006-session-metrics.md) holds its contracts.

### Checks

- The gate has 50 steps (`python3 tools/gate-registry.py --summary`).
- `tests/test_corpus_match.py` holds the matcher, and
  `tests/test-session-metrics.sh` the session-metrics reader.
- `tests/test-tool-corpus.sh` runs the self-test of every portable tool page
  and a mutated copy.
- The two knowledge-graph templates are held by prose-lint.
- SPEC-0001 carries the selective-placement, hook-check and
  harvest-candidate form contracts, and SPEC-0003 the missing-script
  warning.

### Upgrade notes

- **New placed tool.** Every install now places
  `docs/graph/session-metrics.py`, fast-forwarded like the other seed tools.
  A full-form delivery whose Session metrics block is missing or malformed
  is reported by it.
- **Nothing is placed from the corpora by default.** A plant gets library,
  tool or skill pages only through `--expertise`. Once it has used the flag,
  `.cypress/seed.json` carries an `expertise` key, and later installs refresh
  the recorded pages it has not edited.
- **New blank form in `plans/`.** The docs scaffold adds
  `docs/graph/plans/_harvest-candidates.template.md` where it is missing;
  graft treats it as expected.
- **Stricter spec discovery.** After graft reconciles the graph engines, a
  Markdown file in `docs/graph/specs/` that is not named `SPEC-*.md` (index
  and readme aside) fails spec-lint and grill-lint as a misnamed spec. Rename
  it, or it is never checked.
- **Louder hooks.** A context hook whose script is missing now prints one
  line naming it. `install.sh --check` runs each wired hook once, names each
  recorded expertise page that is missing or stale, and names harness agents
  and skills with no graph home.
- **New rules in the protocols and method nodes**, as listed above, reach an
  existing plant through `graft`. A new plant gets them from `install.sh`.

### Known limits

- The `cli/` library pages keep their documented minimum-version markers.
- The portability gate breaks one property per page with a single mutation;
  a self-test that misses other properties still passes it.
- `skills/adopt-existing/SKILL.md` sits at the 170-line leaf ceiling. Whether
  it moves to the lifecycle class or the ceiling is raised is the owner's
  decision.
- ADR-0028 is proposed and waits for the owner.

## 7.37.1 — two decisions of 7.37.0 ratified by the owner (2026-10-01)

### Changed

- ADR-0026 (the node router's tier ladder and its gated corpus) and ADR-0027 (the first move runs the router) gain a Ratification section. The owner ratified both after the 7.37.0 release. No code, check or node changed.

## 7.37.0 — the first move runs the router, and a session pays for a route once (2026-10-01)

The owner asked for fewer model-facing tokens, not for speed. One `--plan`
run already takes about 70 ms, so latency was never the cost. The cost was
text: Prime Agent injected the full route on every prompt, a route printed
the same facts several ways, and every session opened `docs/graph/index.md`
before it knew what the task needed. This release cuts that text where a
program can derive it, and keeps every pointer a model follows.

### What a plant gets

- **The FIRST MOVE routes the task line.** A session takes the router
  suggestion the host injected, or runs
  `python3 docs/graph/graph-lint.py --plan "<task>"`, reads the LOAD nodes
  through `graph-lint.py --show <id>...`, and acts on any `!` notice.
  `docs/graph/index.md` becomes the fallback map: a session opens it when the
  router fails, when a notice leaves the plan empty or wrong, or when the task
  explores the graph itself. The orchestrator's Turn 0, the
  `knowledge-graph` tier table, `_schema.md` and the docs map say the same.
- **Prime Agent keeps one route per session.** `install.sh prime-agent` now
  places the same `route-hook.py` and `status-hook.py` that Claude Code runs,
  byte for byte, under `.prime/agent/hooks/`. The two extensions pass the
  prompt, the session id and the session depth to that core and compose no
  text of their own. A node this session was already shown is named by id on
  one `seen:` line instead of being injected again. The status register and
  the code-anchor line arrive once after each session start, compaction,
  tree switch or refine. The overlay's `## Surfaced nodes` section, a set the
  model kept by hand, is gone.
- **Children and non-human turns are not routed.** A spawned child session
  (depth above 0) and a turn a person did not type (an agent message, a
  task notification, a harness digest) get no route and no status text, on
  every host that runs the core.
- **Route lines are compact and keep every path.** `--plan` prints one line
  per node with its file beside its id, a skip block, and the owner's
  `plant:` facts when all four are filled. Programs read `--plan-json`, one
  `cypress.plan/1` document bound to the prompt by its SHA-256. The hooks
  read only that document and render the same lines from it.
- **`--show` reads a node without its router keys.** It prints a header with
  every edge and leaf pointer resolved (`requires`, `peers`, `composes`,
  `delegates_to`, `artifacts`, `libraries`, `plant_knowledge`), then the body
  verbatim. It drops only router input, spawn settings and copies of the body.
- **The node router abstains instead of guessing.** It takes the first tier
  that hits: an exact node id in the task, a path the task names, a trigger
  phrase of two or more content words, then the word score with a floor of
  two confident terms. A strong tier that hits more than three nodes falls
  through. A task with no signal, or one too long to be a task line, loads
  nothing and gets a short notice that names the next step. Root is no longer
  forced into every plan.

### Measured

Model-facing tokens are cl100k counts from the round's records; each run
replays real sessions from the steward plant against the uncommitted tree.

- Follow-up prompts: 47 follow-ups across 22 real sessions fell from 36,402
  to 11,131 injected tokens (-69%).
- Five real prompts in one session: 5,885 to 2,306 tokens (-61%).
- First-move window of short sessions: Prime Agent 25,359 to 14,739 tokens
  (-42%, 15 sessions), Claude Code 56,189 to 32,418 (-42%, 9 sessions). This
  assumes a session no longer reads `index.md` first. On Prime Agent the
  saving holds while fewer than about 14% of short sessions still read it;
  before the change, 5 of 15 did.
- `--show` over the plant's 116 nodes saves about 216 tokens per opened node
  and keeps 651 of 651 pointers.
- Routing quality on a 74-row plant corpus: adversarial rows hit a forbidden
  node 2 times, down from 19, and 8 of 9 unknown-domain tasks now abstain,
  up from 1.

### Known limits

- A plain re-install keeps a plant's older `graph-lint.py`
  ([ADR-0014](docs/decisions/adr-0014-graft-reconciles-every-graph-engine.md)). The
  new hook then injects one line saying the engine lacks `--plan-json`, until
  `graft` brings the engine up.
- The FIRST MOVE now needs `python3`. A shell-less GitHub Copilot mode can
  only take the `index.md` fallback; Copilot is a frozen host and gets no
  adapter work.
- The hook waits up to 15 s for the router before it gives up and injects
  the pointer line alone.

### Decisions and checks

- [ADR-0024](docs/decisions/adr-0024-one-hook-core-per-session-residency.md):
  one Python hook core and per-session residency on Prime Agent; children and
  non-human turns are not routed. It supersedes ADR-0010 in part.
- [ADR-0025](docs/decisions/adr-0025-compact-route-lines-json-between-programs.md):
  compact route lines with every path, `--plan-json` between programs,
  `--show` for reading nodes.
- [ADR-0026](docs/decisions/adr-0026-node-router-ladder-and-gated-corpus.md):
  the tier ladder, the abstentions, and `graph-lint.py --eval` over
  `tests/graph-routes.golden.tsv`, gated per class on the `GRAPH_*` ratchets
  by `tests/graph-route-eval.sh` in `tests/run.sh`.
- [ADR-0027](docs/decisions/adr-0027-first-move-runs-the-router.md): the
  FIRST MOVE runs the router and `index.md` is the fallback map. It amends a
  consequence of ADR-0017 in part.
- SPEC-0001, SPEC-0002, SPEC-0003 and SPEC-0005 carry the new contracts.
  `tests/test_graph_lint.py`, `tests/test-prompt-hooks.sh`,
  `tests/test-full-install.sh` and `tests/test-install-placement.sh` hold
  them. `tools/code-anchor.py` no longer counts `__pycache__/`, `*.pyc` or
  installer backup files as code.

### How plants pick this up

- **A new plant** gets all of it from `install.sh`.
- **An existing plant** needs `graft`: it brings the engine, the kernel's
  FIRST MOVE and, on Prime Agent, the hook core under `.prime/agent/hooks/`.
  A plant that re-installs an adapter without `graft` gets the one-line
  engine notice above in place of a route.

## 7.36.0 — a declarative edit is proved by a run, not a new test (2026-09-30)

An owner reported that a plant, asked to add a selector to a pipeline, set
out to write a RED test first. That test could only read back the line it was
testing: red while the line is missing, green once it is there. It proves
nothing the diff does not already show, and it breaks on the next rename.
The rules led the worker there because they said, with no qualifier, that
every production change starts from a failing test. This release adds the
missing qualifier and puts the question where increments are planned.

### What a plant gets

- **A change with nothing to get wrong earns no new test.** Before RED, the
  worker names what a test could catch that the edit being present does not
  already guarantee. For a declarative edit (a selector, a pipeline stage, a
  route, a flag, a config key, a mapping entry, a label) the answer is
  usually nothing. The proof is then the run that shows the edit working: an
  existing test or gate over that surface, or the cheapest real run (a
  dry-run, a validate command, one pipeline run), named with its result in
  the handback. A declaration that holds logic still earns a test: a pattern
  (regex, glob, wildcard), a condition, an order that changes the output, or
  a computed value. The rule lives in `test-first.proportionate-checks`.
- **The planner asks first.** `grill.increment-shape` asks of every
  increment whether it needs a test. A no reads
  `Tests to write (RED): none — <why>; proved by <run>`, and that increment
  gets no RED spawn: the implementer makes the change and runs the named
  proof, and review and commit stand. When the planner cannot tell, the row
  keeps its test and the tester decides at RED, handing back unwritten if
  the answer is no. The grill template shows the form.
- **Spec coverage counts the run.** `spec-lint.py` treats the live contracts
  that such a row names as covered by its run, and says so in its PASS line
  and in `--list`. A row that reads `none — consolidation` covers nothing.
- **The tier does not move.** A config or selector edit still changes
  behavior, so it is T2 or above and keeps its reviewer audit. On the
  contained lane the recorded run takes the place of the pinning test, and
  the why-record names "test or run".

### What changed and why

- The kernel's §3.4 anchor gains one line pointing at the exception, and
  `method.tiers`' contained lane, the test-first rule statement and the
  canonize why-record point at `test-first.proportionate-checks` instead of
  contradicting it.
- The test-first exceptions list replaces "Pure configuration changes" with
  "Declarative edits with nothing to get wrong". The old entry applied only
  where there was no unit-testable behavior, and almost any edit is
  unit-testable in the weak sense, so it never stopped the read-back test.
- The implementer's contained-lane handback and the tester's step 3 name the
  run as the proof for such an edit.

### Decisions and checks

- [ADR-0023](docs/decisions/adr-0023-a-declarative-edit-is-proved-by-a-run.md),
  `proposed`, amends ADR-0006 in part: the contained lane still trades the
  spec for proof plus a why-record, and the proof is now the one the change
  earns. Its named risk is a worker calling logic "declarative" to skip a
  test; the logic list above is the check, and the reviewer audits the
  claim.
- `tests/test-spec-lint.sh` case P1 holds the run-proved coverage and the
  consolidation case.

### How plants pick this up

- **A new plant** gets the rule from `install.sh`.
- **An existing plant** gets it by `graft`. Plans written before it keep
  their test rows and stay valid; the `none — <why>; proved by <run>` form is
  available to new increments. A plant that already recorded a declarative
  edit under the old "Pure configuration" exception needs no change.

## 7.35.0 — positive voice: rules say what to do, plants name their models once (2026-09-30)

The owner asked for a seed-wide re-reading of every prompt, to turn "don't do
this" into "do it this way, because", to clear accumulated cruft, and to fix
whatever had gone stale on the way. This release is that pass, plus the tools
that four of the owner's rulings needed.

### What a plant gets

- **Rules in positive voice.** Every protocol, skill, agent charter, method
  node and template, and the agent- and skill-corpus pages, state the
  behavior they want and the reason for it. A bounded role says what it ONLY
  does. A prohibition stays only on a hard boundary (an irreversible act, a
  security, privacy or legal line, a user-sovereign trigger, loop control)
  and names the right move beside it.
  The rule's home is `method.engineering-posture` §8. Meaning is unchanged
  except where a statement was false against the code; the main corrections
  are listed under "Corrected facts" below.
- **A model map.** A plant names its models once, in `docs/graph/models.md`:
  the providers, and the model each host runs for each class and effort.
  Nodes, protocols and briefs name only the class (authoring or
  investigation) and the effort. On Prime Agent the overlay reads the map,
  resolves the selector with `rlm.find_models`, and spawns with
  `rlm.spawn(..., model=..., thinking=<effort>)`; a selector that does not
  resolve stops the spawn, and an unfilled row inherits the parent's model
  and says so in the routing evidence. On opencode, `install.sh opencode`
  writes each agent's `model:` line from the map, and
  `install.sh opencode --check` reports drift. Claude Code reads the class
  alias itself, so the map has no Claude Code column. The Prime Agent
  overlay's version table and its "nearest higher model" fallback are gone.
  `agent-lint.py --lint` rule 6 holds an agent's `model:` to the four aliases
  Claude Code reads: `opus`, `sonnet`, `haiku` and `inherit`
  ([ADR-0022](docs/decisions/adr-0022-the-plant-model-map.md), which
  supersedes ADR-0019 in part).
- **One companion block in every brief.** The spawn id, the routing evidence
  and the handback requirement now travel as a second canonical block,
  `COMPANION`, beside GRAPH DISCIPLINE in
  `templates/prompts/graph-session-bootstrap.md`. Seed-lint holds every copy
  of both blocks byte-identical.
- **Known bugs.** A bug a test uncovered is marked for a fix and the owner is
  told. The test that found it stays unchanged as the bug's only acceptance
  check; the implementer fixes the bug and the same test is re-run, and until
  then the red is declared in the delivery (`test-first.known-bug`).
- **Retractions.** A recorded claim found false is struck through, with a
  dated Correction beside it. `skill.holistic-editing` is the one home of
  that rule, and graft uses it for a plant fact it corrects.
- **The humanizer scope.** The humanizer pass applies to prose a person reads
  (documentation, extensive comments, handoffs and briefs for people,
  ADR and spec bodies). Graph nodes and session records get none, because
  the graph is written for models; `prose-lint.py` stays the floor.
- **Corrected facts**, among others: the orchestrator's cold-repo route goes
  through `protocol.initialize`; the legal referrers name the base-roster
  `agents/14-legal.md`, and `agent-corpus/legal.md`, a duplicate of its
  mandate, is removed at the owner's go-ahead; SSH
  hardening allows root login by public key and refuses it by password
  (`PermitRootLogin prohibit-password`); the
  `deploy-fleet-on-remote-docker-host` skill-corpus page uses
  `StrictHostKeyChecking=accept-new` with a committed `known_hosts`; the
  skill-corpus release page defines its "release branch".

### What was removed

- The closing prohibition lists ("What you do not do", "Anti-patterns",
  "Common ways to fail", "Forbidden moves", "What stays out of scope"), after
  each rule they carried moved into the section that owns it. The fact key
  `holistic-editing.forbidden-moves` stays; its section is now "Integration
  moves". `skill-corpus/discardme.md` is unchanged this round, and the
  `Anti-patterns` catalogs of `templates/knowledge-graph/_schema.md` and
  `multi-agent-architect` stay, because they are catalogs, not closing
  lists.
- The `KNOWN_BUG_<id>` assertion marker in `protocol.verify-disagreement` and
  every copy of it.
- History narration in doctrine ("until 7.x", "added in", "was split"). A
  sentence that carried a rule's reason now states the reason in the present
  tense; the history stays here, in the changelog.

### The owner's rulings

The round asked the owner ten questions. The answers: the reference pages
keep their walkthroughs and stay current (D1); lint holds the brief
companion aligned (D2); the humanizer's `LICENSE.upstream` names the
doctrine's holder (D3); SSH host keys and root login as above (D4, D5); the
skill-corpus "unsecured lane" is defined as a release branch (D6); known bugs
as above (D7); retractions as above (D8); one model policy for Prime Agent,
Claude Code and opencode, where Prime Agent and opencode may run any
provider (D9); and `templates/knowledge-graph/_schema.md` keeps its
frontmatter house style with two named exceptions (D10).

### New checks

- `check_seed_only_stays_home`: `docs/skills/seed-release.md` and
  `tools/prepare-release.py` are never named by `manifest.json` or
  `install.sh`, and the manifest's `tools` map equals what `install.sh`
  places.
- `check_decision_index`: `docs/decisions/index.md` lists every ADR file, and
  every link resolves.
- `check_reference_tables` compares each protocol's `load_when` strings in the
  protocols reference with its frontmatter, and `check_published_counts`
  checks "N protocols" as it checks agents and skills.
- `agent-lint.py --lint` rule 6, above.
- `tools/prepare-release.py` refuses a CHANGELOG entry holding a `## `
  heading that is not a version heading, because the entry would end there.
- `graft-audit.py --unfilled` and `growth-audit.py` report an unfilled model
  map as a disclosed line, not a failure.

### Decisions and specs

- [ADR-0021](docs/decisions/adr-0021-seed-only-procedures-stay-home.md): a
  procedure that runs only on the seed's own tree lives under `docs/skills/`,
  and seed-lint proves it never reaches a plant. Its first procedure is
  `docs/skills/seed-release.md`, the end-of-round release: one documentation
  pass, the gate, the staged notes, the commit, the steward plant's canonize,
  and the tag push on the owner's go-ahead. `CLAUDE.md`'s Release section is
  now a pointer to it.
- [ADR-0022](docs/decisions/adr-0022-the-plant-model-map.md): the model map,
  above. Both ADRs are `proposed`.
- SPEC-0001 gains the model-map contracts: the template is placed once and
  then left to the plant, the opencode projection takes its `model:` line from
  the map or drops it, an unreadable map fails closed, `--check` detects
  opencode drift, and the seed-only files are never placed.
- SPEC-0003's brief-template contract covers the COMPANION block.
- SPEC-0005 (version 0.15) adds `AGENT_DECLARES_MODEL_CLASS`.
- The round's plan of record is `docs/plans/grill-7.35.0-positive-voice.md`.

### How plants pick this up

- **A new plant** gets everything from `install.sh` and the install prompt.
  The model map arrives as a template; growth asks the owner to fill it with
  the other plant facts.
- **An existing plant** gets it by `graft`. The machinery fast-forwards, and
  the model map is placed because it is missing. Until the owner fills it,
  graft reports it as a disclosed line, not a blocker, and every agent runs
  on its caller's model. On opencode, re-run `install.sh opencode` after
  filling the map. A plant agent whose `model:` holds a full model id fails
  rule 6 after the graft; the id belongs in the map, and `haiku` or
  `inherit` keep passing.
- **Skill-corpus copies stay the plant's.** A plant that instantiated
  `deploy-fleet-on-remote-docker-host` or `harden-docker-host` from the skill
  corpus keeps its own copy, and graft does not refresh it. Compare its SSH
  line and its `PermitRootLogin` setting with the corpus page and bring them
  in line.
- **Routing text moved in a few places**, as stale-fact fixes: the
  `verify-disagreement` description and one of its `load_when` lines, the
  `grow` description (its scouts and authors are now named by class,
  investigation and authoring), and the `spec-author` description, which
  now cites `rule.spec`. In several agent, protocol and skill descriptions,
  an all-caps word is now in plain case. A plant that keeps its own route
  golden set may see rows move after the graft.
- **Existing `KNOWN_BUG_<id>` assertions** in a plant's suites are the
  plant's own tests, and graft leaves them in place. When one of those bugs is
  next worked on, follow `test-first.known-bug`.

## 7.34.0 — a harvest: tests sized by contract, and grill-lint reads a spec's status from its frontmatter (2026-09-30)

A grown plant was harvested back into the seed. What ships here is the
general part: no plant identity, no stack, and no counts from any project.

**Signs that a check costs more than it is worth.** `test-first.proportionate-checks`
names four more. A test that passes on either of two implementations asserts
nothing, so it asserts the one mechanism, and a contract that allows two shapes
goes back as a spec ambiguity. Where a behavioral assertion is possible, no
test checks that code calls a function, imports a module or takes a path: a
mock that only counts calls fails on a rename and passes on wrong behavior.
A long setup, a helper of its own, or a comment that points at the one line
that matters marks a test as over budget, and the answer is a smaller test or none. A
property of a factory, a table or a loop is one case over the collection,
never one per element. The Mocking-everything anti-pattern in test-first now
links to the mock and either-or rules instead of repeating them.

**A plan names contracts, not test cases.** In `grill.increment-shape`, the
`Tests to write (RED):` field names the contract slugs and a case cap no
larger than the number of contracts. The tester names the cases. A plan that
lists test names writes the suite twice, once in prose that nobody runs. The
grill template follows the new shape.

**grill-lint reads a spec's status from its frontmatter first**, as spec-lint
already did. The spec template's body line says "see frontmatter", so
grill-lint read every spec as live and asked the plan to cover the contracts
of a retired spec. It no longer does. A regression case holds the fix.

The owner ruled that the doctrine changes carry no tests of their own ("don't
write tests about when to not write tests"). The lints are their proof.

Rejected: a second home for anti-patterns the skill already owns, and the
plant's own measured evidence.

### Harvest log

```
# Harvest — from a grown plant — 2026-09-30
Harvested:   four rules on an over-budget test in the test-first skill;
             a contract-and-cap shape for a plan's RED field, with the
             template; a grill-lint fix with its regression case.
             No plant identity.
Generalized: plant names, paths, stack and counts stripped.
Rejected:    a second home for anti-patterns the skill already owns; the
             plant's own measured evidence.
Decided:     the owner ruled that the doctrine changes carry no tests of
             their own; the lints are their proof.
```

### Seed integrity gate (verdicts only)

- G1 agnosticism-floor: PASS
- G2 agnosticism-judgment: PASS
- G3 faithful-import: PASS after correction (two thinned passages restored; one skipped rule added by owner ruling)
- G4 availability: PASS
- G5 plant-untouched: PASS
- G6 self-consistency: PASS
- G7 clean-install: PASS
- G8 prose: PASS, genre exception recorded (the heading dash and the version arrow are the entry format)
- G9 minimum-sufficient: PASS
- G10 provenance: PASS
- G11 no-loosened-limit: PASS
- Version bump: 7.33.0 → 7.34.0

## 7.33.0 — proportionate checks: a check has to earn its place (2026-09-29)

The owner found that the seed's tests had grown as complex as the code they
check, and that the same habits reach the systems a plant builds, which end up
with too many checks in their automated runs and in their running code. The
seed had 32,735 lines under `tests/` against 11,125 in `install.sh` and
`tools/*.py`, about 2.9 to 1. That count is the symptom. The cause was in the
seed's rules. Nothing said how large a test may be, and `test-first.lean-suite`
called any size limit "never a quota". The tester wrote one test for every spec
§7 failure mode, so a longer spec meant a longer suite. Mutation proof and
planted violations applied to all code. Every escaped bug added a gate, every
gate was added to the automated runs, and the posture nodes stated fail-closed
and validate-before-write as defaults for delivered code.

**One principle, one home.** `skills/test-first/SKILL.md` now owns
`test-first.proportionate-checks`, which replaces `test-first.lean-suite`. A
check is a test, a gate, or a check inside delivered code. It exists only when
someone can name what breaks, and for whom, without it. A test costs less than
its subject, asserts one behavior and never re-implements the code under test;
a test that would need more code than its subject goes back to the caller
unwritten. Mutation proof and planted violations are kept for the classes
`delegation.mutation-at-end` makes mandatory, once per batch. A new check joins
a project's automated runs or its running product only when the owner decides
so, and the seed adds none by default. Spec §4 contracts still get one test
each, because `spec-lint.py` holds every live contract to a named test.

**The other nodes link to it.** The tester charter tests a §7 failure mode only
where its blast radius is real. `protocols/verify-new-gates.md` asks for a new
gate only when a kind of bug recurs or its blast radius is high, and keeps two
duties for a gate script: it never leaves a half-applied state, and it keeps an
environment failure apart from a repository failure. The release posture adopts
supply-chain gates one by one where the blast radius is named, instead of four
by default. The engineering posture, the implementer charter and toolcraft size
runtime checks and tool tests by the same rule. The verification runbook
template starts with one blank row instead of eight gates.

The owner settled three follow-ups in the same batch. Outside the mandatory
classes no mutation pass runs unless the owner widens it to a named sample, and
the choice is recorded (`delegation.mutation-at-end`). A binding rule counts as
a control only once a gate enforces it, and that now applies to rules whose
breach has a high blast radius. Four older mentions of a specific runner or
delivery mechanism in `protocols/test-first.md`, `agents/04-tester.md`,
`protocols/verify.md` and `core/method/release-posture.md` now use neutral
words.

Fourteen files changed and the text is 10 lines shorter overall. No test was
added or deleted. The seed's own suite has not yet been reviewed against the
principle; that review is the next piece of work, and every deletion it proposes
waits for the owner to confirm it by name. Plants pick the change up by graft.
The plan of record is `docs/plans/grill-proportionate-checks.md`.

**The seed's own suite, consolidated under the principle.** Four reviewers
read every test against `test-first.proportionate-checks`, and the owner asked
that nothing be deleted that could be simplified, folded or deduplicated first.
The plan of record is `docs/plans/grill-test-consolidation.md`. Its §4 listed
97 cuts that drop an assertion. The owner accepted 94 as proposed, kept one
(the claude-code install into a directory with `&` in its name) and narrowed
two: `test-tier-lanes.sh` shrinks to one check that `tiers.contained-lane` and
`canonize.why-record` each have exactly one owner, and the per-suite test-count
floors go without a replacement file.

Measured at the end, with `wc -l` and one full gate run:

| Measure | Before | After |
|---|---|---|
| `tests/` lines, fixtures excluded | 32,760 | 16,015 |
| `tests/fixtures/` lines | 2,282 | 1,098 |
| `bash tests/run.sh` | 50 steps, 48 passing, 73.6 s | 45 steps, all passing, 26.0 s |
| Check lines per subject line | about 2.17 | about 1.06 |

The subject in the last row is about 15,100 lines: `install.sh` (2,561),
`tools/*.py` (8,427), `templates/knowledge-graph/*.py` (2,792) and the
integration hook scripts (1,320). That is a wider count than the 11,125 lines
quoted above, so the two ratios are not comparable. `tests/seed-lint.py` went
from 5,841 lines to 2,206, and `tests/test-seed-lint.sh` from 3,373 to 263. It
is now a table runner of 91 planted rows.

What changes for a maintainer:

- Nine suites are gone: `test-knowledge-paths.sh`, `test-orchestration-entry.sh`,
  `test-entry-paths.sh`, `test-graph-artifacts.sh`, `test-seed-budgets.sh`,
  `test-collected-count.sh`, `test_brainstorm_modes.py`,
  `test_tool_authorship.py` and `test_metadata_equivalence.py`. The knowledge
  path patterns are now rows of seed-lint's text-rules table.
- Four are new. `test-bound-hook.sh` keeps only the bounded-execution guard.
  The prompt-hook cases moved to `test-prompt-hooks.sh`, and the code-anchor
  cases to `test-code-anchor.sh`. The `verify-ledger.py` cases left
  `test-grill-lint.sh` for `test-verify-ledger.sh`, and the ratchet refusal
  cases left `test-seed-lint.sh` for `test-ratchet-lint.sh`.
- `tests/helpers/plant.sh` installs once per suite and copies the install for
  each case. `tests/helpers/lintcase.sh` holds `expect_rc`, `mini_tree` and
  `collect_case`. No suite copies the whole seed tree any more.
- The coverage binder (`tests/check-coverage-binder.py`) and the floors file
  (`tests/collected.json`) are gone. A new seed-lint check needs one planted
  row, seen red once. When a Python suite shrinks, nothing needs lowering. Its
  `Ran N tests` line in the gate log shows the count, and `unittest` exits 5
  when a suite collects nothing.
- The ratchet registry has one home, `tests/ratchets.json`, where each limit
  names its direction and its source file. Retiring a limit takes two edits,
  the constant and its lock entry. Twelve limits were retired and one added
  (`HOOK_TEXT_MAX_BYTES`), which leaves 22.
- The gate needs Python 3.11 or later, because a codex case parses TOML with
  `tomllib`, and its fallback for older versions is gone. That matches the floor the seed
  already recorded; CI still runs 3.12.
- Two bugs were fixed on the way. `test-legal-lint.sh` left its temporary
  copy of the tree behind, and the graft ledger case GR-h failed on any
  checkout whose version has a tag.

The owner accepted named coverage losses. They include most of SPEC-0004's
front-door wording checks, the review of stem collisions in the real routing
vocabulary, wording pins on protocol and skill prose, the test-count floors
(a suite that loses some of its tests now shows only as a smaller count in the
log), a seed-lint check that lands without a planted row, and several fixture
variants in the hook and ledger suites. §4 of the plan lists each loss with its
survivor, or says it has none.

Five specs were amended to match, each with a dated §12 entry. SPEC-0001 drops
its clauses on the host capability matrix's tier table. SPEC-0002 retires
`A_STEM_COLLISION_IS_REVIEWED_BEFORE_IT_SHIPS`. SPEC-0003 retires two source
checks and turns `HOOK_TEXT_RESTATES_NO_KERNEL_RULE` into a byte ceiling that
may only fall. SPEC-0004 goes from 22 contracts to 7 and from 2,347 lines to
760. SPEC-0005 moves from 0.13 to 0.14 and narrows six contracts. Where a
retired contract was cited by an earlier plan, that plan carries a dated
amendment (`docs/plans/grill-7.32.0-harvest/increment-53-final-tip.md`). No
installer, hook or linter behaviour changed.

## 7.32.1 — the install preflight checks the trees it writes, not the whole project (2026-09-29)

`install.sh` refused to run on a plant whose Docker builds had left root-owned
directories under `node_modules/`, `.next/`, a database volume or a nested
checkout. Its preflight walked every directory beneath the project root and
refused if any was unwritable, though the installer never opens those trees. A
graft of such a plant needed a chown that nothing in the seed asked for, or a
copy of the plant to install into.

The preflight now walks only the trees a run writes: `docs/graph`, `.cypress`,
each selected adapter's top directory, and the four `.github` subdirectories the
Copilot adapter uses. The roots come from `adapter_dirs()`, so a new adapter is
covered by its own entry. The guards stay where they matter: a read-only
directory or an escaping symlink inside a written tree still refuses before the
first byte. SPEC-0001 gains `PREFLIGHT_SCOPED_TO_WRITTEN_TREES`, pinned by
`case_unrelated_trees` in `tests/test-install-adoption.sh`, which was red
against the old walk. The spec's changelog records the corrected sentence.

## 7.32.0 — settled facts, a code anchor read once per session, and graft's mechanical steps as tools (2026-09-28)

A plant was grafted to 7.31.0, and what that graft had to work out by hand
comes back here as tools and recorded facts. The owner set the rule for the
round: everything the seed ships is for the plants it grows, and where a model
would otherwise work something out, the seed hands it the answer. The design
latitude was simple: each ratified item got the smallest design that met it,
and anything outside the items went to the question file.

**A fact the graph states is settled (ADR-0018).** A session uses it and does
not re-derive or re-check it. Only a fact about the plant's own code can go
stale, and only when that code moved. The kernel's §3.2 says so in two
sentences, `rule.knowledge` in `skill.context-router` holds the full rule, and
step 4 of the worker bootstrap block carries a worker's form of it, because a
worker starts clean. Grow's completeness contract now names its purpose: it
establishes the plant's facts so that no later session has to. The seed's
`manifest.json` records the rule as a principle.

**The code anchor says which code facts to check.** Canonize's last step runs
`docs/graph/code-anchor.py --record`, which writes `.cypress/anchor.json`: the
branch, the commit and the uncommitted code paths of each repository the plant
governs. At the start of the next session, Claude Code's `status-hook.py`
(SessionStart) and Prime Agent's `status-extension.ts` (first prompt) run
`--compare` once and add one line after the status summary. The line says
that no code changed, names the paths that did, says no anchor is recorded
yet, or, when the comparison does not finish within 5 s, says the code was not
checked. The last two lines tell the session to check the code facts it relies
on. No per-prompt hook and no per-tool hook runs the anchor. opencode has no
hook and reads the line from the newest session record, where canonize writes
it. SPEC-0003 carries the tool's and the hooks' contracts.

**The kernel sheds its pre-growth lines (ADR-0017).** The pointer to the
install prompt, which only an ungrown plant needs, moves into a pre-growth
block of the placeholder `docs/graph/index.md`, and grow removes that block
when it marks the plant grown. With the §3.2 sentences added, the kernel went
from 7,931 to 7,797 bytes.

**Always-loaded text is cut to what every session needs.** The descriptions of
`growth-orchestrator`, `growth-scout` and `seed-installer` now say only what
each role does and that it runs inside grow, graft or adopt, 921 bytes fewer
across the three. The Prime Agent overlay drops both Opus version tables
(ADR-0019): Opus-class work runs on Opus 5.5, and on Opus 4.6 only for
extremely light authoring that Sonnet should not be trusted with. The Sonnet
floor stays at 4.6, and the protocols stay the one home of each phase's model
class. `multi-agent-architect` follows the same rule.

**The router prints where each node lives.** Each `graph-lint.py --plan` entry
now reads `<id>  <path>  <reason>`, and both route hooks keep the path, so a
session no longer searches for the file a node names. The path costs bytes on
every routed prompt. Measured on a grown plant before and after this release,
the route hook's output grew on three of four fixed prompts and shrank on the
fourth. The total cost still fell: two prompts each finished in one turn fewer,
and one of them read fewer input tokens. No median got worse beyond the spread
of its own runs, and `agent-lint --eval` returned identical results on both
copies.

**Graft's mechanical steps are tools, run from the seed.** None of these is
placed into a plant.
- `tools/graft-ledger.py` prints one row per seed-owned file with its
  three-way class (CURRENT, FAST-FORWARD, KEEP-PLANT, SEED-NEW, HARVESTED or
  MERGE) and, with `--base`, the graft's base: the stamped version's tag, or
  else the seed commit the plant's machinery matches best.
- `tools/graft-run.py` copies the plant to a stage outside it, runs the
  ledger, the install with its log, the engine reconciliation, the audits and
  the lints there, and prints the Phase 7 gate table with each judgment row
  `not run`. It refuses a stage inside the plant and ratifies nothing.
- `tools/graft-audit.py` stops raising four false alarms: it takes `--base`,
  no longer reports an engine's preserved config as a customization, maps the projections
  of a plant's own agents and skills (the Copilot view included), and skips
  nested plant copies. It walks the plant through the new shared
  `tools/plant_walk.py`, and `tools/growth-audit.py` uses the same walk.

Graft points at these tools where its steps used to describe them. It also
reads the plant's operator node before calling a migration optional, keeps a
plant fact it corrects as one dated line of history, and, like harvest's G5,
says why its untouched check uses the narrow `git status --porcelain` form.

**The installer (SPEC-0001).** A replaced kernel identical to any earlier seed
kernel files no migration row. Every run that writes the stamp also writes
`.cypress/recreated-nodes.txt`, the whole list of seed nodes it re-created;
the console notice still stops at ten, and graft's re-created-nodes gate reads
the file. The stamp keeps every key the installer does not own (ADR-0016). A
stamp that is valid JSON but not an object is backed up and replaced with one
warning, and a stamp that is not UTF-8 is refused by the preflight with its
normal message instead of a Python traceback. The installer places
`docs/graph/code-anchor.py` and writes no anchor.

**The seed's own plans are ledgers (ADR-0020).** This round's plan was a
ledger from its first increment, and the 7.30.0 and 7.31.0 plans were
converted: `tools/verify-ledger.py` rebuilt each one byte for byte from its
index and leaves. `grill-lint.py` reads a seed-side ledger plan, takes its
spec and decision homes from flags, and reports a decision cited as
`<name>:ADR-NNNN` as another repository's (ADR-0015). The seed's gate now runs
it over the active round's plan. `spec-lint.py` refuses a table row whose cell
count differs from its header.

**Roles and rules.** A tester's RED spawn writes the test, confirms it fails
for the right reason and hands back; the owner's words are in the tester
charter, and any implementation, even a throwaway one, is the implementer's
GREEN. The design latitude is classified the way a tier is, from the request,
and the owner is asked only in doubt (SPEC-0005, version 0.13). `tool-smith`
gains its handback and "what you do not do" sections. ADR-0002 states its
invariant and points at the roster's one home.

**The seed's gate.** `tests/seed-lint.py` fails when `tests/run.sh` loses any
part of `set -euo pipefail` above its first step. A mutation pass over the
round's code ran 24 mutants and killed 15. Of the nine survivors, new guards
kill four, a suite the pass had not run already killed one, two are
equivalent, and two have no small test yet. The same pass
found the not-UTF-8 stamp defect above.

**Reach.**
- A new plant receives everything at install.
- An existing plant receives it at its next graft. The graph engines arrive
  through `tools/graft-graph-engine.py`, since a plain re-install never
  overwrites a placed engine; the hooks, the kernel, the agents and the
  protocols fast-forward.
- The code anchor starts at each plant's next canonize. Until then, the
  session-start line says no anchor is recorded, and the session checks the
  code facts it relies on.
- Copilot and Codex, the frozen hosts, receive the updated agents, the shared
  kernel and, where Copilot's projected hooks run, the new status-hook
  behaviour, and nothing beyond that.

## 7.31.0 — RED waves ahead of GREEN, session records instead of harness memory, and every engine through graft (2026-09-28)

The owner asked for two things this release. Tester REDs should run ahead of
implementer GREENs as far as real dependencies allow, and what a session
learns should live in the plant, not in a harness's memory. A third
request made sure new and existing plants both receive the result. The design
latitude was balanced: one new owned rule, one read-only linter mode, and
nothing the goal did not ask for.

**Work runs in cycles (ADR-0012).** A RED wave writes every ready RED, spread
over as many tester spawns as the effort scale requires, and the scale's
per-spawn sizes do not change. A GREEN wave follows over the clean increments
only, with no ruling pass before it. The tip runs once the GREEN wave has
handed back. One ruling pass then covers every flag the cycle raised, and the
next cycle re-issues only the held increments, RED again where a ruling changed
their contract, together with whatever has become ready. The unit that pauses
is the increment, never the batch: an increment is held by an open question
that touches it, a RED that failed for the wrong reason or is under question,
or a tip failure blamed on it, and its dependents are held with it. Everything else proceeds. At the
tip, a RED whose GREEN has not committed is carried as expected-red by test
id, and nothing leaves the branch while any is carried. The rule's home is
`delegation.waves`, in `core/method/delegation-sequencing.md`. This supersedes,
in part, the owner's 7.30.0 decision O-5: its timing clause no longer holds
work that no question touches, and its one-pass, whole-picture ruling stands.

**`grill-lint.py --waves` prints the schedule.** It levels the plan's §9
increments into waves from their `Depends on:` rows, prints each with its
`Phase:`, and warns when two increments that no dependency orders name the same
file. It is a report: every existing check runs unchanged and alone decides
the exit status. A plan without `Phase:` fields prints `unscheduled`, and a
dependency defect leaves the schedule `not computed`.

**Harness memory is not a home (ADR-0013).** The kernel's §3.2 gains one
sentence: a session starts from the newest record in
`docs/graph/plans/sessions/` and writes what it learns there for canonize. The
full rule lives in `stewardship-posture.session-record`: which learnings count
(an owner rule, a corrected assumption, resume state), and that harness memory
keeps at most a pointer. Canonize takes each session record as a named input,
files its items or records why not, and hands back the harness entries that can
be retired; retiring one is the owner's decision, by name. The form ships to
every plant as `docs/graph/plans/sessions/_session-record.template.md`, and
growth-audit, like graft-audit, no longer reads an underscore form as an
unfilled scaffold. The Prime Agent overlay's close-out no longer sends
operating lessons to its own memory.

**A question put to the owner is as understandable as possible.** That is the
owner's standard, and `deliver.numbered-decisions` now holds the method that
meets it: before a choice is asked, say what the earlier decision says,
quoted; what changes, with one concrete example; what it costs; and what stays
the same. If the owner says the explanation fell short, explain again and
confirm before building on the answer.

**No worker moves a shared tree.** When several lanes write one working tree,
a worker runs no command that moves other writers' uncommitted files. It takes
a baseline by copying the file or reading it from `HEAD`, and each lane is
committed by pathspec (`delegation.lanes`).

**Seed text carries no session residue.** The seed's own `CLAUDE.md`
Conventions now say that its specs, plans, ADRs and doctrine name no session
identifier (a spawn id or a worker label) and no path to a round's working
records; a ruling is cited by its id. This governs work on the seed and ships
to no plant.

**Graft carries every graph engine (ADR-0014).** `tools/graft-graph-engine.py`
now takes each engine's own config when no `--preserve` is given: `ROOT_ID`,
`KINDS` and `KIND_PREFIX` for `graph-lint.py`, `TEST_GLOBS` for `spec-lint.py`,
and none for `grill-lint.py`. An explicit `--preserve` still wins. Before this,
the tool refused `spec-lint.py` and `grill-lint.py` unless the caller picked
the config by hand. `tools/graft-audit.py` accepts `--engine` more than once
and reports every pair on its own line, where it used to keep only the last.
Graft's Phase 3 and its engine and customization gates name all three engines.
SPEC-0001 now covers the engine reconciliation and the audit's engine check.

**Graft moves harness memory, and grow starts a record.** Graft gains a fourth
migration: it reads the plant's harness memory read-only, writes a first
session record listing every entry, and its own canonize close-out files the
record. It never edits harness memory itself. A growth session keeps its own
record from phase 1 and lists any memories the host already holds for the
project.

**Reach.** A new plant receives everything at install. An existing plant
receives the engines **by graft only**: `graph-lint.py`, `spec-lint.py` and
`grill-lint.py` are plant-owned once placed, and a plain re-install never
overwrites a placed engine, so a re-install alone leaves a plant without
`--waves`. Run a graft to take 7.31.0. Through graft, a plant also receives:
- the kernel's §3.2 sentence, with the kernel fast-forward, so its kernel diff
  adds it as expected;
- the session-record form under `docs/graph/plans/sessions/`, an expected new
  file that is no breach of the plant's own `plans/`;
- `delegation.waves`, the changed delegation-cycle-economy and
  stewardship-posture nodes, the changed canonize, deliver, graft, grow,
  recover and test-first protocols, and the orchestrator's and architect's
  charters;
- the memory migration, for a plant whose host holds memories for it.

## 7.30.0 — a harvest: cheaper cycles in the open, sharper doctrine, and new corpus pages (2026-09-26)

A grown plant was harvested back into the seed. What follows is the generalized
residue: no plant identity, no stack, no counts that belong to any project.
The seed owner then decided the proposed rule changes. The adopted ones ship
here under SPEC-0005 (`docs/specs/SPEC-0005-cycle-economy.md`), built with
the rules they introduce. The ones the owner declined (a thin spec grown by
slice, a walking skeleton, a candidate implementation counted as GREEN,
standing grants, among others) are not in this release.

**The humanizer is rebuilt on the owner's evolved catalogue.** The skill's
substance is now a 36-pattern diagnostic catalogue with context exceptions, a
contract of invariants, a diagnose-before-rewrite procedure, a language and
grammar check, a worked audit and separate pattern, meaning and reader checks.
The prose-posture links, the prose-lint floor and the execution sites are kept.
Its description is unchanged.

**Delegation carries lanes, briefs by file and light variants.** One writer per
file set, measured on files; a worker outside a shared artifact's lane lists
the rows to change and the lane holder applies them. Handbacks and shared rules
travel by file path. A prohibition names its alternative. No concurrency cap is
invented. Spawn ids are never minted after the fact. A light variant for small,
mechanical work is adopted, and never runs on a security surface.
Effort refines a model class and is kept apart from the owner's effort level.

**A cheaper development cycle (SPEC-0005).** A batch of increments is sized
from its effort label and dependencies, never fixed: a tester writes five to
seven or more REDs per spawn, an implementer takes one to five GREENs, and
security or concurrency code is always a batch of one. The implementer runs
the tests itself and never edits them; the orchestrator records a hash of
each RED and refuses a commit that changed one. Each increment runs its
targeted tests and the gates its files touch, and the full suite runs once at
the batch tip. A worker that meets an ambiguity writes it to the batch's
question file and keeps working; when the batch lands, the architect rules on
every question in one pass, and a ruling that relaxes a contract, or amends
one on a security, data-integrity or money surface, goes to the owner first.
Mutation runs once at the end of a spec, mandatory for security,
data-integrity and money contracts and sampled elsewhere. Specify and grill
run as one joint pass, which first asks how much design latitude the work
has, from creative to as simple as possible.

**Spawn effort is regulated.** Every agent definition declares a default
`effort:` (low, medium or high), and agent-lint refuses a missing or unknown
value. A spawn's effort is derived from its step kind and its batch's hardest
effort label, forced to high for security, contracts and rulings; the brief
names it and the handback echoes it. Claude Code reads the key from agent
frontmatter; whether other hosts do is not recorded.

**Expertise reaches the worker that needs it.** `--plan` now loads an
expertise node whose whole trigger phrase the task names, even past the
scored cut, and infers expertise from the file paths a task names, matched
against file patterns in `load_when` by string alone, capped and never
raising. The stack-expertise step is mandatory in every code brief, and a
worker that finds it needs expertise mid-work looks it up, or names the gap
in a new `expertise_gap:` handback field so the caller can request
`research-scout` to build the node.
Reachability now follows the edges of nodes the index lists.

**Nodes are menus; leaves stay small.** The leaves, children and neighbours a
node lists are a menu: a session opens only the items whose one-line "load
when" serves the task. A branch node is that menu plus only the doctrine every
leaf needs. The delegation node is split verbatim into six sibling leaves,
engineering posture into five, design posture into four and verify into
three, so a typical task loads a fraction of each. A leaf ceiling of 170 body
lines holds new leaves, with a ledger of the existing oversized ones that can
only shrink.

**Four boundaries.** Inspecting a shared host never writes; a claim that a
change works cites the execution target or real CI; the graph outranks a
harness's default working style; no test is added only to turn a lint green.

**New checks.** agent-lint gains the effort rule. seed-lint gains the leaf
ceiling, the delegation split, the adopted rule homes (one owner per key, no
pointer to a moved key's old home), the two handback fields, the exact
bootstrap step 2 and a refusal of adopted rules still worded as pending.

**Protocols gain evidence rules, not new gates.** Grill gains a conditional
plan-approval ask (the cost levers the plant's doctrine defines and every
owner-only prerequisite, asked once) and a planned test-consolidation
increment. Verify gains the value-or-spelling question, the chronic-red mirror
of the vacuous green, and "a passed configuration is not an applied one".
Recover probes cheaply before theorizing and treats a permission refusal of an
owner-directed action as systemic. Deliver takes the metrics block after each
landed increment, with class, full-suite runs, serial waits and a quality line,
and stops a loop when only the owner can act. Canonize reads every handback
overflow note. New obligations are written as "before claiming X, show Y".

**Posture sharpened.** Failures leave their logs; a log is also a command
channel; merging to test is publishing; an override-only fix is borrowed, not
deployed; durable owner rules live in the graph, not in harness memory; a
load-bearing value is derived from its consumer; a run is identified by the id
its tool returned; every artifact carries one of three maintenance contracts.

**Linters fixed, with regression tests.** grill-lint ignores fenced examples,
reads a fenced field value as a value and fails an increment heading outside
section 9. spec-lint names the draft specs it did not check, warns when a
tested draft missed its promotion, and gains a print-only `--slice` reader
that uses the same fence rule. Two install tests no longer abort on a findings
exit that they meant to tolerate. The migration-date install test pins its clock, so
it no longer fails between local and UTC midnight.

**New corpus pages.** A portable, tested parallel suite runner that compares
failures by test id and fails closed on an empty or unreadable run. Tool
blueprints for a static config contract gate, N-way parity, test hygiene,
consumer link generation, a chained pipeline-run driver, a session cost
profiler, a registry digest resolver and a hashed-lock closure check. Library
surface pages for Node.js, PostgreSQL, Qdrant, Redis, Bandit, CycloneDX and a
hosted CI REST API, a new `cli` ecosystem for curl and git (ingest-library now
says where host-supplied tools live), and version-durable sharpenings across
the language, container, PyPI, NuGet and npm pages. A skill-corpus procedure
for triaging an unresolved required variable. Templates for a findings report
and an operator working-style node (an existing node kind), and a best-practices
shelf contract.

**Reach.** graph-lint, spec-lint, grill-lint and the docs scaffold are placed
only when missing, so existing plants receive their changes through graft.
agent-lint is different: the installer fast-forwards it on any re-install, so
after either a graft or a re-install it requires an `effort:` line on every
agent, the plant's own commissioned experts and light variants included.
Through graft, a plant also receives:
- `--plan` promotes an expertise node whose whole trigger phrase the task
  names, uncapped, on the per-prompt route hook too;
- a `load_when` piece with no whitespace that contains `/` or `*` now reads as
  a file pattern (a plant piece such as `CI/CD` becomes one);
- reachability follows the edges of nodes the index lists, so a plant's own
  `index.md`, which graft leaves untouched, reaches the new delegation leaves
  through its existing delegation row;
- the grill template's `Effort:` field is now a label, with a `Phase:` field
  and a `Design latitude:` row;
- a batch's questions go to a shared question file,
  `docs/graph/plans/<unit of work>/questions/batch-<N>.md`.

### Harvest log

```
# Harvest — from a grown plant — 2026-09-26
Harvested:   a rebuilt prose skill; doctrine sharpenings across delegation,
             five protocols and eleven method nodes; two linter fixes and two
             install-test fixes, each with regression tests; one tested
             portable tool and eight tool blueprints; nine new library
             surface pages and a new ecosystem, plus sharpenings across the
             library corpus; one skill-corpus procedure; three templates.
             No plant identity.
Generalized: every plant name, domain term, path, host, credential, finding,
             identifying count, stack fingerprint and version pin stripped;
             before->after held per candidate in triage.
Rejected:    candidates the seed already owned (the donor carried older
             copies of several seed files); per-stack expert agents (a stack
             gap closes as an expertise node); pinned version bulletins; the
             plant's application-specific rules.
Decided:     the owner decided the proposed rule changes; the adopted ones
             ship under SPEC-0005, built with the rules they introduce.
Held:        items listed for the owner's review (lifecycle-protocol splits,
             one template contract clarification, a minimum Python version,
             the wording of the real-CI rule) and the round's rulings the
             owner may still change (no kernel menu rule, the withdrawn
             leaf-list lint, the mutation scope reading, plant `effort:`).

## Seed integrity gate
- harvest.gate.agnosticism-floor: PASS
- harvest.gate.agnosticism-judgment: PASS after correction (reviewer); steward re-read at ratification
- harvest.gate.faithful-import: PASS after correction
- harvest.gate.availability: PASS
- harvest.gate.plant-untouched: PASS
- harvest.gate.self-consistency: PASS
- harvest.gate.clean-install: PASS
- harvest.gate.prose: PASS, genre exception recorded
- harvest.gate.minimum-sufficient: pending the steward
- harvest.gate.provenance: PASS
- harvest.gate.no-loosened-limit: PASS
- Version bump: 7.29.0 → 7.30.0
```

## 7.29.0 — a harvest: the front door in reader order, and host facts corrected (2026-09-24)

A grown plant was harvested back into the seed. What follows is the generalized
residue: no plant identity, no stack, no counts belonging to any project.

**README is rewritten in the order a newcomer reads it.** It answers what the
seed is, who it is for, what installing writes, what it costs and how to try
it, all on the first screen, and then how it works, why, what it does not do
and where to go next. The agent, skill and protocol catalogs, the tier prose
and the release narration moved out by link. Two README anchors were removed
with their sections, `#what-you-get` and `#try-it-and-what-it-costs`; a link
from outside the repository to either now lands at the top of the page. The
first-screen ceilings were re-measured and lowered: `FIRST_SCREEN_MAX_LINES`
from 100 to 53, and `FIRST_COMMAND_LINE` from 80 to 46.

**The manual gains a glossary and a table of what each control holds.**
`DOCUMENTATION.md` §15 defines each project term once, with its everyday
sense, and every other page links it on first use. §17 gives each mechanism
one row: what holds it, its ADR-0003 class, and what it misses. README's
limits section and the integration READMEs link those rows instead of
asserting enforcement in their own words. The three references open with
their definitions. Body-size and always-loaded figures have one home each and
are computed, not typed; a line that names one harness must now print that
harness's figure, not any live one.

**`tests/seed-lint.py` holds the front door.** SPEC-0004's 22 contracts are
checks over README, the manual, the references, `INSTALL.md` and the
integration READMEs, with a pending ledger that a release version refuses
unless it is empty. The prose floor runs once per file, and
`tools/gate-registry.py --lint` refuses a prose step that passes two files, or
any `--file=`, `--root` or `--glob` argument.

**Host facts corrected.** Hooks configured in settings run inside a subagent on
Claude Code: its tool calls fire the same `PreToolUse` and `PostToolUse` hooks,
so the seed's pre-Bash guard fires on a worker's Bash calls. What still holds
is narrower: no hook the seed installs carries the graph discipline or the
routing context into a worker's turn, or reads a worker's result, so the brief
and the handback block remain their only carriers, and the templates now say
exactly that. The spawn tool is named `Agent`, with `Task` its accepted alias;
`agent-lint.py` and `seed-lint.py` read either name, bare or parenthesized,
through one predicate, and refuse an agent file with no `tools:` line, which on
the host inherits every tool. The host's own nesting limit is recorded as a
harness-held ceiling separate from the seed's soft `max_spawn_depth`, and a
file written into an agents directory mid-session is picked up without a
restart except in the cases the delegation node names. A new check refuses
"hooks do not reach subagents" in shipped and front-door files. ADR-0003 gains
a dated amendment; its body is unchanged. The shipped agents keep `Task`.

**Disclosed redaction of append-only records.** Two records were edited under
the exception in `CLAUDE.md` Conventions (ADR-0011, proposed):
`docs/specs/SPEC-0003-per-prompt-injection.md` and
`docs/plans/grill-7.28.0-context-residency.md`. The class of token removed is
the node ids of the project the seed was harvested from; each span became
`[redacted]` and no sentence was reworded. The original text remains at tag
v7.28.0 and in git history. History was not rewritten, and published tags and
Releases keep it. This file was not redacted.

**The installer was unusable on macOS's own bash.** `install.sh` failed to
parse at all under bash 3.2 — the system `bash` on every default macOS
install — because `fill_plant_facts` captured a python heredoc's output
through a `$(...)` wrapper, and bash 3.2 misreads a heredoc nested inside a
command substitution once another heredoc follows later in the same script;
`install_github_copilot`'s three loops do. The failure surfaced as a plain
`syntax error near unexpected token '('` pointing at a line of Python regex,
for every adapter, before a single file was written — reproduced under bash
3.2.25 and 3.2.57. The heredoc now writes to a staged log file instead of
through `$(...)`; `tests/seed-lint.py`'s SINGLE_WRITER check gained the one
new write site the change added. A second, unrelated bug the same gate run
surfaced — `test-install-adoption.sh`'s `case_check_broken` passed an
indented first line to `python3 -c`, which Python itself refuses regardless
of host — is fixed alongside it.

```
# Harvest — from a grown plant — 2026-09-24
Harvested:   a front-door rewrite (README order, a glossary, an enforcement
             table, reference openers, one home per figure) with its checks;
             a per-file prose floor; a disclosed legacy-token cleanup; host
             facts corrected in method nodes, templates and both lints — no
             plant identity.
Generalized: every plant name, path, host, user, node id and identifying count
             stripped; the forbid list was derived outside the seed and never
             committed.
Rejected:    plant-local evidence ledgers, survey and triage records, and the
             ratification proposal (they stay outside the seed).

### Seed integrity gate (verdicts only)
- G1 agnosticism-floor: PASS
- G2 agnosticism-judgment: PENDING (steward, at ratification)
- G3 faithful-import: PASS
- G4 availability: PASS
- G5 plant-untouched: PENDING (steward, at ratification)
- G6 self-consistency: PASS
- G7 clean-install: PASS
- G8 prose: PASS, genre exceptions recorded for two legal pages, one spec and the template-shaped reference
- G9 minimum-sufficient: PENDING (steward, at ratification)
- G10 provenance: PASS
- G11 no-loosened-limit: PASS
- Version bump: 7.28.0 → 7.29.0
```

## 7.28.0 — context residency: the per-prompt hooks stop repeating what a session already has (2026-09-24)

**The Claude Code route hook now injects less than a third of what it did.**
Over the scripted 20-prompt session the harvest measured against, per-prompt
injection fell from 69,408 B to 22,301 B (−68%), and to 26,958 B (−61%) with
session resets at prompts 8 and 15. The hook keeps a session ledger of the node
ids it has already shown. A later prompt gets the pointer line, the full entry
line of each node new to the session, one `Surfaced earlier this session:` line
naming the rest by id, and only the peers not listed before. Every node the
router suggests is still named on every prompt. The full injection comes back
after any `SessionStart` (startup, resume, clear, compact, fork, or a source the
hook does not know), every 10 routed prompts, and whenever the ledger is
missing, unreadable, expired, oversized or from another session. The hook
never says a node was loaded or read, because it cannot know that; it knows
only what it showed.

**The refresh interval is 10 prompts, and the measurement chose it.** N = 5
gave 29,666 B without resets and 35,224 B with them; N = 20 gave 16,972 B and
26,958 B. N = 10 matches N = 20 once resets occur, and keeps a reminder at most
9 prompts away from a full injection. N = 5 cost more than 30% over N = 10 on
both runs, well past the 10% the plan allowed for preferring the shorter window.

**Multi-line prompts are no longer pasted back into the session.** The hook
stripped two lines of router output, so a prompt of several lines came back as
part of its own injection. A 6,010 B multi-line prompt used to produce a
10,070 B injection carrying the prompt verbatim; it now produces 3,653 B with
no echo. The hook removes the exact `task: <prompt>` prefix it expects, and
router output that lacks it is treated as a router failure and yields the
pointer line alone, so a secret pasted into a prompt is not duplicated. The
prompt now reaches the router as one `--plan=` value, so a prompt starting
with `--` cannot be read as an option. Prime Agent's extension had the same
echo and got the same fix.

**The mandate paragraph is one pointer line.** Each routed prompt used to
restate the kernel's FIRST MOVE and §0 tier table. It now says `Route first:
the kernel's FIRST MOVE and §0 apply to this prompt.` A new `seed-lint` check,
`check_hook_text_restates_no_kernel_rule`, derives the kernel's §0 cells and
FIRST MOVE steps from `core/AGENTS.md` and fails when either per-prompt surface,
or the new Prime Agent overlay section, repeats four words of them in a row or
names a tier.

**The ledger stays out of git and out of harm's way.** It lives at
`.cypress/session/<session_id>.json`. Installed plants do not ignore
`.cypress/`, so the hook writes a `.gitignore` of `*` into that directory the
first time it creates it and never edits a plant's own `.gitignore`. All
ledger I/O goes through directory descriptors that follow no symlink, a ledger
or directory owned by another user or writable by group or others is refused,
and garbage collection is bounded. `status-hook.py` resets the ledger on every
`SessionStart`. The threat model is in
[ADR-0010](docs/decisions/adr-0010-context-residency.md).

**Prime Agent gets the echo fix and the pointer line, and a surfaced set that
nothing enforces.** `route-extension.ts` keeps no state and still injects in
full on every prompt, so no saving in injected bytes is claimed for Prime
Agent. The `APPEND_SYSTEM.md` overlay gains a `## Surfaced nodes` section
asking the model to keep `_cypress_surfaced`, a Python set of the node ids it
has opened, in the session's IPython kernel, and not to re-open one whose
content is still in view. That is the owner's choice, and it is soft under
ADR-0003: model-kept, unenforced and unmeasured. The section costs every Prime
Agent session 350 B: its eager surface goes from 24,094 B to 24,444 B.

**Every other host's eager surface is unchanged.** Claude Code stays at
26,261 B. Shortening agent and skill descriptions to pointers was planned and
parked by the owner: `agent-lint` scores the agent `description`, and cutting
agent descriptions to 120 characters broke `--eval`. No pointer was shortened, so
none had to be lengthened back. opencode ships no per-prompt hook, so it has
nothing to dedup, and the gap is recorded in the host matrix. Codex and Copilot
are frozen and get nothing new; Copilot, which runs the Claude Code hooks
through `.claude/settings.json` and whose docs make the session id optional,
gets the full injection whenever it sends none.

**What stayed byte-identical.** `agent-lint --eval` output, and the two brief
templates every spawn carries, compared against the 7.27.0 release commit
`ac61a3f`. A spawned worker starts empty and receives no hook output, so it
sees exactly what it saw before. The harness-native selection measurement was
not run: neither the eager surface nor the first-prompt router suggestion
changed materially, since the only first-prompt change is the mandate
becoming the pointer line and the echo going away.

**The Residency Rule has a home.** `skills/context-router/SKILL.md` gains a
Residency section, fact key `context-router.residency`: text enters a session
once, at the lowest of four classes that serves it, and stays by reference
until a reset, with repetition across a spawn exempt. ADR-0010 records the
reasoning and stays `proposed` until the owner ratifies it.

**Also in this release.** Three contract slugs of the plant spec
`SPEC-0001-gate-assertion-floor`, lost from `tests/test-seed-lint.sh` when
7.23.0 renamed the cases that carried them, are restored as comments, so that
plant's `spec-lint` is green again. `check_spec_rows_name_their_contract` bound
a top-level function's scope to a single newline, so no top-level `seed-lint`
function could bind a green spec row; its anchor is fixed, with a planted case.
`SPEC-0003-per-prompt-injection` is `active` with 45 contracts, signed by
product, architect, tester and security.

## 7.27.0 — hosts sit in three support tiers, and `install.sh all` installs the maintained three (2026-09-23)

**`all` no longer installs Codex CLI or GitHub Copilot.** The owner set three
host support tiers, recorded in
[ADR-0009](docs/decisions/adr-0009-host-support-tiers.md): Claude Code and
Prime Agent are `first-class`, with feature parity as the target; opencode is
`supported`, keeps its install surfaces as they are, and gets a feature only
where the host carries it natively, with any gap recorded in the host matrix
instead of worked around; Codex and Copilot are `frozen`. `install.sh all` now
runs claude-code, opencode and prime-agent, in that order. The assignment lives
in three arrays in `install.sh`, the host matrix publishes it under a new
Support tiers section, and a new `seed-lint` check fails when the two disagree.
The same check fails on a tier row written twice, on a tool the installer
dispatches that sits in no tier, and on an `EVERY_HOST` list in the three
suites that keep every adapter under regression that drops a host.

**A frozen host still installs, and says it is deprecated.** Name it, as in
`install.sh codex` or `install.sh all github-copilot`, and it installs exactly
as 7.26.0 did, with one `DEPRECATED` line on stderr naming ADR-0009. The line
goes to stderr so `codex --print-config` still prints config you can paste.
Neither adapter changed apart from a notice in its README, and their suites
keep running as regression.

**A plant that already carries a frozen host is told when `all` skips it.**
If `.cypress/seed.json` records codex or github-copilot and the run is `all`,
the installer warns that the host was not refreshed and prints the command
that refreshes it, `install.sh all <host>`. The frozen host's files are left
exactly as they were, and the stamp keeps it.

**`install.sh all --check` still checks a plant that records Copilot.** Only
the Copilot views are generated, so they are the only thing `--check` can
check. When `.cypress/seed.json` records github-copilot, `all --check` checks
them as `install.sh github-copilot --check` does: a CI job that ran it before
this release still exits non-zero on drift, and the run prints the
`DEPRECATED` line because it acts on a frozen host. The not-refreshed warning
does not fire for a host the run checks. On a plant whose record lacks
Copilot, `all --check` has no subject, prints that no generated views are in
scope, and exits 0, so a CI job reading only the exit code is not handed a
silent green.

**Upstream Codex documents hooks, and the seed wires none.** A host research
pass found that Codex CLI now documents `SessionStart`, `UserPromptSubmit` and
`PreCompact` hooks, which the matrix's "no hook surface" line did not know. The
cell stays `unsupported`, which is still true of what the seed ships, and the
evidence line now says why: wiring hooks would be new work on a frozen host.
Copilot, frozen or not, still reads `.claude/settings.json`, so a regression
test now pins that the Claude Code route and status hooks fail open on a
Copilot-shaped envelope.

SPEC-0001 gains seven contracts and one failure mode for this behaviour, each
bound to its test. Its status stays `back-written` until the sign-offs `active`
requires are recorded, and ADR-0009 stays `proposed` until the owner ratifies it.

## 7.26.0 — a harvest: the gates a grown plant proved wrong, and two corpus entries fetched from their publisher (2026-09-22)

A mature plant was harvested back into the seed. What follows is the generalized
residue: no plant identity, no stack, no counts belonging to any project.

**The full gate was red on a non-Linux steward's machine, and had been.** Three
suites failed, and none of them in shipped behaviour. Two built their fixture
root with `mktemp -d` and compared that unresolved path against a value the code
under test deliberately canonicalises, so a symlinked temp root made a correct
answer look wrong; both now resolve the root where they create it. The third
captured a count through a `wc -l` that right-aligns on BSD, which the seed
already guards against in about twenty places across seven suites — that one was
the exception, not a missing rule, so it gained the existing idiom and no new
doctrine.

**`prose-lint` §19 contradicted the templates the seed ships.** A mandated
metadata block and the Given/When/Then contracts `spec-lint` requires are
written in exactly the bullet shape §19 watches for, so two shipped tools
disagreed over the same bytes and the losing side was the one with a spec. The
detector now separates the genres the way `mask()` already separates a table
from prose: a record's field does not close as a sentence, and a bold-label run
that does is still caught. The planted positive in the fixtures is untouched.

**A router floor asserted a safety margin it did not have.** Its comment claimed
tightening carried no risk to any installed project, while the floor is scored
against the roster a project has grown — so the first specialist a project adds
could take the gate down. The floor is now keyed to the roster it was measured
over, mirroring how the routing spec already keys its class floors to a corpus
that declares classes. **The recorded value did not move**; scoping is not
loosening, and nothing was blessed.

**A plan may no longer cite a decision that is filed nowhere.** The plan linter
already resolved library and contract citations in both directions; decisions
were the one identifier nobody checked, and the rule sat in a skill's list of
"judgments the lint cannot make" while naming only the direction that is
genuinely judgment. The mechanical direction is now a check beside its two
siblings, and the skill keeps a pointer rather than a second statement. A
decision not yet accepted is filed with the status that says so.

**Audit tools that reported the wrong defect.** A malformed citation was
reported as a missing file; a snapshot check reported a file it never looked
for; a token audit matched inside ordinary words; a schema check could not tell
a re-authored contract from a dropped one; an ordering prefix made a plant's
experts fail a name rule the seed's own roster does not obey; a graft audit's
day-granular date could not separate a run from its same-day remedies; a
preserved configuration value lost the comment that explained it; a drift gate
compared its own backups and was therefore unpassable after its first run. Each
is a code fix with a regression test, and each left the doctrine where it
already lived.

**An agent may now declare that one of the collections it reads has no subject
here.** A role that reads several collections got one verdict for all of them,
so a project holding the subject of some and not others had no honest status to
record. Absences are now per-collection, each carrying the reason and the paths
that establish it, under the same evidence bar as any other status.

**Two of these fixes make a gate quieter**, which is the shape of a weakened
gate and is said plainly here for that reason: a check that reported a file it
had never looked for now looks, and a name rule that failed an ordering prefix
now strips it. Both were reporting things they had not established. Neither
narrowing is taken on trust: each arrives paired with the case that fires the
gate on the genuine defect, so what shrank is the false positive and not the
catch. Remove the snapshot and the first still reports, with the resolved path
a reader can list; declare a name that disagrees with its file for real and the
second still fails. A narrowing whose true-positive half is not asserted in the
same change is a weakening with better manners.

**Doctrine the plant's operations proved, and the seed did not own.** A gate
found incapable of failing never worked, so the window in which its verdict
meant nothing is recorded beside it and the increments it appeared to authorize
can be re-read. A negative result is evidence about the subject presented, never
about a fresh equivalent submitted after it. A safety property held only because
a capability is missing is conditional, not structural. A component that redacts
a credential from its own output has made a claim about one channel and none
other. An alert nobody receives and no alert at all are the same outcome. A
recorded non-upgrade carries the condition it rests on and is re-measured before
that condition lapses. A page claiming a dependency is current names the version
and the support phase; those are two claims.

**Runbook templates gained the shapes an operator had to invent.** A preface
naming the facts that decide how the generic incident loop runs here; a closing
section recording the capabilities the operator does not have, each naming the
promise it shrinks; and, where a reversal capability does not exist at all, the
ordered chain of preconditions that would let it be written — so the gap is a
decision with an owner instead of a blank. A gate asserting artifact identity is
expected to go red after a correct reversal, and the expectation is edited in
the same change rather than widened to accept anything.

**Corpora.** One reusable-tool page (a blueprint, no script: the portable
implementation would need its own configuration parsing, and the corpus admits
an implementation only when it is self-contained); two one-sentence fold-ins
into pages that already owned their subject. A suggested-expert catalog entry
was drafted for a standing weakness register and then **withdrawn**: an
independent review found the boundary it drew against the offensive-security
role contradicted that role's own file, which already owns reachability, the
per-hole regression test, and ownership to a re-attacked close. The one idea
that was genuinely net-new — a hunting index, held beside the threat models and
the risk register, recording what to try next and what a proof would look like
rather than what is true or what is planned — landed in that existing role
instead. A ruled-out entry is kept, because the paths already walked are the
ones re-walked when nothing records them.

The seed also had no withdraw formula for its suggested-expert catalog at all:
three nodes told a session to check the corpus and none said where a page
lives, so every page in it was reachable only by a session that already had the
seed. The consuming node now states the path, as it already did for the two
other corpora it withdraws from.

**Two legal entries, both fetched from the official publisher in this pass.** A
provision on national identification numbers was extracted from the original and
the consolidated edition and compared character by character before it was
recorded, so the amendment trap is closed for it by evidence; its status came
from the publisher's own metadata. A supervisory-guidance opinion was retrieved
in full, its quotations anchored to numbered sections and pages, and its status
recorded as the open question it is — neither carried forward nor repudiated by
the successor body — rather than resolved by preference. **No existing grade was
upgraded.** A recorded retrieval blockage was found stale in the helpful
direction and recorded as such; the entries it affects keep their grades until
each is re-read on its own date.

**The library corpus took nothing.** Every candidate's durable core sat in the
sections the durability gate names as rejects, and stripping the version labels
off a migration diff does not make it durable — it makes it an undated migration
diff, the same fact with its provenance deleted.

**The seed's own release gained a mechanism.** A version shipped by hand-tagging,
and nothing published a GitHub Release when it did. `tools/prepare-release.py` —
seed-only, absent from the plant-facing manifest — now stages
`.github/RELEASE_NOTES.md` from this entry's own text, taken verbatim rather
than redrafted: the entry already passed canonize's humanizer pass, and a second
draft for the same reader would be a second home for one fact.
`.github/workflows/release.yml` reads that staged file when a `vX.Y.Z` tag
matching `manifest.json`'s version is pushed, and hands it to `gh release create`
unedited — it authors nothing, since CI has no access to the judgment
`skills/humanizer` and `skill-corpus/discardme.md` both require. The staged file
is discardme-shaped: produced at commit time, consumed by the pipeline,
superseded rather than deleted by the next version's run. Publishing the tag
stays a human decision, the same as any other push.

### Landing this in a project

Two new checks can turn a currently-green project red, correctly: a plan citing
a decision that was never filed, and a library index whose rows do not register
their pages. A machinery upgrade installing a rule a graph has never been linted
against is not the project's fault, so both now share one staged-adoption mode.
The plan linter already had `--warn`; the graph linter gains it here, with the
same meaning in both — every finding printed in full, exit code held back, the
check itself untouched. A window is the honest way to buy time; a quieter check
is not. Run the plain form once the window closes, since a gate left in `--warn`
is a gate that cannot fail. The pending-section vocabulary that decides whether
an index row registers a page is stated in the graph schema.

## 7.25.0 — frontmatter must parse under a strict-YAML skill loader, not only the lenient reader (2026-09-18)

The seed's frontmatter reader (`tests/frontmatter.py` and its byte-identical
copies, including the Claude Code integration's) splits `key: value` on the
FIRST colon and keeps the rest verbatim, so an unquoted value carrying an inner
`: ` (colon-space) reads fine. Prime Agent's skill loader parses SKILL.md
frontmatter as STRICT YAML, which reads that inner `: ` as a nested mapping and
REJECTS the whole block — the skill is silently dropped on one of two supported
hosts. Four shipped nodes tripped it: `skills/brainstorm-socratic` and
`core/method/prose-posture` (in `title:`), `skills/brainstorm-internal` and
`agents/tool-smith` (in `description:`). Their clauses are reworded so the inner
`: ` becomes ` — `, which both readers accept.

**New gate: `check_frontmatter_is_portable_yaml` in `tests/seed-lint.py`.** It
holds every SHIPPED node (protocols, method, agents, skills — the set
`machinery_nodes()` walks) to the two readers' overlap: an unquoted, non-list
scalar value may not contain `: ` nor end in a bare `:`. Templates and corpora
are OUT — an `_expertise.template.md` carries `{{ ... }}` placeholders that are
not YAML and are never loaded as a skill. Dependency-free, in the seed's own
style: it names the exact divergence rather than importing a YAML library.

The reworded `description:` on two nodes moved the always-loaded-surface
character counts `check_eager_surface` derives, so the published figures in
`README.md` and `documentation/host-capability-matrix.md` are updated to match
(26 259 → 26 261 on Claude Code / opencode / Codex, 24 093 → 24 094 on Prime
Agent, 31 903 → 31 905 on GitHub Copilot). Historical figures are left as-is.

**Same rule on the plant side: `check_frontmatter_portable` in
`templates/knowledge-graph/graph-lint.py`.** seed-lint guards the seed's own
nodes before install; graph-lint is what a PLANT runs, and it read frontmatter
through the same lenient reader with no portability check — so a node authored
by `grow`, moved by `graft`, or written by hand could carry an inner `: ` and be
dropped by a strict-YAML host in the plant with nothing catching it. The plant
linter now mirrors the check over every node (seed-installed and
`origin: project` alike), planted in `tests/test_graph_lint.py` and documented
as rule 20 in `templates/knowledge-graph/_schema.md`.

## 7.24.0 — each slow gate suite parallelises its own scenarios under one shared budget (2026-09-18)

7.23.0 made the gate's ~46 STEPS run concurrently, but the wall-clock floor was
then set by a few very slow SINGLE steps: `test-install-placement.sh` (~42s),
`test-seed-lint.sh` (~41s), `test-full-install.sh` (~30s) and four more, each
running its own independent scenarios strictly SERIALLY inside one step —
dozens of `install.sh` calls, or ~60 whole-tree lint runs, one after another.

**One shared concurrency budget, `tests/gate_pool.py`.** The knob and the
machinery now have a single home. `resolve_workers()` honours an explicit
`$GATE_JOBS` (clamped to `[4, 64]`); with no override the AUTO default is
`clamp(os.cpu_count() × 2, 8, 64)`. The gate is I/O-bound — each step forks
`install.sh`, copies trees and spawns python far more than it burns CPU (a
16-worker run drew only ~594% of 1600% CPU) — so oversubscribing cores overlaps
that I/O wait and is faster even on a 4-core laptop, where a 4→8 worker budget
nearly halved the wall time. The floor of 8 gives a small box that overlap; the
64 ceiling bounds a big box. The one knob is honoured by the top-level
dispatcher AND by every internally-parallel suite. A CROSS-PROCESS token pool (a counting semaphore
built from atomic `os.mkdir` slot dirs, under `$GATE_POOL_DIR`) caps the TOTAL
leaf subprocesses across EVERY suite that is parallel at the same moment to that
budget — so N parallel suites can never become `N × budget` installs on the box,
the `cpu_count²` explosion. Only leaf work draws a token; coordinators never
hold one while waiting on their children, so the pool cannot deadlock. When
`$GATE_POOL_DIR` is unset (a suite run on its own) the pool is a no-op and the
suite's own worker count bounds it. `tests/run-parallel.py` is now a thin
wrapper over this one dispatcher.

**Seven slow suites now parallelise INSIDE themselves, each still ONE registered
gate step.** Each splits into independent scenarios that build their OWN
`mktemp -d` target or a cheap copy of a shared read-only template, and emits them
to `gate_pool.py run`; every planted violation, install flag, assertion and
message is kept byte-for-byte, and each suite carries a red-on-break check
proving a regression still fails the gate naming the scenario:
`test-seed-lint.sh` (~41s → ~9s, one hermetic template, a fresh copy per check),
`test-install-placement.sh` (~44s → ~14s, distinct configs installed ONCE and
reused for read-only asserts), `test-full-install.sh` (~30s → ~6s),
`test-install-adoption.sh` (~22s → ~4s), `test-growth-audit.sh` (~20s → ~3s),
`test-unified-graph-install.sh` (~17s → ~9s) and `test-plant-state.sh`
(~15s → ~6s).

**Its own regression, `tests/test_gate_pool.py`.** Eleven cases pin the clamp
policy (floor 4, ceiling 64, cpu_count default) and the pool's bound — that the
TOTAL concurrency across a suite, and across two separate pool processes sharing
one directory, never exceeds the budget. The exit-code aggregation half stays
pinned next door in `test_run_parallel.py`, which drives the same dispatch path.

Nothing was weakened to go faster. `tools/gate-registry.py --lint` still
enumerates and classifies every step (now 47, with `test_gate_pool.py` added);
`gate_pool.py` is runner infrastructure, invisible to the step parser and
accountable in the registry's NON_STEP_GUARDS beside `run-parallel.py`. The
single whole-run `_seed_digest` snapshot and its EXIT trap are untouched, and no
scenario writes into the seed — each stays in its own temp. `GATE_JOBS=4` and
`GATE_JOBS=64` both run the whole gate green.

## 7.23.0 — the full gate runs its independent steps in parallel (2026-09-18)

`bash tests/run.sh` ran its ~45 gate steps strictly serially, and most of the
cost is the suites that install the seed into a temp target one after another.
On a warm 16-core host the whole gate took ~3m52s wall-clock, almost all of it
spent waiting on independent installs that share nothing.

**A parallel dispatcher, `tests/run-parallel.py`.** `tests/run.sh` still takes
its ONE `_seed_digest` snapshot before any step and compares it in the single
whole-run EXIT trap — that guard is untouched. It now records each
already-variable-expanded step command with an `add_step` helper and hands the
list to `run-parallel.py`, which runs them concurrently (`$GATE_JOBS` or the CPU
count), captures a per-step log, prints them GROUPED so a failure stays legible,
aggregates every exit code, and exits 1 naming each failed step. A naive
`cmd &` scheme would lose those failures; this does not, so `set -euo pipefail`
still aborts the whole gate on any red step. Every step stays a visible line in
`tests/run.sh`, so `tools/gate-registry.py --lint` still enumerates and
classifies all of them; the dispatcher itself is runner infrastructure, skipped
by the step parser and accountable in the registry's NON_STEP_GUARDS.

**Its own regression, `tests/test_run_parallel.py`.** The dispatcher's one
dangerous failure mode is a `cmd &`'s — a red step reported green. Eight cases
pin the aggregate exit code, the naming of failed steps, the all-green path, and
that a lone failure among many at high concurrency is never dropped.

Nothing was weakened to go faster: the serial `SPEC_BUDGET` prerequisite is
still computed before its step's command line is emitted, every installing
suite already isolates into its own `mktemp -d`, and the two run.sh-parsing
gates read a static file. Wall-clock falls from ~3m52s to well under a minute on
the same host, with every gate green.

## 7.22.0 — the Prime Agent overlay resolves each meta-loop phase to a model version (2026-09-17)

Prime Agent can pick a model *version* per spawn, on top of the tool-neutral
sonnet-class/opus-class split the seed protocols carry. Nothing told it which
version to pick per phase of `grow`, `harvest`, and `graft`, so the overlay
resolved every opus phase to the same top tier and over-provisioned the routine
authoring that runs behind a lint gate.

**A per-phase model table in the Prime Agent overlay
(`integrations/prime-agent/APPEND_SYSTEM.md`).** Each phase of the three
meta-loop protocols now resolves its class to a concrete version inside its own
family — never across families. Read-only survey is Sonnet 4.6; source-grounded
scouting rises to Sonnet 5. Opus work defaults to Opus 4.6 (routine authoring
behind a gate, about a third fewer tokens than 4.8); Opus 4.8 is spent on
judgment (triage, reconciliation, a 3-way merge, adversarial review); and Opus 5
only on the highest blast radius — an edit that lands in the kernel or a write
into a living plant. Because the installer copies the overlay wholesale into a
plant's `.prime/agent/APPEND_SYSTEM.md`, the table reaches every plant at
install / graft / growth time; existing plants pick it up on their next install,
not by a host-side edit.

**A tool-neutral pointer in `core/method/delegation.md`.** The model-class home
now states that a version-selecting host refines each phase's class to a version
at spawn, that the version policy is host-specific and lives in the host's
integration overlay, and that the class a phase uses stays owned by that phase's
protocol node — so no vendor version name leaks into the tool-neutral core.

The published always-loaded figure for Prime Agent moves from 21 717 to 24 093
bytes (README, host-capability-matrix), still far under the 41 600-byte eager
budget.

## 7.21.0 — the reference corpora learn a grown plant's container, proxy, and runtime edges (2026-09-17)

Harvested from a grown plant, and mostly a refusal: the plant had already been
harvested comprehensively one release earlier, so the survey ran against only
what it accumulated since, and rejected the whole operations, CI, and scan
surface as doctrine the verify protocol already owns at depth. What survived all
three gates was net-new **reference** knowledge the corpus pages did not yet
carry, plus a handful of one-line doctrine sharpenings.

**Sixteen library-surface facts, each a bullet on an existing corpus page.** The
container-runtime page gained the silent-failure edges a persistent host teaches:
a missing bind-mount source recreated as an empty directory so a file mount fails
at container creation and no restart policy fires; a create-time failure that
leaves no crash loop to notice; the capability-set reason `NET_BIND_SERVICE` does
not grant a non-root privileged-port bind; a dynamically-assigned address that is
reassignable across a restart, so trust belongs to a declared subnet and not a
resolved one; and a disk-usage tool that measures the wrong tree under the
containerd image store. Its compose tool gained the project-wide scope of orphan
removal (a subset invocation under one project name can evict what another
declared, and exit zero) and the unnamed-volume rename that silently starts on
empty state. The reverse-proxy page gained eight resolution and inheritance edges —
header inheritance is replacement not merge, a config test performs the socket
binds, a load-time hostname resolution that a runtime resolver avoids, and the
self-proxy loop a network alias creates. The managed-runtime page's
roll-forward pitfall, which over-promised that the runtime "floats to whatever
patch is present," was corrected: roll-forward governs build-time selection only,
and a missing shared framework fails the process at start.

**Five doctrine sharpenings into existing homes.** The no-worktrees rule gained
its sharper, measurement rationale — a second tree measures differently, so a
count taken there is not comparable, which is exactly the case a "just to measure"
worktree hides because no merge ever forces the divergence open. The verify
protocol gained the stale-artifact false green (a present, well-formed artifact in
a shared output root read as this run's evidence) alongside its existing
absence-reads-as-pass list, and the case where two honest dated readings of a
mutable system genuinely disagree and are two facts, not one error. The prose
posture noted that a mechanical detector fires on structure a genre mandates, so
that finding is advisory too, not only its vocabulary checks. The design posture
noted that two values equal only by coincidence are a hidden dependency that
splits silently.

**One suggested-skill page renamed for clarity.** The throwaway fix-review page
took the plainer name a reader recognises at a glance.

### Harvest log

```
# Harvest — from a grown plant — 2026-09-17
Harvested:   16 library-surface facts across four existing corpus pages (a
             container runtime, its compose tool, a reverse proxy, a managed
             runtime); 5 doctrine sharpenings into existing homes; 1
             suggested-skill page renamed — no plant identity.
Generalized: every plant/org/product name, host, port, path, credential,
             identifying count, stack fingerprint, version pin, CVE, and tool
             line-number stripped; before->after held per candidate in triage.
Rejected:    the whole operations/CI/scan surface (already owned by the verify
             protocol's green-is-not-evidence doctrine); a comprehensive
             managed-identity page (already owned); two already-harvested
             procedures and their post-harvest additions (present, some
             verbatim); all pinned specifics.

## Seed integrity gate (verdicts only)
- G1 agnosticism-floor: PASS
- G2 agnosticism-judgment: PASS
- G3 faithful-import: PASS
- G4 availability: PASS
- G5 plant-untouched: PASS
- G6 self-consistency: PASS (one pre-existing host-environment test failure,
  reproduced on the clean tree, unrelated to this harvest)
- G7 clean-install: PASS
- G8 prose: PASS (genre exception recorded — the corpus and method pages carry
  the seed's existing dash density; the rate is unchanged by the additions)
- G9 minimum-sufficient: PASS (every fold-back is a bullet or clause on an
  existing home; no new file)
- G10 provenance: PASS
- G11 no-loosened-limit: PASS
- Version bump: 7.20.0 -> 7.21.0
```

## 7.20.0 — knowledge-graph authoring learns where a grounded-idea best-practices page attaches (2026-09-17)

Harvested from a grown plant. The `knowledge-graph` skill (`skill.knowledge-graph`)
gained a durable authoring rule for a question the graph kept re-deciding by
hand: which node owns a `best-practices/` page whose subject is a discipline
rather than a language or file format.

**The rule, folded into the node contract.** A grounded-idea best-practices
page is a leaf like any other, and the only question it raises is which node
owns it: give it an `expertise.*` node when the subject is a stack element with
a pin home in `docs/graph/libraries/`; attach it to an existing `domain.*` node
when the graph already owns that concept's vocabulary and invariants (add the
page to that node's `artifacts:` and the departure's own words to its
`load_when:`, or the page is unreachable on the vocabulary a reader searches
with); author a new `domain.*` only when neither holds. Page shape and the
citation rule stay the shelf contract's (`docs/graph/best-practices/README.md`),
not this skill's — one home per fact.

**Two `load_when:` triggers** so the rule routes on the words an author types:
"which node owns this best-practices page, expertise node or domain node" and
"where does a new leaf attach, who gets the artifacts edge". `est_tokens`
re-measured to the seed's own value (2519 → 3045).

Provenance: harvested from a grown plant under `protocols/harvest.md`; the rule
is version-durable, project-agnostic graph-authoring guidance and names no
plant, host, or operator path. Gates: agnosticism floor (`tools/agnosticism-lint.py`)
PASS over both changed files; durability and non-redundancy judged (the seed
owned no attachment-decision home — `library-wiki` covers *when* to create a
best-practices page, `grow` covers the growth phase, neither owns *which node
owns it*).

## 7.19.0 — the seed's own agnosticism gate sees where a leak lands, and learns the operator-path class (2026-09-17)

The seed runs its own agnosticism gate against itself: `tests/seed-lint.py`
calls the shared `tools/agnosticism-lint.py` over the committed tree, so a
leaked project name, host address or operator path cannot ship inside a
component that claims to name no single project. That gate was decorative in
two of the ways `docs/plans/lifecycle-protocol-rework/slice-07-agnosticism-gate-covers-the-seed.md`
names, and this release closes them for the trees where an operator path had
actually reached the dev-plans.

**The scan now reaches where a leak lands.** Its roots gained `docs/plans` and
`tools`, and its named files gained `install.sh`, `DOCUMENTATION.md` and
`INSTALL.md`; the scan of every root now matches `*.py` and `*.sh` as well as
`*.md`. A hardcoded path in a script and a scratch note in a plan — exactly the
class the earlier `*.md`-only corpus scan never opened — are now inside the
gate. `tests/` stays out deliberately: it holds the gate's own violation
fixtures, and scanning them would fail the gate on its own RED cases. The
dangling-reference arm keeps its own narrower `*.md` corpus walk unchanged — it
is link integrity, not agnosticism.

**A fourth objective detector: the absolute operator home path.**
`agnosticism-lint.py` gained a `home-path` class alongside its host-IP, CVE and
forbidden-term arms. It flags a real operator home directory — `/home/<user>/`,
`/Users/<user>/`, `/root/<name>` and `C:\Users\<user>\` — the same objective
class as a leaked host address, matching the *shape* of a home path rather than
any one account. Generic documentation placeholders (`/home/user/`,
`/home/AGENTS.md`, a redacted `/root/` ellipsis, `C:\Users\Public\`) are
allowed the way the RFC 5737 ranges and loopback are, and a `/home/` embedded in
a URL host does not match, so a scanned tree stays quiet until a real operator
location appears. The detector is stdlib `re`, dependency-free, and importable,
so `seed-lint.py` reuses it rather than keeping a second copy.

**One-way door, and what is left.** Widening what a gate covers is a behaviour
change with a disclosure edge: a plant whose dev-plans or tooling carry an
operator path, or an in-scope leak the narrower gate never looked at, goes red
on the next run — a redaction to make, not a regression. This closes
slice-07's "Hole 1" and "Hole 3" for the plan and tool trees and adds the
operator-path detector; the broader closure it describes — `integrations/`,
`documentation/`, the `*_PROMPT.md` files, the `--forbid` and version-pin arms —
stays a later pass.

## 7.18.0 — the inventory owes evidence for what a project rests on, and gains a kind for what it is for (2026-09-17)

`KIND_PLAN` decided what a growth pass owes each thing the project is made of,
and its `domain` key — the ideas a project is built on — was the one key of
eleven that owed no grounding: `("domain", ([], False, False))`. The gap was
found by measurement, not argument. A pass retrieved 32 upstream documents for
the language, runtime, infrastructure and external-service rows and none at all
for the domain rows, because `lint_inventory` only reaches `UNGROUNDED` when
`grounding.required` is true, and for `domain` it never was. A plant was grown,
audited, and reported `coverage complete` while the subjects at the centre of it
had never been measured against anything published outside the project. See
ADR-0003.

**A `domain` row now owes what every other kind owes.** Its triple is
`(["best-practices/{slug}.md", "nodes/domain.{slug}.md"], True, False)`: a
grounded best-practices page whose citation resolves to a retrieved source, and
its own `domain.{slug}` routing node, with `grounding.required` forced true and
no per-row opt-out. The routing node rides in the first column rather than the
third, because the third mints `nodes/expertise.{slug}.md` and every domain slug
already carries `nodes/domain.{slug}.md` — two routing nodes for one subject
would break the graph's first rule, one home per fact. The tradeoff is
uniformity against honesty, and it takes uniformity deliberately: a scout who
found no outside literature must retrieve something or go red, because a
recorded judgement is prose a linter cannot grade.

**A twelfth kind, `objective`, records what the project is *for*.** Its triple
is `(["plans/objectives.md"], False, False)`, its rows inferred from executable
source with every prose purpose claim treated as a claim under test. Its
`grounding.required` is false, but that is not the opt-out: each row carries a
required `grounded_by` edge naming the `domain` slugs its expertise rests on,
and each of those rows now carries `grounding.required: true` by the change
above — so the objective is grounded one hop away, and every link in the hop is
mechanical. `lint_inventory` holds the artifact to naming the row: the one
artifact `plans/objectives.md` must carry a heading or table cell for this row
or it is `UNGROWN` (extending the `index_names` check that already learned this
lesson), and a `grounded_by` that resolves to nothing is `UNGROUNDED`.
`objective` stays outside `STAFFED_KINDS`, because the surface under it is the
domain its edge names, and that row answers the staffing question in its own
record.

**The migration is one-directional, and it is `do_plan` that carries it.** A
new obligation added to `KIND_PLAN` reached an already-planned plant through no
path at all: `grounding.required` was already present as `false` so the
`setdefault` was a no-op, and `expect` was already non-empty so the refill guard
never fired. `--plan` now raises a `domain` row's grounding from `false` to
`true` where the kind demands it, and unions the newly owed paths onto `expect`
rather than replacing it — keeping the hand-written artifacts the tool cannot
derive. It never lowers grounding and never drops a path, because lowering the
boolean would silently shed an obligation and replacing `expect` would discard
authored work. Every plant with a `domain` row and no grounding on it goes red
until the pages and nodes are authored.

**Prime Agent's subagent overlay gained a model-and-effort table.** Prime Agent
can select a model *version* per spawn where Claude Code cannot, so
`integrations/prime-agent/APPEND_SYSTEM.md` now maps task kind to model and
effort (watch/measure → Haiku/Sonnet at low effort; routine-behind-a-gate and
sourced research → Opus 4.6; design and one-way doors → the top Opus tiers at
high effort), with a resolution rule that reads the live selector through
`rlm.find_models` and falls back to the nearest-higher available version rather
than a stale pin. The always-loaded Prime Agent surface the gate bounds moves
from 20 914 to 21 717 bytes, updated in `README.md` and
`documentation/host-capability-matrix.md`.

**A row's plan is now held to what its kind owes.** `lint_inventory` iterated
the recorded `expect` and computed `owed` only to reject over-growth, never
asserting `owed ⊆ expect`, so a `KIND_PLAN` obligation added after a plant was
planned reached it through no path but `--plan` — invisible within a version.
It now emits a `BLANK` naming the row and the omitted owed path
(`its plan is missing …, which its kind owes`); the STALE stamp still catches
the cross-version case. This closes one of ADR-0003's two disclosed residuals;
the other, that the grounding gate cannot check a cited source *supports* its
claim, stays open in `docs/graph/evaluations/false-green-census.md`.

**The eager-surface budget was raised 32 000 → 41 600 bytes (owner decision).**
`EAGER_BUDGET` — the always-loaded per-session context bound — was widened by
30% and re-blessed into `tests/ratchets.json`; loosening a `max` ratchet is the
conspicuous, recorded edit the lock exists to force, not prevent. Measured
surfaces are unchanged and well under the new bound.

## 7.17.0 — a check opens the path it names, and a row cannot close by declaring itself closed (2026-09-17)

`raw_retained` decided whether a normalized source had kept its provenance by
scanning `docs/graph/sources/raw/` for a file whose stem matched the **page's**
stem, and it returned before it ever opened the path the page's `raw:` line
actually named. Both halves of that shipped. Four pages of a plant whose
snapshots were every one on disk were reported `UNJUSTIFIED`, because their
filenames came from the upstream document rather than from the page's slug; and
a page pointing at a snapshot that genuinely was not there passed, silently, on
a same-stem coincidence with an unrelated file.

The `raw:` value is read first now. Every path token in it — a maximal run of
`[A-Za-z0-9._/-]` that begins `raw/` and ends in a one-to-five-character
extension — is resolved under `docs/graph/sources/` and opened. A value that
names one or more tokens is decided by those tokens alone: every one must
resolve, and the sibling scan no longer holds a veto over a page that did name
something. A value that names none behaves byte-for-byte as before, because the
sibling scan keeps its own job — *this page named nothing, is a snapshot here
anyway*. Prose, bare URLs and backticked filenames without the `raw/` prefix
carry no existence claim and are never opened. Every finding prints the
filesystem path it resolved to, so `ls` on that exact string reproduces the
verdict.

**A citation's line number is part of the citation.** The resolver stripped
`:12` and `:12:5` and then forgot them, so `manifest.json:999999` — against a
file whose last line is 457 — was a reference that resolved. `cite_problem`
replaces the boolean and returns the reason instead: the path is not a file
inside the plant, or it holds fewer lines than the citation names, and the
`DANGLING` finding says which. Anchors (`path#section`) are still stripped and
not checked; there is no cheap check for an anchor, and inventing one is a
different job.

**A row that declares itself absent stops being exempt from the rest of the
row.** `lint_inventory` read an item's `status` and, on `ABSENT` or `UNKNOWN`,
`continue`d — past the planned-artifact check, past grounding, past staffing.
What `status` was meant to decide is *which* of reason/searched/blocker the row
owes, never whether the rest of the row is read. Measured on a real record: 30
rows set `ABSENT`, 57 planned artifacts deleted, and the tool still printed
`coverage complete`. A row is held to what it **declares** now, absent or not.
Two exemptions stay, deliberately and narrowly, because withdrawing them would
answer a question nobody has answered — what a row of a given kind owes *once*
it has established its absence: a closed row may still declare no planned
artifacts, and it answers the staffing question only where it declares core
significance.

**An audit of no rows is not a green.** The only non-empty guard in the tool
was a print on the `--plan` path, so emptying the `inventory` was the cheapest
possible `coverage complete`: nothing in a record can be wrong when the record
claims nothing at all. An empty inventory is a `MISSING` finding against the
record, naming the way out — re-run `--plan` and fill it from the scouts'
reconciled ledgers.

**And a collection row could close `UNKNOWN` and leave no trace at all.** The
branch the inventory reader has carried since the disclosure duty landed was
never grown in the collection reader. A collection closing `UNKNOWN` with a
named blocker becomes a non-fatal finding now, so it reaches the summary's
carried count and the `SILENT` check that puts every UNKNOWN in front of the
owner, instead of vanishing between them.

**`status-register.py` stopped answering for wherever it was run from.** Its
default scope was `.`, so the verdict was a function of where the caller
happened to stand, and a project that vendors another project answered for that
project's markdown too. The default is `docs/graph/` when there is one — the
set of files a plant declares this register speaks about — and the working
directory otherwise. A root the caller names with `--root` is honoured
verbatim: every exclusion below is a property of the scope the tool picks for
itself, never of one somebody declared, which is what keeps `--root` pointed at
a fixtures path able to prove the linter fires. On the default sweep only, a
`tests/fixtures/` pair at any depth is skipped, because a linter's own
deliberate counter-examples, counted as findings about the tree, teach a reader
that the tool cries wolf — and a tool nobody runs asserts nothing.

Its PASS line also says what the PASS covers. `230 file(s) scanned` read as 230
files certified when one of them carried a status; the verdict now names the
scope it read and whether that scope was declared or defaulted, gives the
status-carrying share the verdict is about, and states plainly that it says
nothing about the rest.

**The graph linter's version rule stopped at the frontmatter fence.**
`check_version_leakage` read the body only, so moving a pin up three lines was
a way to make the check stop seeing it. It reads the frontmatter keys where a
version token is an **assertion** rather than a routing handle as well —
`title`, `description`, `prevents`, `reason`, `scope`, `ends_when`. A key
nobody has classified defaults to routing, on purpose: `load_when: draft-07` is
a keyword a task is matched against, and a linter that breaks on the next key
somebody adds is worse than one that misses a key. Fenced and inline code stay
exempt, and a project-artifact revision directly before the token (`SPEC-12`,
`ADR-3`) is still a citation rather than a pin.

The version pattern also learned the undotted forms a standard is named by:
`draft-07`, `RFC 8259`, `STD 90`. *The wire format is RFC 8259* is the same
assertion as *json 2.7.2*, made in the vocabulary the standards bodies use, and
it went unseen for as long as a dotted-numeric core was required.

**And `est_tokens` measures the file a loader opens.** The budget was computed
over the body alone, so a node could carry a routing surface several times the
size of its prose and stay in band on a number describing less than half of
what it costs. Frontmatter counts now, and the out-of-band message says which
it measured.

**A spec's stated compatibility floor is checked against the code it
describes.** `docs/specs/SPEC-0001-install-placement.md` §5 read "POSIX shell
and `python3` only" over a tree whose 30 shell files every one declare
`#!/usr/bin/env bash`, and whose installer uses `set -euo pipefail` — an option
POSIX's `set` does not define. Nothing compared the claim with the shebang, so
a reader who believed it would write POSIX-only shell into a bash tree and find
out at runtime. Per the kernel's rule that a spec is never silently changed to
match code, §5 was corrected deliberately, the original wording is quoted in a
new §12 changelog on that spec, and its `status_date` moved with the entry. The
new `seed-lint.py` class reads the floor where a spec *states* it — the first
sentence of the `**Compatibility:**` bullet — and leaves alone every sentence
that discusses the distinction or records what the line used to say, because a
spec that RECORDS an old claim is not making it.

`tests/check-coverage-binder.py` anchored its `# exercises:` marker at column
zero, which was not a rule anybody wrote down; it was true only because every
case in the suite happened to be top level. The first case written inside a
function indented its marker along with the code it labels, the binder did not
see it, and the check it named read as unprotected. Leading whitespace is
allowed: the marker belongs beside the mutation it annotates, and where that
sits on the line is not the binder's business.

**The seed's own suite resolves everything inside the seed.**
`tests/test_agent_lint.py` preferred a host's `.claude/` copy of the tool and
`.claude/agents` as the roster, on the theory that the installed path is the
one a session runs. But that copy belongs to whatever the seed happens to be
checked out inside — a file the seed does not ship and cannot fix. Checked out
inside a grown plant, `bash tests/run.sh` aborted at its agent-lint step with
`golden corpus does not cover: [...]` naming an agent of the host's roster and,
under `set -e`, left every later step unrun. The suite reads the seed's own
`agents/` and the one `_routes.golden.tsv` that lives there, whatever sits
above the seed. The intent the preference served — home and installed
projection agreeing — keeps a live home in `tests/test-full-install.sh`, which
decides it against an install that gate builds; here the parity case skips with
its reason named, rather than passing vacuously on a single copy. Both roster
assertions name the roster they were read against and the rule that picked it,
and the suite prints that line once at import, because a green that does not
say which roster it read is a green about a roster the reader has not
identified.

**`CYPRESS_ROSTER_DIR`** is the one override, and it is written down here
because it is an operator surface rather than an implementation detail. Set it
and the suite reads that directory as the roster, verbatim — no fallback, no
substitution, and the two refusal guards that apply to the default apply to it
unchanged. Unset, the roster is `<seed>/agents`. It is recorded in
`DOCUMENTATION.md` §14 as well.

**The seed's own lint mirrored a budget it no longer shared.** `tests/seed-lint.py`
carried its own copy of the `est_tokens` rule, computed over the body after the
frontmatter, while `graph-lint.py` had moved to the whole file. A node could pass
the seed's gate and then be rejected by the linter the installer places, which is
the one direction a mirror must never fail in. It measures the whole file now and
names which it measured.

**The schema an author reads still described the old metric.** `_schema.md` told
whoever writes a node that `est_tokens` estimates "the node's own body" and is
checked "within 2× of the measured body size". Both sentences were true until this
release, and that file is the contract a human reads before any linter sees the
work. Corrected in all three copies: the seed's template, the plant's template, and
`docs/graph/_schema.md`, which is the one `tools/graft-audit.py` diffs for currency.

**`INSTALL.md` asked for a POSIX shell.** `install.sh` declares
`#!/usr/bin/env bash` and runs `set -euo pipefail`, an option POSIX's `set` does not
define, so a reader who satisfied the stated prerequisite with `dash` failed at
`:69`. The prerequisite now names bash, its 3.2 floor, and why. The regression check
that catches this class still scans `docs/specs/**` compatibility bullets only;
whether a prerequisite line is a floor claim a gate should assert is left open.

**The router could not reach the librarian for curation work.** `docs-librarian`
owns reconciling an index against what a collection actually holds, but nothing in
its `routing_triggers` said so in those words, and tasks phrased that way ranked
`research-scout` or `growth-scout` instead. Three triggers added, mirrored into
`documentation/agents-reference.md`, which `seed-lint` holds to the frontmatter. The
routing eval is unchanged at 98.4% contract consistency, with the same three
adversarial misses inside a budget of three.

**Upgrade note — verdicts move in both directions on an existing plant.** This
release makes `tools/growth-audit.py` fail things it used to pass. A `raw:`
line naming a snapshot that is not on disk now fails where a same-stem sibling
used to hide it; a citation whose line number is past the end of its file is
`DANGLING`; an empty `inventory` is `MISSING`; and inventory rows set `ABSENT`
or `UNKNOWN` are held to their artifact, grounding and staffing obligations.
Each of those is the defect surfacing, not a regression — the remedy is to fill
the record, never to loosen the check. `graph-lint.py` may newly report a
version pin that sits in frontmatter, and an `est_tokens` value tuned against
the body alone may fall outside the 2x band now that frontmatter is counted.
The seed's own `tests/seed-lint.py` now rejects a node whose `est_tokens` was
tuned against the body alone, matching the linter it mirrors. `status-register.py` run with no `--root` audits `docs/graph/` rather than the
working directory, so a sweep that relied on the old default has to name its
root. A long-form `docs/graph/sources/raw/x.html` written inside a `raw:` value
is deliberately **not** matched and carries no existence claim; that residual
is disclosed in the tool rather than fixed.

A plant stamped at an earlier seed reports `STALE` against this one until its
coverage record is re-planned and its stamp re-written by the installer. That
is the stamp doing its job, and the fix is the plant's re-plan, not an edit to
the record.

## 7.16.1 — a fragment of a path is a fragment too (2026-09-16)

The compound-fragment fix discounted the hyphen and nothing else, and the TASK
side of the same comparison already split on `-`, `/`, `.` and `*`. So the two
halves of one comparison disagreed about what a token is, and a piece of a path
spoke for the whole: `docs/graph`, in `protocol.grow`'s `load_when`, made
`graph` score exactly like a standalone word — the same shape that let `chain`,
taken from `agent.security`'s `supply-chain`, take the band on "our chain of
language-model calls loops forever".

Measured: 13 shipped path compounds across `load_when` and `routing_triggers`,
and `templates/knowledge-graph/node.template.md` ships
`"editing {{repo-or-path}}/**"`, so every plant is taught to write more of them.
Both routers discount every separator now. No corpus class moved — contract
60/61, paraphrase 4/18, adversarial 3 of 12 within its budget of 3,
unknown-domain 5/5 — which is the point: this closes a defect without buying a
row.

One exception, asserted rather than assumed: a node's OWN id segments are its
name. `expertise.ef-core` IS `ef-core`, and discounting that would make every
expertise child harder to select than the words that name it. A path written
inside a `load_when` phrase is a fragment; a node's id is not.

The knowledge router's descent got more precise as a side effect, and the test
that pinned the old behaviour was asserting the defect: it expected a child to
be descended into on `"net10"`, half of its own `net10.0` version token. It now
descends on the whole token, selects the same child, and `net10` still matches
at the fragment tier.

Also: `agent-lint.py` and `graph-lint.py` both carried a comment, shipped into
every plant, saying `seed-lint.py`'s `check_stemmer_sync` enforces the canonical
router blocks. No function of that name has ever existed. It is
`check_canonical_router_blocks`.

## 7.16.0 — the installer has one way to write, and the audit can see all of it (2026-09-13)

A plant edit to `.claude/route-hook.py` was destroyed by the next install. No
backup was left. And `tools/graft-audit.py` — the gate graft Phase 7 ratifies
on — reported *"zero backup files — nothing was overwritten"* and *"clean — no
plant knowledge overwritten, no customization buried."*

The verdict was inverted from reality, and it was inverted for a reason worth
stating plainly: the audit enumerates `*.bak-*`, so it can only see what the
canonical writer produces. A write that bypassed the writer was not audited
badly — it was invisible. The safety net reported safety **because** the defect
went around the mechanism the net observes.

`place_file` had been right all along, and about fifteen destinations used it.
Seventeen others reached the filesystem directly, through four different idioms
— twelve `cp`, one `cat >`, one `sed >`, three Python `open(..., "w")` — which
expand to **86 files** in an `install.sh all`. Every one of them destroyed plant
edits without a backup, wrote *through* a destination symlink (so an install
into one directory could modify a file in another), and ignored `--symlink`
while the flag reported success. The count matters less than the shape: nobody
added a second placement path on purpose. It accreted, one call site at a time,
each one locally reasonable, because writing a file is easy and the rules about
writing a file lived in a function someone had to remember to call.

So the second path is **removed**, not guarded. There are now three named ways
to put a byte in a target, and one writer underneath them: `place_file` for a
seed file with a plant twin, `place_generated` for content generated per target,
`place_if_missing` for the add-if-missing leaves a plant owns once placed. A
fourth, `place_state`, exists for the stamp alone and is the single recorded
exception to recoverability — it carries a fresh `installed_at` every run, so a
backup policy would leave one `.bak` per install for ever, which is precisely
the churn that buries the signal this whole change exists to protect. It is
still atomic, and still symlink-safe.

`place_kernel` stopped hand-rolling placement too, which is why `--symlink`
finally links the kernel. It had promised that in its own header comment since
the shared-kernel design landed; the code never had a branch that could do it.
So `--symlink` silently delivered a frozen copy of the one file loaded on every
session, while every file around it was correctly live.

**The audit can now classify everything the writer produces.** The adapter
machinery — hooks, extensions, settings, the Prime Agent overlay, the entry
prompt — maps to its seed source. Generated harness views map to the node they
were projected *from*, and get their own verdict rather than a byte comparison
against a file they are not a copy of: claiming `DELTA` there was a measurement
the tool could not make. And an `UNMAPPED` row no longer prints beside the word
"clean". A steward was being told both that something was unexplained and that
nothing was, and the second line is the one that gets believed. Unknown is not
green; it exits 1 and says `UNRESOLVED`.

**`--force` means one thing.** It suppresses the per-file warning and never the
backup. Its help text had described a prompt that does not exist, and that
folklore had since been *implemented*: the kernel's sibling branch skipped the
backup under `--force`, so the flag a steward reaches for when re-installing
over a customized plant was the flag that destroyed the body it replaced. Code,
help text, `place_file`, `place_kernel`, `place_docs_skeleton` and `INSTALL.md`
now all say the same sentence.

**A plant's record can no longer contradict its disk.** `--legal-corpus no`
over a plant carrying the corpus used to record `"no"` while sixteen pages sat
on disk, silently, exit 0 — and `agent.legal` answers from the corpus, not from
the stamp, so the plant kept reasoning from instruments its own record denied
having. The transition is refused, naming both honest ways out. Removing law a
plant may already have reasoned from stays the owner's act; nothing here deletes
a corpus. The completeness check also stopped counting `.bak-*` siblings as
corpus pages, which had made backups able to mask a real shortfall.

**Smaller things of the same kind.** The Codex snippet substituted the project
path through a `sed` *replacement*, where `&` expands to the whole match: a
target named `a&b` produced `…/a/abs/path/to/projectb/…` in all thirteen skill
entries, silently, and the snippet is what an owner pastes into their own
config. It is substituted literally now, with TOML escaping. `--check` reported
"views are STALE" when the generator had in fact *crashed* — a drift verdict for
a broken installer, with the error discarded. `graft-audit.py --help` answered
"unknown option". And `route-hook.py` walked up seven directories from both the
cwd and its own location and executed the first `graph-lint.py` it found: a
plant checked out inside another checkout ran the **ancestor's** linter on every
prompt, chosen by directory nesting. The walk stops at the project root.

Two suites hold all of it, and neither lists what it checks. `test-install-placement.sh`
**discovers** the destination set from a real install, because a hardcoded list
is how this class survived in the first place — the installer grew destinations
and no list was updated to cover them. Reverting a single `cp` turns it red and
names the file. `test-plant-state.sh` pins the stamp invariants that 7.15.0
repaired but left untested, including order independence, so they cannot regress
in silence.

Measured, before and after, over `install.sh all`: destinations that replaced a
plant edit with no recoverable backup, **86 → 0**; destinations that wrote
through a symlink to a file outside the target, **86 → 0**; files placed as
copies under `--symlink` outside the recorded exception list, **92 → 0**;
backups the audit cannot classify, **0 of 10**; backups on an identical re-run,
**0, unchanged**. The kernel was byte-identical at 7 564 bytes when this was
written; later slices in the same release took it to 7 742, still under the
8 000-byte budget.

**The routing metric now measures routing.** `--eval` printed `top-1 accuracy
100.0% (55/55)` and gated at ≥90%. The number was arithmetically true and
rhetorically false: 46 of those 55 tasks were a verbatim vocabulary subset of the
agent they select, because the corpus had been written from the triggers it
scores. Exactly one row shared under half its vocabulary with its target. A
corpus co-authored with the artifact it scores measures mutual consistency, and
calling that "accuracy" is the kind of claim this release exists to stop.

The corpus now carries a class per row and the classes are reported separately,
never averaged, each publishing the mean overlap it was measured at — so the
accuracy and the reason to distrust it arrive on the same line. A row labelled
`paraphrase` whose overlap with its target exceeds 0.80 **fails the gate**, which
makes "authored without reading the triggers" a checkable claim instead of a
promise in a comment, and refuses by name the two ways a held-out number gets
protected rather than earned: relabelling a trigger-derived row, or shrinking the
held-out set. The gate itself moved off top-1 and onto **confident-and-wrong = 0**.
An abstention spends a reasoning step; a confident wrong route arrives at the
orchestrator carrying a band the kernel tells briefs to cite *as evidence for
that specialist*.

Two router defects came out of measuring it honestly, and the interesting part is
that the recorded diagnosis was wrong. The prior analysis said HIGH was awarded
on near-ties and prescribed widening the margin. The actual confident-wrong —
"our chain of language-model calls loops forever and burns money" → HIGH
`security` — had a 5.5x margin, already far past the threshold. Widening it would
have changed nothing. `security` carries the trigger "assess the supply-chain and
secrets handling risk"; the tokenizer split `supply-chain` on the hyphen, and
`chain` then scored as a free-standing concept. Reduced to two words: `--route
"chain of calls"` → HIGH `security`. A fragment of a compound may now only match
at the near-match tier, on both sides of the comparison, and the rare-term IDF
bonus requires a full-strength hit rather than a graze — because "distinctive"
should mean a confident match is rare, not that a rare word brushed something.

Measured on the same twenty held-out rows, authored before the change:
confident-and-wrong **1 → 0**, abstentions **15 → 17**, confident-correct
**4 → 3**, contract consistency **55/55 → 54/55**. That is a trade and it is
reported as one. Removing the confident-wrong cost two correct confident routes,
one of them the single row in the old corpus that was *not* trigger-derived — the
one row that had been measuring generalization is the one the fix regressed. It
is left visible at 54/55 rather than relabelled to restore a round number.

**Every surface the seed measures, it now bounds.** `est_tokens` was checked for
honesty — within 2x of the real body — and never for a ceiling, so machinery
could grow without limit as long as it declared the growth accurately. An honest
number is not a budget. There is now a machinery body ceiling and a per-harness
eager-context budget, and both were proved to fail when violated rather than
assumed to work.

**And the ceiling immediately met the case against itself.** 1 000 lines was set
just above the largest node, which left `protocols/graft.md` with eight lines of
headroom — so the next edit to the protocol that carries the seed onto somebody
else's repository would fail the gate, and the obvious response was to start
deleting from it. Two things make that the wrong response. The router selects a
node from the `load_when:` triggers in the index and **never opens a body to
decide whether it wants the body**, so graft's 992 lines are read only by a
session already performing a graft — the cost a size ceiling protects against is
not paid at that position in the graph. And the defining defect of this release
was a graft that destroyed three plant customizations while the audit reported
*"clean"*; trimming a destructive-operation procedure to satisfy a line count
trades a data-loss risk for a token-budget one that does not exist.

`graft`, `grow` and `harvest` — the only protocols that write into a repository
the seed does not own — therefore answer to `LIFECYCLE_BODY_CEILING = 2500`.
Everything else keeps 1 000. It is a second ceiling and **not an exemption**: a
governing procedure nobody finishes reading fails the same way a truncated one
does, and "no limit" is how graft reached 992 lines without anyone deciding it
should. Recorded as [ADR-0007](docs/decisions/adr-0007-lifecycle-protocol-ceiling.md),
ratcheted like every other limit, and — because a named list is exactly what
failed three times in this remediation — proved rather than asserted: the general
ceiling is probed against the largest node it governs, *discovered* rather than
named, so it keeps binding when that node changes; a `LIFECYCLE_NODES` entry
matching no node fails loudly instead of silently exempting nothing; and at a
general ceiling below every lifecycle node, none of the three may be reported, so
the exemption is shown to be real rather than inert.

Measuring the eager surface per harness instead of in aggregate turned up
something nobody was looking for: **github-copilot pays 121 543 bytes (~30 400
tokens) before any routing happens — sixteen times the kernel.** All fourteen
skill projections carry `applyTo: '**'`, so every skill *body* is always-applied
context there, where every other harness reads only the descriptions. The seed
budgets its kernel at 8 000 bytes on the grounds that every session of every
plant pays it, and was meanwhile shipping 114 KB of always-on skill bodies to one
harness, unmeasured. It is recorded as enumerated debt with zero slack — the
number may shrink and never grow — rather than waived by raising a budget to fit
it. Narrowing that projection changes what an installed plant receives, so it is
the owner's decision, not this release's.

### The lifecycle protocols answer for themselves

ADR-0007 bought `graft`, `grow` and `harvest` room rather than demanding
compression. Room is not a plan, so their whole recorded history was mined first
— every release entry in this file, the plans, the ADRs, and the diff of every
commit that touched them — and the rework was written against that rather than
against a reading of the current text. The plan of record is
`docs/plans/lifecycle-protocol-rework.md`, a ledger with a child per slice.

**All three had grown the same way: one rule, written into N places.** Every gate
graft added since 6.12.0 had to be written twice in the same commit, once as
Phase 7 prose and once as an integrity-gate template row. Harvest carried each
Phase 4 gate in five places and the agnosticism rule in eight; the heading list
of that file is byte-identical across its entire git history while Phase 4 alone
grew 228% and everything else gained three lines. Grow has never shrunk in ten
commits. This is the growth engine, and it is exactly the defect these protocols
instruct a plant to fix in its own graph: `graft.md` tells a steward to "collapse
duplicate and competing homes into one" in a file that stated one of its own
rules four times.

Each protocol now has **one gate table**, every row carrying an id, what it
asserts, the command, what to do on failure, and its enforcement class. Phases
point at it. `tests/seed-lint.py`'s `check_gate_single_home()` holds the ids to
one declaration each, rejects a dangling pointer, and checks column count —
because a shell pipe inside a cell splits the row, and a check reading only the
last cell will validate a class sitting in the wrong column.

**The second finding is why the first one mattered.** Sorting every recorded
defect in these three files by who found it produces a clean split: defects found
by a person on a live run reached the protocol text almost every time, and
defects found by the seed auditing its own tooling landed in the tool and stopped
there. Twenty-eight of the latter. The sharpest: `protocols/graft.md`
instructed a steward that "the installer's backup behaviour is the safety net;
rely on it" — the exact assumption this release's defining defect falsified — and
the installer, the audit and three test suites were rewritten around that
sentence while the sentence itself was never touched.

**Both files that carried it had the same false claim.** graft and harvest each
said "a gate that runs but asserts nothing is a green lie; each check names its
command and result", and each said it directly above checks that named none —
three of ten in graft, five of eight in harvest. The claim is deleted. Its honest
form is the table's own columns: every check names its command, or names the
judgment and who owns it, and a blank cell is not a third state.

That required a fourth label. ADR-0003 is amended: **a protocol gate is almost
never `hard`**, because hard means the harness makes the wrong thing impossible
and no harness prevents a steward applying an upgrade, delivering a growth or
committing a harvest. `hard` is now refused outright in these three files. Some
gates no tool can check at all — whether an imported artifact kept the whole of
its donor's discipline is read by a person, and 7.15.0 recorded five defects
passing that one — so `judgment` joins the vocabulary, and a `judgment` row must
name its judge. Three labels for enforced things and silence about the unenforced
ones was itself a field implying enforcement nobody provides.

### Three writes that left the target

The rework's review found something outside the protocols. `install.sh` states,
as the basis of its safety argument, that "an install cannot modify anything
outside PROJECT_DIR". That argument covers `place_file` and nothing else, and two
destinations reached the filesystem by other means.

`record_instruction_migration` guarded on `[[ ! -e "$note" ]]`, which is **false
for a dangling symlink** — so the write branch ran and `cat >` followed the link,
creating the file at its target. `preflight_destinations` tested
`( -e || -L ) && ! -d`, which a symlink **to a directory** satisfies, so nothing
flagged it, `mkdir -p` succeeded, and every later write went through it:
`.cypress` symlinked out put the plant's stamp outside the plant. And
`fill_plant_facts` rewrites `docs/graph/index.md` in place, that being the one
destination the installer does not reach through `place_file`, with a call that
follows a link: a plant fact written into a file outside the target, exit 0, no
warning, no backup to find it by. The third was found by a review that hit its
own rate limit and stopped after the words "confirmed a real escape", without
saying which; it was located by re-deriving the search rather than by guessing
at the answer.

Both were reproduced before they were touched. The note path now moves a symlink
aside as a backup rather than writing through it, the same treatment `place_file`
gives a link object; the preflight refuses a destination symlink resolving
outside the target, and deliberately still allows one that stays inside, because
the invariant is about leaving the target and not about links. Pinned as **M10**
in `tests/test-install-placement.sh`, three cases, each verified red first.

### The checks that were written this release got the same treatment

Every new check shipped with a negative test, after a review found that two of
them had none — which is how their own holes survived to be found by a reader
rather than by the gate. `check_gate_single_home()` passed vacuously on a node
named in `LIFECYCLE_NODES` but absent from disk, so renaming `graft.md` made the
whole check report nothing. `check_protocol_reference()` could not see a field
stated twice in one section, because its capture stopped at the first non-field
bullet. The verdict-vocabulary check held both protocols to `growth-audit.py`'s
words alone, so `graft.md` could not name `GENERATED` or `UNMAPPED` — its own
audit's classifications — and an author wrote around the linter instead of
naming the thing; it is scoped per tool now.

`seed-lint` also used to abort with a traceback when a file it reads is missing,
losing every finding already collected. It reports and exits 1. A linter that
crashes on the tree it is linting says nothing about the tree.

`protocols/graft.md` lost its trailing newline to a hand re-wrap, and the author's
stated verification — reading the file — is structurally unable to find that.
`check_file_endings()` now looks.

**A judgment nobody owns is not an enforcement class.** Sixteen gate rows are
`judgment`, and fifteen named their judge in prose — which read as compliance and
was not checkable. One named none at all and read as though it did. Every row now
carries the literal marker `Judge: <who>`, and `check_gate_single_home()` refuses
a `judgment` row without it. The honest limit is recorded beside the check:
whether the name after the marker is a real, reachable judge is not verified, and
that is exactly why the marker is the contract rather than the prose.

**A gate command that died on a space and lied on an empty set.** Harvest's
agnosticism floor enumerated its files as
`$(git diff --name-only … | sed 's|^|--file |')`. A changed path containing a
space word-split under the unquoted substitution and the tool exited 2 on
`unrecognized arguments` — the gate did not skip that file, it died. With no
changed files the substitution contributed no arguments at all, so the tool fell
back to its default root of `.`, scanned an unrelated superset of the tree, and
printed `PASS`, which reads as "the changed set is clean". Both reproduced. It is
now a `git diff -z` plus `read -d ''` loop that is space- and newline-safe, and
whose emptiness guard does double duty: it stops the vacuous scan, and it keeps
the array expansion out of reach of `set -u` on bash 3.2, where expanding an
empty array is an error.

**Four review rounds.** Each found defects in the previous round's fixes,
including two fixes that restated installer behaviour inaccurately, which is the
defect class the whole rework exists to close. Where a reviewer was wrong it was
argued down rather than complied with: the `growth-scout` charter is correct as
written and widening its write grant to cover the boundary plan would break the
one-writer-per-file rule; `deviation` stays in the node-kind floor because
dropping it defers the failure to canonize months later, and deferral is the
worse of the two.

**The seed runs its own gate.** There was no CI at all: ~4 800 lines of tests and
eighteen checks, every one of them waiting for someone to remember. A project
whose thesis is that gates run before anything is called done had exempted
itself, and a discipline that is not applied to itself is a preference. The gate
now runs on Linux and macOS — two platforms deliberately, because the placement
contract is mostly about symlink semantics and that is exactly where the
platforms differ. There is no `pip install` step, and that is the contract: a
gate needing a package would mean something had broken the no-third-party rule.

Which is also why `tests/test_agent_lint.py` is now stdlib `unittest`. It needed
third-party pytest, so `run.sh` probed for it and announced loudly when absent —
but announcing is not failing, and the gate still exited 0 with a mandatory suite
unexecuted. 45 tests before, 45 after, plus 8 new ones pinning the routing
contract.

**Three linters stopped skipping in silence.** `prose-lint`, `status-register`
and `spec-lint` answered an unreadable file with a bare `continue`: no
diagnostic, no effect on the exit code. A file the gate could not read was
indistinguishable from a clean one. They now name the path and the reason and
fail. The same defect then turned up in this release's own new code — the
mislabelled-paraphrase check printed its complaint and exited 0 — found by
testing the gate instead of trusting it.

**Two claims corrected rather than implemented.** README described the
`produced_by` attribution as fail-closed; ADR-0003 classifies it detective
(post-hoc) and `protocols/deliver.md` records its `Stop` hook deliberately
unwired. The sentence was fixed, not the code: wiring the hook to make a README
true would be promoting a control to protect a claim. And README advertised "the
same `agent-lint.py` CI gate" while no CI existed anywhere — it now separates
what `install.sh` places from what an adopting project still has to wire.

**An install into a repository that already has a history.** The installer had
only ever been validated against pristine temp directories. Pointed at a target
where `.claude` already existed as a regular file, it ran the kernel and the
entire `docs/graph/` scaffold to completion and *then* died on a raw
`mkdir: Not a directory` — leaving a target with both root kernel files, a full
graph tree, and no `.claude/`. A half-installed plant looks installed, which is
the worst available outcome. A preflight now runs once before the first write,
collects every offending path rather than dying on the first, and is
adapter-scoped so installing one harness is not refused over a directory it will
never touch. The test asserts the contract that matters: not that the install
fails, but that the target is still **empty** afterwards.

The same release stops a quieter version of the same thing. Delete a node from
an installed plant's `docs/graph/protocols/` and re-install, and it came back
with no log line, no backup, no warning. Re-adding a seed-owned node is correct —
the seed owns its machinery — but doing it silently means the plant cannot tell
the fast-forward reverted a deliberate deletion. It now says so, and stays quiet
on a first install.

**Every gate says what it can still miss.** `tools/gate-registry.py` is derived
from `tests/run.sh` rather than maintained beside it, and refuses in both
directions: a step nobody has classified, and a classification for a step that no
longer runs. Each gate declares what it asserts, what it **reads**,
and which false green it remains exposed to.

The distribution is the finding. **Fifteen of the gates read only
`tests/fixtures/`** — they prove a linter works and say nothing about whether the
tree the seed ships obeys it. Reading `run.sh` by eye had suggested six. "The
gate exits 0" and "the seed complies with everything it checks" are different
sentences, and the distance between them is now a number. The registry
classifies itself too, honestly: it checks that a classification exists, not that
it is true.

**Five parsers, one input table.** Parsing this repo's frontmatter has five
implementations, because `graph-lint.py`, `agent-lint.py`, `status-register.py`
and the rest each install into a plant as a standalone file and cannot share an
import without changing the set of files every plant receives. So they get an
equivalence test instead of a shared module: one input table, all five driven
over it, loaded from disk rather than restated (a sixth implementation would have
been the worst possible fix).

It found eight divergences, and named the two that matter rather than smoothing
them. A `description:` with an indented continuation is now refused by every
consumer of the shared reader, with `status-register` the one recorded exception
that still truncates. And the claim that `graph-lint.py`'s tokenizer never
received the compound-fragment fix was, on review, **wrong**: `resolve()` scores
through `_split_terms`/`_strength`, which have it. The old `_tokens` survives
only behind `Node.routable_terms`, which nothing calls, and the test named for
the divergence compared that dead pair against the live one — so it passed while
being false, and could not have fired. It now asserts convergence on the path
the router runs, and reverting the cap goes red.

The lesson kept is about the shape, not the two instances: a test whose NAME is
a finding becomes a liability the moment the finding is fixed, because it then
pins the defect and reads as evidence. This one did exactly that, against a
function the router had stopped calling. What replaced it asserts the property
the routers must share, on the entry point each of them actually scores with —
so the assertion survives a refactor that moves the code, and fails if either
router loses the cap.

**A fourth round injected twelve regressions and the gate caught eleven.** The
twelfth was the same defect twice, and it was structural rather than a bug in any
mechanism: bloat `core/AGENTS.md` past its budget and raise `KERNEL_BUDGET` in
the linter, and the gate goes green; break a legal page so 25 entries fail their
citability contract and file those 25 IDs as historical `EDITION_DEBT`, and
`legal lint: PASS — 70 carrying recorded edition debt`.

Every budget, threshold and debt ledger here is a plain literal sitting in the
same file as the check it governs. The suite proves each one *can* fire, by
overriding it in memory; nothing proved the **shipped value** had not been
loosened to wave a real violation through. The doctrine forbids exactly this —
"never raise a budget so existing text fits" — and `EDITION_DEBT`'s own comment
says "a NEW entry may not join this list". Both were sentences, and only
sentences.

`tools/ratchet-lint.py` records every limit with the direction that counts as
tightening. A ceiling may fall and a floor may rise freely; loosening either
fails until `tests/ratchets.json` changes too — a separate, conspicuous edit to a
file that exists for no other purpose. It does not pretend to more than that, and
says so in its own docstring: nothing stops someone editing both files in one
commit; what it stops is a limit moving *silently*, inside a change that looks
like it is about something else. A tripwire, not a vault.

Writing it produced the sharpest bug of the release. The first version reported
`current=7600` while the file on disk plainly read `8_000`: Python validates its
bytecode cache on (mtime, size), and `8_000` and `7_600` are the same byte
length, so restoring the file within the same second replayed the stale `.pyc`.
For most importers that is a curiosity; for a checker whose entire job is to
report what the shipped values *are*, reading a cache would report a loosened
limit as unchanged — worse than having no check. It compiles from source text
now, every time. A tool that verifies constants, defeated by a constant-length
edit, caught by its own first run.

**A third round caught the one thing that would have made the new CI red on
arrival.** `${corpus@Q}` is a bash 4.4 parameter transformation and macOS ships
3.2 — and it sat in the branch that repairs a corrupted stamp, so on the mac leg
the code handling a damaged record would itself have failed with "bad
substitution". This repo already avoids `mapfile` for exactly that reason, with
comments saying so, and the construct got in anyway.

The same round found three checks narrower than the class each named, which by
then was the pattern rather than the surprise. Preflight reached one directory
level, so a read-only `.claude/skills/<name>/` fell through to the late check and
half-installed — it now walks the directories that actually exist under the
target, at any depth, because a list cannot keep preflight's promise that a
refusal writes nothing. The completeness sweep covered claude-code only, so
dropping `.prime/agent/APPEND_SYSTEM.md` or `opencode.json` still printed
"OK — 376 destinations". And the templates regression *crashed instead of
reporting*: `find` on a missing directory fails the pipeline under `pipefail`, so
`set -e` killed the test before its own diagnostic printed — exit 1, zero bytes
of output. A test that fails without saying why is barely better than one that
passes.

**A clean run was printing the word FAIL.** The gate registry's own regression
ran the real 34-entry roster against a two-line fixture, so every passing gate
emitted thirty "registry lists X but run.sh no longer runs it" lines and a
FAIL banner as routine noise. Never a false green — the suite still turned
genuinely red — but a passing run that prints the word a reader scans for teaches
them to skim past it. Zero now.

**And one reported defect turned out not to be ours.** Two confident-wrong routes
were flagged as surviving the compound work; checked against the pre-release
commit, both route identically there. They are a standing property of a lexical
router whose triggers contain ordinary English idioms, not something this release
introduced. Keeping a baseline copy to hand is what made the honest answer
distinguishable from the flattering one, and the flattering one would have been
"we caused these".

**A second review round found the worst defect of the release, and it was in a
fix.** `--legal-corpus yes --symlink` died every single time with
`legal corpus placed partially (0 of 16 pages)` while all sixteen pages sat
there, correct, as symlinks — the completeness check counted `-type f`. The
check written to prevent a partial corpus was the only thing preventing a whole
one, and it left a half-installed target behind. `place_tree` already carries
that exact lesson in a comment written for an earlier bug, and this code
repeated it at four sites. They are one guarded helper now, and the suite
exercises the corpus under both link modes — which no test had ever done.

The same round beat the honesty instrument twice more. Substituting two words in
a trigger lands at 0.67 overlap, under the 0.80 line, and four such rows moved
the held-out headline from 2/17 to 6/21 in silence; the threshold is now **0.50,
measured** — the genuine rows top out at 0.43 and the attacks start at 0.67, so
the line sits in the gap between two populations rather than at a round number.
And repeating one correct row twenty times reported **20 of 20**, a perfect
generalization score from a single example. Rows must be distinct now. Three of
this release's own tests broke on that guard, correctly: they had been appending
tasks the corpus already carried.

**The bigram feature introduced a confident-wrong, and the sweep that found the
rest of them was worth more than the fix.** `"double check the design time
constants in the config file"` routed HIGH to `security`: `design-time` is a real
compound only because `pentest` writes it in prose, and once admitted the prefix
fold matched it against `security`'s unrelated trigger word "design". Taking
every one of the roster's 60 compounds, writing each spaced into a neutral
sentence, showed 26 routing confidently — the good ones being an agent's own name
with a space, the bad ones all metaphors lifted out of description prose. An
inferred compound is now licensed only by a name or a trigger, matches only where
it literally appears, and earns no rare-term bonus. A compound the router
inferred can confirm a route; it cannot create one.

Also closed: a read-only *subdirectory* still produced a raw `Permission denied`
mid-install; the M1 completeness check enumerated graph nodes only, so skipping
`.claude/bound-hook.py` — the one hard-enforced control in the system — left the
suite green; a corrupt stamp silently reset a plant's recorded decisions, and an
out-of-domain value was carried forward while the log printed something else; the
kernel deviation notice could be bypassed by symlinking the kernel at a foreign
file; the spec test-mapping check understood Python citations but not the shell
ones `SPEC-0001` actually uses; and the gate registry — fixed twice by hand —
finally has a regression of its own, holding nine invocation spellings and both
refusal directions.

**Three independent reviewers were pointed at this release, and several of the
claims above did not survive them.** What follows is what they broke, because a
release that only reports the defects it found itself is reporting its own
blind spot.

`install.sh all --symlink`, run twice, produced **1, then 3, then 5** backups,
for ever. `place_kernel` decided which of `CLAUDE.md`/`AGENTS.md` held the kernel
by testing for a plain regular file — never true in symlink mode — so each of
the five adapters claimed its own destination and the pair flipped on every
call. The content stayed byte-identical, so nothing but `ls -la` could see it.
The idempotence claim above was asserted and false, because the check that
asserted it ran only under `--copy`. It runs in both modes now.

**"Every byte goes through one canonical writer" was also false**, and the spec
said so in a contract. `place_kernel` still places the sibling link by hand.
Worse, the spec argued that this needed no test because the safety sweeps would
catch a bypass "by construction" — a reviewer patched `place_file` to skip one
protocol entirely and the whole suite stayed green. The sweep discovers its file
set from what the install *produced*, so a destination the installer stops
writing is absent from the set and is never checked. Discovery answers "is
everything that got written safe"; it structurally cannot answer "did everything
that should be written get written". That second question now walks the seed's
own inventory, and the exploit fails by name.

**A spec certified a test that was never written.** `SPEC-0002` marked a
contract **green** against a test name appearing nowhere in the repository, and
two more contracts pointed at tests exercising a different scenario. Three real
tests now exist, and `seed-lint.py` greps every `§10` cell against the suite, so
a spec can no longer certify coverage nobody wrote.

**The honesty instrument was gameable twice over.** Two filler words appended to
a verbatim trigger copy dropped its overlap from 1.00 to 0.75, under the
threshold, and it counted as held-out evidence. And padding the held-out set
with twelve throwaway rows expecting `LOW` satisfied the row floor while
reporting "13 of 15 confident-correct" where the honest figure was 2 of 17 —
strictly worse than the shrinking the floor was written to prevent. Overlap is
now measured from both ends, because padding cannot lower how much of a trigger
a task has swallowed; and a row expecting abstention may not file itself under
another class.

Auditing that found **a contaminated row in the held-out set itself**: `"make
the failing test pass and nothing else"` is the contract row `"make the failing
test pass"` with three words appended, and it was one of only three rows the
held-out number rested on. Relabelling it cost a third of the headline, and the
floor moved **down** from 3 of 18 to 2 of 17. A floor that can only be lowered
by finding contamination, and raised only by measuring a better router, is doing
its job in both directions.

Also found and fixed: the legal corpus was invisible to `graft-audit.py`, so
editing any of its pages produced an unclassifiable backup *and* a false
"plant knowledge overwrite" on a seed-owned file. The plant's record could
contradict its disk without anyone passing a wrong flag — decide `yes`, lose the
corpus out-of-band, install another adapter, and the stamp still said `yes` over
an empty directory. `test-full-install.sh` leaked a complete install into `/tmp`
on every gate run, because a second `trap ... EXIT` replaces the first rather
than stacking. The gate registry saw 4 of 8 ordinary invocation spellings and
reported OK — a registry that cannot see a gate fails in the quietest way
available. And three of the new checks had no planted violation, contradicting
their own suite's stated contract; the first attempt at one of them passed for
the wrong reason and had to be rewritten.

One reviewer was wrong, and that is recorded too: asked to make `--force`
suppress the kernel deviation notice for consistency, the answer is no. `--force`
silences backup chatter. It does not get to mean "and don't mention what you
destroyed" about a deviation the plant deliberately recorded on the one file
every session loads. A test already pinned that, which is how the change was
caught before it shipped.

**A specialist the reference did not mention.**
`documentation/agents-reference.md` said "18 agents" and was missing `legal`
entirely — not just from a count, but from the summary table, the delegation
edge list, the model-class tally and the per-agent sections. The roster has had
nineteen since 6.12.0. A reader of the reference could not have known that
specialist existed. The same pass corrected an ADR list that stopped at 0004
while six are on disk, three corpus inventory tables that were between half and
a third of the real page counts, and an `--eval` methodology section still
describing one blended figure over a corpus that has since been split.

`agents/01-architect.md` had a related staleness with teeth: it still told the
architect to withdraw `legal` from the corpus "if the roster lacks it". The
roster has not lacked it since 6.12.0, and the real constraint is a different
one — architect's `delegates_to` is `tester` and `research-scout`, so the honest
default is a handback naming `legal`, not a spawn. A charter that describes a
condition which can no longer occur teaches the wrong move for the condition that
actually does.

**What the seed claims to be agnostic about.** The machinery is stack-agnostic.
The corpora are not, and now say so: `library-corpus` is 53% nuget and maven, a
.NET/Java estate, and the national layer of `legal-corpus` carries exactly one
jurisdiction. An adopter on another stack gets the machinery and populates the
rest through the ingest flow — which is also the artifact that delivers the
version-pinned pages the corpus rationale had been claiming for itself, while the
pages it actually ships are deliberately unpinned. Two promises, two artifacts,
now attached to the right ones.

And `documentation/host-capability-matrix.md` replaces "tool agnostic" with
twelve capabilities across five adapters, each cell classified in ADR-0003's
vocabulary and derived from the installers rather than from prose. It records
what the phrase was covering: GitHub Copilot is **degraded**, not at parity, and
Prime Agent's absence of a static roster is a different mechanism rather than a
missing one.

**Counts in prose drift while you are editing them.** `CLAUDE.md`'s gate count
went stale twice inside the same session that was changing it. It no longer
states one — it points at the tool that derives it. That is the same move as
the gate registry itself, and the reason both exist.

**A list of destinations was the defect, for the second time.** The preflight
that refuses a bad target worked from a hand-written list of the directories each
adapter creates — and that list drifted inside the release that introduced it.
`.github/hooks` was missing, so a target holding a file at that path still wrote
195 files before dying on the exact raw `mkdir: Not a directory` the preflight
exists to replace. Patching the entry would have fixed the instance and kept the
class: the list cannot be complete, since it also does not enumerate the fourteen
per-skill directories under `.claude/skills/` and could not without restating the
skill roster somewhere new.

So there are two layers now, and each promises only what it can keep. The
declared areas refuse before a single byte is written. Everything else — any
depth no list could enumerate — still fails with this tool's own error naming the
path, because every destination `mkdir` goes through one helper instead of
trusting the list. The test asserts both halves, and the list's honesty in the
other direction too: a directory it declares must be one the adapter really
creates, or the preflight is refusing over paths that do not matter.

This is the same lesson as `test-install-placement.sh`, which discovers the
destination set from a real install rather than listing it. A list of places
where something can go wrong is a guess about the future; deriving it is not.

**What a T3 costs, measured once, with the funnel losing.** The seed had no cost
model: seventeen of nineteen agents are Opus-class, every unit of doing is a
clean-context spawn, and nothing measured what that buys. So one task was run
twice from the same commit — the three-linter fix above — once with a brief
carrying the method (invariant named, red-before-green required, an eight-point
verification list) and once with the defect described in five lines and "tell me
how you know it works".

The unguided run used 11% fewer tokens, 20% fewer tool calls and 20% less wall
clock. It also found a **fourth** linter with the identical silent skip —
`tools/agnosticism-lint.py`, in the gate and installed into every plant — which
the guided run did not, because the guided brief said three and it verified three,
thoroughly. A brief precise enough to be checkable is also precise enough to bound
the search.

The fourth instance is fixed and pinned, which is how the measurement paid for
itself. Its skip had even carried a rationale — "binary or unreadable: carries no
prose" — while the tool's default glob is `*.md`, so the only thing it could skip
was a markdown file it had failed to read. A stale reason reads exactly like a
considered one.

The conditions are recorded with the number, because the task is small,
well-localized and highly specified, which is the shape that flatters an unguided
run, and because the comparison measures cost-to-first-delivery rather than
cost-to-correct — nobody has shown the baseline's fixes would fail if reverted.
It establishes that the overhead on narrow work is 10–20% rather than a multiple,
and that a tight brief has a recall cost no amount of rigour inside the brief
recovers. It is one observation and it will not be quoted as more.

**The seed specs its own two writing surfaces.** Kernel §3.1 says code without a
spec is in remediation mode, and the seed had none of its own.
`docs/specs/SPEC-0001-install-placement` and `SPEC-0002-routing-contract` now
cover the two places where it writes into somebody else's repository or makes a
quantitative claim about itself — 29 contracts, each mapped in §10 to a test that
exists and is green. Writing them found a defect in them: SPEC-0001 claimed
`--force` was covered by a suite containing no reference to `--force` at all.
That contract now has the regression it claimed to have. The corpora are
exempted in writing and for a reason: a corpus page is transcribed knowledge, not
behaviour, and a Given/When/Then over a statute restates the statute.

### The routers could not be reached by the words people type

`STEM = 6` in both routers carried the comment *"prefix length for the
singular/plural fold (test/tests, node/nodes)"*. It handled neither. The test
was one-sided — the **task's** word had to be at least six characters and had to
*prefix* a roster word — and a plural never prefixes its own singular, because
it is longer. Measured over the tree that ships: **32%** of the agent roster's
singular routing vocabulary and **39%** of the seed's `load_when:` vocabulary
scored zero against their own plurals, and the rest matched at half strength.
`agents`, `nodes`, `specs`, `risks`, `claims`, `facts`, `graphs`, `models`,
`flows` and `pages` all reached nothing.

Half strength was enough to change answers. *"our penetration test report needs
its citations checked"* routed to `pentest`; the same sentence ending `check`
routed to `devils-advocate`, because the trigger word is `check` and `checked`
scored zero against it. A route that turns on the tense of one word is not a
route.

Both routers now reduce **both sides** with one deterministic stemmer, so an
inflection scores as the word it inflects. The block is byte-identical in
`agent-lint.py` and `graph-lint.py` and `seed-lint` fails if they differ — these
two carry one scorer by copy, which is why the compound-fragment fix reached
only one of them, and why this fold was wrong in both files for four releases
with nothing comparing them.

A stemmer's real risk is a *false* merge, and no mechanical rule separates
`pin`/`pinned` from `rat`/`rating`. So every collision is enumerated in
`tests/fixtures/router/stem-collisions.json` and reviewed by a person; a new one
fails the gate until someone looks at it. It fired twice during this change and
was right both times.

Three things surfaced that were not in the plan. **Pronouns were scoreable
routing vocabulary** — `we` was already in three shipped triggers, so every task
saying "we need X" paid three agents a weight-2 match, and a trigger writing
`our` collected the *rare-term* bonus and sent "our chain of language-model
calls loops forever" HIGH to `security` on the strength of the word "our".
**A trigger grounded in its charter can still be wrong**: `scan` and
`signing keys` are both squarely security's, and both cost an adversarial row
immediately — a deploy pipeline's scan step is reliability's, and "signing keys"
reached "signed documentation" — so they were withdrawn and recorded as debt
with the measurement rather than an opinion. And **stale bytecode served a suite
measuring code that was not in the file**: `("ing", 3, 6)` to `("ing", 3, 7)`
changes neither mtime nor size, so the `.pyc` validated; the new suite compiles
from source text, as `ratchet-lint.py` already did for the same reason.

One more thing fell out of it. `documentation/agents-reference.md` mirrors each
agent's routing triggers *and* the golden rows expecting that agent, and gated
neither; its "Golden routing tasks" heading claims *every row expecting this
agent* and was listing only the original contract rows — 3 of `architect`'s 5,
2 of `legal`'s 7. A partial list presented as a complete one, in the file that
documents the roster. Both halves are regenerated from their homes, every row
now carries its corpus class because the classes are never merged, and
`seed-lint` fails if either drifts again.

Seven charters gained vocabulary their own bodies lean on and no task could
route to — `docs-librarian` had no `document`, `documentation`, `written` or
`record`; `security` had no `vulnerability`. 27 such words fell to 12, and the
remainder is a ratcheted ledger (`CHARTER_VOCAB_DEBT`) in which each survivor is
deliberate: `architect`/`legal` and `ui-ux-designer`/`criteria` would take a word
another charter owns by its own words, and `security`/`scan` is there because
adding it was measured and cost more than it bought.

Reducing both sides of every comparison costs something, and the number is
recorded rather than left for someone to discover: routing is **2.3x slower**
than 7.15.0, ~2.3 ms against ~1.0 ms per route, after a three-character prefix
prefilter recovered part of it. That prefilter is only sound while every stem
shares its word's first three letters, so that invariant is asserted over both
routers' real vocabulary and a constructed table — and it earned its keep on the
first run by failing on `added`, which the undoubling rule was reducing to `ad`.
`planning` → `plann` → `plan` is right; `added` → `add` already was. Undoubling
is now guarded, which fixes `ebbed`, `egged` and `adding` too.

Net, per class and never averaged: contract 55/56 → 57/58, paraphrase
2/17 → 4/17, adversarial confident-correct 3/12 → 5/12, adversarial
confident-wrong **3 → 2**. That last number is ratcheted, so it may only fall
again — and it fell without a trigger being tuned to a row.

**And it went back to 3 before this release shipped**, because the fall did not
survive review and the paragraph above does not get to stand as written. `down`
was the only directional particle missing from `STOPWORDS`, and a trigger added
in the same release made it df=1 vocabulary owned by `docs-librarian`: it was
donating half the score that carried one adversarial row to its expected target,
while simultaneously routing *"the checkout page went down for nine minutes"* to
the documentation agent at HIGH. A 2×2 ablation over the same corpus separated
the two changes and attributed the fall to the roster additions rather than to
the scorer repair claimed here. Closing the stopword gap kills the misroute and
returns the class to 3, which is a **loosening** — the owner's signature, not an
edit — and the full reasoning lives at the constant in `agent-lint.py`. The
router is not better than 3, and a limit that says otherwise is a limit bought
with a live misroute.

The corpus itself could not see any of this, and that is recorded rather than
fixed. Every golden row is written in the same base forms as the triggers, so 18
hand-derived inflected rows all passed **before** the fix as well as after, and
an exhaustive search over every single-word inflection of every contract row
yielded 22 verdict-changing rows of which 2 are grammatical English. A class of
18 rows where 16 pass either way is coverage to look at, not evidence, so the
class was thrown away, the two real rows were added as ordinary contract rows,
and the vocabulary is now measured directly and exhaustively by
`tests/test_router_reach.py` — 0% unreachable, ratcheted — instead of sampled
through sentences. The **baited-and-reworded** cell of the corpus is still
empty; filling it honestly needs an author who has not read the triggers, so it
is named in the corpus header and in
[the plan](docs/plans/router-lexical-reach.md) rather than faked.

### Four jobs the graph described and routed to nobody

The roster evaluation that answered U-40 found no duplication anywhere — the
highest routing-trigger overlap between any two components is 0.18, and
`prevents:` overlap peaks at 0.12. What it did find, once the owner pushed back
on three of its four recommendations, was the opposite defect: **work the method
believes is happening, with no owner**.

| The work | How the graph described it | Who it routed to |
|---|---|---|
| starting a new project from the seed | `protocols/from-scratch.md`, nine phases, complete | **nobody** |
| deliberating internally, no user in the loop | — | **nobody** |
| authoring a durable tool | `canonize` catalogs "any durable tool **it produced**" | **nobody** |
| choosing empty-repo vs existing-code | one conditional clause at `grow.md:555` | **nobody** |

[The plan](docs/plans/unrouted-work.md) carries all four.

**`from-scratch` was not missing. It was unreachable.** It installs the seed,
builds `docs/graph`, and runs to `deliver` — and the kernel never named it,
`install.sh` told every target ("empty" included) to "discover the project", and
`/initialize` forwarded unconditionally to `grow`, the protocol built for the
opposite case. The one link was a clause in Phase 1 of an 869-line file calling
it a sub-step "for intent discovery", which misdescribes a nine-phase workflow
that ends at `deliver`.

Measuring it before touching it was worth the hour: `from-scratch` **invokes and
does not duplicate**. Against all eleven nodes it adopts it restates **1.0%** of
its own prose; against `grow`, **0.0%** — zero identical sentences, zero shared
8-word shingles out of 1 006 — at 18% pointer density against `grow`'s 2%. So
there was no content to reconcile, and the inversion is the finding worth
keeping: **the unreachable protocol is the well-factored one.**

`initialize` now **forks** — source to scout → `grow`, empty → `from-scratch` —
instead of aliasing `grow`, and the kernel names both arms. `from-scratch` owns
its entry, Phase 2 verifies an already-installed skeleton instead of assuming it
creates one (the documented route now arrives *after* `install.sh` has run), and
`skill.from-scratch-bootstrap` folded into it.

**Brainstorm split by audience.** The only brainstorm the seed had could not
exit without explicit user confirmation, so CYPRESS generating options *against
itself* had no home. The two modes share a name and almost nothing else — the
nine-question cap, the pacing and the convergence checklist are meaningless with
nobody to question — so `brainstorm.mode-selection` now picks, the socratic mode
reaches the owner through `skill.humanizer` (which it had never declared), and
`skill.brainstorm-internal` runs on preconditions and kill conditions instead of
questions, because a session brainstorming against itself produces one real
option and two strawmen.

**Toolcraft was doctrine filed as a protocol, and it is now three things.** The
rule (`skill.toolcraft`, read by every session), the author
(`agent.tool-smith`, spawned mid-task when a recurrence is noticed), and the
cataloging (`protocol.canonize`, once, at close-out). Canonize's "no separate
toolcraft spawn" was always about *cataloging* and is narrowed, never reversed.
`rule.toolcraft` moved to a skill rather than the agent deliberately: seven of
the eight kernel rules live in protocols and one already lives in a skill, but a
rule whose only home is a specialist's charter is invisible to every session
that never spawns it. `toolcraft.bounded-execution` went to
`method.engineering-posture`, where an execution discipline every session needs
belongs.

The tool-smith's scope is the **plant's** operations, never seed or graph
machinery — the test is what a tool operates *on*, not who asked — and refusing
below its bar is a normal outcome of the charter.

**Two regressions the new agent caused, both fixed at the cause.** Adding a
20th agent is not free, and the gates said so twice:

- `keep` in "we keep writing this same script" is a high-frequency English verb
  whose dominant sense is unrelated to the trigger's. It took two paraphrase
  rows to HIGH `tool-smith` — "can we **keep** European customer records on a
  server in Virginia" routed to a tool-builder. Reworded.
- More interesting: **one incidental word in a description demoted a term for
  the whole roster.** "plan-of-record" pushed `record` from df=3 to df=4, across
  the `weight 2 → weight 1` boundary, costing `architect` two points on an
  unrelated adversarial row and dropping it under `FLOOR = 13`. The agent never
  entered that ranking; it changed the arithmetic everyone else is scored by.
  IDF is global, so every roster addition reweights every term — worth knowing
  before the 21st agent.

Both were fixed by changing the cause, never the budget or the corpus. As
shipped, per `agent-lint.py --eval --dir agents` over 96 rows: contract 60/61,
paraphrase 4/18 with **zero** confident-wrong, adversarial 4/12 with 3 (budget
3, zero slack), unknown-domain 5/5. The adversarial figure moved after this
paragraph was first written, for the stopword reason recorded above; the live
numbers are what the tool prints, and this line is a transcription of it.

Net: **14 protocols, 15 skills, 20 agents** — two hollow-or-unreachable nodes
gone, two unowned jobs given owners, and the front door gaining the branch it
never had.

### The number that judged the roster was counting how much we talk about things

U-40 asked whether any of the 19 agents, 15 protocols or 14 skills merges or
retires, and the evidence gathered for it scored each component by how often its
name appears across the method surface, labelling the low scorers *thin*.

Re-derived against routing demand — rows in `agents/_routes.golden.tsv` that
expect that agent — those two columns give Pearson **r = 0.17** across the 19
agents. They are unrelated, and not by accident: a name-occurrence count
measures how much **other** prose has to talk about a component, which peaks
where a boundary is contested and bottoms out where it is clean.
`devils-advocate` carries seven golden rows, tied for the most in the roster,
and was labelled thin on eight mentions. Three of the six agents flagged thin
sit at or above the roster's median routing demand.

It was also unreproducible. The record named no surface for the count, and an
exhaustive search over all 1 023 combinations of ten candidate surfaces
recovers at most **3 of its 19 values** — so nobody could re-derive it and
nobody could tell when it went stale. Two of the golden-row counts printed
beside it, which *can* be checked, had already drifted inside one session of
editing the corpus they count.

The plan of record for the evidence was to publish it as a table under
`documentation/`. That would have been the roster's fourth home, alongside
`manifest.json`, the kernel roster line and the reference pages, in a repository
whose governing rule is one home per fact.

So the justification went into the components instead. Every one of the **59
machinery nodes** now carries `prevents:` — the failure its own absence
produces, the counterfactual rather than the charter — enforced by `seed-lint`,
which rejects one that is missing, too short to name a failure, or `title:` and
`description:` restated in the future tense. `python3
tools/roster-justification.py` derives the table on demand, reading every column
out of the node that owns it, and prints **evidence of use** and **class** as
absent rather than guessing them: the only honest signal for use is usage, usage
happens in grown plants, and class is a conclusion that cannot be sounder than
the evidence row above it. The name-occurrence count and its *thin* label are
retired. [ADR-0008](docs/decisions/adr-0008-roster-justification-lives-in-the-node.md)
records all of it.

The linter can tell that a `prevents:` exists and is not a restatement. It
cannot tell whether it is true — `tools/gate-registry.py` now records that as
`seed-lint.py`'s **semantic** false green, where the step had previously claimed
to produce none.

Writing 59 counterfactuals turned up a defect the count had never reached:
`protocols/initialize.md` carried no `peers:` at all, making it the only
machinery node with no edges in either direction, inside a graph whose router
traverses edges. Its charter is "delegates unchanged to grow" and that edge did
not exist. Fixed, with its `documentation/protocols-reference.md` mirror.

**The merge/retire question itself is still open, and stays open.** Nothing in
this repository can settle it; that was the one part of the superseded evidence
that held up.

### The ledger that said it was authoritative had never closed a row

`docs/plans/grill-7.15.0-remediation.md` opens by saying it is the authoritative
ledger, updated at the close of every slice, and that a ledger unchanged after a
slice is a defect in the slice. Eighteen slices landed and its status column
still read `open` for U-01 through U-33. Closure existed — in the eighteen slice
records, which is a second home with the authoritative one stale.

It has a disposition now, in §1.3, and the interesting part is the vocabulary it
needed. `closed` was not one status but two: **twenty-two entries are closed with
a named regression that goes red when the fix is reverted, and thirteen are fixed
with nothing that notices if the defect comes back.** A reviewer confirmed the
second class by reverting U-10 and U-11 in place and watching the full gate stay
green. Five of the thirteen are prose, which is unpinnable here by construction —
`prose-lint.py` reads two real files in the whole gate, already classified
`coverage` — but two are worth a decision: a host capability matrix nothing
re-derives, and `.github/workflows/gate.yml`, which runs the gate on two
platforms while no gate step asserts it exists.

**And five ledger entries had been referenced for an entire remediation without
ever being stated.** `U-34…U-42` was written as a range — one row, one status —
and a range is not an enumeration: it defers and re-verifies members nobody can
name. Exhaustive search finds no finding text anywhere in the tree for U-35,
U-37 and U-39, and none for U-38 beyond `§2` row 13 promising it to a slice that
delivered only its partner. The range is expanded into nine rows, and §1.2
states all five. Two are reconstructed from evidence the tree still carries
(U-34 from SPEC-0002 and the HANDOFF's Decision D, U-38 from its slice
assignment). **Three are recorded as gaps rather than recovered**, in those
words, with reopen conditions that strike them at the next ledger review if the
source analyses never turn up. Nothing was invented into the place where an
original stood.

Three more numbers were corrected where they sat in prose rather than where they
are derived: §7.3 of that ledger published three corpus classes and a gating
sentence reading "confident-wrong = 0 in every class" while a fourth class,
`adversarial`, carried every confident-wrong route the seed can demonstrate; two
plan status lines quoted gate-step and ratchet counts that had each moved twice,
and now name `gate-registry.py --summary` and `ratchet-lint.py --show` instead;
and the lifecycle rework's budget table did not reproduce against the tree it
describes. ADR-0007 is append-only and keeps its text, so its claim that 2 500 is
"roughly 2.5× the largest of the three" is corrected in a dated amendment: it is
**1.8×** against a 1 384-line `graft.md`, and since `grow` (875) and `harvest`
(922) are both under the general 1 000-line ceiling, the exemption that ADR
grants currently binds exactly one node, at 55% of it.

## 7.15.0 — the roster a session enumerates is the roster the graph holds (2026-09-13)

`docs/graph/agents/` has been the one home of every agent since 6.0.0, and the
tool directories under `.claude/`, `.opencode/`, `.codex/`, `.prime/` and
`.github/` have been described — in this installer's own comments — as
"projections of it". They were not. Every adapter copied `agents/*.md` **out of
the seed**, so the projection was a projection of the seed's roster, and an
agent a project commissioned for itself reached the graph and stopped there.

The failure is quiet in the worst way. The node is on disk, it lints, it is
routable, the router will name it — and then the session cannot spawn it,
because the harness enumerated its roster at start-up from a directory that
never received it. A project can commission an expert, register it, route to it
and never once be told that nothing can call it. Skills had the same hole from
the same line of code, and the withdraw contracts in `harvest`, `toolcraft`,
`skill-corpus/README.md` and the librarian's charter had all quietly written the
hole down as if it were the design ("install.sh projects only the seed's own
skills — a skill authored in the plant projects itself").

Adapters now project **from `docs/graph/`**, after placing it. `project_agents`
and `project_skills` replace five hand-rolled copy loops, the graph is
established first in every adapter, and the four documents that described the
old behaviour say the new one. A project's own agents and skills reach every
harness it runs, which is what "one home, and projections of it" always meant.

**Two more installer defects, both of the shape "a re-run knows less than the
tree it is re-running over".**

- **The seed stamp merges; it never narrows.** `.cypress/seed.json` records what
  a project *carries*. Installing one adapter into a project that already runs
  five used to rewrite the stamp with that one adapter's facts — dropping the
  other four adapters and their projection paths, forgetting the version the
  project came from, and resetting the owner's corpus and jurisdiction decisions
  to `undecided`. Those are decisions, not flags: silence on a re-run now
  inherits them, and only `undecided` is ever overwritten by silence.
- **A fast-forwarded kernel says what it discarded.** The kernel is the one
  artifact loaded on every session, so a project that recorded a deliberate
  deviation on it has that deviation only there. The fast-forward is still
  right — a stale kernel is the worse failure — but it was announced with the
  same generic "backed up existing file" line as any other write. It now names
  the overwrite in the kernel's own terms, names the backup as the recovery
  path, and says outright that a recorded deviation is not in the new body.
  `--force` no longer skips that backup: it is the only copy of what was there.

**The amendment trap is a gate instead of a paragraph.** `legal-corpus/_schema.md`
has always been categorical — an entry that does not say whether its text is the
original or the consolidated edition is non-citable — and nothing enforced it.
An unamended reading of an amended instrument reads exactly like a correct one,
which is the whole reason the rule exists and exactly why prose could not carry
it. `legal-lint.py` now requires every entry on an amendable instrument to state
its edition. A judgment is not amended, so the decision corpus is exempt
structurally rather than by enumeration — though a regulator's determination
published alongside legislation sits on a legislative page and is carried by the
ledger like any other entry. The entries that predate the check are enumerated in a dated
ledger rather than waived, so the debt is countable, a new entry cannot join it,
and an entry that later states its edition is reported until its row is struck —
the ledger only shrinks.

**A portability claim is a gate.** `tool-corpus` pages may declare
`Stability: portable`, meaning code an adopting project runs as-is. Nothing
checked that the code compiled, let alone ran. `tests/test-tool-corpus.sh`
compiles every embedded implementation on a page that claims portability and
executes the behaviour each such page exists for. Code nobody has run is a
claim, not a tool.

**Two gates that could not run, and one that lied about why.** A
`sed -i EXPR FILE` in the growth-coverage suite is GNU-only; on a BSD `sed` it
reads the expression as a backup suffix and the file as the script, so under
`set -e` the suite aborted there and every assertion below it went unrun. And
the agent-lint regression was invoked with an absolute path, which let the test
runner settle its collection root on an ancestor directory and then fail to
match the very file it was pointed at — a hard error, before a single test ran.
Both are fixed at the invocation, not papered over with a skip.

**Doctrine sharpened in the homes that already owned it**, no new file and no
new kernel byte:

- `protocols/verify.md` — a per-case harness that stops at the first failing
  assertion reports a **lower bound**, not a total, so a fix-and-recount loop
  reads as convergence while the real count is unknown; and a check recorded
  `discovered` or `absent` among `executed` peers does not inherit their
  standing by sitting next to them. Also: establish a control's wiring by
  following the invocation chain, not by searching the repository for the gate's
  name — automation can be defined in a different repository than the code it
  guards, and a gate can be invoked by a hook that never names it.
- `protocols/test-first.md` — two corollaries that decide whether a mutation
  result can be read at all: confirm the mutant actually rebuilt (a toolchain
  that caches on a cheap staleness check can run the old artifact and call the
  mutation survived), and an exact-match membership check needs both a
  prefix-extension and a suffix-extension mutant or the suite cannot tell exact
  comparison from relaxed.
- `core/method/delegation.md` — a worker whose run has completed is not a
  correspondent; continuing that work means a fresh spawn with a full brief, and
  a caller who messages a finished worker loses the follow-up silently. And a
  fact a brief supplies is a lead, not evidence — with the same burden of proof
  running back the other way when the worker corrects it.
- `core/method/engineering-posture.md` — where a request rests on a premise the
  evidence contradicts, neither silent compliance nor refusal: the evidence and
  a corrected proposal, in the same turn. And a probe can be corrupted before it
  runs, by a shell that expands the command typed rather than the command meant,
  so read the exit code and not the emptiness of the output.
- `core/method/prose-posture.md` — the diagnostics are built on one language's
  vocabulary; on a document in another language a silent detector has reported
  that it cannot read the document, never that the prose is good.

**Corpora grew.** Seven optional procedures (`skill-corpus/`): proving an
assertion bites by mutation, recovering a RED that was never observed, the
owner-opened compressed fix path, the throwaway fix-review packet with its
mandatory negative test, the live-patch stopgap and its drift debt, driving a
hosted CI/CD platform from a shell and its two-branch trap, and the numbered
release round that never authorises a release and whose deliverable language is
a parameter, English by default. Seven reusable tools
(`tool-corpus/`), three of them with executable implementations. Two optional
roles (`agent-corpus/`): a claim-verifier that re-tests dated claims against the
current tree, whose page states plainly where its positive verdict parts company
with the devil's-advocate's permanent could-not-refute ceiling; and a
report-editor that may re-present a finished report and may never add a field to
it, because a value beside a finding reads as the assessor's judgment however it
is captioned.

### Harvest log

```
# Harvest — from a grown plant — 2026-09-13
Harvested:   3 installer defects with their regressions; 2 gates promoted from
             prose to enforcement (citation-edition, corpus portability); 2
             gates repaired that could not run; 7 doctrine sharpenings into
             existing homes; 7 optional procedures; 7 reusable tools; 2 optional
             roles; 8 library surface pages and one new ecosystem bucket.
Generalized: every plant and organisation name, internal procedure reference,
             document-package name, non-English process noun used as jargon,
             finding/decision identifier, person, host, port, path and stack
             fingerprint stripped; every version pin and advisory stripped from
             the library surfaces. before→after held per candidate in triage.
Rejected:    per-technology expert charters (statable only by naming a
             framework); a role duplicating one the catalog already owns;
             four doctrine pages the seed already owned, one almost verbatim;
             a pseudonymised-fixture tool (an anti-pattern, not a capability);
             citation currency deltas that could not be re-fetched at the
             publisher — the rule was mechanised instead of the values guessed.
```

### Seed integrity gate

- Agnosticism scan: PASS — `tools/agnosticism-lint.py` over every changed file
  with the donor's identifying tokens as `--forbid`, plus a read of the diff and
  of this entry. No plant name, organisation, procedure reference, identifier,
  person, host, port, path, count or stack fingerprint.
- Durability: PASS — no version pin, advisory, or per-release deprecation in any
  new library surface page.
- Faithful import: PASS after correction — an independent review found four
  passages thinned out of their donors and one page that had inverted its
  donor's contract outright; all five were restored or corrected before release.
- Availability: PASS — every new page is reachable by its corpus's stated
  withdraw path; the new ecosystem bucket is named everywhere ecosystems are
  enumerated.
- Plant untouched: PASS — the donor's working tree carries no write from this
  harvest.
- Seed FULL gate (`bash tests/run.sh`): PASS — 18 shell suites, agent-lint
  (19 agents, routing eval 100%), graph-lint and agent-lint regressions,
  seed-lint, legal-lint.
- Clean dry-run install: PASS — all five adapters into a scratch target, in both
  link modes, additive, graph lints clean.
- Version bump: 7.14.0 → 7.15.0; CHANGELOG updated.

## 7.14.0 — a two-line fix stops buying a feature's process (2026-09-13)

T1 was defined by touching **no** behavior. T2 required that an active spec
contract already authorize the change — "no active spec contract covering the
change means it is T3, however small it looks". Put those two edges together and
a two-line defect fix in code no spec covers matches neither: it touches
behavior, so T1 is closed; nothing covers it, so T2 is closed. It went to T3 and
bought a `specify` pass and a `grill` pass to authorize two lines.

That is the most common shape of maintenance work paying the most expensive path
in the system, and the damage is not wall-clock. A process that is
disproportionate often enough stops being believed — and the way it fails is not
slow funnels, it is a change quietly relabelled T1, or the tiers skipped
outright. The edge written to prevent under-classification was producing it.

**T2 is now a *contained change* with two entry lanes.** The **covered lane** is
the old T2, unchanged: an active spec contract and plan line authorize the work.
The new **contained lane** carries the case that had no home — no spec owns the
surface, and the proportional authorization is the failing test that pins the
behavior plus a recorded why, instead of a spec document.

The lane opens only when **every** condition holds: one surface (no contract,
public interface, persisted format, or schema); no new dependency; reversible by
revert (no migration, no one-way door, no auth/security/concurrency change); no
active spec owns the surface; and the intent fits in a decision note. Any doubt
about any one of them is T3. It is the third hard edge, and it escalates
mid-task the moment the work outgrows it.

What the lane buys, and what it never buys:

- **Waived:** the `specify` pass, the `grill` pass, the refutation spawn, the
  architect pass.
- **Still owed in full:** the RED test written before the fix; the independent
  reviewer audit; a `grill.md` line on entry so the plan-of-record still records
  what happened; the gates the change's blast radius earns. `verify` now says so
  outright — the tier does not pick the gate row, the blast radius does.

In place of the spec, the lane owes a **why-record**, and `canonize` owns writing
it (`canonize.why-record`): one short ADR when a real choice was made among
options, otherwise one `changelog.md` line carrying defect → cause → fix →
pinning test. One entry, never both, and never a spec — a small change that needs
a spec to be explicable was misclassified, and the honest close-out says so
rather than manufacturing the spec afterward. Canonize's completeness claim grows
from four items to five: a contained-lane change delivered with no why-record is
a leak beside the uncaptured fact, tool, status, and deviation.

The kernel's §3.1 anchor now carries the exception explicitly. Asserting "every
non-trivial behavior has a spec, written before the code" while the tier table
routes small behavior changes around it would have left the seed contradicting
itself in its always-loaded file.

No tier was renumbered. The lane went **inside** T2 rather than becoming a fifth
tier between T1 and T2 precisely so that every `Tier: T2` already written in a
plant's `grill.md` §15 and delivery records keeps its meaning. Deliveries now
name the lane alongside the tier.

The lane is the seed's most abusable surface — the one place a behavior change
proceeds without a spec — so it ships with its own gate.
`tests/test-tier-lanes.sh` (new, wired into `run.sh`) pins both halves: that the
lane has exactly one home and every routing surface points at it, and that it
never acquired an exit from the test, the review, the gates, or the record. It
also fails if the superseded "however small it looks" edge reappears anywhere in
shipped prose. Reasoning and the three rejected alternatives — a fifth tier,
grading the T3 funnel instead, amending a contract into the nearest spec — are in
`docs/decisions/adr-0006-t2-contained-lane.md`.

## 7.13.1 — the installer stops shipping its own bytecode (2026-09-10)

`place_tree` copies with a default pattern of `*`, so everything under
`templates/` reached the plant. That includes `__pycache__/`, which appears the
moment anyone runs `graph-lint.py` in the seed before installing.

The failure hid behind the `.gitignore`. Bytecode is ignored here, so it is
invisible to every check that reads the tree through Git, and it was still
sitting on disk for `find` to copy. In the plant it landed inside
`docs/graph/templates/`, where the plant's own ignore rule does not retroactively
untrack it — so a plant ended up carrying one installer's interpreter version as
committed data, and a later graft dutifully reported it as a changed file to
reconcile.

`place_tree` now excludes `*.pyc` and anything under `__pycache__/` for every
caller, since no caller ever wanted them. Pinned by a regression in
`test-full-install.sh` that plants a fake `.pyc` in the seed, installs, and
requires zero bytecode paths in the result — a check that reads the filesystem
rather than Git, because reading Git is what missed this.

## 7.13.0 — the seed's own front door goes through its own gate (2026-09-10)

CYPRESS ships a prose posture, a humanizer skill, and `prose-lint.py` to floor
them. `tests/run.sh` ran `test-prose-lint.sh`, which proves the linter works
against fixtures, and then linted nothing. The seed's own documentation had
never been held to the standard the seed sells.

What that permitted, found by reading the files:

- **`README.md` ended with `</content>` and `</invoke>`.** Tool-call scaffolding,
  committed around 7.1.0 and shipped in every release since, on the first file
  anyone opens.
- **A fenced block with its first two steps missing.** "For an existing
  project, after growth finishes:" was followed by a code block containing two
  comments numbered 3 and 4 and nothing else. It was never shell; it is prose
  now.
- **`DOCUMENTATION.md` §6.2 was titled "The 18 specialists" and listed 18 rows
  against a roster of 19.** The missing one was `legal` — added to the base
  roster in 6.12.0 and absent from the documentation for seven minor versions.
  The agent whose corpus never reached a plant was also the agent the docs
  never mentioned.
- **The document contradicted itself about the legal corpus.** §10 said "16
  pages / 128 entries"; §14, a few screens later, printed the gate's real
  output, "129 entries across 13 pages".
- **§11 said every tool is installed by `symlink`; §12.3 said copy is the
  default.** Both in the same document, and §12.3 was right.
- **§14 listed 18 gates where `run.sh` runs 21**, omitting `test-bound-hook`,
  `test-growth-audit` and `test-prose-lint` — the prose gate missing from the
  list of gates being its own kind of fitting. Its reported figures were from
  an older tree: 18 agents where there are 19, 49 golden rows where there are
  58, and an in-sample honesty note quoting 42 of 49 where the real count is 44
  of 58. The note itself is the seed being honest about a weak eval, so it is
  worth stating correctly.
- **The installer's usage line carried no flags at all** — not the four plant
  facts, not the two legal decisions.

Both files are corrected and rewritten, and both now run in `tests/run.sh`.
Every number was re-derived from the tree rather than edited toward
plausibility, and `prose-lint --against HEAD` reports exactly the intended fact
changes: the stale figures out, the true ones in.

### A range is not a connector dash

§8 counts dashes per 1,000 words because dash dependence is a real tell. It
exempted `2–3` and charged `T0–T3`, `§1–§12`, `§0–§15` and `§3.1–§3.8`, which
are the same construct with labelled endpoints — and which happen to be this
system's canonical notation for its own tiers and section spans. A document
that used them correctly was pushed over the allowance and its author toward
rewriting correct prose to satisfy a meter, which is the one thing a prose gate
must never reward (the lesson 7.9.0 already paid for). An en dash between two
range endpoints no longer counts; an em dash never was a range and still counts
everywhere. `DOCUMENTATION.md` fell from 5.7 to 4.2 per 1,000 on that fix alone,
and the remaining 20 connector dashes were rewritten by hand to 1.3.

`documentation/*-reference.md` stay outside the gate for now, and the reason is
in `run.sh`: they use per-entry conventions that §2 and §20 read as repeated
closers and decoration. That genre question is worth settling before those four
files are wired in, because settling it the other way means mangling correct
reference prose.

## 7.12.0 — the corpus knows which country it is not carrying (2026-09-10)

7.11.0 got the corpus to the analyst. It left one thing unsaid, and it is the
half that fails quietly: **the corpus's national layer is Italy.**

Its EU and international pages are jurisdiction-neutral — GDPR binds the same
way wherever a controller sits. Its `national/` pages are not: three Italian
statutes, named by the `<cc>-<instrument>.md` convention `README.md` has always
documented and no other country filled. A plant established in Germany, then,
gets a corpus that is complete on its face and silently missing the entire layer
that decides how the EU rules bite at home — and the analyst reading it cannot
tell "never ingested" from "does not exist". The nearest failure is not a
refusal, it is a plausible read-across from the Italian page, or an EU
directive cited for a national obligation it only binds Member States to
transpose.

- `install.sh --legal-jurisdiction <cc>` names the establishment. The set of
  carried jurisdictions is **derived** from `legal-corpus/national/` filenames,
  never listed in a second place, so the day a `de-` page lands the installer
  says so without being edited.
- A code the corpus carries is confirmed. A code it does not is **not an
  error** — the corpus still arrives whole, the EU layer still applies, and the
  installer prints the gap with its remedy: record the national instruments in
  `legal/index.md` and close them with a `research-scout` ingest under
  `legal-corpus/_schema.md`. `agent.legal` refuses on that jurisdiction until it
  lands, which is the correct behaviour and now the *legible* one.
- Unset is its own answer: `"legal_jurisdiction": "undecided"` in the stamp and
  a NEXT STEP, because a plant that never said where it is established has not
  thereby said Italy.
- The ask joins `grow.legal-corpus` as a numbered decision in grow's Phase 1 —
  corpus and jurisdiction are one conversation with the owner, held before
  Phase 4 authors anything. graft re-asks both and raises the ingest request
  rather than reading across.
- `templates/docs/legal/index.md` gains a **National layer** section: which
  jurisdiction, whether `corpus/national/` carries it, and what the
  establishment rests on — the last one because a jurisdiction asserted by an
  owner and a jurisdiction evidenced by a plant artifact are different facts,
  and only one of them survives the owner leaving.

## 7.11.0 — the legal corpus reaches the analyst that was built to read it, whole (2026-09-10)

`agent.legal` has shipped since 6.x with one knowledge source and a charter
built around it: a curated corpus, no web access, and **no corpus entry → no
claim**, so a gap produces an explicit refusal instead of a reconstructed
citation. The corpus it reads is `legal-corpus/` — 16 pages, GDPR through the
Italian data-protection code.

`install.sh` never placed it in a plant. Not partially: not at all. Every plant
ever grown got `docs/graph/legal/index.unfilled.md` and nothing else, so the
analyst designed around a corpus could reach no law whatsoever, and the only
act available to it was the refusal. A plant then recorded that empty
collection as `UNKNOWN — regulatory applicability is the owner's
determination`, which reads as a careful deferral and was in fact a tool that
was never wired up. Nobody could see it, because the thing that was missing was
the thing nobody had.

### The corpus travels whole, on the owner's decision, before the run

- `install.sh --legal-corpus yes|no` places `legal-corpus/` under the plant's
  `docs/graph/legal/corpus/`, all 16 pages, or none. The flag is binary by
  design and the installer refuses a partial placement (it counts). The stamp
  records `"legal_corpus": "yes" | "no" | "undecided"`, so a graft can tell an
  owner who declined from an owner who was never asked.
- **Never a subset, and this is the load-bearing rule.** The analyst has no web
  access, so a page that is not on disk is indistinguishable, from where it
  stands, from an instrument that does not exist — and `no corpus entry → no
  claim` then converts someone's import filter into a confident "this does not
  apply". A missing page produces no visible gap; it produces a silent false
  negative wearing the shape of a correct refusal, which is strictly worse than
  no corpus at all, because an empty `legal/` at least announces itself.
  `legal-corpus/_schema.md` gains §"Whole corpus, or none" and both protocols
  point at it.
- **Relevance moved to where it belongs.** Which instruments bear on a project
  is an INSTRUCTION to the analyst, not a property of the filesystem:
  `templates/docs/legal/index.md` is now a scope statement — every corpus page
  gets an `in scope` / `out of scope` row with the evidenced reason and a review
  date, a second table names instruments the corpus does not carry at all as
  ingest requests, and a third holds project-authored leaves. Narrow what is
  considered; never narrow what is on disk.
- **The ask is upfront and numbered.** `grow.legal-corpus` joins the four plant
  facts in grow's Phase 1: a numbered decision put to the owner before Phase 4
  authors anything, because a run that meets the refusal mid-flight either
  stops or invents. Unanswered it stays `status: open` with the owner named,
  and the installer says so as a NEXT STEP. graft re-asks on `undecided` and
  never decides by inspection.
- `agents/14-legal.md` declares `legal/corpus/` alongside `legal/`, so a plant
  whose corpus never arrived reports as an agent with nothing to read rather
  than passing on a hand-written index.

### The sentence that taught this

graft's Phase 5 said to *"withdraw a `legal-corpus` instrument the plant is
genuinely subject to"*, and grow's Phase 4 said to *"seed each page from it"*.
Both read as licence to assemble a per-project subset, and a session following
them faithfully began building exactly the filtered corpus described above —
one page at a time, from an applicability judgment it had made itself. The
instruction was wrong, not the reading. Both are rewritten.

## 7.10.0 — the gate reads where the owner reads: four false passes closed on a real graft, one of them a decision nobody was asked (2026-09-10)

A graft ran end to end on a grown plant, the coverage gate went green, and
the owner came away believing no knowledge had been created at all. The
knowledge was there — a megabyte of it, fifteen expertise nodes citing
fifteen retrieved snapshots. What was missing was narrower and worse: four
things the gate had passed that it should not have, and one of them was the
reason the owner could not see the rest. None was a plant divergence. Each is
now a verdict, pinned by the regression that would have caught it
(`tests/test-growth-audit.sh` 42–45).

### A decision filed where nobody reads (`SILENT`)

- The seed's answer to "I cannot determine this" is record-and-report:
  `UNKNOWN` with its blocker, "reported, never silent". The plant marked its
  legal corpus `UNKNOWN` — *"regulatory applicability is the owner's
  determination, not the graft's"* — in a 43 KB JSON, and its delivery entry
  never said the word. The run classified the row as the owner's decision
  correctly and then never put it to the owner. Two things close that. The
  gate: `growth-audit.py` now reads the plant's `docs/graph/changelog.md`,
  the entry grow's delivery and graft's Phase 8 both write, and reports an
  `UNKNOWN` it never names as `SILENT` — fatal, unlike `UNKNOWN` itself,
  because "reported" was the one condition under which `UNKNOWN` passes.
  The ask: a blocker that is the owner's to resolve goes to them as a
  numbered decision (`deliver.numbered-decisions`), the one owner-ask
  mechanism the seed has and until now used only for the four plant facts.
  `grow.md`'s delivery, `graft.md`'s Phase 5 and output format, and the
  coverage-record template say so in their own place.

### An absence that had found the material (`CONTRADICTED`, agent rows)

- `ui-ux-designer` was `ABSENT` with the design material's real paths under
  `product/` in `searched` — and the agent node still declared `design/`,
  an empty directory the router sent design work into at high confidence.
  The redirect lived in the record and nowhere the router reads. An agent or
  expert row claimed `ABSENT` whose searched paths include a filled leaf of
  the plant's own graph is now `CONTRADICTED`: something to read, found,
  then called absent. Source paths, directories, and untouched scaffolds
  still establish an absence. One helper, both arms. `graft.md` Phase 6
  gains the drift class this was — a collection the seed added after the
  plant's base, filled elsewhere: a move, never a copy, never `ABSENT` —
  and Phase 5 points at it. `grow.md` already said an empty `design/` on a
  plant with a user interface is an ungrown collection; the graft had no
  rule for meeting that collection late, and improvised one.

### A retrieval with no artifact behind it (`UNJUSTIFIED`, `sources/`)

- Every library page cited a retrieval date with not one raw snapshot on
  disk, so the graft audited a pass it could not re-inspect — the structural
  cause of a `sharp` page that inverted upstream's `failOn` guidance and of
  four column tables more specific than any evidence behind them. `grow.md`
  owed three things per source (raw, normalized, index row); the research
  skill's "when the license permits" was the only out, and an out nobody
  has to record is one every scout takes. A normalized snapshot now names its
  raw sibling, or the reason there is none, in a `raw:` line of its metadata
  block; a `sources/` row `COVERED` over a snapshot with neither is
  `UNJUSTIFIED`, and a `raw:` naming a file that is not there is too. The
  skill, the three `sources/` templates, and the coverage-record template
  carry the field.

### An index line never written (`UNGROWN`, incidental items)

- `tsx` was `COVERED` with `expect: libraries/index.md` and no `tsx` row in
  it — the one false `COVERED` in the inventory, passed because the index as
  a whole was substantive. For an incidental item the line IS the artifact,
  so the audit now asks whether a row names it whole (a cell, a backticked
  or bold cell, a link's text or target stem — never a substring, the 7.9.0
  graph-lint rule) and reports `UNGROWN` otherwise. This also closes a
  latent false `HOLLOW`: a fresh index with one true row is under the
  substantive floor and used to fail for having been filled.

### What did not change

- `UNKNOWN` still never fails the gate on its own; the charter-correct
  refusal (a legal analyst with no corpus refusing rather than inventing a
  citation) stays the intended outcome. What fails is not naming it, and
  not asking.
- Nothing here weakens a verdict. The plant that surfaced these now reports
  twenty findings where it reported one (`STALE`); all twenty are real.

## 7.9.0 — the gates stop lying about themselves: seven false verdicts closed, each pinned by the regression that caught it (2026-09-10)

A harvest from a grown plant, and every candidate came from the same place: a
gate that reported something other than what it had checked. None was a plant
divergence — the plant's machinery was pristine — so none of this is a lesson
about that project. It is the seed auditing its own instruments after a real
upgrade ran through them end to end. Seven false verdicts, in three classes.

### A check that answered a different question than the one it asked

- **`graph-lint.py` registered a library page by substring.** The index-row
  check asked `page.stem in index_text`, so a page whose stem sits inside a
  longer sibling's name, a column header, or any sentence of prose passed with
  no row at all — the gate green on precisely the omission it exists to catch.
  It now asks whether the index actually REFERENCES the page: a link whose
  target resolves to it, or a table cell that is its name whole. Header and
  separator rows are excluded, and the link text stays free so an index may
  title a row however it likes.
- **`growth-audit.py` classified a collection leaf by PATH.** A leaf was an
  unfilled scaffold when the seed happened to template its path, whatever it
  contained — so a leaf a plant genuinely authored, holding exactly what the
  completeness contract asks for (the absence, the paths searched, a candidate
  considered and excluded), was reported as an unfilled scaffold forever. The
  ABSENT branch now classifies by content through `is_substantive()`, the same
  definition the COVERED branch already used; a second definition is how two
  tools drift apart. A collection's own index or README is where an absence is
  stated, so an authored one is the record rather than a contradiction, while
  any other authored leaf still means the collection is not absent.
- **`status-register.py` read a lifecycle word as a stated status.** Every one
  of those words is also an ordinary English word, and the check scanned a
  `## Status` section for any occurrence — so a correct pointer followed by an
  explanation ("see frontmatter; it is not accepted until the owner confirms")
  failed a fail-closed gate. The cheapest way out was to mangle true prose
  until the linter was satisfied, which is worse than no gate. A line now
  declares a value only when, stripped of decoration, it IS the value; a
  genuine second home still fails.

### A gate that fired on something it had not found

- **`graft-audit.py` read the seed's own phrasing as plant signal.** Generic
  self-reference like "this project's" appears in the seed's shipped charters,
  so a pristine machinery file replaced by a reworded version of itself was
  reported as a buried customization. A gate that cries wolf on untouched files
  trains a steward to ratify without looking — the failure the
  reconcile-before-overwrite gate exists to prevent. A generic phrase now
  counts only when the seed source does not also carry it; explicit `--tokens`
  are unconditional, as they always were.

### A gate that reported a verdict it never reached

- **`--engine` announced itself as a skip.** A malformed pair was swallowed and
  printed as a parenthetical while the audit exited on its other checks, so the
  engine-currency gate simply did not run. It now refuses loudly, names what
  was wrong, and distinguishes that from the option being omitted. `graft.md`
  documented the single-path form that caused it; it now documents the pair.
- **The node schema could cross a graft stale, unreported.** `_schema.md` is
  placed add-if-missing, so a plant keeps its copy forever — and it is the
  contract every other check is written against. A plant was found linting
  against a schema older than the machinery it ran. `graft-audit.py` gains a
  schema-currency check beside the kernel and engine ones. It reports and does
  not gate, the engine's posture on staleness: the file is the plant's own and
  a plant may extend it, so blocking would push a steward to overwrite authored
  content to clear a gate.
- **`install.sh` reported an absent plant fact as already declared.** The four
  owner-asserted facts were written only over a PLACEHOLDER line, so a project
  predating the `plant:` block — which has no such line — took the else branch
  for all four and was told they were already declared. The NEXT STEP warning
  keyed off the same wrong signal and stayed silent too, so the block simply
  never appeared: the exact state it exists to prevent. The installer now
  distinguishes three states rather than two — absent, placeholder, declared —
  creates a missing block (frontmatter included, where the index had none),
  appends a key the block predates in the template's own words and in order,
  never overwrites a declared value, and stays idempotent across re-runs.

### Every fix arrives with the regression that caught it

`test_graph_lint.py`, `test-growth-audit.sh`, `test-status-register.sh`,
`test-graft-tools.sh` and `test-full-install.sh` each gained cases that fail
against the unfixed tool and pass against the fixed one — including, in every
case, the behaviour that had to SURVIVE the fix: a byte-identical scaffold
still reported, a restated status value still failed, an explicit plant token
still fired, a declared plant fact still never overwritten.

---

## 7.8.0 — the same review over the rest: ingest-library and from-scratch get phase tables, the ingest cluster has one home per fact, and graph-lint checks the ingested page (2026-09-09)

7.6.0 and 7.7.0 fixed grill, specify and test-first. A mechanical sweep over every machinery node for the same signatures — a sequence with more than one home, a flat list where the order carries dependencies, a step nobody owns, an exit condition that cannot fail — flagged two more protocols and the cluster around one of them. The growth family (`grow`, `graft`, `harvest`) was left alone: it already carries a mandatory worker topology, numbered phases with owners, and a coverage gate.

`protocols/ingest-library.md` had a three-role "cast" and a seven-step workflow; `skills/library-wiki` restated the flow twice (creating, refreshing) with a different owner for the index row and a different moment for "promote the page"; `skills/research-and-ingest` restated the scout's steps a third time and ended with "notify docs-librarian"; and `agents/10-research-scout.md` duplicated the skill's source ranking, per-source steps, and conflict rule under its own fact keys. Step 4 (compose the page) had no owner; step 6 (validate) said "one of architect, implementer, or tester"; a `security` spawn re-fetched advisories the scout had already retrieved; and the docs-librarian's mid-pass registration contradicted `canonize`'s single close-out spawn. The exit said "populated" with no definition and no gate. `protocols/from-scratch.md` re-listed grill's creation pass as phases 3–5 in a different order, left phase 6 (the verification baseline) with no owner, and went from test-first straight to deliver — no close-out, against the fail-closed doctrine every other T3 path carries.

### Changed — `protocols/ingest-library.md` is a phase table with a refresh mode and a gated exit
- **`ingest-library.flow`**: identify and corpus-check (the caller, in-session) → `research-scout` retrieves, snapshots, normalizes, registers sources, inspects the code and **drafts** the page (one spawn per dependency, parallel across dependencies) → `tester` smoke-tests the pin → the session writes grill.md §5 → `docs-librarian` finalizes the page and writes the `libraries/index.md` and `sources/index.md` rows **in the close-out spawn**, one spawn for every page the task drafted. Two callers hold the pass — the orchestrator inside grill phase 3 and the librarian during a close-out or docs audit — and in both the scout drafts and the librarian finalizes (`delegation.model-classes`). Advisories the scout finds land in §7 and are weighed by `security` at grill §11; the separate security spawn is gone. A failed smoke test returns to phase 2 as an attempt under `recover`'s three-attempt boundary.
- **`ingest-library.refresh`** is the same pass over an existing page — pin drift, a major, an advisory, a stale "Last reviewed" — with what each phase updates; `research-and-ingest`'s cheap drift check decides *whether* a refresh is due and does not perform one. Exit conditions name the filled §0 pin, the dated review, the sources rows, the tester's smoke test, the grill §5 row, the index row, and `graph-lint.py` green.
- `skills/library-wiki` keeps the discipline (§1–§5) and says what each section of the scout's draft owes; its two workflows become a pointer. `skills/research-and-ingest`'s last step is a handback naming `tester`, not a notification. `agents/10-research-scout.md` drops `research-scout.source-discipline` and `research-scout.conflict-resolution` — the ranking, the per-source steps, and the disagreement rule have one home, `skill.research-and-ingest`, which the scout now `requires:` and applies.

### Changed — `protocols/from-scratch.md`: nine phases with owners, the grill pass reused, the close-out restored
- A phase table — what each phase does, which sub-protocol it adopts, who owns it, what it needs — and the sentence that the table is the spawn order. Phases 3–5 are `grill.flow`'s phases 0–4 and are no longer restated; what remains is the greenfield delta: §1 filled `none — greenfield` on every line (what `grill-lint.py` accepts in place of a path), the shaped options and risks from the brainstorm, and where shaped options die on real research. Phase 6 has owners: `tester` picks the framework (an ADR) and writes the hello-world test, `reliability` writes both runbooks behind verify's one gate entry point, `research-scout` wikifies each tool. Phase 9 is **close-out and deliver**: the one `docs-librarian` spawn that finalizes every page the scouts drafted and writes the index rows, then `deliver`. The exit conditions name both lints green and the close-out's handback.

### Changed — `templates/knowledge-graph/graph-lint.py` checks the ingested page
- `check_libraries` is generalized: besides resolving every `libraries:` edge, it judges every **template-shaped** page under `docs/graph/libraries/` (one with a `## 0. Pin` heading) against the ingest pass's exit — a filled pin table (an exact version, never a placeholder or "latest"), a dated `Last reviewed`, and a row in `libraries/index.md` when the index exists. A page with no pin heading owes nothing here: the growth audit judges a bare page, this check judges an ingested one, and every fixture the other tests build keeps passing. `tests/test_graph_lint.py` gains the class, with a planted violation per rule. `manifest.json`, `CLAUDE.md`, and the reference documentation carry the new homes; `documentation/agents-reference.md` also catches up on 7.6.0's `devils-advocate` allowlist entry and 7.7.0's dropped `tester.test-levels`.

## 7.7.0 — the T3 cycle reads its spawn order from tables: specify and test-first get phase tables, the spec turns active with its RED, and spec-lint checks shape (2026-09-09)

7.6.0 fixed the grill pass. The same review over the rest of the T3 funnel — brainstorm → specify → grill → test-first → verify → canonize → deliver — found the same defect class at both ends of grill, and one contradiction the grill pass did not have.

`protocols/specify.md` had a "who participates" list and a flat twelve-section list with no order between them, and the one order they implied was wrong: `product` was assigned §3 *and* §9 as a single unit, but §9 maps each acceptance criterion to §4 contract slugs that do not exist until `architect` has written them — a product spawn briefed with both writes a §9 that maps to nothing. §0, §1, §2, §5, §8 and §11 had no owner anywhere. `protocols/test-first.md` named phases and not owners; the owners lived in the tester and implementer charters and an orchestrator routing example, with two different COMMIT orders between them, review placed *after* the commit, and the workers appending to grill.md §15 while `canonize` and `verify` say the plan-of-record is session-owned. The test-level table was owned twice (`tester.test-levels` and `test-first.level-selection`).

The contradiction was the spec's `active` moment, stated three ways. `specify` promoted at sign-off. `spec-author` then told the author to "expect the new spec's contracts to report uncovered until test-first lands the RED tests — that failing gate is the spec working". `verify` said a specification is not promoted to a live status until the assertions covering it exist and pass, and the promotion lands in the same change. Under the first two, `spec-lint.py` is red by design for the whole test-first phase — and `deliver` has no FAIL state, so either the delivery is blocked for the length of the feature or someone silences the gate, which is the green lie the rule exists to catch. `verify` was right and owns the moment (`verify.status-evidence`); the other two were the stale copies. And underneath all of it, `spec-lint.py` read the status from a body `**Status:**` line — which the template fills as "see frontmatter (single home)" — so every template-conformant spec parsed as status `see`, was never live, and never had its coverage checked at all.

### Changed — `protocols/specify.md`: `specify.flow` is a phase table, sign-off is not promotion
- The "who participates" list and the section-by-section workflow collapse into one phase table — sections, owner, what it needs, what it may run beside — and the text says *the table is the spawn order*. `product` writes §3 first; `architect` §4–§8; then `product` §9 against the slugs and `tester` §10 with the testability review, side by side; `security` where the surface is sensitive; the orchestrator opens (§0–§2) and closes (§11, sign-offs, §12, grill links). The identifier is the next free number on disk, and the catalog row is the librarian's at close-out — no mid-pass spawn for an index line. A contract that fails testability returns to `architect` as an attempt under `recover`'s three-attempt boundary, not a free loop.
- **Sign-off keeps the status `draft`.** The ticks land in §0; `active` lands in the change that lands the first RED (test-first COMMIT), `implemented` when every contract is green. A signed draft is what `grill` plans against and `test-first` encodes; `spec-lint.py` counts only live specs, so a spec in authoring is never reported uncovered and a live status is never over an empty assertion set. `skills/spec-author/SKILL.md` and `templates/spec.template.md` (the §11 note, the §12 changelog example) follow; `from-scratch`'s exit names the truthful status (`implemented` — the slice's tests are green by then).
- Exit conditions define "populated", gate a §10 row per contract, §9 criteria that resolve, §11 empty or flagged, and `spec-lint.py` green. Two anti-patterns join: §9 written beside §3, and promoted at sign-off.

### Changed — `protocols/test-first.md`: `test-first.cycle` names owners, review comes before commit, the session writes §15
- A phase table above the four phases: RED `tester` → GREEN→REFACTOR `implementer` → REVIEW `reviewer` → COMMIT the session, each with what it needs and what it hands back; one cycle per §9 row in §9 order, the next RED waiting for this COMMIT unless `Depends on:` says the rows are independent (`delegation.sequencing`). The T2 merge (`tiers.execution-paths`) is cited, not restated.
- COMMIT is re-ordered: **review first** (a Critical or Major returns to `implementer` once; a third red reopens `grill`), then the increment's gate, then the session's §15 entry with the cycle's `spawn_id`s in issue order, then the spec's §10 and — in the same change — its status (`draft` → `active` on the first RED, `implemented` on the last green), then the commit. Workers report in the handback; `agents/04-tester.md` and `agents/02-implementer.md` no longer append to grill.md or "hand the diff to" a peer — a leaf hands back naming the next specialist. Entry conditions name a *signed* spec and a lint-green §9; exit conditions name the clean review, the spec status, and both lints.
- `agents/04-tester.md` drops `tester.test-levels`: the level table has one home, `skill.test-first` (`test-first.level-selection`), which the tester now `requires:` and applies.

### Changed — `templates/knowledge-graph/spec-lint.py` reads frontmatter and checks shape
- **Status comes from frontmatter first**, the schema's single home; the body `**Status:**` line is a fallback and the template's "see frontmatter" is never a status. `tests/test-spec-lint.sh` pins this with a spec whose only status is in frontmatter and whose contract is untested: it now FAILs, where before it passed as not-live.
- A **shape pass over every spec on disk**, whatever its status: unique slugs; a §9 "maps to" that resolves to a declared contract; a §10 test-mapping row per contract on any spec that is signed or live (`pending` is a value — the specify exit condition, checked rather than promised); sign-offs present on anything live (a promotion nobody signed FAILs); no `red`/`pending` row on an `implemented` spec; a spec with no `### Failure:` WARNs. The coverage pass over live specs is unchanged. The test suite's fixtures are shape-conformant and each new rule has a planted-violation case.
- `agents/00-orchestrator.md`'s routing examples point at `specify.flow` and `test-first.cycle`; its spec-first enforcement names the signed draft (enough for the T3 funnel) and `active` (required for T2). `protocols/brainstorm.md` names the one template and its place in `grill.flow`. `CLAUDE.md`, `manifest.json`, `DOCUMENTATION.md` and the reference documentation carry the new homes.

## 7.6.0 — grill is a verb: the pass has one spawn order, §1 and §5 have gates that can fail, and the plan is pressed before it is followed (2026-09-09)

The complaint that opened this release was operational: in real sessions the grill pass spawned its specialists in the wrong order, and the discovery and research steps — §1 and the `research-scout` behind §5 — almost never ran at all. Reading the protocol against its own stated spirit explained both. `protocols/grill.md` names a stance ("pressing on the assumptions until they're solid") and implements a form: thirteen numbered steps that each say "fill §N", with step numbers that collide with section numbers (step 2 fills §2–§4, step 3 fills §1) so that any agent normalising the list to section order silently inverts the one ordering the protocol gave a reason for. The same sequence had a second home in `skills/grill-planner/SKILL.md`, which the orchestrator's brief rule points every plan-authoring worker at — and the two disagreed in four places (§1 before §2–§4, `tester` at §9, `security`+`reliability` at §10, no legal checkpoint). A third copy in `documentation/protocols-reference.md` disagreed with both. So in one pass the orchestrator sequenced by the protocol and the worker it spawned sequenced by the skill.

§1 and §5 were the two steps with no working gate. §1 had no exit condition; §5's was vacuous ("every library named in §5 has a wiki page" — an empty §5 satisfies it); both were self-triggered by a judgment the agent makes about its own need, against a standing pressure not to spawn ("available capability is never justification") and a Turn-0 instruction not to bulk-read. The protocol's authors knew: "Skipping §1" and "Skipping §5" were the first two anti-patterns, answered in prose where every other load-bearing claim in the seed gets a lint. And three of the protocol's four `load_when` triggers were revision situations for which the body had no pass at all — the update flow lived only in the skill — so most sessions loaded a creation checklist that did not fit and improvised past the steps that needed a spawn. The router was not the cause: a §5 task line routes `research-scout` at HIGH. It was never asked.

### Changed — `protocols/grill.md` is the one home of the pass, and the pass is a table
- **`grill.flow` is a phase table** — phase, sections, owner, what it needs, what it may run beside — and the text says what the list never did: *the table is the spawn order*; a phase's spawn is issued only after every handback it needs has returned; exactly one pair (§9/§10 slicing and §11 risks, both needing only §8) is parallel-safe. §2–§4 precede §1 with the reason kept; §1 has an owner (router-bounded reads in-session, a sonnet investigation from `investigation-brief.md` beyond that — which also reconciles it with Turn 0's "do not bulk-read", an orientation rule that had read as a prohibition on discovery); §9 is sliced by `architect` and confirmed by `tester`, who owns §10; §10 records divergences from the verification runbook only, which is what its template already said while the protocol asked for a full mapping.
- **§5 is derived, not judged.** Its required set is every `docs/graph/libraries/` page a §9 `Depends on:` row names plus what a §6 decision rests on; an empty §5 says `no external dependency — <reason>`, a falsifiable claim. The scout is spawned per page, and the exit condition that an empty §5 used to satisfy is gone.
- **`grill.revise` is a first-class pass**, moved in from the skill: §15 entry first (with the `spawn_id`s in issue order), struck §9 rows, dated §6 supersessions, and the rule that a revision adding a dependency, moving a boundary, or breaking an assumption re-enters the creation phase that owns it — phase 3 for a dependency, so the scout is spawned in revision exactly as in creation.
- **`grill.press` is the verb.** After §9 and §11 and before §14: the spec↔plan alignment check (unchanged, now half-mechanical); an assumption per increment recorded where the template already had room for it — a §11 row with a verification or a §12 row with its current assumption — with no `[verify]` surviving in §9 or §13; and on a T3 plan, one bounded `devils-advocate` pass over one-way doors and the top risk. `devils-advocate` was on the roster and in no coordinator's `delegates_to`; it joins the orchestrator's.
- **Increment shape** — `Depends on:` names both earlier increments and library pages, rows are listed in dependency order, and blank dependencies join vague tests / no contract / no rollback as what makes a row not ready. **Exit conditions** define "populated" (content, or an explicit `not applicable — <reason>`), gate §1 per line, §5 against §9, §9 order, the press, the §15 spawn list, and `grill-lint.py` green. The two "skipping" anti-patterns become what the lint cannot catch: a `no research needed` you did not earn.
- `skills/grill-planner/SKILL.md` keeps the authoring principles and the audit, and points at `grill.flow`/`grill.revise` instead of restating them — "a worker sequencing from a copy is how spawns come out of order." Its audit leads with the lint and keeps the judgment the lint cannot make. `templates/grill.template.md` says at §1, §5 and §9 what a filled section owes.

### Added — `templates/knowledge-graph/grill-lint.py`, the §3.3 gate
- Installed at `docs/graph/grill-lint.py` beside `spec-lint.py`, add-if-missing, config-free (graft-audit lists it as scaffold; the engine reconciler notes it carries no knob). Dependency-free; `--list` prints the §9 increment graph, `--warn` reports without failing, `--plan P` lints another file, no plan is SKIP.
- It subtracts the template's own lines before judging a section populated, so the form never counts as the plan; a template label with nothing after it is neither content nor "not applicable". Then: every §1 line cited; every §9 row complete, with a dependency on a later row, on itself, or on a missing row a FAIL — that is the exact shape an orchestrator misreads as independence; §5 naming every library page §9 depends on, and every page the plan names existing; every `SPEC-NNNN/SLUG` a row names declared in a spec on disk and every contract of those specs implemented by some row — the alignment check, mechanised; `[verify]` a FAIL in §9/§13 and a WARN elsewhere; §14 one action.
- `tests/test-grill-lint.sh` plants each violation on a valid plan and asserts the lint names it; wired into `tests/run.sh` after `test-spec-lint.sh`. `protocols/verify.md` gains the gate row; `install.sh`, `tests/test-full-install.sh`, `tools/graft-audit.py`, `tools/graft-graph-engine.py`, `manifest.json` and the documentation carry the file wherever they carried `spec-lint.py`.

### Changed — `core/method/delegation.md` owns sequencing
- `delegation.sequencing`: the independence rule that lived only in the orchestrator's charter — invisible to the five other coordinators and dropped by the role-emulation fallback — moves to the method node with the part it lacked: the sequence is *read*, from a protocol's phase table or grill.md §9, never improvised from a flat list; a spawn is issued after the handbacks it needs; the `spawn_id` ordinals are the record of the order used. The emulation fallback restates it alongside the depth ceiling. `agents/00-orchestrator.md` points at it and gains the `devils-advocate` routing line.

## 7.5.0 — expertise composes through the graph: the staffing decision is recorded and spawnable, its default answer is a node, and the router descends (2026-09-09)

7.3.0 made growth prove what it put on the plant's shelves. It did not ask the other half of the question: growth is also supposed to leave behind the expertise this project needs and the shipped roster does not have. The machinery for that was all present and none of it was load-bearing. The evidence ledger's §9 collected specialist signals, the author brief mapped them to "a project-specific specialist agent", `agent-corpus/` held candidate roles — and then the decision was written to `.cypress/growth/`, which is gitignored and discarded at the end of the run. A plant kept no answer to "did growth consider what expertise this project needs?", so a §9 weighed and declined read exactly like a §9 nobody opened. Worse, an expert that WAS authored never became one: `install.sh` projects `.claude/agents/` and its siblings from the seed's own roster, `graft.md` re-projects the plant's agents at Phase 7, and `grow.md` projected nothing — so an expert authored into `docs/graph/agents/` sat there unspawnable, because the host reads its roster from the projection directory when a session starts. Growth could report a specialist the plant could never call.

Closing that exposed the larger defect underneath it: an agent was the only answer the seed had. Every piece of project-specific expertise had to become a registered roster entry with its own triggers, its own registration, and a fresh context per spawn — and the delegation graph is deliberately capped at depth 3, so an implementer reaching library knowledge through agents would consume the whole budget with no headroom. What the operator actually needed was cheaper and narrower: expertise that composes as **nodes and leaves**, resolved by the router that already runs in every brief.

The graph had no edge for it. `requires:` is a hard dependency always loaded with its node — composing a stack's libraries through it drags every library page into every task that touches the stack, which `_schema.md` already names as an anti-pattern. `peers:` is the opposite and equally wrong. So 7.5.0 adds the missing one: `composes:`, lazy and task-conditioned, the menu a router reads rather than a closure it swallows. A task about the persistence layer loads the runtime expertise and that library's node, and never touches its siblings. The staffing question survives, sharper: the node is now the default answer and is owed mechanically, and an agent is warranted only for what a node cannot be. Decided in `docs/decisions/adr-0005-composable-expertise-as-graph-nodes.md`.

### Added — the `expertise` kind and the lazy `composes:` edge
- `kind: expertise`, at `docs/graph/nodes/expertise.<slug>.md` beside `deviation.*` and under the same `nodes/` roof — one graph, not a second one. It owns exactly two facts: `<slug>.applicability` (when this is in play, and what must not be done without it) and `<slug>.composition` (which sub-expertises apply under which condition). Every API detail, pin, and standard stays in `libraries/` and `best-practices/`, reached by `libraries:`/`artifacts:`; a node with no depth edge routes to nothing and fails lint (rule 18).
- `composes:` — lazy, downward, expertise-to-expertise only (rule 15). Its union with `requires:` is deliberately NOT cycle-checked, because `parent composes child` together with `child requires parent` is the intended shape: the eager edge points up to what you cannot be correct without, the lazy one down to what this task may not need. Each is acyclic on its own (rules 6 and 16), and a child that `requires` an expertise parent must appear in that parent's `composes:` — lint names the line to add (rule 17), which is what makes a downward edge safe to author one file at a time.
- **Delta-exact descent.** The router descends into a composed child when the task names, EXACTLY, a term in the child's own vocabulary — its `load_when` plus its whole slug — that the parent does not carry. Three properties fall out and each was the reason for a rejected alternative. Family words sit on the parent by construction, so they descend nobody. It is IDF-free, so a term's weight cannot shift as the plant grows and change what routes. And descent never prefix-folds, so a task about "migrating the CI runner" cannot COMPOSE schema-migration knowledge off a word that names nothing about it — seeding still folds exactly as it did, and the absence of a composed-by line on a loaded node is what tells the two apart.
- Slugs are unversioned. The pin lives in `libraries/<slug>.md` and the node points at it; putting a version in an id would spread that pin into every referrer's edge list, which rule 10 exists to prevent. The one exception is a plant running two majors of one stack at once, where applicability genuinely differs: the unversioned node then composes one version-qualified child per major, derived from the inventory rather than decided, and legal only in that shape (rule 19).
- The seam with `stack.*` is declared in both bullets of the schema's kinds list: a stack node owns this project's own conventions and requires its expertise node; an expertise node owns applicability over external depth. Neither restates the other, and a graft that finds routing prose in a stack node MOVES it rather than copying it.

### Added — `templates/docs/nodes/_expertise.template.md`
- The form, modelled on `_deviation.template.md`. Its body order is fixed: what this is in play for, what you must not do without it, the composition and the condition each child applies under, **version in play**, and a depth map from purpose to leaf. The version section is a pointer, never a value — it is what stops the node becoming a second home for the pin, and it is what a reader of any identity follows to the right leaf. Placeholders are `{{ }}` rather than the deviation form's `<...>`, because that is what the coverage gate's placeholder and brace-normalizing measures understand; a form whose braces were rubbed off would otherwise read as authored content.

### Added — the expert row set and the staffing decision
- `tools/growth-audit.py` gains a fourth row set, `experts`, derived from the plant's own graph: every agent under `docs/graph/agents/` that the SEED did not put there, plus any an inventory row names. Like the collection and agent sets, it is derived rather than declared, so an expert cannot leave the audit by being left out of the record. Seed-ness is derived from the seed's roster and never from the file's own `origin:` — trusting the declaration inverted the check it was paired with, because an expert copied from a seed agent as a starting point keeps `origin: seed`, and the one wrong value the `origin: project` finding exists to catch was the single value that hid the file from it. Rows are keyed by FILE STEM, which is what the installer projects by; keying by the frontmatter `name` asked for a projection at a path nothing writes and collapsed two files sharing a name into one row.
- Inventory items of kind `domain`, and any item marked `significance: core`, carry an `expert` decision — `warranted` plus `why`, a `name` when it is true, and a `needs` naming which of `tools`, `model`, `stance`, `isolation` that agent needs and its expertise node cannot serve. Leaving the question unasked is the verdict `UNSTAFFED`, along with `warranted: false` carrying no reason, a `name` that resolves to no expert the plant carries, and a `warranted: true` that names no trigger.
- An expert owes four things beyond existing, each of which had failed silently: `origin: project` in its frontmatter, a `plant_knowledge:` list, a `motivated_by` citation resolving to the source that earned it (an agent file is not that source — a roster cannot be its own evidence), and a projection at every path the plant's stamp records. A missing projection is `UNGROWN` and names the adapter that cannot spawn it; a projection edited away from its graph home is `CONTRADICTED` where the adapter copies verbatim, and checked for presence only where the adapter transforms it at install time.
- A form is not an expert, and it is not a node either. `is_substantive()` compared a file against the seed template at the SAME path, and two artifact classes have none — an agent node and an expertise node are authored from forms that live nowhere near them — so the form's own instructional prose counted as this plant's authored content and a filled-in copy passed. `scaffold_for()` is now the one place that answers "what was this authored from", for both, and the authored-bytes measure normalizes placeholder braces, because rubbing the `{{ }}` off every line was enough to make a whole form read as written.

### Added — `install.sh` records where a roster is spawnable from
- `agent_projection_for` is the ONE home of the adapter-to-directory mapping, and `write_seed_stamp` records what it resolved into the plant's `.cypress/seed.json` as `agent_projections` — the path pattern per adapter and whether that projection is byte-identical to its graph home or generated at install time. The audit reads the paths from there. Keeping a copy of the mapping in the tool was a second home for a fact the installer owns, and the lint guarding it could not see a renamed directory or a changed filename pattern. A stamp that records no `agent_projections` while the plant carries experts is `STALE`, not a silent pass.

### Changed — `templates/knowledge-graph/graph-lint.py`
- `KINDS` gains `expertise`; `LIST_KEYS` gains `composes`. `TRAVERSAL_EDGES` and `Node.out_edges()` are now the one home of "the edges a traversal follows" — reachability walked `requires + peers` from two hand-written lists, so a third edge would have been reachable in one walk and not the other. `check_acyclic` takes the edge it checks as an argument and runs twice rather than being copied; `check_edges` validates all three and enforces the expertise-only rule for `composes`.
- New per-kind check `check_expertise` (rules 17–19) and a new warning arm `check_composition_triggers`: the `load_when` analogue of `agent-lint`'s routing-trigger warning, applied to composed children. A term two siblings share is family vocabulary that belongs on the parent, where it cannot descend either of them; a term more than three nodes carry is too generic to say this child is what the task is about. Both ignore tokens under three characters, because `_terms` drops those from every task, so the `0` in a target-framework token can never match and must never be reported.
- `--plan` now says how each node arrived — a seed, a `requires` of something, or composed by a parent on a named term — and replaces the peers-only skip list with ONE `NOT LOADED` section carrying a reason per line, because "not loaded, and here is why" is one idea. It also warns when a parent hands over most of a real menu at once. `--graph` prints `->` for requires and `~>` for composes. A graph carrying no `composes:` routes exactly as it did before, which its own regression case pins over the resolved id sets rather than over the printed text.

### Changed — `tools/growth-audit.py`
- `KIND_PLAN` gains a third column and `planned_artifacts()` is now the single home of everything an inventory item owes: the base artifacts its kind implies, the incidental exception (unchanged — an incidental DEPENDENCY still earns an index line and no grounding, while an incidental item of any other kind keeps its pages and its grounding), the expertise node, and one version-qualified child per major where `majors_in_play()` finds two. The incidental rule had been an `if` sitting beside the table that owned every other rule.
- An expertise node owed by a pinned kind must name that item's own library page in `libraries:`, or it is `HOLLOW`: it owns applicability, never the version, so a node that routes to no pin home has nowhere to put the distinction and becomes the second home it was designed not to be. An expertise path planned for an incidental item is `BLANK` — over-growth is a finding on the same footing as a gap.
- `plant_knowledge:` now accepts a node id alongside a collection and a single row, resolved through one `read_target()`. This is for a plant-authored expert declaring the expertise it draws on; a node the plant does not carry is `DANGLING` rather than reported as an empty collection. No seed agent declares expertise — the roster reaches it through the router.

### Changed — the contract and the intake
- `_schema.md` describes three edges from its opening paragraph rather than two, carries the `expertise` kind beside the `stack` bullet it shares a seam with, and gains rules 15–19. Rules 1–14 keep their numbers, which `graph-lint.py` cites by number.
- `protocols/grow.md`: the shape diagram names what lives under `nodes/`; Phase 4's `libraries/` and `best-practices/` bullets are rewritten to describe the three artifacts one body of retrieved evidence yields, the node routing to the other two and restating neither; "Staff the project" now says the node is owed and an agent needs a trigger; Phase 5's librarian bullet names the new trigger warnings as its mechanical form; Phase 6's validation item on small closures now covers descent.
- `templates/prompts/growth-evidence-ledger.md`: §9 is reworked rather than joined by a new section — it already asked what project-specific expertise a plant needs, and most of that answer is now a node. It gathers what each core or significant stack element is used with, the task shapes it is in play for in the ≥3-character words the router can actually match, what goes wrong without it, and whether two majors are in play.
- `growth-coverage-record.md`, `growth-author-brief.md`, `agents/growth-scout.md`, `agents/growth-orchestrator.md`, `templates/library-page.template.md` (its §0 is now a "versions in play" table rather than a scalar pin above one), `templates/knowledge-graph/index.md`, and the router-facing skills follow the same seam in their own voices.
- `core/method/delegation.md`: routing on a LOW/NONE band now asks first whether the gap is knowledge or judgment that needs its own context. Knowledge is a node the router composes in; only the four triggers commission an agent. The same supersession lands in `agents/00-orchestrator.md`, `protocols/recover.md`, `protocols/harvest.md`, `templates/prompts/investigation-brief.md`, and `templates/agent.template.md`'s header.
- `protocols/graft.md`: Phase 5 grows expertise nodes onto a plant grown under an older seed and MOVES applicability prose out of any `stack.*` node that carries it, leaving a `requires:` edge — a graft may not leave one routing fact in two nodes. Phase 7 names the `composes` rules among what the upgraded engine enforces.

### Changed — `tests/`
- `test_graph_lint.py` gains twenty-one cases across two classes. The contract class covers the edge's own rules; the descent class covers what `--plan` does with it, and **every descent case asserts the provenance line or the not-loaded reason on a task the UNMODIFIED tool did not seed the child on**. That discipline is not cosmetic: an independent review of this plan measured the first draft's fixture and found seeding already loaded every child, so a membership assertion would have passed with the descent code deleted. Each such task's wording is recorded in the test that uses it.
- `test-growth-audit.sh` gains eleven cases (28–38): who owes an expertise node and who does not, the incidental valve in both its forms, a brace-stripped form rejected as a node, a node that routes to no pin home, the two-majors shape, a plant that owes none going green with no row to answer, an expert declaring the node it reads, and a staffing decision that names no trigger.
- `seed-lint.py` holds the contract and its linter to each other in both directions — a kind the linter accepts and the schema never describes is a shape nobody knows how to author, and an edge the schema promises and the linter ignores is a rule that is not one — and generalises its template-key arm to cover both forms a plant authors nodes from.

## 7.3.0 — growth is proven against a recorded plan: inventory, plan, grow, lint (2026-09-08)

The gap this closes had been open since 6.9.0. `ui-ux-designer` joined the roster then, `legal` at 6.12.0, and `design/` and `legal/` joined `templates/docs/` with them — but grow's cross-cutting scout assignment, its unified-shape diagram, its Phase 4 authoring list, and the evidence-ledger schema were never extended to match. No scout gathered interface or regulatory evidence, no author was told to write those collections, and no gate asked. Every plant grown in that window carries a `ui-ux-designer` with no design material and a `legal` analyst with no corpus, and the seed reported those growths as complete. The roster grew; the intake did not.

The completeness ledger could not catch it either: it was a prose table the orchestrating model filled in about its own work, written to gitignored scratch and discarded when the run ended. A plant kept no durable answer to what growth covered, so a collection nobody looked at was indistinguishable from one the project genuinely has no evidence for — and `graft-audit.py --unfilled`, which only compares byte-identity against 26 template leaves, passes any scaffold edited by a word.

### Added — `tools/growth-audit.py`
- The coverage gate. `--plan` derives the rows growth is held to and writes them to the plant's tracked `.cypress/coverage.json`; the default mode reads them back after the work and reports what is still owed. Verdicts: `MISSING`, `BLANK`, `UNGROWN`, `HOLLOW`, `UNGROUNDED`, `DANGLING`, `UNJUSTIFIED`, `CONTRADICTED`, `STALE`, and a reported-but-passing `UNKNOWN`. Exit 1 on any of the first nine.
- Two of the three row sets come from the SEED, not from the record: one per knowledge collection `install.sh` creates, and one per roster agent declaring `plant_knowledge:`. A collection or a specialist therefore cannot be forgotten by being left out, and a graft to a newer seed opens rows the plant does not yet answer — "grafted is not grown", made mechanical.
- The third set is the stack inventory: one row per language, runtime, framework, dependency, infrastructure component, datastore, external and AI service, design surface, and regulatory exposure the scouts found, each anchored to the source path that proves it. Each carries the artifacts growth owes it and whether it needs upstream documentation retrieved this run. `UNGROUNDED` is what stops a library or best-practices page being written from model memory.

### Added — `templates/prompts/growth-coverage-record.md`
- The canonical schema of `.cypress/coverage.json`, superseding `growth-completeness-ledger.md`. Tracked beside the `.cypress/seed.json` stamp, because a record whose purpose is to outlive the run cannot be gitignored scratch.

### Added — agent frontmatter `plant_knowledge:`
- Fourteen roster agents now declare the plant collections they must be able to read before they can work on a project at all. This is what makes "every agent has its project-specific data" a checkable claim rather than an intention.

### Changed — `templates/prompts/growth-evidence-ledger.md`
- New §12 interface & design surface, §13 regulatory exposure, §14 normative standards; uncertainties move to §15. A collection with no ledger section is a collection no plant ever grows — the schema's intake is why `design/` and `legal/` were empty, not the authors.

### Changed — `protocols/grow.md`
- The unified shape names `design/` and `tools/`; Phase 4 tells an author to write both; the cross-cutting scout assignment gains the interface surface, regulatory exposure, and the external standards the stack is held to, and says plainly that the list is derived from the roster.
- Phase 2 reconciles the ledgers into the stack inventory (`grow.stack-inventory`) and runs `--plan`; the external pass covers every item the plan marks `grounding.required`, not only §5-flagged dependencies.
- `grow.completeness-contract` is now the loop — inventory, plan, grow, lint, repeat while findings remain — and Phase 6 gates on a green audit.

### Changed — `protocols/graft.md`
- Phase 5 runs grow's loop rather than a graft-shaped imitation of it: `--plan` against the new seed opens a row for every collection and specialist this graft carried, and for the domains an older seed never gathered evidence for. Phase 7 gains the coverage gate; `STALE` blocks auditing a record planned against an older seed.

### Changed — `templates/knowledge-graph/graph-lint.py`
- The grown-plant test reads `.cypress/coverage.json` instead of the discarded ledger. A plant that had been grown stopped looking grown the moment its scratch was cleaned, and silently dropped its `plant:` block back to warnings. Note the timing moves with it: the record appears at grow Phase 2 (`--plan`) where the ledger appeared at Phase 6, so a planned-but-unfinished plant now fails Rule 14 rather than warning. `grow.plant-facts` asks for the block in Phase 1, so the facts are due before the record exists.

### Added — `install.sh` writes the seed stamp
- `.cypress/seed.json`, recording the seed name, the version just placed, the date, the adapters installed, and `installed_from` when it advanced over an older stamp. `protocols/graft.md` has described this marker since 4.6.0 as the base every three-way merge needs, but nothing ever wrote it: a plant's base was whatever a steward happened to keep by hand, and `growth-audit.py`'s check that a plant's stamp agrees with its coverage record could never fire because the stamp did not exist. Both are now live — a coverage record planned against a seed the plant does not carry reports `STALE`.

### Changed — `templates/prompts/growth-author-brief.md`
- Its ledger-section → deliverable map gains `design/` → §12, `legal/` → §13, and points `best-practices/` at §14. The scout gathering the evidence and no author being told to use it was the same omission one step downstream.

### Changed — `INSTALL_PROMPT.md`, `agents/growth-orchestrator.md`, `agents/growth-scout.md`
- The completeness contract is stated as the commands that prove it. The scout is told to gather the three domains a project's own code advertises least.

### Fixed — the first cut of the gate reported green on an ungrown plant
An adversarial review of this increment found the audit passing the exact plants it was written to catch. Each is fixed and pinned by a regression case:
- **Coverage is measured as the body the PLANT authored**, not as any byte-difference from the template. Appending one character to the seed's own `design/README.md` or `legal/index.md` marked those collections COVERED — and their agents with them — which is the "a one-word edit passes" failure the tool exists to close. `is_substantive` now subtracts the lines inherited from the seed template at the same path and holds the 400-byte floor against what remains.
- **Agent coverage is all-of, not any-of.** Pooling an agent's declared collections let one `best-practices/` page written for the implementer cover `ui-ux-designer` with an empty `design/`. The audit now names which declared collection is empty.
- **An inventory row closes on the same terms as every other row.** A bare `status: UNKNOWN` with no blocker passed non-fatally, so any design surface or regulatory exposure could be waved out of the inventory.
- **Grounding must cite a filled file under `docs/graph/sources/`.** `docs/graph/sources/` itself, the seed's untouched sources README, and absolute paths all satisfied `UNGROUNDED` — the only check standing between a library page and model memory.
- **A planned artifact with no `path` is `BLANK`**, not silently skipped.
- `resolves()` requires a real file inside the plant: no directories, no absolute paths, no escaping the plant root; `path:12:5` suffixes strip.
- `${{ github.ref }}` is a CI expression, not an unfilled placeholder — a runbook authored from real CI evidence no longer reports `HOLLOW`.
- A record naming no `seed_version` is `STALE`; the check previously disabled itself when the field was absent.
- A malformed record is named and exits 2 instead of raising; `--json` answers in JSON when no record exists; a leaf collection's `.unfilled.md` marker is seen; an `ABSENT` row still carrying the seed's scaffold says which file and how to close it; the unused `--force` flag is gone.

### Tests
- `tests/test-growth-audit.sh`: fourteen cases — a plant with no record fails; `--plan` derives `design/`, `tools/`, `legal/`, every runbook, and the `ui-ux-designer` and `legal` agent rows from the seed; planned artifacts are checked one by one; a placeholder-bearing page is `HOLLOW`; an unreasoned absence is `UNJUSTIFIED`; a `COVERED` claim the plant's files contradict is caught for both a collection and an agent; `--agents` answers alone; a fully grown plant passes; a record planned against an older seed is `STALE`. Case 10 is the false-green regression — a plant whose `design/` and `legal/` hold nothing but the seed's own scaffold plus one byte, an inventory row closed with a bare `UNKNOWN`, a planned artifact with no path, and grounding cited to the sources directory — asserted to exit 1. Cases 11-13 pin all-of agent coverage, absolute-path evidence, and the malformed-record exit. Case 14 walks the honest-absence path end to end — a plant with no interface and no regulatory exposure establishes those absences, is told its collections still carry the seed's unfilled scaffolds and which command disposes of them, and passes once it has. The green case until then could only be reached by covering everything, so the path a real project takes was never shown to work.
- `tests/seed-lint.py`: growth-intake parity — every collection `install.sh` creates must appear in grow's shape diagram and Phase 4, must have a section in the evidence-ledger schema that feeds it (the four collections that are outputs of the growth run rather than findings about the source are exempt by name), and every `plant_knowledge:` target must be a collection the seed installs; every inventory kind the tool plans for must be described in the record schema, and every verdict `protocols/grow.md` or `protocols/graft.md` names must be one `tools/growth-audit.py` actually emits — a protocol promising a check that does not exist is the same class of lie as a gate that asserts nothing. The collection set is imported from `tools/growth-audit.py` rather than re-derived, after the second derivation was found already drifted — it skipped root-level leaves the audit makes required rows. The ledger arm is the one that catches the 6.9.0 shape of this defect: verified against a scratch seed where a new collection is wired into the diagram and Phase 4 but has no ledger section, so an author would still have nothing to write it from. This is the check that would have caught the defect it was written for. Its dangling-reference arm now skips `CHANGELOG.md`: an append-only record names files as they stood, and a later rename cannot be fixed there without falsifying the entry.
- `tests/test-full-install.sh`: the stamp carries the manifest version and the installed adapters, a first install records no `installed_from`, and a re-install over an older stamp records the version it advanced from.
- `tests/test-orchestration-entry.sh`: pins the coverage record, the audit tool in grow and graft, `grow.stack-inventory`, the two intake domains, and `plant_knowledge:` on the two specialists that were missing it.

## 7.2.1 — plant facts are the owner's explicit choice; spec revisions are not version pins (2026-09-08)

### Added — `install.sh`
- `--environment-class`, `--commit-attribution`, `--deliverable-language`, `--comment-language`: the four facts of the router's `plant:` block, passed at install time. Each fills its placeholder in `docs/graph/index.md` only; a declared value is never overwritten; an unknown environment class is refused; facts still unset are named as a NEXT STEP. `INSTALL_PROMPT.md` and `GRAFT_PROMPT.md` ask the owner for them before running; growth already did.

### Changed — `core/method/engineering-posture.md`
- `engineering-posture.sources-of-truth`: an installed, generated or deployed file is never edited in place; the change reaches the target only through the project's own installer or deploy path, in the same sitting.

### Fixed — `templates/knowledge-graph/graph-lint.py`
- The version-pin rule flagged a specification revision cited beside its identifier (`SPEC-0002 v0.2.0`) as a dependency pin. A project-artifact identifier directly before the token now exempts it.

### Tests
- `tests/test_graph_lint.py`: a spec revision citation passes; a bare version still fails.
- `tests/test-full-install.sh`: the plant-facts flags fill the block, an invalid class is refused, a declared value survives a re-install, and a bare install names the unset facts.

## 7.2.0 — bounded execution as a guard, and five estate standards folded into their owners (2026-09-07)

### Added — `integrations/claude-code/bound-hook.py`, `protocols/toolcraft.md`
- `toolcraft.bounded-execution`: every command an agent runs is bounded, and anything that may outlive the bound is detached, logged to a durable file, and terminated by a marker — six clauses covering the bound, the detached launch, bounded polling, liveness before "running", kill by recorded pid, and completion by marker. A timeout alone covers only the first.
- `.claude/bound-hook.py`, a `PreToolUse` hook on `Bash`: refuses a blocking-prone shell command (service control, process signalling, package managers, installers, builds, log followers) that carries neither an explicit bound nor a detached launch, and prints both accepted forms; it inspects the payload of `bash -c`, `sh -c` and `eval`, treats a pipe into a shell as an installer, reads separators only outside quotes, and exempts read-only service queries and dry-run builds. Wired in `settings.json` without `|| true` — the one guard among context hooks — while the script itself can only exit 0 or 2 and every internal failure path exits 0. `install.sh` places it; the pattern list is a commented constant.
- `docs/plans/grill-7.2.0-bounded-execution-and-estate-standards.md`: the plan-of-record for this release.

### Changed — doctrine nodes, one sharpening each under the fact it already owns
- `verify.status-evidence` (`protocols/verify.md`): a specification is not promoted to a live status until executable assertions covering its contracts exist and pass, in the same change that adds them.
- `verify.null-result` (`protocols/verify.md`): the criterion that decides a change is written before the measurement runs; a failing result is a recorded negative and the change is reverted.
- `release-posture.ordering` (`core/method/release-posture.md`): a tool that generates or recovers a change stages it as a separate full copy and does not apply, restart or deploy on its own; applying, promoting and activating are distinct authorizations (its default mode stays the design posture's report-only rule).
- `vcs-posture` § "Publishing is a separate authorization": the list now names restarting, reloading or stopping a running service, killing a process the agent did not start, and touching a live workload.
- `design-posture.anti-patterns` (`core/method/design-posture.md` §8): an accepted-but-inert setting, parameter or code path announces itself where it is accepted, or is documented as dead.
- `protocols/toolcraft.md` gains a `load_when` phrase for the stuck-command case; `est_tokens` re-measured on every edited node.

### Fixed — `documentation/`
- A host path in the documentation named a user's home directory; replaced with a placeholder. The agnosticism lint that guards the diff would have refused it as a new line.

### Fixed — `tests/test-graft-tools.sh`
- Two `sed -i ''` invocations were BSD-only and made the whole suite fail on GNU sed; both now use the portable `-i.bak` form.

### Tests
- `tests/test-bound-hook.sh` (new, registered in `run.sh`): every accepted and refused form of the guard, the non-Bash and malformed-stdin paths, and that a refusal names both accepted forms. Proven red before the hook existed.
- `tests/test-full-install.sh`: asserts `.claude/bound-hook.py` lands.

## 7.1.1 — the graft's safety net and its engine check made honest (2026-09-07)

### Fixed — `install.sh`
- `--force` backs up every file it replaces instead of deleting it. It skips the prompt and the warning, never the backup. Graft Phase 7 names the installer's backup as its safety net and the customization audit reads those backups, so a forced install left a graft with nothing to audit and no way back.

### Fixed — `tools/graft-audit.py`
- The engine-currency check excludes a `PROJECT CONFIG` assignment across all its physical lines. One that spans several lines in the seed and one in the plant left its continuation lines reading as seed engine lines missing from the plant: a false `graph engine STALE` on a gate that blocks a graft. A real engine line absent from the plant still reports STALE.

### Tests
- `tests/test-full-install.sh`: an edited `.claude/settings.json` survives a `--force` re-install as a backup carrying the plant's edit.
- `tests/test-graft-tools.sh`: a multi-line config assignment reads as current; a genuine engine improvement absent from the plant still reports STALE with its count.

## 7.1.0 — humanizer skill, prose posture, prose-lint; documentation rewritten as prose (2026-09-07)

### Added — `skills/humanizer/SKILL.md`, `core/method/prose-posture.md`
- `skill.humanizer`: the procedure for prose a person reads (documentation, README text, ADR and spec bodies, runbooks, delivery summaries, pull-request descriptions, commit messages): document contract, three execution levels, the five rewriting passes, drafting from notes, verification and the adversarial pass, five output modes (file, embedded, drafting, rewrite, audit), and where it runs (deliver, canonize, adr-writer, spec-author, harvest). Adapted under MIT from the humanizer skill and the human-prose doctrine; notices in `skills/humanizer/LICENSE.upstream`.
- `method.prose-posture`: the doctrine the skill applies: meaning governs style, the information contract, claim classes, structure carries emphasis, genre profiles for the document types this system produces, voice as a constraint, the diagnostics A–X, the anti-patterns of editing (no synonym roulette, no universal word or punctuation bans, no planted imperfection, no detector chasing, no over-editing stable language), authorship and provenance integrity, decision rules, stop conditions. Registered in `manifest.json` `kernel`; installed to `docs/graph/method/`.

### Added — `tools/prose-lint.py`
- The mechanical floor under the skill: detectable tells reported as `path:line: §N|letter strong|weak` (humanizer §1–§25 and human-prose A–X), a dash rate per 1,000 words with `--strict` and `--sample <file>`, weak clusters, and `--against <rev>` fact preservation over numbers, headings, inline code, fenced blocks, link targets and requirement levels (must, must not, shall, should, may, never, required, prohibited). Prose only: frontmatter, code, tables, link targets and HTML comments are masked. Exit 0 clean, 1 findings, 2 usage or no file matched.
- Delivered to plants as `docs/graph/prose-lint.py` (`install.sh`), registered in `tools/graft-audit.py` `DELIVERED_TOOLS`.

### Changed — wiring
- `protocols/deliver.md` quality bar: the full-form summary, pull-request description and commit message pass the skill in embedded mode with no strong tell. `protocols/canonize.md`: the brief carries a prose pass for what the librarian writes, with `--against HEAD` before graph-lint. `protocols/graft.md`: `prose-lint.py` in the fast-forwarded tool list. `agents/09-docs-librarian.md`: peer and audit question. `skills/adr-writer/SKILL.md` step 12 and `skills/spec-author/SKILL.md` sign-off: the prose pass before the status flips.
- `manifest.json` skills roster: humanizer (14 skills). `INSTALL.md` count. `templates/knowledge-graph/index.md`: router rows for `skill.humanizer` and `method.prose-posture`.

### Changed — documentation
- `README.md`, `DOCUMENTATION.md`, `documentation/*.md` rewritten with the skill in file mode: prose only; numbers, headings, code spans, link targets and requirement levels identical to the previous text. Entries for the humanizer skill, the prose posture node and prose-lint added; skill count 14.

### Tests
- `tests/test-prose-lint.sh` (new, in `tests/run.sh`): clean passes; each planted tell is named with file:line; masked regions are never reported; weak-alone passes, a weak cluster fails; `--strict`, `--sample`; `--against` catches a dropped number, a reworded heading and `must` changed to `should`; a vacuous scan exits 2; `scan()` importable.
- `tests/test-full-install.sh`, `tests/test-unified-graph-install.sh`: `docs/graph/prose-lint.py` delivered and runnable. `tests/test-graft-tools.sh`: registry mapping for prose-lint.

## 7.0.1 — the graft audit's kernel check gates, and recognises a recorded kernel boundary (2026-09-07)

### Changed — `tools/graft-audit.py`
- The kernel-currency check now gates the exit code (it printed and passed before). Three verdicts replace byte-identity: `current`; `KERNEL STALE` when a seed line is missing from the plant body (blocks); `KERNEL EXTENDED` when the body is the seed body plus plant-authored lines (blocks) — unless a standing `deviation.*` node with `departs_from: kernel.body` exists under `docs/graph/nodes/`, in which case the audit reports the deviation and its `ends_when` and passes. Blank forms (`_*`, `*.template.md`) never count as deviations; a deviation never excuses a stale body.
- `protocols/graft.md` "Kernel current" states the three verdicts and the rule for a plant-added kernel line: move it into a graph node or record the deviation; re-apply after every graft.

### Tests
- `tests/test-graft-tools.sh`: kernel currency — identical/current, stale blocks, extended blocks, closed or off-topic deviation does not cover, standing `kernel.body` deviation clears and surfaces `ends_when`, stale stays stale under a deviation, blank template ignored.

## 7.0.0 — lifecycle status in frontmatter, plant-declared facts, deviation nodes, scaffold pruning, estate standards (2026-09-06)

The node contract gains a machine-readable lifecycle status, a `plant:` block of
owner-declared facts, and a `deviation` node kind; three delivered tools and a
session-start hook make them operational; the method surface gains five posture
nodes and sharpenings across verify, design, engineering, delegation and the
close-out protocols.

### Changed — node contract (`templates/knowledge-graph/_schema.md`, `graph-lint.py`)

- `status:` lives in frontmatter, in one vocabulary — `open | deferred | hotfix |
  rejected | superseded | closed` — with kind extensions (ADR `proposed | accepted`;
  spec `draft | active | implemented | back-written`; deviation `standing`) and
  required companions (`owner`, `reopen_when`, `superseded_by`, `status_evidence`,
  `ends_when`, `status_date`). A body `## Status` is a pointer; a differing body
  value is a lint failure. `legal_status` in the legal corpus is unchanged.
- New kind `deviation`: a standing, reasoned departure from a named standard —
  `departs_from`, `reason`, `scope`, `ends_when`, `recorded_in`.
- `index.md` frontmatter carries `grown:` and a `plant:` block —
  `environment_class`, `commit_attribution`, `deliverable_language`,
  `comment_language`. Missing or unfilled: error on a grown plant, warning on an
  adopted one.
- Linter rules 12–14 enforce the above; `--plan` on a rootless graph with no match
  returns an empty set instead of raising. Seven regression tests added.
- Every templated artifact (`adr`, `spec`, `threat-model`, `data-contract`,
  `prompt-contract`, the router) now begins with frontmatter; the seed's
  `<!-- Template -->` header follows it. Specs and decisions index tables are
  rendered views regenerated from the register.

### Added — tools, delivered to plants

- `tools/status-register.py` → `docs/graph/status-register.py`: lint role (vocabulary,
  companions, body/frontmatter agreement, `--strict-unknown`) and query role
  (`--open --hotfix --deferred --rejected --by-kind --since --json --summary`);
  blank forms (`templates/**`, `_*`, `*.template.md`) are never items.
- `tools/status-migrate.py`: one-time body-prose → frontmatter migration for adopted
  and pre-7.0.0 plants; exact mappings, annotations carried as `status_note`,
  `not recorded` written where the artifact does not state a successor, idempotent,
  dry-run by default.
- `tools/graft-audit.py --unfilled [--rename | --prune]`: reports docs leaves
  byte-identical to their `templates/docs/**` template; rename leaves a
  `<name>.unfilled.md` marker the installer honours; `verification.md` exempt when
  it carries an `executed` gate row; `*.template.md` and `_*` exempt.
- `install.sh`: delivers `status-register.py` as fast-forward machinery; honours
  `.unfilled.md` markers in `place_docs_skeleton`; installs the session-start hooks; places
  `.claude/settings.json`, `.prime/agent/settings.json` and `opencode.json` through
  `place_file`, so an edited copy is backed up instead of silently overwritten.
- `integrations/claude-code/status-hook.py` (`SessionStart`, registered in
  `settings.json`), `integrations/github-copilot/hooks/status.json`,
  `integrations/prime-agent/status-extension.ts` (first prompt of the session):
  each injects `status-register.py --summary` once; fail-open; nothing crosses the
  spawn boundary.
- `templates/docs/nodes/_deviation.template.md`: the deviation form.

### Added — method nodes

- `core/method/secrets-posture.md` (`secrets-posture.channel`, `.recording`, `.compromise`,
  `.lifetime`), `release-posture.md` (`release-posture.artifact-identity`, `.readiness`,
  `.dependency-graph`, `.advisories`, `.ordering`, `.rollout`),
  `incident-posture.md` (`incident-posture.containment`, `.closure`, `.evidence`,
  `.sequencing`, `.residuals`, `.register-closure`), `contract-posture.md`
  (`contract-posture.required-input`, `.domain`, `.unversioned`, `.ordering`, `.errors`,
  `.authorization`, `.read-surfaces`, `.logging`), `vcs-posture.md`
  (`vcs-posture.local-resting-state`, `vcs-posture.publish-authorization` — a mandate: no push,
  default-branch change, deploy, or lifted no-change rule without explicit owner
  authorization naming the act; `vcs-posture.no-worktrees`; `vcs-posture.plant-settings`).
  Listed on the router's posture row.

### Changed — verify, design, engineering, holistic-editing

- `protocols/verify.md` owns `verify.status-evidence` (`closed` means evidenced),
  `verify.measure-integrity`, `verify.composition`, `verify.characterize`,
  `verify.tool-faults`, `verify.silent-substitutes`, `verify.test-first` (gate-side);
  gate-state, null-result, risk-depth and anti-pattern text sharpened.
- `core/method/design-posture.md` owns `design-posture.seam-variation`,
  `design-posture.structural-invariants`, `design-posture.converge-on-drift`,
  `design-posture.generated-artifacts`, `design-posture.doc-code-precedence`,
  `design-posture.project-contract-outranks`, `design-posture.maintained-primitives`; §8
  restrictive-policy sharpened (silent fallback is fail-open; never weaken a control
  to clear a symptom; destructive operations default to report-only).
- `core/method/engineering-posture.md`: increments homogeneous in risk; classify
  blast radius before live infrastructure; separate the mapping/restoring pass from
  the changing pass; route an owner's decision to the owner and leave it open.
- `skills/holistic-editing/SKILL.md`: land a fix once at the seam that owns it — the
  placement half of the class sweep.
- `agents/multi-agent-architect.md`: workers get a bounded step, never a separate
  git worktree.

### Changed — close-out and knowledge protocols

- `protocols/canonize.md` owns `canonize.status-review` (run `--open --hotfix`;
  ask, item by item, whether it moved) and `canonize.deviation-capture` (a departure
  from an owned standard is asked *why* and written to both the ADR and a
  `deviation.*` node); the brief carries both.
- `protocols/deliver.md` owns `deliver.numbered-decisions`: decisions routed to the
  owner are numbered, individually approvable items.
- `protocols/grow.md` owns `grow.plant-facts` (Phase 1 asks the `plant:` block once;
  `grown: true` set at Phase 6); the completeness contract fails on an unfilled
  scaffold; pre-7.0.0 plants run `status-migrate.py`.
- `protocols/graft.md`: `deviation.*` nodes and plant `status:` frontmatter are the
  plant's; Phase 7 reports unfilled scaffolds (`--rename` default, `--prune` on the
  steward's say-so); status migration joins the layout migration.
- `skills/adr-writer/SKILL.md`: frontmatter status vocabulary; superseding = new
  `accepted` + old `superseded` with `superseded_by`; "do nothing now" is `deferred`
  with `reopen_when`.
- `skills/context-router/SKILL.md`, `skills/knowledge-graph/SKILL.md`: one owner per
  concern; one name per concept; provenance declared; knowledge base kept small and
  typed; status rule as a pointer to the schema; a standard's match surfaces its
  `deviation.*` exceptions.

### Tests and documentation

- `tests/test-status-register.sh`, `tests/test-status-migrate.sh`, extended
  `test-graft-tools.sh`, `test-unified-graph-install.sh`, `test-full-install.sh`,
  `test_graph_lint.py`; all wired into `tests/run.sh`.
- `DOCUMENTATION.md`, `documentation/protocols-reference.md`,
  `documentation/corpora-and-integrations-reference.md`, integration READMEs,
  `manifest.json` updated for the tools, hooks and gates above.

## 6.14.0 — null-result proof, class sweep, host parity, restrictive policy (2026-09-06)

Four new fact keys, two prose extensions, and the agnosticism check extracted
into a reusable, delivered linter.

### Added — `verify.null-result`

- `protocols/verify.md` A gate that executed and found nothing reports its
  positive control alongside the zero: an unproven probe returns the same empty
  result as a clean system. The report states the coverage the control
  establishes. Control depth follows the same blast-radius rule as gate depth.
  New anti-pattern: "The scan came back clean." Clean against what?

### Added — `holistic-editing.class-sweep`

- `skills/holistic-editing/SKILL.md` Where a defect has siblings, the unit of
  work is the defect class: establish the class, fix every affected member,
  report which were searched, affected, and already clean. A sweep that cannot
  be enumerated is a claim, not a result.
- The **Scope rule** is amended in the same pass: "unrelated issues get filed,
  not fixed" now marks *unrelated* as the operative word — another instance of
  the same defect is the same work. The sweep is bounded by the defect's
  identity, the scope rule by its relevance.
- New forbidden move (fixing the handed instance while known siblings keep the
  defect) and a new self-check question.

### Added — `engineering-posture.host-parity`

- `core/method/engineering-posture.md` §13. A green result on the authoring
  host is evidence about the authoring host; the target is authoritative for
  claims about the target. Two corollaries: validate where it runs or state
  that you did not, and a file resolved from the working tree but untracked
  does not exist for CI, a teammate, or the artifact. The same holds for a
  local model, service, or credential standing in for a remote one.

### Added — `design-posture.restrictive-policy`

- `core/method/design-posture.md` §8. A restrictive rule is designed against
  two sets: what it must catch and what must keep working. Enumerate what it
  will deny and check the common paths, not only the motivating one; where the
  rule is positional, include what its placement displaces. State the invariant
  it may not violate in the same change.

### Changed — implementer and reviewer

- `agents/02-implementer.md` New precondition: name the caller this increment
  will be reached through. New bullet under "Integrate, don't bolt on": a
  function, module, script, role or config that nothing references is not
  implemented. The diff is not additive, but the reachable program is unchanged.
- `agents/03-reviewer.md` Matching integration-coherence finding: added surface
  with no referrer.

### Changed — `delegation.briefs`

- `core/method/delegation.md` A brief carries each constraint at its stated
  strength. "Avoid X where you can" is a preference; "no X" is a bound.
  Restating either as the other is a brief-fidelity defect — hardening a
  preference is as much a corruption as relaxing a bound.

### Added — `tools/agnosticism-lint.py`

- Standalone parameterized linter: `--root`/`--file`/`--glob`/`--forbid`,
  exit 0/1/2, `path:line: message` findings, importable as
  `scan()`/`iter_files()`. Forbidden terms are the caller's; the seed passes
  none.
- `tests/seed-lint.py` calls it instead of keeping a second copy; findings
  render in its existing `path: message` form, byte-identical to before.
- `tests/test-agnosticism-lint.sh` (8 assertions, fixtures under
  `tests/fixtures/agnosticism/`) wired into `tests/run.sh` ahead of the
  seed-lint suite.
- `documentation/protocols-reference.md` documents the tool inside harvest
  Gate 1; its closing provenance line is corrected to include `tools/`.

### Fixed — the agnosticism floor is delivered, not deposited

- `protocols/harvest.md` Phase 4's agnosticism scan names the tool as its
  mechanical floor, with the invocation and its limit: it reports what a regex
  can see, the stack-fingerprint and domain-noun judgment stays human, and a
  clean run is not a pass on its own.
- `install.sh` `place_graph_scaffold()` delivers it as
  `docs/graph/agnosticism-lint.py`. It carries no project config, so it
  fast-forwards like `agent-lint.py` rather than joining the add-if-missing set.
- `protocols/graft.md` names it on both sides of the rootstock line: the lint
  belongs on what a plant sends up, never on what it keeps.
- `protocols/grow.md` runs it over what a growth authors that is meant to
  travel; everything else a growth authors should name the project.
- `INSTALL_PROMPT.md` holds a newly-authored project-agnostic expert definition
  to that word.
- `tools/graft-audit.py` counts it as scaffold machinery (`SCAFFOLD_FILES`,
  `seed_source_for`).
- `tests/test-unified-graph-install.sh` and `tests/test-full-install.sh` pin
  presence and in-plant execution.

## 6.13.1 — a reusable skill belongs in the plant, not the global harness (2026-09-02)

A `question` skill authored during a Prime Agent session on a plant landed in
the GLOBAL `~/.prime/agent/skills/` (private to the user, uncommitted, invisible
to the team and CI) instead of the plant's own `.prime/agent/skills/`. Root
cause: the prime-agent native-execution overlay routed *all* reusable wins —
skills included — to the continual harness, contradicting the toolcraft rule
(§3.8), whose home for a project skill is the graph node `docs/graph/skills/`
projected into each harness dir the plant uses.

### Fixed — prime-agent overlay conflated project skills with harness memory

- `integrations/prime-agent/APPEND_SYSTEM.md` Close-out section rewritten to
  route by artifact type into THREE non-overlapping homes: project knowledge →
  `docs/graph/`; a durable TOOL or project SKILL (any authored `SKILL.md`) →
  the plant (`docs/graph/skills/<name>.md` + `.prime/agent/skills/<name>/`,
  committed), never the global `~/.prime/agent/skills/` and never the continual
  harness; a cross-session OPERATING lesson → the continual harness via
  `refine.run(...)`.
- `integrations/prime-agent/README.md` Close-out bullet aligned to the same
  routing (reusable tool/skill in the plant, operating lessons in the harness).

## 6.13.0 — the kernel always fast-forwards; harvest imports must be reachable (2026-09-02)

A live graft exposed two silent, high-impact holes: a plant grafted across
several versions was left on its OLD kernel, and a harvest folded a corpus into
the seed while leaving the reusable expert behind and unwired.

### Fixed — `install.sh` never fast-forwarded a stale kernel body

- `place_kernel` shared `CLAUDE.md`↔`AGENTS.md` by symlink but, when the real
  kernel file already existed and was stale, only re-pointed the symlink and
  left the OLD body in place — and made **no `.bak`**, so `graft-audit.py` was
  structurally blind to it. The kernel loads on every session of every adapter,
  so a graft could leave the whole plant on a superseded kernel invisibly.
  `place_kernel` now always brings the canonical real kernel file to the current
  seed kernel (with a per-file backup, idempotent, symlink-degradation
  preserved), then points the sibling at it. Regression added to
  `tests/test-full-install.sh` (graft over a stale kernel must FF the body and
  leave a backup).

### Added — `graft-audit.py` kernel-currency check

- The audit now compares the plant's live `AGENTS.md`/`CLAUDE.md` against the
  seed's `core/AGENTS.md` directly (mirroring its engine-currency check), so a
  stale kernel is caught even when no fresh install ran. `protocols/graft.md`
  Phase 7 gains a **Kernel current** gate (byte-equal kernel on every adapter;
  no adapter the plant uses may be silently skipped) and the same line in its
  integrity-gate template.

### Changed — `protocols/harvest.md`: imports must be faithful AND reachable

- Phase 4 gains three fail-closed gates and a new owned fact
  `harvest.availability-gate`: **Faithful import** (a reusable expert/skill/tool
  is folded in at full generalizable fidelity, never thinned to a stub — only
  plant-specifics stripped); **Availability** (every harvested artifact must be
  wired into the `install`/`grow`/`graft` withdraw flow that delivers it — a
  corpus page reachable by its withdraw contract and its `index.md`, a
  base-roster promotion present in every roster ground-truth surface, an
  agent/skill-corpus entry with a live withdraw path — an unreachable import
  BLOCKS; harvest's mirror of grow's "grown, not just installed"); and **Plant
  untouched** (harvest is inbound-only, the donor plant is read-only; any write
  to the plant BLOCKS). Self-consistency now requires the seed's FULL
  `tests/run.sh`, not a partial run. Quality bar and "what you do not do"
  updated to match. `est_tokens` 7000 → 7600; graft 9790 → 10000.

### Fixed — `protocols/grow.md`: tool & skill corpora now reachable at growth

- Applying the new availability gate retroactively surfaced an asymmetry: `grow`
  withdrew `agent-corpus`, `legal-corpus`, and `library-corpus` (via
  `ingest-library`) but had **no path** to `tool-corpus` or `skill-corpus`,
  though both withdraw contracts name `grow` — so a harvested portable tool or
  reusable skill only reached a plant via a later `graft`, never at growth time.
  `grow` now withdraws both on evidence (stack-matched portable tool; a
  procedure the source actually performs), grounded and never fabricated,
  mirroring its existing `agent-corpus` discipline. All five corpora are now
  reachable by both `grow` and `graft`; `install` ships the base roster and the
  docs skeleton (incl. the legal collection scaffold the legal agent needs).

### Fixed — `tools/graft-audit.py`: audit the prime-agent adapter

- The customization audit mapped `.claude`/`.codex`/`.opencode` projections but
  not `.prime/agent/`, so a buried customization under the prime-agent adapter
  read as UNMAPPED and could be missed. Added `.prime/agent/` to the adapter map.

## 6.12.0 — legal analyst promoted to base roster (2026-09-02)

Harvested from a mature plant: the `legal` specialist moves from the suggested-
expert catalog (`agent-corpus/`) to the base roster (`agents/14-legal.md`),
making corpus-bound regulatory-compliance analysis a first-class seed capability
shipped to every plant by default.

### Added — `agents/14-legal.md`

- **Charter:** regulatory-compliance analyst. Owns reasoning about externally-
  authored rules (regulatory codes, standards catalogs, compliance requirements)
  against a curated, verified legal corpus (`docs/graph/legal/`) as its only
  knowledge source — never live search, never model memory.
- **Corpus rule:** every legal claim is bound to a corpus entry; a gap produces
  an explicit refusal (`not recorded — requires research-scout ingest`), never a
  reconstructed citation.
- **Four-part finding discipline:** separates verified technical fact, cited
  obligation, explicitly-labelled assessment, and qualification boundary (the
  standing note that final legal qualification belongs to a named human role).
- **Citation ledger:** a fail-closed deliverable gate — any legal claim with no
  corpus-entry row blocks the deliverable.
- **Neighbours:** pairs with `security` (technical posture) and `research-scout`
  (corpus ingest); distinct from both.
- Frontmatter: `model: opus`, `can_delegate: false`, `est_tokens: 2400`.

### Changed — roster surfaces

- **`manifest.json`:** version `6.11.0` → `6.12.0`; agents[] gains `legal`.
- **`core/AGENTS.md` (§1):** roster line gains `legal`.
- **`core/method/delegation.md`:** roster table gains `legal` row.
- **`README.md`:** 18-agent team → 19-agent team; layout block gains `legal`.
- **`agents/_routes.golden.tsv`:** six new legal routing exemplars.

### Changed — `agent-corpus/legal.md`

Now a pointer to the base-roster agent, not a suggested-expert definition.

### Added — legal-corpus withdrawal contract (already present)

`protocols/harvest.md` already documents the legal-corpus withdraw contract;
`install.sh` already places `legal-corpus/` to `docs/graph/legal/`. No change
needed — the machinery was present; only the consuming expert was missing from
the base roster.

## 6.11.0 — growth grounded in the outside world; the librarian rebalance made mandatory (2026-09-01)

A live install executed `grow` to the letter and still failed its spirit:
it read only the project's own files, never spawned `research-scout`,
shipped a thin `libraries/` index as COVERED, wrote a descriptive
`best-practices/`, and marked `sources/` ABSENT with "no external
information was consumed" — circular, since none was ever retrieved. It
also skipped the whole-graph librarian pass. The mechanisms existed
(`research-scout`, `ingest-library`, Phase 5); the canonical workflow
never dispatched them. Now it does.

### Changed — `protocols/grow.md`

- **Worker topology step 3 (new)**: after ledger reconciliation, dispatch
  Sonnet-class `research-scout`s for every ledger-§5 dependency flagged
  architecturally significant / cross-cutting / security- or
  operations-critical, and for the external standards the project is held
  to — version-pinned upstream docs into `docs/graph/sources/` per
  `ingest-library`. "A growth that spawns only growth-scouts has gathered
  half its evidence."
- **Boundaries**: "executable source is the truth" is explicitly scoped to
  claims *about this project*; upstream documentation is the primary
  evidence for what a dependency or standard *is*. Web retrieval is in
  scope for growth; Git publishing is not.
- **Phase 2**: the external pass is a gated step before authoring, with a
  recorded dispatch list the completeness ledger audits against; a host
  with no web retrieval is a named blocker, never a silent thin index.
- **Phase 4**: `libraries/` rich pages must ground in the retrieved
  upstream material (smoke test recorded as a pending backfill — growth
  runs no application code); `sources/` names the circular-absence defect;
  `best-practices/` is normative — the standard, cited, plus the project's
  observed stance.
- **Phase 5**: retitled the librarian rebalance pass — a mandatory named
  `docs-librarian` dispatch (connect, merge, split, delete, compact
  router) with its report carried in the delivery.
- **Phase 6**: new checks 11 (external grounding, circular-absence audit)
  and 12 (the rebalance pass actually ran).
- **Delivery**: growth closes through `canonize` (§3.7) before reporting.
- Frontmatter: peers gain `protocol.ingest-library` and
  `protocol.canonize`; `est_tokens` 3600 → 4500.

### Changed — the surfaces that execute it

- **`INSTALL_PROMPT.md`**: growth's evidence declared two-sided
  (growth-scouts + research-scouts); Phase 2 names the three historically
  skipped steps (external pass, librarian rebalance, canonize close-out)
  as defects, not judgment calls; the Sonnet model-policy bullet notes
  research-scout's writes are mechanical normalization; Finish requires
  the rebalance report and the canonize close-out.
- **`agents/growth-orchestrator.md`**: step 3 upgrades "on a novel
  dependency" to the mandatory external pass; step 5 runs the rebalance
  before validation; `est_tokens` 1150 → 1300.
- **`templates/prompts/growth-author-brief.md`**: ledger routing for
  `libraries/` now consumes `sources/normalized/`; new `best-practices/`
  routing (normative stance).
- **`templates/prompts/growth-completeness-ledger.md`**: documents the
  three trap rows (`libraries/`, `sources/`, `best-practices/`) whose
  status is audited against the evidence ledgers, not taken at the
  orchestrator's word.

## 6.10.0 — termination bounds made real; every spawn traced (2026-09-01)

Closes the debt recorded in 6.9.2: multi-agent-architect's pre-ship checklist
demanded caps the seed itself lacked. Steward decision: token/time caps are
NOT wanted — the seed's real bounding mechanisms are the depth cap, the
three-attempt boundary, the single-step spawn scope, and the graph's context
budgets, and those four now bound execution without holes. Correlation-id
tracing IS wanted, and now exists.

### Changed — the four bounds close their gaps

- **`protocols/recover.md`** (three-attempt boundary): an attempt that ends
  without advancing its deliverable — no new artifact, evidence, or narrowed
  hypothesis — now **counts as a failed attempt** even though nothing errored.
  A loop that keeps "succeeding" at making no progress previously evaded
  every error-shaped gate; the boundary is the seed's iteration cap, so it
  trips on futility too.
- **`core/method/delegation.md`** (`delegation.step-scope`): the spawn-scope
  overrun now has ONE defined outcome — finish the briefed step (or its
  coherent finishable part), STOP, and hand back naming the remainder for the
  caller to re-slice; absorbing overflow in-place is named as the
  unbounded-spawn anti-pattern.
- `max_spawn_depth` and the graph load-tier/est_tokens budgets were audited
  and left as-is (already lint-enforced end to end).

### Added — spawn tracing (`delegation.tracing`)

- Every delegation carries a caller-minted, dot-chained **`spawn_id`**
  (`orchestrator.3.architect.1`): stated in the brief, echoed verbatim in the
  handback, cited wherever the spawn's work is referenced. The chain
  reconstructs the full delegation path with zero infrastructure, and an id
  deeper than the caller's `max_spawn_depth` is a bound violation on its
  face. Leaves mint nothing. Wired into
  `templates/prompts/handback-payload.md` (new `spawn_id` field), all five
  delegation briefs, and the growth evidence-ledger's handback list.
  `tests/seed-lint.py` now fails any brief/handback template that drops the
  field (planted regression: case 5d in `tests/test-seed-lint.sh`).

### Changed — multi-agent-architect checklist matches the doctrine

- **Termination bounds** no longer demands "hard iteration/token/time caps"
  (scrubbed by steward decision): it now names the real mechanisms — depth
  cap, no-progress-counting retry boundary, single-step spawn scope with
  stop-and-hand-back overrun — each with defined at-boundary behavior. The
  agent-contract workflow step says the same.
- **Cost ceiling** drops the per-task token/latency budget demand; it keeps
  model-tier-per-role and adds the graph's load-tier context budgets.
- **Observability** (correlation-id tracing) is unchanged — and the seed now
  satisfies it via `delegation.tracing`.

## 6.9.2 — the doctrine audit: 18 scoped reviews of the method surface itself (2026-09-01)

6.9.1 proved the gates honest; this release audits what the gates cannot see —
the MEANING of the kernel, protocols, agents, skills, templates, and corpora.
Eighteen scoped read-only doctrine audits (one per surface) fed two
implementation passes. Every fix repairs a verified contradiction, broken
handoff, unexecutable instruction, restatement drift, or plant-breaking
assumption; regression tests were added where a gate could carry the invariant.

### Fixed — the kernel's mandatory routing step now exists on every harness

- `python3 .claude/agent-lint.py --route` was mandated by the kernel,
  delegation.md, the orchestrator, and grow.md on ALL five tools — but
  install.sh placed agent-lint.py only for claude-code: 4/5 single-tool plants
  had an unexecutable mandatory first delegation step. The router now installs
  at **`docs/graph/agent-lint.py`** on every adapter (claude-code keeps its
  `.claude/` projection) and — unlike the config-carrying graph engines —
  FAST-FORWARDS on re-install (identical untouched, changed backed up for
  graft-audit, which now maps it and the golden corpus as seed machinery).
  `agents/_routes.golden.tsv` rides with the roster into every plant so
  `--eval` (a graft exit gate) runs everywhere; roster discovery prefers
  the graph home `docs/graph/agents/` (where a commissioned expert is
  authored) over the `.claude/` projection; every normative reference uses
  the universal path. Regressions in `tests/test-full-install.sh`: all five
  adapters run `--lint`, `--route` (the kernel-mandated step) and `--eval`
  in-plant, and a stale router is proven fast-forwarded with backup.
- Kernel §2's default T3 sequence named a phantom `implement` protocol (no such
  node; implementation lives inside test-first's GREEN phase) — dropped, and
  the three documentation mirrors aligned. Kernel §0's T1 hard edge restored
  tiers.md's fifth condition: "or anything a spec covers".

### Fixed — contradictions an executing agent could not obey

- T2 RED→GREEN merging existed in three conflicting versions (tiers.md vs
  tester charter vs orchestrator): tiers.md now owns the canonical criterion
  (single contract + mechanical RED), the others cite it.
- growth-scout was mandated to write its evidence ledger by three documents
  while its own tools lacked Write and its last line claimed "strictly
  read-only" — Write granted, the read-only bound rewritten to its true scope.
- Implementer/reviewer instructed inline wiki edits the librarian-ownership
  doctrine forbids — now handback-mediated. Tester's bug-fix loop names the
  actor split. Pentest loads the actual threat-model artifact, binds
  protocol.test-first, and the AI red-team gate bar has one owner (security).
- Project-skill cataloging had two irreconcilable homes (`.claude/skills/`
  direct vs graph node + projection): harvest.md's graph-home doctrine now
  rules everywhere (toolcraft, canonize, docs-librarian, skill template,
  skill-corpus entries), stated strictly: the plant creates its own harness
  projection; install.sh projects only seed skills.
- graft.md contradicted itself on `_schema.md`/`index.md` ownership: they are
  project-instantiated, plant-owned — the machinery list, graft-audit's
  exemption set (`SCAFFOLD_FILES`), and a new regression case all agree an
  overwrite of them is a knowledge overwrite.
- verify.md names its handoff (canonize → deliver) and peers; canonize's
  runbook actor matches verify/tester; deliver uses verify's owned three-state
  gate vocabulary (executed/discovered/absent); grill's workflow now fills
  §0–§15 — its own exit bar — and exits through §15.
- Entry-protocol repairs: brainstorm hands off to from-scratch Phase 2 (not 4);
  from-scratch defers to brainstorm-socratic's nine-question budget;
  ingest-library's seed-corpus check is plant-safe and its "fill every
  section" no longer contradicts the template's demand-grown discipline.

### Fixed — tools and their contracts

- graph-lint.py: the pre-growth reachability branch got the 6.9.1 boundary fix
  (the root branch alone had it — a machinery orphan could ride a prefix);
  duplicate node ids are now detected (_schema.md claimed it, nothing enforced
  it); the body-ceiling message states the real rule (170 hard, ~150 aim).
  Regressions in `tests/test_graph_lint.py` (17 tests).
- graft-audit.py: space-form options (`--tokens acme`) were silently dropped —
  the audit ran with default tokens and could print "clean" over a buried
  customization; both flag forms now parse, stray positionals exit 2.
  graft.md's documented invocation includes `--engine=` so the engine-currency
  check it cites actually runs. Regressions in `tests/test-graft-tools.sh`.
- install.sh's Copilot agent projection granted ONE fixed tool superset
  (editFiles/runCommands for everyone, `model:` never emitted as claimed):
  tools now derive from each agent's own allowlist — `editFiles` only with
  Write/Edit, `runTasks` only with Bash, `fetch`/`githubRepo` only with web
  tools; `runCommands` stays a baseline for ALL agents because the GRAPH
  DISCIPLINE bootstrap mandates running the graph router in every session.
  Neither `model:` (Copilot ids churn) nor `Task` (no subagent spawning on
  Copilot — coordinator flows degrade to the single session there, and the
  README says so) is projected. Regression in `tests/test-full-install.sh`.
- claude-code settings.json shipped four schema-invalid dead keys
  (agents/skills/commands/memory) — removed; discovery is by convention.
- _schema.md now documents KIND_PREFIX, the agent-node routing_triggers
  substitution, and the version-check code exemptions; the knowledge-graph and
  context-router skills point at the adopted `docs/graph/_schema.md` rather
  than the pristine seed template; spec-author's contract example uses the
  `### Contract:` form the linter actually counts.

### Fixed — legal corpus grade honesty (129 entries)

- Four cra.md sites claimed `text_form: verbatim` over unquoted paraphrase,
  invisible to legal-lint through multi-id folding — regraded per-id
  ("per id, not uniform"); the mis-formed "Open source:" heading became a real
  canonical entry (128 → 129). Seven dangling GDPR sub-ids repointed to their
  real undivided entries. nis2.md flags the three un-extracted decree articles
  as open ingest work. The table-only id sets carry ISO-style id-formation
  notes. No content, quotation, or grade was invented or upgraded.
- The independent review of this release then caught that the new compound
  grade line DISABLED legal-lint's start-anchored honesty check: the gate now
  captures the full (multi-line) grade value and fires on a `verbatim` grade
  token anywhere in it — which immediately exposed and fixed a fifth stale
  claim in cra.md's penalties block. The same review pass regraded the
  remaining structure-as-verbatim entries per span (`gdpr-art-13`,
  `gdpr-art-15`, `nis2-dir-art-21`, `nis2-dir-art-23`) and converted
  cra-art-14's three minted sub-ids to provision labels citable through
  the parent entry. Regression: the compound-grade fixture in
  `tests/test-legal-lint.sh`.

### Fixed — smaller drifts

Root README symlink-default and "Seven templates" claims; codex README's
phantom `.codex/protocols/`; opencode/prime-agent symlink wording; copilot
hook-path claim; prime-agent CI-parity wiring documented; posture nodes cite
their owning protocols instead of restating them; grow/graft cite the
graph-session-bootstrap home; brief/handback path typos (`.agents/`);
growth-scout-brief's handback field list matches the ledger schema;
prompt-contract template wired to data-ml; golden-corpus comment count;
delegation model-class rule covers adversarial validation (opus) and
mechanical retrieval (sonnet); research-scout's legal-ingest handoff;
LOW/NONE commissioning checks agent-corpus; canonize/docs-librarian check
tool-corpus in the tool half.

### Recorded debt (not fixed)

multi-agent-architect's pre-ship checklist demands hard iteration/token/time
caps with defined at-cap behavior and correlation-id tracing; the seed's own
coordinator system has only depth caps (`max_spawn_depth`) and recover.md's
3-attempt boundary. Known gap, recorded here rather than papered over.

## 6.9.1 — the gates stop lying: false-pass fixes across every linter, idempotent installs (2026-09-01)

A holistic bug hunt (four parallel read-only investigators + orchestrator
verification) found no failure in what the gates test — and eleven ways the
gates and tools could report green without testing anything. Every fix below
repairs a "vacuous pass" or a silent misbehavior; each carries a regression
case that fails on the pre-fix code.

### Fixed — linter false-passes

- **`tests/legal-lint.py`**: `has_field()` matched `**text_form:**` when asked
  for `text` (the `[^:]*` gap swallowed `_form`), so an entry carrying only
  the grade — not the law's words — passed as citable. A `\b` after the field
  name closes it. The stricter check exposed four shipped corpus entries with
  no conforming `text` field (`cra-art-13-1-3`, `cra-art-28-30` in
  `legal-corpus/eu/cra.md`; `it-dlgs-138-2024`, `acn-registration-pages` in
  `legal-corpus/eu/nis2.md`); each now carries a `text` bullet built strictly
  from facts already recorded in the entry. Regression: case 6 in
  `tests/test-legal-lint.sh`.
- **`templates/knowledge-graph/spec-lint.py`**: the contract-slug scan was a
  bare substring match — a prefix slug (`PARSE_JSON`) stole coverage credit
  from `PARSE_JSON_STRICT` (the longer, actually-covered slug was reported
  uncovered), and an UNREGISTERED extension (`PARSE_JSON_V2` in a test)
  credited `PARSE_JSON`. Now boundary-guarded (`(?<![A-Z0-9_])…(?![A-Z0-9_])`)
  and longest-first. Regressions: cases 5 and 5b in
  `tests/test-spec-lint.sh`.
- **`templates/knowledge-graph/graph-lint.py`**: (a) `VERSION_RE`'s lookbehind
  excluded the leading `v` of `vX.Y.Z` — the most common semver spelling
  evaded the version-leak check entirely; the optional `v` is now part of the
  match. (b) reachability used a plain substring test against `index.md`, so
  an unreachable node passed whenever its id merely prefixed an unrelated
  longer string — including a dotted child (`x.orphan` vs `x.orphan.child`,
  the graph's normal id shape); now a boundary match that rejects both
  continuations while still accepting a trailing sentence period.
  Regressions: `VersionLeakageTests` and `ReachabilityBoundaryTests` in
  `tests/test_graph_lint.py`.
- **`integrations/claude-code/agent-lint.py`** (the single home; installers
  copy it into plants): `--eval` on a golden corpus with zero labeled rows
  reported "top-1 accuracy 100.0% (0/0) — OK" at exit 0; the fail-closed gate
  now fails on a vacuous 0/0. Regression:
  `test_eval_fails_on_zero_labeled_rows` in `tests/test_agent_lint.py`.
- **`tools/graft-audit.py`**: a wrong plant root (or wrong `--date`) found
  zero backups and printed the same "clean — no customization buried" exit-0
  line a real audit earns. A root without `docs/graph/` is now refused
  (exit 1); zero backups for the requested date while backups exist under
  other date stamps is refused as a wrong `--date` (exit 1); zero backups
  anywhere stays a legitimate no-op graft (the idempotent installer makes
  that the normal case) and says so explicitly. Regressions: the
  non-plant-root and wrong-date cases in `tests/test-graft-tools.sh`.

### Fixed — test suites that could not fail

- **`tests/test-spec-lint.sh`**: `! grep -q OLD_RETIRED_THING` — bash exempts
  `!`-negated commands from `set -e`, so the retired-contract leak this line
  exists to catch could never stop the suite. Now an explicit `if grep; then
  fail` with a message.
- **`tests/test-knowledge-paths.sh`**, **`tests/test-orchestration-entry.sh`**:
  both hard-depended on undocumented `rg`; on a machine without ripgrep the
  `|| true` / bare-`if` idioms turned exit 127 into "no match" and the suites
  passed while checking nothing. Converted to POSIX `grep -rE` with explicit
  rc discrimination (rc>1 fails the suite loudly).

### Fixed — installer

- **`install.sh`**: (a) re-running any installer backed up and rewrote every
  byte-identical file — measured pre-fix: 103–134 no-op `.bak`s per
  single-tool re-run and 608 for `install.sh all`, burying graft-audit's
  real signal; identical placements are now skipped. (b) the
  opencode/codex/copilot installers placed `AGENTS.md` via raw `place_file`
  while prime-agent used `place_kernel`; on `install.sh all` the two
  ping-ponged the kernel between a copy and the CLAUDE.md-shared symlink,
  creating fresh backups on every run — all four now route through
  `place_kernel`, and `place_kernel` converges a pristine (byte-identical)
  kernel copy without a backup: to the shared symlink where the platform
  allows, kept as an identical copy where `ln -s` fails (symlink-less
  platforms churned 5 kernel `.bak`s per re-run even after the reroute).
  (c) the unquoted `${f#$src/}` prefix-strip treated the seed
  path as a glob pattern: a checkout under a path containing `[`/`]`/`*`
  silently nested every machinery file under the full absolute source path
  and reported success; both strips are now quoted. Regressions: the
  idempotent-re-run, glob-metachar-path, and symlink-less-platform cases in
  `tests/test-full-install.sh`.

### Fixed — docs that contradicted the code, and a brief outside the lint

- **`INSTALL.md`** no longer claims the installer "never touches your existing
  files in docs/graph/": the seed-owned machinery subtrees are fast-forwarded
  with backups for graft-audit (as `GRAFT_PROMPT.md` always said);
  plant-authored graph content is add-only. `install.sh`'s
  `place_docs_skeleton` docstring says the same.
- **`integrations/claude-code/README.md`** claimed symlinks-by-default and
  "the installer prompts before touching it… never silently overwritten" —
  the installer copies by default and has no prompts; the README now
  describes the real backup/`--force` behavior.
- **`templates/prompts/clean-context-validation-brief.md`** is a live
  delegation brief but never embedded the canonical GRAPH DISCIPLINE block
  ("brief templates embed it byte-identical; lint enforces sync" — the lint's
  hardcoded list simply didn't know this brief). Block embedded; the brief
  joined `tests/seed-lint.py`'s byte-identity list.
- **`README.md`** repository-layout block said "17 specialist agents" while
  line 40 of the same file said 18; `tests/seed-lint.py` now also polices the
  "N specialist agents" phrasing.
- **`DOCUMENTATION.md`** and **`documentation/`** were pinned at 6.8.0 with a
  17-agent roster omitting `ui-ux-designer` — the 6.9.0 roster commit updated
  every governed surface but this tree, which no gate read. Roster, counts,
  and version updated; the whole tree now sits in `tests/seed-lint.py`'s
  numeric-claims prose scan, the "N specialist agents" pattern tolerates
  qualifier words ("18 *named* specialist agents"), and the tree's
  documented-version pins are checked against `manifest.json`
  (regressions: cases 5b/5c in `tests/test-seed-lint.sh`). The in-sample
  honesty note now reads 42-of-49 labeled rows (recomputed against the
  current golden corpus). An adversarial review of this release's own
  diff caught and removed a mis-attribution it had introduced in
  `legal-corpus/eu/nis2.md` (`it-dlgs-138-2024`): the amend/repeal
  clauses in the decree's title describe Directive (EU) 2022/2555, not
  acts of the decree itself.

No kernel, protocol, agent-charter, or routing behavior changed; the eight
rule homes, the roster, and the golden corpus are untouched.

## 6.9.0 — lean funnel spawns; legal in the architecture path; ui-ux-designer joins the roster (2026-09-01)

The grill funnel's worker agents are re-scoped to spend tokens on the work
instead of on rediscovering context; architectural work gains a named legal
checkpoint; and the roster gains a definitive interface-design expert with
matching growth facilities. Plan-of-record:
`docs/plans/grill-lean-funnel-design-legal.md`. Quality over size governed the
rewrite: no normative rule was dropped — duplicated depth was replaced by a
pointer to its owning node, verified by an independent review pass.

### Changed — one step per spawn (`tester`, `implementer`, `reviewer`, `method.delegation`)

- **`agents/04-tester.md`**, **`agents/02-implementer.md`**,
  **`agents/03-reviewer.md`** each gain a **"Scope of one spawn"** section
  (new owned facts `tester.spawn-scope`, `implementer.spawn-scope`,
  `reviewer.spawn-scope`): one spawn = the RED phase for ONE increment's named
  contracts / ONE RED→GREEN→REFACTOR cycle / ONE diff for ONE increment. The
  brief carries the inputs (contract text, test paths, diff); oversized or
  under-specified work is handed back for re-slicing, never absorbed. Depth
  duplicated from owning nodes became pointers (test-first, toolcraft,
  design/engineering posture, holistic-editing); the token economy comes from
  the per-spawn scope and brief-carried inputs, not from shrinking the
  charters. Every check of the reviewer checklist survives with unchanged
  output format and severity semantics.
- **`core/method/delegation.md`** gains the orchestrator side of the same
  contract (`delegation.step-scope`): a funnel-worker brief names ONE
  well-defined step and embeds its inputs; oversized steps are re-sliced
  before spawning, per `protocols/grill.md` §9 increment shape.

### Added — legal checkpoint in architectural work (`architect.legal-checkpoint`, `grill.legal-checkpoint`)

- **`agents/01-architect.md`**: when a boundary, contract, dependency, or ADR
  implicates externally-authored rules (licenses, regulation, data protection,
  standards, third-party terms), the question routes to `legal` before the ADR
  is accepted — instantiated from `agent-corpus/legal.md` via the corpus
  withdraw contract when the plant roster lacks it; a legal-corpus gap becomes
  an explicit grill.md §12 open question ("not recorded — needs ingest"),
  never a recalled rule.
- **`protocols/grill.md`** §11 hands externally-authored-rule exposure to
  `legal` alongside `security`/`reliability` (minimal touch; the protocol was
  deliberately not compressed). `agent-corpus/legal.md` gains one
  architecture-review routing exemplar. `legal` remains a corpus role — the
  per-session roster economy stands.

### Added — `ui-ux-designer` (18th roster agent) and the design surface in growth

- **`agents/13-ui-ux-designer.md`**: definitive interface/interaction design
  authority — information architecture, screen flows, interaction states,
  design tokens and component system, visual hierarchy, usability-heuristics
  audits, and how the accessibility floor is met in the interface. Authors
  design specs under `docs/graph/design/` mapping to spec §3/§9. Boundaries:
  `product` keeps outcome, acceptance criteria, and the accessibility floor
  itself; `implementer` writes all production code. Leaf agent with its own
  "Scope of one spawn" (one flow, one heuristics audit, or one
  component/token spec per spawn).
- Growth facilities: `templates/prompts/growth-scout-brief.md` and
  `agents/growth-scout.md` now inventory the **design surface** (screens,
  components, tokens/styles, interaction states, a11y state) read-only;
  `agents/growth-orchestrator.md` may delegate design-surface node authoring
  to `ui-ux-designer` (added to its `delegates_to`).
- Roster wiring: kernel §1, `method.delegation` roster table, `manifest.json`,
  README (18-agent team), graph-template `index.md`, and three
  `_routes.golden.tsv` rows (eval gate stays at 100% top-1; no existing row
  changed hands).

## 6.8.0 — one labeled entry point; growth bound by an explicit completeness contract (2026-08-31)

The install/grow surface is refactored into **one clearly-labeled flow** and the
growth is made **complete-or-not-done** by an explicit doctrine that binds
whatever model orchestrates it. This closes the two long-standing gaps: the
entry was split across a shell script and a paste-in prompt with a buried
"root at the target, not the seed" gotcha, and nothing forced a growth to reach
full depth — a skeleton graph could be delivered as a grown plant.

### Added — the completeness contract (`grow.completeness-contract`)

- **`protocols/grow.md`** gains a new owned fact, the **completeness contract**:
  the rule of evidence-bounded totality (every knowledge collection is either
  *covered to the depth its evidence supports* or *absent with a named reason* —
  never a silent third state), a required **growth completeness ledger** the
  orchestration chat fills before declaring growth done, an explicit **no-early-stop**
  rule, and the statement that template files existing is never coverage. Phase 6
  validation gains item 10 (audit the ledger; under-growth is a defect on equal
  footing with over-growth) and the delivery block now carries the ledger.
  `est_tokens` bumped 2800 → 3600 for the added body.
- **`templates/prompts/growth-completeness-ledger.md`** — the canonical
  schema of the completeness ledger, filled by the orchestration chat and
  written to the plant's gitignored `.cypress/growth/completeness-ledger.md`.
  It makes the contract mechanical: one row per `docs/graph/` collection,
  each COVERED / ABSENT / named-UNKNOWN, so full-depth coverage is proven,
  not asserted.

### Changed — one entry point, three named phases

- **`INSTALL_PROMPT.md`** rewritten as the unmistakable single entry point. It
  opens with what/how/why, then runs one flow in three named phases — **PLACE**
  (may run from a seed-rooted chat), **HAND OFF** (restart rooted at the target
  for the registration boundary, no longer a buried gotcha), and **GROW IN FULL**
  (execute `grow` end to end under its completeness contract). Strict model policy
  and the graph-router mandate are retained verbatim (still gated).
- **`INSTALL.md`** reframed: `INSTALL_PROMPT.md` is named as the one entry; the
  shell installer is documented as the PLACE-phase mechanism you rarely call
  directly; the three-phase flow and the completeness contract are stated up top.
- **`install.sh`** final NEXT STEP output now says files are PLACED but the
  project is NOT grown yet, names the HAND OFF phase, and points at the GROW IN
  FULL phase under `grow.completeness-contract`.
- **`manifest.json`** → 6.8.0; `entry_points.primary` rewritten to describe the
  single three-phase flow and a new `entry_points.completeness` key documents the
  contract.
- **`tests/test-orchestration-entry.sh`** gains assertions that pin the single
  three-phase entry and the completeness contract in prose, so the doctrine
  cannot silently regress.


## 6.7.0 — Prime Agent becomes a first-class citizen, interchangeable with Claude Code (2026-08-31)

Prime Agent (PrimeIntellect-ai/prime-agent, v0.8.1) joins Claude Code as a
**first-class** integration at full parity — not the lighter
opencode/codex/copilot tier — and one plant can now run Claude Code and Prime
Agent **interchangeably** off a single shared kernel. Every claim below was
verified against the installed `dist/` source (eight parallel scouts) and
cross-checked online; evidence lives in `docs/plans/scout-0*.md` and the
plan-of-record `docs/plans/prime-agent-integration.md`.

### Added — `integrations/prime-agent/`

- **`README.md`** — the seed→Prime Agent map, the runtime-`rlm()` delegation
  model, the interchangeable-with-Claude-Code setup, and the recursion-depth
  dial. A `delegation.harness-registration` referrer (seed-lint enforced).
- **`route-extension.ts`** — progressive-discovery enforcement via the
  `before_agent_start` event (inject the route-first mandate + `graph-lint
  --plan` suggestion). The Prime Agent parity of `route-hook.py`; loaded from
  `.prime/agent/extensions/` with no build step (jiti); fail-open.
- **`settings.json`** — minimal, bare-relative resource paths (resolve against
  `.prime/agent/`); no `instructions` (kernel auto-loads, no double-load) and
  no `rlmMaxDepth` (a global/session/env dial, silently ignored in project
  settings).
- **`APPEND_SYSTEM.md`** — an RLM-native execution overlay Prime Agent appends
  to the system prompt every session (Claude Code never reads it). It maps the
  kernel's discipline onto Prime Agent's unique primitives — recursive/parallel
  `rlm()` subagents from brief sources, the continual harness (`refine`,
  memories) for cross-session close-out, `agent_message`/`agent_observe`
  handbacks, in-kernel gates, goals/heartbeats for long-running work — so Prime
  Agent exploits its edge over Claude Code instead of emulating a file harness.

### Added — installer + gates

- **`install.sh prime-agent`** (and in `all`): kernel → repo-root `AGENTS.md`;
  `agents/*.md` → `.prime/agent/agents/` as brief sources (+ the golden routing
  corpus); skills → `.prime/agent/skills/`; `command:true` protocols →
  `.prime/agent/prompts/` (generated); the route extension and settings copied.
  Prime Agent has no session-start roster enumeration, so there is **no
  registration lag** — briefs are usable by the next `rlm()` call.
- **CI PARITY GATE.** `tests/test-full-install.sh` now runs the SAME
  `agent-lint.py --lint`/`--eval` claude-code runs, pointed at
  `.prime/agent/agents/` (`--dir` bypasses the `.claude/agents/` assumption —
  zero linter changes), plus `assert_cmd_roster` on the prompt roster and a
  golden-corpus byte check. Prime Agent is CI-validated, not doc-only.

### Added — interchangeable Claude Code + Prime Agent in one plant

- **Shared kernel, no drift.** New `place_kernel` helper collapses `CLAUDE.md`
  and `AGENTS.md` to one source of truth — the first placed is the real file,
  the second a project-local symlink to it — so editing the kernel updates both
  harnesses. Copy-mode isolation from the seed is preserved (the link is
  project-local). `test-full-install.sh` gates the coexistence in both install
  orders.

### Changed

- `manifest.json` → 6.7.0; `integrations` gains the `prime-agent` entry
  (`first_class: true`). `tests/seed-lint.py` adds the prime-agent README to the
  registration-referrer set. `README.md`, `INSTALL.md`, and the Claude Code
  README updated four→five. `.gitignore` ignores `.prime/`.
- Cross-organ enumeration parity: the kernel, `core/method/delegation.md`
  (with Prime Agent's no-registration-lag note), `agents/seed-installer.md`,
  and the `initialize`/`from-scratch`/`graft` protocols plus the
  `from-scratch-bootstrap` skill now list Prime Agent alongside the other
  harnesses, so the seed's own organs treat it as first-class.

### Fixed

- `skills/test-first/SKILL.md` — quoted the `title:` value. Its unquoted `test:`
  substring is rejected by strict YAML (`npm yaml`, which Prime Agent uses),
  which would have **silently dropped the skill** on Prime Agent. Harmless to
  the seed's own regex frontmatter parser and every other harness.


## 6.6.0 — `devils-advocate` joins the roster; three new gates; a defined "turn" (2026-08-08)

### Added — `agents/12-devils-advocate.md` (roster 16 → 17)

A hostile pass over a **finished**, claim-bearing deliverable that tries to
**refute** each load-bearing claim from **primary sources only** — never the
drafts that produced it, since reading those is a second vote from the same
voter. Closed verdict vocabulary whose permanent ceiling is `could-not-refute`;
"verified" and "confirmed" are never available. Read-only by construction (no
`Write`/`Edit`): attacking and repairing stay structurally separate. Bounded
against `reviewer` (audits a *changing diff*, no opinion on a finished claim's
truth) and `pentest` (proves a defect against a *running* system).

### Added — three `seed-lint` gates, each with a planted violation

The seed shipped rules it never checked against itself. `tests/seed-lint.py`
(+135 lines) and `tests/test-seed-lint.sh` now gate:

- **`delegation.harness-registration`** — the fact keeps one home, *and* every
  dispatch/install surface keeps pointing at it. The second half is the real rot
  mode: the rule stays written while the surface that needed it quietly stops
  citing it.
- **`est_tokens` within 2× of the measured body** — mirroring the
  `graph-lint.py` the seed ships, which would otherwise reject seed-authored
  nodes the moment they installed into a plant.
- **The opencode config contract** — a stale `$schema`, a key
  `additionalProperties:false` makes fatal, a re-declared `AGENTS.md` that
  double-loads the kernel, and a `subagent_depth` that silently caps delegation.

`tests/run.sh` also gained a `pytest` fallback: Homebrew and pipx expose only the
executable, so probing `python3 -m pytest` alone skipped a gate that *was*
installed.

### Added — `delegation.turn`, because the term was load-bearing and undefined

"Turn" appeared 43 times across the seed, defined nowhere, in **three
incompatible senses** — two of them 54 lines apart in the same file: the
handback contract said "at the END of every specialist turn" while also calling
the payload something "the caller re-reads every turn". A worker could
reasonably have emitted the payload after every tool call. `method.delegation`
now owns the definition (one spawn → return cycle; hand back **once**, on all
three endings), the contract points at it, and the conversational sense in
`from-scratch.md` says "per exchange" instead.

### Changed — promotion to the roster is now a defined, steward-only move

`protocols/harvest.md` said a harvested role lands in the catalog **"never the
always-loaded roster"** — categorical, which made this promotion a silent
contradiction of the seed's own protocol. The catalog is now the **default**,
with a named bar for promotion: the mandate must be **universal** and no
base-roster agent may already cover it. Harvest may *propose* a promotion; it
never performs one. The catalog role `corpus-bound-obligation-analyst` is
renamed `agent-corpus/legal.md` — same domain-general mandate, a name a steward
can recall.

### Fixed

- **`install.sh` copied a file the seed no longer ships.** An earlier release
  deleted `integrations/opencode/opencode.jsonc`; the installer still `cp`'d it,
  so `install.sh opencode` — and `all` — aborted for every user. A
  `tests/test-full-install.sh` guard now pins that it stays absent.
- **A bracketed `## [X.Y.Z]` CHANGELOG heading defeated `seed-lint`'s own
  version check**, which read past the top entry and reported a false drift
  against a much older release.
- **`agents/11-pentest.md`** carried a frontmatter line appended into its prose
  body — a one-way peer edge and a nonsense bullet that would have installed
  into every plant. `graph-lint.py` checks that declared peers *resolve*, never
  that they are reciprocal, so nothing caught it.
- **`agents/12-devils-advocate.md`** was missing the Handback section every
  other roster member carries, which would have made each of its turns a
  deliver-time BLOCK.

### Previously undocumented — recorded here rather than by editing a released entry

The 6.5.3 entry as shipped recorded only two `engineering-posture` rules. The
same release also introduced the **legal corpus** (`legal-corpus/`, the fifth
corpus: the citation of an externally-authored rule, graded **per entry, never
per page**, with the amendment trap mandatory), further **corpus pages**, and
**two optional expert roles** in `agent-corpus/`. That entry is left exactly as
released; this is the supersession, per the append-only rule.

### Gates

- `bash tests/run.sh`: **PASS** — 8 shell suites, `test_graph_lint.py`,
  `agent-lint --lint`, `agent-lint --eval`, `pytest test_agent_lint.py`
  (43 passed, 1 skipped), and `seed-lint.py`. Thirteen invocations; eleven print
  a PASS/OK line.
- **Known weakness in that eval, stated rather than hidden:** 42 of its 46
  golden rows are byte-identical to the expected agent's own
  `routing_triggers`, so the score is substantially in-sample and reads far
  stronger than it is. The four `devils-advocate` rows added here are in-sample
  too.
- **Not gated:** `legal-corpus/` entry structure (scanned only for host-IPs,
  CVEs and dangling refs) and the agnosticism claim — `seed-lint.py` says so
  itself: subtler fingerprints "remain human judgment".

## 6.5.3 — 2026-08-07

### Harvested
- `core/method/engineering-posture.md` §12 — sharpened the durable-state
  discipline: crash-atomic writes (complete old or complete new, never partial)
  and quarantine-on-corrupt (preserve bad artifact, recover to safe state,
  surface the fault).
- `core/method/engineering-posture.md` §5 — added the optional-side-effect
  rule: a failing optional effect (notification, telemetry, non-critical
  integration) degrades to a logged warning and never fails the required path.

## 6.2.0 — doctrine pass: test coverage, structural + vocabulary integrity (2026-07-23)

A third holistic-rebalancing pass, run straight from the reconstruction doctrine
(not the pure-graph lens), over the integrity dimensions the prior passes had not
deeply examined — test, contract, structural/dependency, and conceptual. The
sharpest finding was self-inflicted: the 6.1.0 behavior shipped essentially
untested.

### Test + contract integrity — the new behavior is now tested

- `tests/test-full-install.sh` now asserts every harness emits **exactly** the
  `command: true` roster and **not** the sovereign meta-loop
  (graft/grow/harvest/toolcraft) — guarding the Copilot-leak regression 6.1.0
  fixed, and pinning install.sh's awk parser to the frontmatter source of truth.
- New `tests/test-seed-lint.sh` (wired into `run.sh`): a plant-a-violation
  regression asserting seed-lint EXITS 1 with the right message on each class it
  guards — sovereign-command, `command:`-on-non-protocol, unresolved edge,
  requires-cycle, miscounted prose, kernel budget, version drift — converting the
  linter from self-asserting to behaviorally tested.
- `seed-lint.py` gains a **version single-source** check: the top CHANGELOG
  `## X.Y.Z` must equal `manifest.json` version, so a behavior bump can no longer
  update one and forget the other.

### Structural integrity — one substantive one-home violation closed

- `from-scratch`'s protocol and skill both owned a `*.phases` fact and walked the
  identical nine-phase sequence. Re-carved to the grill/grill-planner pattern: the
  **protocol** owns the phase sequence + orchestration (`from-scratch.phases`);
  the **skill** owns only the honesty discipline (`from-scratch-bootstrap.method`)
  — dropped `from-scratch-bootstrap.phases` and the duplicated walkthrough, and the
  protocol's failure list now points to the skill's catalog (one home per fact).
- `skill.adopt-existing` `requires:` repointed from the thin `protocol.initialize`
  adapter to its real fact-owner `protocol.grow`; `initialize` kept as a peer (the
  command framing).

### Conceptual integrity — three overloads signposted

- "tier" carries three axes (task risk T0–T3, graph load-tier, model class).
  `core/method/delegation.md` no longer says "the tier lives in `model:`" (→ "model
  class"), and it and `_schema.md` now signpost the three axes. The node `tier:`
  frontmatter field was deliberately **not** renamed — that would break the
  installed graph contract for a naming nicety; signposting is the proportional fix.
- "specialist" vs "expert" glossed once in `delegation.md` (specialist = shipped
  roster; expert = commissioned for the project); "steward" glossed at first use in
  graft/harvest (the user acting as owner).

Dimensions audited and recorded as already coherent (unchanged): peer asymmetry
(intentional directional semantics), corpus/tombstone placement, spec §-numbering,
the plant/project and wiki/corpus distinctions, the `initialize` thin adapter, and
the test-first owns-namespace (facts are distinct).

## 6.1.0 — holistic rebalancing: pure-graph projections end to end (2026-07-23)

A holistic-rebalancing pass (in two sweeps) that extends the seed's own one-home
+ pure-graph discipline (6.0.0, ADR-0004) to every surface that still drifted
from it — the lifecycle prompts, the harness command trees, and the declarative
rim (READMEs, manifest) — makes `graft` carry that discipline outward to every
existing plant, and makes the seed **validate its own machinery as a graph
in-source**. The always-loaded kernel and plant-facing knowledge are untouched;
the pure-graph *spec* stays 6.0.0, and this release makes more of the seed
actually obey it — and lint-enforces that it keeps obeying.

### Lifecycle prompts defer to their nodes (no more drift copies)

- `INSTALL_PROMPT.md`, `GRAFT_PROMPT.md`, and `HARVEST_PROMPT.md` no longer
  re-list a protocol's phases inline. That copy had drifted behind its node:
  `GRAFT_PROMPT` was missing graft's grow-onto-the-plant phase and three Phase-6
  gates (customization audit, minimum-sufficient, cross-author rebalance);
  `HARVEST_PROMPT` advertised two triage gates against harvest's three. Each
  prompt now keeps only its paste-orientation + pre-node bootstrap contract and
  drives the phases from the authoritative `protocols/<name>.md` node — the
  omissions are structurally impossible with no second copy to drift.
- Fixed an internal inconsistency in `protocols/harvest.md`: Phase 2 said "apply
  both gates" while the protocol defines three (agnosticism, durability,
  non-redundancy) — now "all three".

### Slash commands are generated projections of the protocol nodes

- A protocol declares its own command-surface membership with `command: true`
  in frontmatter (the 11 session-entry protocols carry it; the user-sovereign
  meta-loop graft/grow/harvest and the canonize-folded toolcraft do not). Every
  harness's command file is now GENERATED from that field by `install.sh` — one
  home, projected — replacing the two hand-maintained, already-drifted command
  trees under `integrations/{claude-code,opencode}/commands/` (8 of 11 files had
  diverged; both trees deleted). `github-copilot` prompt generation is filtered
  to the same roster, so the command surface is identical on every harness —
  previously Copilot silently exposed graft/grow/harvest/toolcraft as prompts.
- `seed-lint.py` gains a command-roster guard: the user-sovereign/canonize-folded
  protocols may never declare `command: true`, and `command:` is protocol-only.

### graft rebalances existing plants toward pure graph, end to end

- New `graft.pure-graph-mandate` (`protocols/graft.md`): every graft — not only a
  legacy-layout migration — audits the plant against the pure-graph spec and
  reconstructs it toward maximal purity (machinery re-homed into nodes, duplicate
  homes collapsed, drifted projections regenerated from their nodes, obsolete
  residue listed), following the holistic-reconstruction doctrine and bounded by
  the rootstock line (facts are re-homed, never lost). Added as **Phase 6**
  (renumbering apply/verify → 7, deliver → 8), with a fail-closed pure-graph
  integrity gate, an output section, and quality-bar entries.

### Self-documentation caught up to the framework

- `docs/decisions/adr-0002` amended (append-only): the roster grew to 16 agents
  and delegators from five to six (growth-orchestrator); the bounded-delegation
  depth invariant is unchanged.
- New `docs/decisions/adr-0004` records the 6.0.0 pure-graph architecture — the
  current governing decision, previously recorded only in CHANGELOG + plans.
- `docs/plans/integrate-design-doctrine.md` marked EXECUTED-then-SUPERSEDED;
  `pure-graph-refactor.md` agent count corrected (17 → 16); the decisions index
  notes that ADRs 0001–0003 describe pre-6.0 mechanics.

### Fitness functions closed the drift gaps

- `tests/run.sh` now runs the two previously-orphaned regression suites
  (`test_graph_lint.py` always; `test_agent_lint.py` when pytest is present, with
  a loud skip otherwise); `CLAUDE.md`'s stale "5 shell suites" gate description
  corrected.
- `seed-lint.py` numeric-claim scan extended to the skills count and to
  `INSTALL.md`; the golden-corpus "13 agent defs" comment corrected to 16;
  manifest agents array reordered into file-number sequence.

### Second pure-graph pass — the seed validates its own graph, and the rim can't drift

- **The seed is now a validated graph in-source.** `seed-lint.py` previously
  checked each machinery node's *local* frontmatter but never the graph-level
  edges; it now resolves every `requires:`/`peers:` target against the machinery
  node set and proves the `requires:` relation acyclic — so a dangling edge or a
  cycle in a seed node fails fast, named at the seed file, instead of surfacing
  only after an install reconstitutes `docs/graph/` for `graph-lint.py`.
- **The declarative rim is guarded.** `seed-lint.py`'s prose scan now covers the
  integration READMEs and `manifest.json`, not just the three root docs — the
  gap that had let two facts drift silently: `integrations/codex/README.md` said
  "eight skills" (there are 13), and the claude-code/opencode READMEs pointed at
  a since-deleted `integrations/commands/` directory. Both corrected; the
  integration READMEs now describe slash commands as generated from each
  protocol node's `command: true` field (the real home) rather than restating a
  roster or a phantom source.
- `README.md`'s "What you get" is framed as a human overview of a canonical
  source (`manifest.json` + node frontmatter + the router), not a competing home.

## 6.0.0 — the seed becomes a pure graph (2026-07-22)

Everything that can activate progressively now lives in the graph; nothing
about *how to work* is always-loaded except a small bootstrap. Plan-of-record:
`docs/plans/pure-graph-refactor.md`. Breaking for 5.x plants (graft carries a
layout-migration path).

### The machinery is graph content

- Every protocol (15), skill (13, flattened to `<name>.md`), agent charter
  (16), and the new `method/` nodes install INTO the plant's `docs/graph/`
  as seed-owned routable Tier-2 nodes — kinds `protocol`/`skill`/`agent`/
  `method`, marked `origin: seed` — routed by the one router with
  `load_when:` triggers (agents reuse `routing_triggers`), costed by
  `est_tokens`, linted by the one `graph-lint.py`. Templates ship as Tier-3
  artifacts under `docs/graph/templates/`.
- The kernel (`core/AGENTS.md`) shrank 20,940 → ~7,100 bytes: identity, the
  first move, the tier table, the eight rules as one-line anchors
  (`### 3.1`–`### 3.8` preserved; each names its owning node and `rule.*`
  fact-key), the §4 boundaries, and pointers. Full rule statements moved to
  their owning nodes: 3.1→`protocol.specify`, 3.2→`skill.context-router`,
  3.3→`protocol.grill`, 3.4→`protocol.test-first`, 3.5→`protocol.verify`,
  3.6→`protocol.deliver`, 3.7→`protocol.canonize`, 3.8→`protocol.toolcraft`.
  Kernel §0/§1 depth moved to `method.tiers` and `method.delegation`; the §2
  protocol table became the router's pre-filled **Method** section.
- `core/operating-principles.md` (27 principles, 24 KB) split at its
  thematic joints into three routable posture nodes:
  `method.engineering-posture` (§1–§12), `method.design-posture` (§13–§19),
  `method.stewardship-posture` (§20–§27); the old file is a tombstone.
- Tool directories keep only **harness projections** — surfaces the host
  tool loads from fixed locations: `.claude/agents/`, `.claude/skills/`
  (same for opencode/codex; Copilot keeps its transformed views). Gone from
  plants: `.claude/protocols/`, `.claude/templates/`, `.claude/core/` and
  their opencode/codex/.github equivalents.

### Enforcement moved with the facts

- `graph-lint.py`: machinery kinds + dirs, per-kind filename rule
  (`NN-` prefixes stripped), `origin:` key, pre-growth grace (root node
  required only once project nodes exist), doctrine exemptions (no
  version-pin/line-ceiling checks on machinery), router treats
  `routing_triggers` as agent `load_when`. A fresh install lints clean:
  49 machinery nodes, ~75 K tokens if fully loaded — which is the point:
  no task loads more than its resolved closure (typically 3 nodes).
- `tests/seed-lint.py`: kernel budget 21 000 → 8 000 bytes; new machinery
  checks — node frontmatter on every protocol/skill/agent/method file,
  global owns-uniqueness, and the eight `rule.*` keys owned by exactly
  their mapped homes. Session budget 24 000 → 10 000.
- Install suites assert the new layout, including the negative space (no
  tool-dir machinery) and that the machinery-only graph lints clean.

### Graft-migration hardening (fed back from the first live 5.x→6.0.0 graft)

The first real graft onto this layout surfaced six ways the migration made
the operator hand-correct what the protocol should self-enforce; each is now
closed at its home so the next graft does not need the operator to force it.
The first three were caught by re-running the tool/engine gate; the last
three took the operator **four separate rounds of prompting** on the live
graft to surface, because each looks done right up until someone checks
whether it actually was — that gap is exactly why they are now protocol text
instead of tribal knowledge:

- **`tools/graft-graph-engine.py` now UNIONS a set-valued config knob the seed
  extended, instead of re-injecting the plant's wholesale.** The load-bearing
  case is `KINDS`: 6.0.0 added `protocol`/`skill`/`agent`/`method`, and keeping
  the plant's older set verbatim dropped them, so every newly-installed
  machinery node failed lint (`kind not in KINDS`). The engine now keeps the
  plant's own kinds *and* adds the seed's new members; scalar/list identity
  knobs (`ROOT_ID`, `TEST_GLOBS`) stay wholesale. `tests/test-graft-tools.sh`
  updated to assert the union (the old test encoded the wholesale-keep bug).
- **`graft` Phase 4 — one home per dependency.** When the plant already has a
  library/tool page, the corpus refresh now merges the orientation *into* that
  page and explicitly does **not** mirror the corpus's internal sub-namespace
  (e.g. `library-corpus/container/docker.md`) into the plant as a second,
  parallel page — the duplication the minimum-sufficiency gate already BLOCKs,
  now prevented at the source rather than caught after the fact.
- **`graft` layout-migration — the plant's OWN agents/skills relocate in the
  same pass.** A 5.x plant's plant-authored (`origin: project`) experts and
  project skills are promoted into `docs/graph/{agents,skills}/` (with harness
  projections regenerated) as part of the migration, not deferred to a
  follow-up "absorption" pass — a plant left with its own agents/skills in the
  old harness-only spot is half-migrated (the router can't route them).
- **Round 2 — relocating is not reconciling.** The first pass at the bullet
  above tagged the plant's relocated experts with node frontmatter and copied
  their bodies verbatim; the operator had to point out that copying byte-for-
  byte and calling it integration misses the point — the content still
  restated facts the graph's crosscut/platform/subsystem nodes already owned.
  Phase 3(c) now states plainly: relocating a pre-graph expert or skill still
  needs the same holistic reconciliation a MERGE gets, trimming every
  restated fact to a cross-reference, or the move is cosmetic.
- **Round 3 — a migration owes a fact-sweep, not just a machinery swap.**
  Finishing the machinery migration left the graph structurally current but
  substantively thin: a plant old enough to predate the graph was never run
  through `adopt-existing`/`ingest-library`, so its real knowledge (deploy
  docs, per-repo READMEs, comment-only sharp edges) had nowhere to land and
  stayed outside the graph entirely. New migration step (f) makes sweeping
  that knowledge — scouts across the plant's real source, Opus authors to
  weave findings into the owning node — part of the migration for any
  plant this old, not a follow-on the steward has to separately ask for.
- **Round 4 — parallel absorption needs a rebalance no single author owns.**
  Sweeping (f) at any real scale means multiple Opus authors on disjoint file
  sets, which is necessary for tractability but leaves nobody responsible for
  cross-file consistency: a shared summary file (an `index.md` node table)
  none of them owned went stale the moment any of them changed a node's
  `est_tokens`, and a fact ended up restated across two files two different
  authors touched. Phase 6 gained a **cross-author rebalance** gate — one
  final docs-librarian spawn seeing the whole graph at once, followed by a
  structural topology audit (node `kind` correctness, `requires`/`peers` edge
  sense, topology-map completeness) — for exactly the class of drift a
  passing `graph-lint.py` cannot see, because it validates that edges
  resolve, not that a parallel absorption reconciled correctly.

### Superseded

- 5.x "three symmetric surfaces" layout (kernel + tool-dir machinery +
  graph): superseded by the single graph surface + bootstrap + projections.
- `.core/operating-principles.md` shipping convention (5.6.0): superseded
  by the `method.*` posture nodes.

## 5.7.0 — the design-for-responsibility doctrine, woven and planted (2026-07-22)

Executes the SOLID / separation-of-responsibilities integration that had sat
as an unexecuted plan (`docs/plans/integrate-design-doctrine.md`) — the one
doctrine found injected-but-never-woven by the 5.6.0 audit — rebased onto the
post-5.6.0 seed (the plan's section anchors had moved +4, its version slot
was taken, and the `.core/` shipping convention postdates it). Same method as
5.6.0: integrated into existing homes, shipped to plants, and wired into the
surfaces that act on it — with the plan-time weave the original plan lacked.

### Canonical home: `core/operating-principles.md` (new §13–§19; 20 → 27 principles)

- **§13 Design for the smallest structure that fits** — separation is a
  tool, not a quota; correct separation, never maximum; project idioms and
  ADRs win on conflict.
- **§14 Responsibilities are reasons to change** — one coherent obligation
  per component; split by reason-to-change, owner, and failure/security
  semantics, never by size; do not split when it scatters an invariant.
- **§15 Cohesion and coupling are the real metrics** — direction and
  stability over count; hidden coupling worse than explicit; no cycles.
- **§16 Depend on stable contracts, not volatile detail** — inversion via
  the smallest mechanism; DI is not dependency inversion.
- **§17 Honor contracts at type boundaries** — interfaces sized to the
  consumer; substitutability or composition.
- **§18 Own state; separate deciding from sequencing** — policy apart from
  orchestration; validation and error handling live where the decision does.
- **§19 Abstract only where variation is real** — over-abstraction is a
  defect exactly as under-abstraction is (§8: structure earns its rent);
  closes with the applying-to-a-change questions and the anti-pattern list,
  and names one-home-per-fact as the graph's single-responsibility rule.
- Overlaps folded, not duplicated: §9 (Integrate) gains the
  duplicated-*policy* nuance linked to §14; §12 (side effects) names itself
  dependency inversion made concrete, linked to §16. Tail renumbered
  §20–§27; internal references updated.

### Durable in planning (the plan-time weave)

Structure is now decided where it is cheapest to reject — the plan:

- `templates/grill.template.md` §9 — an increment that adds structure (a
  module, layer, interface, service) names the single responsibility that
  structure owns and the present variation justifying any abstraction.
- `skills/grill-planner/SKILL.md` — new "Structure earns its place at plan
  time" rule: the plan's default is the smallest structure that fits; a
  speculative seam is cheapest to delete before it is built.
- `agents/01-architect.md` — the non-negotiable boundary rule is named as
  dependency inversion applied, with the one-responsibility and
  real-variation-only rules beside it.
- `agents/02-implementer.md` — an abstraction the spec's variation does not
  demand is the same violation as bolting on (§19).
- `agents/03-reviewer.md` — "Architecture adherence" becomes "Architecture
  & responsibilities": responsibility cohesion and dependency direction are
  audited per diff; over-abstraction stays with the Minimum-sufficient-work
  block (one home — it is a design and an economy defect at once).

### Self-application: the seed audited against its own design cluster

Asking "does the seed obey §13–§19?" found four structural defects, all
in one family — structure without a clearly-owned seam — and fixed them:

- **brainstorm protocol ↔ brainstorm-socratic skill** — duplicated policy
  across layers (the §14 anti-pattern by name): questioning mode, cap,
  convergence checklist, output map, and anti-patterns all stated twice.
  Re-split on the protocol=workflow / skill=technique seam: the protocol
  keeps entry, the grill.md output map, and the explicit-confirmation
  exit; the skill is the one home for the Socratic method and the
  eight-point checklist. 9.0 KB of doubled policy → 6.3 KB, zero overlap.
- **test-first protocol ↔ test-first skill** — same policy stated twice
  in *different words* (the worst drift shape), and the drift had already
  happened: the protocol's COMMIT still told the session to edit the wiki
  inline, contradicting the §3.7 close-out rule the skill carried. Same
  seam applied: the protocol is the workflow home (gaining the skill's
  corrections — spec-§10 status rows, prove-RED-by-mutation for inherited
  suites, the intentionally-failing known-bug variant, the migration
  safety gate, the CI-parity anti-pattern, and the canonize-consistent
  COMMIT); the skill is the test-shaping technique (level selection,
  contract naming, one outcome per test). 17.5 KB → 12.8 KB; the
  contradiction resolved in favor of §3.7. Four references repointed to
  the content's new home.
- **threat-model.template.md orphaned** — the security agent inlined its
  own copy of the template's section list (the same second-home defect
  data-ml had), which is why nothing referenced the template. Inline copy
  replaced by the reference.
- **investigation-brief.md unrouted** — the orchestrator now names it as
  the brief for generic read-only investigations (growth has its own
  scout/author pair).

Both pairs' descriptions now state *different responsibilities*, so the
consumer choosing what to load can tell them apart (§17 — the interface
sized to its consumer).

### A rework lens for the seed's own growth

- `protocols/grow.md` Phase 6 check 9 extends to **well-composed**: a node
  owning unrelated facts is weak cohesion to split; a node that only
  forwards is a pass-through to delete — mis-composition routes back to an
  author exactly as over-growth and gaps do. (Graft and harvest inherit the
  lens through their existing §5–§8 audit gates, which §19 now cross-links.)
- `protocols/graft.md` Phase 5 gains the **own-kernel plants still receive
  the substance** rule, found by grafting a plant that deliberately carries
  no seed machinery: its machinery is KEEP-PLANT, but the seed's substantive
  delta is re-WOVEN into the plant's equivalent surfaces — each seed surface
  the delta changed mapped to the plant surface where that rule acts (verify
  discipline → validation playbook, reviewer checks → change guide, kernel
  posture → instruction file), in the plant's idiom. Collapsing the delta
  into one summary section is a photocopy, not a graft. A stamp advance with
  the substance undelivered is bookkeeping, not an upgrade; the quality bar
  now fails both explicitly.

### Installer fix (found by the first full absorption of an own-kernel plant)

- `install.sh` github-copilot adapter: the repo-root kernel drop used a raw
  `cp`, which on a plant whose `copilot-instructions.md` was a symlink wrote
  THROUGH the link and clobbered its target file (the plant's own instruction
  system — recovered from backup). Now `place_file`, whose backup `mv` takes
  the symlink itself.

### Shipping

Rides the 5.6.0 machinery unchanged: the file installs to
`<tool dir>/core/operating-principles.md` in all four adapters, is
referenced as `.core/operating-principles.md`, and grafts with `core/`
audit coverage. Zero kernel bytes. Manifest gains the 12th principle
("Design for responsibility…"); version → 5.7.0. The executed plan file
`docs/plans/integrate-design-doctrine.md` is superseded by this entry.

## 5.6.0 — the minimum-sufficient-work doctrine, integrated holistically (2026-07-22)

The seed enforced *what* must be done (specs, tests, gates, canonize) but had
no single posture for *how much* — so effort scaled with capability and habit
instead of uncertainty and consequence, and nothing reviewed growth, graft, or
harvest for over-delivery. This release ingrains the minimum-sufficient-work
doctrine into the seed's existing homes — no new file, no parallel doctrine
document, zero kernel bytes (the kernel's tiers and load-minimally rules
already carry its per-session essence; the depth lands at reference tier) —
and ships that reference tier to every plant: `operating-principles.md` is now
installed machinery (`<tool dir>/core/`, referenced seed-wide as
`.core/operating-principles.md`), carried by graft, and woven into the
canonical delegation block so the doctrine governs every worker of every
plant, including the scouts and authors that grow it.

### Canonical home: `core/operating-principles.md` (new §5–§8; 16 → 20 principles)

- **§5 Do the minimum sufficient work** — governing objective (smallest body
  of work that reliably delivers the required result), the precedence order
  when goals conflict (safety → contracts → correctness → completion →
  validation → efficiency → polish), what efficiency may never justify
  (invented information, skipped required checks, concealed failures), the
  execution shape, and the scaling rule: effort follows uncertainty and
  consequence, with the kernel §0 tiers as the instrument — the tier
  authorizes the maximum process; this principle selects the minimum within it.
- **§6 Every operation serves a decision** — decision-relevance test for
  every read/search/tool call/spawn, the marginal-value continuation rule,
  progressive retrieval and the query-precision ladder, single-authoritative-
  source default, direct-execution bias, batching, and no unchanged retries
  (deferring to `recover` for classification).
- **§7 Stop when the result is sufficiently trusted** — termination and
  escalation conditions (escalation only for a named unresolved decision;
  never completeness theater), the one bounded pre-finalization audit, and
  the assumption-vs-clarification discipline.
- **§8 Structure, artifacts, and delegation earn their rent** — lifecycle-cost
  test for every abstraction/layer/agent/artifact, minimal-worker-set
  delegation economy, intermediate-artifact criteria (the growth ledger as
  the model), alternatives only when material, prompt/instruction economy
  (one home per rule, generalize before appending — the kernel byte budget
  named as this rule enforced), cheapest-competent-method, and future-cost
  awareness.
- §4 (Load the minimum context) extended with its general form: context as
  working memory (admission test, smallest sufficient representation, exact
  retention only where fidelity matters, eviction), and delta discipline for
  long sessions (one compact canonical state; the transcript is history).
- Tail renumbered §9–§20; internal §-references updated.

### Enforcement wiring (each concept folded into the home that acts on it)

- `skills/context-router/SKILL.md` — cost discipline gains the progressive
  retrieval ladder and query-precision order within the loaded closure.
- `protocols/verify.md` — gate selection is risk-first (test the assumption
  most capable of invalidating the increment first), prefers one
  high-information gate over overlapping ones, and stops when mandatory gates
  pass and residual uncertainty is immaterial.
- `protocols/deliver.md` — quality bar gains the smallest-sufficient-summary
  pass line and a fail line for narration that taxes future turns.
- `agents/03-reviewer.md` — new "Minimum sufficient work" checklist block:
  over-work is a finding exactly as a gap is (speculative structure,
  unconsumed artifacts, duplicated validation, more machinery than the spec
  required).
- `agents/00-orchestrator.md` — new invariant: every spawn, gate, and
  artifact serves a named unresolved decision; minimal worker set within the
  tier's authorized maximum.

### The growth reviewer (grow / graft / harvest audit their own additions)

- `protocols/grow.md` — Phase 6 validation gains check 9: the growth is
  minimum-sufficient (every node/leaf/specialist serves a real need, no
  artifact without a consumer, no second fact home, compact router);
  over-growth findings route back to authors exactly as gaps do.
- `agents/growth-orchestrator.md` — step 5 gates the *size* of the growth,
  not only its correctness.
- `protocols/graft.md` — Phase 6 gains the **minimum-sufficient upgrade**
  gate (the graft reviewer): fast-forwarding machinery is the contract;
  everything beyond it must cite the plant evidence that demanded it, merges
  must be the smallest re-integration preserving both intents, and an
  unconsumed or thinly-evidenced addition BLOCKS that item. Added to the
  integrity-gate output block and the quality bar (over-delivery is a
  failing graft).
- `protocols/harvest.md` — Phase 4 gains the **minimum-sufficient fold-back**
  gate: generalize an existing rule before appending a sibling; land lessons
  in the cheapest surface that reaches their audience (kernel bytes cost
  every session of every plant); a fold-back that could be a one-line
  sharpening is returned in that form.

### Shipped to plants, and woven into growth itself

The depth is not seed-internal: it installs, grows into new organs, and
grafts forward.

- `install.sh` — all four adapters place `core/operating-principles.md` at
  `<tool dir>/core/operating-principles.md` (claude-code, opencode, codex,
  github-copilot); every seed-wide reference uses the in-plant
  `.core/operating-principles.md` notation (graft/harvest keep the
  seed-relative path — those two protocols hold the seed itself in hand,
  like their `tools/graft-*.py` references).
- `templates/prompts/graph-session-bootstrap.md` — the canonical GRAPH
  DISCIPLINE block gains rule 5 (minimum sufficient work: every operation
  serves the delegated deliverable; smallest sufficient evidence; stop when
  trusted; return findings, not dumps), so every delegation brief of every
  plant carries the doctrine across the clean-context boundary — the same
  vehicle the graph discipline rides. Synced byte-identically into all four
  embedding briefs (seed-lint enforces).
- `templates/agent.template.md` — every expert a plant commissions inherits
  the posture in its "Context you load first" contract.
- `templates/prompts/growth-author-brief.md` — growth authors carry the
  smallest-sufficient-artifact rule, closing the loop with grow's Phase 6
  over-growth check.
- `tools/graft-audit.py` — the customization audit maps `core/` backups to
  their seed source, so a plant's local divergence in the posture file is
  preserved and flagged exactly like any other machinery divergence.
- `INSTALL.md` step 1 documents the placement.

### Seed-wide weave: the doctrine applied to the seed's own prose

A full review of every agent, protocol, skill, template, and entry prompt,
with the doctrine as the lens and plant-session token cost as the metric.
Almost every finding was a deletion or consolidation — the doctrine's own
prediction: the cheapest instruction is the one you stop paying for.

- **Duplicated rules re-homed** (one home per rule; the copy becomes a
  reference): implementer's tail bullets restating its body; architect's
  third restatement of its spawn allowlist; the no-fabrication rule stated
  beside the GRAPH DISCIPLINE fence that already carries it (investigation,
  node-authoring, growth-scout briefs); knowledge-graph skill's key-semantics
  gloss and anti-pattern list (home: `_schema.md`); the source-conflict
  ladder stated by both research-scout and docs-librarian (home: the scout);
  canonize's re-teaching of the toolcraft doctrine; grill's duplicate
  toolcraft anti-pattern; from-scratch re-listing ingest-library's checks and
  its sub-protocols' failure modes; initialize re-listing grow's policy;
  specify's second hand-to-section mapping; ingest-library's prose copy of
  the library-page template's section list; data-ml's inline copy of the
  data-contract template; multi-agent-architect's anti-patterns restating its
  own pre-ship checklist, and its thrice-stated model tiers (IDs now pinned
  via `claude-api`, never memory); adopt-existing's duplicated handoff
  sentence; GRAFT/HARVEST prompts' repetition-for-emphasis.
- **Inlined structure moved to point of use**: product's two document
  skeletons now live in the installed `docs/graph/product/README.md`;
  docs-librarian's 55-line directory tree compressed to the shape the docs
  skeleton and `_schema.md` already own.
- **Templates stopped breeding boilerplate**: spec §5 gains the bind-only
  NFR rule; grill §10 defaults to the verification-runbook pointer (expand
  only on divergence — grill.md is read every session); grill §12 compressed
  to point-of-use cues; the library page is demand-grown (§0–§3 on creation,
  never "none" rows to look complete), matching the library-wiki skill.
- **Discipline inserted where it was missing** (the few additions): the
  handback payload — re-read by the caller every turn — gains
  shortest-sufficient-form; security findings gain a reachable-path,
  no-scanner-dumps output cap.
- **Deliberately declined**: trimming security's and reliability's
  rationale tails — those are harvested operational tells, and the
  precedence order puts safety above efficiency.

### Manifest

- 11th principle ("Minimum sufficient work…") added; the
  `operating-principles.md` kernel entry records its install path and graft
  coverage; version → 5.6.0.

## 5.5.0 — growth gets a producer/consumer contract: scouts collect, authors apply (2026-07-21)

Growth had a seam it papered over. Scouts ran on the *generic*
`investigation-brief.md` and authors on the *generic* `node-authoring-brief.md`;
the `growth-scout` agent promised an "evidence ledger" that had **no schema
anywhere**, and authors received facts pasted ad hoc. So every grow/adopt run
re-improvised both what to collect and how to generate from it — the
implementation phase effectively regenerated structure from scratch each time.
This gives growth its own matched pair of briefs joined by a defined
intermediate artifact, so scouts collect exactly the feedstock the deliverables
need and authors build on it instead of re-investigating.

### New (three growth-dedicated prompt templates)

- **`templates/prompts/growth-evidence-ledger.md`.** The canonical schema of the
  one artifact that passes between scout and author. Its sections are keyed 1:1
  to every growth deliverable — graph nodes/wiki (product, architecture, api,
  data, libraries, prompts, evaluations), `specs/` candidates, `decisions/` (ADR)
  candidates, **project-specific specialist agents**, and `runbooks/`+verification
  (discovered, not executed) — so the scout knows *why* it collects each fact and
  the author knows *where* each fact goes. Every claim carries `path:line` +
  symbol; empty sections are `none found`, unestablished facts `not recorded`.
- **`templates/prompts/growth-scout-brief.md`.** The growth-dedicated read-only
  scout brief. Unlike the generic investigation brief, its collection target IS
  the ledger schema; it embeds the canonical GRAPH DISCIPLINE block verbatim and
  directs the scout to write one ledger per boundary.
- **`templates/prompts/growth-author-brief.md`.** The growth-dedicated author
  brief. It CONSUMES the ledger and routes each section to its deliverable,
  building only on cited claims (a `not recorded` stays unrecorded; a `none
  found` is omitted, never invented). It embeds `node-authoring-brief.md`'s HARD
  RULES for the node case and points at the spec/ADR/agent/library templates for
  the others.

### The ledger is a seed organ, not a plant organ

Ledgers are growth-time feedstock, transient to a grow/adopt run. They are
persisted to the plant's **gitignored** seed-adjacent scratch,
`.cypress/growth/<slug>.ledger.md` — never under `docs/graph/`, which is
permanent plant knowledge. The plant-owned `.cypress/seed.json` stamp stays
tracked; the growth scratch does not. After delivery the plant keeps its graph
and may discard the scratch — the grow/graft/harvest machinery is a seed organ
the living plant does not carry.

### Wiring

- `protocols/grow.md`: the mandatory worker topology and Phases 1–4 now dispatch
  the growth-dedicated briefs, gitignore `.cypress/growth/` before scouting,
  treat the persisted per-boundary ledgers as the evidence set, and formalize a
  spec/ADR/specialist-agent only from the ledger section that grounds it.
- `agents/growth-scout.md`: output section now references the canonical ledger
  schema and the persisted seed-organ location instead of paraphrasing a format.
- `agents/growth-orchestrator.md`: steps 3–4 dispatch the dedicated briefs,
  ensure the scratch is gitignored, and map ledger sections to deliverables.
- `manifest.json`: the three templates registered; version → 5.5.0.
- `tests/seed-lint.py`: the two new runtime briefs join the GRAPH DISCIPLINE
  byte-identity check.

## 5.4.0 — graft becomes a true, audited, growing upgrade (2026-07-21)

Distilled from a multi-plant graft that exposed three gaps between what
`graft` *promised* and what its tooling *did*. The protocol leaned on the
installer's blind fast-forward, and the installer neither upgrades the graph
engine nor checks what it overwrites — so a "true upgrade" could leave a plant
on a stale linter, silently bury a plant's local customization, and deliver new
capabilities as inert machinery that never actualized. This closes all three,
holistically across `graft`, `grow`, and `harvest`, with two tested support tools.

### New (support tooling — a new `tools/` home for seed-operator scripts)

- **`tools/graft-graph-engine.py`.** The installer drops the knowledge-graph
  scaffold (`graph-lint.py`, `spec-lint.py`, …) only if absent, so a graft left
  plants on their old engine. This performs a **config-preserving fast-forward**:
  adopt the seed's current engine body, re-inject the plant's own PROJECT CONFIG
  (`ROOT_ID`/`KINDS`/`KIND_PREFIX`; `TEST_GLOBS` via `--preserve`), and adopt the
  seed default for a knob the plant predates. Detects a plant engine that is a
  strict **superset** of the seed's (KEEP-PLANT, unchanged, a harvest candidate).
  Quote-aware inline-comment normalization so cosmetic drift is not mistaken for
  a real engine difference.
- **`tools/graft-audit.py`.** The reconcile-before-overwrite gate. Maps every
  fresh backup to the seed source that replaced it and classifies IDENTICAL /
  DELTA (normal version advance) / **CUSTOMIZED** (differs *and* carries
  plant-signal content — a divergence the blind FF buried, exit 1 until
  re-integrated or ratified). Flags knowledge overwrites under `docs/graph/`;
  optional engine-currency check. "Plant-signal" catches generic self-reference
  ("this project's", "this program"), not just the plant name.
- **`tests/test-graft-tools.sh`** wired into `tests/run.sh` — proves both tools
  non-vacuously on synthetic fixtures (config preserved, superset detected,
  customization flagged with a gate exit, clean FF passes).

### Changed — `graft.md`

- **The graph engine is machinery too** (Phase 3): reconcile it explicitly and
  config-preservingly — a graft that leaves a plant on a stale engine is not a
  true upgrade; `_schema.md`/`index.md` stay the plant's (project-instantiated).
- **The blind fast-forward is only real if audited** (Phase 3 → gate in Phase 6):
  the installer overwrites with a backup but never checks for a customization
  first, so a mandatory post-FF audit is the only thing that keeps the
  reconcile-before-overwrite promise. An un-reintegrated customization BLOCKS.
- **New Phase 5 — grow the new capabilities onto the living plant.** Grafted is
  not grown: a carried capability is inert until actualized. Grow what the plant
  evidently needs, grounded in its own facts; never fabricate a skill/ADR/runbook
  to fill a surface (those sprout from real use, owned by `canonize` →
  `docs-librarian`); and **surface every capability grafted-but-not-grown** so
  copy-but-not-actualized never reads as delivered. Phases renumbered 5→6, 6→7.
- Integrity gate + output format gain: engine upgraded (or superset kept),
  customization audit clean, capabilities grown-or-surfaced. Quality bar updated.

### Changed — `grow.md`, `harvest.md`

- `grow`: the anti-fabrication rule now names **project skills** explicitly — an
  empty procedure/decision/runbook surface is left to sprout from real use at
  close-out, never fabricated to look populated.
- `harvest`: a prior graft's customization-audit ledger + KEEP-PLANT list is a
  ready-made **divergence inventory** that feeds harvest candidates directly. New
  donor surface: a **capability the seed ships that stays inert across plants** is
  a design signal (a missing withdraw contract or grow step) — harvest the fix to
  the seed's own machinery, never any plant's would-be content.

## 5.3.0 — harvest: decision/verification discipline + harvest's own donor surfaces (2026-07-20)

A multi-plant harvest gathering generalizable discipline from several mature
grown plants. The dominant finding is itself folded back: a plant grown from
the seed reflects the seed's own doctrine back through its ADRs, plan-of-record,
best-practices, and runbooks, so most candidates a plant-only survey turns up
are the seed's existing rules filled in with local facts. Only the genuinely
net-new residue landed; everything already owned by a seed agent/skill/protocol/
template was rejected as redundant. (Plant-identifying provenance stays in the
ratification record, per harvest's agnosticism gate.)

### New / changed

- **`protocols/harvest.md` — new donor surfaces + a third gate.** Phase 1 now
  names the plant's plan-of-record (`grill.md` §6/§7/§11/§12), best-practices
  pages, and runbooks as donor surfaces, each mined for *discipline*, not
  content. A new **non-redundancy gate** (alongside agnosticism and durability)
  requires every candidate be checked against its would-be seed home before
  proposal; a rule the seed already owns is rejected, not re-harvested — an echo
  of the seed's own doctrine is not a lesson, and a second home splits a fact
  the one-home-per-fact rule keeps single.
- **`protocols/verify.md` — behavior-preservation gate + self-expiring
  known-defect exception.** A new gate class for behavior-preserving changes
  (characterize first; diff against a baseline oracle; allow only an enumerated
  intended-delta list — observable-behavior preservation is the contract, not
  byte-identical output). A `KNOWN_BUG_<id>` assertion pattern that asserts a
  known-broken behavior on purpose and flips to FAIL when it is fixed, so
  tolerated debt is mechanically visible and self-retiring rather than a silent
  green.
- **`agents/05-security.md` — token/crypto defaults + scan-coverage.** Verify
  the expected signature algorithm structurally (reject `alg:none`/family
  confusion); revocation keys on a stable id and a revocation path is required
  by design; authentication failures are response-indistinguishable (no
  user-enumeration oracle). And confirm what a dependency scan actually examined
  — an unconfirmed-coverage scan is a green lie about what it inspected.
- **`agents/00-orchestrator.md` — planning/decision discipline in the brief
  contract.** A delegation brief that produces a plan or records a decision must
  carry the `grill-planner`/`adr-writer` discipline verbatim; a clean-context
  worker has only what the brief carries, so an omitted discipline is silently
  lost by the plan and the decision record.
- **`skills/adr-writer` — don't fabricate a decision.** An as-built observation
  reconstructed from source is not an ADR; "do nothing now" is a recordable
  decision (destination separated from its timing trigger); record the
  asymmetric cost of being wrong in each direction.
- **`skills/grill-planner` + `templates/grill.template.md` — cite-or-mark
  discipline.** Unconfirmed claims carry a `[verify]` tag; §12 rows needing
  human input are marked do-not-guess and left for sign-off; resolve rows in
  place, never by deletion.
- **New runbook templates — `release`, `rollback`, `incident-response`,
  `operations`** (under the seed's runbook-template dir). The base roster's
  operations agent already references these runbooks; the templates now exist,
  each with its discipline baked in: a
  release-readiness gate (shipped ≠ hardened; a tested rollback path is
  required) and released-bits-are-tested-bits; a rollback that is
  fix-forward-first, non-autonomous, and reversible-before-destructive; an
  incident loop that contains without destroying evidence and closes by adding
  a gate + regression.
- **`agent-corpus/` — new suggested-expert catalog** (the roster mirror of
  `library-corpus`/`tool-corpus`). A stable, agnostic surface for **optional**
  specialist roles a project selects on demand — held outside the always-loaded
  16-agent roster and the kernel §1 table, so it never touches the per-session
  kernel budget. Seeded with four generalized roles (legacy-runtime
  reconstruction, inter-service topology, config/secret-contract
  reconciliation, client/frontend) that are genuine roster gaps corroborated
  across independent plant lineages but do not earn always-on per-session
  rent. `harvest` (new corpus section + Phase 3 target) now has a
  home to fold generic foreign roles into; `grow`/`graft`/commission withdraw
  from it via `templates/agent.template.md`.
- **Skills become a per-project surface — `skill-corpus/` + `skill.template.md`
  + a `toolcraft` authoring path.** Closes an asymmetry: agents (roles) and
  tools (artifacts) each had a per-project authoring path and a harvest corpus,
  but skills (procedures) had neither — the core `skills/` were the only skills
  a plant ever saw. `toolcraft` now names the durable **skill** (a procedure)
  as the sibling of the durable **tool** (code): when a repeatable procedure
  recurs and no core skill covers it, author it as a project skill in
  `.claude/skills/` from the new `templates/skill.template.md`; `harvest` folds
  the agnostic ones into `skill-corpus/`. Seeded with one corroborated
  inaugural procedure (a behavior-preserving framework/dependency migration,
  composing the `verify`/`grill`/`adr-writer`/`security` disciplines) —
  observed across independent lineages, skill-shaped, previously homeless.
- **The plant now sprouts skills over its life.** The authoring path is wired
  into the operating lifecycle exactly as tools are: `toolcraft` design-time
  names a recurring *procedure* as a unit of work; workers flag it in the
  handback's new `skills_built` field; and the single `canonize` close-out has
  the **docs-librarian** crystallize it into `.claude/skills/` from
  `skill.template.md` (checking `skill-corpus/` first, deduping against skills
  present). The same fail-closed rule applies — a procedure worn in by
  repetition but left uncaptured is a silent capability leak, the sibling of an
  uncatalogued tool. The librarian's mandate, audits, and routing now cover the
  project-skill catalog.
- **First real harvested skill + its supporting corpus — remote-Docker
  deployment.** `skill-corpus/deploy-fleet-on-remote-docker-host.md` is one
  universal method for taking a fresh multi-repo fleet online on a remote
  Docker host over SSH, averaged from several independent lineages and reduced
  to a single path by one invariant: **always build on the remote host, never
  locally** (the multi-stage build-from-source Dockerfile puts the toolchain in
  the build stage, so the host needs only Docker). It prescribes the `deploy/`
  folder, the Dockerfile rules, one base compose + dev/qa/prod overlays,
  loopback-only sensitive ports, the ship-source-then-build-on-host pipeline,
  stdin-only secret rotation, and a live smoke gate — composing existing
  `tool-corpus`/runbook artifacts by reference, parameterized by host+key (the
  `/deploy-fleet` invocation, which a project aliases to taste). Host hardening
  is a **standalone skill**,
  `skill-corpus/harden-docker-host.md` — run by `reliability`, called from the
  deploy method's host-prep step or on demand — that applies and **verifies
  active** the floor in its knowledge base, the new
  `library-corpus/container/docker-host-hardening.md` (recent-Ubuntu-LTS +
  Docker: SSH, an operator-gated firewall — never automatic, since it can lock
  out access or collide with an upstream firewall — the root-equivalent
  daemon/socket, the ufw-vs-Docker-iptables trap, with loopback binding as the
  always-on containment). `docker-compose.md` gained readiness-ordered
  startup, loopback binding, and base+overlay dev/qa/prod modes; the
  `reliability` agent points at the hardening procedure in its bring-up.

- **`seed-lint` now guards the corpora.** Extended `tests/seed-lint.py` with an
  agnosticism / cross-reference floor over `core`/`agents`/`protocols`/`skills`/
  `templates` and all four corpora: a leaked host-IP literal, a pinned CVE, or a
  dangling corpus/template reference now FAILS the gate. Objective leaks only —
  project names and stack fingerprints stay human judgment (the seed cannot
  blocklist plant names without itself naming them). Closes the gap where the
  new corpus surfaces had zero lint coverage and "agnosticism scan PASS" was a
  hand-assertion (found by an adversarial review of this harvest).

### Seed integrity gate

- Agnosticism scan: PASS — no plant name, host/IP, key, path, stack fingerprint,
  or identifying count in the diff or this entry; the only version tokens are
  illustrative OS-line examples (orientation, not pins). The objective-leak
  class (host IPs, pinned CVEs, dangling corpus refs) is now **mechanically
  gated** by `seed-lint` over the corpora, not hand-asserted.
- Seed lint/tests (`bash tests/run.sh`): PASS — 6 install/consistency suites,
  agent-lint (16 agents), routing eval 100% (42/42), seed-lint PASS.
- Kernel budget: unchanged — 20940/21000 bytes; no kernel edits, no roster change.
- Version bump: 5.2.0 → 5.3.0; CHANGELOG updated.

## 5.2.0 — harvest: `graph-lint.py` gains `KIND_PREFIX` (2026-07-17)

Harvested from a mature plant during its 4.9.0 → 5.1.0 graft: the plant's
steward had advanced its own `docs/graph/graph-lint.py` engine with a
generalizable feature the seed template lacked, so graft kept the plant's copy
(KEEP-PLANT) and raised it as a harvest candidate. This folds that capability
back into the seed for every future plant. (Plant-identifying provenance
stays in the ratification record, per harvest's agnosticism gate.)

### New

- **`graph-lint.py` — `KIND_PREFIX` mapping.** A node's `kind` no longer has to
  equal its id-prefix. `KIND_PREFIX` maps a kind → the id-prefix its nodes must
  carry, so a verbose kind name (e.g. a `devops` subsystem family) can live in a
  terse or shared id namespace while still linting. Absent from the map, a kind
  keeps the identity rule (ids must start with `<kind>.`), and the default `{}`
  means every existing graph lints exactly as before — additive, backward-
  compatible. Ported into `templates/knowledge-graph/graph-lint.py` holistically
  (new `kind_prefix()` helper + `check_schema` using it); the seed's generic
  `KINDS` default is unchanged — only the engine gained the capability, no
  project-specific kinds entered the seed (harvest's agnosticism gate).

## 5.1.0 — the seed gates itself: routing eval in CI, four-tool install contract, integration drift fixed (2026-07-16)

Eight audit passes over the surfaces v5.0.0 hadn't reached: the seed's
own CI, the integration adapters, the corpus contract, and the last
unswept protocol/agent prose.

### New

- **The routing gates run in the seed's own CI.** `agent-lint.py` gained
  `--dir`, so `tests/run.sh` now runs `--lint` (frontmatter + delegation
  graph) and `--eval` (golden routing corpus: 100% top-1, 42/42,
  novel-stack phrases correctly LOW/NONE) against `agents/` on every
  test run. Until now these fail-closed gates existed only inside
  plants; the seed could not check its own router.
- **`tests/test-full-install.sh` — the four-tool install contract.**
  Installs every adapter into a scratch plant and asserts the v5 runtime
  machinery lands: templates/briefs/bootstrap, recover protocol and
  commands, spec-lint, in-plant `agent-lint --lint`, opencode's
  single-instruction config, codex's full skill registration. Guards the
  never-installed-templates defect class permanently. The suite is now
  **10 gates**.

### Fixed

- **Codex plants were missing the knowledge-system core.**
  `config.toml.example` registered only 9 of 13 skills — absent were
  `context-router`, `knowledge-graph`, `holistic-editing`, and
  `validate-knowledge`, the four most doctrine-critical. All 13 now
  registered; INSTALL.md's stale "eight skills" corrected, its installer
  step now mentions template placement, and the Copilot uninstall list
  gained `.github/templates` + `.github/hooks`.
- **Corpus contract disagreement.** `ingest-library` described the
  seed corpus as version-keyed (`<library>@<version>.md`) while
  `harvest` and the actual corpus files are version-unkeyed. One
  contract now: the corpus holds the version-durable layer, keyed by
  library; the pin check always runs against the plant's real lockfile
  and never trusts the corpus for version-specific facts.
- **Route hook now fires the tier spine.** The per-prompt injected
  mandate adds the tier-classification step (T0–T3), so kernel §0 runs
  deterministically on every prompt, not only when the model recalls it.
- Path-convention residue in protocols (`initialize`, `grow`,
  `canonize`, `toolcraft`, `test-first`) normalized to plant-facing
  dot-names; `multi-agent-architect` no longer restates the bootstrap
  block (references + embeds the canonical one).
- Protocol and agent-body audits (partly inline after two subagent
  attempts died on server 529s — classified transient, retried twice,
  then strategy changed per `recover`'s own discipline): agent bodies
  clean on every violation class; protocols clean beyond the path fixes
  above.

## 5.0.0 — the efficiency overhaul: risk-proportional tiers, one close-out, one home per rule (2026-07-16)

The seed preached minimum-sufficient context to every plant while paying
maximum-uniform process itself: a 27 KB kernel restating each rule two to
four times, two librarian spawns closing every task, the full delegation
funnel for a typo, and its own meta-facts duplicated across README /
kernel / manifest until they drifted (the README claimed 5 coordinators,
a 12-agent team, and a ~9 KB kernel; frontmatter said six, sixteen, and
27 KB — the exact asymmetric rot `one home per fact` predicts). 5.0.0
turns the knowledge rule on the seed itself.

### Changed — breaking (doctrine)

- **Risk-proportional task tiers (kernel §0).** Every task is classified
  before acting: **T0** question (read + cite, no spawn), **T1** trivial
  non-behavioral edit (the one in-session authoring exception; one
  focused gate; compact delivery), **T2** spec-covered change (minimal
  worker set), **T3** spec-bearing work (full delegated funnel). The
  former "no authoring exception for a small edit" rule is superseded:
  its cost was four model contexts per typo. The tier edges are hard —
  T1 cannot touch behavior/contract/spec surface, T2 requires existing
  authorization — and misclassifying down is the violation.
- **One close-out spawn (§3.7 + §3.8).** `canonize` now owns the single
  end-of-task docs-librarian spawn that persists knowledge AND catalogs
  durable tools in one brief and one graph-lint pass; `toolcraft` keeps
  the durable-tool doctrine but never spawns separately. Both fail-closed
  guarantees are unchanged; the second spawn (same bootstrap, same lint)
  was pure coordination waste. T0/T1 satisfy close-out with a one-line
  self-record in the compact delivery.
- **Risk-proportional verification (`verify.md`).** A change-class →
  gate-depth table: one focused check for a T1 edit up to the broad
  battery for contract/security/persistence/concurrency changes;
  uncertainty buys breadth, never a discount.

### Changed — structure

- **Kernel rewritten, 27 KB → ~20 KB with tiers added.** Every rule now
  has one home (§3 owns the eight rules; §2 and §5 are pointers);
  harvest/graft explained once instead of three times; delegation bounds
  once instead of three. Stable §3.1–§3.8 anchors preserved — every
  cross-reference in the seed still resolves.
- **`templates/prompts/graph-session-bootstrap.md` — the canonical
  graph-discipline block.** Runtime briefs embed it verbatim (hooks do
  not reach subagents — that stays); static seed files reference it
  instead of paraphrasing. The brief templates now carry a fill-time
  paste placeholder rather than their own wording of the same rule.
- **Orchestrator rewritten** around the tier decision tree; delegation
  brief contract unchanged in force, now referencing the canonical block.

### Changed — per-spawn and per-tool costs (second pass)

- **opencode no longer double-loads the posture.** Its `instructions`
  list carried `core/operating-principles.md` (9.2 KB, self-described as
  the "deep version" of what AGENTS.md already states) on every session.
  The kernel is now the only always-loaded instruction file for every
  tool; operating-principles is the on-demand deep reference. seed-lint
  budgets the sum of always-loaded instruction files (24 000 bytes) so
  this regression class cannot return.
- **Handback sections deduplicated across the roster.** Every agent
  carried a ~9-line restatement of the handback contract — a third home
  after `templates/prompts/handback-payload.md` (canonical) and the
  delegation brief (runtime carrier). All 15 non-orchestrator agents now
  carry a 3-sentence pointer preserving the leaf/delegator distinction
  and the fail-closed `produced_by` rule.
- **T2 may run RED→GREEN in one worker.** On a T2 increment the
  authorizing spec contract already pins the behavior, so the test
  cannot drift to fit the code; one test-first worker owns RED→GREEN in
  a single context and the independent `reviewer` audit stays. The
  tester/implementer split remains for increments spanning contracts or
  judgment-heavy RED phases. Halves the typical T2 spawn count.
- **`CLAUDE.md` added to the seed repo itself** — gates, the canonical-
  homes map, and maintenance conventions, so sessions working *on* the
  seed no longer start blind and re-derive them.

Deliberately untouched: `harvest.md`/`graft.md` mirroring (cold-path,
user-sovereign, loaded only on explicit invocation — dedup risk exceeds
the token rent) and `grow.md` (loaded once per growth).

### New — the missing organs (third pass)

- **`protocols/recover.md` — the failure discipline.** The seed
  specified how to work but not how to fail: nothing bounded retries,
  classified failures, or stopped a fallback chain. Now every failure is
  classified first (transient / deterministic / capability / ambiguity /
  systemic), each class allows exactly one recovery move (retry-as-is
  max 2 / change the input / re-route or commission / fix the owning
  upstream artifact / stop the line), three attempts total before
  escalating with evidence, a gate red twice reopens `grill`, and
  partial work always survives in the handback (`status: failed` +
  `failure_class`, new payload fields).
- **`templates/knowledge-graph/spec-lint.py` — "specs are executable,"
  proven mechanically.** Installed at `docs/graph/spec-lint.py` beside
  graph-lint by `install.sh`. Parses live specs for
  `### Contract: SLUG` headings, requires every slug to appear in at
  least one test file, warns on slugs tested but no longer specified,
  and treats "contracts exist but zero test files matched" as a loud
  green-lie FAIL rather than a vacuous pass. New row in `verify.md`'s
  gate table. Verified against a three-path fixture
  (fail-for-the-right-reason / pass / green-lie).
- **Session metrics — the system can now measure itself.** The full
  delivery gains a five-line telemetry block (tier + reclassifications,
  spawns by agent, route bands + overrides, retries by class, gate
  outcomes), and `harvest` Phase 1 gains its first *quantitative* donor
  surface: recurring overrides → sharpen `routing_triggers`; one-way
  tier reclassifications → tune the §0 edges; repeated retries of one
  class → a protocol is missing a step. The improvement loop now runs
  on evidence instead of anecdote.
- **Parallel delegation by independence.** The orchestrator's blanket
  "sequence specialists, don't parallelize" rule is replaced with an
  independence test: disjoint files/contracts and no output feeding →
  spawn in parallel; otherwise sequence in the plan. Genuine
  parallelism is wall-clock kept; false parallelism is a scheduled
  merge conflict.

### New

- **`tests/seed-lint.py` — one-home-per-fact for the seed's own
  meta-facts,** wired into `tests/run.sh`: roster consistency across
  agents/ frontmatter ↔ manifest ↔ kernel table, the delegator invariant
  (can_delegate ⇔ Task-in-tools, resolvable allowlists), numeric claims
  ("N-agent team", "N coordinators") checked against frontmatter ground
  truth, a hard kernel size budget (21 000 bytes), stable §3.n anchor
  presence, and manifest-path existence. The drift class this release
  fixed can no longer land silently.

### Fixed — the wiring pass (fourth)

- **Templates now actually reach plants.** `install.sh` never installed
  `templates/` — every plant-facing instruction to use the delegation
  briefs, the handback payload, the bootstrap block, or the
  spec/grill/ADR/agent templates was a dangling path in every grown
  plant on all four tools, since the beginning. All four installers now
  place the tree (`.claude/templates`, `.opencode/templates`,
  `.codex/templates`, `.github/templates`), all plant-facing prose uses
  the `.templates/` logical dot-name matching the existing
  `.protocols/`/`.agents/`/`.skills/` convention, and graft's seed-owned
  machinery inventory carries the templates and `spec-lint.py` (with the
  plant's `TEST_GLOBS` preserved) to existing plants. Verified by a real
  install into a scratch plant.
- `/recover` and `/canonize` slash commands added (claude-code,
  opencode) — the two protocols had no command adapters.

### Changed — growth path (sixth pass)

- `grow.md` Phase 6 and `INSTALL_PROMPT.md` validation loops are now
  **bounded** (two fix-and-revalidate rounds per finding, then record as
  honest unknown and hand to the user — the recover discipline); both
  previously said "repeat until clean".
- Growth configures `spec-lint.py`'s `TEST_GLOBS` while stack evidence
  is fresh, so the plant's first spec lands with a live §3.1 gate.
- The growth delivery reports birth telemetry (scouts/authors spawned,
  contradictions resolved, findings fixed, gaps left) and hands off the
  next action **with its tier**, so the next session starts classified.

### Fixed — audit passes (fifth and seventh): two subagent sweeps of all
13 skills plus an adversarial clean-context walkthrough of the kernel
hot path, findings verified then applied

- **BLOCKER:** "the session never edits the graph" contradicted the
  mandatory session writes to grill.md / changelog.md / verification.md
  (which live under `docs/graph/`) on every single delivery. Ownership
  is now scoped precisely: the librarian owns the fact-bearing surfaces
  (nodes, wiki, tool catalog); the session owns its operational
  artifacts (plan, changelog, runbook) as a stated exception
  (kernel §3.7, canonize, verify — which also gained an explicit actor).
- **T2 edge decided both ways:** kernel demanded a pre-existing plan
  line (making every fresh bug fix T3) while the orchestrator said add
  the line and proceed. Resolved: spec coverage is the authorization;
  the grill line is bookkeeping added on entry.
- **T1 self-contradiction:** "a config value with documented bounds"
  was a T1 example, but a config change alters behavior by definition —
  removed, and the edge now says so explicitly.
- **`route_evidence` had three meanings** (the line that selected this
  worker / the line for the next hop / graph-lint output). Now one:
  it always justifies `produced_by`, a new `next_route_evidence` carries
  the recommendation's routing, and the bootstrap block explicitly
  separates graph-route evidence from the field. Dead
  `needs-precondition` status removed; "none — session ends here"
  defined for final turns; seed-development references purged from
  plant-facing files.
- **Skills aligned:** adopt-existing's unbounded validation rerun
  bounded (two rounds → escalate) and given a real stopping condition +
  canonical handback; context-router's worker-session section now
  defers to the canonical bootstrap block (it keeps the traversal
  algorithm it legitimately owns); test-first's COMMIT step routes wiki
  idioms through the close-out instead of inline edits, and notes the
  T2 single-worker option; spec-author's sign-off gained the mechanical
  spec-lint tie-in (an uncovered new contract is the spec working, not
  a defect); knowledge-graph gained an explicit DONE condition;
  from-scratch states it is inherently T3; kernel tier table gained a
  catch-all row and the commissioning rule an unambiguous antecedent;
  path conventions normalized across all skills.

### Fixed

- README: 5 → six coordinators (twice), 12 → 16 agents, false "~9 KB"
  kernel claim removed; `multi-agent-architect` added to the kernel §1
  roster and `manifest.json` (it was in neither, despite being the
  largest agent and named in the delegation tiering).
## 4.9.0 — Multi-plant harvest: deploy/security corpus + the first tool-corpus (2026-07-16)

A `harvest` gathering generalizable lessons from several mature grown plants at
once. Read-only scouts surveyed each plant; every candidate then had to clear
**both gates** — agnosticism ("true for an arbitrary next project?") and
durability ("about the library, or one pinned release?") — before an author
folded its **generalized** form into the seed. Cross-plant convergence was the
strongest keep-signal: the same deploy discipline, secret-rotation ordering,
smoke-suite shape, and upgrade sequencing surfaced independently in more than one
plant, which is precisely the evidence that a lesson is not one project's flesh.
No plant name, domain noun, stack fingerprint, identifying count, path,
credential, host, port, or version pin survived into the fold-back content — the corpus, tooling,
and doctrine changes themselves scan clean.

**Provenance.** This entry generalizes lessons from several mature grown plants.
Plant identities are deliberately withheld, per the standing rule that keeps
project identity out of committed seed files; only the generalized, agnostic
form of each lesson survived into the fold-back content.

### New (library-corpus)

- **`container/` — a new ecosystem** (`docker`, `docker-compose`, `nginx`):
  build-stage/runtime-stage separation so a build host needs only the daemon;
  build-secret mounts that never become an image layer; tags vs digests; and the
  container gotchas that fail silently (remote-resolved relative bind mounts,
  host-side `$VAR` expansion in a healthcheck string, a mount path that must match
  the process's write dir, and never assuming `curl` ships in a minimal base).
- **`maven/`** — `spring-security` (filter-chain auth; allow-list must match the
  *computed* class-prefix+method-path mapping), `spring-cloud-openfeign`
  (declarative client + fallback + error-decoder + breaker), `guava`
  (`-jre`/`-android` flavour split), `hibernate-orm` (ORM under Spring Data JPA;
  lazy/N+1), `jakarta-mail` (the enduring `javax`→`jakarta` namespace split).
- **`pypi/`** — `numpy`, `scipy` (the load-bearing scalar-last vs scalar-first
  quaternion convention mismatch), `docling-serve` (the HTTP-service sibling of an
  in-process parsing library).
- **`npm/`** — `angular-material` (+CDK). **`language/`** — `flutter` (with the
  scaffolded-but-unused-app recognition heuristic, generalized to any scaffolder).
- **`library-corpus/README.md`:** documents the new `container` ecosystem and a
  convention — a hosted platform's declarative DSL (CI/deploy YAML) may earn a
  page under a platform bucket, pinned by retrieval-date rather than a version.

### New (tool-corpus — the first pages in a previously-empty corpus)

- **`ops/container-deploy-pipeline.md`:** staged remote container deploy with
  immutable-tag+digest discipline (release re-tags an already-built artifact,
  never rebuilds), polling the container's *own* healthcheck rather than a host
  probe, gated by a smoke suite. **`testing/http-smoke-suite.md`:** a
  dependency-light PASS/FAIL protocol-level smoke suite with the `KNOWN_BUG_*`
  idiom that asserts today's confirmed-broken behavior on purpose so debt is
  mechanically visible. **`ops/env-secret-rotation.md`:** safe `.env` secret
  rotation (STDIN-only supplied values, atomic rewrite, 600 floor, refuse a
  git-tracked file, name-only `--check`). **`ops/self-signed-tls-cert.md`:**
  identity in both CN and SAN. **`testing/ci-runner-local-simulator.md`:** a
  stack-neutral blueprint for reconstructing a CI agent's environment locally,
  fail-loud on target ambiguity.

### New (tooling)

- **`templates/knowledge-graph/graph-lint.py`:** an optional `KIND_PREFIX` map lets
  a verbose node `kind` use a terse id namespace; default `{}` preserves the
  identity rule byte-for-byte, so every existing project lints unchanged. Landed
  with its own stdlib regression test (`tests/test_graph_lint.py`).

### Changed (doctrine, skills, templates)

- **`agents/05-security.md`:** a secrets-hygiene vocabulary (a per-service-embedded
  secret is a fleet-wide compromise primitive; cross-boundary reuse; frontend-
  bundle exposure regardless of expiry; VC-history = permanent-compromise → rotate,
  don't scrub; rotate by blast radius and verify the rotation's *actual* effect);
  client-side token decode never gates authz; a routing-only gateway is not an auth
  boundary; two-axis severity; verify a CVE's range before flagging; network
  position is not a compensating control; cloned-archetype security-code divergence
  audit; a minimum gate-bar checklist; trust-boundary input validation (domain
  bounds, anchored prefix-strip, guarded-parse → deliberate denial not a crash).
- **`agents/06-reliability.md`:** immutable-tag+digest release discipline; poll the
  container's own healthcheck; disable non-critical health indicators that can block
  a gate; remote-boot-config-without-fallback is a total-outage SPOF; a fallback
  value must be distinguishable from a real answer; the silent container gotchas;
  config-over-source workarounds; internal-TLS fail-closed addressed by a
  SAN-matching DNS name, not a raw address.
- **`skills/holistic-editing/SKILL.md`:** a rename is never trivial when the
  identifier crosses a serialization/wire/process boundary (an unversioned
  contract). **`skills/knowledge-graph/SKILL.md`:** dated Correction notes over
  silent rewrites; separate observed-from-audited; never inline a secret's value.
  **`skills/context-router/SKILL.md`:** a naming-divergence note when names alias
  across layers. **`skills/test-first/SKILL.md`:** prove-RED-by-mutation for
  inherited suites; known-bug-as-failing-test; a no-migrations+no-tests migration
  gate; CI-environment parity for browser tests. **`skills/adopt-existing/SKILL.md`:**
  excluded legacy docs get a routable exclusion node, not silence.
  **`skills/research-and-ingest/SKILL.md`** (+ `validate-knowledge` cross-link): a
  lightweight source-reconciliation drift pass between full ingests.
- **`protocols/verify.md`:** gate reporting sharpened to an explicit tri-state —
  *executed* / *discovered* / *absent* — so silence can never imply a pass.
- **`templates/adr.template.md`:** reversibility may be graduated/time-conditioned
  (reversible now → expensive after a named milestone). **`templates/grill.template.md`:**
  an optional open-backlog table and an append-don't-fork convention for follow-up
  investigations.

### Rejected (stayed in the plants)

- Internal/proprietary library pages with no agnostic public surface.
- A plant's own in-flight seed-development WIP (reaches the seed by direct commit,
  not by harvest — folding it back would be circular).
- Common-knowledge rules the kernel or an agent already teaches, and a handful of
  narrow single-plant candidates (niche UI components, a niche sensor-fusion lib,
  thin single-driver pages) deferred to keep the seed lean.

### Harvest log

```
# Harvest — from grown plants — 2026-07-16
Harvested:   13 library-corpus pages (new `container` ecosystem; maven/pypi/npm/
             language surfaces); the first 5 tool-corpus pages into a previously
             empty corpus; 1 graph-lint tooling enhancement (+regression test);
             ~13 doctrine/skill/template fold-backs across 2 agents, 7 skills, 1
             protocol, and 2 templates.
Generalized: every plant name/domain/path/credential/host/port, every stack
             fingerprint and identifying count, and every version pin stripped;
             before→after held per candidate in the phase-2 triage.
Rejected:    internal/proprietary pages; a plant's own seed-dev WIP (circular);
             kernel/agent duplicates; narrow single-plant candidates deferred.
Integrity:   agnosticism scan PASS (no plant/domain/org/path/IP token in any
             changed file); durability scan PASS (no version pin, no CVE);
             agent-lint --lint PASS (23 agents); seed tests PASS (4/4);
             graph-lint regression PASS (5/5); clean dry-run --copy install into a
             scratch target PASS (additive, pristine copy). Version: 4.8.0 → 4.9.0.
```

## 4.8.0 — Copy-by-default install; total project-agnosticism (2026-07-16)

A post-harvest integrity pass over the 4.x line with two aims: stop plant edits
from writing back into the seed, and enforce that the seed carries **no reference
to any specific project whatsoever**.

Two contamination vectors were found and closed. First, an install default that
**symlinked** a plant's `.claude/` files and kernel into the seed, so any plant
edit to a shared agent/protocol/command mutated the seed. Second — and more
serious — a full sweep found project-identifying content that had reached the
seed from the projects it was authored and grown inside: a host application's
name and absolute install path, an authoring fleet's internal
component/file/config names narrated as "this project's X", stack fingerprints
and an identifying count in the harvest logs, and one concrete dependency version
pin. All of it is now purged and generalized; the lessons are kept, the project
identities are gone.

### Changed (install)

- **`install.sh` now defaults to `--copy` on every platform** (was: symlink on
  macOS/Linux, copy on Windows). A plant gets its own independent files and can
  customize placed agents/protocols/commands without mutating the shared seed;
  `--symlink` is retained as an explicit opt-in for developers who *want* live
  seed links. Removed the now-dead `is_windows`/`resolve_link_mode` auto-mode
  machinery (copy is the universal default). `--copy` still accepted explicitly.
- **`INSTALL.md`:** rewrote the mode table and the prerequisites/upgrading notes
  around copy-as-default; symlink is documented as the opt-in with its
  write-back caveat.

### Purged (project-agnosticism)

- **`agents/multi-agent-architect.md`:** recast ~16 catalog exemplars and
  anti-patterns that narrated a specific authoring fleet's internals (named
  source files, plugins, config keys, and a dependency version pin) into generic
  patterns. The design wisdom is unchanged; the project identity is gone.
- **`docs/plans/agent-routing-and-delegation.md`:** replaced a host
  application's name and the absolute `/root/…` install path with generic
  "host application" / relative references; the seed's own agent-router design
  record is otherwise intact.
- **`tests/test_agent_lint.py`:** replaced the hardcoded absolute repo path with
  paths derived from the test file's own location — portable and project-agnostic.
- **`CHANGELOG.md`:** generalized every source-plant descriptor in the 4.5.0 /
  4.7.0 harvest logs (stack fingerprints, an identifying page count, and
  internal-component / secret descriptions) to "a grown plant" and generic
  categories.

### Doctrine (harvest protocol)

- **`protocols/harvest.md` + `HARVEST_PROMPT.md`:** the agnosticism gate now
  explicitly binds **every committed byte, including the CHANGELOG entry, the
  harvest-log, and provenance notes**; it defines a "project reference" broadly
  (a name, a stack fingerprint, an identifying count, an internal-component name,
  a path, or an illustrative example framed as "this project's X"); and it splits
  harvest output into a plant-identifying **proposal** shown to the steward (never
  committed) versus an **agnostic seed-committed log**. This fixes the root cause:
  the old output-format template prescribed recording "from `<plant lineage id>`"
  and "generalized-from: `<plant surface>`" straight into the seed's CHANGELOG.

### Fixed

- **`CHANGELOG.md`:** restored the dropped `## 4.4.0 — The toolcraft rule` header.
  The entire 4.4.0 toolcraft release entry (including its own "version bump to
  4.4.0") had been orphaned under the 4.5.0 maven-harvest section — a body with
  no header. History now descends 4.7.0 → 4.0.0 with no gaps.

### Verified

- Seed test suite 4/4 PASS (`tests/run.sh`); `agent-lint --lint` and `--eval`
  (100%) PASS; `manifest.json` valid. Clean-scratch installs confirmed:
  `--copy` (now default) places 0 symlinks / all real files; `--symlink` opt-in
  still links correctly. Final agnosticism sweep across the whole seed: no
  specific-project name, stack fingerprint, internal-component name, absolute
  path, or dependency version pin remains.

## 4.7.0 — Second harvest: corpus completion + first doctrine fold-backs (2026-07-15)

A follow-up `harvest` on the same grown plant whose public library pages seeded
`library-corpus/` at 4.5.0. That first pass was
**corpus-only**; this one finishes the corpus sweep — folding in the `maven` pages
the first pass missed and refining two existing pages — and, for the first time,
lifts **doctrine and templates** out of a plant and back into the seed's agents,
skills, protocols, and templates. Every fold-back cleared both gates
(agnosticism + durability); no plant name, domain noun, path, credential, host,
port, or version pin survived, and no rule that the kernel or an agent already
teaches was duplicated.

### New (library-corpus, maven)

- **`library-corpus/maven/querydsl.md`:** type-safe JVM-persistence query
  framework; a build-time `Q`-class metamodel generated by an annotation
  processor. Durable pitfalls — looks unused but is load-bearing through a generic
  predicate repository; codegen-before-compile ordering and processor conflicts;
  BOM-governed version drift that forces metamodel regeneration.
- **`library-corpus/maven/mapstruct.md`:** compile-time bean mapper; `@Mapper`
  interfaces with a one-mapper-per-entity DTO boundary. Durable pitfall —
  annotation-processor **order** is load-bearing when paired with an
  accessor-generating processor; without the binding the mapper silently emits
  null output.
- **`library-corpus/maven/springfox.md`:** the legacy Swagger-2-era API-doc
  generator for a JVM web framework, superseded by an OpenAPI-3 generator
  (cross-links `springdoc-openapi.md`). Recognize the legacy tool on sight and
  verify the real migration state — half-staged migrations are common.

### Changed (corpus refinements)

- **`library-corpus/language/angular.md`:** new pitfall — a web-framework package
  family's peer-dependency misalignment can be masked by an installer's
  legacy-peer-deps escape hatch; verify family alignment explicitly rather than
  trusting a clean install.
- **`library-corpus/npm/stomp-sockjs.md`:** new pitfall — a JWT-decode library's
  export shape can flip (default vs named) across majors; check the installed
  major before importing.

### New (doctrine & authoring guidance — the first non-corpus harvest)

- **`agents/05-security.md` — "Secure defaults you enforce":** the base/default
  config fails closed (debug/attach interfaces are opt-in, never present in the
  default artifact); the layer terminating a public handshake owns origin and auth
  and never assumes an upstream layer did it; the presence of a security control
  is not its enforcement — verify the wiring.
- **`agents/06-reliability.md`:** dev/local configuration defaults to a
  local/sandboxed backend; reaching shared or live infrastructure is an explicit
  opt-in, never the default.
- **`skills/holistic-editing/SKILL.md`:** detection cue — a dangling import to a
  deleted or commented-out definition is a half-removed-feature signature to
  finish, not to preserve.
- **`skills/adopt-existing/SKILL.md`:** record a codebase's non-English identifier
  language as a graph fact during adoption; the librarian pass must emit explicit
  `absent (date) — reason` gate rows when zero test infrastructure is found.
- **`protocols/verify.md`:** a blank verification runbook is not an acceptable
  resting state; adoption records each gate explicitly as absent rather than
  leaving it unstated.
- **`templates/agent.template.md`:** a recommended body order for code-owning
  experts that mirrors the node schema (including a distinct "Where the code is"
  section); a named "Neighbours & scope boundary" section for expert
  constellations; and restate-and-cite (never fork) to preserve one-home-per-fact.

### Rejected (stayed in the plant)

- The plant's internal/proprietary library pages (no agnostic public surface) and
  a standalone jwt-decode page (too thin to stand alone — its one durable lesson
  was folded into `stomp-sockjs.md` instead).
- Prevention-rule candidates the kernel or an agent already teaches:
  secrets-in-config, module-self-description drift, long-lived V1/V2 duplication,
  and generic scope hygiene.
- Two borderline rules dropped to keep the seed lean: per-profile external
  reachability, and CI-image-vs-manifest drift.
- The plant's plan/verify/tools side: no delivered increment existed, so there was
  nothing mature to harvest there.

### Harvest log

```
# Harvest — from a grown plant — 2026-07-15
Harvested:   3 maven corpus pages (first-pass gap); 2 corpus refinements
             (angular, stomp-sockjs); 6 doctrine/template fold-backs
             (security, reliability, holistic-editing, adopt-existing, verify,
             agent.template) — the first non-corpus harvest into the seed.
Generalized: every plant name/domain/path/credential/host/port and every version
             pin stripped; before→after held per candidate in the phase-2 triage.
Rejected:    internal/proprietary pages; a too-thin jwt-decode page; kernel/agent
             duplicates; 2 lean-cut borderline rules; the immature plan/verify side.
Integrity:   agnosticism scan PASS (no plant/domain/org token in any changed file);
             agent-lint --lint PASS (23 agents); seed tests PASS (4/4);
             clean dry-run --copy install into a scratch target PASS (additive);
             version scan PASS (no pins). Version: 4.6.0 → 4.7.0.
```

## 4.6.0 — `graft`: distributing the harvest to existing plants (2026-07-14)

Harvest gave the seed a way to draw one plant's generalizable lessons *up into*
itself. It had no way to push those lessons *back out* to the plants that were
grown before the seed learned them — so a harvest enriched the seed and every
*future* plant, while the siblings that already existed silently fell behind.
`graft` closes that gap. It is the **distribution arm** of the cross-project
loop and the outward complement of harvest: harvest collects (plant → seed),
graft distributes (seed → existing plant). Together they let one plant's
harvested fruit reach all the others.

The metaphor is exact: you do not uproot an established, fruiting plant to give
it a better cultivar — you graft the new scion onto the living rootstock. The
rootstock here is the plant's own life (its source and the `docs/graph/` facts it
authored) and it is inviolate; the scion is the seed's evolved machinery and its
enriched library/tool corpus.

### New

- **`protocols/graft.md` — the protocol.** Mirrors `harvest.md` in shape and
  rigour. Its heart is the **rootstock line** (the mirror of harvest's
  agnosticism gate): graft writes only seed-owned machinery and the deliberately
  refreshed library/tool *surface*, and leaves everything the plant authored
  about itself exactly as the plant left it. Machinery is upgraded by a
  **three-way reconciliation** (base = the seed the plant grew from; theirs = the
  seed today; ours = the plant now): FAST-FORWARD adopts what advanced on a
  pristine artifact, KEEP-PLANT preserves the plant's own divergence and raises it
  as a *harvest candidate*, MERGE re-integrates a true conflict holistically for
  the steward. Six phases (locate & establish base → survey drift → reconcile
  machinery → refresh knowledge from the corpus → apply/verify/stamp → deliver),
  strict Sonnet-survey / Opus-author model policy, a fail-closed integrity gate,
  an output format, a quality bar, and an out-of-scope section.
- **`GRAFT_PROMPT.md` — the tool-neutral standalone entry**, mirroring
  `HARVEST_PROMPT.md`: paste it into an agent-capable chat with an existing plant
  as scope to run a graft end to end.
- **A plant-owned seed stamp** (`.cypress/seed.json` or equivalent) that records
  which seed version a plant carries, so every future graft has a real *base* for
  its three-way merge. The first graft of a pre-stamp plant reconstructs the base
  from install backups / content lineage and establishes the stamp going forward.

### Changed

- **`manifest.json`:** registered the `graft` protocol; version bump 4.5.0 →
  4.6.0.
- **`core/AGENTS.md`:** protocol-table row for `graft`, and a meta-loop paragraph
  placing graft as harvest's outward complement (harvest fills the corpus, graft
  withdraws from it into an existing plant); §5 reference pointer added.
- **`README.md`:** listed `graft` among the protocols, extended the "reverse
  loop" section to "canonize + harvest + graft", and pointed "Updating the seed"
  at graft for a principled, reconciled upgrade of an existing plant.

### Notes

- `graft` is **user-decided, never automatic** — the same sovereignty harvest
  carries, for the same reason: it changes an established, possibly production
  plant. The most the system does unprompted is *propose* a graft, most naturally
  as the tail of a harvest, and stop. Every upgrade is additive, backed up, and
  reversible, and the steward ratifies the reconciled result before it lands.
- `install.sh` places `protocols/*.md` wholesale, so `graft.md` reaches every
  newly installed and re-installed plant with no installer change;
  `GRAFT_PROMPT.md` stays seed-side as the standalone entry, exactly as
  `HARVEST_PROMPT.md` does.

## 4.5.0 — First library-corpus harvest: the `maven` ecosystem (2026-07-14)

The first `harvest` run to fold a grown plant's `ingest-library` output back into
the seed's `library-corpus/`. A grown plant had authored a set of library wiki
pages during its growth; harvest lifted the
**version-durable, project-agnostic surface** of the public ones into the seed so
the next plant's `ingest-library` starts from an orientation instead of a blank
page, then fetches only the pinned delta fresh. Every fold-back passed both
gates (agnosticism + durability): no plant name, domain noun, path, credential,
host, port, or version pin survived.

### New

- **`library-corpus/maven/` — a brand-new ecosystem (13 pages):** `spring-boot`,
  `spring-cloud`, `spring-cloud-stream`, `spring-data-jpa`, `spring-data-mongodb`,
  `springdoc-openapi`, `sleuth-zipkin`, `resilience4j`, `rabbitmq`, `jjwt`,
  `freemarker`, `elasticsearch`, `stripe-java`. Each carries the enduring surface
  — capability, canonical Maven coordinates, stable API shape, cross-release
  idioms, and conceptual pitfalls (e.g. Spring Cloud release-train BOM alignment,
  Spring Data `Persistable` insert/update detection, `ddl-auto`/schemaless
  "no versioned schema history" risk, resilience "declared but dormant",
  prefer-abstraction-over-raw-AMQP-client, jjwt api/impl/jackson artifact-split
  lineage, FreeMarker render-time-only template errors, Elasticsearch
  client/server major lockstep, Stripe `Webhook.constructEvent` over hand-rolled
  verification).
- **`library-corpus/npm/bootstrap.md`, `library-corpus/npm/stomp-sockjs.md`:**
  Bootstrap (CDN-delivery + missing-SRI supply-chain pitfall); a combined
  client-side realtime stack page for `@stomp/stompjs` + `sockjs-client` +
  `@stomp/rx-stomp` + `jwt-decode` (legacy/scoped package duplication, stale
  wrapper dead code, decode≠verify).

### Changed

- **`library-corpus/language/angular.md`:** standalone bootstrap
  (`bootstrapApplication`, no root `NgModule`, `standalone: true`, Router-optional
  composition) woven into the existing functional-interceptor / SSR surface.
- **`protocols/ingest-library.md`:** the one lesson salvaged from a **rejected**
  internal library — resolving a private/internal dependency needs private-registry
  credentials in the build environment; a credential-less fresh checkout or CI job
  looks like a broken build, not a missing secret. Generalized tool-neutrally
  across Maven/npm/PyPI/NuGet.

### Rejected (stayed in the plant)

- A plant's internal/proprietary library (private, not on any public
  registry): no agnostic public surface exists — a corpus page would be empty or
  leak org-internal facts. Only its generalized prevention rule was kept (above).
- All version pins, resolved versions, CVEs, per-release deprecations, migration
  diffs, ports, hosts, image tags, and any checked-in secrets found on the plant
  pages: pinned/ephemeral or secret — rediscovered per project by
  `ingest-library`, never seeded.

### Harvest log

```
# Harvest — from a grown plant — 2026-07-14
Harvested:   13 maven + 2 npm corpus pages; 1 angular merge; 1 ingest-library rule.
Generalized: every plant name/domain/path/credential/host/port and every version
             pin stripped; before→after held per candidate in the phase-2 triage.
Rejected:    1 internal library (non-agnostic); all pinned/secret specifics.
Integrity:   agnosticism scan PASS (grep for plant/domain/org tokens = 0);
             durability scan PASS (no version-like token in any new page);
             seed tests PASS (4/4 via tests/run.sh); clean dry-run install PASS
             (additive; seed unmodified).
Version:     4.4.0 → 4.5.0.
```

## 4.4.0 — The toolcraft rule: durable tools compound (2026-07-14)

A new operating doctrine: when an operation will recur across independent
sessions, agents build a **durable, tested, reusable tool** rather than an
ad-hoc script they discard and the next session reinvents. At task end the tool
is handed to the librarian and catalogued, so capabilities compound the way
knowledge and specs already do. It is the tool-analog of `canonize`.

### New

- **Operating principle §16 — "Build tools to last, not to discard"**
  (`core/operating-principles.md`): the why. Recurrence across sessions, not
  size, is the trigger; reconciles with the throwaway-prototype carve-out (§3.4).
- **Kernel rule §3.8 — the toolcraft rule** (`core/AGENTS.md`): "The seven rules"
  becomes **"The eight rules"**. Fail-closed: a task is not complete until any
  durable tool it produced is catalogued in `docs/graph/tools/`, or the librarian
  recorded there was none. Adds a §4 boundary, a §5 pointer, the §2 lifecycle
  (`verify → canonize → toolcraft → deliver`), and a protocol-table row.
- **`protocols/toolcraft.md`**: the capture protocol, mirroring `canonize.md`
  (when to invoke, what counts as a durable tool vs. a throwaway, the librarian
  handoff, fail-closed doctrine, relationships to canonize/deliver/harvest).
- **`docs/graph/tools/` leaf**: `templates/tool-page.template.md` (one card per
  tool: interface, invocation, code location, tests) and a `tools/index.md`
  registry in the docs skeleton. Reached via the generic `artifacts:` edge — no
  `graph-lint.py` change needed; `tools` added to the Tier-3 list in `_schema.md`.
- **Seed-level `tool-corpus/`** mirroring `library-corpus/`: project-agnostic,
  durable tools promoted via `harvest` under the existing agnosticism + durability
  gates, with a withdraw contract for the next plant.

### Updated

- `templates/prompts/handback-payload.md` gains a `tools_built:` line feeding
  `toolcraft`.
- `agents/09-docs-librarian.md` owns `docs/graph/tools/`, gains a routing trigger
  ("catalog a reusable tool the work produced") and a tool-catalog audit.
- Echoes in `agents/02-implementer.md` (reuse before rebuild; catalog durable
  tools), `agents/06-reliability.md` (scripted bring-up steps that recur are
  tools), and the design-time decision gate in `protocols/grill.md`.
- `protocols/harvest.md` surveys and promotes the plant's `docs/graph/tools/`
  into `tool-corpus/`.
- `manifest.json`: registered the protocol, the template, a new principle line,
  the librarian and harvest role lines; version bump to 4.4.0.
- Golden routing rows added to `agents/_routes.golden.tsv` and
  `tests/agent_router/routes.golden.tsv`.
- Fixed a pre-existing drift: `agents/00-orchestrator.md` said it enforced "the
  six rules" and omitted canonize; it now names all eight in dependency order.

## 4.3.0 — Renamed to CYPRESS (2026-07-14)

The project is renamed to **CYPRESS — the Contextual Yield Protocol for Routed
Expert Seed Systems**. The name is a backronym: the seed still grows and routes
expert teams over a project's knowledge graph exactly as before; only the
branding changes. No behavior, protocol, or contract is affected.

- Prose branding "Expert Seed System" → "CYPRESS" across the kernel, install
  prompts, integration configs, skills, and agent descriptions.
- The seed directory and its path slug `expert-seed-system/` → `cypress/`,
  updated in the `manifest.json` name, integration READMEs, `agent-lint.py`
  banners, the routing/delegation plan, and the agent-lint test paths.
- `manifest.json` gains a `fullName` field and a version bump to 4.3.0.
- Historical changelog entries below are left intact — they record the names
  releases carried at the time.
- The `seed-installer` routing trigger keyword "install the expert seed system
  …" is retained: the backronym still contains "Expert Seed Systems," so the
  phrase remains a valid, test-golden matcher.

## 4.2.0 — The reverse loop: canonize + harvest (2026-07-14)

Closes the lifecycle so the seed compounds. Two new protocols plus a seventh
kernel rule turn a one-way seed→plant flow into a loop where every task feeds
the plant's graph and every mature plant feeds the seed.

### New: the `canonize` rule (kernel §3.7) and protocol

- `protocols/canonize.md` — doctrine that a task is **not complete** until the
  librarian has persisted its knowledge of interest (new/changed facts, sharp
  edges, corrected assumptions, provenance, failed `load_when:` triggers) into
  `docs/graph/`, or explicitly recorded there was none. Runs before `deliver`.
  Added as kernel rule §3.7 ("The seven rules") with a matching §4 boundary, so
  it is doctrine in the seed and in every plant grown from it.

### New: the `harvest` protocol — the inverse of `grow`

- `protocols/harvest.md` — once a plant is mature, fold its **project-agnostic**
  lessons (tooling fixes with generalized tests, sharpened skill rules, protocol
  gaps, new experts, template improvements, generalized prevention rules) back
  into the seed, gated by a hard **agnosticism** test: a lesson lands only if it
  helps an arbitrary next project, generalized until no plant name/domain/stack
  remains. Harvest is **user-triggered only — never automatic** (no schedule, no
  hook, no tail-end step); the system may at most *propose* a harvest and stop.
  It **proposes for human ratification** and never silently mutates the seed —
  nothing lands until the user is satisfied with the growth.
- **Library & language documentation corpus.** Harvest also folds the plant's
  version-pinned library/language wiki pages into a seed-side corpus
  (`library-corpus/<ecosystem>/<library>@<version>.md`). `ingest-library`
  withdraws from it first — reusing/refreshing a current page instead of
  re-downloading and re-authoring — so the next plant pays only for the delta.
- Standalone portable entry `HARVEST_PROMPT.md` runs the harvest against any
  project grown from the seed and emits a reviewable seed-improvement proposal.

### New: growth-specialized agents (the seed's growth DNA)

Growth used to spawn generic scouts. Three purpose-built experts now guide it,
authored from `templates/agent.template.md` and validated by `agent-lint`
(delegation graph valid; each routes HIGH from its triggers):

- `agents/growth-orchestrator.md` — Opus delegator (depth 2) that conducts
  grow/adopt/from-scratch: detect project shape, dispatch scouts by real
  boundary, sequence authoring from the evidence ledgers, gate on knowledge
  validation. Added to the orchestrator's `delegates_to`.
- `agents/growth-scout.md` — Sonnet read-only leaf; the per-boundary
  executable-evidence gatherer (internal-source analog of `research-scout`) that
  returns claims tied to paths/symbols for the authors.
- `agents/seed-installer.md` — Opus leaf; additive seed/adapter install that
  preserves target-owned files and verifies the host tool loads the kernel.

Registered in `manifest.json` and the kernel §1 roster; golden routing rows added
to `agents/_routes.golden.tsv`.

## 4.1.0 — Mechanical agent-router and bounded delegation (2026-07-13)

Mechanizes the *expensive* routing decision (which expert does the work) the way
the knowledge router already mechanized the cheap one (which docs to read), and
replaces the flat-by-tool-grant topology with a small, depth-capped set of
delegators. Decisions recorded as `docs/decisions/adr-0001..0003`; plan-of-record
at `docs/plans/agent-routing-and-delegation.md`. Reviewer verdict SHIP-WITH-MINORS
(1 Major + Minors, all fixed).

### New: the mechanical agent-router (`agent-lint.py`)

- `integrations/claude-code/agent-lint.py` (installed to `.claude/agent-lint.py`)
  — the specialist-selection analog of `graph-lint.py --plan`. `--route "<task>"`
  ranks specialists by an IDF-weighted match against each agent's new
  `routing_triggers` frontmatter and prints a confidence band
  (HIGH/MEDIUM/LOW/NONE) to cite in the delegation brief. `--lint` validates the
  routing/delegation frontmatter (the P0/P1 gate); `--eval` runs the golden
  routing set and asserts top-1 accuracy + novel-stack LOW/NONE.
- `agents/_routes.golden.tsv` (installed to `.claude/agents/`) — the golden
  routing set backing `--eval` (100% top-1, 33/33 at ship).
- `install.sh` now copies both the router and its golden set into a claude-code
  install (fixing a Major where the installer shipped the router dead).

### New: routing + delegation frontmatter on all 13 agents

- Added `routing_triggers` (the agent analog of a node's `load_when:`) and
  `can_delegate` to every agent. `agent-lint.py --lint` enforces
  `can_delegate == (Task ∈ tools)` so a config field can never imply a capability
  the harness doesn't grant.
- **Bounded delegation:** 5 coordinators carry a depth-capped `Task`
  (orchestrator 3; multi-agent-architect 2; architect/reviewer/docs-librarian 1)
  with `delegates_to` allowlists under a strictly-decreasing-depth invariant; the
  8 leaf workers stay Task-less (the one hard recursion cap). Reconciled the prose
  that said "delegate to peer X" without a tool to back it.

### New: handback payload + deliver-time attribution

- `templates/prompts/handback-payload.md` — the standard HANDBACK block every
  specialist ends its turn with; the reliable carrier across the subagent
  boundary (where hooks do not reach).
- `.protocols/deliver.md` gains a fail-closed `produced_by` routing-attribution
  assertion (missing attribution → BLOCK). The optional top-session `Stop` hook
  is deliberately left unwired (green-lie discipline) — a deferred warn→block
  follow-up.
- The three delegation brief templates now require `--route` evidence and a
  handback payload.

## 4.0.0 — Tool-neutral growth and one unified knowledge graph (2026-07-12)

- Adds `INSTALL_PROMPT.md` as the primary install-and-grow interface and
  installs it into targets as `EXPERT_SEED_INSTALL_PROMPT.md`.
- Adds canonical `grow`; reduces `/initialize` to a coding-tool adapter.
- Makes user chat a strict orchestration/planning plane: it always spawns
  clean-context workers, routes read-only scouting to Sonnet-class models,
  and routes all authoring, code, deep analysis, review, and validation to
  Opus-class models. Persona simulation is no longer an accepted fallback.
- Applies the executable graph router inside every spawned session. Worker
  returns must include the exact `--plan` command/output, loaded closure,
  deliberate skips, and widening; pre-node bootstrap probes fail visibly.
- Unifies progressive discovery, fact-owning graph nodes, provenance, and
  LLM-wiki depth beneath `docs/graph/`; all detailed leaves connect through
  `artifacts:` or `libraries:` edges.
- Refactors installation to add missing unified-graph scaffold/leaves without
  overwriting target-owned graph files. No legacy knowledge trees are created.
- Refactors existing-project growth into source-first Scout/Librarian passes;
  centralized prose is evidence only, never a trust root.
- Adds regression coverage for installed graph shape, legacy paths,
  orchestration/model policy, additive preservation, artifact edge resolution,
  every supported adapter, frontmatter, and generated-view drift.

## 3.1.0 — Delegation doctrine: the session orchestrates, experts do the work

Codifies a single operating rule the deployment kept re-learning: the
host chat session never does the work with its own hands. It plans,
routes, verifies, and talks to the user; every piece of doing —
investigating a subsystem, authoring a spec, test, code, or doc — is
delegated to a clean-context expert subagent. Investigation routes to
sonnet-class experts; authoring and judgment-heavy design route to
opus-class experts. If no expert matches, the session builds one first
— the library of experts compounds.

### New: the delegation doctrine in the kernel

- Kernel §0 (Operating identity): the host session **is** the
  orchestrator and only the orchestrator; its "unit of work" is now a
  *delegated, verified* change, not one it authored itself. Carve-outs:
  FIRST-MOVE routing, one-line/trivial edits, answering from
  already-loaded context.
- Kernel §1 (The team): adds the **model-class routing rule** (sonnet →
  read-only investigation; opus → authoring and judgment-heavy design)
  and generalizes the stack-expert-on-demand pattern to **all** missing
  experts — author one from the new template first, then delegate.
- Kernel §4 (Boundaries): adds "You do not do the work in the main
  session" and "You do not delegate without the graph discipline in the
  brief" (the route-hook does not reach subagents, so the brief is the
  only enforcement).
- Kernel §5 points at `templates/agent.template.md`.

### New: agent-authoring template

- `templates/agent.template.md` — authors a new specialist/expert: the
  exact four-key frontmatter (`name`, `description`, `tools`, `model`),
  per-key guidance (model: sonnet for investigation-only, opus for
  anything that authors), and the house body shape (identity paragraph,
  when-to-invoke, graph-discipline load-first block, discipline
  sections, what-you-do-not-do). Referenced from kernel §5 and the
  orchestrator.

### Updated: orchestrator delegation mechanics

- `agents/00-orchestrator.md` — "Specialist routing" now delegates in a
  **clean context**, routes by **model class**, and codifies
  **create-missing-expert-first**. The delegation-brief section replaces
  the vague "match the model to the work" line with the sonnet/opus tier
  rule and makes the brief **mandatory**: it must carry the model class,
  the deliverable, the **graph discipline stated verbatim** (because no
  hook reaches subagents), the contract, and the gates + where to record.
  "What you do not do" tightened accordingly; a routing example for the
  no-expert-fits case added.

### Changed: model tiers aligned to the doctrine

- Agents that author flip to `model: opus`: `agents/02-implementer.md`,
  `agents/04-tester.md`, `agents/09-docs-librarian.md`. Investigation-only
  `agents/10-research-scout.md` stays `sonnet`; `agents/03-reviewer.md`
  stays `opus` (judgment). (Stack experts are domain-generated under the
  host tool's agent dir, not in `expert-seed-system/agents/`; align them
  the same way when regenerated — opus for the authoring ones.)

### Updated: delegation-brief templates

- `templates/prompts/investigation-brief.md` (sonnet),
  `node-authoring-brief.md` (opus), and
  `clean-context-validation-brief.md` (opus) each now state their target
  model class and embed the progressive-discovery / graph instruction
  verbatim, since the route-hook does not fire for subagents.

## 3.0.0 — Progressive-discovery knowledge graph + holistic editing

Backport of lessons from a large multi-repo deployment, generalized.
The seed now scales from a single repo to a program of several without
privileging either, and treats the project's knowledge as a routed,
deduplicated graph rather than a flat docs tree.

### New: the knowledge graph (source of truth for structure & capability)

- `skills/knowledge-graph/SKILL.md` — build/maintain tiered nodes under
  `docs/graph/`; **one home per fact**; honest per-node budgets;
  cite-don't-fabricate. The library wiki becomes the graph's **leaf
  tier**, not a separate system.
- `skills/context-router/SKILL.md` — resolve the *minimal* node set a
  task needs (entry nodes + required closure), **declare what you loaded
  and deliberately skipped**, and never bulk-read a subsystem to
  orient. Includes the "`--plan` is a heuristic, not an oracle" caveat.
- `templates/knowledge-graph/` — `_schema.md` (node contract),
  `graph-lint.py` (a dependency-free enforcer: unique fact-keys,
  resolvable/acyclic edges, reachability, no version-pin leakage, token
  budgets; with an IDF-weighted `--plan` router dry-run), `index.md`
  (router), `node.template.md`. The installer scaffolds these into
  `docs/graph/`.
- Kernel §3.2 (was the "wiki rule") generalized to the **knowledge
  rule**: load minimally and declare it; one home per fact; read the
  graph ahead of memory.

### New: holistic editing (integrate, don't bolt on)

- `skills/holistic-editing/SKILL.md` — the unit of work is the whole
  file; no appended functions, `_v2` wrappers, or special-case branches
  around logic that should itself change; delete and consolidate;
  additive-only diffs are a red flag. Explicitly **exempts append-only
  artifacts** (grill.md history, ADRs, changelogs).
- Reconciled the "smallest change" framing in `core/operating-principles.md`,
  `protocols/test-first.md`, and `agents/02-implementer.md`: "minimum"
  governs *new behavior*, integrated — REFACTOR is mandatory when you
  touched existing code. `agents/03-reviewer.md` gains an
  integration-coherence checklist.

### New: characterization-first, honest gates, knowledge validation

- `protocols/test-first.md` — on untested existing code, the first move
  is a **characterization test** that pins current behavior before any
  change.
- `protocols/verify.md` — a gate that runs but asserts nothing is a
  **green lie**; don't add a CI gate in the same increment as the first
  thing it checks. Adds a graph-lint gate.
- `skills/validate-knowledge/SKILL.md` — prove the graph works with
  clean-context test agents (known-answer + adversarial false-premise
  questions) and enforcement tests (plant a violation, confirm the catch).

### New: roster and delegation

- `agents/11-pentest.md` — hands-on authorized penetration testing with
  an explicit scope gate and a reproduce → fix → re-verify loop.
- `agents/07-data-ml.md` broadened to own **synthetic/example data**,
  with a hard **no-production-data** rule (also kernel §4, a genuine
  gap before).
- `agents/06-reliability.md` sharpened to own **bring-up from scratch**,
  not only documenting an existing pipeline.
- `agents/00-orchestrator.md` gains a delegation-brief method
  (deliverable, context to load, contract, "facts only / cite paths /
  say not-found", capable-model authoring) and the
  **stack-expert-from-detected-stack** pattern; `templates/prompts/`
  ships parameterized delegation briefs.
- `agents/09-docs-librarian.md` now owns the graph and enforces the
  dedup rule + graph lint.

### New: enforced progressive discovery via cross-tool Agent Hooks

- **`route-hook.py`** + a `UserPromptSubmit` hook — on every prompt,
  runs the graph router and *injects* the route-first mandate plus the
  suggested node set as `hookSpecificOutput.additionalContext`.
  Deterministic enforcement, independent of how well the model follows
  prose. **It works in both Claude Code and VS Code Copilot (Agent
  Hooks, Preview):** both read `.claude/settings.json` hooks and both
  accept the JSON `additionalContext` output. The hook emits JSON
  (plain text is not injected by Copilot) and uses a relative command
  path (not the Claude-only `$CLAUDE_PROJECT_DIR`) so it resolves in
  both. The linter is located by walking up, so one script works at any
  install depth.
- The claude-code install drops it to `.claude/`; a Copilot-only install
  drops `.github/hooks/route.json` + `route-hook.py` (VS Code's native
  location), guarded so it never coexists with the `.claude/` hook and
  fire twice.
- Both kernels open with a blunt, tool-free **"FIRST MOVE"** banner
  (open the router, load 2–3 nodes, declare skips) so even with hooks
  off, the route-first instruction is the first thing the model reads.
- `integrations/github-copilot/README.md` documents enabling Agent
  Hooks and the weak-model reality (the hook guarantees the context is
  present; a capable model and a fresh, un-stuffed chat still help).

### New: multi-tool drift gate & scale-agnostic adoption

- `install.sh --check` verifies the generated Copilot `.github/` views
  are in sync (CI drift gate); generated files carry a "do not edit"
  banner.
- `initialize`/`from-scratch`/`adopt-existing` reworded to handle **one
  repo or a program of several**, with the graph as the central
  adoption artifact — validated before finishing.

## 2.1.0 — `initialize` universal entry protocol

### New: `initialize` protocol

`protocols/initialize.md` is the new universal entry point. It
detects whether a project is new (empty repo) or existing (code
already present) and dispatches accordingly:

- New → `from-scratch` protocol (existing, unchanged).
- Existing → new `adopt-existing` skill.

Initialize is the only protocol that can be safely run blind in any
repo: it is read-only during detection and asks for explicit user
confirmation before any write. The orchestrator's decision tree
puts initialize at the top, so it runs first in any project where
no `docs/graph/plans/grill.md` exists yet.

### New: `adopt-existing` skill

`skills/adopt-existing/SKILL.md` adopts an existing codebase
additively and safely:

- Reads the project (ecosystem detection, test/lint/CI signals,
  dependency inventory, docs state, competing AI configs).
- Writes ONLY the additive seed artifacts that are missing:
  `docs/graph/plans/grill.md` (§1 populated from discovery, §9 seeded
  with the adoption backfill plan), `docs/graph/runbooks/verification.md`
  (gate commands lifted from CI / manifests), `docs/graph/libraries/index.md`
  (every direct dependency listed with status `pending wikification`),
  `docs/graph/sources/index.md`.
- Optionally drafts `docs/graph/product/requirements.md` from README
  clues, clearly marked DRAFT.
- Never overwrites existing files.
- Never fabricates specs for code it doesn't understand.
- Wikifies lazily — dependencies are listed but only wikified
  when the next change touches them.
- Never modifies code, tests, CI, or competing AI configs.
- Documents pre-existing test failures in grill.md §12 without
  fixing them in the adoption session.

### New: slash command

Both `/initialize` slash commands ship for Claude Code and
opencode (`integrations/{claude-code,opencode}/commands/initialize.md`).
The installer auto-generates the Copilot prompt-file equivalent
(`.github/prompts/initialize.prompt.md`).

### New: Codex skill registration

`integrations/codex/config.toml.example` now registers the
`adopt-existing` skill alongside the eight existing ones.

### Updated: orchestrator routing

`agents/00-orchestrator.md` decision tree now has `initialize`
as the first node — "Has this project been initialized?" — before
the "is the project new?" branch.

### Updated: kernel pointers

`core/AGENTS.md` §2 (protocols table) and §5 (entry points) both
point at `initialize` as the universal first step.

### Updated: installer post-install message

`install.sh` now prints a clear "next step: run /initialize"
message after a successful install.

### Files added (4)

- `protocols/initialize.md`
- `skills/adopt-existing/SKILL.md`
- `integrations/claude-code/commands/initialize.md`
- `integrations/opencode/commands/initialize.md`

## 2.0.0 — Expert Seed System

Full redesign of the upstream `general_expert_prompts` archive into a
multi-agent seed system with turnkey integrations.

### New: spec-driven and test-driven foundations

- `protocols/specify.md` + `skills/spec-author/SKILL.md` — executable
  specs under `docs/graph/specs/SPEC-NNNN-*.md` with stable section
  numbers, three-way sign-off (product, architect, tester), and a
  testability review gate.
- `protocols/test-first.md` + `skills/test-first/SKILL.md` —
  RED-GREEN-REFACTOR-COMMIT discipline. Bug fixes start with a
  regression test. Tests name spec contracts.
- `templates/spec.template.md` — the executable-spec template.
- `agents/01-architect.md`, `agents/04-tester.md`, `agents/08-product.md`
  rewritten to be co-authors of every spec (sections §4/§6/§7, §10,
  §3/§9 respectively).

### New: multi-agent team

11 specialist agents, each with universal frontmatter:
- `orchestrator`, `architect`, `implementer`, `reviewer`, `tester`
- `security`, `reliability`, `data-ml`, `product`
- `docs-librarian`, `research-scout`

The orchestrator owns the decision tree (from-scratch / brainstorm /
specify / grill / test-first / question / trivial-shortcut).

### New: LLM-wiki for libraries

- `protocols/ingest-library.md` + `skills/library-wiki/SKILL.md` +
  `skills/research-and-ingest/SKILL.md` — `docs/graph/libraries/<name>.md`
  is the project-local source of truth for every dependency,
  version-pinned, with smoke-test validation.
- `templates/library-page.template.md` — wiki page structure.
- Native support for documentation MCP servers (Context7, DeepWiki)
  for fetching upstream content.

### New: named protocols

8 protocols, each with YAML frontmatter so they trigger as skills /
commands in host tools:
- `from-scratch` (9-phase project bootstrap)
- `brainstorm`, `specify`, `grill`, `test-first`,
  `ingest-library`, `verify`, `deliver`.

### New: per-tool integrations

- `integrations/claude-code/` — `.claude/` overlay, `settings.json`,
  slash commands.
- `integrations/opencode/` — `.opencode/` overlay, `opencode.json`,
  slash commands.
- `integrations/codex/` — `.codex/` overlay, `config.toml.example`
  with all skills registered.
- `integrations/github-copilot/` — `.github/` overlay with
  transformed frontmatter (Copilot conventions differ from the
  universal ones).
- `install.sh` — universal installer; symlinks by default, transforms
  for Copilot, prints Codex config snippet with resolved paths.

### New: populated docs skeleton

`templates/docs/` ships a complete starter docs tree (README,
specs/, libraries/, sources/, plans/, decisions/, runbooks/,
product/, etc.) that the installer drops into projects without an
existing `docs/`.

### Progressive disclosure applied throughout

Following Anthropic's SKILL.md format:
- Every agent, protocol, and skill has tight `name` + pushy
  `description` frontmatter (~100 words).
- Bodies are under 500 lines; longer reference material is
  bundled.
- Templates carry self-describing HTML-comment headers.

### Supersedes

- `general_expert_prompts/prompts/00-master-general-expert-programmer.md`
  → distributed across `core/AGENTS.md`, `agents/00-orchestrator.md`,
  `protocols/from-scratch.md`, `protocols/grill.md`.
- `general_expert_prompts/prompts/01-llm-vlm-systems-architect.md`
  → `agents/07-data-ml.md` (eval), `agents/01-architect.md` (AI
  boundary), `templates/prompt-contract.template.md`.
- `general_expert_prompts/prompts/02-security-privacy-...md`
  → `agents/05-security.md` + `templates/threat-model.template.md`.
- `general_expert_prompts/prompts/03-reliability-...md`
  → `agents/06-reliability.md`.
- `general_expert_prompts/prompts/04-data-ml-...md`
  → `agents/07-data-ml.md` + `templates/data-contract.template.md`.
- `general_expert_prompts/prompts/05-product-...md`
  → `agents/08-product.md`.
- `general_expert_prompts/prompts/06-documentation-...md`
  → `agents/09-docs-librarian.md` + `agents/10-research-scout.md`.
- `general_expert_prompts/templates/grill.template.md`
  → `templates/grill.template.md` (kept stable; section numbers
  match for tooling compatibility).
- `general_expert_prompts/docs-blueprints/docs-folder-blueprint.md`
  → `templates/docs/` (now populated, not just described).
- `general_expert_prompts/skill-synthesis/generalized-skill-patterns.md`
  → absorbed into `core/operating-principles.md` and the eight
  SKILL.md files.

## 1.0.0 — general_expert_prompts

Original archive: language-agnostic expert prompts as seed prompts.
