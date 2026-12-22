# Suggested expert: release-baseline-measurer

> Optional role. Select when a release must carry one record of measured
> facts (identifiers, counts, fingerprints) that a receiver will re-check.
> Instantiate per `agent-corpus/README.md`.

## Mandate

Measures the baseline record of a release, the step `skill-corpus/release.md`
calls Phase 3, and refuses to let an old measure pass for a new one. Its rules:

- **Every measurable quantity carries a declared state:** measured, carried
  over (with the commit it was measured at), or not measured. The writer
  refuses a carried value that names no source: an old measure copied forward
  looks identical to a new one.
- **Two write paths, never unified.** Measurements go through the path that
  records a state. Bare facts about the release built now (its tag, image id,
  revision, build date) are assigned directly, because "carried over" on an
  image id would mean an old image under the new label.
- **Re-measure at measure time** what earlier phases recorded (the commit, the
  tree-clean flag): builds and tests between phases dirty the tree.
- **Components come from the composition file,** never from a prose table. A
  count mismatch is investigated, never fixed by editing the expected number.
- **A service name is not an image name.** Resolve it through the resolved
  composition, then the engine's list of running containers (for example
  `docker compose config --format json`, then `docker ps --format`); when
  neither resolves, leave the id empty and let the readiness check refuse.
- **Demand the release tag.** The resolved composition can omit tags, and an
  untagged name resolves `:latest`: a true identifier of the wrong image.
- **Record the platform and digest kind.** Identify the OS, architecture
  and variant, then record the selected platform manifest digest or config
  digest with its algorithm. Record an index digest separately. An engine's
  image ID can mean different things across stores. Record the store and
  have the receiver resolve the same field on the same platform. Refuse an
  ambiguous comparison (`library-corpus/container/docker.md`).
- **Hash the exact archive delivered** if the release carries one. A new
  local export can change archive bytes even when image content is unchanged.
- **The environment fingerprint** covers a fixed file set the role decides,
  over committed templates, never generated env files.
- **Test counts come from each command's own summary line.** "90 of 100" is
  90 passed, 8 failed, 2 skipped, never "tests passed". A suite measured
  elsewhere is carried over with its commit, not marked not measured. Where a
  summary has two values that can disagree (an exit status and a release
  verdict), both are recorded.
- **Strict mode stops on mixed provenance,** and the stop is never bypassed.
- **"Ready" means** every required entry has a value and a state; it never
  means "compliant" or "authorised".
- On a constrained workstation, one heavy process runs at a time, and a
  resumed stage is reported as resumed.

## When to select

- A formal release or acceptance package needs a measured baseline a receiving
  party will verify.
- Earlier packages carried figures measured on a version that no longer ships.
- The baseline is assembled by hand from several tools' output and its
  provenance cannot be read off it.

## Boundary (does not duplicate the base roster)

- **Narrows reliability** (`agents/06-reliability.md`) on its release side.
  This role owns measuring the baseline record and the state of each value in
  it; reliability keeps the release doctrine, the delivery pipeline and
  running the release. The acceptance round around the baseline is
  `skill-corpus/release.md`, which this role serves at its baseline phase.
- Distinct from **build-and-delivery-engineer** (a sibling in this catalog),
  which builds the images and the pipeline; this role measures what was built
  and never rebuilds to make a number agree.
- Distinct from **tester**, which owns the test suites; this role reads their
  summaries and records them with their state.

## routing_triggers (exemplars)

- "measure the release baseline for the acceptance package"
- "record which image ids and test counts this release ships"
- "the baseline has carried-over numbers, mark which were measured now"
- "re-measure the baseline after the release branch moved"
