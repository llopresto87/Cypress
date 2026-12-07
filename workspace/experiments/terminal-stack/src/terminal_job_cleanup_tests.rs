use super::*;
use std::path::Path;

struct JobFiles<'a>(&'a Path);

impl Drop for JobFiles<'_> {
    fn drop(&mut self) {
        for name in ["job.sh", "background.ready", "background.exited"] {
            let _ = std::fs::remove_file(self.0.join(name));
        }
    }
}

const JOB: &str = r#"
trap 'printf HUP > "$HOME/$1.exited"; exit 0' HUP
printf READY > "$HOME/$1.ready"
# Bound the job's lifetime even when a cleanup regression leaves it running.
for tick in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
    /bin/sleep 0.2
done
"#;

fn wait_for(mut condition: impl FnMut() -> bool, description: &str) {
    let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
    while !condition() {
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {description}"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

fn start_shell(home: &Path) -> Session {
    let mut command = CommandBuilder::new("/bin/bash");
    command.args(["--noprofile", "--norc", "-i"]);
    command.env("HOME", home);
    command.env("TMPDIR", home);
    command.env("PATH", "/bin:/usr/bin");
    command.env("LC_ALL", "C");
    std::fs::write(home.join("job.sh"), JOB).unwrap();
    Session::open_command_in(command, home, true, TerminalSize::DEFAULT).unwrap()
}

#[test]
#[ignore = "requires two disposable macOS job-control PTYs"]
fn background_hangup_is_scoped_to_the_closed_shell() {
    let projects = dynamic_panes::SyntheticProjects::create().unwrap();
    let first = projects.working_directory(false).unwrap();
    let second = projects.working_directory(true).unwrap();
    let _job_files = [JobFiles(first), JobFiles(second)];
    let mut closing = start_shell(first);
    let mut survivor = start_shell(second);
    for session in [&mut closing, &mut survivor] {
        session.write(b"/bin/bash ./job.sh background &\n").unwrap();
    }
    wait_for(
        || first.join("background.ready").is_file() && second.join("background.ready").is_file(),
        "background jobs in both shells",
    );

    let closing_state = closing.cleanup_state.clone();
    drop(closing);
    assert_eq!(closing_state.load(Ordering::Acquire), 1);
    wait_for(
        || first.join("background.exited").is_file(),
        "first Bash background hangup",
    );
    assert_eq!(
        std::fs::read(first.join("background.exited")).unwrap(),
        b"HUP"
    );
    assert!(!second.join("background.exited").exists());
    survivor.write(b"printf '\\nSURVIVOR_%s\\n' OK\n").unwrap();
    wait_for(
        || {
            survivor.receive();
            survivor
                .rows()
                .iter()
                .any(|row| row.trim() == "SURVIVOR_OK")
        },
        "continued output in the other PTY",
    );

    let survivor_state = survivor.cleanup_state.clone();
    drop(survivor);
    assert_eq!(survivor_state.load(Ordering::Acquire), 1);
    wait_for(
        || second.join("background.exited").is_file(),
        "second Bash background hangup",
    );
    assert_eq!(
        std::fs::read(second.join("background.exited")).unwrap(),
        b"HUP"
    );
}
