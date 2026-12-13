# GitHub Copilot integration (VS Code & GitHub.com)

> **Deprecated.** GitHub Copilot is a frozen host
> ([ADR-0009](../../docs/decisions/adr-0009-host-support-tiers.md)). It still
> installs when named (`install.sh github-copilot`, or
> `install.sh all github-copilot`), prints a `DEPRECATED` notice, and gets no
> new features. `install.sh all` no longer includes it. Copilot reads
> `.claude/settings.json`, so the Claude Code route and status hooks still
> reach it there and fail open. A plant's role adaptation
> (`docs/graph/_schema.md`, "Role adaptations") is outside Copilot's support
> boundary: `.github/agents/` carries the charter as it is, the status hook runs
> without `--role-context` and prints what it printed before, and the
> adaptation reaches its role on Claude Code, opencode and Prime Agent
> ([ADR-0039](../../docs/decisions/adr-0039-role-adaptation-is-a-plant-owned-method-node.md)).

This page says which Copilot file each seed file becomes. GitHub Copilot reads
several customization layers, each with its own file format:

1. **Repository instructions**:
   `.github/copilot-instructions.md` OR `AGENTS.md` at the repo
   root. Auto-applied to every Copilot Chat request in the
   workspace. The kernel goes here.
2. **Path-scoped instructions**:
   `.github/instructions/<name>.instructions.md`, each with a YAML
   `applyTo:` glob. Auto-applied when the user is working in a
   matching file path. We use these for the skills, each with a
   match-all glob (see below).
3. **Prompt files**: `.github/prompts/<name>.prompt.md`, each with
   YAML frontmatter (mode, description, tools). Surface as slash
   commands in Copilot Chat. We use these for the protocols.
4. **Custom agents**: `.github/agents/<name>.agent.md` (formerly
   `.github/chatmodes/<name>.chatmode.md`). Surface in the Copilot
   Chat agent picker. We use these for the specialist personas.

This seed system maps to Copilot as follows:

| Seed file                | Copilot destination                                  |
|--------------------------|------------------------------------------------------|
| `core/AGENTS.md`         | `.github/copilot-instructions.md` (copy)             |
| `core/AGENTS.md`         | `AGENTS.md` at repo root (Copilot also reads this)   |
| `agents/*.md`            | `.github/agents/*.agent.md` (transformed)            |
| `skills/*/SKILL.md`      | `.github/instructions/*-skill.instructions.md` (transformed) |
| `protocols/*.md`         | `.github/prompts/*.prompt.md` (transformed)          |
| `templates/`             | `docs/graph/templates/` (graph nodes)          |
| `templates/docs/`        | `docs/graph/` (missing leaves added on install)      |

> **The projection is taken from the graph, not from the seed.** The rows
> above are `seed → harness` for brevity; the real path is
> `seed → docs/graph/{agents,skills}/ → harness`, and `install.sh`'s own
> log lines say so ("harness projection of docs/graph/skills/"). The
> distinction is not cosmetic: it is why a plant-commissioned expert that
> a grow run writes into `docs/graph/agents/` gets projected here too, and
> why `tools/growth-audit.py` reports one that reached the graph but not
> the harness as `UNGROWN` — on disk and unspawnable.

## Why duplicates?

Copilot's discovery is filename-driven and the formats are
incompatible (different frontmatter keys, different folder
expectations). The installer transforms — it doesn't symlink — for
this integration, because the host expects specific filenames and
frontmatter shapes.

The source of truth remains the universal files in `agents/`,
`protocols/`, `skills/`, and `core/`. When you change a source
file, re-run `install.sh github-copilot` to regenerate the
transformed copies — then reload, because a regenerated
`.github/agents/*.agent.md` does not appear in the picker of the session that
regenerated it (`docs/graph/method/delegation-bounds.md`,
`delegation.harness-registration`).

## Frontmatter mapping

### Source agent → `.github/agents/<name>.agent.md`

```yaml
# Source (agents/01-architect.md) — quoted verbatim
---
name: architect
description: Senior system architect. ...
tools: [Read, Write, Edit, Glob, Grep, WebSearch, WebFetch, Task]
model: opus
---

# Transformed (.github/agents/architect.agent.md)
---
description: Senior system architect. ...
tools: ['codebase', 'search', 'usages', 'findTestFiles', 'runCommands', 'editFiles', 'fetch', 'githubRepo']
---
```

The transform derives each agent's Copilot toolset from its OWN
`tools:` allowlist (the allowlist is the discipline — a write-less
agent must stay write-less on Copilot too):
- always granted: `codebase`, `search`, `usages`, `findTestFiles`,
  and `runCommands` — command execution is a baseline because the
  GRAPH DISCIPLINE bootstrap mandates running
  `python3 docs/graph/graph-lint.py --plan` / `agent-lint.py --route`
  in every session, Bash-less charters included
