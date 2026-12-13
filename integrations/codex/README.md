# OpenAI Codex CLI integration

> **Deprecated.** Codex is a frozen host
> ([ADR-0009](../../docs/decisions/adr-0009-host-support-tiers.md)). It still
> installs when named (`install.sh codex`, or `install.sh all codex`), prints a
> `DEPRECATED` notice, and gets no new features. `install.sh all` no longer
> includes it. A plant's role adaptation (`docs/graph/_schema.md`, "Role
> adaptations") is outside Codex's support boundary: the `.codex/agents/` copies
> carry the charter as it is, and the adaptation reaches its role on Claude Code,
> opencode and Prime Agent ([ADR-0039](../../docs/decisions/adr-0039-role-adaptation-is-a-plant-owned-method-node.md)).

This page says where an install puts the seed's files for Codex and what you
merge by hand. Codex reads:
1. `AGENTS.md` files, walking up from the working directory to the
   project root (the directory containing `.git` by default). Files
   merge top-down.
2. Fallback filenames if `AGENTS.md` is missing
   (`project_doc_fallback_filenames` in `~/.codex/config.toml`):
   `TEAM_GUIDE.md`, `.agents.md`, etc.
3. Skills registered via `[[skills.config]]` entries in
   `~/.codex/config.toml`.
4. Subagent role configuration via the `[agents]` section in
   `~/.codex/config.toml`.

Codex does not support `.claude/`-style directories of subagents
out of the box; subagents are configured globally in
`~/.codex/config.toml`. Project-local agents are surfaced by
including their contents in `AGENTS.md` (or by referencing them
from `AGENTS.md`).

This seed system maps to Codex as follows:

| Seed file                | Codex destination                                |
|--------------------------|--------------------------------------------------|
| `core/AGENTS.md`         | `AGENTS.md` at repo root (the kernel; it neither inlines nor references the sub-agents) |
| `agents/*.md`            | `.codex/agents/*.md` (reference copies, not registered) |
| `skills/*/SKILL.md`      | `.codex/skills/*/SKILL.md` (registered in `~/.codex/config.toml`) |
| `protocols/*.md`         | `docs/graph/protocols/*.md` (graph nodes; no `.codex/` copy) |
| `templates/`             | `docs/graph/templates/` (graph nodes)      |
| `templates/docs/`        | `docs/graph/` (missing leaves added on install)  |

> **The projection is taken from the graph, not from the seed.** The rows
> above are `seed → harness` for brevity; the real path is
> `seed → docs/graph/{agents,skills}/ → harness`, and `install.sh`'s own
> log lines say so ("harness projection of docs/graph/skills/"). The
> distinction is not cosmetic: it is why a plant-commissioned expert that
> a grow run writes into `docs/graph/agents/` gets projected here too, and
> why `tools/growth-audit.py` reports one that reached the graph but not
> the harness as `UNGROWN` — on disk and unspawnable.

## AGENTS.md size budget

Codex truncates `AGENTS.md` at `project_doc_max_bytes` (default
32 KiB). The seed system's `AGENTS.md` is intentionally short: it
stays under the byte budget that `seed-lint` checks in the seed's own
test run ([kernel budget](../../DOCUMENTATION.md#enf-kernel-budget)), which
keeps it well under Codex's default limit, and the depth lives in the
referenced files. To avoid
truncation, do not paste agent and protocol bodies into
`AGENTS.md` — keep them in `.codex/` and let the agent open them
on demand.

If your team needs more, set in `~/.codex/config.toml`:

```toml
project_doc_max_bytes = 65536
project_doc_fallback_filenames = ["TEAM_GUIDE.md", ".agents.md"]
```

## Skills registration

Codex skills are not auto-discovered. Each one must be listed in
`~/.codex/config.toml`:

```toml
[[skills.config]]
path = "/abs/path/to/project/.codex/skills/library-wiki/SKILL.md"
enabled = true

[[skills.config]]
path = "/abs/path/to/project/.codex/skills/spec-author/SKILL.md"
enabled = true
# ... one per skill
```

The bundled `config.toml.example` in this directory shows the full
set — one `[[skills.config]]` entry per skill the seed ships. Copy it
into `~/.codex/config.toml` and adjust the paths to the project root.

## Install

```sh
/path/to/cypress/install.sh codex
```

Creates (copies by default; `--symlink` opts into live seed links):
- `AGENTS.md` → copy of `core/AGENTS.md` (shared with a co-installed
  Claude Code kernel where present)
- `.codex/agents/*.md` → copies of `agents/*.md`
- `.codex/skills/<name>/SKILL.md` → copies of `skills/<name>/SKILL.md`
- protocols install once, as graph nodes: `docs/graph/protocols/*.md`
- A printed reminder showing the `~/.codex/config.toml` lines
  the user needs to add for skill registration (the installer
  does not modify global user config without consent).

The agent and skill files land after the current session began. Whether a running Codex
session picks either up is not recorded in the
[host capability matrix](../../documentation/host-capability-matrix.md#specialist-discoveryregistration),
so check before relying on them.
`docs/graph/method/delegation-bounds.md` (`delegation.harness-registration`) owns that
rule and its recorded fallback.

## Bounded execution has no hook here

The seed wires no pre-tool hook for Codex, so the bounded-execution clauses of
`core/method/bounded-execution.md` (`toolcraft.bounded-execution`) are the agent's own discipline
rather than a hook's check: every shell command that can hang (service
control, process signalling, package managers, installers, builds, log
followers) carries an explicit `timeout`, or is launched detached with its
output in a durable log, its pid recorded, and a terminal result line. The
worst offenders in practice are process-signalling commands issued from the
exec tool, which can match the shell issuing them: end a process by its
recorded pid, not by a name pattern. The
[pre-Bash check row](../../DOCUMENTATION.md#enf-pre-bash-guard) records which
hosts fire a hook for this.

## Approval modes and the verify rule

Codex has three approval modes: `untrusted`, `on-request`, `never`.
The seed system's `verify` protocol assumes the agent can run the checks it
selects; pick `on-request` for interactive sessions and `never` for
non-interactive CI runs, and run the latter only inside a hardened sandbox
([verify gates](../../DOCUMENTATION.md#enf-verify-gates)).
