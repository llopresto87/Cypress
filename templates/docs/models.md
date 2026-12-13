<!-- Placed once by install.sh when missing; the plant owns it from then on.
     An unfilled row means "inherit the caller's model", so the graft audit
     discloses an unfilled map and passes it (graft.gate.scaffolds). -->

# Model map

This page names the model this plant runs for each model class and effort,
on each host that can choose one. It is the one home of that choice
(`delegation.model-map`): nodes, protocols and briefs name the class and the
effort, and read the model here. Agents run only the models this page lists.

An agent's `model:` field holds one of four aliases, and each reads one row
below: `opus` the authoring row of the agent's effort, `sonnet` the
investigation row of its effort, `haiku` the investigation-low row whatever its
effort, and `inherit` no row, so the agent runs on its caller's model. Claude
Code reads the alias itself and picks the version, so it has no column here.

## Providers

The providers this plant runs, one per line: `<provider>`.

## Map

Write each selector as the host's catalog prints it: on Prime Agent, the
`.selector` that `rlm.find_models("<name>")` returns; on opencode, the
`provider/model` string, optionally ending in `#<variant>` to name the
model's variant for that row's effort, on a model that has one. A `-` cell, or a row still holding its placeholder,
means "inherit the caller's model": the spawn omits the model and its routing
evidence records `model: inherited (map row unfilled)`. A filled selector that
does not resolve stops the spawn, which reports it.

| Class | Effort | Prime Agent | opencode |
|---|---|---|---|
| authoring | high | `<provider/model-id>` | `<provider/model-id>` |
| authoring | medium | `<provider/model-id>` | `<provider/model-id>` |
| authoring | low | `<provider/model-id>` | `<provider/model-id>` |
| investigation | medium | `<provider/model-id>` | `<provider/model-id>` |
| investigation | low | `<provider/model-id>` | `<provider/model-id>` |

High-effort steps run in the authoring class, so the map has no
investigation-high row.

## Codex

Use the model IDs offered by the owner's Codex session. A missing table,
placeholder or dash inherits the caller's model. Select the row for the
step and pass its model and reasoning effort when spawning. A filled
selector that cannot be used stops the spawn. Earlier plants can add this
section without changing the OpenCode and Prime Agent table.

| Class | Effort | Codex |
|---|---|---|
| authoring | high | `<model-id>` |
| authoring | medium | `<model-id>` |
| authoring | low | `<model-id>` |
| investigation | medium | `<model-id>` |
| investigation | low | `<model-id>` |

## Billing and cache lifetime

The owner's answers, asked with the plant facts (`grow.plant-facts`). Each
line holds the value the owner gave; the settings themselves live in the
host's configuration (`integrations/claude-code/README.md`, prompt caching),
and this page records what was chosen and for which billing.

- Billing: `<subscription | usage credits | API key | cloud provider>`
- Lead cache lifetime: `<default | 1h>`, written by `install.sh claude-code --prompt-cache-ttl 1h`
- Worker cache lifetime: `<5m | 1h>`, the `subagentPromptCacheTtl` setting the resume guard reads
- Token usage: `<on a host other than Claude Code, where the lead reads each spawn's usage JSON for brief.py --tokens>`

## When a model changes

Edit the row, then re-run `install.sh opencode` so the opencode agents pick it
up. Codex and Prime Agent read this page on each spawn.
