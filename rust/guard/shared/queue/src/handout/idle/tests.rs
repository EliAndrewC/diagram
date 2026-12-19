// 477 T698: a held tree whose run-list builder ended, briefed no more and with no launched builder alive, is held idle; the
// reader's words name it.
// GUARD_EDIT_OK: feature 477 T698 - the held-idle trees' tests

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::*;
use l7r_base::tempdir::TempDir;

fn tree(path: &str, tasks: &[&str], since: &str) -> Tree {
    Tree {
        tree: PathBuf::from(path),
        feature: "477".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: since.to_owned(),
    }
}

fn moved(m: &str, utc: &str, task: &str, log: &str, b: &str) -> Value {
    json!({"utc": utc, "event": "move", "move": m, "task": task, "agent_log": log, "builder": b})
}

fn brief(utc: &str, b: &str) -> Value {
    json!({"utc": utc, "event": "brief", "tree": b, "detail": "477 T656"})
}

#[test]
fn a_hold_whose_run_list_builder_ended_since_it_was_taken_is_idle_until_briefed() {
    let t = tree("/p/b2", &["T656"], "2026-12-17T11:12:23Z");
    let dispatched = moved(
        DISPATCHED,
        "2026-12-17T11:15:32Z",
        "477 T656",
        "/l/a.log",
        "/p/b2",
    );
    let ended_at = json!({"utc": "2026-12-17T12:25:04Z", "event": "move", "move": ENDED, "agent_log": "/l/a.log"});
    let lane = [dispatched.clone(), ended_at.clone()];
    // a resume's builder ended later in the same hold: the last end is read
    let resumed = [
        dispatched.clone(),
        ended_at.clone(),
        moved(
            DISPATCHED,
            "2026-12-17T12:30:00Z",
            "477 T656",
            "/l/b.log",
            "/p/b2",
        ),
        json!({"utc": "2026-12-17T12:50:00Z", "event": "move", "move": ENDED, "agent_log": "/l/b.log"}),
    ];
    let first = [brief("2026-12-17T11:12:23Z", "/p/b2")];
    assert_eq!(
        ended(&resumed, &first, &t).as_deref(),
        Some("2026-12-17T12:50:00Z")
    );
    // the first brief, before the end, leaves it idle
    let pool = [brief("2026-12-17T11:12:23Z", "/p/b2")];
    assert_eq!(
        ended(&lane, &pool, &t).as_deref(),
        Some("2026-12-17T12:25:04Z")
    );
    // a brief after the end: it counts again
    let again = [brief("2026-12-17T12:40:00Z", "/p/b2")];
    assert_eq!(ended(&lane, &again, &t), None);
    // no end yet, a dispatch only: at work
    assert_eq!(ended(&[dispatched], &pool, &t), None);
    // an end before the hold's since (an earlier hold's builder): not this hold's
    let later = tree("/p/b2", &["T656"], "2026-12-17T13:00:00Z");
    assert_eq!(ended(&lane, &pool, &later), None);
    // another tree's or another task's dispatch is not this hold's
    let other = [
        moved(
            DISPATCHED,
            "2026-12-17T11:15:32Z",
            "477 T656",
            "/l/a.log",
            "/p/b3",
        ),
        ended_at.clone(),
    ];
    assert_eq!(ended(&other, &pool, &t), None);
    let task = [
        moved(
            DISPATCHED,
            "2026-12-17T11:15:32Z",
            "477 T65",
            "/l/a.log",
            "/p/b2",
        ),
        ended_at.clone(),
    ];
    assert_eq!(ended(&task, &pool, &t), None);
    // a repair's dispatch names `<holder> (repair <id>)`
    let repair = [
        moved(
            DISPATCHED,
            "2026-12-17T11:15:32Z",
            "477 T656 (repair r9)",
            "/l/a.log",
            "/p/b2",
        ),
        ended_at,
    ];
    assert!(ended(&repair, &pool, &t).is_some());
    // a free tree, or a since that does not parse, is never idle
    assert_eq!(
        ended(&lane, &pool, &tree("/p/b2", &[], "2026-12-17T11:12:23Z")),
        None
    );
    assert_eq!(ended(&lane, &pool, &tree("/p/b2", &["T656"], "soon")), None);
}

