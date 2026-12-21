---
name: third-party-handover
description: Hand a multi-repository system to an outside party as a runnable one-command bundle that needs only a container runtime, plus a hand-off sweep that finds, strips, archives and verifies every internal trace, with each miss caught by a gate. Invoke when a system is delivered or re-delivered to a client, contractor or new maintainer.
id: skill.third-party-handover
tier: 2
kind: skill
title: third-party-handover, a runnable bundle and a gated sweep for an outside recipient
owns:
  - third-party-handover.runnable-bundle
  - third-party-handover.handoff-sweep
  - third-party-handover.strip-and-archive
requires:
load_when:
  - "hand over the system to the client"
  - "package the repositories for an external contractor"
  - "make sure nothing internal leaves with the delivery"
  - "one-command bundle for the recipient"
prevents: A delivery leaks internal paths, ids and history to an outside party, ships a driver nobody ran, and arrives in an archive the recipient's own system cannot open.
est_tokens: 5475
---

# Suggested skill: third-party-handover

> Optional procedure: hand a multi-repository system to an outside party in
> two parts. Part A builds a runnable bundle that brings the whole system up
> on one machine with one command and only a container runtime. Part B sweeps,
> strips, archives and verifies the repositories, so nothing internal leaves
> with them, and no history either unless the recipient was promised it. Composes `skill-corpus/release.md` (identifier hygiene and the
> acceptance round), `skill-corpus/vendor-dependency-from-dead-registry.md`
> (dependencies whose registry is gone), `skill-corpus/harden-docker-host.md`
> (preflight on the host that proves the rebuild), `skills/holistic-editing/`
> (editing shipped text), `core/method/vcs-posture.md` (history is never
> rewritten without the owner) and `protocols/verify.md` (a gate asserts
> something; an absence is recorded, not implied). Parameterized by
> `<REPOS>` (the repositories handed over), `<UPSTREAM>` (the upstream ref
> each delivery branch starts from), `<RECIPIENT_OS>` (the systems the
> recipient will run and unpack on), `<SCRATCH_HOST>` (a disposable machine
> for the rebuild proof) and `<SWEEP_TERMS>` (the internal vocabulary to hunt:
> internal names, document-id formats, local path roots, tool traces).

## When to apply

- The system, or part of it, must be delivered to a client, a contractor or
  a new maintainer outside the team, as source plus a way to run it.
- A delivery already made must be refreshed and shipped again.
- Any file is about to leave the team (a document, a README, a commit) and
  must carry no internal reference.

The move this replaces is an ad hoc pass of "zip it up and grep for the
obvious". Each ad hoc pass misses something different: an id format the first
pattern did not cover, a local path hiding in a clone's `FETCH_HEAD`, a
wrapper the recipient cannot open. Part B is ordered so that each miss is
caught by a gate.

Packaging is not a release. An acceptance round with the owner is
`skill-corpus/release.md`; this page builds and checks the package itself.

## Part A: the runnable bundle

The goal is that the recipient runs one command on one machine and gets the
whole system, seeded, with the container runtime as the only prerequisite.

1. **Work on a delivery branch.** Take each repository in `<REPOS>` as a
   full clone, checked out on a dedicated delivery branch that starts at
   `<UPSTREAM>`; Part B step 9 decides whether that clone or only its files
   ship. Then `git log <UPSTREAM>..HEAD` is the exact delivery diff,
   and the main branch stays untouched in every repository. Delivery changes
   are new commits on that branch, never amended or rebased upstream commits.
2. **Build what no registry serves, from source, inside the image build.**
   An internal library, or one whose registry is gone, is built from source
   at the tag whose version the consumer pins
   (`skill-corpus/vendor-dependency-from-dead-registry.md`), in a build stage
   whose toolchain matches what that library targets. An old library can fail
   to compile on a newer toolchain, so give it its own stage. The recipient
   needs no registry credentials and no private mirror.
