---
name: recover-a-headless-device
description: Reflash or recover a device with no screen or console, over its only network link, without losing it, with the recovery path known first, one change per flash, checksums at both ends, the image's dry-run check, a detached flash and patience before calling it down. Invoke when firmware has to be written to a headless device or one stopped answering after a flash.
id: skill.recover-a-headless-device
tier: 2
kind: skill
title: recover-a-headless-device, reflashing over the only link without losing the device
owns:
  - recover-a-headless-device.recovery-first
  - recover-a-headless-device.safe-flash
  - recover-a-headless-device.down-verdict
requires:
load_when:
  - "flash new firmware on a headless device over the network"
  - "the device stopped answering after the flash, is it bricked"
  - "recover a device with no screen or console"
prevents: A device reached by one link is flashed with no known way back, with a damaged or wrong image or several changes at once, then declared dead during an upgrade that was still running, or power-cycled halfway through a write.
est_tokens: 1030
---

# Suggested skill: recover-a-headless-device

> Optional procedure for writing firmware to a device that has no screen or
> console and is reached over one network link, and for getting it back.
> **Composes** `core/method/host-parity.md` (the lockout guard before the
> first mutation) by reference.

**Instantiate by supplying:** `<device>`, `<image>`, `<last-good-image>`,
`<recovery-path>` (how the bootloader accepts an image when the system does
not start) and `<person>` (who can touch the device).

## When to apply

- Firmware or a whole system image is to be written to such a device.
- It stopped answering after a write or a restart.

## 1. Know the way back before the first flash

Replaces working it out on a dead device. Read the maker's or the firmware
project's instructions for `<recovery-path>`, confirm it works even when the
system is restarting in a loop, and have `<last-good-image>` and its checksum
at hand. Say what needs `<person>`. Do not count on a watchdog to reset a hung
device, and do not read indicator-light codes from memory.

## 2. Change one thing per flash

Replaces bundling fixes. Build from the last image proven on this device,
change only what differs, and take the evidence first. A second change in the
same image leaves a failure with two suspects.

## 3. Check the image at both ends

Replaces trusting the transfer. Compare the checksum on the sending side and
on the device (and with the publisher's, for a downloaded image), then run the
platform's dry-run image check. A check that refuses the image stops the run:
a force flag skips the checks that protect the device, and a failed write may
have no rollback.

## 4. Flash detached from the session

Replaces a write that dies when the link drops. Start it so that it survives
the session closing (`nohup` or `setsid`; a minimal shell may offer only
`start-stop-daemon -b`). An upload area held in memory is empty after a
restart, so check the file and the free space just before the write.

## 5. Wait for several failures before calling it down

Replaces reading one probe. The old system can keep answering while the
upgrade runs, and a first start can be slow. Require several consecutive failed
probes, over longer than the longest start you have seen, both to count the old
system gone and to declare the device lost. Do not cut power while a write may
be running.

- A new host key is expected after a flash that erases settings. Remove only
  that device's entry (`ssh-keygen -R <host>`).
- If it answers on no IPv4 address, try its IPv6 link-local address on the
  directly connected interface (`fe80::…%<iface>`): an addressing mistake
  leaves that path open.

## 6. Recover

Replaces trying steps in a row. Give `<person>` one physical step at a time,
with its timing, and wait for what they saw before the next. Restore
`<last-good-image>` first, then investigate the failed one away from the
device.

## Reference files

- `core/method/host-parity.md`
