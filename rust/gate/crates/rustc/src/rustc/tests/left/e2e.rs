// The one whole run that leaves real processes behind (491 D4). No description stands in for it: that the run ends at its exit while a
// process still holds its pipe, and that what it left is dead when it returns, are the kernel's to show.

use super::super::*;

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
    karo_base::poll::until(ten, ten / 5000, || !running(pid))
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
