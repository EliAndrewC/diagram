// The lane runner's runs are not the session's. The runner (`karo-gate lane --work`, detached to init) runs `make builder-brief` in
// the coordinator's tree for each task it hands out, and a Stop must not refuse the coordinator's turn over it.

use std::path::Path;

use super::{refused, world};

// The runner's brief, its make the child of the runner's `sh -c`, lets the turn close and is said nowhere; the session's own
// detached make beside it is still refused, alone.
// Asserts LIVE_RUN_NOT_ABANDONED.runner_set_aside.
#[test]
fn a_make_the_lane_runner_started_is_not_the_session_s() {
    let w = world("lane-runner");
    let common = w.clone.join(".git");
    let c = common.to_string_lossy().into_owned();
    w.add(
        40,
        "karo-gate",
        1,
        Path::new("/"),
        &["/x/karo-gate", "lane", "--work", &c],
        None,
    );
    w.add(
        41,
        "sh",
        40,
        &w.clone,
        &["sh", "-c", "make builder-brief"],
        None,
    );
    w.add(
        42,
        "make",
        41,
        &w.clone,
        &["make", "builder-brief", "T=T1"],
        None,
    );
    assert_eq!(w.run("Stop"), Vec::new());
    assert!(w.procs().judge_runs(&w.clone).is_empty());
    let log = w.root.join("mine.log");
    std::fs::write(&log, "").unwrap();
    w.add(100, "make", 1, &w.clone, &["make", "done"], Some(&log));
    let said = refused(&w.run("Stop"));
    assert!(said.contains("pid 100 `make done`") && !said.contains("pid 42"));
}

// A headless builder the runner started is a harness of its own: its run is the harness's to wake, the runner above it
// notwithstanding; and the correctness tier's runner (`--work --tier check`) is a runner as the lane's is.
// Asserts LIVE_RUN_NOT_ABANDONED.runner_set_aside.
// Asserts LIVE_RUN_NOT_ABANDONED.tracked_passes.
#[test]
fn a_harness_under_the_runner_still_holds_its_own_run() {
    let w = world("lane-runner-builder");
    w.add(
        40,
        "karo-gate",
        1,
        Path::new("/"),
        &["/x/karo-gate", "lane", "--work", "--tier", "check", "/c"],
        None,
    );
    w.add(50, "claude", 40, Path::new("/"), &["claude", "-p"], None);
    w.add(100, "make", 50, &w.clone, &["make", "done"], None);
    let roots = w.procs().judge_runs(&w.clone);
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].line(), "100 done tracked the harness");
    w.add(60, "sh", 40, &w.clone, &["sh", "-c", "make x"], None);
    w.add(101, "make", 60, &w.clone, &["make", "x"], None);
    assert_eq!(w.procs().judge_runs(&w.clone).len(), 1);
}

// A make of a quiet job (`make quiet-job`) is not the session's to wait on: the job's end is said in the lane's log.
// Asserts LIVE_RUN_NOT_ABANDONED.runner_set_aside.
#[test]
fn a_make_of_a_quiet_job_is_not_the_session_s() {
    let w = world("quiet-job");
    let job = ["/x/karo-gate", "lane", "--quiet-job", "i", "/s.sh", "land"];
    w.add(40, "karo-gate", 1, &w.clone, &job, None);
    w.add(41, "bash", 40, &w.clone, &["bash", "/s.sh"], None);
    w.add(42, "make", 41, &w.clone, &["make", "done"], None);
    assert_eq!(w.run("Stop"), Vec::new());
}
