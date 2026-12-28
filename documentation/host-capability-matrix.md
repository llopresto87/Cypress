# Host capability matrix

"Tool agnostic" describes the *method*: the same kernel, protocols, skills,
and agent charters apply on every adapter. It does not describe
*enforcement*: five adapters read the same source files through five very
different mechanisms, and some of those mechanisms silently drop a
guarantee the source frontmatter claims. This document keeps three things
distinct that a single "supported / not supported" table would blur:

- **Method parity**: does the adapter carry the same protocols, skills,
  and agent charters? (Yes, on all five, one of them frozen, see Support
  tiers. `install.sh`'s five `install_*` functions place or project the
  identical seed sources.)
- **Artifact parity**: does the adapter's *projection* of a source file
  preserve every field (frontmatter included)? (No. Codex and GitHub
  Copilot both drop fields the source carries; see "model selection" and
  "tool allowlists" below.)
- **Enforcement parity**: when a frontmatter field claims a bound (a tool
  allowlist, a recursion depth, a model class), does the *harness itself*
  hold the line, or does holding it depend on the model reading and obeying
  prose? This is the honesty distinction `docs/decisions/adr-0003-enforcement-layering-honesty.md`
  draws for Claude Code alone (**hard** = the harness refuses, **soft** = a
  contract or a tool refuses (lint plus prose plus the brief), **detective** =
  asserted post-hoc from named evidence a person reads, **judgment** = a named
  agent or person decides and no tool can), extended here across all five
  hosts.

Every cell below is one of exactly six classes, with one deliberate
exception: the Effort override row uses `not recorded` where whether the host
reads the field at all has never been confirmed either way (footnote 6). The
six classes are not a second vocabulary: they are ADR-0003's labels split by
*why* a host lands where it does, because one "supported / not supported"
column would blur a missing feature, a lossy transform, and a field the
harness never reads. The right-hand column says which ADR-0003 label each
class is.

