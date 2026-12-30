//! An SSH folder is a remote string, never a path on the Workspace host.
use super::harness_resume::{Harness, Record};
use std::io;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    Project,
    Bookmark,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Program {
    Shell,
    Claude,
    OpenCode,
    Codex,
    Prime,
    Tmux,
    Screen,
}

impl Program {
    pub(super) const ALL: [Self; 7] = [
        Self::Shell,
        Self::Claude,
        Self::OpenCode,
        Self::Codex,
        Self::Prime,
        Self::Tmux,
        Self::Screen,
    ];

    fn harness(self) -> Option<Harness> {
        match self {
            Self::Claude => Some(Harness::Claude),
            Self::OpenCode => Some(Harness::OpenCode),
            Self::Codex => Some(Harness::Codex),
            Self::Prime => Some(Harness::Prime),
            _ => None,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Shell => "Shell",
            Self::Tmux => "tmux",
            Self::Screen => "GNU Screen",
            _ => self.harness().unwrap().label(),
        }
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Shell => "shell",
            Self::Tmux => "tmux",
            Self::Screen => "screen",
            _ => self.harness().unwrap().key(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Target {
    pub kind: Kind,
    pub destination: String,
    pub folder: String,
    pub program: Program,
}

impl Target {
    pub(super) fn valid_destination(&self) -> bool {
        fn component(text: &str) -> bool {
            let mut bytes = text.bytes();
            bytes
                .next()
                .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
                && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
        }
        self.destination.len() <= 255
            && match self.destination.split_once('@') {
                Some((user, host)) => component(user) && component(host),
                None => component(&self.destination),
            }
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        if !self.valid_destination() {
            return Err("Use a host, user@host or SSH alias, up to 255 ASCII characters.".into());
        }
        if !self.folder.starts_with('/') {
            return Err("Start the remote folder with /.".into());
        }
        if self.folder.len() > 1024 || self.folder.chars().any(char::is_control) {
            return Err(
                "Use up to 1024 bytes with no control characters in the remote folder.".into(),
            );
        }
        Ok(())
    }

    pub(super) fn matches_row(&self, row: &Row) -> bool {
        self.kind == row.target.kind && self.same_folder(&row.target)
    }

    pub(super) fn same_folder(&self, other: &Self) -> bool {
        self.destination == other.destination && self.folder == other.folder
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Row {
    pub target: Target,
    pub name: String,
    pub pinned: bool,
    pub last_opened: u64,
}

impl Row {
    pub(super) fn new(target: Target) -> Self {
        let base = target
            .folder
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("");
        let name = super::registration::clean_name(base);
        Self {
            target,
            name: if name.is_empty() {
                "/".to_owned()
            } else {
                name
            },
            pinned: false,
            last_opened: 0,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Edit {
    Add(Row),
    Touch(Target, u64),
    Pin(Target, bool),
    Rename(Target, String),
    Remove(Target),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Pane {
    pub target: Target,
    pub session: String,
}

impl Pane {
    pub(super) fn new(target: Target) -> io::Result<Self> {
        target.validate().map_err(io::Error::other)?;
        let mut bytes = [0; 16];
        crate::fsid::random_bytes(&mut bytes)?;
        let session = format!("cw-{:032x}", u128::from_be_bytes(bytes));
        Ok(Self { target, session })
    }

    pub(super) fn validate(&self) -> io::Result<()> {
        self.target.validate().map_err(io::Error::other)?;
        if !self.session.strip_prefix("cw-").is_some_and(|id| {
            id.len() == 32
                && id
                    .bytes()
                    .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        }) {
            return Err(io::Error::other("Invalid SSH pane session name"));
        }
        Ok(())
    }
}

/// Resolve the client directly. On Windows the harness lookup also accepts
/// scripts, which would add a local shell to the argument boundary.
pub(super) fn command(pane: &Pane, resume: bool) -> io::Result<portable_pty::CommandBuilder> {
    pane.validate()?;
    let path = std::env::var_os("PATH");
    #[cfg(unix)]
    let client = super::registration::harness::find_on_path("ssh", path.as_deref());
    #[cfg(windows)]
    let client = path.as_ref().and_then(|path| {
        std::env::split_paths(path)
            .filter(|dir| dir.is_absolute())
            .map(|dir| dir.join("ssh.exe"))
            .find(|file| file.is_file())
    });
    let client = client.ok_or_else(|| io::Error::other("OpenSSH client not found on PATH"))?;
    let mut command = portable_pty::CommandBuilder::new(client);
    command.arg("-tt");
    for option in [
        "BatchMode=yes",
        "PreferredAuthentications=publickey",
        "PubkeyAuthentication=yes",
        "PasswordAuthentication=no",
        "KbdInteractiveAuthentication=no",
        "ConnectionAttempts=1",
        "ConnectTimeout=15",
        "StrictHostKeyChecking=yes",
        "VerifyHostKeyDNS=no",
        "UpdateHostKeys=no",
        "ForwardAgent=no",
        "ForwardX11=no",
        "ClearAllForwardings=yes",
        "PermitLocalCommand=no",
        "ControlPath=none",
        "EscapeChar=none",
    ] {
        command.args(["-o", option]);
    }
    let destination = pane.target.destination.as_str();
    let host = match destination.split_once('@') {
        Some((user, host)) => {
            command.args(["-l", user]);
            host
        }
        None => destination,
    };
    command.args(["--", host]);
    command.arg(remote_command(pane, resume));
    Ok(command)
}

const SHELL: &str = r#"exec "${SHELL:-/bin/sh}" -i"#;

/// The remote login shell receives one command. Only the folder needs
/// quoting: session names have a restricted alphabet, and all other words
/// come from fixed program choices and the harness's id-free arguments.
fn remote_command(pane: &Pane, resume: bool) -> String {
    let folder = pane.target.folder.replace('\'', r#"'\''"#);
    let enter = format!("cd -P '{folder}' || exit 1\n");
    let session = &pane.session;
    let program = pane.target.program;
    let launch = match program {
        Program::Shell => return enter + SHELL,
        Program::Tmux => {
            format!("tmux -L cypress-workspace -f /dev/null new-session -A -s {session}")
        }
        Program::Screen if resume => format!("name={session}\n{RESUME_SCREEN}"),
        Program::Screen => format!("screen -c /dev/null -m -S {session}"),
        _ => Record::new(program.harness().unwrap(), None, resume).typed_line(),
    };
    let label = program.label();
    format!(
        "{enter}if {launch}; then exit 0; fi\n\
         printf '%s\\n' '{label} could not start or exited with an error.' \
         'Opening a remote shell in the saved folder.' >&2\n{SHELL}"
    )
}

// Screen's selectors accept prefixes. Attach only by the single live,
// complete PID.NAME from its C-locale listing. A failed attach must never
// reach creation, and an unrecognised listing is not evidence of absence.
const RESUME_SCREEN: &str = r#"resume_screen() {
    command -v screen >/dev/null || { printf '%s\n' 'GNU Screen is not installed.' >&2; return 1; }
    listing=$(LC_ALL=C screen -ls)
    lookup_status=$?
    socket=$(printf '%s\n' "$listing" | LC_ALL=C awk -v name="$name" -v status="$lookup_status" '
        BEGIN { FS = "\t" }
        { sub(/\r$/, "") }
        /^$/ { next }
        /^No Sockets found in .+[.]$/ { empty++; next }
        /^There (is a screen|are screens) on:$/ { headers++; next }
        /^\t[0-9]+[.]/ && NF == 3 {
            count++
            if (substr($2, index($2, ".") + 1) == name) {
                matches++
                if ($NF == "(Attached)" || $NF == "(Detached)") live = $2
            }
            next
        }
        /^[0-9]+ Sockets? in .+[.]$/ { totals++; total = $0 + 0; next }
        { invalid = 1 }
        END {
            if (invalid) exit 1
            if (status == 1 && empty == 1 && !headers && !count && !totals) exit 0
            if (status != 0 || empty || headers != 1 || totals != 1 || !total ||
                total != count || matches > 1 || (matches && !live)) exit 1
            print live
        }') || { printf '%s\n' 'Cannot identify a unique Screen session.' >&2; return 1; }
    if [ -n "$socket" ]; then
        unset STY
        screen -x "$socket"
    else
        screen -c /dev/null -m -S "$name"
    fi
}
resume_screen"#;
