// Would catch a refused run-list brief never being tried again, so that a refusal whose cause has cleared needs the list set
// again. It is tried on a later sweep, each refusal writing its `run-refused` move alone until it has stood past its bound
// (`refused/tests.rs`).

use karo_lane::lane_wake::take_unread;

use super::super::{next, REFUSED};
use super::{moves_named, repo, run_list, PROGRAM};
use crate::dispatch::stand;

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_refused_brief_is_tried_again_its_move_alone_written() {
    let (_t, common) = repo("t453-retry");
    run_list(&common, &["477 T446", "485 T01"], "2026-12-13T04:01:06Z");
    let env = |k: &str| (k == PROGRAM).then(|| "/no/such/claude".to_owned());
    let refusing = "echo 'builder-tree: refused - the clone holds 1 commit staging lacks'; exit 2";
    let pick = || Some(("477 T446".to_owned(), refusing.to_owned()));
    assert_eq!(next(&common, &env, "2026-12-13T04:39:29Z", pick()).len(), 1);
    assert!(take_unread(&common).is_empty());
    // tried again: its brief run, its refusal's move written, no wake
    let again = next(&common, &env, "2026-12-13T04:41:00Z", pick());
    assert_eq!(again.len(), 1);
    assert_eq!(again[0]["move"], REFUSED);
    assert!(take_unread(&common).is_empty());
    assert_eq!(moves_named(&common, REFUSED).len(), 2);
}

