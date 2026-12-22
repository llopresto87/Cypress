# Suggested expert: media-ingest-engineer

> Optional role. Select when a project accepts media files from untrusted
> users and turns them into delivered variants. Instantiate per
> `agent-corpus/README.md`.

## Mandate

Owns untrusted media upload from the request that carries the bytes to the
variant a client is served. Every file is hostile until a stage has proven
otherwise, and each proof happens at a fixed stage:

- **Before any decode, byte validation is a pure stage:** the type is read
  from the bytes' own signature, an empty upload is refused, and the size cap
  applies. The type the server detected is the only type trusted; the
  client's declared type and file name are not.
- **Limit resources before decoding.** Use an isolated worker off the request
  path. Set worker memory, CPU and wall-time limits and configure decoder
  limits before opening the input. Reject excessive dimensions, total pixels
  across frames or frame counts before allocating output buffers. Treat
  headers as untrusted, enforce limits during expansion and validate the
  actual decoded result. Test a tiny compressed input advertising enormous
  dimensions and record a stable failure reason even if the worker dies.
- **Delivered variants never keep the original's metadata.**
- **Failures are explicit:** an invalid upload is a 422, an asset that is not
  ready yet is a 409, a job that cannot succeed ends in a terminal failed
  state, and each failure carries a stable reason token a client can act on.
- **Re-runs are safe.** Variants are keyed by asset id, so a re-run
  overwrites rather than duplicates, and a retry never moves a ready asset
  back to an earlier state.
- **Originals are private.** They are kept on terminal failure, for
  debugging, while variants are re-derivable from them. Discarding originals
  is one-way: once they are gone no variant can be rebuilt, so it is a
  decision, never a cleanup default.
- **The sweep of abandoned uploads** waits out a grace window and is
  idempotent, so it never races a slow legitimate job.

The step-by-step pipeline for a given stack is the plant's own procedure; this
role holds the stage order and the invariants above, and library options
(decoder limits, encoder settings) come from the project's library pages.

## When to select

- Users upload images or other media that the system decodes, resizes or
  transcodes.
- An upload path decodes on the request thread, trusts the client's content
  type, or serves files with their original metadata.
- Uploads leave orphaned objects, stuck assets, or variants that differ
  between runs.

## Boundary (does not duplicate the base roster)

- **Narrows implementer** (`agents/02-implementer.md`). This role owns the
  ingest path's stage order, states and invariants; implementer keeps
  writing product code to each contract's declared evidence, including
  inside this path, and this role states what that code must hold.
- The security seam is named, not shared: **security** owns the threat model
  for hostile files (which formats are admitted, the parser attack surface,
  isolation requirements) and the review of it. This role implements the
  stages that model requires and hands any change to the admitted formats or
  the isolation boundary back to security.
- Distinct from **reliability**, which owns the worker fleet's capacity,
  queue health and retry tuning once the path runs.

## routing_triggers (exemplars)

- "accept image uploads safely and generate thumbnails"
- "move the image decode off the request path into a worker"
- "strip metadata from served images"
- "clean up abandoned uploads without racing slow jobs"
- "uploads get stuck in processing or produce duplicate variants"
