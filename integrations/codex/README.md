# Codex CLI

Codex is a first-class CYPRESS host under [ADR-0040](../../docs/decisions/adr-0040-codex-cli-first-class.md).
The adapter targets project-local [subagents](https://developers.openai.com/codex/subagents/),
[skills](https://developers.openai.com/codex/skills/) and
[hooks](https://developers.openai.com/codex/hooks/). GitHub Copilot remains frozen.

## Install and activate

From the seed checkout, set `PLANT` to the project root. For an existing plant
follow the [graft procedure](../../GRAFT_PROMPT.md) first to preserve local decisions.

```sh
bash install.sh codex --copy --project-dir "$PLANT"
bash install.sh codex --check --project-dir "$PLANT"
cd "$PLANT"
codex
```

1. Review the project before granting trust. Review the commands in
   `.codex/hooks.json`, their scripts and the graph machinery they run. Check
   the hook entries with `/hooks` and approve only those you intend to run.
   Recheck them after a change. The installer leaves trust, credentials,
   `.codex/config.toml`, sandbox and approvals to the owner.
2. Start a fresh session in the plant. Check the available role names before
   delegating. `docs/graph/method/delegation-bounds.md` owns the preflight
   (`delegation.harness-registration`) and the fallback if a role is missing.
3. For initial setup invoke `$cypress-initialize` or use the installed
   `EXPERT_SEED_INSTALL_PROMPT.md`. The command skills mirror the protocols
   marked `command: true`, including `$cypress-specify`, `$cypress-test-first`
   and `$cypress-verify`. The separate `$test-first` skill retains its own job.
   Growth, graft and harvest have no direct command skill.

The kernel loads through `AGENTS.md`. With `--kernel-mode compose`, that file
remains the project's hub and the trusted parent hook additionally supplies
`.codex/cypress-kernel.md`. Check the root instructions manually if hooks
are unavailable. Use the plant's Git root as the session root. In a non-Git
project run from the project root itself.

## Roles and work

Each `.codex/agents/<role>.toml` contains a callable name, description and
`developer_instructions`. The graph owns the charter, ordered `always_loads`
sections and optional project adaptation. Send the task brief with the
registered `agent_type`. Keep `--charter` for Prime Agent. Start a worker
with `fork_turns: "none"` or the equivalent `fork_context: false`. In CLI
0.174.0 the spawn schema defaults to inheriting all parent turns.

Use `docs/graph/models.md`, section **Codex**, for the owner-selected model
IDs by class and effort. Add that section from the template on older plants.
Pass the step's `model` and `reasoning_effort` at spawn. Missing or unfilled
entries inherit the parent model. Report an unavailable explicit choice.
The generated profiles leave both fields unset so they cannot override a
step. Set the parent sandbox conservatively. Worker tool scope, depth, write
lanes and permission to delegate still belong in the brief. The host can
impose tighter bounds. Use the returned worker ID for a justified continuation.
The Claude Code worker cache guard depends on that host's telemetry. Codex
has no equivalent in this adapter. Record only available host usage by
spawn ID with `brief.py --tokens ... --usage ...`. Leave unavailable fields
unrecorded.

## What the hooks supply

| Event | Behavior in the installed adapter |
|---|---|
| SessionStart | On startup, resume, fork, clear and compact, reset routing and supply the effective parent orchestrator, status and code anchor. A composition failure gives a repair instruction. |
| UserPromptSubmit | Route eligible prompts with the shared router. Repeated suggestions use the session ledger. A suggestion provides no evidence the worker read a node. |
| PreToolUse on Bash | Apply the same bounded-command rule as Claude Code. A refusal exits 2. A missing guard warns and allows the call. |
| PreToolUse on Bash and apply_patch | A separate [write guard](../claude-code/README.md#persistent-work) checks shell commands and patch destinations including moves. A refusal or a missing script exits 2. Trust the project and hooks before relying on this. |
| PostToolUse on Bash | Save eligible local Markdown references when a simple cat, head, tail or sed selection agrees with returned text. The record contains paths only. |
| PreCompact and compact start | Check the reference ledger, then supply recent paths and earlier route suggestions with the refreshed parent context. Clear discards the read history. |

Recovery is selective. Compound commands, remote tools, symlinked documents,
truncated results and unsupported output shapes can leave gaps. Reopen
applicable instructions, the active plan and revision-bound evidence before
resuming. On a missing hook, follow the kernel manually. No hook establishes
adherence, a completed worker turn or an accepted result.

## Updating and checking

```sh
python3 "$PLANT/docs/graph/agent_compose.py" --role tester --inspect
bash install.sh codex --recompose-agents --project-dir "$PLANT"
bash install.sh codex --check --project-dir "$PLANT"
```

Recomposition refreshes roles and skills from the installed graph. Start a
new session after changing them. For hook drift, repeat the host installation
through graft. The installer retains unrelated project hooks. A malformed
hook document blocks placement. The optional `--print-config` emits TOML
for the base skills. Native discovery requires no global snippet.
Codex CLI 0.174.0 skips linked skill entry files. Even under `--symlink`,
each projected `SKILL.md` is a regular file. Recompose after source edits.

Codex CLI 0.174.0 discovers both the old `.codex/skills/` and current
`.agents/skills/` locations. A stamped Codex upgrade moves matching old
skill entry files to timestamped backups after projection. Reconcile a
customized duplicate with the graph before retrying. Review old Markdown
agents, legacy global settings and any stale generated roles during graft.
Never copy a customization directly into a generated TOML file.

## Verification

Run `bash tests/test-codex.sh` for disposable plant and command fixtures.
With Codex installed, `python3 tests/helpers/codex-discovery.py` creates
a private test home and Git project, renders the prompt offline and queries
the app server for skills and hooks. It never opens a thread or makes a
model request. Registration, hook approval and model behavior require
separate evidence. See the [host capability matrix](../../documentation/host-capability-matrix.md).
