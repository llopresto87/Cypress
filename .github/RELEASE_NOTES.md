## 13.0.0 — small changes are just made, and you are asked once (2026-12-22)

Projects running CYPRESS had become slow and needy. Small edits went through full planning, agents asked for approvals they already had or never needed, and workers ran the whole test suite at every step. This release changes those rules. [ADR-0041](docs/decisions/adr-0041-the-owner-decides-once-and-process-starts-low.md) has the evidence.

### Changed

- **Small changes are made directly.** If the agent can name the edit, one check proves it and a revert undoes it, the session changes the file, rebuilds or restarts, checks and stops. This includes settings, aliases and values written in a specification. Full planning now needs a stated reason, and being unsure is not one.
- **What you say about process is followed.** "Do it yourself" or "no spec for this" settles it.
- **You are asked only for what is yours**: money, credentials, production, anything irreversible, and real product choices. You are asked once, and other work continues. Agents no longer ask you to approve commits, reviews, decision records or specification statuses.
- **A permission lasts for the whole piece of work** and covers the steps it needs. Production, shared repositories and deletions still have to be named.
- **Tests.** Workers run the smallest check that answers their question. One owner runs the full suite once, when the batch is done. Every worker's instructions say so.
- **Tests stay smaller than the code they test.** One project built entirely with CYPRESS had 2.3 lines of Java test for every line of code, because separate agents wrote long tests before the code existed and nothing measured them. Now the agent that writes the code writes its test, except on sensitive or hard work, and `cycle.py precheck` counts both. More test than code fails the check unless the plan says why. On Claude Code, Codex and OpenCode, a commit is refused if it adds tests to a project whose tests have already outgrown its code. An existing project keeps its current excess as a limit that can only fall. Only you can raise it. Findings no longer turn into new tests by default.
- **Planning.** Routine work needs no separate design record. A decision about one contract no longer reopens every other approved design. A sign-off survives edits that do not affect it. Missing paperwork no longer sends finished work back.
- **Specifications** describe results, not code details. New scope gets a new specification, and one that passes about 40 contracts is split.
- One reviewer can check a whole batch.

### Added

- `brief.py --direct ... --owner-order "<your words>"` records work you told the session to do itself. No tool checks that the words are yours.

### Fixed

- `grill-lint.py` told agents to cite text it could not read in older specifications. It now asks for the test name, and accepts a cell that lists several tests.

### Before you upgrade

Use the graft prompt. Once, it accepts decision records you had already answered, asks you about the rest in one message, and shows you any text in your project that still demands the old approvals. If your tests have outgrown your code, it records today's excess as the limit, tells you how much it is and offers to trim it. It deletes nothing itself.

### Not tested

Three small requests were tried on a sample project against 12.1.0. A changed setting and a new alias were done directly, in 17 and 13 seconds with no workers. A small, fully described feature took 21 and 72 seconds in two runs, against 115 on 12.1.0, with fewer test lines. No full feature has been built on this release. A wrong small change now reaches you after it is made. The instructions loaded in every session are 18 bytes longer on Claude Code and OpenCode, 67 083 in all.

The notes for 9.2.1 to 12.1.0 below were rewritten on 2026-12-22, at the owner's request, to be readable. The original text remains at each version's tag.
