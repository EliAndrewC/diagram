use std::process::{Command, Stdio};
use std::time::Duration;

// Only a TERM, and only one to a process that leads its own group, is passed on to the group.
// Asserts LANE_STOPPED_BY_COMMAND.term_ends_group.
#[test]
fn only_a_term_to_a_group_leader_reaches_the_group() {
    assert!(super::whole(15, 4242, 4242));
    assert!(!super::whole(15, 4241, 4242));
    assert!(!super::whole(2, 4242, 4242));
    assert!(!super::whole(15, 4242, u32::MAX));
    // A signal not passed on returns at once, nothing sent.
    super::stopped(2);
    // This process runs and is no zombie.
    assert!(!ended(&std::process::id().to_string()));
}

// Whether the process `pid` is gone, or a zombie that no one has reaped yet.
fn ended(pid: &str) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).map_or(true, |s| {
        s.rsplit_once(')')
            .is_some_and(|(_, rest)| rest.trim_start().starts_with('Z'))
    })
}

// A plain `kill <pid>` of a runner ends its child too. This test runs itself again as a runner would stand: the leader of its own
// group, as `setsid` starts it, with the TERM caught and a child running in its group as `make land` does. The TERM is sent to that
// pid alone.
// Asserts LANE_STOPPED_BY_COMMAND.term_ends_group.
#[test]
fn a_term_to_the_runner_alone_ends_its_group() {
    use std::os::unix::process::CommandExt as _;
    if let Some(note) = std::env::var_os("KARO_LANE_TERM_NOTE") {
        super::super::term::catch();
        #[expect(
            clippy::zombie_processes,
            reason = "the child stands as make land does under a runner, for the TERM to end with its group; nothing here may wait on it"
        )]
        let child = Command::new("sleep").arg("60").spawn().unwrap();
        std::fs::write(note, child.id().to_string()).unwrap();
        loop {
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    let dir = karo_os::tempdir::TempDir::new("lane-term");
    let note = dir.join("note");
    let mut runner = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "runner::term::tests::a_term_to_the_runner_alone_ends_its_group",
        ])
        .env("KARO_LANE_TERM_NOTE", &note)
        .process_group(0)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let gate = (0..5000)
        .find_map(|_| {
            std::thread::sleep(Duration::from_millis(2));
            std::fs::read_to_string(&note)
                .ok()
                .filter(|t| !t.is_empty())
        })
        .unwrap();
    let sent = Command::new("kill")
        .args(["-TERM", &runner.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let status = (0..5000)
        .find_map(|_| {
            std::thread::sleep(Duration::from_millis(2));
            runner.try_wait().unwrap()
        })
        .unwrap();
    let gone = (0..5000).any(|_| {
        std::thread::sleep(Duration::from_millis(2));
        ended(&gate)
    });
    // Kills the child by hand in case the catch failed, so that no test leaves a sleep behind.
    let _ = Command::new("kill").args(["-KILL", &gate]).status();
    assert!(gone, "the runner's child {gate} outlived its TERM");
    assert_eq!(status.code(), Some(143));
}
