// A crate's test run that leaves a process behind fails by name, and the process is ended (`left.rs`).

use super::*;

// Is process `pid` still running (not gone, not a zombie)?
fn running(pid: &str) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| {
        s.rsplit_once(") ")
            .is_some_and(|(_, r)| !r.starts_with('Z'))
    })
}

// Has process `pid` ended within about 10 s (a SIGKILL lands at once, but the kernel's exit and the reap are not instant on a loaded
// machine)? Polled, never a fixed sleep: a test's own GUESS cap.
fn ends(pid: &str) -> bool {
    let ten = std::time::Duration::from_secs(10);
    l7r_base::poll::until(ten, ten / 5000, || !running(pid))
}

// The one whole run over real processes: a stand-in that starts a `sleep` holding its output and another holding none of it, and waits
// on neither. The run ends at its exit and not at the pipe's end 30 s on, names the first under `HELD` (`drain.rs`), is red for both by
// name, and has ended both when it returns.
// Asserts COMPILER_RUNS_SUPERVISED.leaks_named.
// Asserts COMPILER_RUNS_SUPERVISED.pipes_drained.
#[test]
fn a_test_run_that_leaves_processes_behind_fails_by_name_and_they_are_ended() {
    let (root, _, _) = two_crates();
    let body = "case \"$*\" in \"test --tests --quiet\"*) sleep 30 & echo $! >> \"$(dirname \"$0\")/left\"; sleep 46.7 </dev/null >/dev/null 2>&1 & echo $! >> \"$(dirname \"$0\")/left\";; esac\necho 'test result: ok. 1 passed'";
    let world = world_with(&root, body);
    let began = std::time::Instant::now();
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    let took = began.elapsed();
    let left = std::fs::read_to_string(world.target.join("left")).unwrap();
    let pids: Vec<&str> = left.lines().collect();
    // this test's own process is running: the reader's every line taken, whatever the kill's timing
    assert!(running(&std::process::id().to_string()));
    let ended = pids.iter().all(|pid| ends(pid));
    let quiet = std::process::Stdio::null();
    let _ = Command::new("kill").args(&pids).stderr(quiet).status();
    assert_eq!(done.code, 1);
    assert!(ended, "{pids:?} were left running");
    // half the holder's 30 s, not a speed: a coverage build on a loaded host can take past 2 s here
    assert!(took < std::time::Duration::from_secs(15), "{took:?}");
    let said = &done.stderr;
    let (holder, quiet) = (
        format!("pid {} (sleep 30)", pids[0]),
        format!("pid {} (sleep 46.7)", pids[1]),
    );
    let held = said.lines().find(|l| l.starts_with("rust-checks: HELD: "));
    assert!(
        held.is_some_and(|l| l.contains(&holder) && !l.contains(&quiet)),
        "{said}"
    );
    let line = said
        .lines()
        .find(|l| l.starts_with("rust-checks: the tests left 2 processes running"));
    assert!(
        line.is_some_and(|l| l.contains(&holder) && l.contains(&quiet)),
        "{said}"
    );
}

// `marked` over a fake `/proc`: a process holding the run's `TMPDIR` is named; a zombie, one gone mid-read, one whose `TMPDIR` only
// starts with the run's, this process, and an entry that is no pid are not.
// Asserts COMPILER_RUNS_SUPERVISED.leaks_named.
#[test]
fn the_left_processes_are_read_from_proc_by_the_run_s_tmpdir() {
    use super::super::left::marked;
    let dir = scratch("left-proc");
    let proc = dir.join("proc");
    let fake = |pid: &str, state: &str, tmp: &str| {
        let at = proc.join(pid);
        std::fs::create_dir_all(&at).unwrap();
        let stat = format!("{pid} (s h) {state} 1 {}0\n", "0 ".repeat(18));
        std::fs::write(at.join("stat"), stat).unwrap();
        std::fs::write(at.join("environ"), format!("A=1\0TMPDIR={tmp}\0")).unwrap();
        std::fs::write(at.join("cmdline"), "sleep\x005\0").unwrap();
    };
    fake("30", "S", "/t/run");
    fake("31", "Z", "/t/run");
    fake("32", "S", "/t/run-other");
    fake("33", "S", "/t/run");
    std::fs::remove_file(proc.join("33/stat")).unwrap();
    fake("34", "S", "/t/run");
    std::fs::create_dir_all(proc.join("self")).unwrap();
    let found = marked(&proc, Path::new("/t/run"), 34);
    assert_eq!(found, [(30, "pid 30 (sleep 5)".to_owned())]);
}
