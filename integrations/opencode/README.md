# opencode integration

This adapter targets **OpenCode 2**, the generation that runs as `opencode2`.
It was last verified live against OpenCode 2.2.6; that version's one home is
[`verified-version`](verified-version), and the seed lint holds this page and
the [host capability matrix](../../documentation/host-capability-matrix.md) to
it. OpenCode 1 (`opencode`) is not supported: nothing is built, tested or
documented for it. The adapter name, the installer argument, the install stamp
and the `.opencode/` paths keep the name `opencode`.

opencode is a `first-class` host, at parity with Claude Code
([ADR-0033](../../docs/decisions/adr-0033-opencode-first-class-on-opencode-2.md)):
a feature that ships on one first-class host is owed here, through the host's
own mechanism where OpenCode 2 holds it, through a thin plugin envelope over the
shared hook core where only its plugin API does, and otherwise as a defect to
close, listed [below](#differences-from-claude-code-defects-to-close).
`install.sh all` installs it.

## What the host reads

OpenCode 2 reads, by convention and with no config key naming the location:

1. `AGENTS.md`, the project rules file, as the host documents it. The seed
   relies on no `CLAUDE.md` fallback, and none is verified live.
2. `.opencode/agents/<name>.md`, one agent per file. The file name is the
   agent's id. A frontmatter field the host cannot read voids the whole file
   with no diagnostic: on 2.2.6 a `tools:` list did, which is why every agent
   is rendered in the host's own fields (below).
3. `.opencode/plugins/*.ts`, loaded on its own and run with Bun, with no build
   step.
4. `.opencode/commands/*.md` and `.opencode/skills/<name>/SKILL.md`. The seed
   places both; that OpenCode 2 reads them is not verified live.
5. `opencode.json`, the project config. The seed ships the `.json` form only:
   with both `opencode.json` and `opencode.jsonc` at one tier the winner is
   unspecified, so a project could edit one and have the other apply.

## Seed to host

| Seed source | opencode path |
|---|---|
| `core/AGENTS.md` | `AGENTS.md` (copy by default; `--symlink` opt-in) |
| `core/AGENTS.md` in [compose mode](#compose-kernel-plants) | `.opencode/hooks/cypress-kernel.md` alongside the project's own `AGENTS.md` |
| `agents/*.md` | `.opencode/agents/<callable name>.md`, rendered (below) |
| `skills/*/SKILL.md` | `.opencode/skills/*/SKILL.md` |
| protocols with `command: true` | `.opencode/commands/*.md`, generated |
| `integrations/claude-code/{route,status,bound}-hook.py` | `.opencode/hooks/`, byte-identical |
| `integrations/opencode/cypress-plugin.ts` | `.opencode/plugins/cypress.ts` |
| `integrations/opencode/opencode.json` | `opencode.json` (copied, so the project can edit it) |
| `templates/` | `docs/graph/templates/` (graph nodes) |
| `templates/docs/` | `docs/graph/` (missing leaves added on install) |

> **The projection is taken from the graph, not from the seed.** The rows
> above read `seed → host` for brevity; the real path is
> `seed → docs/graph/{agents,skills}/ → host`, and `install.sh`'s own log
> lines say so. That is why a plant-commissioned expert that a grow run writes
> into `docs/graph/agents/` is projected here too, and why
> `tools/growth-audit.py` reports one that reached the graph but not the host
> as `UNGROWN`. When a newly placed agent becomes spawnable is
> `delegation.harness-registration`
> (`docs/graph/method/delegation-bounds.md`).

## The native agent file

`install.sh opencode` transforms each graph agent into OpenCode 2's own shape
(`render_opencode_agents` in `install.sh`; SPEC-0001, the `OPENCODE_*`
contracts):

- **File name.** The agent's callable name, the graph file name without its
  `<digits>-` prefix: `02-implementer.md` becomes `implementer.md`, and the
  host lists it as `implementer`.
- **Fields.** Only the host's own: `description`, `mode`, `model` where the
  map names one, and `permissions`. `mode` is `subagent`, except the
  orchestrator, which is `primary`: the default agent (below), which no other
  agent may launch. None of the seed's `tools:` list, `effort`,
  `can_delegate`, `routing_triggers` or graph fields reaches the host, and no
  OpenCode 1 field is written.
- **Permissions.** The rules open with one that denies every action, then
  allow each host action the charter's tools map to in
  [`tool-permissions.json`](tool-permissions.json), the one home of that map,
  with the host's guard on `.env` files restored after `read`. The host applies
  the last matching rule, so the narrow rule wins. A tool name the table does
  not carry in a seed charter stops the render, naming the charter and the
  tool, with every projection as it was; `tests/seed-lint.py` holds the seed's
  own charters to the table. In a plant's own agent the owner decided on
  2026-11-11 that the name is denied: the roster is installed, a warning names
  the file and the tool with the remedy (remove it from the charter, or the
  seed adds it to the table), and `--check` fails until it is fixed.
- **Delegation.** A charter with `Task` gets a rule denying every `subagent`
  launch, then one allow per agent in its `delegates_to:`. A charter without
  `Task` launches nothing. The lead's list is generated from the plant's roster
  (owner decision of 2026-11-11): after its `delegates_to:` it allows each
  agent the plant authored that passes the agent lint, the installer prints one
  line naming them, and a plant agent the lint fails is left off with a
  warning. The allowlist is the agent's own host rules, so it holds without a
  brief. Every seed agent is on some list: the architect's names `legal`, which
  the method's legal checkpoint spawns, and the seed's roster gate fails an
  agent no list names unless its frontmatter says `launched_by: none  #
  <reason>`. A plant installed before 8.5.1 receives the architect's new list on
  re-install; a plant that kept its own architect charter through graft adds
  `legal` to that charter's `delegates_to:` and runs
  `install.sh opencode --recompose-agents`.
- **Body.** The charter's body, followed by each always-loaded section its
  `always_loads:` names (a whole node, numbered sections, or one section by
  its slug, as `skill.test-first#test-first.proportionate-checks`), composed by
  `tools/agent_compose.py`, the composer
  Claude Code's projection uses: the two bodies are byte-identical. After an
  edit to one of those nodes, `install.sh opencode --recompose-agents` rewrites
  `.opencode/agents/` and `.opencode/skills/` only.
- **Role adaptation.** A plant's role adaptation (a `docs/graph/method/` node
  bound to one role by `adapts:`; `docs/graph/_schema.md`, "Role adaptations")
  follows the always-loaded sections in that role's body, once, and in the
  orchestrator's body for an orchestrator adaptation, the same bytes Claude
  Code composes. A malformed one stops the install before any agent file is
  published. `--check` names a stale agent with its sources
  (`docs/graph/agent_compose.py --role <name> --inspect` lists them), and a
  running session keeps the prompt it loaded until a new one starts
  ([ADR-0039](../../docs/decisions/adr-0039-role-adaptation-is-a-plant-owned-method-node.md)).
  No live OpenCode 2 session carrying an adaptation has been recorded, so the
  cells of the host capability matrix are unchanged.
- **Model.** The `model:` line comes from the plant's model map,
  `docs/graph/models.md`, at the agent's class and effort
  ([ADR-0022](../../docs/decisions/adr-0022-the-plant-model-map.md)): `opus`
  reads the authoring row, `sonnet` the investigation row, `haiku` the
  investigation-low row. A cell is a `provider/model` selector and may end in
  `#<variant>` (`provider/model#high`), which the host registers as the
  model's variant; that is how the map expresses an effort on a model that has
  one, and the installer guesses no variant name. Where the map names no model
  (a `-` or placeholder cell, a missing row, `inherit`), the line is left out
  and the agent runs on its caller's model; the installer prints how many. A
  map that breaks its grammar stops the run before any projection is placed.
  After you edit the map, re-run `install.sh opencode`.

On OpenCode 2.2.6, `opencode2 debug agents` lists all 20 seed agents under
their callable names with the mode, the model and variant, and the rules as
rendered, and prints no configuration warning.

## opencode.json

The bundled config carries only keys that are valid on OpenCode 2 and
load-bearing:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "default_agent": "orchestrator",
  "experimental": {
    "subagent_depth": 3
  }
}
```

- **`default_agent: "orchestrator"`** starts every new session in the
  orchestrator (next section). OpenCode 2.2.6 accepted the key with no
  configuration warning and a new session started in `orchestrator`.
- **`$schema`** is `https://opencode.ai/config.json`. The `config-schema.json`
  URL returns 404, so an editor pointed at it validates nothing.