// A stand-in process `pid` under `proc`, running, its environment holding the runner's marker `mark`.
fn process(proc: &Path, pid: u64, mark: &str) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), format!("{pid} (claude) S 1 0")).unwrap();
    std::fs::write(
        at.join("environ"),
        format!("{}={mark}\0", l7r_lane::lane_wake::agent::ENV),
    )
    .unwrap();
}

#[test]
fn the_held_idle_trees_are_read_from_the_logs_and_a_live_launch_keeps_one_counted() {
    let t = TempDir::new("handout-idle");
    let common = t.path().join(".git");
    let proc = t.path().join("proc");
    let trees = [
        tree("/p/b1", &["T698"], "2026-12-17T13:42:44Z"),
        tree("/p/b2", &["T656"], "2026-12-17T11:12:23Z"),
        tree("/p/coordinator", &["coordinator"], "2026-12-02T19:49:22Z"),
        tree("/p/b3", &[], "2026-12-17T13:47:58Z"),
    ];
    // nothing held but the free tree: nothing read
    assert!(held_idle_in(&common, &proc, &trees[3..]).is_empty());
    let lane = l7r_base::names::lane_dir(&common).join(l7r_base::names::LANE_LOG);
    std::fs::create_dir_all(lane.parent().unwrap()).unwrap();
    let lines = [
        moved(
            DISPATCHED,
            "2026-12-17T11:15:32Z",
            "477 T656",
            "/l/a.log",
            "/p/b2",
        ),
        json!({"utc": "2026-12-17T12:25:04Z", "event": "move", "move": ENDED, "agent_log": "/l/a.log"}),
        json!({"utc": "2026-12-17T12:26:00Z", "event": "knob"}),
    ];
    let text: String = lines.iter().fold(String::new(), |mut folded, l| {
        let _ = writeln!(folded, "{l}");
        folded
    });
    std::fs::write(&lane, text).unwrap();
    std::fs::write(
        common.join(l7r_base::names::POOL_LOG),
        format!("{}\n", brief("2026-12-17T11:12:23Z", "/p/b2")),
    )
    .unwrap();
    let idle = held_idle_in(&common, &proc, &trees);
    assert_eq!(
        said(&idle),
        "b2 (477 T656, its builder ended 2026-12-17T12:25:04Z)"
    );
    // a builder the runner's launch record names alive in b2: counted
    let record = l7r_lane::lane_wake::launched::path(&common);
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::fs::write(
        &record,
        "{\"tree\":\"/p/b2\",\"pid\":41,\"marker\":\"run-477-T656\"}\n",
    )
    .unwrap();
    process(&proc, 41, "run-477-T656");
    assert!(held_idle_in(&common, &proc, &trees).is_empty());
    assert_eq!(said(&[]), "");
}

// The pool-idle Stop's count (`builder_queue::held_at`) passes a held-idle tree over as the handout's count does.
#[test]
fn the_pool_idle_stop_s_count_leaves_a_held_idle_tree_out() {
    let t = TempDir::new("handout-idle-stop");
    let common = t.path().join(".git");
    let trees = [
        tree("/p/b1", &["T698"], "2026-12-17T13:42:44Z"),
        tree("/p/b2", &["T656"], "2026-12-17T11:12:23Z"),
    ];
    let read = l7r_lane::lane_wake::Reading::new(common.clone());
    assert_eq!(crate::builder_queue::held_at(&read, &trees, 2), Some(2));
    assert_eq!(crate::builder_queue::held_at(&read, &trees, 3), None);
    let lane = l7r_base::names::lane_dir(&common).join(l7r_base::names::LANE_LOG);
    std::fs::create_dir_all(lane.parent().unwrap()).unwrap();
    let lines = [
        moved(
            DISPATCHED,
            "2026-12-17T11:15:32Z",
            "477 T656",
            "/l/a.log",
            "/p/b2",
        ),
        json!({"utc": "2026-12-17T12:25:04Z", "event": "move", "move": ENDED, "agent_log": "/l/a.log"}),
    ];
    std::fs::write(
        &lane,
        lines.iter().fold(String::new(), |mut folded, l| {
            let _ = writeln!(folded, "{l}");
            folded
        }),
    )
    .unwrap();
    let read = l7r_lane::lane_wake::Reading::new(common);
    assert_eq!(crate::builder_queue::held_at(&read, &trees, 2), None);
    assert_eq!(crate::builder_queue::held_at(&read, &trees, 1), Some(1));
}
