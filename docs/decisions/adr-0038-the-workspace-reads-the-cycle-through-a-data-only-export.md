---
status: accepted
status_date: 2026-12-07
owner: seed steward
---

# ADR-0038: the workspace reads the cycle through a data-only export

## Status

`accepted`. Recorded 2026-12-07. The owner decided on 2026-12-07 that the CYPRESS
Workspace work proceeds on its remaining gaps without further questions; this
decision closes the one the implementation record names as needing a trusted,
bounded, data-only interface.

## Date

2026-12-07

## Context

The workspace shows authored plans and records but could show no cycle status:
`tools/cycle.py` loads the plant's own `grill-lint.py`, runs git and follows paths a
record supplies, so running it
against a plant the workspace does not trust executes that plant's code.
`tools/session-metrics.py` can assemble about 275 KiB of JSON from a 6 KiB input
with no memory bound that could be verified on the host tested. The workspace
displayed "unavailable" rather than an inferred status.

## Decision

1. A seed-side tool, `tools/cycle-export.py`, reads a plant only under its root
   without following a link, within fixed size and read limits, and prints one
   bounded JSON document. It runs no subprocess, imports no plant code, uses the
   seed's own grill engine and writes nothing.
2. It decides nothing itself. It hands the text it read to `cycle.py`'s own
   parsers and its own hold function (`ruling_hold`, `question_state`,
   `review_holds`), which the report also calls, so the two cannot differ.
3. A status that needs git, the plant's specs and build sheets, or `brief.py`
   (landed, ready, in flight, waits, design readiness, acceptance, expected-red)
   is listed under `unavailable` with its reason. No field stands in for it, and
   a null hold is not read as ready.
4. Token usage stays unavailable: `session-metrics.py` has no bounded form, and
   writing one is a separate surface.
5. The tool is not installed into plants. A plant's copy would be plant code.

## Consequences

The workspace can show every hold condition, the unruled questions and the RED
files whose hashes moved, from a plant it does not trust. It still cannot say an
increment is ready or accepted. A later round that gives the export git's answers
must do so through a confined, non-executing reader of the repository, not by
calling git.

Rejected: a second, export-only reading of the plan and record (two decision codes
that drift); calling `cycle.py` in the plant (runs plant code); approximating
landed from the record (a guess that reads as a status).

## Amendments

None.
