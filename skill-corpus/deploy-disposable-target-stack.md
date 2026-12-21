---
name: deploy-disposable-target-stack
description: Stand up a real running instance of a composed stack on a disposable host for a smoke run, a pentest, a demo or an end-to-end proof, from a provable source tree, with throwaway credentials generated on the host, a self-signed certificate reached by name, a detached build polled for health, a proven front door, and a recorded teardown. Invoke when a change needs a live instance that is not an installation and holds no real data.
id: skill.deploy-disposable-target-stack
tier: 2
kind: skill
title: deploy-disposable-target-stack, a throwaway live instance of a composed stack, from a provable tree to teardown
owns:
  - deploy-disposable-target-stack.host-sharing
  - deploy-disposable-target-stack.provable-tree
  - deploy-disposable-target-stack.throwaway-credentials
  - deploy-disposable-target-stack.front-door-proof
  - deploy-disposable-target-stack.record-and-teardown
requires:
load_when:
  - "deploy the stack on a throwaway host for a smoke test or a demo"
  - "stand up a disposable instance to pentest"
  - "prove this deploy change end to end on a scratch server"
  - "bring the compose stack up on a disposable vm with generated credentials"
prevents: A scratch deploy runs a tree nobody can identify with credentials copied from an installation, collides with another stack on a shared host, is declared up on a container list instead of a front-door answer, and is left running with synthetic personal data.
est_tokens: 2770
---

# Suggested skill: deploy-disposable-target-stack

> Optional procedure: stand up a real running instance of a composed
> (Docker Compose) stack on a host that is disposable, use it, record it and
> take it down. It serves a smoke run, a pentest
> (`skill-corpus/adversarial-pentest-passes.md`, the `<disposable-instance>`
> of its mode 2), a demo, and the end-to-end proof of a deploy or
> configuration change alike. **Composes**
> `skill-corpus/deploy-fleet-on-remote-docker-host.md` (the persistent estate;
> its Step 5 traps for a remote export and a remote background job are read
> there), `tool-corpus/ops/self-signed-tls-cert.md` (the certificate),
> `library-corpus/container/docker-compose.md` (Compose facts and version
> floors), `core/method/secrets-posture.md` (a secret is recorded by name and
> location only) and `core/method/stewardship-posture.md`
> (`stewardship-posture.synthetic-data-only`) by reference. What it adds is
> the order of a throwaway deploy and the edges that differ from a persistent
> one: no rollback history, no long-lived deploy folder, credentials that
> exist only on the host, and a teardown that is part of the run.

**Instantiate by supplying:** `<host>` (the disposable machine), `<key>` (the
SSH key that reaches it), `<tree-id>` (the commit or tree to run),
`<project>` (the Compose project name), `<compose-files>` (the `-f` file set,
in order), `<public-domain>` (the name the stack is served under),
`<vhosts>` (every virtual host the edge answers), and `<edge-ports>` (the
ports the edge publishes).

## When to apply

- A real running instance of the composed stack is needed (smoke, pentest,
  demo, end-to-end proof of a deploy or configuration change) and the host is
  disposable.
- Not for automated tests: those have their own harness.
- Never on a customer host, and never with real data.

## 1. Check the host before anything is shipped

Replaces "it is a fresh box, it will do".

- The engine and Compose must be new enough for every Compose feature the
  files use (an overlay that uses `!reset`, a healthcheck that uses
  `start_interval`). Take the floors from upstream through
  `library-corpus/container/docker-compose.md`, never from memory.
- Size RAM and disk for the first build, which is the largest.
- Confirm all of it in one call:
  `ssh -i <key> root@<host> 'docker version; docker compose version; nproc; free -h; df -h /'`.
- The host is untrusted but disposable, and deliberately unhardened. A
  finding attributable to the host's operating system, SSH or firewall is out
  of scope for a review of the project.

## 2. Share the host safely

Replaces "nothing else is on it".

- List the Compose projects already on the host. One that carries
  `<project>`'s name stays up unless the owner names it.
- Pick a new dated directory for each run.
- Where another stack shares the host, pick free ports, a free network prefix
  and a free bridge name. A Linux interface name holds at most 15 characters.
- Images and build caches are shared with the other stacks: never `prune`.
- Removing anything that existed before the run is the owner's decision, by
  name.

## 3. Ship a provable tree

Replaces copying a working directory.

- Export the tree and record its id:
  `git archive --format=tar <tree-id> | gzip > <scratch>/src.tar.gz`, with
  `git rev-parse <tree-id>` written down. Copy the archive and unpack it into
  a directory that `mkdir` has just created.
- A non-empty target gives a stale mix: `git checkout-index -a --prefix=<dir>/`
  without `-f` does not overwrite files that already exist.
- Files git ignores but the build needs (the Maven wrapper jar under
  `.mvn/wrapper/` is one) are seeded from an existing copy and checked against
  the checksum the wrapper properties declare (`wrapperSha256Sum`).
- Prove identity on the host, either by per-file sha256 or by a throwaway
  index whose `git write-tree` equals the tree id.
- Count the files after the transfer: a cut stream is silent
  (`deploy-fleet-on-remote-docker-host`, Step 5).

