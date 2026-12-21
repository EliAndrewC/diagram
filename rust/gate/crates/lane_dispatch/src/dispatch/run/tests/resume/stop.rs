// `make run-stop` (494 T49): the runner's builder of a task ended with every process of its, its task held, its tree freed only where
// clean, and its end read as the session's stop; and each refusal, nothing written. The whole path is the lane's flow test
// (`lane/src/flow/tests/run_stop.rs`), red on the old code.

use std::os::unix::process::CommandExt as _;
use std::process::{Child, Command};

use l7r_gate_core::Reply;
use l7r_gate_task_base::run_held::{briefing, briefing_path};
use l7r_lane::pool_hold;

use super::super::super::stop::{cli, STOPPED};
use super::super::git;
use super::*;
use crate::dispatch::builder::SHELL;

const STATE: &str = "477 T16; NOT met: its context cap; nothing staged or committed";
const NOW: &str = "2026-12-14T08:40:00Z";
const MARKER: &str = "run-477-T16";
const WHY: &str = "the GM set it aside";

// `make run-stop` of `task` for `reason`, `proc` the `/proc` read, its release answered by the script `release` (each command kept
// in `ran`).
fn stop_on(h: &Held, (task, reason): (&str, &str), proc: &Path, release: &str) -> Reply {
    let shell = h.t.path().join("shell");
    let ran = h.t.path().join("ran");
    let script = format!("#!/bin/sh\necho \"$2\" >> '{}'\n{release}\n", ran.display());
    l7r_gate_core::write_executable(&shell, &script);
    let env = |k: &str| match k {
        "T" => Some(task.to_owned()),
        "F" => Some("477".to_owned()),
        "REASON" => Some(reason.to_owned()),
        "LANE_RUN_STOP_TERM_S" => Some("0.4".to_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    cli(&h.common, &env, NOW, proc)
}

fn stop(h: &Held, task: &str) -> Reply {
    stop_on(h, (task, WHY), Path::new("/proc"), "exit 0")
}

fn ran(h: &Held) -> String {
    std::fs::read_to_string(h.t.path().join("ran")).unwrap_or_default()
}

// `script` run in `h`'s tree under the builder's marker, leading a group of its own as the runner starts one, once its `READY` has
// run (a file `ready-<n>` beside the tree).
fn process(h: &Held, n: u8, script: &str) -> Child {
    let ready = h.t.path().join(format!("ready-{n}"));
    let script = script.replace("READY", &format!("touch '{}'", ready.display()));
    let child = Command::new("sh")
        .args(["-c", &script])
        .current_dir(&h.tree)
        .env("L7R_LANE_AGENT", MARKER)
        .process_group(0)
        .spawn()
        .unwrap();
    assert!(within(|| ready.exists()));
    child
}

// `h`'s builder at work as `pid`: its dispatch the last, the one before it read ended.
fn at_work(h: &Held, pid: u32) {
    let end = json!({"move": ENDED, "task": h.name, "agent_log": "/a/1.log", "owes": true});
    log::append(&h.common, "2026-12-14T08:02:00Z", moves::MOVE, &end).unwrap();
    let mv = json!({"move": DISPATCHED, "task": h.name, "run": RUN, "pid": pid, "agent_log": "/a/2.log", FIELD: h.tree.to_string_lossy(), "marker": MARKER, "report": h.report.to_string_lossy(), "cmd": h.cmd});
    log::append(&h.common, "2026-12-14T08:03:00Z", moves::MOVE, &mv).unwrap();
}

fn refused(r: &Reply, why: &str) {
    assert_eq!(r.code, 1, "{}", r.stdout);
    assert!(r.stderr.contains(why), "{}", r.stderr);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_deaf_to_a_term_and_a_check_that_went_on_without_it_are_both_ended() {
    let h = held("t49-stop", STATE);
    git(&h.tree, &["init", "-q"]);
    let stands = l7r_base::poll::stands(h.t.path());
    let deaf = format!("trap '' TERM; READY; while {stands}; do sleep 0.1; done");
    let (mut builder, mut check) = (process(&h, 1, &deaf), process(&h, 2, "READY; sleep 30"));
    at_work(&h, builder.id());
    let r = stop(&h, "T16");
    let ended = [&mut builder, &mut check].map(|c| c.try_wait().unwrap().is_some());
    // the test's own processes, whatever the asserts say
    for c in [&mut builder, &mut check] {
        let _ = c.kill();
        let _ = c.wait();
    }
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(ended, [true, true]);
    let lift = " freed. To offer it again: make pool-hold CLEAR=1 TASKS=\"477 T16\"";
    assert!(r.stdout.contains(lift), "{}", r.stdout);
    assert_eq!(ran(&h), "make builder-tree-release T=T16 F=477\n");
    assert_eq!(pool_hold::read(&h.common)[0].reason, WHY);
    let stops = moves_named(&h.common, STOPPED);
    assert_eq!(
        (stops.len(), &stops[0]["agent_log"]),
        (1, &json!("/a/2.log"))
    );
    // its end the session's stop: no wake, no resume, though its tree is its task's still and the hold lifted
    let _ = pool_hold::clear(&h.common, &[]);
    let _ = swept(&h);
    let ends = moves_named(&h.common, ENDED);
    assert_eq!(ends[1]["stopped"], WHY);
    assert!(woke(&h.common).is_empty());
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 2);
    // and no attempt: the one before it alone is counted
    let lines = log::read(&h.common);
    let d = lines.iter().rfind(|l| l["move"] == DISPATCHED).unwrap();
    let tries = super::super::super::restart::attempts(&lines, d);
    assert_eq!(tries.len(), 1);
    refused(&stop(&h, "T16"), "no run-list builder of it is at work");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_tree_with_changes_or_whose_release_is_refused_stays_held() {
    // a repair's, named by its id; its process gone already, as a kill by hand leaves it
    let h = held_as("t49-stop-dirty", STATE, "477 T16 (repair r9)", "");
    git(&h.tree, &["init", "-q"]);
    std::fs::write(h.tree.join("new.rs"), "fn f() {}\n").unwrap();
    let r = stop(&h, "r9");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let kept = "still held: it has changes git status lists; once they are kept or dropped: make builder-tree-release T=T16 F=477";
    assert!(r.stdout.contains(kept), "{}", r.stdout);
    assert!(ran(&h).is_empty());
    assert_eq!(pool_hold::read(&h.common)[0].name, "r9");
    let h = held("t49-stop-unfreed", STATE);
    git(&h.tree, &["init", "-q"]);
    let no = "echo 'no slot' >&2; exit 1";
    let r = stop_on(&h, ("T16", WHY), Path::new("/proc"), no);
    let kept = "still held - its release refused: no slot";
    assert!(r.stdout.contains(kept), "{}", r.stdout);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_stop_with_nothing_to_stop_or_no_right_to_is_refused_and_writes_nothing() {
    let h = held("t49-stop-no", STATE);
    let proc = h.t.path().join("proc");
    let unwritten = |h: &Held| {
        assert!(moves_named(&h.common, STOPPED).is_empty());
        assert!(pool_hold::read(&h.common).is_empty());
    };
    let r = stop_on(&h, ("T16", "gone"), &proc, "exit 0");
    assert!(r.code == 2 && r.stderr.contains("make run-stop T="));
    assert_eq!(stop(&h, "").code, 2);
    refused(&stop(&h, "T17"), "no run-list builder of it is at work");
    let runner_s = |k: &str| match k {
        "T" => Some("T16".to_owned()),
        "F" => Some("477".to_owned()),
        "REASON" => Some(WHY.to_owned()),
        l7r_lane::lane_wake::agent::ENV => Some("run-477-T17".to_owned()),
        _ => None,
    };
    let r = cli(&h.common, &runner_s, NOW, &proc);
    refused(&r, "the coordinating session alone");
    unwritten(&h);
    // its hand-in under way: `builder-done` on the command line of a process under it. No process has these pids (past the kernel's
    // `pid_max`), so no signal reaches one.
    let (pid, below) = (2_000_000_000_u32, 2_000_000_001_u32);
    let fake = |p: u32, parent: u32, cmd: &str| {
        let dir = proc.join(p.to_string());
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("stat"), format!("{p} (x) S {parent} 0 0\n")).unwrap();
        std::fs::write(dir.join("environ"), format!("L7R_LANE_AGENT={MARKER}\0")).unwrap();
        std::fs::write(dir.join("cmdline"), cmd).unwrap();
    };
    fake(pid, 1, "claude\0-p\0");
    fake(below, pid, "make\0builder-done\0");
    at_work(&h, pid);
    let r = stop_on(&h, ("T16", WHY), &proc, "exit 0");
    refused(&r, "its hand-in is under way");
    unwritten(&h);
    // its processes outliving a KILL: the stop and the hold stand, the tree kept
    fake(below, pid, "cargo\0");
    let r = stop_on(&h, ("T16", WHY), &proc, "exit 0");
    refused(&r, "outlived a KILL");
    assert_eq!(moves_named(&h.common, STOPPED).len(), 1);
    assert!(ran(&h).is_empty() && pool_hold::read(&h.common).len() == 1);
    // handed in: the tree no longer its task's
    let h = held("t49-stop-handed", STATE);
    pool(&h.common, &h.tree, &[]);
    refused(&stop(&h, "T16"), "is no longer its task's: it handed in");
    unwritten(&h);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_stop_waits_for_a_resume_under_way_and_ends_the_builder_it_started() {
    let h = held("t49-stop-resumed", STATE);
    git(&h.tree, &["init", "-q"]);
    let lock = briefing(&h.common, "477 T16", 4343);
    let r = std::thread::scope(|s| {
        let r = s.spawn(|| stop(&h, "T16"));
        std::thread::sleep(std::time::Duration::from_millis(400));
        assert!(moves_named(&h.common, STOPPED).is_empty());
        // the resume's builder, gone by the time the stop reads it
        at_work(&h, 2_000_000_000);
        drop(lock);
        r.join().unwrap()
    });
    assert_eq!(r.code, 0, "{}", r.stderr);
    let s = moves_named(&h.common, STOPPED);
    assert_eq!(s[0]["agent_log"], "/a/2.log");
    // 494 T78: the stop names itself in the lock it takes
    let stamp = std::fs::read_to_string(briefing_path(&h.common, "477", "T16")).unwrap();
    assert_eq!(stamp, format!("{} make run-stop", std::process::id()));
}