| Class | Meaning | ADR-0003 |
|---|---|---|
| **mechanically enforced** | The harness itself reads this and holds the bound at runtime, or automatically fires the mechanism (a wired hook). A hook that only injects text fires on its event and holds nothing. | `hard` where the harness holds a bound; `not a control` where a wired hook only fires and injects text (the Session-start, Routing and Status hook rows) |
| **observed** | Works as described, verified against the source/docs cited, but through a different mechanism than the reference case: not weaker, just not the same shape (e.g. Prime Agent's roster). | `hard` where the host's own primitive holds it, `soft` where the agent does; the row below says which |
| **projected** | The seed generates a host-native artifact from the universal source (a transform), and the *projection step* is what to trust, not the source file directly. | `hard` over the generated artifact where the host honors it; each row names what the transform drops and any condition on it being installed at all |
| **brief-enforced** | Nothing in the harness reads this field; it holds only if the spawned worker's brief carries it and the model follows it. | `soft` |
| **degraded** | The capability exists but delivers materially less than the reference case, on the same host, because of a field mismatch or a projection choice, not because the host lacks the feature outright. | `soft` |
| **unsupported** | No equivalent ships for this host at all. | none: the bound is not held on this host |

No cell is `detective` or `judgment`, because this table asks one question only:
does the harness hold the bound at runtime. The seed's `detective` and
`judgment` controls (the deliver-time attribution assertion, the gate tables in `graft`,
`grow` and `harvest`) are host-independent, and each is classed in its own
node.

Source for every `install_*` function: `install.sh`. Each adapter's `README.md` points to the settings,
extension or `hooks.json` that wires its hooks. Version measured:
manifest.json's current version at the time of this pass (see the
Measurements section). An opencode cell rises only on an observation made on a
running OpenCode 2 release by the live procedure
(`docs/skills/opencode-live-verification.md`), and its evidence line names
that release; documentation and fixture runs hold or lower a cell. The cells
below were last observed on OpenCode 2.2.6
(`integrations/opencode/verified-version`). Codex CLI cells describe
the shipped adapter and the upstream contract for
[Codex CLI 0.174.0](https://github.com/openai/codex/releases/tag/rust-v0.174.0).
An offline probe by the owner registered 20 CYPRESS role choices in
`codex debug prompt-input` and listed 16 base skills and the pending hook
trust in `skills/list` and `hooks/list`. That probe predates the command
skills. Live delegation and hook activation remain unverified.

## Support tiers (ADR-0009)

A tier is a maintenance commitment. `install.sh` holds the assignments,
and `tests/seed-lint.py` checks the installer dispatch against them.
`install.sh all` installs the first-class and supported hosts. Name
`github-copilot` explicitly to install the frozen adapter, which prints a
`DEPRECATED` notice. [ADR-0009](../docs/decisions/adr-0009-host-support-tiers.md),
[ADR-0033](../docs/decisions/adr-0033-opencode-first-class-on-opencode-2.md),
[ADR-0040](../docs/decisions/adr-0040-codex-cli-first-class.md)

| Tier | Hosts | What the seed commits to |
|---|---|---|
| `first-class` | `claude-code`, `opencode`, `prime-agent`, `codex` | Feature parity is the target. A feature that ships on one is owed to the others, or its absence is recorded as a defect to close. opencode means OpenCode 2 only. |
| `supported` | none | The tier stays defined; no host sits in it. |
| `frozen` | `github-copilot` | Still installable by name, with a `DEPRECATED` notice. No new features; the existing tests run as regression. |

A feature that ships on one first-class host is owed to opencode: through the
host's own mechanism where OpenCode 2 holds it, through a thin envelope over
the shared hook core where only its plugin API does. Codex follows the same
parity commitment through its native project surfaces and brief contract.
The remaining differences are recorded below. A harvest generalises a feature for the first-class
hosts and targets no frozen host.

## The matrix

| Capability | Claude Code | opencode | Codex CLI | GitHub Copilot | Prime Agent |
|---|---|---|---|---|---|
| Root kernel loading | mechanically enforced | mechanically enforced¹² | mechanically enforced¹² | mechanically enforced | mechanically enforced |
| Specialist discovery/registration | mechanically enforced | projected | projected | projected | observed |
| Delegation mechanism | mechanically enforced | mechanically enforced | mechanically enforced | unsupported | mechanically enforced |
| Recursion bound | brief-enforced¹ | mechanically enforced | brief-enforced⁹ | unsupported | mechanically enforced² |
| Tool allowlists | mechanically enforced | projected | brief-enforced | projected | brief-enforced |
| Model selection | mechanically enforced | mechanically enforced⁷ | brief-enforced | unsupported | brief-enforced |
| Effort override (agent-frontmatter `effort:` key) | mechanically enforced | not recorded⁶ | brief-enforced⁶ | not recorded⁶ | brief-enforced⁶ |
| Session-start hook | mechanically enforced | observed | projected¹⁰ | projected³ | mechanically enforced |
| Routing hook | mechanically enforced | mechanically enforced | projected¹⁰ | projected³ | mechanically enforced |
| Status hook | mechanically enforced | mechanically enforced | projected¹⁰ | projected³ | mechanically enforced |
| Per-session injection dedup | mechanically enforced | unsupported⁸ | projected¹⁰ | degraded³ | mechanically enforced⁵ |
| Pre-tool guard | mechanically enforced | mechanically enforced | projected¹⁰ | unsupported | unsupported |
| Protocol commands | mechanically enforced | mechanically enforced | projected¹¹ | mechanically enforced | mechanically enforced |
| Always-applied instructions | mechanically enforced (66 740 B, recorded exemption) | mechanically enforced (66 740 B, recorded exemption) | mechanically enforced (static surface below)⁴ | mechanically enforced (30 342 B) | mechanically enforced (19 034 B) |

¹ The leaf/coordinator split (who holds the spawn tool at all: `Agent` on Claude Code, `Task` accepted) is read by the
harness from each agent's `tools:` line, and ADR-0003 classes that read
`hard` for what the harness reads and nothing wider. What the split leaves
open is recorded in the [leaf spawn row of the enforcement table](../DOCUMENTATION.md#enf-leaf-cannot-spawn).
The *numeric* `max_spawn_depth`
ceiling is not read by the harness at all; only `agent-lint.py --lint`
checks it statically. The host's own nesting limit on subagents spawning
subagents is a separate, harness-held ceiling that the seed does not set
([`delegation.bounds`](../core/method/delegation-bounds.md#delegation-is-bounded)). The cell reflects the
numeric ceiling, since that is what "recursion bound" asks for a coordinator
that does hold the spawn tool.

² Real runtime ceiling (`RLM_MAX_DEPTH`), but its **default is 2**, one
short of the seed's deepest chain (3), and it is not settable from a
committed project file; see below.

³ Real hook point, but only installed when `.claude/settings.json` is
absent (both are read by VS Code), and it is a Preview API.

⁴ A ceiling, computed by `check_eager_surface()` from the seed kernel,
agent descriptions and base skill descriptions. That static estimate excludes
command-skill descriptions and the context supplied by trusted `SessionStart`
hooks. Actual context residency remains unmeasured.

⁵ Through the shared hook core: `route-extension.ts` runs the same
`route-hook.py` Claude Code runs, from `.prime/agent/hooks/`, and passes the
session id the host's session manager gives. When the host gives no id, the
core injects in full on every prompt (see "Per-session injection dedup"
below).

⁶ Codex CLI projects no `effort:` key. A brief may request an effort
and the caller can pass it where the spawn tool exposes an override. Whether
GitHub Copilot reads an `effort:` key from agent frontmatter is unverified
(`docs/specs/SPEC-0005-cycle-economy.md` §6, "Effort";
`core/method/delegation-model-classes.md`, `delegation.effort`). On opencode
the installer places no `effort` key; the effort travels as the model map
cell's `#<variant>`, which OpenCode 2.2.6 registers, and whether the provider
applies it is not verified live. "not
recorded" is not one of the six classes above: it names an open question, not
a confirmed capability gap, so no cell here reads "unsupported" on the
strength of a guess. Prime Agent takes the effort per spawn as
`rlm.spawn(..., thinking=<effort>)`, and its overlay tells the parent to pass
the brief's effort there (`integrations/prime-agent/APPEND_SYSTEM.md`), so that
cell is brief-enforced. Whether Claude Code itself offers a per-spawn override on
top of the frontmatter key is likewise not recorded
(`integrations/claude-code/README.md`, "Effort").

⁷ Once the plant's model map row is filled. An unfilled row projects no
`model:` line, and the agent runs on its caller's model.

⁸ The plugin passes the session id to the same `route-hook.py`, and fixtures
hold the ledger, but no live run has yet sent a second prompt in one host
process. A cell rises only on a live observation (ADR-0033), so the class
stays **unsupported**. The owner closed the item on 2026-11-10 and chose not to
run the live check (check 7 of the live procedure); a later release may run it
(see "Per-session injection dedup" below).

⁹ The row describes the seed's role depth and delegation allowlist.
Codex has its own runtime limits. In 0.174.0 the `agents.max_depth` setting
applies to the V1 backend. The seed sets no CLI depth override.
[Codex CLI 0.174.0 configuration schema](https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/core/config.schema.json)

¹⁰ Project scope and hook trust govern activation. The cells describe
projected wiring and shared-core behavior. Live delivery remains unverified.
[OpenAI hook documentation](https://developers.openai.com/codex/hooks)

¹¹ Codex projects protocol commands as native skills with `$cypress-`
names. [OpenAI skill documentation](https://developers.openai.com/codex/skills)

¹² Default root file loading is mechanical. Compose-mode kernel delivery
uses a projected hook on these hosts. See the evidence below.

## Per-capability evidence

### Root kernel loading

In the default mode every adapter reads its kernel file by host convention.
Compose mode keeps the team's root `AGENTS.md` and uses the delivery below.

- Claude Code: `CLAUDE.md` at the project root (`install_claude_code`,
  `place_kernel()` in `install.sh`).
- opencode reads `AGENTS.md`. In a plant stamped `kernel_mode: compose`,
  the plugin delivers `.opencode/hooks/cypress-kernel.md` during startup
  for the parent session. Live validation of the compose path remains open.
  [OpenCode integration](../integrations/opencode/README.md)
- Codex CLI reads `AGENTS.md` along the chain from the project root to
  the session's working directory, subject to the project instruction budget
  and the host's override precedence. In a plant stamped
  `kernel_mode: compose`, the trusted `SessionStart` hook also delivers
  `.codex/cypress-kernel.md`. Live validation of the compose path remains
  open. [OpenAI's AGENTS.md guide](https://developers.openai.com/codex/guides/agents-md)
- GitHub Copilot: **both** `.github/copilot-instructions.md` (Copilot's own
  convention) **and** `AGENTS.md` (which Copilot also reads) get the same
  kernel body (`install_github_copilot()` in `install.sh`).
- Prime Agent: `AGENTS.md`, auto-loaded through a separate context-file walk
  (`integrations/prime-agent/README.md`). Shares the identical byte-for-byte
  file with a co-installed Claude Code via `place_kernel`'s symlink-or-copy
  logic, so the kernel never forks between the two.

Root file loading is **mechanically enforced** by the host. Codex and
opencode compose-mode delivery is **projected** through their startup hooks.
Prime Agent and Copilot use the plant's own instructions in compose mode.

### Specialist discovery/registration

- **Claude Code: mechanically enforced.** `.claude/agents/*.md` is a
  native Claude Code convention; the harness registers it and spawns by
  name via `Agent` (`Task` accepted). When a file written mid-session is
  picked up is in
  [`delegation.harness-registration`](../core/method/delegation-bounds.md#a-specialist-is-spawnable-only-once-the-host-registered-it).
- **opencode: projected.** `render_opencode_agents()` in `install.sh`
  transforms every `docs/graph/agents/*.md` into
  `.opencode/agents/<callable name>.md` carrying only OpenCode 2's own fields
  (`description`, `mode`, `model`, `permissions`) and the composed charter
  body (`integrations/opencode/README.md`, "The native agent file"). The
  transform drops `effort`, `can_delegate`, `routing_triggers` and the graph
  fields, which the host does not read; it turns `tools:` and `delegates_to:`
  into host rules (see "Tool allowlists"). Observed on OpenCode 2.2.6:
  `opencode2 debug agents` lists all 20 seed agents under their callable names
  with the mode, the model and variant, and the rules as rendered, and prints
  no configuration warning. The earlier, verbatim projection registered
  nothing on that release, because a frontmatter `tools:` list voids the whole
  agent file there. The orchestrator is the default agent, so a new session
  starts in it (a session started in `orchestrator` on 2.2.6, with no
  configuration warning).
- **Codex CLI: projected.** `.codex/agents/<role>.toml` is a standalone
  custom-agent definition with `name`, `description` and composed
  `developer_instructions`. The role graph supplies the charter, its
  always-loaded nodes and the plant's adaptation through `agent_compose.py`.
  `install.sh codex --check` compares the installed projections with the
  graph. Start a fresh plant session after placement or recomposition.
  [Codex integration](../integrations/codex/README.md) ·
  [OpenAI subagent documentation](https://developers.openai.com/codex/subagents)
- **GitHub Copilot: projected.** `install_github_copilot`
  (`install_github_copilot()` in `install.sh`) transforms every `docs/graph/agents/*.md` into
  `.github/agents/<name>.agent.md` with rewritten frontmatter (a Python
  heredoc strips the universal frontmatter and re-derives `description:` +
  a Copilot-native `tools:` array; `model:` is dropped entirely, and there is
  no field for it in the generated file). VS Code's own custom-agent
  feature then discovers that directory natively. The *discovery* is real
  and host-native; what survives the transform is a subset.
- **Prime Agent: observed.** No static roster is enumerated at session
  start at all, by design. `agents/*.md` land as on-disk **brief
  sources**; the orchestrator composes a brief from one with
  `docs/graph/brief.py --charter` and spawns a child with
  `rlm.spawn(brief, name=...)` at the moment it is needed
  (`integrations/prime-agent/APPEND_SYSTEM.md`, "Delegation — recursive
  subagents, not a Task tool"). This is not a weaker version of
  registration: there is no "installed but not yet spawnable" lag the way
  there can be on Claude Code after a first install (opencode: not recorded)
  (`core/method/delegation-bounds.md`, `delegation.harness-registration`). It is
  a different mechanism verified to work, which is exactly what "observed"
  is for.

### Delegation mechanism

- Claude Code: the native spawn tool, `Agent` (`Task` accepted), granted only to 6 coordinator agents
  (`tools:` frontmatter). **mechanically enforced**: ADR-0003 `hard` for the
  grant the harness reads from the `tools:` line, and for nothing wider; what
  it leaves open is in the [leaf spawn row of the enforcement table](../DOCUMENTATION.md#enf-leaf-cannot-spawn).
- opencode: the host's own subagent tool. Which agents an agent may launch
  is its own rules: a charter with `Task` gets a rule denying every
  `subagent` launch and one allow per agent in its `delegates_to:`, and a
  charter without `Task` launches nothing. The lead's list also allows each
  agent the plant authored that passes the agent lint, generated from the
  roster at install (the owner's decision of 2026-11-11), and
  `install.sh opencode --check` reports a list that no longer matches. Every
  seed agent is on some list (the architect's names `legal`), and the seed's
  roster gate, `tools/roster-justification.py --gaps`, fails an agent no list
  names unless its frontmatter says `launched_by: none  # <reason>`. Observed on OpenCode 2.2.6: a
  coordinator whose rules allow only one agent was refused another by the host
  ("Permission denied: subagent"), and the allowed one ran. **mechanically
  enforced**, and the allowlist is held by the agent's own host rules rather
  than by a brief; Claude Code gets its bound through the agent type.
- Codex CLI provides a native subagent spawn tool that accepts a custom
  role. The parent supplies the CYPRESS brief. The host creates the worker
  context. **Mechanically enforced** for the native spawn mechanism.
  [OpenAI subagent documentation](https://developers.openai.com/codex/subagents)
- GitHub Copilot: `install_github_copilot()` in `install.sh` states it outright in a comment:
  "`Task` (subagent spawning) has no Copilot equivalent and is not
  projected." VS Code's "agent mode" is a user-driven persona switch, not
  one agent programmatically spawning another: **unsupported**.
- Prime Agent: the native `rlm.spawn()` primitive, a real recursive-subagent
  spawn with model selection and message-based handback
  (`integrations/prime-agent/APPEND_SYSTEM.md`): **mechanically
  enforced**.

### Recursion bound

- Claude Code: the harness reads each agent's `tools:` line and withholds
  the spawn tool from a leaf whose line does not list it. ADR-0003 classes
  that `hard` on this host, for the withheld tool and nothing wider; a leaf
  can still start work by other routes, which the
  [leaf spawn row of the enforcement table](../DOCUMENTATION.md#enf-leaf-cannot-spawn)
  records. The *numeric* `max_spawn_depth` on a coordinator is read by
  nothing at runtime; only `agent-lint.py --lint`
  checks it statically (`core/method/delegation-bounds.md`,
  `delegation.bounds`). **brief-enforced** for the number that matters.
  The host's own nesting limit on subagents spawning subagents is a
  separate, harness-held ceiling the seed does not set
  ([`delegation.bounds`](../core/method/delegation-bounds.md#delegation-is-bounded)).
- opencode: `experimental.subagent_depth` in `opencode.json` is the
  load-bearing key. The host defaults the depth to 1, at which a subagent
  launches none of its own, and the seed ships 3, the deepest chain;
  `tests/seed-lint.py` asserts the two agree (`integrations/opencode/README.md`,
  "opencode.json"). Observed on OpenCode 2.2.6: the key is accepted with no
  warning, three nested launches ran and a fourth was refused ("Subagent depth
  limit reached (3)"); the top-level
  `subagent_depth` an earlier seed shipped is omitted as an unsupported legacy
  setting. A leaf launches nothing, because its rules deny `subagent`.
  **mechanically enforced**: the host holds one depth for the whole session,
  the seed's deepest, and a coordinator whose own `max_spawn_depth` is lower is
  held to that number by `agent-lint.py --lint` only.
- Codex CLI **brief-enforces** the charter's role-specific depth and
  `delegates_to:` list. Codex runtime limits apply separately. See footnote 9.
- GitHub Copilot has no CYPRESS delegation mechanism. **Unsupported**.
- Prime Agent: `RLM_MAX_DEPTH`, default **2**, is a real runtime ceiling,
  but the seed's deepest chain needs 3, and the setting is a
  global/session/env dial, never a committed project file
  (`getRlmMaxDepth()` reads global settings only, per
  `integrations/prime-agent/README.md`). A team must raise it by hand
  (`/rlm-max-depth 3`, a global settings key, or `RLM_MAX_DEPTH=3`) to
  exercise the seed's deepest topology at all. **mechanically enforced**,
  with a caveat no other host has: the shipped default undershoots the
  seed's own requirement.

### Tool allowlists

- Claude Code: the native subagent feature reads the `tools: [...]`
  frontmatter and withholds from a spawned worker each tool its line leaves
  out. ADR-0003 classes that `hard` on this host, for the withheld tool and
  nothing wider: a worker can reach much of what its list leaves out through
  a tool it does hold, such as the shell, as the
  [tool allow-list row of the enforcement table](../DOCUMENTATION.md#enf-tool-allowlist)
  records. **mechanically enforced**.
- opencode: **projected**. The transform renders each charter's `tools:`
  as the agent's `permissions:`: a rule denying every action, then one allow
  per host action the tools map to in
  `integrations/opencode/tool-permissions.json`, with the host's `.env` guard
  restored after `read`; the host applies the last matching rule. A tool name
  the table lacks stops the install when a seed charter names it, and
  `tests/seed-lint.py` holds the seed's charters to the table. In a plant's own
  agent the tool is denied, a warning names the file and the tool, the rest
  installs, and `install.sh opencode --check` fails until it is fixed (the
  owner's decision of 2026-11-11). Observed on OpenCode 2.2.6: an agent with
  neither edit nor shell had its write tool removed by the host, and no file
  was created; all 20 agents' effective rules, read from the host's own
  listing, equal their charters' tools and `delegates_to:`. As on Claude Code,
  a worker granted the shell can reach through it much of what its list leaves
  out ([tool allow-list row](../DOCUMENTATION.md#enf-tool-allowlist)).
- Codex CLI **brief-enforces** the charter's tool allowlist and
  read-only duties. Workers inherit the parent session's sandbox and approval
  policy. [OpenAI subagent documentation](https://developers.openai.com/codex/subagents)
- GitHub Copilot: **projected**. The transform derives a real VS-Code-native
  `tools:` array per agent from the source allowlist (`install_github_copilot()` in `install.sh`):
  a fixed read-only baseline (`codebase`, `search`, `usages`,
  `findTestFiles`, `runCommands`) plus `editFiles` if the source grants
  `Write`/`Edit`, `runTasks` if it grants `Bash`, `fetch`/`githubRepo` if it
  grants `WebSearch`/`WebFetch`. VS Code does enforce this array. The
  granularity is coarser than the source (e.g. any `Bash` grant becomes the
  same `runTasks`), which is a fidelity loss on top of a real mechanism,
  hence "projected," not "degraded". The enforcement is real, the mapping
  is lossy by design and documented as such.
- Prime Agent: no per-role tool-restriction surface is shipped; a spawned
  `rlm.spawn()` child's actual capability set is whatever the discipline in
  `APPEND_SYSTEM.md` asks the parent to respect. **brief-enforced**.

### Model selection

- Claude Code: `model: opus` / `model: sonnet` in frontmatter is read
  natively by the spawn tool (`Agent`, `Task` accepted). **mechanically enforced**.
- opencode: opencode expects a `provider/model` selector, so the installer
  writes each projected agent's `model:` line from the plant's model map,
  `docs/graph/models.md`, at the agent's class and effort
  (`render_opencode_agents()` in `install.sh`; `integrations/opencode/README.md`,
  "The native agent file"). Observed on OpenCode 2.2.6: the host lists each
  agent's model, with the variant a `#<variant>` cell names. **mechanically enforced**
  once the map row is filled. An unfilled row projects no `model:` line, and the
  agent runs on its caller's model. `install.sh opencode --check` compares the
  placed projections with a fresh rendering, the `model:` line included.
- Codex CLI **brief-enforces** the model class. The caller reads the
  `Class | Effort | Codex` table under `## Codex` in `docs/graph/models.md`
  and uses a filled selector at spawn time. Without an explicit selection,
  Codex applies its configured subagent default or inherits the parent's
  model. CYPRESS role TOMLs omit a model pin. See
  [OpenAI's model resolution order](https://developers.openai.com/codex/subagents).
- GitHub Copilot: the transform (`install_github_copilot()` in `install.sh`) emits only
  `description:` and `tools:`; there is no `model:` line in the generated
  frontmatter at all; the field is dropped, not mismapped. **unsupported**.
- Prime Agent: the parent reads the class from the brief and the model from
  the plant's model map, `docs/graph/models.md`, resolves it with
  `rlm.find_models(...)` and spawns with `rlm.spawn(..., model=...)`
  (`APPEND_SYSTEM.md`, "Delegation"). A selector that does not resolve stops
  the spawn; an unfilled row inherits the parent's model and is recorded. Real
  mechanism, but it depends on the calling agent following that instruction on
  every spawn. **brief-enforced**.

### Effort override

- Claude Code: reads an `effort` key from subagent frontmatter (`low`,
  `medium`, `high`, `xhigh` and `max`; the level it accepts depends on the
  model), overriding the session's effort level for every spawn of that
  definition; a subagent
  with no `effort` key inherits the session's level. The seed ships only the
  three lower values in `agents/*.md`
  (`integrations/claude-code/README.md`, "Effort";
  `core/method/delegation-model-classes.md`, `delegation.effort`).
  **mechanically enforced**. This cell rests on the vendor page that
  `integrations/claude-code/README.md` cites until the fresh-install gate
  observes it. Whether Claude Code additionally offers a
  per-spawn override on top of the frontmatter key: not recorded.
- The brief records the derived effort under `delegation.effort`. The
  calling session passes it when its host exposes a per-spawn setting.
- Prime Agent: the parent passes the brief's effort as
  `rlm.spawn(..., thinking=<effort>)` on each spawn (`APPEND_SYSTEM.md`).
  **brief-enforced**.
- opencode: the installer places no `effort` key. The plant's map carries
  the effort as a cell's `#<variant>`, which OpenCode 2.2.6 registers; whether
  the provider applies it, and any per-launch effort, are **not recorded**
  (the subagent tool's observed input is the agent, a description and the
  prompt; a `model` field is documented and not run).
- Codex CLI has no seed-projected TOML effort override. The caller uses
  the brief on hosts that expose a spawn-time effort argument. Otherwise
  Codex resolves effort from its defaults. **Brief-enforced**.
  [OpenAI subagent documentation](https://developers.openai.com/codex/subagents)
- GitHub Copilot's handling of the `effort:` key is **not recorded**. See
  footnote 6.

### Prompt-cache lifetime

- Claude Code: the lead and worker lifetimes are host settings
  (`promptCacheTtl`, `subagentPromptCacheTtl`, v2.1.242 or later) and a
  subagent frontmatter key (`experimental: cacheTtl`, v2.1.248 or later);
  `FORCE_PROMPT_CACHING_5M=1` and `ENABLE_PROMPT_CACHING_1H=1` override or
  request; the lead defaults to one hour on a subscription within included
  usage, five minutes otherwise; workers default to five minutes. Defaults, precedence and when to change
  them: `integrations/claude-code/README.md`, "Prompt cache lifetime". The
  installer places the lead setting only on `--prompt-cache-ttl 1h`, and
  `resume-hook.py` reads the worker lifetime, counting an hour only when the
  worker's transcript shows a one-hour cache write. **documented**, not observed.
- opencode, Codex CLI, GitHub Copilot, Prime Agent: **not recorded**. On
  opencode the host can continue a finished child (the subagent tool with a
  `sessionID`, documented and not run), so the hazard `resume-hook.py` guards
  exists wherever the provider's cache has a lifetime (a
  [defect](#defects-to-close)).

### Session-start hook / Routing hook / Status hook

The context hooks supply the route-first pointer and router suggestions,
plus lifecycle status and code freshness at startup. The status path runs
`docs/graph/code-anchor.py --compare` to determine whether code moved since
canonize recorded its anchor. Codex prints the comparison state and points
to the command for affected paths. A missing or timed-out comparison gives
a line saying code facts are unverified. Prompt routing uses the graph
without running the anchor comparison.

- **Claude Code**: `UserPromptSubmit` → `route-hook.py` (routing hook,
  fail-open `|| true`); `SessionStart` → `status-hook.py` (status hook,
  fail-open); `.claude/settings.json`. Both are real, harness-invoked hook
  points (**mechanically enforced**), fail-open by design (a broken script
  degrades to no injection, never to a blocked prompt; that asymmetry with
  the pre-tool guard is deliberate, see below). Both are prompt- or
  session-scoped; whether either fires for a subagent's turn is in the
  [delegation node](../core/method/delegation-briefs.md#every-brief-carries-the-graph-discipline).
  The Claude adapter also requests a handoff at `PreCompact` and sends
  [recovery context](../integrations/claude-code/README.md#recovery-after-compaction)
  at `SessionStart` on compact. In the main session, `InstructionsLoaded`
  and `PostToolUse` (`Read`, `Skill` and supported local `Bash` reads)
  supply file references. Recovery flags changed or unverified revisions
  and lists sources from the recent plan and brief separately from reads. **Fixture-tested** with synthetic events. Live activation,
  summary quality and worker recovery remain unverified.
- **opencode**: `install_opencode()` in `install.sh` places the three cores
  in `.opencode/hooks/` and the plugin `.opencode/plugins/cypress.ts`, which
  the host loads by convention (`integrations/opencode/README.md`, "The plugin
  and the hook core"). On the host's prompt hook the plugin runs
  `route-hook.py` and adds its text as a synthetic message with
  `resume: false`, ahead of the prompt, which it leaves unedited. On the first
  prompt this host process sees for a session it first runs `status-hook.py`
  the same way. The plugin composes no text; a child session (one with a
  `parentID`) gets nothing. Observed on OpenCode 2.2.6: the plugin loads with
  no install step and no network, and both texts arrive byte-identical to the
  cores' text. Routing and Status hook: **mechanically enforced**, and, like
  Claude Code's hooks, they never block. Session-start hook: **observed**,
  because no session-start event runs the status core: the first prompt of a
  session in a host process does, so a new host process runs it again on a
  session it has not seen. The current plugin requests a handoff during
  compaction and handles `session.compaction.ended` by resetting status and
  routing state. It supplies recovery on the next continuation or prompt,
  including recent eligible Markdown references for the parent. These
  compaction paths have fixture evidence. Live delivery remains unverified.
- **Codex CLI: projected.** `.codex/hooks.json` wires `SessionStart`
  and `UserPromptSubmit` to `.codex/hook.py`. The adapter uses shared
  routing and ledger functions and reports status counts and the code-anchor
  state. `SessionStart` composes the parent orchestrator from the graph.
  On a `compact` start it adds a recovery checklist, verified recent
  Markdown read references and earlier route IDs when available. `PostToolUse`
  records supported literal Bash reads; `PreCompact` checks the reference
  ledger before the `SessionStart` handoff resets routing state. It emits Codex's
  `hookSpecificOutput.additionalContext` JSON and fails open. Project trust
  and approval of the definitions govern activation. Worker-marked events
  are skipped. The brief carries the worker's graph discipline. [OpenAI hook documentation](https://developers.openai.com/codex/hooks)
- **GitHub Copilot**: VS Code Agent Hooks (Preview) reuses Claude Code's
  own `route-hook.py` / `status-hook.py` scripts under `.github/hooks/`,
  wired via `.github/hooks/route.json` / `status.json`
  (`install_github_copilot()` in `install.sh`), **but only installed
  when `.claude/settings.json` is absent**, since VS Code also reads that
  file, and firing both would double-inject. It is also an explicitly
  Preview VS Code API; `status.json`'s own comment: "If this VS Code build
  does not emit SessionStart, the hook is inert." **projected**: real when
  present, conditional on install order and on a Preview feature being
  available in the editor build.
- **Prime Agent**: `route-extension.ts` subscribes to `before_agent_start`
  and runs `route-hook.py`, the core Claude Code runs, from
  `.prime/agent/hooks/`. `status-extension.ts` runs `status-hook.py` on the
  session events that can leave the model without context it was shown
  (`session_start`, `session_compact`, `session_tree`, `refine_complete`)
  and injects the result on the next prompt of that session, once. Neither
  extension composes text. A child session (`rlmDepth` above 0) gets
  nothing, and the route core skips a turn a person did not type. Both are real, natively
  auto-discovered (`.prime/agent/extensions/`, transpiled at runtime, no
  build step): **mechanically enforced**, and, like Claude Code's hooks,
  they never block: "a missing core, a timeout or any error injects
  nothing" (`route-extension.ts` header comment).

### Pre-tool guard

**Durable work paths.** The kernel requires project storage on every
host. A separate [write guard](../DOCUMENTATION.md#enf-durable-work)
covers Claude file tools and Bash, Codex Bash and `apply_patch`, and
OpenCode shell and edit resources exposed at permission evaluation.
These additions were checked with synthetic events. Project trust, active
hooks and the tools the host exposes govern actual enforcement. No write
interception is claimed for Prime Agent or Copilot.

Claude Code wires the execution and continuation guards through `PreToolUse`, on `Bash` → `bound-hook.py` and
`PreToolUse` on `SendMessage` → `resume-hook.py` (`.claude/settings.json`,
the cold-resume guard: [row](../DOCUMENTATION.md#enf-cold-resume-guard)).
The optional `ask-hook.py` on `Stop` and `AskUserQuestion` is inert by default.
Set `CYPRESS_ASK_CHECK=1` to try its [question reminder](../DOCUMENTATION.md#enf-ask-check).
It can misread punctuation or miss a prior reminder. It grants no permissions.
`bound-hook.py` is wired, like `resume-hook.py`, without the
`|| true` the context hooks carry, so that its exit 2 can turn away a matched
command that may hang the session. Every failure path inside the script exits 0,
so a fault in it lets the command through. It is a reliability guard, not a
control on what a session may do: it matches command words against a fixed
list, a call made by indirection passes, and it holds only on a host that
fires it. Its classes, `hard` for a matched command on this host and
`not a control` otherwise, are in the
[pre-Bash guard row of the enforcement table](../DOCUMENTATION.md#enf-pre-bash-guard).
**mechanically enforced** on Claude Code. Whether it fires on a
subagent's Bash calls is recorded in the
[delegation node](../core/method/delegation-briefs.md#every-brief-carries-the-graph-discipline).

- opencode: the plugin's permission hook runs the same `bound-hook.py` for a
  shell command, and a command the core refuses is denied through the host
  with the core's reason as the message, byte for byte; other actions keep the
  effect the host decided. A missing or slow core lets the command through,
  and `install.sh opencode --check` names it. Observed on OpenCode 2.2.6: a
  refused command was denied and the model reported the core's reason.
  **mechanically enforced** for the bound guard. No continuation guard ships
  (a [defect](#defects-to-close)).
- Codex CLI wires `PreToolUse` with matcher `^Bash$` to the shared
  `bound-hook.py`. A matched refusal exits 2 and reports its reason on
  stderr. **Projected** for the Bash guard. Project and hook trust apply.
  Worker-cache continuation is outside this guard. See the
  [OpenAI PreToolUse contract](https://developers.openai.com/codex/hooks#pretooluse).
- GitHub Copilot and Prime Agent ship routing and status hooks. The CYPRESS
  pre-tool guard is **unsupported** on these hosts.

### Protocol commands

- Claude Code, opencode, Prime Agent: `generate_slash_commands()` in
  `install.sh`, called from `install_claude_code()`, `install_opencode()` and
  `install_prime_agent()`,
  produces one command file per protocol node declaring `command: true`,
  into `.claude/commands/`, `.opencode/commands/`, and
  `.prime/agent/prompts/` respectively, the identical roster on all
  three. **mechanically enforced**. On opencode the class predates OpenCode 2,
  and that the host lists the generated commands is not yet verified live.
- GitHub Copilot: a separate but equivalent generator produces
  `.github/prompts/<name>.prompt.md` from the same `command: true` roster
  (`install_github_copilot()` in `install.sh`), discovered natively by
  VS Code Copilot Chat's `/` menu. **mechanically enforced**.
- Codex CLI projects each protocol marked `command: true` as
  `.agents/skills/cypress-<name>/SKILL.md`. Invoke the native skill by name,
  for example `$cypress-initialize`. The same graph protocol owns the workflow.
  **Projected**. [OpenAI skill documentation](https://developers.openai.com/codex/skills)

### Per-session injection dedup

Whether a later prompt in the same session is spared text an earlier prompt
already injected (SPEC-0003).

- **Claude Code**: `route-hook.py` keeps a session ledger under
  `.cypress/session/`, keyed on the `session_id` the host sends, and
  `status-hook.py` resets it on every `SessionStart`. A node already
  suggested this session is named by id, not repeated in full, with a full
  injection after each reset, every `REFRESH_EVERY` routed prompts, and on
  any doubt about the record. Class: **mechanically enforced**.
- **opencode**: the plugin passes the session id the host gives to the same
  `route-hook.py`, so the session would keep one ledger under
  `.cypress/session/` with Claude Code's rules. The plugin's fixture test and
  the core's ledger tests exercise this path. An isolated OpenCode 2.2.6
  harness invoked the loaded callback twice and received a reminder.
  Model-visible delivery remains unverified. A new host process resets the ledger on the first
  prompt it sees for that session. The current compaction fixture also
  exercises a reset after the host's compaction-ended event. The
  [recovery bridge](../integrations/opencode/README.md#recovery-after-compaction)
  keeps up to 32 successful Markdown read references in session memory.
  A late event may miss an automatic continuation. The explicit recovery
  prompt is the fallback.
  Class: **unsupported**⁸, held until a live observation.
- **Codex CLI: projected.** The adapter feeds Codex session events
  into the shared route ledger. A valid session ID lets it emit `seen:` on
  repeated routes and reset the ledger at session start. The adapter skips
  events without a valid session ID. See footnote 10.
- **GitHub Copilot**: it runs the same `route-hook.py`, but its envelope
  carries no `session_id`, so every prompt takes the full injection and no
  dedup is delivered. Class: **degraded**, and only where the hook is
  installed at all: the Routing hook row's **projected**³ condition applies.
- **Prime Agent**: `route-extension.ts` passes the session id from the
  host's session manager to the same `route-hook.py`, so the session keeps
  one ledger under `.cypress/session/`, and `status-hook.py` resets it after
  each session start, compaction, tree switch or refine. The rules are
  Claude Code's: a node already suggested is named by id on one `seen:`
  line, with a full injection after each reset, every `REFRESH_EVERY`
  routed prompts, and on any doubt about the record. Without a session id
  the core injects in full. Class: **mechanically enforced**. Over 47
  follow-up prompts in 22 real sessions, the text injected after the first
  prompt fell by 69% (cl100k). The model-kept `_cypress_surfaced` set and the
  overlay section that asked for it are retired.

### Always-applied instructions

What loads into every session or every skill invocation regardless of
routing: the eager surface that `check_eager_surface()` in
`tests/seed-lint.py` bounds. Re-measured for this pass by running that
function's own computation against current sources:

| Harness | Formula | Measured |
|---|---|---|
| Claude Code | kernel + agent descriptions + skill descriptions + orchestrator output style | 66 740 B (recorded exemption) |
| opencode | kernel + agent descriptions + skill descriptions + orchestrator charter (the default agent) | 66 740 B (recorded exemption) |
| Codex CLI | kernel + agent descriptions + base skill descriptions⁴ | 24 698 B |
| Prime Agent | kernel + skill descriptions + `APPEND_SYSTEM.md` overlay | 19 034 B |
| GitHub Copilot | kernel + agent descriptions + skill descriptions + pointer boilerplate | 30 342 B |

The component figures live in `check_eager_surface()` in `tests/seed-lint.py`,
their one home, and `check_published_figures()` beside it holds this table to
that computation: a cell that drifts from what the function computes fails the
gate and names both numbers.

Skills contribute their names and descriptions to discovery. Their bodies
load when invoked. The Copilot estimate includes the boilerplate in its
generated skill pointers. Claude Code carries the parent orchestrator through
an output style and opencode uses it as the default agent. These costs are
recorded in `EAGER_EXEMPTIONS`. Codex parent context supplied by trusted hooks
falls outside its static row above.
In 10.0.0 the Claude Code and opencode figures rose by 114 bytes, which are the `delegation.gap-remedy` text in `method.delegation`, which
the orchestrator always loads. A plant's own orchestrator adaptation adds its
body to the same surface in that plant; the seed's figure carries none.

### Role adaptation (10.0.0)

A plant's role adaptation (`docs/graph/_schema.md`, "Role adaptations";
[ADR-0039](../docs/decisions/adr-0039-role-adaptation-is-a-plant-owned-method-node.md))
reaches its role through the role's composed prompt, which
`docs/graph/agent_compose.py` builds on every host that composes one. This
section is not a matrix row: no host's delivery has been observed on a live
session yet, and the cells rise only on an observation.

- **Claude Code: projected.** `install.sh claude-code` composes the adaptation
  into `.claude/agents/<name>.md`, and an orchestrator adaptation into
  `.claude/output-styles/orchestrator.md`. A finding stops the install before
  it publishes, and `--check` names a stale projection.
- **opencode: projected.** `install.sh opencode` composes it into the agent's
  body in `.opencode/agents/`, the same bytes as Claude Code's body.
- **Prime Agent: brief-enforced.** A child receives its role's composition in
  the `## Your charter` section of `brief.py --charter`. The parent receives
  the orchestrator's composition through `status-hook.py
  --role-context=orchestrator`, which only `status-extension.ts` passes, for a
  session that reported depth 0, at every reset event the status text follows.
- **Codex CLI: projected.** The role's TOML `developer_instructions`
  contains the adaptation after the charter and always-loaded nodes. The
  parent receives the effective orchestrator through trusted `SessionStart`.
  [ADR-0040](../docs/decisions/adr-0040-codex-cli-first-class.md)
- **GitHub Copilot: unsupported.** The frozen adapter sits outside the role
  adaptation support boundary.

A running session keeps the prompt it loaded on every host: start a new
session after a recompose (Prime re-injects at its reset events).

## Defects to close

Each first-class host is owed what another holds
([ADR-0033](../docs/decisions/adr-0033-opencode-first-class-on-opencode-2.md),
[ADR-0040](../docs/decisions/adr-0040-codex-cli-first-class.md)),
so each remaining difference is recorded here, its one home, with what would
close it. The adapter README lists them by name.

| Host | Difference | Where it shows | What would close it |
|---|---|---|---|
| opencode | No worker-continuation guard. The host can continue a finished child (the subagent tool with a `sessionID`, documented and not run), so the prompt-cache hazard exists wherever the provider's cache has a lifetime. `resume-hook.py` reads Claude Code's transcript layout and cache settings, so the shared core cannot decide on opencode's input as it stands. | Pre-tool guard; Prompt-cache lifetime | A core input contract carrying the child's last-activity time and the provider's cache lifetime, then a third branch in the plugin |
| Codex CLI | Role tool limits, delegation allowlists and depth travel in the brief. The parent controls the sandbox. | Recursion bound, Tool allowlists | A host-scoped role control that enforces the charter's actual restrictions |
| Codex CLI | The Bash guard and post-compaction recovery ship. The read observer covers supported Bash reads. The worker-cache continuation guard and Claude Code's pre-compaction summary request are absent. | Pre-tool guard, Session-start hook | Equivalent host surfaces for guarded continuation and pre-compaction summary instructions |
| Prime Agent | No pre-tool guard: Claude Code and opencode refuse a matched shell command through `bound-hook.py`; Prime Agent's extensions cover routing and status only. | Pre-tool guard | Owner decision D4 in [`docs/plans/owner-decisions-8.4.0-opencode-2.md`](../docs/plans/owner-decisions-8.4.0-opencode-2.md): a tool-call hook in Prime Agent's extension API that can refuse, and a third envelope over `bound-hook.py` |

The owner accepted the opencode and Prime Agent differences on
2026-11-10. The worker-continuation gap remains for opencode, and the
missing Bash guard remains for Prime Agent. Two items are not defects. The per-session
dedup check is closed without a live run. Effort stays the user's choice: the
installer writes a model-map cell's `#<variant>` into the agent, as it writes
Prime Agent's map cell for `thinking`, and neither the seed nor the matrix claims
the provider applies it.

## Measurements

Re-run to reproduce, from the seed root:

```sh
# Read the bytes loaded on every session from the same linter that checks them.
python3 -IB - <<'PY'
import runpy
lint = runpy.run_path("tests/seed-lint.py")
print(lint["eager_surfaces"](lint["KERNEL"].stat().st_size))
PY
python3 tests/seed-lint.py   # in the seed itself: fails loudly if any harness
                             # exceeds its budget/exemption, silent otherwise

# Codex adapter check against an installed plant, with synthetic hook input
# Use a scratch plant for a rehearsal.
./install.sh codex --project-dir "$PLANT" --check

# selective placement of library, tool and stack-keyed skill pages
grep -n 'place_expertise' install.sh   # (SPEC-0001 §6)
```
