<!--
Template: prompts/growth-coverage-record.md
The canonical schema of the growth coverage record: the artifact that
makes protocols/grow.md's completeness contract
(grow.completeness-contract) mechanical instead of a matter of judgment,
and that lets any later session ask a plant what growth covered,
and what it deliberately left alone. It is written where it survives and
in a shape a linter reads, so a collection nobody looked at stays
distinguishable from one a project genuinely has no evidence for.

Who fills it: the orchestration chat itself, not a spawned worker.

Where it lives: tracked, beside the plant's seed stamp:

    .cypress/coverage.json

Not `.cypress/growth/`, which is the run's transient scratch and stays
gitignored; not `docs/graph/`, which is the plant's own knowledge. The
coverage record is a fact about the seed's work on the plant, so it
lives with the seed's other plant-side state. It is committed,
because its whole purpose is to outlive the run that wrote it.

Discipline: protocols/grow.md (grow.completeness-contract), the
tool that reads it (tools/growth-audit.py), protocols/graft.md
(Phase 5 and the Phase 7 coverage gate).
-->

# Growth coverage record: the schema of `.cypress/coverage.json`

## The loop this record serves

```text
inventory  ->  plan  ->  growth/graft  ->  lint --+
                                                  |
    ^                                             |
    +---------- repeat while findings remain -----+
```

**Inventory** is what the growth scouts found the project to be made
of. **Plan** turns each inventory item into the artifacts growth owes it, and
records whether the item needs upstream documentation retrieved from the open
web. **Growth** authors them. **Lint** (`tools/growth-audit.py`) checks each
planned artifact appeared and is not a scaffold. A finding names a row still
owed, so the cycle turns again; growth ends only on a green gate.

## The four kinds of row

Three of them are derived from somewhere other than this file, two from the
SEED and one from the plant's own graph, so a row cannot go missing by being
left out, and a graft to a newer seed adds rows the plant does not yet answer,
which is exactly how "grafted is not grown" becomes visible:

- **collections**: one row per knowledge collection the installer creates
  (every directory and leaf of the seed's `templates/docs/**`, each runbook
  counted separately);
- **agents**: one row per roster agent that declares `plant_knowledge:`, the
  collections it must be able to read before it can do its job on this project
  at all. This is the row that answers "does `ui-ux-designer` have any design
  material here, does `legal` have any corpus, does `implementer` have library
  pages for the stack it is about to write against";