3. **One compose project that coexists.** Give the bundle its own compose
   project name and set no `container_name`, so it can run beside the
   recipient's other stacks. Publish only the edge; everything else stays on
   the internal network.
4. **Seed only into empty volumes.** Restore the demo data through the
   datastore images' initialization hooks, which run only when the data
   volume is empty. Healthchecks wait until the seed is loaded, so the
   services start only against seeded data. A `--reset` verb wipes the
   volumes and seeds again. Ship seed files in the form the image can read
   (plain SQL when the image may lack a decompressor). The data is synthetic
   (`skill-corpus/seed-demo-world-for-manual-ui-review.md` for building it).
5. **Turn every outbound integration off.** Disable scheduled imports, mail
   sending to real servers (use a local mail catcher), and calls to partner
   systems, by configuration. Then list what still reaches the internet at
   run time (fonts or scripts from a CDN, push-notification setup, a feed
   baked into a client) and put that list in the hand-over notes.
6. **Generate per-install secrets and certificates on first start.** A
   signing key or a TLS certificate is created when the install has none,
   never shipped in the bundle, so no two installs share a key. A missing
   pair is not automatically a first start: when a trusted (CA-issued or
   owner-provided) certificate was recorded for this install, a redeploy that
   finds no pair refuses, because a self-signed pair minted in its place is
   then preserved by every later run. A restore recap shows the leaf
   certificate's names, issuer, expiry and SHA-256 fingerprint, so that the
   operator confirms a certificate and not a path. Refuse a certificate
   directory that is a symbolic link (`test -e` follows links) or that group
   or others can write, and over ssh read exit status 255 as "unanswered",
   never as "no pair". A backend that
   admits one browser origin ties that origin to the certificate name.
   Observed in practice: a recipient who opened the bundle from a second
   machine by the host's address got 403 on login until both the configured
   origin and the certificate name were changed to that address, and then
   `localhost` became the rejected origin. Put the two settings side by side
   in the configuration example and in the README, with the steps to switch
   between local and network access. Generate-if-absent ignores a changed
   certificate name, so have the first-start step reissue the certificate
   when its SAN lacks the configured name. Where it cannot, document the
   manual step (usually: remove the certificate volume and redeploy).
   When the first-start step renders a configuration with `sed`, pick a
   delimiter that occurs in neither the pattern nor the replacement (a
   configuration comment character such as `#` is the usual culprit), or
   render with `envsubst` and an explicit variable list.
7. **One driver per operating system, same verbs.** Provide a driver script
   for each system in `<RECIPIENT_OS>` (a shell script for Linux and macOS, a
   PowerShell script with a `.cmd` wrapper for Windows) with the same verbs:
   up, `--reset`, `--down`, `--status`, `--logs`. Each driver runs a
   preflight (the runtime, Compose v2, the build plugin when the Dockerfiles
   use BuildKit-only features), builds one image at a time, waits for health,
   and ends with a built-in smoke check (the front end answers, a demo login
   succeeds). A driver that was only parse-checked on a system has not run
   there: say so in the notes.
8. **State the host requirements honestly**: the minimum runtime version
   the compose features need, the memory and free disk a full build takes
   (measure the peak during the build; it is far above the final size), the
   ports that must be free, and that internet access is needed for the first
   build only.
9. **Write the recipient's documents in the recipient's language**, and run
   them through the prose skill the team uses. A changes document lists the
   functional changes the delivery carries. Tell the recipient to unpack
   outside any repository, never to re-zip or share an installed folder (it
   holds the generated secrets), and to carry the certificate folder over to
   a newer package. A package folder that others can write is code execution
   as the operator, since anyone can plant an environment file in it: check that everything in the folder is the operator's and not group or
   other writable (in the folder,
   `find . \( ! -user "$(id -u)" -o \( ! -type l \( -perm -0020 -o -perm -0002 \) \) \) -print`
   prints the offenders), and that each parent up to `/` belongs to the
   operator or root and is not writable by others (a sticky directory
   excepted). When that fails, extract afresh: `chmod` keeps
   whatever was planted.

