// A held tree whose run-list builder ended, briefed no more and with no launched builder alive, is held idle; the
// reader's words name it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::*;
use karo_os::tempdir::TempDir;

pub(super) fn tree(path: &str, tasks: &[&str], since: &str) -> Tree {
    Tree {
        tree: PathBuf::from(path),
        feature: "477".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: since.to_owned(),
    }
}

// The rule over whole logs, as one hold asks it.
fn ended(lane: &[Value], pool: &[Value], t: &Tree) -> Option<String> {
    super::ended(&Lines::of(lane, pool), t)
}

pub(super) fn moved(m: &str, utc: &str, task: &str, log: &str, b: &str) -> Value {
    json!({"utc": utc, "event": "move", "move": m, "task": task, "agent_log": log, "builder": b})
}

pub(super) fn brief(utc: &str, b: &str) -> Value {
    json!({"utc": utc, "event": "brief", "tree": b, "detail": "477 T656"})
}

// Asserts MEASURED_MAX_BUILDERS.idle_hold_uncounted.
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
pub(super) fn process(proc: &Path, pid: u64, mark: &str) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), format!("{pid} (claude) S 1 0")).unwrap();
    std::fs::write(
        at.join("environ"),
        format!("{}={mark}\0", karo_lane_facts::agent::ENV),
    )
    .unwrap();
}

// Asserts MEASURED_MAX_BUILDERS.idle_hold_uncounted.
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
    let lane = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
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
    std::fs::write(&lane, &text).unwrap();
    std::fs::write(
        common.join(karo_text::names::POOL_LOG),
        format!("{}\n", brief("2026-12-17T11:12:23Z", "/p/b2")),
    )
    .unwrap();
    let idle = held_idle_in(&common, &proc, &trees);
    assert_eq!(
        said(&idle),
        "b2 (477 T656, its builder ended 2026-12-17T12:25:04Z)"
    );
    // one command's askers share the answer, the free trees among those asked or not; a tree held anew is another question
    let command = memo::Scope::begin();
    let first = said(&held_idle_in(&common, &proc, &trees));
    std::fs::remove_file(&lane).unwrap();
    assert_eq!(said(&held_idle_in(&common, &proc, &trees[..3])), first);
    let again = [tree("/p/b2", &["T656"], "2026-12-17T13:00:00Z")];
    assert!(held_idle_in(&common, &proc, &again).is_empty());
    drop(command);
    assert!(held_idle_in(&common, &proc, &trees).is_empty());
    std::fs::write(&lane, text).unwrap();
    // a builder the runner's launch record names alive in b2: counted
    let record = karo_lane_facts::launched::path(&common);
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

// The idle rule's count (`builder_queue::held_at`) passes a held-idle tree over as the handout's count does.
// Asserts MEASURED_MAX_BUILDERS.idle_hold_uncounted.
#[test]
fn the_pool_idle_stop_s_count_leaves_a_held_idle_tree_out() {
    let t = TempDir::new("handout-idle-stop");
    let common = t.path().join(".git");
    let trees = [
        tree("/p/b1", &["T698"], "2026-12-17T13:42:44Z"),
        tree("/p/b2", &["T656"], "2026-12-17T11:12:23Z"),
    ];
    let read = karo_lane::lane_wake::Reading::new(common.clone());
    assert_eq!(crate::builder_queue::held_at(&read, &trees, 2), Some(2));
    assert_eq!(crate::builder_queue::held_at(&read, &trees, 3), None);
    let lane = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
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
    let read = karo_lane::lane_wake::Reading::new(common);
    assert_eq!(crate::builder_queue::held_at(&read, &trees, 2), None);
    assert_eq!(crate::builder_queue::held_at(&read, &trees, 1), Some(1));
}

// A restart move of the builder whose output is `/l/a.log`, as the lane's runner writes it.
pub(super) fn restart(m: &str, utc: &str, verdict: Option<&str>) -> Value {
    let mut l =
        json!({"utc": utc, "event": "move", "move": m, "task": "497 T07", "of": "/l/a.log"});
    if let Some(v) = verdict {
        l["verdict"] = json!(v);
    }
    l
}