- **experts**: one row per project-specific expert the plant's own graph
  carries: every agent under `docs/graph/agents/` that is not `origin: seed`,
  plus any an inventory row names. Growth is supposed to end with the experts
  this project needs and the base roster does not have (the rarer half of the
  evidence ledger's §9, the signal a node could not answer), and this row is
  what makes that checkable, including an expert authored into the graph but
  not projected into the harness: it is on disk and unspawnable, because the
  host reads its roster from the projection directory when a session starts;
- **inventory**: one row per item the scouts found, carrying its own planned
  artifacts, its own grounding obligation, and, where it is a dominant domain
  or a core part of the stack, its own staffing decision.

A role adaptation (`docs/graph/_schema.md`, "Role adaptations") is plant graph
knowledge and opens no row of any kind. An existing `agents[]` row may cite
its node in `artifacts`. The audit checks every adaptation candidate for
structure and resolution only, and prints one line saying so. Behavioral
suitability, and each role assessed with no change, is recorded in the growth
validation and the delivery's `changelog.md` entry. A knowledge row's
`status: ABSENT` speaks of that collection alone and says nothing about
whether a role needs an adaptation.

## Status vocabulary

Exactly one of, on every collection, agent, and expert row:

- **COVERED**: authored to the depth the evidence supports. Cite the strongest
  `evidence` paths; they must resolve in the plant.
- **ABSENT**: the source genuinely has no such evidence. Give the `reason` and
  the `searched` paths that establish it. A real absence is a fact; an
  unestablished one is a gap wearing a fact's clothes. For an agent or
  expert row, `searched` names where the material would be and was not; a
  filled leaf of this plant's graph listed there is a redirect, not an
  absence (`CONTRADICTED`): re-home the material into the collection the
  agent reads, or cite the source paths instead. An agent or expert
  declares several collections, and a project may have the subject of some
  and not of others; record the ones it has not got in the row's `absent`
  map, each with the `reason` and the `searched` paths that establish it,
  and the remaining entries are then covered, or found empty, on their own
  terms. An excused entry obeys the same evidence bar as the status: without
  a reason and searched paths it is `UNJUSTIFIED`, and a collection the
  plant wrote in is `CONTRADICTED`.
- **UNKNOWN**: a named `blocker` (unreachable source, a two-round
  non-converging `recover` finding, an evidence gap the scouts could not close)
  prevents coverage. It is the one legitimate way a row stays uncovered, and
  it ships reported: named in the plant's `changelog.md` entry
  for the pass (the row, what it waits on, and who) and put to the owner as
  a numbered decision (`deliver.numbered-decisions`), the same ask the
  plant facts use. The audit reads that entry and reports an `UNKNOWN` it
  never names as `SILENT`, which fails the gate.

`ran out of context`, `seemed enough`, `templates are present`, and `common
cases done` are not statuses: they are the failure the contract forbids.

## The staffing decision

An inventory item of kind `domain`, and any item marked `significance: core`,
carries an `expert` object. It is the ledger §9 signal recorded where it
survives the run, and it records whether the work needs an agent beyond the
expertise node.

**The node is owed; an agent needs a trigger.** Every core or significant stack
element already owes an `expertise.*` node (the table below derives it, and
`--plan` writes the path), and that node is the default answer to "who knows
this here": the router composes it into any worker whose task names it, at no
cost to the roster. So an **agent** is warranted only for what a node cannot
be: work that needs different `tools`, a different `model` class, an
adversarial `stance`, or context `isolation`. `warranted: true` therefore names
which of those four it `needs`, alongside a `name` and a `why`:

```json
"expert": {"warranted": true, "name": "claims-adjudication-expert",
           "needs": "isolation",
           "why": "every rule change touches parser, engine, and audit trail;
                   the adjudication pass has to reason on the rule text alone,
                   uncontaminated by the caller's context"}
```

```json
"expert": {"warranted": false,
           "why": "expertise.dotnet already carries when this is in play and
                   what not to do without it; no work here wants other tools,
                   another model class, an adversarial stance, or its own
                   context"}
```

A `why` names what the expertise node could not do; that the surface matters
is not a reason to spawn. `warranted: true` missing any of `name`,
`why`, or a `needs` drawn from those four is not a decision, it is
`UNSTAFFED`; so is a `name` that resolves to no agent node in the plant, which
means the surface was staffed on paper only. `warranted: false` is complete
with its `why`. Every item answers the question, because a decision nobody
recorded is indistinguishable from a §9 nobody read. An expert the plant's graph carries that
the record has no row for is `MISSING`; re-run `--plan`, which derives the row
from the plant's own graph.

An expert the plant carries owes four things beyond existing: `origin: project`
in its frontmatter, so a graft can tell it from the seed machinery it replaces;
a `plant_knowledge:` list, the collections or expertise nodes it draws on, so
the check that asks whether an agent has anything to read covers the agent
authored *for* this project's surface as well as the seed's agents; a `motivated_by` citation
in its row, resolving to the source that earned it; and a projection at every
path the plant's `.cypress/seed.json` stamp records under `agent_projections`,
byte-identical to its graph home wherever that entry says `"verbatim": true`
(where it says false the projection is generated at install time, so it is
checked for presence, not for sameness). The installer writes those paths
because the installer is what creates them; nothing else keeps a copy of that
mapping.

## Inventory kinds and what each owes the graph

`--plan` fills these defaults; the orchestrator extends them from evidence but
may not silently drop one. `grounding.required` means a `research-scout` must
retrieve the upstream documentation this run and normalize it under
`docs/graph/sources/`, and the page is written from what was retrieved. Each normalized source keeps its raw snapshot under
`sources/raw/`, or names in its `raw:` line why none was kept; the `sources/`
collection row is `UNJUSTIFIED` otherwise.

Where no upstream exists to retrieve, such as a private protocol with no
public specification, the row says so in `grounding.unavailable`, a one-line
reason, and leaves `sources` empty. The gate then reports the row as declared
unavailable instead of `UNGROUNDED`, and holds it to the condition an `UNKNOWN`
row meets: the plant's `changelog.md` names it, or the gate reports it
`SILENT`. A blank reason declares nothing. The field records that the source
does not exist, not that nobody fetched it: an upstream a scout could reach is
retrieved.

| kind | planned artifacts | expertise node | grounded |
|---|---|---|---|
| `language`, `runtime`, `framework` | `libraries/<slug>.md`, `best-practices/<slug>.md` | yes (its `libraries:` names `<slug>`) | yes |
| `dependency` (core / significant) | `libraries/<slug>.md` | yes (its `libraries:` names `<slug>`) | yes |
| `dependency` (incidental) | a row of `libraries/index.md` naming it (the line is the artifact; the audit looks for the row, not the file) | no | no |
| `infrastructure` | `architecture/<slug>.md`, `best-practices/<slug>.md` | yes | yes |
| `datastore` | `data/<slug>.md`, `best-practices/<slug>.md` | yes | yes |
| `external-service` | `architecture/<slug>.md` | no | yes |
| `ai-provider` | `prompts/<slug>.md`, `evaluations/<slug>.md` | no | yes |
| `design-surface` | `design/<slug>.md` | no | yes |
| `regulatory-exposure` | `legal/<slug>.md` | no | yes |
| `domain` | `best-practices/<slug>.md`, `nodes/domain.<slug>.md` | no (its `domain.<slug>` node is the routing owner) | yes |
| `objective` | one section of `plans/objectives.md` that names this row | no | no (grounded one hop away by `grounded_by`) |

An expertise node is `nodes/expertise.<slug>.md`. When the inventory carries
one slug at two majors, the node composes one child per major
(`nodes/expertise.<slug>-<major>.md`), and `--plan` says so.

A `best-practices/` page is **normative**: the external standard, cited from
what was retrieved, and where this project observably stands against it,
including the things the standard says not to do that this project does. "Here
is what the project happens to do" alone is description and belongs in
`architecture/`.

A `domain` row owes external grounding with no per-row opt-out (ADR-0003): its
`best-practices/<slug>.md` is written from retrieved literature and its
`grounding.required` is `true`. An `objective` row is what the project is FOR,
inferred from executable source, one row per objective, all resolving to
`plans/objectives.md`. Its own evidence is in-tree, so its grounding is `false`,
but that is earned, not an exemption: it carries `grounded_by`, a list of the
`domain` slugs in this same record whose expertise it rests on, and each of
those must itself be a grounded domain row. `objective` is not staffed.

## Shape

```json
{
  "schema": "cypress.coverage/1",
  "seed_version": "<the seed this was planned against>",
  "run": "grow | graft | adopt",
  "inventory": [
    {
      "kind": "runtime",
      "name": "dotnet",
      "slug": "dotnet",
      "version": "9.0",
      "significance": "core | significant | incidental",
      "status": "COVERED",
      "expert": {"warranted": false, "why": "expertise.dotnet covers it; nothing here needs its own tools, model, stance, or context"},
      "evidence": ["src/Api/Api.csproj:4"],
      "expect": [
        {"path": "libraries/dotnet.md", "why": "core runtime"},
        {"path": "best-practices/dotnet.md", "why": "the standards it is held to"},
        {"path": "nodes/expertise.dotnet.md", "why": "when it is in play, and what it composes"}
      ],
      "grounding": {
        "required": true,
        "sources": ["docs/graph/sources/normalized/dotnet-9-release-notes.md"],
        "unavailable": ""
      }
    }
  ],
  "collections": [
    {"name": "design/", "status": "COVERED", "leaves": 3,
     "evidence": ["docs/graph/design/checkout.md"],
     "reason": "", "searched": [], "blocker": ""}
  ],
  "agents": [
    {"name": "ui-ux-designer", "reads": ["design/", "best-practices/"],
     "status": "COVERED", "artifacts": ["docs/graph/design/checkout.md"],
     "reason": "", "searched": [], "blocker": "", "absent": {}}
  ],
  "experts": [
    {"name": "claims-adjudication-expert", "status": "COVERED",
     "home": "docs/graph/agents/claims-adjudication-expert.md",
     "reads": ["architecture/", "best-practices/"],
     "motivated_by": ["src/Claims/Adjudicator.cs:88"],
     "evidence": [], "reason": "", "searched": [], "blocker": "",
     "absent": {}}
  ]
}
```

## The gate

```sh
python3 <seed>/tools/growth-audit.py <plant> <seed> --plan   # create / refresh
python3 <seed>/tools/growth-audit.py <plant> <seed>          # the gate
```

Growth is done only when that gate exits 0, Phase 6 independent validation passes,
and the maturity test at the foot of `docs/graph/protocols/grow.md` is met,
each judged against the graph rather than the file tree.
