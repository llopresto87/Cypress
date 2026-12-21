---
name: harden-docker-host
description: Bring a Linux host that runs Docker to a security floor idempotently, applying each control in order and proving it active (key-only SSH, an operator-gated firewall, the daemon as a root surface, loopback binding past the iptables trap, updates, least exposure, confinement and log rotation). Invoke before a first bring-up or to audit an existing host.
id: skill.harden-docker-host
tier: 2
kind: skill
title: harden-docker-host, the ordered and verified security floor for a Docker host
owns:
  - harden-docker-host.ordered-floor
  - harden-docker-host.verify-each-control
  - harden-docker-host.root-owned-recovery
  - harden-docker-host.temporary-port-exposure
requires:
load_when:
  - "harden the docker host"
  - "security baseline for an ubuntu docker server"
  - "audit an existing docker host's hardening"
  - "docker inside an lxc container fails"
  - "read or copy root-owned files without sudo, the account is in the docker group"
  - "temporarily expose an internal container port, give outside access to the database for a while"
prevents: A host is called hardened because commands ran, while published ports bypass the firewall, password login stays on, and a firewall change applied in-session locks the operator out.
est_tokens: 2857
---

# Suggested skill: harden-docker-host

> Optional procedure: bring a Linux host (recent Ubuntu LTS, e.g. 24.04 /
> 26.04) that runs Docker to a security floor, idempotently, and prove each
> control is actually active. Owns the *procedure*; the *what/why* of each
> control lives in `library-corpus/container/docker-host-hardening.md`, and
> this skill applies that floor in order and gates it. Run by `reliability`
> during bring-up, called from the deploy method's host-prep step, or on
> demand to audit an existing host. Parameterized by `<host>`, `<ssh-user>`,
> `<ssh-key>`.

## When to apply

- Before the first `compose up` on a fresh host (a bring-up precondition).
- Auditing or re-baselining an existing host: the procedure is a no-op-safe
  re-run, so it doubles as a drift check.
- Any time `reliability` stands up or hands over infrastructure.

Apply the whole floor on every host, one on a private or "internal-only"
network included: network position is not a control.

## The procedure (idempotent; apply then verify each; presence is not enforcement)

Apply the floor from `docker-host-hardening.md` in this order, and after each
control verify it is actually active:

0. **Prepare the host when Docker runs inside an LXC guest.** Skip this step
   on a VM or bare metal. The hypervisor side (the CT `features`, raw `lxc.*`
   lines) is `library-corpus/platform/proxmox-ve.md`; the guest side, with
   the failure modes and the security trade, is the "Docker inside an LXC
   guest" section of `docker-host-hardening.md`. Do not start with Compose
   errors, because a guest that cannot run one container makes every
   Compose symptom misleading:
   1. Ask the operator to enable `nesting` on the CT, plus `keyctl` for an
      unprivileged CT, and to restart the CT. This is a hypervisor act that
      the guest cannot perform.
   2. Gate the runtime before any Compose work, with the check that
      section names (a throwaway container exits 0; `docker info` shows the
      cgroup version, cgroup driver and storage driver in use).
   3. If container creation fails with a permission error on a sysctl write,
      that is the section's unprivileged-CT failure mode: stop and take its
      fallback to the operator, a privileged CT reserved for this one
      workload or a VM. Record the choice and the security trade it makes.
   4. Re-run the gate after every hypervisor, guest kernel or engine
      upgrade.

1. **Deploy user + SSH.** Ensure a non-root user with scoped `sudo`. Set SSH
   key-only: `PasswordAuthentication no` and
   `PermitRootLogin prohibit-password`, so root logs in by public key only (the
   deploy method connects as root by key) and no account logs in by password.
   Reload sshd.
   Verify: a password auth attempt, as root or any user, is refused; the key
   still logs in. Keep the old session open until a new key session logs in,
   so a bad sshd config cannot lock you out.
2. **Firewall, operator-gated.** The host firewall is the one control that can
   lock you out or collide with an upstream firewall (the hypervisor / LXC
   host, a cloud security group), so it is operator-gated: propose a
   default-deny-inbound ruleset that opens only the published edge port(s),
   and apply it on the operator's explicit go-ahead from an out-of-band
   session, because the SSH session you are in is the one it could sever. If
   declined, record that and rely on loopback binding (step 4) for
   containment; sensitive ports still bind to loopback only. Verify (only when
   applied): the edge answers; a sensitive port is refused off-host.