Gate for Part A: on `<SCRATCH_HOST>`, a cold run, a `--reset` followed by a
re-run, and a second run with no build all exit 0, and the smoke check
passes each time. Record which drivers ran and which were only parsed.

## Part B: the repository hand-off sweep

1. **Hold the rules.** Shipped text is edited under `skills/holistic-editing/`
   so the result reads as if it was always written that way. History is never
   rewritten to fix a leak without the owner (`core/method/vcs-posture.md`):
   a leak in old commits is reported to the owner as a decision, with the
   commits named. If the owner accepts it, record the accepted exception.
2. **Keep internal material out of the delivery branch and the build
   context.** Scope each ignore rule to the file, not its directory, so the
   rule does not silently swallow new tracked files beside it; `git rm
   --cached` what is already tracked, because ignoring cannot untrack it; fix
   the rule BEFORE moving the file, or the moved file escapes a rule that
   still names its old path; test every rule with `git check-ignore -v
   <path>`. A container-ignore glob matches whole names, not suffixes (a
   `**/.env` rule does not match a name that merely ends in `.env`), so read
   what the build context actually sent. Enforce with a hook or a CI check,
   not by care. Observed in practice: a branch stripped by hand, with nothing
   enforcing it, would have staged the knowledge graph and unremediated
   security assessments onto a delivery branch on the next `git add -A`, and
   a build context carried internal documents and a credentials file into a
   build layer that the final image happened not to copy.
3. **Build the sweep set.** Start from `<SWEEP_TERMS>`: local path roots,
   internal document ids written as classes (an ADR number, a tier label, a
   finding id in parentheses, "Decision N"), graph or working-document paths,
   agent and tooling traces, and old product names. Add two derived lists.
   - **Process vocabulary from the specs.** Contract names and failure
     headings leak into comments and test labels, so generate patterns from
     the specs' own headings, their shortened forms included, in any letter
     case, and regenerate after every later increment.
   - **Personal names.** Derive a denylist from commit authors and
     committers, package metadata and the author credits written in the
     source (someone credited only there is in no log). Generate every order
     and initial form (`First Last`, `Last First`, `Last, First`, initials
     with and without the dot, login shapes, address local parts from all of
     history). Show the list to the owner, who decides which names stay; a
     credit that stays is an accepted exact line (step 5), not a name removed
     from the list.

   Search all of:
   - the working tree of every clone, comments and Dockerfiles included;
   - the full history (`git log -p --all`) and every commit message;
   - the XML inside office documents (`unzip -p <file>.docx
     word/document.xml`), since a plain grep does not see inside them;
   - the clone metadata (`FETCH_HEAD`, `ORIG_HEAD`, reflogs, config), where
     a local path can hide.

   A hit is fixed by rewording the text, never by editing a value the system
   depends on until the pattern stops matching.
4. **Make a zero mean something** (`protocols/verify.md` owns the positive
   control for a reported zero). Here it is one per sweep line: a planted hit
   outside the payload, found by the same commands in the same run, plus a
   look-alike that must pass; a missed plant voids the run. A line whose
   command errors reports FAILED, never zero hits: check the status of every
   stage of a pipe, where `grep` exit 1 is no match and 2 or more is a
   failure. Pass file lists NUL-delimited, and compare the number of files
   each scanner read with the number shipped. Close these blind spots by
   name:
   - UTF-16, UTF-32 or NUL-bearing text: `file --mime` reports a `utf-16` or
     `utf-32` charset, or `binary`. Fail and re-encode. UTF-16 without a byte
     order mark reports as plain binary, so no binary passes unread.
   - `grep -I` skips a whole script for one NUL byte in it. A NUL cannot be
     passed as an argument, so `grep -rl $'\000' .` and
     `rg -l --text $'\x00' .` match every non-empty file:
     find NUL bytes by reading the bytes.
   - On macOS, `sed` in a UTF-8 locale stops at the first byte that is not
     UTF-8, and the count after it reads zero: run byte stages under
     `LC_ALL=C`.
   - Archives and office files are extracted and swept; every other binary is
     approved by name.
   - A secret scanner skips binaries and knows only its own rule shapes, so it
     is one line of the sweep and not the gate
     (`library-corpus/cli/gitleaks.md`).

   Gate: every planted hit is found, and a **second, wider** pattern finds
   zero new hits. A first pattern only finds what its author thought of.
