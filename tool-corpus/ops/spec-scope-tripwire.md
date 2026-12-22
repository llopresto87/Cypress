# Tool: spec-scope-tripwire

> Project-agnostic capability notes, kept in the seed's tool corpus
> (`tool-corpus/README.md`). Orientation for a reusable tool, a blueprint: the
> counting rules, the verdict lines and the exit grammar are stack-neutral and
> stdlib-only; the graph layout, the plan's increment convention and the limits
> per latitude are the project's.

## 0. Identity

- **Category:** ops
- **Name:** spec-scope-tripwire
- **Language / runtime:** python3, **stdlib only** (it reads Markdown and
  counts headings).
- **Stability:** **blueprint**: proven in practice by a first run that found
  specs far past their recorded latitude, but no
  implementation ships here, and the source project's tests were not mined;
  build the cases in §6 with it.

## 1. What it does

Counts how large each open spec has grown and compares the count with the
design latitude its plan recorded (`specify.design-latitude` in
`protocols/specify-joint-pass.md`), one line per spec:

```
OK           <spec-id>  contracts 12/30  increments 4/10  latitude balanced
OVER         <spec-id>  contracts <n>/<limit>  increments <n>/<limit>  latitude balanced
NO-LATITUDE  <spec-id>  no `Design latitude:` row: record latitude before more spawns
```

The latitude is checked by judgment at the press, at each ruling pass and in
every brief. Judgment reads the recorded value; nothing counts what the spec
has become. A spec drifts past its latitude one reasonable contract at a time,
and every step looks in scope from where it is taken. This tool is the
counter: a tripwire that turns "the spec grew" into a number in front of the
session before the next spawn, never a verdict on whether the growth was
wrong.

Observed in practice: a first run can find a spec far past a latitude every
step of its growth looked consistent with.

## 2. Interface & invocation

```
spec-scope-tripwire [--graph-dir <dir>] [--limit <latitude>=<contracts>/<increments> ...]
```

- **Reads:** every spec under the graph's specs directory, the plan each one
  cites, and the increment files beside that plan. Read-only: it writes
  nothing.
- **Limits are parameters.** Each latitude (`creative`, `balanced`, `simple`)
  has a contract limit and an increment limit. Ship defaults and let a flag
  override each one; the source project's defaults were chosen, not measured,
  so treat any shipped default as a starting point the owner may move.
- **Exit codes:** 0 every open spec is `OK`; 1 at least one `OVER` or
  `NO-LATITUDE` (a warning for the caller to act on, which is the gate's
  finding class); 2 a missing or unreadable input (no specs directory, a cited
  plan that does not exist). This is the durable-gate grammar
  `skills/toolcraft` names.

## 3. Approach / algorithm

1. **Find the graph.** Honour the project's graph-directory setting before
   any default path; a tool that hardcodes `docs/graph` counts nothing in a
   project whose graph lives elsewhere, and reports every spec as
   `NO-LATITUDE` or none at all.
2. **Select the open specs.** Skip a spec whose status is superseded,
   rejected or closed; their size no longer steers any spawn.
3. **Count contracts:** the `### Contract:` headings of the spec (the heading
   shape `templates/spec.template.md` uses).
4. **Count increments:** the increment files the plan keeps for this spec
   (for example `plans/grill/<spec-id>-inc-*.md`); when the project keeps no
   such files, the `### Increment` headings of the plan section the spec
   cites. A spec whose increments cannot be located is exit 2 naming it,
   never a count of 0.
5. **Read the latitude** from the plan row whose first cell begins
   `Design latitude:`. No row means `NO-LATITUDE`. The session
   checks the request and existing decisions, records the classification
   and its evidence, and asks the owner only if the choice remains unclear
   (`protocols/specify-joint-pass.md`).
6. **Compare and print** one line per spec; the counts and the limit appear on
   every `OVER` line, so the reader sees how far, not only that.

## 4. Portable vs blueprint

- **Portable (carry over):** the open-spec filter; the two counts; the
  `Design latitude:` row read; the three verdicts and their lines; the exit
  grammar; read-only behaviour; limits as parameters.
- **Fill in per project:** the graph-directory setting; the spec status
  vocabulary; the plan's increment convention (files or headings); the default
  limits per latitude.

## 5. Pitfalls and sharp edges

- **The limits are a choice.** A shipped number reads as a measured threshold
  and is not one; the page that adopts the tool records who chose each limit.
- **A tripwire is not a verdict.** `OVER` asks the session to stop and look,
  and the owner may widen the scope (under `simple`, only the owner can). The
  tool never blocks a spawn by itself.
- **`NO-LATITUDE` is not `OK`.** A spec with no recorded latitude has no
  limit to be inside; reporting it as passing is the vacuous green.
- **Honour the graph-directory setting** (step 1); the failure looks like a
  clean run.

## 6. Tests that cover it

Build these with the implementation: a fixture graph with one spec under each
limit (`OK`), one over the contract limit, one over the increment limit, one
whose plan has no `Design latitude:` row, one superseded spec over every limit
(skipped), and a missing specs directory (exit 2); a run with a non-default
graph directory; a `--limit` override that flips an `OK` to `OVER`.

- **How to run the tests:** `<the plant's test command for its implementation>`

## 7. References & neighbours

- **Seed nodes:** `protocols/specify-joint-pass.md` (`specify.design-latitude`:
  the values and where judgment checks them); `templates/spec.template.md`
  (the contract heading); `skills/toolcraft` (the exit grammar).
- **Seed tools:** `templates/knowledge-graph/spec-lint.py` (spec shape and
  contract coverage, a different question).
- **Sources:** distilled from practice; no external URL.

## 8. Changelog

- 2026-11-20: created as a blueprint from a counting tool whose first run
  measured a spec far past its recorded latitude; the source project's tests
  were not mined, so §6 states the cases to build.
