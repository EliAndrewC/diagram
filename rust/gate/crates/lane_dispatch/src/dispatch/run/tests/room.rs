// The sweeps with no run list: what is asked before a builder starts, the back-off of a pick refused again and
// again, and a sweep that panics.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

use l7r_lane::pool_hold::run::STAND_IN;
use l7r_lane::{tiers::set, tiers::RUN_DISPATCH, tiers::START_ROOM_MIB, tiers::START_STALL_PCT};
use l7r_lane_facts::knobs::HAND_IN_BASE;
use serde_json::json;

use super::super::{
    beside, dispatch_all, held_back, refused, restart, CGROUP, DISPATCHED, ENDED, REFUSED,
};
use super::{ended, moves_named, repo, BY, PROGRAM};
use crate::{log, moves};

const NOW: &str = "2026-12-23T12:00:00Z";

// A container's cgroup in `dir`: 10 GiB its limit, `mib` MiB in use, `stall` percent of the last minute stalled.
fn cgroup(dir: &Path, mib: u64, stall: &str) {
    std::fs::create_dir_all(dir).unwrap();
    let put = |name: &str, text: String| std::fs::write(dir.join(name), text).unwrap();
    put("memory.max", format!("{}\n", 10_u64 << 30));
    put("memory.stat", format!("anon {}\n", mib << 20));
    put(
        "memory.pressure",
        format!("full avg10=0.00 avg60={stall} avg300=0.00 total=1\n"),
    );
}

// Catches a builder started into a container short of memory or stalled on it, which slows every builder in it to a crawl.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn no_builder_is_started_without_room_or_under_a_memory_stall() {
    let (t, common) = repo("s4-room");
    set(t.path(), HAND_IN_BASE, "staged", BY).unwrap();
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    let cg = t.path().join("cg");
    let env = |k: &str| match k {
        PROGRAM => Some("/bin/true".to_owned()),
        CGROUP => Some(cg.to_string_lossy().into_owned()),
        _ => None,
    };
    let brief = format!(
        "printf 'BUILDER-BRIEF 900 T1 KIND=fix JOBS=1 TREE={}\\n'",
        t.path().display()
    );
    let asked = AtomicUsize::new(0);
    let pick = |_: &[String]| {
        asked.fetch_add(1, SeqCst);
        Some(("900 T1".to_owned(), brief.clone()))
    };
    let sent = || dispatch_all(&common, &env, (NOW, 60.0), &pick, 1).len();
    cgroup(&cg, 9000, "0.00");
    assert_eq!(sent(), 0);
    cgroup(&cg, 1000, "25.00");
    assert_eq!(
        (sent(), asked.load(SeqCst)),
        (0, 0),
        "asked before the ranking is walked"
    );
    // the figures are the record's, read at each ask
    set(t.path(), START_STALL_PCT, "30", BY).unwrap();
    set(t.path(), START_ROOM_MIB, "9241", BY).unwrap();
    assert_eq!(sent(), 0);
    set(t.path(), START_ROOM_MIB, "9240", BY).unwrap();
    set(t.path(), START_STALL_PCT, "24", BY).unwrap();
    assert_eq!(sent(), 0);
    // room, and no run list: the pick is briefed under the stand-in
    cgroup(&cg, 1000, "0.00");
    assert_eq!(sent(), 1);
    assert_eq!(moves_named(&common, DISPATCHED)[0]["run"], STAND_IN);
}

// The lane's log says once that memory refuses the starts, and once that it no longer does.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_refusal_for_memory_is_logged_as_it_begins_and_as_it_ends() {
    use super::super::{handouts, NO_ROOM, ROOM};
    let (t, common) = repo("s4-room-said");
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    let cg = t.path().join("cg");
    let env = |k: &str| (k == CGROUP).then(|| cg.to_string_lossy().into_owned());
    for (mib, said) in [
        (1000, (0, 0)),
        (9000, (1, 0)),
        (9000, (1, 0)),
        (1000, (1, 1)),
        (1000, (1, 1)),
    ] {
        cgroup(&cg, mib, "0.00");
        let _ = handouts(&common, &env, NOW);
        let count = |m: &str| moves_named(&common, m).len();
        assert_eq!((count(NO_ROOM), count(ROOM)), said);
    }
}