5. **Rule on accepted hits in a reviewed list.** One row per rule, file,
   class, count and SHA-256 of the matched content, never the value itself. A
   new or changed digest reopens the row, a row with no ruling fails, and the
   step that verifies never builds or rewrites the list. Suppress on a digest
   of the line's content, not on `path:line`, which a later value on the same
   line would inherit. Refuse any path holding a control character before
   scanning: a newline inside a file name can forge a suppression line and
   hide a real finding. Keep the list off public remotes, since a digest of a
   short value can be guessed.
6. **Review comment-only cleanups by diff.** Every changed line in a cleanup
   commit must be a comment, a test description or a label. Any code line in
   the diff is a stop: review it as a code change. A display rename touches
   display text only; identifiers, CSS classes, JSON fields, routes and wire
   names are contracts and stay. Re-run the repositories'
   own gates after the cleanup commits.
7. **Prove a from-scratch rebuild** on `<SCRATCH_HOST>` with empty volumes,
   from the cleaned clones (Part A's gate, run again after the cleanup).
   Record what was not re-verified, by name, instead of implying it.
8. **Prove build self-containment.** List, per toolchain, where it resolves
   dependencies from: public registries only, with private artifacts built
   from vendored source (a build-tool mirror that routes every request to
   the public registry is one way). Inventory the binaries shipped in the
   trees (vendor SDK archives, prebuilt libraries) and whether a
   redistribution licence is recorded for each. Record what still calls the
   internet at run time (Part A step 5).
9. **Build the payload.** History ships only when the recipient was promised
   it, approved per repository. Every shipped file, the recipient's own
   documents included, comes from a commit and matches a manifest of blob ids
   and modes; the packaging run writes none of them.
   - **Without history** (the default). Per repository, `git archive` a
     pinned commit into an empty stage and remove the excluded paths and desktop metadata
     files (`.DS_Store`, `._*`). Then
     make one parentless commit under `env -i` with an empty `HOME`,
     `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1` and a fixed
     author, committer and dates, passing
     `-c maintenance.auto=false -c gc.auto=0` to every git call:
     `git init --template= -b main`, `git add -A -f` (without `-f` a shipped
     file that an ignore rule matches is silently left out), and a commit
     with a neutral message. Rewrite `.git/config` whole (`init` on macOS
     adds keys that describe the build machine's file system), then inside
     the stage delete `.git/logs` and `.git/index` and run
     `git read-tree HEAD`, so the index carries no owner ids, inode numbers
     or file times. Gate: the only ref is `refs/heads/main`; no remote; one
     commit; `git fsck --no-progress --full --strict --unreachable --no-reflogs` prints
     **nothing** (it can exit 0 while it prints); no packs, lock files,
     `ORIG_HEAD`, `FETCH_HEAD`, `packed-refs`, alternates, logs or hooks; and
     `git --no-optional-locks status --porcelain --ignored` is empty.
   - **With history.** In the shipped clone only, never the working repository
     (this destroys reflogs, stashes and unreachable commits), remove the hooks, `FETCH_HEAD` and `ORIG_HEAD`, run
     `git reflog expire --expire=now --all`, then `git gc --prune=now`.
     Gate: `git fsck --no-progress --full --unreachable` prints nothing. Plain `git fsck`
     names only the dangling tips of what is left, not every unreachable
     object.

   With history, delete desktop metadata files the same way before step 10.
10. **Archive.** Record one release date, set every file and directory time
    to midday on it (the date then reads the same in nearby time zones), and
    build the archive keeping symlinks as links and dropping the platform
    extra fields, which on Unix carry the owner's uid/gid and extra file
    times (with Info-ZIP: `zip -r -y -X <bundle>.zip <dir>/`; the permission
    bits are kept either way). Verify it from the bytes: the extra-field
    length is 0 in the local **and** the central headers, the archive comment
    is empty, and `unzip -t` passes. Send the archive's SHA-256 by a channel
    other than the archive's, with the command that compares it
    (`shasum -a 256` or `sha256sum`): a checksum that travels with the file
    vouches for nothing. If the owner wants the archive
    encrypted, wrap it in a container that the recipient's stock tools open on
    `<RECIPIENT_OS>`, and test that on the target system before sending.
    Observed in practice: the built-in Windows archive handler opened legacy
    zip encryption but not AES-encrypted zip, so AES would force the
    recipient to install a tool. Legacy zip encryption is weak: treat it as a
    guard against casual opening, not as confidentiality. The password goes to
    the recipient out of band and is never written into any file, record or
    message the team keeps.
11. **Verify the extraction, last.** Extract the candidate archive into a
    clean directory and run the full sweep set there, not on a branch or on
    an export of one: the branches still hold files the build removes, and
    some properties exist only in the archive. Gate: the SHA-256 matches; the
    extracted files are byte-identical to the source with permissions kept;
    `git fsck` passes for every clone. Regenerate any commit list or manifest
    the package carries if commits changed since it was written: a stale one
    is the usual miss. Proving that the extraction builds runs third-party
    code (install scripts, build plugins) on the packaging machine, so
    isolate it: `env -i`, an explicit `PATH`, an empty `HOME`, scratch
    caches, no `SSH_AUTH_SOCK`, `GIT_SSH_COMMAND=/usr/bin/false` and
    `GIT_TERMINAL_PROMPT=0`. Then give the candidate a fresh read-only audit
    that re-derives its findings from the extracted bytes, never from the
    build's own records: such an audit has found a serious defect that the
    green tool missed.

## Bringing delivery commits back

Commits made in a payload or a scratch copy return to the real repository
without disturbing it. Re-check the archive's SHA-256, then fetch the
**recorded** commit, not whatever the scratch tip is now:
`git -c gc.auto=0 -c maintenance.auto=false -c core.logAllRefUpdates=false
fetch --no-tags --no-write-fetch-head <source> <commit>:refs/heads/<branch>`.
Without `--no-tags` a fetch into a local ref can follow a scratch tag into the
real repository. Never overwrite an existing delivery ref: when the fetch is
not a fast-forward, keep the old tip under a dated branch and ask. `HEAD` and
the working tree stay as they were.

## Anti-patterns

- Trusting one search pattern, or searching the tree but not the history,
  the commit messages, the clone metadata and the office documents.
- Reading "zero hits" from a sweep line that errored or has no planted hit.
- Shipping history that nobody promised.
- Rewriting history to remove a leak without the owner's decision.
- A wrapper the recipient's own system cannot open, or a password written
  down anywhere.
- Shipping a driver nobody ran, or a verification list that implies more
  was checked than was.
- Leaving a pending-verification list in the documents the recipient reads:
  record the gaps in the team's own record and in the hand-over notes as
  plain limits.

## Reference files

- `skill-corpus/release.md` (identifier hygiene and the acceptance round)
- `library-corpus/cli/gitleaks.md` (what the secret scanner does not read)
- `skill-corpus/vendor-dependency-from-dead-registry.md` (Part A step 2)
- `skill-corpus/seed-demo-world-for-manual-ui-review.md` (synthetic seed data)
- `skill-corpus/deploy-fleet-on-remote-docker-host.md` (the serialized build
  and preflight checks the drivers reuse)
- `skills/holistic-editing/`, `core/method/vcs-posture.md`, `protocols/verify.md`