- **`experimental.subagent_depth: 3`** is the load-bearing key. The host's
  default depth is 1, at which a subagent launches no subagent of its own, and
  that collapses the seed's delegation topology: the deepest chain is
  `orchestrator` → `multi-agent-architect` → `architect` → leaf. On 2.2.6 the
  key is accepted, three nested launches ran, and a fourth was refused with the
  host's message "Subagent depth limit reached (3)"; the top-level
  `subagent_depth` an earlier seed shipped is reported as an unsupported legacy
  setting and omitted. The value equals the highest `max_spawn_depth` in
  `agents/*.md`, and `tests/seed-lint.py` holds the two together
  ([own-gate row](../../DOCUMENTATION.md#enf-seed-gate),
  [delegation fields](../../DOCUMENTATION.md#enf-delegation-frontmatter)).
- **No `instructions`.** The host accepts the key and loads none of its
  entries, and `AGENTS.md` already reaches the session, so listing the kernel
  would only risk loading it twice.
- **No directory keys.** Agents, commands, skills and plugins are found by
  convention.
- **MCP servers** use the `mcp` key. The seed declares none: a documentation
  MCP is a project choice, and `research-scout` works from plain web fetch.

## The plugin and the hook core

`.opencode/plugins/cypress.ts` is a thin envelope over the three Python hook
cores in `.opencode/hooks/`, the same files Claude Code runs
([ADR-0024](../../docs/decisions/adr-0024-one-hook-core-per-session-residency.md);
SPEC-0003, the `OPENCODE_*` contracts). The cores own routing, the session
ledger, status and shell policy. The plugin supplies OpenCode's handoff and
recovery instructions and writes no files.

- **Route.** On each prompt it runs `route-hook.py` and adds the core's text to
  the session as a synthetic message with `resume: false`, ahead of the user's
  prompt, which it leaves unedited. Without `resume: false` a synthetic message
  starts a model call of its own.
- **Status and reminders.** On the first nonempty user prompt for a session in
  this plugin instance, `status-hook.py --source=startup` resets its ledger
  before routing. The plugin serializes prompts within each session. The
  shared route core can then use `seen:` reminders until a refresh or reset.
  Reloading the plugin starts fresh. If the status core fails or reports a
  reset error, routing omits the ledger key so the core gives a full route.
- **Bounded execution.** On the permission hook, for a shell command, it runs
  `bound-hook.py`. A command the core refuses is denied through the host with
  the core's reason as the message, byte for byte, so the model reads the
  reason and can re-issue the command in bounded form
  (`toolcraft.bounded-execution`).
- **Persistent work.** For shell and edit resources the host submits,
  the permission hook checks the shared [write guard](../claude-code/README.md#persistent-work).
  A refusal, missing guard or timeout of that check denies the action.
  Other actions keep the effect the host decided.
- **Child sessions.** The plugin counts the `parentID` links above a session
  and passes that depth; the core gives a child session nothing. When the host
  cannot identify the session, the usual route and status cores run without
  a depth. Only a confirmed parent receives the compose kernel, handoff
  guidance or recovery checklist.
- **Failure.** Missing context cores and timeouts supply no context.
  A failure of the bounded-command check leaves the write check in force.
  Each hook registers independently, so a hook the host lacks leaves the
  others working. `install.sh opencode --check` names a
  missing core or plugin. The kernel's own FIRST MOVE is the route-first floor
  without the plugin.

The plugin imports only the host's bundled `@opencode/plugin` and `node:`
built-ins. On OpenCode 2.2.6 it loaded with no install step and no network;
the route and status texts arrived byte-identical to the cores' text, a child
session got nothing, and a refused shell command was denied with the core's
reason, which the model reported.

Why the injection is a synthetic message: on 2.2.6, editing the prompt text in
the prompt hook has no effect, and a keyed instruction entry reaches the model
in the system section, where a changed value would change the cached prefix. A
synthetic message is appended history and leaves the prefix alone.

### Recovery after compaction

The `compaction` session hook asks the orchestrator's summarizer to preserve
the request, permissions, decisions, open questions, protocol step, paths,
worker IDs, handbacks and checks. OpenCode can prepare a summary in advance
or abandon it. This hook never resets routing. A provider's native compaction
may skip or ignore the guidance.

The plugin subscribes to `session.compaction.ended` through
`ctx.event.subscribe`. Success marks that session for recovery. On the next
primary `context` request or user `prompt`, whichever arrives first, it runs
`status-hook.py --source=compact` once. The parent gets the compose kernel
when applicable, fresh status and a checklist for reopening current
instructions, reconciling handbacks and checking the role. The next routed
prompt gets a full route. An idle session stays idle until work resumes.
For an automatic continuation the plugin also inserts these messages into
the request already being prepared. All synthetic calls use `resume: false`.

The checklist includes up to 32 recent local Markdown paths observed by
`tool.hook("execute.after")` on successful orchestrator `read` and `skill`
calls. The plugin keeps only names in memory per session, rechecks paths
before listing them and drops the record on session deletion or plugin reload.
It omits links, nested checkouts, external files and hidden paths except
`.opencode/skills/`. Shell reads and implicit rule loads can be missing.
Reopen the files that apply in the current scope. Unlike Claude Code's
recovery hook, this adapter cannot restore file bodies or verify the loaded
role against a newly composed one.

**Manual fallback.** If the completion stream was unavailable, arrived late
or was lost across a restart, put this exact line first in a normal parent
prompt and follow it with the task on the next line.

```text
CYPRESS restore after compaction
```

The plugin recognizes the line locally and leaves the prompt intact. It
needs the prompt hook and a confirmed parent. Without the context hook,
automatic recovery also waits for a prompt. The plugin cannot guarantee
delivery before an in-flight continuation if the event arrives late.

## Install

```sh
/path/to/cypress/install.sh opencode
```

The installer places the files in the table above, scaffolds `docs/graph/`,
and prints one line saying the adapter targets OpenCode 2 and runs as
`opencode2`. It and every script it places need Python 3.14 or newer
(SPEC-0005 §5); with none on `PATH` it refuses before writing anything. The
plugin runs the cores on the interpreter the installer found.

### Re-installing over an earlier opencode plant

A plant installed by an earlier seed holds agent files named
`<digits>-<name>.md` with a `tools:` list, which OpenCode 2 drops without a
diagnostic, a top-level `subagent_depth`, and no plugin. Re-running
`install.sh opencode` moves each old agent file to a timestamped backup beside
it, so a plant's edit survives there, writes the native agents, replaces
`opencode.json` with a backup, naming each key the plant's file had and the
new one lacks (edited host settings upgrade by graft, which keeps the file),
and places the plugin and the cores. The installer neither detects nor branches on OpenCode 1. Observed on 2.2.6 over a
plant installed by 8.3.2: the re-install succeeds, the host then lists every
agent with no warning, and `--check` is green.

### `--check`

`install.sh opencode --check` writes nothing and needs no OpenCode 2. It
exits non-zero, naming the file and the remedy, for an agent or skill
projection that differs from what the installer would place (a file in the
earlier numbered shape included, and a model-map edit not yet re-run), an
`opencode.json` in the earlier shape, a missing plugin, a missing or
unusable hook core, and an agent whose loaded prompt lacks a rule that must
reach its role (`tools/delivery_rules.py`, run from the seed; today the
restraint rule of `skill.test-first` for the architect, the tester and the
reviewer, and its default of no new test for those three and the
implementer), and an agent whose loaded prompt still carries a sentence that rule
retired (the same tool's `FORBIDDEN` table). It also fails on a lead whose launch list differs from the roster
(remedy: `install.sh opencode --recompose-agents`) and on a plant charter
that names a tool the permission table lacks. For the earlier `opencode.json` it names both remedies: outside a
graft, re-run `install.sh opencode`, which replaces the file and keeps a
backup; inside a graft, which keeps the plant's file, merge the seed's
`integrations/opencode/opencode.json` into it in Phase 3, where
`graft.gate.kept-deltas` names the lines it still lacks.

### Compose-kernel plants

With `--kernel-mode compose`, OpenCode still reads the team's own `AGENTS.md`.
At parent startup and recovery the plugin also supplies the complete
`.opencode/hooks/cypress-kernel.md` when `.cypress/seed.json` at that install
root records exactly `"kernel_mode": "compose"`. A leftover bootstrap is
ignored after a mode change. The file must be valid UTF-8 and at most
8,200 bytes. Only this bootstrap may link to the seed's `core/AGENTS.md`
under `--symlink`. Missing or unsafe files leave the project's instructions
in place. Run `install.sh opencode --check` to check the installed copy.

## Slash commands

Every protocol whose node declares `command: true` becomes one generated file
in `.opencode/commands/`, a short pointer into its
`docs/graph/protocols/<name>.md` node, the single home. The other hosts get
the same roster ([host capability matrix](../../documentation/host-capability-matrix.md#slash-commands)).
The user-sovereign meta-loop protocols (`graft`, `grow`, `harvest`) carry no
`command:` field and are commands on no host. That OpenCode 2 lists the
generated commands is not verified live.

## When both Claude Code and opencode are present

The installer keeps one kernel body for both: `CLAUDE.md` and `AGENTS.md` hold
the same text, one the real file and the other a project-local symlink or an
identical copy, so the two hosts cannot drift. OpenCode 2 reads `AGENTS.md`
(documented), so the seed relies on no `CLAUDE.md` fallback, and outside
compose mode the shared body makes the question moot. The lead plays the
orchestrator on both: on Claude Code through its output style, on opencode as
the default agent (below).

## The lead plays the orchestrator

The owner decided on 2026-11-10 that opencode's lead plays the orchestrator
and that the orchestrator is the default agent. A new session therefore starts
in `orchestrator`, a `primary` agent whose instructions are the charter
followed by its always-loaded nodes, and the user can switch agent as usual.
Two costs come with it, both accepted in that decision:

- **The host's coding prompt.** On OpenCode 2 an agent with its own
  instructions replaces the host's built-in prompt for that agent, so the
  orchestrator runs without it. The host's `build` agent keeps it, one switch
  away.
- **The always-loaded budget.** The orchestrator's text is the main session's
  system prompt on every session, 67,131 bytes in all against the 41,600-byte
  budget. `EAGER_EXEMPTIONS` in `tests/seed-lint.py` records it as a debt that
  may only shrink, as Claude Code's output style is.

## Differences from Claude Code (defects to close)

The [host capability matrix](../../documentation/host-capability-matrix.md#defects-to-close)
is the one home of each difference, its evidence and what would close it:

The worker-continuation guard is still absent. The
[recovery bridge](#recovery-after-compaction) has partial read coverage and
depends on event timing. Effort stays the user's choice through the model
map's `#<variant>`, as it does on Prime Agent.

## Live verification

On the installed 2.2.6 binary an isolated `debug agents --standalone` probe
loaded the plugin and registered the hooks. A local harness invoked the
registered prompt callback with a temporary host session, linked install,
real cores and synthetic inputs. It observed the compose kernel, explicit
recovery and a repeat-route reminder. No model was called. Automatic
compaction and current-request delivery are covered by fixtures against the
bundled API shapes. Their end-to-end model behavior remains unverified.

The gate needs neither OpenCode 2 nor a network. The plugin's suite has two
halves: the structural checks always run, and the fixture cases load the plugin
under `bun` against a stub host. Where bun is absent the fixture half prints
`SKIPPED-PART`, and the gate summary names the suite as passed in part. The
seed's CI workflow has a job of its own, `opencode-plugin`, that installs one
bun release checked against a recorded checksum and runs the suite with
`CYPRESS_REQUIRE_BUN=1`, so a missing bun fails it. That job has not yet run
on GitHub; the cases passed under bun 1.3.14 when run by hand. The job is the
seed's and reaches no plant.

What the adapter holds on a
running release is re-verified by hand with the seed-only procedure
[`opencode-live-verification.md`](../../docs/skills/opencode-live-verification.md);
a matrix cell for opencode rises only on an observation recorded there.
