## 13.0.0 — small changes are just made, and you are asked once (2026-12-22)

Projects running CYPRESS had become slow and needy. Small edits went through full planning, agents asked for approvals they already had or never needed, and workers ran the whole test suite at every step. This release changes those rules. [ADR-0041](docs/decisions/adr-0041-the-owner-decides-once-and-process-starts-low.md) has the evidence.

### Changed

- **Small changes are made directly.** If the agent can name the edit, one check proves it and a revert undoes it, the session changes the file, rebuilds or restarts, checks and stops. This includes settings, aliases and values written in a specification. Full planning now needs a stated reason, and being unsure is not one.
- **What you say about process is followed.** "Do it yourself" or "no spec for this" settles it.
- **You are asked only for what is yours**: money, credentials, production, anything irreversible, and real product choices. You are asked once, and other work continues. Agents no longer ask you to approve commits, reviews, decision records or specification statuses.
- **A permission lasts for the whole piece of work** and covers the steps it needs. Production, shared repositories and deletions still have to be named.
- **Tests.** Workers run the smallest check that answers their question. One owner runs the full suite once, when the batch is done. Every worker's instructions say so.
- **Planning.** A decision about one contract no longer reopens every other approved design. A sign-off survives edits that do not affect it. Missing paperwork no longer sends finished work back.
- **Specifications** describe results, not code details. New scope gets a new specification, and one that passes about 40 contracts is split.
- One reviewer can check a whole batch.

### Added

- `brief.py --direct ... --owner-order "<your words>"` records work you told the session to do itself. No tool checks that the words are yours.

### Fixed

- `grill-lint.py` told agents to cite text it could not read in older specifications. It now asks for the test name, and accepts a cell that lists several tests.

### Before you upgrade

Use the graft prompt. Once, it accepts decision records you had already answered, asks you about the rest in one message, and shows you any text in your project that still demands the old approvals.

### Not tested

Two small requests were tried on a sample project and were done directly, with no workers. No full feature has been built on this release. A wrong small change now reaches you after it is made. The instructions loaded in every session are 28 bytes longer on Claude Code and OpenCode, 67 093 in all.

The notes for 9.2.1 to 12.1.0 below were rewritten on 2026-12-22, at the owner's request, to be readable. The original text remains at each version's tag.