- `Write` / `Edit` → `editFiles`
- `Bash` → `runTasks` (the workspace task runner)
- `WebSearch` / `WebFetch` → `fetch`, `githubRepo` (both are REMOTE
  reach; `githubRepo` searches GitHub, so it reaches the web and is not part of
  the local read set)

Two fields are deliberately NOT projected:
- `model:` — Copilot model ids churn; the class stays in the source
  node (`docs/graph/agents/<name>.md`) and the session picks the
  workspace default.
- `Task` — Copilot has no subagent spawning. The six coordinators'
  delegation flows (including the kernel's close-out-spawn mandate)
  degrade to the single session on Copilot: do the work sequentially
  in-session and record the deviation, rather than simulating personas
  in-chat (which the kernel rules out).

### Source protocol → `.github/prompts/<name>.prompt.md`

Protocol frontmatter (`name`, `description`) maps to the Copilot
prompt's frontmatter. The slash-command name is the filename, so
`from-scratch.prompt.md` becomes `/from-scratch`.

### Source skill → `.github/instructions/<name>-skill.instructions.md`

Copilot has no native "skill" concept; we represent them as
path-scoped instructions with broad `applyTo: '**'` globs so they
apply in any context. The frontmatter becomes:

```yaml
---
description: <skill description>
applyTo: '**'
---
```

## Install

```sh
/path/to/cypress/install.sh github-copilot
```

This generates `.github/` and `AGENTS.md` from the source, with
`CLAUDE.md` beside it as a symlink to `AGENTS.md`. Re-run after editing
any source file.

## Conflict with existing `.github/copilot-instructions.md`

If the project already has a `.github/copilot-instructions.md`, the
installer:
1. Backs up the existing file to
   `.github/copilot-instructions.md.bak-<timestamp>`.
2. Writes the kernel.
3. Prints the backup's path, so the maintainer can merge custom
   content back in by hand.

## VS Code settings

For multi-root workspaces or monorepos where the open folder is a
sub-folder of the repo, enable
`chat.useCustomizationsInParentRepositories` so Copilot discovers
the seed's `.github/` from a parent.

## Progressive discovery in Copilot (Agent Hooks)

Progressive discovery — route the task, load only the nodes it needs,
declare what you skipped — is guidance a capable model
follows and a small local model (e.g. an Ollama model behind Copilot)
often skips. You do not have to rely on the model remembering it: **VS
Code Agent Hooks (Preview) can add the routing pointer to every prompt**,
as Claude Code's hook does, because the two share a hook format. The hook
adds text and holds nothing, so following the pointer stays the model's call
([routing pointer](../../DOCUMENTATION.md#enf-route-hook)).

- **Two hooks, both cross-tool.** `status-hook.py` runs on `SessionStart` and
  injects the plant's lifecycle-status register once per session
  (`.github/hooks/status.json`); `route-hook.py` runs on `UserPromptSubmit`,
  runs the graph router on the actual prompt, and returns the route-first
  mandate plus the suggested node set as
  `hookSpecificOutput.additionalContext`, which the host injects as a
  prepended message. It emits **JSON** (plain-text stdout is *not*
  injected by Copilot) and uses `${CLAUDE_PROJECT_DIR:-$PWD}` in the
  command — Claude Code sets `$CLAUDE_PROJECT_DIR`; Copilot doesn't, and
  falls back to `$PWD` (its hook cwd is the workspace root) — so the
  same command line resolves in both hosts.
- **VS Code reads `.claude/settings.json` hooks directly.** So if the
  project has the Claude Code install (`.claude/settings.json` +
  `.claude/route-hook.py`), Copilot picks up the same hook — nothing
  extra needed. A Copilot-only install also drops
  `.github/hooks/route.json` + `.github/hooks/route-hook.py` so it works
  standalone. Do not keep both configs, or the hook fires twice.
- **Enable it:** Agent Hooks are Preview — turn them on in VS Code
  (Copilot agent settings) and confirm the `route` hook is listed. The
  format may change while in Preview; see
  <https://code.visualstudio.com/docs/agent-customization/hooks>.

Hooks are the strongest lever, but two more help, especially with a weak
model:

1. **Use a capable model** — a 7–8B local model may still not act well on
   the injected context; the hook puts the context *in front of* the model,
   and that says nothing about how well the model reasons over it.
2. **Fresh chat, don't attach the whole workspace** (`#codebase` /
   `@workspace`) — Copilot's own context-gathering fills the window
   before the model reasons, which is orthogonal to the graph.

The `.github/copilot-instructions.md` this seed generates also leads with
the kernel's "FIRST MOVE", so even without hooks enabled the route-first
instruction is the first thing the model reads. Without a hook, the model
runs `python3 docs/graph/graph-lint.py --plan` itself, which needs a terminal
tool. A chat mode with no terminal can only take the fallback the FIRST MOVE
names, `docs/graph/index.md`; Copilot is a frozen host, so the seed adds no
tool-free route for it.
