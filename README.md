<div align="center">

<img src="docs/assets/logo/cypress.svg" alt="The CYPRESS logo: a light green A-shaped tree mark on a dark rounded square." width="96" height="96">

# CYPRESS

**Working habits for your AI coding tool: it remembers your project, plans big changes before writing code, and just makes the small ones.**

[![changed-files gate](https://img.shields.io/github/actions/workflow/status/llopresto87/Cypress/gate.yml?branch=main&event=push&label=changed-files%20gate)](https://github.com/llopresto87/Cypress/actions/workflows/gate.yml)
[![desktop app build](https://img.shields.io/github/actions/workflow/status/llopresto87/Cypress/workspace-native.yml?branch=main&label=desktop%20app%20build)](https://github.com/llopresto87/Cypress/actions/workflows/workspace-native.yml)
[![release](https://img.shields.io/github/v/release/llopresto87/Cypress)](https://github.com/llopresto87/Cypress/releases/latest)
[![license: MIT, with exceptions](https://img.shields.io/badge/license-MIT%20(with%20exceptions)-blue)](#license)

[What it is](#what-cypress-is) · [Try it](#try-it) · [Using it](#what-using-it-is-like) · [Your repository](#what-installing-does-to-your-repository) · [Workspace app](#the-workspace-desktop-app) · [Cost](#what-it-costs) · [Limits](#what-it-does-not-do)

</div>

## What CYPRESS is

AI coding tools start every session knowing nothing about your project. They reread the code, guess at decisions you made last week, and give a one-line fix and a risky migration the same treatment.

CYPRESS is a set of files you add to your repository to change that. It works with the tool you already use: Claude Code, OpenCode, Codex or Prime Agent. The files tell the agent how to work and give it a place to keep what it learns.

The first session reads your code and writes short, linked notes about it, and later sessions open the few notes a task needs instead of starting from scratch.

It also fits the process to the task. Changing a setting takes one edit and one check. A new feature gets a written specification, a plan and an independent review, with separate agents for the specification, the code and the review so that nobody marks their own homework. Every change needs something that would show if it were wrong: an existing check, a run, a review, or a new test when nothing else would catch the mistake.

There is no service to sign up for and no library to import. CYPRESS is Markdown, plus about twenty Python scripts that use only the standard library.

Two words come up everywhere in the documentation. This repository is the [seed](DOCUMENTATION.md#term-seed), and a project with CYPRESS installed is a [plant](DOCUMENTATION.md#term-plant).

### Who it is for

Developers who work in a code repository through an AI coding tool. It does not depend on your language or framework. The optional reference notes that come with it cover Java best, then .NET, Node.js and Python. The optional legal notes cover EU rules, Italian law and ISO 27001.

GitHub Copilot support is frozen: it still installs if you ask for it by name, but it is no longer developed. The [comparison of supported tools](documentation/host-capability-matrix.md#support-tiers-adr-0009) shows what works where.

## Try it

You need bash, git and Python 3.14 or newer. Check with `python3 --version`. If your Python is older, the installer stops before it changes anything.

```sh
git clone https://github.com/llopresto87/Cypress
./Cypress/install.sh claude-code --project-dir /path/to/your/project
```

Use `opencode`, `codex`, `prime-agent` or `all` instead of `claude-code` for the other tools. To install a specific release, add `--branch <tag>` to the clone.

This only copies files. The notes about your project come next:

1. Open your tool in the project.
2. Paste in the contents of [`INSTALL_PROMPT.md`](INSTALL_PROMPT.md). The installer also leaves a copy in your project, called `EXPERT_SEED_INSTALL_PROMPT.md`.
3. Let the session read your repository and write the notes. This is called [growth](DOCUMENTATION.md#term-growth), and it happens once. It commits after each phase, so an interrupted session loses little.
4. When it finishes, it lists what it wrote and what it could not find out.

If your tool cannot find the new agents, start a fresh session (the [delegation notes](core/method/delegation-bounds.md) say when each tool needs one, under `delegation.harness-registration`). To remove CYPRESS, follow the [uninstall steps](INSTALL.md#uninstalling).

## What using it is like

You ask for things as you normally would. The session first looks up which notes matter, then decides how much process the task needs and tells you:

| Tier | What you asked for | What happens |
|---|---|---|
| T0 | a question | it reads a few notes and answers, with sources |
| T1 | a reversible edit or authorized operation with one decisive check | it makes the change, applies it, checks it, and it is done |
| T2 | a change or small feature you have already spelled out | one or two agents make it, and another reviews it |
| T3 | something still to be designed, or that breaks a shared contract, adds a dependency, migrates data or changes who can access what | specification, plan, code, review |

For changes it checks T3 first, including irreversible actions and changes to secrets. T1 also requires that no independent regression test is owed. “Do it yourself” assigns the work to the session. Planned work keeps its independent review and security checks.

Before T3 work, unless you already confirmed its scope, it tells you in a few lines what it understood and what it will build, and waits for your yes. After that it stops only when you would be unhappy to find out later: your request could mean two things, the job has grown, a wrong guess is expensive, your users would notice, or it involves money, production or something that cannot be undone. Smaller choices it makes and lists at the end.

### A small change

> Set the default timeout to 30 seconds and restart the server.

The session changes the value. If a specification mentions the old one, it updates that line too. Then it restarts the server, checks that the new value is live, and tells you.

### A bug

> The invoice total crashes when the discount is empty.

Suppose customers have already hit this bug. The tester checks whether an existing test catches it. If none does, the tester reproduces the crash with an empty discount and shows the failing test to the implementer. The implementer fixes the calculation, runs the test and checks the affected totals. A reviewer checks the fix independently. This still applies if the fix is one line.

### A new feature

> Export the monthly report as CSV.

1. If the request is vague, the session narrows it down with you.
2. It writes a specification: what the user sees, what the system must do, and how each part will be checked.
3. It adds the work to the project's plan in small steps. For a [whole specification](DOCUMENTATION.md#checking-a-whole-specification), it records the approved scope and test command before implementation.
4. When a new test is needed, a tester sees it fail before the implementer writes the code. Only an explicitly marked, low-risk mechanical change to one contract can combine those jobs. A separate reviewer checks each change. Security joins in for sensitive work.
5. The full test suite runs once when the batch is finished. Before reporting the whole feature complete, the session checks every planned change and review and runs the approved integration tests on the combined code.
6. What was learned goes into the notes, and you get a summary with one suggested next step.

These steps describe what the agent is told to do. [What it does not do](#what-it-does-not-do) explains how much of that is guaranteed.

## How the parts fit

```mermaid
flowchart TD
  A["This repository"] -->|install.sh copies files| B["Your project: instructions, notes, scripts"]
  B -->|read at the start of every session| C((Session))
  C -->|written assignments| D[Specialist agents]
  D -->|read the notes they need| B
```

| Part | What it does |
|---|---|
| Instructions | A short file your tool loads at the start of every session, with the first step, the tiers and the basic rules |
| Notes | Linked Markdown pages about your project and about the method. Each fact has one home |
| Router | A script that takes a task and prints the notes worth reading. It matches keywords and is sometimes wrong, so the session says what it read and what it skipped |
| Agents | Specialists such as `architect`, `implementer`, `tester`, `reviewer` and `security`, all listed in the [agents reference](documentation/agents-reference.md) |
| Checkers | Scripts that find broken links, badly formed specifications and plans that do not match them |
| Hooks | On tools that support them, small scripts that suggest notes for each request, show the project's status and block a few risky actions, such as a command that could hang or a write to a temporary folder |

The reasoning behind each of these is in the [decision records](docs/decisions/index.md).

## What installing does to your repository

For Claude Code, the installer adds:

- `CLAUDE.md`, the instructions, with `AGENTS.md` as a link to it;
- `.claude/`, with the agents, skills, commands, hooks and settings;
- `docs/graph/`, with the notes, the scripts and a skeleton for the notes about your project;
- `.cypress/seed.json`, a record of the version and options you installed, beside the other working files in that folder;
- `EXPERT_SEED_INSTALL_PROMPT.md`, the prompt that starts growth.

Other tools get their own folder instead of `.claude/`. The [install guide](INSTALL.md) lists them, and explains how to [keep an `AGENTS.md` your team already has](INSTALL.md#an-instruction-hub-your-team-already-keeps).

If a file already exists and is different, yours is kept next to it with a timestamp in its name. The exceptions are `.cypress/seed.json` and the lists beside it, which are replaced without a copy, and one settings line in the notes' index, which is updated in place ([details](DOCUMENTATION.md#enf-backup-before-replace)). Notes that belong to your project are never overwritten.

Your source code, git history, `.gitignore` and CI are not touched.

## Keeping it up to date

**Upgrade** by pasting [`GRAFT_PROMPT.md`](GRAFT_PROMPT.md) from the new version into a session. It shows you the proposed changes for approval, commits the starting state and backs up what it replaces. Check any proposed plan boundaries and corrections to the specification index. A few steps cannot be fully undone, and it lists them.

When [upgrading to v14](INSTALL.md#upgrading-to-v14), check who owns the unfinished tests in your plan before resuming work. A tester now writes them by default.

**Remove** it with the [uninstall steps](INSTALL.md#uninstalling). Your notes stay unless you delete them.

There is also [`HARVEST_PROMPT.md`](HARVEST_PROMPT.md), which the maintainer uses to bring lessons from projects back into CYPRESS. You will not need it.

## The Workspace desktop app

The [CYPRESS Workspace](workspace/README.md) is an optional app that puts your agent sessions and terminals next to the project's documents. Click a specification number or a file path in a console and it opens beside you.

![The CYPRESS Workspace: a sidebar listing a project's specifications, a project console and a terminal side by side, and the document inspector showing a rendered specification.](docs/assets/workspace/hero-dark.webp)

It runs on Linux, macOS and Windows, and a built copy is included. After cloning, start `workspace/cypress-workspace`, or `workspace\cypress-workspace.cmd` on Windows. It is alpha software: the files are not signed, and it has not been tried interactively on Windows. Linux needs a few desktop libraries, listed in the [Workspace README](workspace/README.md). The screenshot shows a demo project.

## What it costs

CYPRESS uses extra tokens. This is what we know:

| Figure | What it means |
|---|---|
| 66 740 bytes | loaded in every Claude Code session before you type anything. It is calculated from the files, so the real number is somewhat higher |
| 11% more tokens | on one small task, compared with no method: 131 583 tokens against 118 973, with 72 tool calls against 60, and 12 min 40 s of wall-clock time against 10 min 32 s. The run without CYPRESS also found a defect that the run with it missed. Measured once, on version 7.15.0 ([record](docs/plans/grill-7.29.0-front-door/method-overhead-evidence.md)) |

Notes opened during the work, each agent started and the first growth session all come on top. The [comparison of supported tools](documentation/host-capability-matrix.md) has the loaded size for the others.

## What it does not do

**It cannot force the model to follow it.** Most of CYPRESS is instructions, and a model can ignore instructions. It can choose the wrong tier, skip a specification or say it checked something when it did not. The checkers find some of this, but only when somebody runs them, and the installer adds nothing to your CI. Only the hooks can stop an action, and only the few they recognise. The manual has a table of [what each safeguard catches and misses](DOCUMENTATION.md#enforcement).

**Its notes can be wrong.** Nothing proves that a note is true. When the code has changed since the notes were last updated, the session is told to trust the code.

**It has not been shown to improve your code.** We have not measured whether the work gets better, what growth costs, or what happens to cost on a large feature. The one comparison above is from an old version and a small task.

## Where to go next

- [The manual](DOCUMENTATION.md) and its [glossary](DOCUMENTATION.md#glossary)
- [Install guide](INSTALL.md)
- Reference: [agents](documentation/agents-reference.md), [protocols](documentation/protocols-reference.md), [skills and templates](documentation/skills-and-templates-reference.md), [reference notes](documentation/corpora-and-integrations-reference.md)
- Your tool: [Claude Code](integrations/claude-code/README.md), [OpenCode](integrations/opencode/README.md), [Codex](integrations/codex/README.md), [Prime Agent](integrations/prime-agent/README.md), [GitHub Copilot](integrations/github-copilot/README.md)
- [What changed in each release](CHANGELOG.md)

## License

CYPRESS is released under the MIT License. See [`LICENSE`](LICENSE).

Copyright (c) 2026 Luigi Lopresto.

Two parts need a closer look than the badge gives. The Workspace's committed binaries link third-party code, which each `workspace/bin/<os>-<cpu>/NOTICES.md` inventories; the project owner has not established whether redistributing those binaries is cleared. The legal corpus cites standards that need a licensed copy and does not reproduce them.
