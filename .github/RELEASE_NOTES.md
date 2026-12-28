## 14.1.7 — stop blocking finished work (2026-12-28)

A review of the changes since 14.0.0 found places where finished work could not be accepted, and one guard that had weakened. These are fixed.

- The shell guard again checks `bash -c`, `sh -c` and `eval` commands behind wrappers such as `flock`, `watch` and `xargs`.
- A replaced review no longer blocks delivery. Repeated spawn rows from older logs count once. A real ID collision can be cleared with `brief.py --reconcile ID --evidence REF`, which leaves the logs as they are.
- Runs with an empty Rust or Go test target can pass when other tests ran. Ordinary log lines no longer turn a passing run into a failure.
- An increment can delete a file if its row declares it under `Files deleted:`. Paths with brackets or parentheses can be reviewed.
- A re-install no longer stops halfway on a `plant:` block with lists or hyphenated keys.
- The spec and plan checks again catch open rows under a renamed status column, and accept punctuation, fenced headings and progress tables. Grafts accept ordinary spec index tables.
- Recovery after `cd` records the files that were read.
- CYPRESS Workspace: middle click pastes the newest selection on X11, Relocate keeps history with a folder that still exists, and several clipboard, file-watch and settings-loading faults are fixed.

### Upgrading

This is the first tagged release since 14.0.0. If you are coming from 14.0.0, also read the 14.0.1 to 14.1.6 entries in `CHANGELOG.md`.

Run the normal graft. A specification approved while a check result was recorded in it may report a changed scope once; approve it again. A wrapper that hides a test runner's exit code is now caught only when it prints a standard runner summary.

The Workspace changes were tested on macOS. The Linux and Windows code was type-checked at most, and nothing was run on either.
