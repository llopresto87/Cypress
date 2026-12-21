---
name: managed-edge-read-only-triage
description: Triage a slow or misbehaving shared uplink on an API-managed edge router using only read-only observation, in a fixed order that ends in a real line-rate test, and separate a local-data problem from upstream filtering by comparing answers per resolver. Invoke when "the line is slow / someone is hogging the internet" on a managed edge, or when a name resolves wrongly through the router.
id: skill.managed-edge-read-only-triage
tier: 2
kind: skill
title: managed-edge-read-only-triage, ordered read-only diagnosis of a shared uplink on an API-managed edge router
owns:
  - managed-edge-read-only-triage.saturation-order
  - managed-edge-read-only-triage.line-rate-test
  - managed-edge-read-only-triage.resolver-comparison
  - managed-edge-read-only-triage.probe-vantage
  - managed-edge-read-only-triage.routeros-commands
requires:
load_when:
  - "the internet is slow, someone is saturating the shared line, who is hogging the uplink"
  - "a hostname resolves to the wrong answer through the router, wrong DNS answer on the LAN"
  - "diagnose a managed edge router without changing anything"
stack:
  - library-corpus/galaxy/community.routeros
prevents: A slow shared uplink or a wrong DNS answer is met with configuration changes on the edge router before a read-only diagnosis has named the cause, so the change can make it worse.
est_tokens: 1992
---

# Suggested skill: managed-edge-read-only-triage

> Optional procedure, keyed to the router OS the collection above manages: when
> a shared uplink is slow or a name resolves wrongly, diagnose with read-only
> observation only, in a fixed order, before changing anything. Composes
> `core/method/incident-posture.md` (the hypothesis ledger each step adds to or
> rules out) by reference. The configuration changes a diagnosis motivates are
> out of scope here; they go through `skill-corpus/add-infrastructure-object-safely.md`.

## When to apply

- A shared uplink is slow and the question is whether the line is saturated,
  by whom, and whether the shaper that should be managing it is engaging.
- A hostname resolves to an unexpected answer through the router (a block page,
  a stale record, a `SERVFAIL`) and the question is whether the cause is local
  or upstream.

Every step below reads state; none changes it. A read-only pass is the whole
procedure: it ends by naming the cause, and the change is a separate, gated
move.

## Saturation triage, in order, ending in a line-rate test

Run these in order; each narrows the next, and the record carries each answer
as a hypothesis confirmed or ruled out:

1. **Is the uplink actually busy?** Read the WAN interface's current rate. If it
   is nowhere near the line's capacity, the slowness is not saturation and the
   rest of this list does not apply.
2. **Who is sending?** Read the connection tracking sorted by bytes per upstream
   peer. One connection carrying most of the traffic is the usual answer.
3. **Which device and port?** Map the busy address back through the lease table
   to a MAC and through the bridge host table to a physical port, so the
   talker is a device, not just an address.
4. **What are its live flows?** Read the active flows on that port to see what
   the device is doing, not only that it is busy.
5. **Is the shaper engaging?** Read the queue counters and drops. A shaper with
   zero drops under saturation is not engaging (see the trap below).
6. **What is the real line rate?** Run an actual rate test from a client. This
   is the step that distinguishes a saturated line from a slow one, and it is
   why the procedure ends here rather than at the queue counters. The
   result is bounded by any shaper in the path, so read it beside step 5.

**Zero drops plus a measured rate below the shaper's ceiling is the signature
of a shaper set above what the line delivers** (step 5 paired with step 6). Why
it never engages, and the fix, are invariant 1 of
`skill-corpus/galaxy/shared-line-qos-design.md`; this pass only names it.

## Resolver comparison, to separate local data from upstream filtering

When a name resolves wrongly, do not guess whether the cause is a local static
record, a cache, or the upstream resolver filtering it. Resolve the name against
each upstream resolver separately and compare the answers:

- Answers that agree across upstreams, but differ from what the router hands
  clients, point at **local** data: a static entry, a cache, or a local zone.
- An answer that differs **per upstream** points at upstream-side filtering (a
  block page, a `SERVFAIL`, a provider-rewritten record), which is not something
  a local change fixes.

A static override records one name only; it does not cure an upstream that
rewrites a whole zone, and the durable remedy (a different upstream, a local
resolver) is the owner's call recorded in the ledger.

Static DNS records are per router: a record belongs on the router whose
resolver the clients query, which the DHCP server's and the VPN peers' DNS
settings decide. A record placed on the other router does not resolve for
those clients while every check on the router holding it passes.

## Vantage: a probe from the device proves the device's path only

A fetch or ping run on the router proves the router-originated path, not a
client's. Vary and record the source address of each probe (`src-address`),
and list in the record the client paths that were not tested; a sentence such
as "it works from every VLAN" is written only for the paths probed (observed
in practice: three router-originated fetches were first recorded as proof for
every client network).

## Appendix: commands for a RouterOS 7 edge

Observed in practice on a worked saturation incident; each line is a read.

| step | command and reading rule |
|---|---|
| 1 busy? | `/interface monitor-traffic <wan> once`, per WAN |
| 2 who? | `/ip firewall connection print terse without-paging where orig-bytes>5000000`; the source LAN address is the host |
| 3 device and port | the DHCP lease table with dynamic entries included, then `/interface bridge host print terse where on-interface=<port>` |
| 4 live flows | `/tool torch <port> duration=8s` |
| 5 shaper engaging | the queue tree read with all fields (bytes, drops, sub-queue counts per class), not a filtered view |
| 6 line rate | a rate test from a LAN client against a public endpoint |
| resolver | `:resolve <name> server=<upstream>`, once per upstream |

Reading rules:

- Inspect RAW before the filter table, with hit counters: a packet dropped in
  RAW never reaches the filter, so filter counters say nothing about it.
- An API read hides dynamic, built-in and default fields unless asked for
  them (the include-dynamic and unfiltered toggles of the collection's read
  module), so an entry absent from a filtered view is not absent from the
  device.
- Pass a multi-word menu path or a quoted filter as JSON extra-vars: a path
  passed as `key=value` is split on the space and reads the wrong menu (the
  extra-vars pitfall, `library-corpus/pypi/ansible-core.md`).
- The CLI transport's command timeout trips `where a or b` filters and some
  long prints (library page, "Long-running prints hit the SSH command
  timeout"): narrow the query or read the API view instead.
- A continuous tool (`ping`, `tcping`) needs `count=`, or the read never
  returns.

## Reference files

- `core/method/incident-posture.md` (the hypothesis ledger each step confirms
  or rules out)
- `skill-corpus/galaxy/shared-line-qos-design.md` (the design question a
  non-engaging shaper raises)
- `skill-corpus/add-infrastructure-object-safely.md` (the gated path for any
  change a diagnosis motivates)
- `skill-corpus/galaxy/network-device-change-operating-protocol.md` (the
  diagnose lane this pass runs in, and the layer table of false conclusions)
- `library-corpus/galaxy/community.routeros.md` (the read modules, the CLI
  timeout and the transports the commands run over)
