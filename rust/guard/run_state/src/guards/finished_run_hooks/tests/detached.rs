// A BACKGROUND TASK'S SHELL HANDED TO INIT IS STILL THE HARNESS'S (499 T64): the harness daemon's background shell stands with init
// for its parent (2026-12-20, the coordinator's stand-in dispatcher `key-dispatch.sh` under `bash -c` pid 1284277, ppid 1, its fd 1
// the session's `tasks/bbpb61m07.output`), so the `make builder-brief` it ran every 120 s, its output the script's own log, read as
// an unwatched run and refused the coordinator's Stop 17 times that night (the GM: "Why do I keep seeing" it).

use std::path::{Path, PathBuf};

use super::super::with;
use super::{refused, world, World};

impl World {
    // The stand-in dispatcher: the task's shell (pid 60) under init writing `tasks/<task>.output`, its script (61) writing `kd.log`,
    // and `make builder-brief` (100) under the script in the clone, writing the script's log; the task's output.
    fn dispatcher(&self, task: &str) -> PathBuf {
        let tasks = self.root.join("tmp/-diagram/t/tasks");
        std::fs::create_dir_all(&tasks).unwrap();
        let out = tasks.join(format!("{task}.output"));
        std::fs::write(&out, "").unwrap();
        let log = self.root.join("kd.log");
        std::fs::write(&log, "").unwrap();
        let script = ["bash", "-c", "bash key-dispatch.sh > kd.log 2>&1"];
        self.add(60, "bash", 1, Path::new("/"), &script, Some(&out));
        let run = ["/bin/bash", "key-dispatch.sh"];
        self.add(61, "key-dispatch.sh", 60, Path::new("/"), &run, Some(&log));
        let brief = ["make", "builder-brief", "T=T1"];
        self.add(100, "make", 61, &self.clone, &brief, Some(&log));
        out
    }
}

// The session's own task, its shell under init: the run passes as tracked, said nowhere, and `judge` names it so; another session's
// task is left to that session.
// Asserts LIVE_RUN_NOT_ABANDONED.tracked_passes.
// Asserts LIVE_RUN_NOT_ABANDONED.starter_waits.
#[test]
fn a_make_under_the_session_s_own_task_shell_handed_to_init_is_tracked() {
    let w = world("detached-task");
    let out = w.dispatcher("bkd");
    w.launched("bkd", None);
    let tr = w.transcript(&[]);
    let said = w.quiet_stop(Some(&tr));
    let tracked = said.contains(
        "`make builder-brief` (pid 100) is still going; the harness will wake this session",
    ) && said.contains(&out.to_string_lossy().into_owned());
    assert!(tracked, "{said}");
    let args = vec!["judge".to_owned(), w.clone.to_string_lossy().into_owned()];
    assert!(with(&args, &w.ctx())
        .stdout
        .contains(" builder-brief tracked "));
    let other = world("detached-other");
    other.dispatcher("bpage");
    other.launched_in("page", "bpage", None);
    let tr = other.transcript(&[]);
    assert!(other
        .quiet_stop(Some(&tr))
        .contains("session page started it"));
}

// A detached make whose chain holds no task's output - its shell's output a plain log - is still the run the rule refuses.
// Asserts LIVE_RUN_NOT_ABANDONED.unwatched_refused.
#[test]
fn a_detached_chain_with_no_task_output_is_still_refused() {
    let w = world("detached-plain");
    let log = w.root.join("plain.log");
    std::fs::write(&log, "").unwrap();
    w.add(
        60,
        "bash",
        1,
        Path::new("/"),
        &["bash", "-c", "x"],
        Some(&log),
    );
    w.add(100, "make", 60, &w.clone, &["make", "land"], Some(&log));
    assert!(refused(&w.run("Stop")).contains("pid 100 `make land`"));
}