// A restart under review keeps its place until its verdict is STOP or SPLIT, or the runner would brief another builder into it and the
// resume would make one past the count. A NONE or a brief again that did not start leaves it to the session's override, and keeps it.
// Asserts MEASURED_MAX_BUILDERS.idle_hold_uncounted.
#[test]
fn a_restart_under_review_keeps_its_place_until_its_verdict_gives_it_away() {
    let t = tree("/p/b7", &["T07"], "2026-12-19T17:57:00Z");
    let pool = [brief("2026-12-19T17:57:00Z", "/p/b7")];
    let base = vec![
        moved(
            DISPATCHED,
            "2026-12-19T21:11:27Z",
            "477 T07",
            "/l/a.log",
            "/p/b7",
        ),
        restart(REVIEW, "2026-12-19T22:08:07Z", None),
        json!({"utc": "2026-12-19T22:08:07Z", "event": "move", "move": ENDED, "agent_log": "/l/a.log"}),
    ];
    let with = |more: &[Value]| [base.as_slice(), more].concat();
    // its review open: held, no place free
    assert_eq!(ended(&base, &pool, &t), None);
    // CONTINUE, its brief again not yet made: still its own
    let go = restart(VERDICT, "2026-12-19T22:10:00Z", Some(CONTINUE));
    assert_eq!(ended(&with(&[go.clone()]), &pool, &t), None);
    // the session's override of a STOP, not yet briefed: its own
    let stop = restart(VERDICT, "2026-12-19T22:10:00Z", Some("STOP"));
    let over = restart(OVERRIDE, "2026-12-19T22:12:00Z", None);
    assert_eq!(ended(&with(&[stop.clone(), over]), &pool, &t), None);
    // STOP or SPLIT: the place is another's
    for v in [STOP, SPLIT] {
        let given = with(&[restart(VERDICT, "2026-12-19T22:10:00Z", Some(v))]);
        let got = ended(&given, &pool, &t);
        assert_eq!(got.as_deref(), Some("2026-12-19T22:08:07Z"), "{v}");
    }
    // NONE (no review given): the session's to override, its place kept
    let none = restart(VERDICT, "2026-12-19T22:10:00Z", Some("NONE"));
    assert_eq!(ended(&with(&[none]), &pool, &t), None);
    // a CONTINUE briefed again, started or not: kept (the session's override, or the resume's own place)
    for started in [false, true] {
        let tried = json!({"utc": "2026-12-19T22:10:01Z", "event": "move", "move": BRIEFED, "of": "/l/a.log", "started": started});
        let got = ended(&with(&[go.clone(), tried]), &pool, &t);
        assert_eq!(got, None, "{started}");
    }
    // another builder's review leaves this end idle
    let mut other = restart(REVIEW, "2026-12-19T22:08:07Z", None);
    other["of"] = json!("/l/z.log");
    assert!(ended(&[base[0].clone(), base[2].clone(), other], &pool, &t).is_some());
}

// The handout's count read from the logs (`builder_queue::held_at`): six held with one under review is the count reached, and its
// STOP frees a place.
// Asserts MEASURED_MAX_BUILDERS.idle_hold_uncounted.
#[test]
fn the_count_holds_a_tree_under_review_and_frees_it_on_a_stop() {
    let t = TempDir::new("handout-idle-restart");
    let common = t.path().join(".git");
    let trees: Vec<Tree> = (2..8)
        .map(|i| {
            tree(
                &format!("/p/b{i}"),
                &[&format!("T0{i}")],
                "2026-12-19T17:57:00Z",
            )
        })
        .collect();
    let lane = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    std::fs::create_dir_all(lane.parent().unwrap()).unwrap();
    let mut lines = vec![
        moved(
            DISPATCHED,
            "2026-12-19T21:11:27Z",
            "477 T07",
            "/l/a.log",
            "/p/b7",
        ),
        restart(REVIEW, "2026-12-19T22:08:07Z", None),
        json!({"utc": "2026-12-19T22:08:07Z", "event": "move", "move": ENDED, "agent_log": "/l/a.log"}),
    ];
    let write = |lines: &[Value]| {
        let text = lines.iter().fold(String::new(), |mut folded, l| {
            let _ = writeln!(folded, "{l}");
            folded
        });
        std::fs::write(&lane, text).unwrap();
    };
    write(&lines);
    let count = || {
        let read = karo_lane::lane_wake::Reading::new(common.clone());
        crate::builder_queue::held_at(&read, &trees, 6)
    };
    assert_eq!(count(), Some(6));
    lines.push(restart(VERDICT, "2026-12-19T22:10:00Z", Some("STOP")));
    write(&lines);
    assert_eq!(count(), None);
}
