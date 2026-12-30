## 14.2.0 — open SSH folders in the Workspace (2026-12-30)

CYPRESS Workspace 0.4.0 can save a folder on another machine as a project or a bookmark and open a terminal in it over SSH. The rest of CYPRESS is unchanged from 14.1.7.

- **Add SSH…** in Projects and Bookmarks saves a destination, a remote folder and what to start there: a shell, Claude Code, OpenCode, Codex or Prime Agent.
- A restored pane waits for **Start console**. If resume is on, it then asks the remote agent for its latest session in that folder. When several panes share the same destination, folder and agent, each starts fresh.
- tmux and GNU Screen are optional. Choose one to rejoin a terminal session that is still running on the remote host.
- If the connection or the folder fails, the pane says so and stays remote. It never falls back to a local terminal.

### Before you use it

Your system OpenSSH client must already trust the host and log in with a key that needs no prompt. The remote login shell must understand POSIX commands. Remote files do not open in the document inspector.

Saving the first SSH folder upgrades `workspace.json` to version 9, and older Workspace builds refuse that file. Back up `~/.cypress-workspace` (`%LOCALAPPDATA%\cypress-workspace` on Windows) first if you may go back.

### Verification limits

SSH was tested on Linux with a stand-in client, and with real tmux and GNU Screen sessions on the same machine. It has not been tested against a live remote host, or by hand on macOS or Windows.
