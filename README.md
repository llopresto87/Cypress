<div align="center">

<img src="docs/assets/logo/cypress.svg" alt="The CYPRESS logo: a light green A-shaped tree mark on a dark rounded square." width="96" height="96">

# CYPRESS

**A written method for the AI coding tool you already use: routed project notes, a specification before code and clean-context specialists, installed as plain files in your repository.**

[![changed-files gate](https://img.shields.io/github/actions/workflow/status/llopresto87/Cypress/gate.yml?branch=main&event=push&label=changed-files%20gate)](https://github.com/llopresto87/Cypress/actions/workflows/gate.yml)
[![desktop app build](https://img.shields.io/github/actions/workflow/status/llopresto87/Cypress/workspace-native.yml?branch=main&label=desktop%20app%20build)](https://github.com/llopresto87/Cypress/actions/workflows/workspace-native.yml)
[![release](https://img.shields.io/github/v/release/llopresto87/Cypress)](https://github.com/llopresto87/Cypress/releases/latest)
[![license: MIT, with exceptions](https://img.shields.io/badge/license-MIT%20(with%20exceptions)-blue)](#license)

[What it is](#what-cypress-is) · [Try it](#try-it) · [After install](#working-in-a-project-once-it-has-grown) · [How the parts fit](#how-the-parts-fit) · [Workspace app](#the-workspace-desktop-app) · [Cost](#what-it-costs) · [Limits](#what-it-does-not-do)

</div>

## What CYPRESS is

CYPRESS is an installer for the AI coding [tool](DOCUMENTATION.md#term-tool) you already use. It copies three kinds of file into the repository: instruction files, the method itself in Markdown, and about twenty Python scripts that need only the standard library of Python 3.14 or newer. It is not a library your code imports, not a service and not a model. This repository is the [seed](DOCUMENTATION.md#term-seed); a project that has CYPRESS installed is a [plant](DOCUMENTATION.md#term-plant).

Installing only places those files. The work starts when you paste one prompt into a session of your tool: that session reads your repository and builds its [knowledge graph](DOCUMENTATION.md#term-knowledge-graph), short linked notes about your project that later sessions open a few at a time instead of rereading the code.

From then on the method in those files asks each session to:

- size its process to the task's risk, so a typo fix does not carry a feature's ceremony;
- write a [specification](DOCUMENTATION.md#term-specification) before the code;
- back each change with evidence that would show it wrong (a failing test first only where a test is owed);
- hand steps that need a clean context to separate [agents](DOCUMENTATION.md#term-agent); the glossary's [skill](DOCUMENTATION.md#term-skill) entry says how an agent differs from a skill.

Most of this is a request to the model, and only part of it is checked by a tool: [What it does not do](#what-it-does-not-do) says which part is which. The aim is sessions that read less, follow the same order of work each time and leave a written trail; [what it costs](#what-it-costs) says what has been measured and what has not.

## The first move

Every session of a supported tool starts by reading one short instruction file. In a project with CYPRESS installed that file is `CLAUDE.md`, with `AGENTS.md` linked to it, and it opens like this (copied from the first-move block of [`core/AGENTS.md`](core/AGENTS.md)):

> **FIRST MOVE — before reading code or writing anything**
> Route the task line: take the router suggestion the host injected, or run `python3 docs/graph/graph-lint.py --plan "<task>"`.
> 1. Read only the LOAD nodes (`requires:` closure included): `python3 docs/graph/graph-lint.py --show <id>...`.
> 2. Say which nodes you loaded and which you skipped.
> 3. Act on any `!` notice; an empty plan's notice names the next step.

The router is a small script that the installer places in your project. It reads the headers of the project's own notes and prints the few a task needs, so a session spends its context on those notes and skips the rest. A node, in the quote above, is one of those notes.

Run on one grown project (an example, since the set of notes it picks depends on the project's own notes) with `python3 docs/graph/graph-lint.py --plan "fix the crash when the configuration file is missing"`, it prints this (the project's name and path are removed, and the long list of skipped peers is cut to one line). The first line echoes the project's declared settings:

```text
plant: environment_class=ephemeral-test commit_attribution="Assisted-by: LLM" deliverable_language=en comment_language=en
LOAD 3 ~11474t
method.release-posture docs/graph/method/release-posture.md | release posture — promoting the attested artifact, rehearsed reversal, one governing lockfile, irreversible steps land last
protocol.verify docs/graph/protocols/verify.md | risk-proportional gates that pass, and mean something, before merge
skill.holistic-editing docs/graph/skills/holistic-editing.md | every change is an integration into the whole file, never a bolted-on patch
skip (cross only if the task needs it):
 peer of protocol.verify: protocol.canonize=docs/graph/protocols/canonize.md protocol.deliver=docs/graph/protocols/deliver.md ...
```

`LOAD` lists the notes to read, with their estimated size in tokens, and the skipped peers stay available if the task needs them. The router matches on keywords, so it can choose a note you would not have (a release note for a crash fix, here), which is why the session has to report what it loaded and what it skipped. The same file then asks the session to size its process to the task, out loud, before it acts:

| Tier | The task is | What happens |
|---|---|---|
| T0 | a question; nothing changes | read the few notes it needs and answer with citations |
| T1 | a trivial edit with no behavior, contract or specification surface | the session edits and runs one focused check |
| T2 | a contained change | a minimal set of workers, or a direct edit for a mechanical change, with evidence for the change and a recorded reason |
| T3 | anything beyond that: architecture, contracts, dependencies, ambiguity | the full funnel, with every piece of doing handed to a clean-context specialist |

When in doubt the session classifies up. Nothing refuses a task classified too low: the choice is the session's, and its delivery states the tier.

## Who it is for and not for

It is for developers who work in a code repository through a coding [harness](DOCUMENTATION.md#term-harness) the installer supports: Claude Code, Prime Agent, opencode, Codex or GitHub Copilot. Support is not the same on each: Claude Code, opencode (OpenCode 2) and Prime Agent are first-class, and Codex and GitHub Copilot are deprecated, installed only when you name them and given no new features. The [host capability matrix's support table](documentation/host-capability-matrix.md#support-tiers-adr-0009) and the host support decision records ([tiers](docs/decisions/adr-0009-host-support-tiers.md), [opencode](docs/decisions/adr-0033-opencode-first-class-on-opencode-2.md)) say what each level means.

The method assumes no language, framework or stack. The reference [corpora](DOCUMENTATION.md#term-corpus) that ship with it are narrower: the library notes lean toward Java, with .NET, Node.js and Python the next largest sets, and the legal citations cover one national jurisdiction. Both are placed in your project only when you ask: the library notes page by page, from a list the installer proposes, and the legal citations whole. The [corpora reference](documentation/corpora-and-integrations-reference.md) has the breakdown.

It is not for someone who does not use an AI coding [tool](DOCUMENTATION.md#term-tool), because nothing in the install acts until a session in that tool reads it.

## Try it

You need bash, git and Python 3.14 or newer (check with `python3 --version`). With no Python at that version on `PATH`, the installer stops before it writes anything: install 3.14 or newer from python.org or your package manager, then run it again.

Put your repository's path in place of `/path/to/your/project`. Use `opencode`, `prime-agent` or `all` in place of `claude-code` for the other supported tools.

```sh
git clone https://github.com/llopresto87/Cypress
./Cypress/install.sh claude-code --project-dir /path/to/your/project
```

1. The clone takes whatever the default branch holds, not a tagged release; add `--branch <tag>` to the clone for one.
2. The install only places files. Before the end it may ask you to decide `--legal-corpus yes|no` and a jurisdiction, which the install notes say to settle before growth. Its closing message reads `done. FILES ARE PLACED — the project is NOT grown yet.` and names `EXPERT_SEED_INSTALL_PROMPT.md` in your project, a copy of the prompt in step 3. To check the placement, run `python3 docs/graph/graph-lint.py --plan "fix a typo in the README"` from the project root: before growth it prints the plant line and `LOAD 0`.
3. Open a session of your tool rooted at the project and paste the contents of [`INSTALL_PROMPT.md`](INSTALL_PROMPT.md) from the clone into it. The project also gets `EXPERT_SEED_INSTALL_PROMPT.md`, a copy of the same prompt for a later session. The prompt starts the one-time [growth](DOCUMENTATION.md#term-growth) pass, which reads your repository and builds its graph.
4. The session ends with a delivery message in the chat that lists what it grew, and your project then has `.cypress/coverage.json`. Growth commits a checkpoint after each phase, so if a session stops early, `git log` shows how far it got.

On a first install, a harness may need a fresh session before it can start the agents that were just placed; the [delegation notes](core/method/delegation-bounds.md) record when, under `delegation.harness-registration`. To undo an install, see [uninstalling in the install guide](INSTALL.md#uninstalling).

## What installing does to your repository

An install for Claude Code writes the files below into your project. If one of them is already there and differs, your version is kept beside it as a timestamped copy before the new one replaces it, and nothing is merged.

- the [kernel](DOCUMENTATION.md#term-kernel), a short instruction file the harness reads at the start of every session: `CLAUDE.md` at the project root, with `AGENTS.md` beside it as a symlink to it (a copy where symlinks are unavailable); on the other harnesses, or where your project already has a plain `AGENTS.md` and no `CLAUDE.md`, `AGENTS.md` holds the kernel and `CLAUDE.md` is the symlink; with `--kernel-mode compose`, a team's own `AGENTS.md` stays as it is and `CLAUDE.md` imports it ahead of the kernel ([install guide](INSTALL.md#an-instruction-hub-your-team-already-keeps));
- the harness directory `.claude/`, holding the agent definitions, the [skills](DOCUMENTATION.md#term-skill), slash commands, hook scripts and settings;
- `docs/graph/`, where the knowledge graph lives: the method's own notes, and a skeleton that the first session fills in from your code, including `docs/graph/models.md`, where you name the model each host runs for each kind of work;
- the install stamp `.cypress/seed.json`, which records the version and options of the install and keeps any key the installer does not own, and beside it `.cypress/recreated-nodes.txt`, which lists the method's notes this install had to put back because they were missing;
- `EXPERT_SEED_INSTALL_PROMPT.md`, a local copy of the entry prompt for later sessions;
- the [source index](documentation/source-index.md) cache under `.cypress/source-index/`, which the install's last step builds from your code. Git ignores it through a `.gitignore` inside it. The install then prints a short report of what the index found and what you still need to set up, with the fix for each item.

Other harnesses get their own directory in place of `.claude/`, such as `.opencode/` or `.prime/agent/`, and the [install guide](INSTALL.md) lists each one.

A file that already matches is left alone. The install stamp `.cypress/seed.json` and the list beside it are replaced without a copy ([backup before replace](DOCUMENTATION.md#enf-backup-before-replace)). Files under `docs/graph/` that belong to your project, such as the graph's index, are only added where missing ([project files kept](DOCUMENTATION.md#enf-plant-files-kept)), with one exception: the installer rewrites the `plant:` entry of `docs/graph/index.md` in place, also without a copy. It adds the entry if it is absent and writes each value you pass on the command line into a line still left as a placeholder, keeping any value already declared.

The install does not touch your application source, `.gitignore`, git history or CI.

## What the method gives you

### A project memory that is routed, not reread

Without a memory, each session reads source from scratch and the documentation drifts from the code. CYPRESS keeps short linked notes under `docs/graph/`, each owning a fact by name, and the router loads only the notes a task needs. A script, `graph-lint.py`, checks that each fact has one owner and that links resolve. Facts about your code can still go stale. On Claude Code, a hook compares the recorded code state with the current one when a session starts, and the session trusts the code where they differ. Nothing proves that a note is true.

### Growth you can audit

The first session reads your repository and builds the graph, and the question is whether it did the work or only reported that it did. Growth records what it covered in `.cypress/coverage.json`, one row per collection, agent and inventory item, each marked covered with evidence paths, absent with the paths searched, or unknown with a named blocker. `tools/growth-audit.py` in the seed (run as `python3 <seed>/tools/growth-audit.py <plant> <seed>`) then names the gaps: a missing file, a note that is still a template, a cited evidence path that does not exist. A passing audit proves that the artifacts exist and are not scaffolds. It does not prove that a scout read the source, and an unknown row passes only when the project's changelog names that row; unnamed, it fails as silent.

### Evidence decides what gets tested

A specification's contracts each declare how they are checked, so a test exists where one can catch something and nowhere else. A contract already covered by an existing check needs no new test. When a new test is owed it is written failing first, for the right reason. `worth-check.py` refuses a test whose only assertions read back a value that the same change adds, once the project's test layout is configured. Whether the evidence is real stays a reviewer's judgment.

### Clean-context workers with a record

For T2 and T3 work, each piece of doing goes to a specialist in a fresh context (`product`, `architect`, `tester`, `implementer`, `reviewer`, `security`, `docs-librarian` and others; the [agents reference](documentation/agents-reference.md) lists them all), so one worker's reading does not crowd out the next. Each brief is composed by `docs/graph/brief.py`, which embeds the session discipline and the handback contract and logs the spawn to `docs/graph/plans/spawns.jsonl`. On Claude Code, a hook refuses to send new work to a worker that has been idle past its prompt-cache lifetime unless its first line starts `continuation:`. The roster is a hint for routing: `agent-lint.py --route` ranks specialists by keyword and says itself that it is not an oracle, and on the bare roster it returned low confidence for two ordinary tasks.

## Working in a project once it has grown

After the first growth, ordinary work follows the tier. Each backticked verb below is a protocol or skill file that the installer places in `docs/graph/protocols/` or `docs/graph/skills/`; the session loads the one the task needs. A session follows them by its own judgment, so read the steps as the intended sequence, not as a recording.

### A small fix: the invoice total crashes when the discount is null

The session classifies it T2 on the contained lane, the cheap path for a change that touches one surface, adds no dependency, can be reversed, has no specification over it and whose intent fits a decision note. Any doubt in any of those five makes it T3.

1. The session adds a line for the task to `docs/graph/plans/grill.md`, the plan of record that the `grill` protocol keeps.
2. A failing reproduction comes first. On this lane the reproduction is the evidence, and a written test is added only where the evidence rule owes one; the defect is still seen failing before the fix.
3. The `implementer` fixes it and the `reviewer` audits the diff. Checks are sized to the blast radius of the change.
4. At close-out, five probes ask whether the knowledge graph needs work. When they all clear, no `docs-librarian` specialist is started: the session writes one line to `docs/graph/changelog.md` (defect, cause, fix, test or run) and records the new code state.
5. The delivery names the tier and the lane.

### A new behavior: export the monthly report as CSV

This is T3, because it adds behavior and touches a contract.

1. The router names the notes to load, and the session reports which it loaded and which it skipped.
2. If the request is vague, `brainstorm` narrows it to a problem statement and a first slice.
3. `specify` produces `docs/graph/specs/SPEC-NNNN-<slug>.md`. The `product` specialist writes the behavior and acceptance, the `architect` writes the contracts as Given/When/Then, and each contract names how it will be checked: a test, a run, a review or an existing check.
4. `grill`, the planning protocol, extends `docs/graph/plans/grill.md` with increments mapped to those contracts. A new dependency, such as a CSV library, first goes through `ingest-library`, which writes a page in `docs/graph/libraries/`.
5. `test-first` runs per increment. The `tester` writes a failing test only where the specification's evidence row justifies a new one, because the default is no new test. The `implementer` makes it pass and the `reviewer` reads the result. The `security` specialist joins on trust paths. The session collects the findings on the tested revision before asking for a fix. Changed files need fresh verdicts. See [the review handoff](DOCUMENTATION.md#the-cycle-driver-reads-the-cycles-state).
6. `verify` records each gate as executed, discovered or absent in `docs/graph/runbooks/verification.md`.
7. `canonize`, the close-out, files what was learned into the graph, and `deliver` writes one `docs/graph/changelog.md` entry that ends with a single next step.

If any step fails, `recover` classifies the failure, makes one move per class and escalates after three attempts.

## How the parts fit

The seed places a kernel, a set of notes and a few engines in your project. The session reads the kernel, routes through the notes and briefs specialists, which read the notes the router names.

```mermaid
flowchart TD
  A["Seed: this repository"] -->|install.sh places| B["Your project: kernel, .claude/, docs/graph/, .cypress/"]
  B -->|read at the start of every session| C((Session))
  C -->|composed briefs| D[Specialist agents]
  D -->|read the routed notes| B
```

The seed's pieces and what each does in your project:

| Piece | Where it ends up | What it does |
|---|---|---|
| Kernel | `CLAUDE.md` and `AGENTS.md` | Read at the start of every session: the first move, the tiers, the rules. Its size is the always-loaded cost below |
| Notes | `docs/graph/protocols/`, `skills/`, `agents/`, `method/` | The procedures a session enters by name, and the roster of specialists |
| Engines | `docs/graph/*.py` | The router, the linters, the brief composer and a source index that finds what depends on what in your code without a model |
| Hooks (Claude Code) | `.claude/*-hook.py` | Two add text to the session (the route, the status), and two can refuse a tool call: a command that could block, and a message to a long-idle worker |
| Plant state | `.cypress/` | The install stamp (`seed.json`), the growth coverage record (`coverage.json`, written by the growth session) and the recorded code state |

Of the hooks, only the two refusing ones are hard controls, and only for what they match. The route and status hooks add text and nothing else. The linters report faults when someone runs them, and the install adds no CI to your project.

## Keeping a project current

**Upgrade.** When the seed moves on, `GRAFT_PROMPT.md` carries a grown project to the new version. It takes a baseline commit first, backs up every file it replaces as `<path>.bak-<timestamp>`, and keeps everything the project authored (application code, its own notes, specifications, decisions, library pins and plans). It ends with a proposal for you to review, and a file the project diverged on is kept and reported. Some cases cannot be fully unwound, and the graft protocol lists them. For a project that has not grown yet, `./install.sh <tool> --force` re-places the seed's files with the same backups.

**Share lessons.** `HARVEST_PROMPT.md` proposes a grown project's general lessons back to the seed. Only the seed's steward starts it, it writes only to the seed, and it ends in a proposal. An ordinary user of CYPRESS never runs it.

**Remove.** No uninstall command ships. [The install guide](INSTALL.md#uninstalling) gives one `rm -rf` line for each of Claude Code, opencode, Codex and GitHub Copilot; none is listed for Prime Agent. Your notes under `docs/graph/`, `.cypress/` and `EXPERT_SEED_INSTALL_PROMPT.md` stay in place on purpose.

## The Workspace desktop app

The optional [CYPRESS Workspace](workspace/README.md) is a desktop window for working in a plant (CYPRESS's word for a project that has the method installed). Your agent sessions and plain terminals sit in panes, with the project's specifications, decisions and runbooks beside them. Click a printed `SPEC-0004` or a file path in a project console and it opens rendered in the inspector.

The repository carries a built binary for Linux, macOS and Windows, so there is nothing to build. After cloning, run `workspace/cypress-workspace` (`workspace\cypress-workspace.cmd` on Windows); Linux needs the desktop libraries listed in the Workspace README. It is alpha software: no interactive Windows run is recorded yet and the binaries are unsigned. That README says what is checked on which platform.

![The CYPRESS Workspace: a sidebar listing a project's specifications, a project console and a terminal side by side, and the document inspector showing a rendered specification.](docs/assets/workspace/hero-dark.webp)

On the left are the project's specifications, in the middle an agent console beside a plain terminal, and on the right `SPEC-0001` rendered in the inspector, which opens when you click a printed `SPEC` id in the console. The screenshot shows a synthetic demo project. The [Workspace README](workspace/README.md) has the other themes, the Projects panel and the pane grid.

## What it costs

| Figure | What it covers, and how it was obtained |
|---|---|
| 67 063 bytes | per session on Claude Code: the kernel, the one-line description of every agent and skill, and the orchestrator's charter with its always-loaded nodes, computed from the [seed](DOCUMENTATION.md#term-seed)'s files by this repository's test run; a lower bound, not a live reading |
| 11% more tokens | per task, against a session with no method: 131 583 tokens against 118 973. The same run took 20% more tool calls (72 against 60) and 20% more wall-clock time (12 min 40 s against 10 min 32 s), and the run without the method found a defect that the run with the method missed. Measured once, on one small, well-specified task, on the seed at revision d7588e2 (7.15.0, September 2026) and not on this release ([evidence record](docs/plans/grill-7.29.0-front-door/method-overhead-evidence.md)) |

The always-loaded figure leaves out the notes a session opens on demand, each worker it starts, the text the hooks add to each prompt, and the one-time pass that builds the graph. The [host capability matrix](documentation/host-capability-matrix.md) gives the figure for each other harness. No money figure exists.

9.0 removes repeated work from routine tasks: a route computed once, a librarian only when there is something to file, a check not rerun on unchanged inputs. None of those savings has been measured yet. On Claude Code, `brief.py --tokens-all` records what each worker of a run used, so a comparison can be made, and the trial design is in the [9.0 owner notes](docs/plans/owner-decisions-9.0.0-execution-economy.md).

## Why it is built this way

A coding session works inside a fixed context window, and a session that has read everything has no signal about what matters. The always-loaded part therefore stays small, and the rest is looked up when a task needs it. Process is sized to risk, which spares a typo fix a feature's coordination cost. Specifications and the evidence for each change come first, so a reviewer can check the work against something written before it. Steps that need a clean context go to separate workers, and one step's reading then does not crowd out the next. What the graph states is meant to be settled, so a later session uses it instead of working it out again. Only facts about your code can go stale, and a session checks those once, at its start, against the branch, commit and uncommitted changes recorded at the last [canonize](DOCUMENTATION.md#term-canonize) close-out.

Each of these choices has a decision record, and the [decision index](docs/decisions/index.md) lists them with their status.

## What it does not do

The method is written for the model to follow, and most of it is a request. For each mechanism, the manual's table of [what each control holds and misses](DOCUMENTATION.md#enforcement) names its class and its gaps.

### Requested, not enforced

- Choosing a task's tier is the model's own call, and no tool sees a tier chosen too low ([tier classification](DOCUMENTATION.md#enf-tier-classification)).
- Writing a specification before the code is asked of the model. A linter checks a written specification's shape, not when it was written ([spec before code](DOCUMENTATION.md#enf-spec-before-code)).
- Backing each change with its evidence, and writing a failing test before the code where a test is owed, are asked of the model, and no tool sees the order ([test before code](DOCUMENTATION.md#enf-test-before-code)). The default is no new test. Whether a contract needs one is the architect's call, open to the tester's challenge; a check script refuses a test that only reads back what its change added, and only where your project runs it ([contract kind](DOCUMENTATION.md#enf-contract-kind), [worth check](DOCUMENTATION.md#enf-worth-check)).
- Routing each task before reading anything and working through a protocol are asked of the model. The [routing](DOCUMENTATION.md#term-routing) hook adds the route to each prompt and holds nothing ([protocol order](DOCUMENTATION.md#enf-protocol-order), [prompt pointer](DOCUMENTATION.md#enf-route-hook)).
- The linters report a fault only when someone runs them, and the install adds no CI to your project ([graph lint](DOCUMENTATION.md#enf-graph-lint), [this repository's own checks](DOCUMENTATION.md#enf-seed-gate)).
- The kernel's byte budget is checked only in this repository's own test run, and nothing re-measures the copy in your project ([kernel budget](DOCUMENTATION.md#enf-kernel-budget)).
- Whether a change qualifies for the lighter paths (the session editing a file itself, a close-out with no librarian) is the session's judgment over checks a tool runs. A tool refuses the edit on a known trust path and blocks the delivery until a reviewer follows it ([direct execution](DOCUMENTATION.md#enf-direct-execution)); nothing refuses a close-out the session judged too lightly ([canonize](DOCUMENTATION.md#enf-canonize)).

### Not yet measured

- The overhead on a large task, one with a specification, several files and a rollback path: not measured. The one overhead figure above was measured once, on a small task.
- The tokens the one-time growth pass spends on a repository: not measured.
- Whether the method improves the quality of the work: not measured.
- Whether owing a test only where it can catch something, with no new test as the default, changes the number of tests a project writes or the tokens it spends: not measured.
- Whether a host keeps the kernel's text after it compacts a long session: not recorded.
- What 9.0's lighter paths save in tokens and time, and whether quality holds: not measured.

## Where to go next

- [The manual](DOCUMENTATION.md), with the [glossary](DOCUMENTATION.md#glossary) and [what each control holds and misses](DOCUMENTATION.md#enforcement)
- [Install guide](INSTALL.md), including upgrade and removal
- References for the [agents](documentation/agents-reference.md), [protocols](documentation/protocols-reference.md) and [skills and templates](documentation/skills-and-templates-reference.md), and the [host capability matrix](documentation/host-capability-matrix.md)
- Per-harness notes: [Claude Code](integrations/claude-code/README.md), [Prime Agent](integrations/prime-agent/README.md), [opencode](integrations/opencode/README.md), [Codex](integrations/codex/README.md), [GitHub Copilot](integrations/github-copilot/README.md)
- To upgrade a grown plant, the [graft prompt](GRAFT_PROMPT.md); to fold its lessons back, the [harvest prompt](HARVEST_PROMPT.md)
- [What's new in 9.0](documentation/whats-new-9.md), [in 8.x](documentation/whats-new-8.md), the [decision index](docs/decisions/index.md) and the [changelog](CHANGELOG.md)

## License

CYPRESS is released under the MIT License. See [`LICENSE`](LICENSE).

Copyright (c) 2026 Luigi Lopresto.

Two parts need a closer look than the badge gives. The Workspace's committed binaries link third-party code, which each `workspace/bin/<os>-<cpu>/NOTICES.md` inventories; the project owner has not established whether redistributing those binaries is cleared. The legal corpus cites standards that need a licensed copy and does not reproduce them.
