## 11.0.0 — fewer repeated reads and one repair round for related findings (2026-12-13)

CYPRESS now carries an approved acceptance example into implementation and shows which review comes next. Workers assigned several increments can read their shared contracts together. Each increment keeps its own gate and evidence.

### Implementation and review

- For the first dispatch of a single ready GREEN that requires a build sheet, the lead can add `--first-case 2` to `brief.py`. This asks the implementer to work through the second approved Acceptance item before editing. The full checklist still applies at handback. An open product decision goes back to its owner.
- `cycle.py --next` shows pending reviewer and security work. On a trust path, collect both assessments of the tested revision before fixing related findings together. Changed files need fresh verdicts. The session still decides when to dispatch and when to escalate.
- Reviewers read the spec independently. Their briefs omit the authors' source map. The shorter shared instructions keep route checks, source verification, lane protection and handback requirements.

### Repeated reads and verification

- The tester or implementer gets one contract command per batch and one source inventory for the assigned rows. Each row keeps its own impact and test results. A routing warning uses the existing router response. A nested plan keeps its own spawn log, and proposed dispatch and gate commands preserve the selected plan.
- A behavioral gate can reuse a pass only when the record shows tests ran. An interrupted run leaves a log and no reusable result. Standalone `evidence check` still checks identity and freshness.

### Claude Code compaction

The main session now asks for a handoff before compaction and refreshes its instructions afterwards. It keeps recent project Markdown paths across compactions and names files to reopen. During graft, merge the recovery hooks into any local Claude settings. [Claude Code recovery](https://github.com/llopresto87/Cypress/blob/v11.0.0/integrations/claude-code/README.md#recovery-after-compaction)

### Codex CLI

Codex CLI is first-class again. `install.sh all` now installs Claude Code,
opencode, Prime Agent and Codex. Codex uses native project agents composed
from the graph, including role adaptations, skills in `.agents/skills/`,
protocol commands such as `$cypress-initialize` and project-local hooks for
routing, status, compaction recovery and bounded Bash execution. `--check`
verifies the installed adapter and `--recompose-agents` refreshes the agent
and skill projections. The model map has a Codex dispatch table.
In compose mode, Codex and OpenCode 2 deliver the seed kernel through their
parent startup hooks.

CYPRESS leaves user configuration untouched and preserves unrelated project
hooks. On plants already stamped for Codex, the installer backs up duplicate
legacy skill files that match the old graph. Reconcile conflicting duplicates
before upgrading, then review and approve the hook definitions in Codex.
Codex discovers regular skill files, so placement copies them even under
`--symlink`. GitHub Copilot remains frozen. [Codex adapter](https://github.com/llopresto87/Cypress/blob/v11.0.0/integrations/codex/README.md) · [Host capability matrix](https://github.com/llopresto87/Cypress/blob/v11.0.0/documentation/host-capability-matrix.md) · [ADR-0040](https://github.com/llopresto87/Cypress/blob/v11.0.0/docs/decisions/adr-0040-codex-cli-first-class.md)

### OpenCode 2 recovery

The plugin now requests a handoff before compaction and restores status,
routing and recent Markdown read references after the compaction-ended event. A parent can put
`CYPRESS restore after compaction` on the first line of the next prompt
when the event was missed. Fixtures exercise automatic continuation. [OpenCode recovery limits](https://github.com/llopresto87/Cypress/blob/v11.0.0/integrations/opencode/README.md#recovery-after-compaction)

### Workspace

- Terminals now offer Copy and Paste from the context menu, with drag selection and double-click word selection. Text fields have their own editing menu. Workspace asks for confirmation before pasting multiple lines, including in bracketed-paste mode. Linux clipboard handling covers X11 and Wayland, with an isolated smoke test for both. [Workspace clipboard controls](https://github.com/llopresto87/Cypress/blob/v11.0.0/workspace/README.md#copy-and-paste) · [Linux smoke test](https://github.com/llopresto87/Cypress/blob/v11.0.0/workspace/DEVELOPMENT.md#clipboard-smoke-test-on-linux)
- Toolbar, pane and panel shortcut hints follow the current bindings. The terminal can paint the first output after a keypress sooner when compositor and power limits allow it. Nearby output bursts can share a redraw, and a quiet project-watch rearm can avoid waking the UI.
- Recorded evidence displays the execution proof attached to a behavioral test pass when present. Cycle readiness shows separate reviewer and security outcomes alongside the recorded design and resolution details. The export omits the reviewed revision, so a recorded verdict cannot establish acceptance of the current revision. [Workspace inspector](https://github.com/llopresto87/Cypress/blob/v11.0.0/workspace/README.md#the-projects-documents-next-to-the-terminal)

### Compatibility checks

The Workspace bootstrap checks archive metadata sizes and nesting before reading their payloads on both Xcode Python and Python 3.14.

The CI job that runs the OpenCode and Prime fixtures now fetches the historical tag needed to test an older graph reader.

The release gate runs independent graft scenarios in parallel under the shared worker pool and cleans up its plant cache on macOS. When a plant's version has no tag, `graft-ledger.py` batches Git history reads. It compares the same revisions and keeps the same tie rules.

### Upgrading a plant

Use the new seed's `GRAFT_PROMPT.md` for an existing plant. Phase 7 now reconciles the configured engines from the original ledger base and checks the applied workflow with `tools/graft-ready.py`. A stale reader, missing template or failed host check blocks handoff. Growth runs the same final check. Start a fresh plant session once the gates pass. [Graft prompt](https://github.com/llopresto87/Cypress/blob/v11.0.0/GRAFT_PROMPT.md)

Expect a fresh behavioral run for older passes without proof of execution. A plain reinstall preserves the old spec reader. The cycle driver falls back to separate queries when the installed source index lacks batch support.

### Validation scope

Checks used synthetic plants and scripted review outcomes. Codex discovery was checked offline. Live Codex sessions were outside validation for this change. Model quality, repair frequency and cost remain unmeasured.