// A refusal move of `task` under run `run` at `utc`, its heads `heads` (none where empty).
fn refusal(task: &str, run: &str, utc: &str, heads: &str) -> serde_json::Value {
    let mut l =
        serde_json::json!({"utc": utc, "event": "move", "move": REFUSED, "task": task, "run": run});
    if !heads.is_empty() {
        l["heads"] = serde_json::json!(heads);
    }
    l
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_refused_task_is_held_back_a_minute_or_until_the_heads_move() {
    let at = |utc: &str| karo_os::iso::parse(utc).unwrap();
    let lines = vec![
        refusal("477 T446", "r", "2026-12-13T04:39:29Z", "a b"),
        refusal("483 T59", "r", "2026-12-13T04:38:00Z", "a b"),
        refusal("483 T59", "r", "2026-12-13T04:39:50Z", "a b"),
        refusal("485 T01", "another", "2026-12-13T04:39:29Z", "a b"),
        refusal("485 T02", "r", "2026-12-13T04:39:29Z", ""),
        serde_json::json!({"utc": "2026-12-13T04:39:29Z", "event": "owed", "task": "485 T03", "run": "r"}),
    ];
    // inside the minute, the heads unmoved: each task's last refusal under the run holds it; another run's, one with no heads and
    // another event do not
    let held = super::super::held_back(&lines, "r", at("2026-12-13T04:39:59Z"), 60.0, "a b");
    assert_eq!(held, ["477 T446", "483 T59"]);
    // 483 T59's last refusal, not its first, starts its minute
    let held = super::super::held_back(&lines, "r", at("2026-12-13T04:40:10Z"), 60.0, "a b");
    assert_eq!(held, ["477 T446", "483 T59"]);
    let held = super::super::held_back(&lines, "r", at("2026-12-13T04:40:29Z"), 60.0, "a b");
    assert_eq!(held, ["483 T59"]);
    // the heads moved (the clone's commit filed): none is held
    assert!(
        super::super::held_back(&lines, "r", at("2026-12-13T04:39:59Z"), 60.0, "a c").is_empty()
    );
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_sweep_briefs_listed_tasks_until_a_refusal_no_pick_or_its_bound() {
    use super::super::{dispatch_all, heads, DISPATCHED};
    let (t, common) = repo("t453-all");
    let stub = t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\nexit 0\n");
    let program = stub.to_string_lossy().into_owned();
    // a start asks for its program first, on its own thread, which then has the stand too
    let share = t.sharing();
    let env = |k: &str| {
        (k == PROGRAM).then(|| {
            share();
            program.clone()
        })
    };
    let now = ("2026-12-13T05:00:00Z", 60.0);
    let brief = |task: &str| {
        let tree = t.path().join(task.replace(' ', "-"));
        std::fs::create_dir_all(&tree).unwrap();
        format!(
            "printf 'BUILDER-BRIEF {task} KIND=fix JOBS=1 TREE={}\\n'",
            tree.display()
        )
    };
    let pick = |back: &[String]| {
        ["477 T446", "477 T450", "483 T59"]
            .into_iter()
            .find(|n| {
                !back.contains(&(*n).to_owned())
                    && moves_named(&common, DISPATCHED)
                        .iter()
                        .all(|d| d["task"] != *n)
            })
            .map(|n| {
                let cmd = if n == "483 T59" {
                    "echo 'builder-brief: refused - its opening check'; exit 2".to_owned()
                } else {
                    brief(n)
                };
                (n.to_owned(), cmd)
            })
    };
    // no run list: nothing
    assert!(dispatch_all(&common, &env, now, &pick, 5).is_empty());
    run_list(
        &common,
        &["477 T446", "477 T450", "483 T59"],
        "2026-12-13T04:52:52Z",
    );
    // 477 T446 refused a minute ago under these heads: passed over, the next two tried in one sweep, the refusal ending it
    let held = serde_json::json!({"move": REFUSED, "task": "477 T446", "run": "2026-12-13T04:52:52Z", "said": "x", "heads": heads(&common)});
    crate::log::append(&common, "2026-12-13T04:59:30Z", crate::moves::MOVE, &held).unwrap();
    // bounded: one tree, one brief
    let made = dispatch_all(&common, &env, now, &pick, 1);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["task"], "477 T450");
    let made = dispatch_all(&common, &env, now, &pick, 5);
    let tasks: Vec<&str> = made.iter().filter_map(|l| l["task"].as_str()).collect();
    assert_eq!(tasks, ["483 T59"]);
    assert_eq!(made[0]["move"], REFUSED);
    // past its minute 477 T446 is briefed again
    let later = ("2026-12-13T05:00:31Z", 60.0);
    let made = dispatch_all(&common, &env, later, &pick, 5);
    assert_eq!(made[0]["task"], "477 T446");
    assert_eq!(made[0]["move"], DISPATCHED);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_sweep_beside_the_step_runs_each_poll_until_it_is_stopped() {
    let (t, common) = repo("t453-beside");
    karo_lane::tiers::set(
        t.path(),
        karo_lane::tiers::RUN_DISPATCH,
        "runner",
        super::BY,
    )
    .unwrap();
    let mv = serde_json::json!({"move": super::super::DISPATCHED, "task": "477 T1", "run": "u", "pid": 4_294_967_000_u64, "agent_log": "/a/1.log", "marker": "run-x"});
    crate::log::append(&common, "2026-12-13T05:00:00Z", crate::moves::MOVE, &mv).unwrap();
    // its sweep reads the ended builder within a poll, while the work runs; the work's own end returned once the thread stops
    let read = super::super::with_beside(&common, crate::supervised::Which::Check, 0.05, || {
        use std::time::Duration;
        let (bound, every) = (Duration::from_secs(60), Duration::from_millis(2));
        karo_base::poll::until(bound, every, || {
            !moves_named(&common, super::super::ENDED).is_empty()
        })
    });
    assert!(read);
    assert_eq!(moves_named(&common, super::super::ENDED).len(), 1);
}

// A step that panics ends the runner with its sweeps stopped, so that its lock is let go and the supervisor starts another.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_step_that_panics_stops_the_sweeps_beside_it() {
    let (_t, common) = repo("t47-beside-panic");
    let ended = std::panic::catch_unwind(|| {
        super::super::with_beside(&common, crate::supervised::Which::Check, 0.05, || {
            panic!("the step's own")
        })
    });
    let words = ended.map(|()| "").unwrap_err();
    assert_eq!(words.downcast_ref::<&str>(), Some(&"the step's own"));
}

// The sweep waits its poll between runs: a stop the second run sets ends it, a poll's wait between them (no timing of the test's own).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_sweep_beside_waits_a_poll_between_runs_and_ends_at_its_stop() {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
    let (_t, common) = repo("t453-poll");
    let (stop, runs) = (AtomicBool::new(false), AtomicUsize::new(0));
    let began = std::time::Instant::now();
    super::super::beside((&common, "ends"), 0.005, &stop, &|_| {
        let second = runs.fetch_add(1, SeqCst) == 1;
        stop.store(second, SeqCst);
    });
    assert_eq!(runs.load(SeqCst), 2);
    assert!(began.elapsed() >= std::time::Duration::from_millis(5));
}

// A lane repair the runner's brief was refused for is held back by its own name, never its task's, and its task never by the
// repair's.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_is_held_back_by_its_own_name_and_its_task_by_its_own() {
    use karo_queue::handout::Pick;
    let pick = |tasks: &[&str], repair: bool| Pick {
        key: "477".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        repair,
    };
    let back = [
        "477 T455 (repair r492)".to_owned(),
        "477 T1,T2 (repair r9)".to_owned(),
    ];
    assert!(super::super::holds(&back, &pick(&["T455"], true)));
    assert!(super::super::holds(&back, &pick(&["T1", "T2"], true)));
    assert!(!super::super::holds(&back, &pick(&["T455"], false)));
    assert!(!super::super::holds(&back, &pick(&["T45"], true)));
    let task = ["477 T455".to_owned()];
    assert!(super::super::holds(&task, &pick(&["T455"], false)));
    assert!(!super::super::holds(&task, &pick(&["T455"], true)));
}