## 4. Generate throwaway credentials on the host only

Replaces copying an environment file from somewhere that works.

- Start from the example environment file, in which every credential is
  empty; a stack built to refuse placeholders will not start until each is
  filled.
- Fill each with a generator, for example
  `openssl rand -base64 24 | tr -d '=+/' | cut -c1-24`, plus a fixed suffix
  where the identity provider's password policy requires character classes
  the generator may miss. Record them in a side file on the host.
- Never copy secrets or `.env` from an installation. Never print a password,
  and never write one into a record: the record holds its location only.
- Do not wrap the setup in `umask 077` when a container mounts a generated
  directory. An unprivileged proxy user then cannot read its templates
  (`Permission denied` on the templates directory), and the proxy reports
  unhealthy.

## 5. Certificate and names

Replaces reaching the stack by IP.

- Use a self-signed multi-SAN certificate
  (`tool-corpus/ops/self-signed-tls-cert.md`).
- A throwaway certificate carries the name, `localhost` and `127.0.0.1`, not
  the host's IP, and an edge that refuses unknown SNI opens only by name. Map
  every one of `<vhosts>` to loopback in `/etc/hosts` on the host, and use
  `curl --resolve <vhost>:443:<ip>` from outside.
- Choose `<public-domain>` before the first `up`. Origins baked into an
  identity realm at import do not follow a later change without a re-import.

## 6. Build and start detached, then poll

Replaces a foreground `up` held open over SSH.

- Start it detached with its output in a log:
  `nohup docker compose <compose-files> up -d --build > <log> 2>&1 &`. A
  first build can take many minutes, and the detach rule for a remote job is
  `deploy-fleet-on-remote-docker-host`'s (Step 5).
- Poll `docker compose <compose-files> ps --format '{{.Service}}:{{.Health}}'`.
  A service with no healthcheck counts as up when it is running.
- When a data step must run between the datastore and the application (a
  migration, then a data load), bring up the datastore and the migration
  first, wait for healthy and for exit 0, load, and then start the edge alone
  with `up -d --no-build --no-deps --pull never --wait <proxy>`. Without
  `--no-deps`, Compose touches the application too.
- A load that committed part way needs a fresh volume before it is retried.

## 7. Prove the front door

Replaces "the containers are up".

- Only `<edge-ports>` are published: read `ss -tlnp` on the host.
- The health route answers by name:
  `curl -sk --resolve <api-vhost>:443:127.0.0.1 https://<api-vhost>/health -o /dev/null -w '%{http_code}\n'`
  returns 200.
- Create the first administrator through the product's own setup path. Never
  add a backdoor or a simulated sign-in for the demo. Where the product has no
  first-user path at all, writing that one account by SQL is allowed only when
  all of these hold; otherwise stop and ask the owner:
  - the owner has decided it, and the run record says so;
  - in one transaction, holding a lock that shuts out other writers, the
    script finds the user count is zero; a count above zero, one it cannot
    read, or any error rolls the whole write back and exits non-zero;
  - the password is generated on the host (§4) and stored only as a hash the
    product itself verifies;
  - the script adds no route, account or switch to the product.
- Smoke as that administrator, with the password in a 0600 file inside a 0700
  directory and the throwaway CA passed explicitly.

## 8. The hardened variant

Layering the hardening overlay changes the first-boot contract (database
roles, appended environment), so start it from empty volumes: `down -v`
first.

## 9. Sharp edges

- **Relative bind paths resolve against the project directory**, which is the
  first file's. Run Compose from there.
- **Apply a proxy template change by restarting or recreating the proxy**, so
  that its entrypoint renders the template again, never by a hand-run
  `envsubst`. A mis-quoted `envsubst '$VAR'` passes the value instead of the
  name and leaves the placeholder literal in `server_name`; every Host then
  falls to the default server, and `nginx -t` still passes.
- **`down -v` destroys identities as well as data.**

## 10. Record and leave

Replaces walking away from a host that still runs.

- Record the tree id, the names, the ports and each check's output in the
  verification runbook, with secrets by location only.
- A probe that was not run is recorded NOT RUN.
- Before a redeploy onto the same host, repair any live drift in the selected
  Compose file set, and capture rollback tags, a database dump and a source
  fingerprint first.
- Name the leftovers to the owner and remove none.
- Tear down at the end of a throwaway run: `down -v`, remove the directory,
  destroy the VM. A stack holding synthetic personal data is never left
  running.

## Reference files

- `skill-corpus/deploy-fleet-on-remote-docker-host.md` (the persistent estate;
  Step 5 owns the silent cut stream and the detach rule this page cites)
- `skill-corpus/adversarial-pentest-passes.md` (a consumer: its mode 2 proves
  against the instance this page stands up)
- `skill-corpus/seed-demo-world-for-manual-ui-review.md` (seeds data into the
  stack once it runs)
- `tool-corpus/ops/self-signed-tls-cert.md`
- `library-corpus/container/docker-compose.md` (merge tags, healthcheck keys,
  `--wait`, project directory)
- `core/method/secrets-posture.md`, `core/method/stewardship-posture.md`
