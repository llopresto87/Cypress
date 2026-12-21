## 12.1.0 — save before a compaction, and lessons folded back from grown plants (2026-12-21)

This release comes from a harvest: what grown plants learned, made generic. It also adds two core skills. Some of it rests on narrow evidence, listed under "What the evidence covers".

### Two new core skills

- `baton-pass` saves what only the conversation holds before a compaction or a pause: the owner's words verbatim, corrections, facts stated in chat and a short resume block. It writes them into the session record, commits and stops. It replaces the optional `skill-corpus/pre-compaction-session-save.md`, which is removed. A plant keeps its old placed copy. The install warns that the page was withdrawn, and `--check` fails on it, only when the plant's `.cypress/seed.json` records it. An unrecorded copy is flagged nowhere.
- `explain-simply` (also `eli5`) explains a pending decision under eight fixed headings, for a reader who never saw the thread. Only the owner opens it.

### New corpus pages

- Procedures: `agent-operable-operations-repo`, `close-a-cross-owner-exposure`, `deploy-disposable-target-stack`, `erase-a-subject-across-stores`, `judge-a-speedup-by-ab`, `recover-a-headless-device`, `specify-from-existing-code`, `tamper-evident-audit-register`, `pypi/ansible-change-apply-loop` and `galaxy/network-device-change-operating-protocol`.
- Optional roles: `identity-and-session-engineer`, `media-ingest-engineer`, `moderation-and-audit-engineer` and `release-baseline-measurer`.
- Tools: `agent-guidance-layer-lint`, `aggregating-gate-runner`, `csv-to-self-contained-html-report`, `generated-published-branch-sync`, `markdown-to-word-document-chain` and `spec-scope-tripwire`.
- Legal: the EU AI Act (`eu/ai-act.md`) and the data protection impact assessment guidance WP 248 (`eu/edpb-wp248-dpia.md`). Each page says what it does not transcribe.
- Library: `platform/open-meteo`.

### Corrections and additions

- Library pages: pitfalls and corrections across databases and migrations, containers and Compose, secret and vulnerability scanners, Git, the JVM, .NET, Python and Node stacks, identity servers and hosted-platform APIs.
- Doctrine: startup validation and honest verdicts in contracts, release and rollback order, what scan evidence may enter permanent history, incident diagnosis and unattended repair, credential rotation, agent permissions, long-running commands and worker lanes, and owner rules that survive a session. Protocols gain smaller rules for planning, recovery, verification, close-out and growth.
- Agents: the devil's advocate charter is written out in full. Security names the actor a review must defeat. Legal can return a sign-off view that never states compliance.
- The Italian Workers' Statute entry now names the act that amended Article 4 in 2016.

### Graft, install and the gates

- `install.sh --keep-diverged` no longer reports a kept kernel as overwritten or stops on its missing backup, and a plant with two diverged kernel files keeps both.
- `graft-ledger.py` adds the class `ABSENT` for a file the plant lacks and the seed changed. `graft-run.py` takes `--exclude <rel>`. `graft-ready.py` takes `--reviewed-companion <file>`.
- `graft-audit.py` takes `--before <copy>` with `--record` and fails on a truncated record; `--before` alone exits 2. It now counts a scaffold from any released template as unfilled, reads prose bullets as prose, and no longer reports an untouched seed template or generator text as a plant customization.
- `cycle.py` refuses, with exit 2 and before running any gate, a backticked span in `Gate:` whose first word is no command. It also reads coloured Vitest counts.
- `spec-lint.py` moves the specs directory with `--root`, exits 1 when `--root` is not a directory, and no longer reads `AC-P23` as the contract `P23`.
- `prose-lint.py --against` exits 2 on a revision Git cannot resolve. It skips inline `<style>` and `<script>`, and skips `sources/raw/` when scanning a directory.
- `graph-lint.py` lets a deviation read `closed` once its end has fired, warns about a stale `grown: false`, and loads more phrase-matched nodes when the only path hits are inferred. An `exclude` pattern in the source index now silences the nested repository it names, the corpus matcher skips `tmp/`, and the growth audit no longer reads a collection's own index as contradicting the absence it records.

### Changed exit codes in tool pages

A plant that already copied one of these tools keeps its old codes until it takes the page again.

- `chained-pipeline-run-driver-azure-devops`: "could not run or could not read" is now 3, not 1, and a cancel is 130. Four self-test assertions that expected 1 now expect 3.
- `container-deploy-pipeline`: missing configuration and bad arguments exit 2, a failed build or transport command 3, and a cancel 130.

`skills/toolcraft` now states that grammar for any durable gate: 0 clean, 1 finding, 2 invalid declaration, 3 could not run, 130 cancelled.

### What the evidence covers

`recover-a-headless-device` rests on one project's experience. Many library updates rest on upstream documentation or source, or on a project's own records, and were not all run live. No speed, cost or quality benefit of this release has been measured.

### Harvest log

Harvested: two core skills, new procedure, role, tool, legal and library pages, and corrections to doctrine, protocols, agents, corpora and seed tools.
Generalized: project identity, stack fingerprints, project versions and security facts were stripped; documented version facts about a library stay with their subject.
Rejected: rules on how tests are written or judged; a rule on reading live personal data, which the owner declined; facts only one project would meet; rows the seed already owned.

### Seed integrity gate (verdicts only)

- G1 agnosticism-floor: PASS
- G2 agnosticism-judgment: PASS
- G3 faithful-import: PASS
- G4 availability: PASS
- G5 plant-untouched: PASS, except one ignore-file line added to a plant at its owner's request
- G6 self-consistency: PASS
- G7 clean-install: PASS
- G8 prose: PASS, genre exceptions recorded for two legal pages, one spec and the template-shaped reference
- G9 minimum-sufficient: PASS, ratified by the steward
- G10 provenance: PASS
- G11 no-loosened-limit: PASS
- Version bump: 12.0.0 → 12.1.0