3. **Docker daemon as a root-equivalent surface.** Enable rootless Docker or
   `userns-remap`; keep the socket local to the host and mounted only into
   trusted containers; hold `docker`-group membership as tightly as root,
   because it is root. On a host that already holds data, test
   `userns-remap` against the existing named volumes and bind mounts on a
   copy or in a maintenance window first; `docker-host-hardening.md`
   (user-namespace remapping) says what breaks. Verify: the daemon socket is
   not listening on any TCP port; container root ≠ host root. The same
   equivalence is the one sanctioned way to reach root-owned files from an
   account with no passwordless `sudo` ("Recover root-owned files through
   daemon-group membership", below).
4. **The ufw-vs-Docker-iptables trap.** Confirm a `-p`-published port is not
   reachable off-host *past* a firewall "deny"; bind sensitive ports to
   loopback (`127.0.0.1:host:container`) rather than trusting the host firewall
   to contain Docker's own iptables rules. Verify from off-host.
5. **Automatic security updates + lifecycle.** Enable unattended security
   upgrades; confirm the OS line and the engine are supported. Verify: the
   timer is active; the release is supported.
6. **Least-exposure defaults.** Containers run non-root, `no-new-privileges`,
   dropped capabilities, read-only secret/cert mounts, resource caps. Verify on
   a representative container.
7. **Daemon-level confinement and log rotation.** Apply the log-rotation
   setting from `docker-host-hardening.md`. Verify from the operator's
   machine over SSH, not from a report the host writes about itself: read
   the security options and the logging driver with the check that page
   gives ("Prove the confinement is on") and compare them with the intended
   floor (AppArmor or SELinux, seccomp, and userns or rootless where you
   chose it). Repeat the check after every host or engine change.

Record each control as applied+verified or absent-with-reason in the host's
`operations.md` / `verification.md` runbook: a hardening step that ran but
asserted nothing is a green lie.

## Recover root-owned files through daemon-group membership

When the login account has no passwordless `sudo` but is in the daemon's
group (step 3: that membership is root), files a container wrote as root can
be read, copied or re-owned through a throwaway root container. A bind mount
is not a sandbox: this is a privilege escalation, and it is auditable, because
the daemon log records the API call. Do not reach for it where one `sudo`
command would do.

1. **Run a throwaway root container with the narrowest mount.** Mount only the
   path you need, read-only when you only read it, and pass `--rm` so nothing
   outlives the operation. A minimal image has BusyBox, not GNU tools: wrap
   the command in `sh -c` and use BusyBox's flags.
2. **Archive into a directory the calling user owns.** Write the archive
   through a second mount of a directory the login user owns, so the result
   is reachable without the container.
3. **Extract and `chown` inside the container, and preserve ownership.** Where
   files must land re-owned, do it inside the container, and keep the original
   owners and groups instead of flattening every file to the login user: the
   service that wrote them reads them back as its own user.
4. **Verify from inside a container.** Compare sizes and file counts inside a
   container, not as the login user: `du` run as the login user under-reports
   or fails on directories it cannot traverse, and reads as a short copy.

An operation that recurs wants a tool card (`skill.toolcraft`), not a
remembered command line.

## A temporary, authorized exposure of an internal port

When the owner authorizes reaching an internal-only service port from outside
for a bounded time (a database a migration tool must reach, say), expose it
with a sidecar the deployment never touches. Observed in practice on a
single-host Compose estate, measured before and after, with its end
condition observed firing on a recorded reboot.

1. **Mechanism: a forwarder outside the Compose project.**
   `docker run -d --name <sidecar> --network host --restart=no <tcp-forwarder image>@sha256:<digest>`,
   listening on `<port>` and forwarding to `<container-ip>:<port>`. Host
   network plus the target's fixed container IP is deliberate: the sidecar
   holds no endpoint on the project's network, so a `compose down` cannot fail
   on a network with active endpoints, and a target recreated on a new IP
   leaves the forwarder FAILING CLOSED (it listens with nothing behind it)
   instead of following the target. The target container is untouched.
2. **Prove what listens, at the protocol level.** A port that accepts a TCP
   connection proves nothing about who answers. Speak the service's protocol:
   for PostgreSQL, send the protocol's `SSLRequest` message and read the
   one-byte answer (`N`, observed in practice, meant the server offered no
   TLS). Then read the server's client-authentication configuration inside the
   container and show that remote connections require a password scheme while
   any trust rule is loopback-only.
3. **Know its lifecycle before you report it.**

   | event | effect on the sidecar |
   |---|---|
   | redeploy of the Compose project | neither sees nor removes it |
   | target recreated on a new IP | listens with nothing behind it (fails closed) |
   | host reboot | gone (`--restart=no`) |
   | teardown | one `docker rm -f <sidecar>` |

   The operator's expectation that "the next deploy will wipe it" is wrong, and
   that is the load-bearing half of this table: the exposure ends by teardown
   or reboot, never by a deploy.
4. **Record the authorization chain exactly.** Who refused, who overrode, and
   what corroborated the environment class, in the host's runbook as a
   standing deviation with its end condition. The exposure becomes a finding
   the moment the environment is promoted to a production class.

## Reference files

- `library-corpus/container/docker-host-hardening.md` (the floor: *what* to
  harden and *why*; this page is the *how*, in order, with a gate per control)
- `library-corpus/platform/proxmox-ve.md` (the hypervisor side of step 0)
- `agents/06-reliability.md` (the agent that runs this), `agents/05-security.md`
- `skill-corpus/deploy-fleet-on-remote-docker-host.md` (the bring-up whose
  host-prep step calls this)
- `templates/docs/runbooks/{operations,verification}.md` (where results land)