// Catches a task lost for want of memory: an end is read once, so one read with no room for the next builder would leave its task to no
// one. An end that owes nothing starts no builder and is read at once.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn an_end_met_without_room_is_read_once_there_is_room() {
    let (t, common) = repo("s4-end");
    let cg = t.path().join("cg");
    let env = |k: &str| (k == CGROUP).then(|| cg.to_string_lossy().into_owned());
    let done = t.path().join("done.md");
    std::fs::write(
        &done,
        "STATE: 900 T2; handed in: y\nFOR THE SESSION: nothing owed\n",
    )
    .unwrap();
    for (task, report) in [
        ("900 T1", "/no/report.md"),
        ("900 T2", done.to_str().unwrap()),
    ] {
        let mv = json!({"move": DISPATCHED, "task": task, "run": STAND_IN, "pid": 4_294_967_000_u64, "agent_log": format!("/a/{task}.log"), "marker": "run-x", "report": report});
        log::append(&common, "2026-12-23T11:00:00Z", moves::MOVE, &mv).unwrap();
    }
    let read = || {
        let _ = ended(&common, &env, NOW, &t.path().join("proc"));
        let ends = moves_named(&common, ENDED);
        ends.iter()
            .map(|e| e["task"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    cgroup(&cg, 9000, "0.00");
    assert_eq!(read(), ["900 T2"]);
    cgroup(&cg, 1000, "0.00");
    assert_eq!(read(), ["900 T2", "900 T1"]);
}

// Catches a dispatcher that dies unseen: a sweep's thread that panics would end alone, its runner going on with no builder started.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_sweep_that_panics_is_said_and_the_next_one_runs() {
    let (_t, common) = repo("s4-panic");
    let (stop, runs) = (AtomicBool::new(false), AtomicUsize::new(0));
    beside((&common, "handouts"), 0.001, &stop, &|_| {
        let n = runs.fetch_add(1, SeqCst);
        stop.store(n == 3, SeqCst);
        assert!(n == 3, "the pool's file is cut short");
    });
    assert_eq!(runs.load(SeqCst), 4);
    // three times the same words: one wake
    let woke = l7r_lane::lane_wake::take_unread(&common);
    assert_eq!(woke.len(), 1, "{woke:?}");
    assert!(woke[0].contains("the runner's handouts sweep panicked - the pool's file is cut short"));
    // a panic with other words than a `String` or a `&str` is said without them
    let (stop, runs) = (AtomicBool::new(false), AtomicUsize::new(0));
    beside((&common, "ends"), 0.001, &stop, &|_| {
        stop.store(true, SeqCst);
        runs.fetch_add(1, SeqCst);
        std::panic::panic_any(7_u8);
    });
    let woke = l7r_lane::lane_wake::take_unread(&common);
    assert!(woke[0].contains("the runner's ends sweep panicked - ; it is tried again"));
}

// Catches a sweep kept busy by picks no brief takes: `staging` moves every few minutes, and each move would have every one of them
// briefed again before the walk came to a pick that can start.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn under_the_stand_in_a_pick_refused_again_and_again_waits_longer_each_time() {
    let start = l7r_base::iso::parse(NOW).unwrap();
    let line = |mv: &str, run: &str, stands: bool| json!({"utc": NOW, "event": "move", "move": mv, "task": "900 T1", "run": run, "heads": "a", refused::STANDS: stands});
    // whether `lines` hold the task back `after` seconds on, `staging` moved or not
    let held = |lines: &[serde_json::Value], after: f64, heads: &str| {
        let run = lines[0]["run"].as_str().unwrap();
        !held_back(lines, run, start + after, 60.0, heads).is_empty()
    };
    let refused = |n: usize| vec![line(REFUSED, STAND_IN, false); n];
    // the first three as under a list: a minute, or until the heads move
    assert!(held(&refused(3), 59.0, "a") && !held(&refused(3), 1.0, "b"));
    // then two minutes, four, and at the most ten, whatever the heads do
    assert!(held(&refused(4), 119.0, "b") && !held(&refused(4), 120.0, "b"));
    assert!(held(&refused(5), 239.0, "b") && !held(&refused(5), 240.0, "b"));
    assert!(held(&refused(40), 599.0, "b") && !held(&refused(40), 600.0, "b"));
    // a refusal that stands is not cleared by time: it waits until the heads move
    let stands = vec![line(REFUSED, STAND_IN, true); 4];
    assert!(held(&stands, 9000.0, "a") && !held(&stands, 9000.0, "b"));
    // a builder started: counted afresh
    let mut again = refused(9);
    again.push(line(DISPATCHED, STAND_IN, false));
    again.extend(refused(1));
    assert!(!held(&again, 1.0, "b"));
    // a run list's task is tried again as the heads move, however often it was refused
    let list = vec![line(REFUSED, "2026-12-23T00:00:00Z", false); 9];
    assert!(!held(&list, 1.0, "b"));
}

// Catches a task turned back after its hand-in that is held to the restarts of its first round: the stand-in is never set anew, so
// nothing else would start its count again.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn under_the_stand_in_a_task_s_restarts_are_counted_since_its_last_hand_in() {
    let sent = |run: &str, log: &str| json!({"event": "move", "move": DISPATCHED, "task": "900 T1", "run": run, "agent_log": log});
    let end = |log: &str, owes: bool| json!({"event": "move", "move": ENDED, "task": "900 T1", "agent_log": log, "owes": owes});
    for (run, count) in [(STAND_IN, 2), ("2026-12-23T00:00:00Z", 3)] {
        let lines = [
            sent(run, "1"),
            end("1", false),
            sent(run, "2"),
            end("2", true),
            sent(run, "3"),
        ];
        assert_eq!(restart::attempts(&lines, &lines[4]).len(), count, "{run}");
    }
}
