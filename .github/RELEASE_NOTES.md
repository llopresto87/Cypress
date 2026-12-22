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
