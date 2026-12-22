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
