## 13.0.0 — small changes are just made, and you are asked once (2026-12-22)

Projects running CYPRESS had become slow and needy. Small edits went through full planning, agents asked for approvals they already had or never needed, and workers ran the whole test suite at every step. This release changes those rules. [ADR-0041](docs/decisions/adr-0041-the-owner-decides-once-and-process-starts-low.md) has the evidence.

### Changed

- **Small changes are made directly.** If the agent can name the edit, one check proves it and a revert undoes it, the session changes the file, rebuilds or restarts, checks and stops. This includes settings, aliases and values written in a specification. Full planning now needs a stated reason, and being unsure is not one.
- **What you say about process is followed.** "Do it yourself" or "no spec for this" settles it.
- **You are asked only for what is yours**: money, credentials, production, anything irreversible, and real product choices. You are asked once, and other work continues. Agents no longer ask you to approve commits, reviews, decision records or specification statuses.
- **A permission lasts for the whole piece of work** and covers the steps it needs. Production, shared repositories and deletions still have to be named.
- **Tests.** Workers run the smallest check that answers their question. One owner runs the full suite once, when the batch is done. Every worker's instructions say so.
- **Tests are ordered small.** In one project built entirely with CYPRESS there were 2.3 lines of Java test for every line of code. It did not have too many tests: each took 163 lines, against 33 to 37 in three other projects. Its specifications ordered each test in a long paragraph that listed every input, limit and method, and agents built all of it. Now a specification orders a test in one sentence, and `spec-lint.py` rejects a longer entry before the test is written. The agent's instructions say which tests to write, to write no others, and how many lines they may take, about 40 each. Fixing a review finding adds no test by default, and a security check deletes its trial tests once they pass. The agent that writes the code also writes its test, except on sensitive or hard work. `cycle.py precheck` shows what was written against what was ordered, and `cycle.py test-size` reports the whole project. Neither blocks anything.
- **Planning.** Routine work needs no separate design record. A decision about one contract no longer reopens every other approved design. A sign-off survives edits that do not affect it. Missing paperwork no longer sends finished work back.
- **Specifications** describe results, not code details. New scope gets a new specification, and one that passes about 40 contracts is split.
- One reviewer can check a whole batch.

### Added

- `brief.py --direct ... --owner-order "<your words>"` records work you told the session to do itself. No tool checks that the words are yours.

### Fixed

- `grill-lint.py` told agents to cite text it could not read in older specifications. It now asks for the test name, and accepts a cell that lists several tests.

### Before you upgrade

Use the graft prompt. Once, it accepts decision records you had already answered, asks you about the rest in one message, and shows you any text in your project that still demands the old approvals. It shortens test entries that are specified but not built yet, reports how large your tests are, and offers to trim them if they exceed your code. It deletes no test itself.

### Not tested

Three small requests were tried on a sample project against 12.1.0. A changed setting and a new alias were done directly, in 17 and 13 seconds with no workers. A small, fully described feature took 21 and 72 seconds in two runs, against 115 on 12.1.0, with fewer test lines. No full feature has been built on this release. A wrong small change now reaches you after it is made. The instructions loaded in every session are 18 bytes longer on Claude Code and OpenCode, 67 083 in all.

The notes for 9.2.1 to 12.1.0 below were rewritten on 2026-12-22, at the owner's request, to be readable. The original text remains at each version's tag.
