---
status: accepted
status_date: 2026-12-13
owner: seed steward
---

# ADR-0040: Codex CLI is a first-class host

## Status

Accepted on 2026-12-13. This decision supersedes the Codex tier assignment
and the resulting `all` expansion in [ADR-0009](adr-0009-host-support-tiers.md)
and [ADR-0033](adr-0033-opencode-first-class-on-opencode-2.md). It
supersedes the Codex exclusion in decision 7 of
[ADR-0039](adr-0039-role-adaptation-is-a-plant-owned-method-node.md).
The earlier decisions retain their original text.

## Context

The frozen adapter placed Markdown agent views and skill views under
`.codex/`. Owners could copy a skill configuration snippet into their
Codex config. Codex CLI now supports standalone project agent TOMLs,
repository skill discovery and project-local lifecycle hooks. These
surfaces support the same graph sources used by the other first-class
adapters. [OpenAI subagent documentation](https://developers.openai.com/codex/subagents),
[skill documentation](https://developers.openai.com/codex/skills),
[hook documentation](https://developers.openai.com/codex/hooks)

## Decision

The owner restored Codex CLI to first-class support on 2026-12-13.
`install.sh all` expands to `claude-code opencode prime-agent codex` in
that order. GitHub Copilot remains frozen and installs by name.

- Keep the existing `AGENTS.md` kernel placement. For a plant stamped
  `kernel_mode: compose`, deliver the seed kernel from
  `.codex/cypress-kernel.md` on `SessionStart`, and from
  `.opencode/hooks/cypress-kernel.md` at OpenCode parent startup.
- Compose each Codex role from its graph charter, its `always_loads` entries and its plant
  adaptation through `agent_compose.py`. Write the resulting instructions
  to a standalone `.codex/agents/<role>.toml`.
- Project skills to `.agents/skills/<name>/SKILL.md`. Project each
  `command: true` protocol as `.agents/skills/cypress-<name>/SKILL.md`
  for invocation as `$cypress-<name>`. Agent and skill projections
  participate in `--check` and `--recompose-agents`. Keep the optional
  `.codex/codex-config-snippet.toml` and `--print-config` for manual
  use with the new paths. Discovery uses the project-local files and
  the installer leaves user configuration untouched.
- Wire `SessionStart` and `UserPromptSubmit` in `.codex/hooks.json`
  through `.codex/hook.py` and the shared route/status machinery.
  Use these events for routing, status and parent role context. On
  a compact start, supply recovery context with recent file references
  from supported Bash reads. Wire the shared
  `bound-hook.py` on `PreToolUse` with `^Bash$` and preserve exit 2
  for a refusal. Codex project trust and hook review govern activation.
  Worker cache lifetime and continuation remain outside this adapter.
- Give Codex its own `Class | Effort | Codex` table under `## Codex`
  before `## Billing and cache lifetime` in the plant model map. Use spawn-time selection and
  host inheritance for unfilled rows. The parent sets sandbox and approvals. CYPRESS role
  limits on tools, delegate names and depth travel in the brief.

## Consequences

Graft reviews the old Markdown agent and skill views alongside the native
projections. Placement moves a legacy skill that matches the old graph
to a timestamped backup when the stamp records Codex. Conflicting
duplicates require reconciliation before placement. A plant
can carry local instructions into the graph before retiring a customized
view. The installer preserves unrelated project hook definitions. Owners
who copied the previous snippet manage their own configuration entries.

First-class is a maintenance commitment. See the [host capability matrix](../../documentation/host-capability-matrix.md)
for the remaining differences and their evidence. This change targets
[Codex CLI 0.174.0](https://github.com/openai/codex/releases/tag/rust-v0.174.0).
Local checks can exercise placement, drift and synthetic hook events.
Live model behavior remains unverified.

## References

- [SPEC-0001, install placement](../specs/SPEC-0001-install-placement.md)
- [SPEC-0003, per-prompt injection](../specs/SPEC-0003-per-prompt-injection.md)
- [Codex adapter](../../integrations/codex/README.md)
