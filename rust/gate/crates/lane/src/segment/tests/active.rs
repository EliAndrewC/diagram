// The builders active are the held builders' trees that a live builder works in: a `claude` process in the tree, or an event-log
// line carrying it within `LIVE_S`. A line of its task alone, a stale line, a file not written lately and any other process there
// do not count, and such a tree is named as empty.

use std::path::Path;
use std::time::{Duration, SystemTime};

use crate::asks::tests::repo;
use karo_gate_core::ci::fixtures::put;
use karo_queue::handout::idle::at_work::LIVE_S;
use serde_json::json;

use super::super::active::{asking_s, count, Active};

// `secs` before now as the event log stamps it (`2026-12-12T20:11:03.516Z`).
fn stamp(secs: u64) -> String {
    let at = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        - secs;
    super::slots::stamp(at)
}

// A tool call's line `secs` ago of the in-process builder of the tree `name` under `root`, filed under its session's own task.
fn line(root: &Path, name: &str, secs: u64) -> String {
    let tree = format!("{}/{name}", root.display());
    json!({"t": stamp(secs), "ev": "PreToolUse", "tool": "Read", "task": "T99", "by": "a1", "tree": tree}).to_string() + "\n"
}

// A process `pid` of the fake `/proc` running `program`, its working directory `to`.
fn process(root: &Path, pid: &str, program: &str, to: &Path) {
    let p = root.join("proc").join(pid);
    std::fs::create_dir_all(&p).unwrap();
    std::fs::write(p.join("cmdline"), format!("{program}\0-p\0")).unwrap();
    std::os::unix::fs::symlink(to, p.join("cwd")).unwrap();
}

// The event log's file `name` under the repository's git directory, holding `text`.
fn events(root: &Path, name: &str, text: &str) {
    put(root, &format!(".git/karo-events/{name}"), text);
}

// The builders active now, none of them the lane's own, by the processes of the fake `/proc` (absent until a test makes one).
fn read(root: &Path) -> Active {
    let logs = karo_lane::lane_wake::Reading::new(root.join(".git"));
    let a = count(
        &logs,
        &root.join("proc"),
        SystemTime::now(),
        &std::collections::BTreeSet::new(),
    );
    assert_eq!(a.outside, [0; 3]);
    a
}

fn now(root: &Path) -> usize {
    read(root).counted
}

// An in-process builder has the session's own process and none in its tree, so it is known by its lines, which carry its tree.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.at_work_over_allowed.
#[test]
fn a_held_tree_is_active_by_a_recent_line_carrying_it() {
    let dir = repo("lane-segment-active-tree");
    let root = dir.path();
    // no tree held: none, whatever the log holds
    events(root, "477-lane.jsonl", &line(root, "b1", 5));
    assert_eq!(read(root), Active::default());
    super::pool(root, "HEAD");
    assert_eq!(now(root), 1);
    // a free tree's, a stale line and another tree's name count for nothing
    let text = line(root, "b3", 5) + &line(root, "b1", LIVE_S + 60) + &line(root, "b1x", 5);
    events(root, "477-lane.jsonl", &text);
    assert_eq!(now(root), 0);
    // nor does a recent line of its task, or one that names the tree as its `clone`: those can be a stopped builder's last lines
    let own = json!({"t": stamp(5), "ev": "Phase", "clone": format!("{}/b1", root.display()), "task": "T1"});
    events(root, "470-x.jsonl", &format!("{own}\n"));
    assert_eq!(now(root), 0);
    // a file last written before the window is not opened, its lines whatever they say
    events(root, "477-lane.jsonl", &line(root, "b2", 5));
    assert_eq!(now(root), 1);
    let file = root.join(".git/karo-events/477-lane.jsonl");
    let f = std::fs::File::options().write(true).open(file).unwrap();
    f.set_modified(SystemTime::now() - Duration::from_secs(LIVE_S * 2))
        .unwrap();
    assert_eq!(now(root), 0);
}

// Only a `claude` process makes a tree active. Another process left in the tree of a stopped builder does not.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.at_work_over_allowed.
#[test]
fn a_held_tree_is_active_where_a_live_claude_works_in_it() {
    let dir = repo("lane-segment-active-cwd");
    let root = dir.path();
    super::pool(root, "HEAD");
    process(root, "10", "claude", &root.join("b3"));
    process(root, "11", "rustc", &root.join("b1"));
    assert_eq!(now(root), 0);
    // b2's works in a directory under it; b20 is not b2
    process(root, "12", "claude", &root.join("b2/rust/gate"));
    process(root, "13", "claude", &root.join("b20"));
    assert_eq!(now(root), 1);
}

// The held trees with no builder are named, but not one whose builder is being started.
#[test]
fn a_held_tree_with_no_builder_is_named_once_its_brief_is_past_the_grace() {
    let dir = repo("lane-segment-active-empty");
    let root = dir.path();
    let tree = |name: &str| format!("{}/{name}", root.display());
    let held = |name: &str, task: &str, secs: u64| json!({"tree": tree(name), "feature": "491", "tasks": [task], "since": stamp(secs)});
    let registry = json!({"trees": [
        held("b1", "T35", 9000), held("b2", "T36", 9000), held("b3", "T44", 9000), held("b4", "T58", 10), held("b5", "T59", 9000),
    ]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    process(root, "12", "claude", &root.join("b2"));
    let brief = |name: &str, secs: u64| json!({"utc": stamp(secs), "event": "brief", "tree": tree(name), "hand": true});
    let gone = root.join("gone.jsonl");
    let end = json!({"utc": stamp(20), "event": "builder-ended", "tree": tree("b5"), "started": stamp(90), "transcript": gone});
    let log = [
        brief("b1", 8000),
        brief("b3", 8000),
        brief("b3", 30),
        brief("b5", 100),
        end,
    ];
    let text: String = log.iter().map(|l| format!("{l}\n")).collect();
    put(root, ".git/builder-pool.log", &text);
    let a = read(root);
    // b3 was briefed again 30 s ago, b4 taken 10 s ago; b5's builder ended though its brief is recent
    assert_eq!(
        (a.counted, a.empty),
        (1, vec!["b1".to_owned(), "b5".to_owned()])
    );
}

// A held tree whose builder is gone while its own hand-in or filing still runs is named by that work, even where the builder's
// end is recorded; `empty` names only a tree with neither. A tree with a builder in it is counted, whatever else runs there.
#[test]
fn a_held_tree_handing_in_or_filing_is_not_empty() {
    let dir = repo("lane-segment-active-own-work");
    let root = dir.path();
    let tree = |name: &str| format!("{}/{name}", root.display());
    let held = |name: &str, task: &str| json!({"tree": tree(name), "feature": "502", "tasks": [task], "since": stamp(9000)});
    let registry = json!({"trees": [held("light4", "T1"), held("light6", "T2"), held("b1", "T3"), held("b2", "T4")]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    let end = json!({"utc": stamp(20), "event": "builder-ended", "tree": tree("light6"), "started": stamp(90), "transcript": root.join("gone.jsonl")});
    put(root, ".git/builder-pool.log", &format!("{end}\n"));
    process(root, "12", "claude", &root.join("b2"));
    process(root, "13", "make\0builder-done", &root.join("b2"));
    process(root, "14", "make\0builder-done", &root.join("light6"));
    process(root, "15", "make\0task-add", &root.join("light4"));
    let a = read(root);
    assert_eq!(a.counted, 1);
    assert_eq!(a.handing_in, ["light6"]);
    assert_eq!(a.filing, ["light4"]);
    assert_eq!(a.empty, ["b1"]);
}

// A held tree with no builder whose every task stands under `make pool-hold` waits, and is not empty. One with a task that is not held,
// or whose hold's date has passed, is empty.
#[test]
fn a_held_tree_whose_every_task_is_on_hold_is_waiting_not_empty() {
    let dir = repo("lane-segment-active-waiting");
    let root = dir.path();
    let common = root.join(".git");
    let held = |name: &str, tasks: &[&str]| json!({"tree": format!("{}/{name}", root.display()), "feature": "491", "tasks": tasks, "since": stamp(9000)});
    let registry =
        json!({"trees": [held("b9", &["T50"]), held("b1", &["T51", "T52"]), held("b2", &["T53"])]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    let hold = |task: &str, until: Option<u64>| {
        let name = [format!("491 {task}")];
        karo_lane::pool_hold::set_until(&common, &name, ("until T39 lands", "u"), until).unwrap();
    };
    assert_eq!(read(root).empty, ["b9", "b1", "b2"]);
    hold("T50", None);
    hold("T51", None);
    hold("T53", Some(1));
    let a = read(root);
    assert_eq!((a.counted, a.waiting), (0, vec!["b9".to_owned()]));
    assert_eq!(a.empty, ["b1", "b2"]);
    // the second task held too, and a date still to come
    hold("T52", None);
    hold("T53", Some(u64::from(u32::MAX)));
    let a = read(root);
    assert_eq!(a.waiting, ["b9", "b1", "b2"]);
    assert!(a.empty.is_empty());
}

// A held tree whose builder ended with a question for the session is not empty: left out of the line while the question is young, named as
// waiting for an answer once it has stood, and empty again where the report asks nothing or a later brief answered it.
// Asserts STATUS_SEGMENT_KEPT.asking_not_empty.
#[test]
fn a_held_tree_whose_builder_asked_the_session_is_not_empty() {
    let dir = repo("lane-segment-active-asking");
    let root = dir.path();
    let tree = |name: &str| format!("{}/{name}", root.display());
    let held = |name: &str, task: &str| json!({"tree": tree(name), "feature": "524-x", "tasks": [task], "since": stamp(9000)});
    let registry = json!({"trees": [held("light3", "T90"), held("b1", "T91"), held("b2", "T92"), held("b3", "T93")]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    let report = |task: &str, field: &str, secs: u64| {
        let rel = format!(".git/karo-reports/524-{task}.md");
        put(
            root,
            &rel,
            &format!("STATE: stopped\nFOR THE SESSION: {field}\n"),
        );
        let f = std::fs::File::options()
            .write(true)
            .open(root.join(rel))
            .unwrap();
        f.set_modified(SystemTime::now() - Duration::from_secs(secs))
            .unwrap();
    };
    report("T90", "which of the two?", 1000);
    report("T91", "which of the two?", 60);
    report("T92", "nothing owed", 1000);
    report("T93", "which of the two?", 8000);
    let brief = json!({"utc": stamp(7000), "event": "brief", "tree": tree("b3")});
    put(root, ".git/builder-pool.log", &format!("{brief}\n"));
    let a = read(root);
    assert_eq!(
        (a.asking, a.asked),
        (vec!["light3".to_owned()], vec!["b1".to_owned()])
    );
    assert_eq!(a.empty, ["b2", "b3"]);
}

// Would catch: b12's tree of 2026-12-26, answered at 8:11, named as waiting for an answer at 8:25; and one whose builder named the landing
// it waits for, shown as empty or as asking. One held off with nothing named still asks.
// Asserts STATUS_SEGMENT_KEPT.answered_waits.
#[test]
fn a_held_tree_answered_or_waiting_on_a_named_event_is_waiting() {
    let dir = repo("lane-segment-active-answered");
    let root = dir.path();
    let tree = |name: &str| format!("{}/{name}", root.display());
    let held = |name: &str, task: &str| json!({"tree": tree(name), "feature": "standalone", "tasks": [task], "since": stamp(9000)});
    let registry = json!({"trees": [held("b12", "S1911"), held("b1", "S1900"), held("b2", "S1"), held("b3", "S2")]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    let gone = root.join("gone.jsonl");
    let log: String = ["b12", "b1", "b2", "b3"]
        .iter()
        .map(|b| json!({"utc": stamp(2000), "event": "builder-ended", "tree": tree(b), "started": stamp(8000), "transcript": gone}).to_string() + "\n")
        .collect();
    put(root, ".git/builder-pool.log", &log);
    let write = |rel: &str, text: &str, secs: u64| {
        put(root, rel, text);
        let f = std::fs::File::options()
            .write(true)
            .open(root.join(rel))
            .unwrap();
        f.set_modified(SystemTime::now() - Duration::from_secs(secs))
            .unwrap();
    };
    for task in ["S1911", "S1900", "S1", "S2"] {
        let rel = format!(".git/karo-reports/standalone-{task}.md");
        let text = "STATE: stopped\nFOR THE SESSION: clear the ref?\n";
        write(&rel, text, 2100);
        // its builder's own
        let rel = format!(".git/karo-handoffs/standalone-{task}-build.md");
        write(&rel, "where it stands", 2050);
    }
    assert_eq!(read(root).asking, ["b12", "b1", "b2", "b3"]);
    let notes = ".git/karo-handoffs/standalone-S1911-notes.md";
    write(notes, "clear it", 60);
    let early = |task: &str, until: Option<&str>| json!({"utc": stamp(1900), "event": "move", "move": "run-early", "task": format!("standalone {task}"), "until": until});
    let lane = [early("S1", Some("2999-01-01T00:00:00Z")), early("S2", None)];
    let lane: String = lane.iter().map(|l| format!("{l}\n")).collect();
    put(root, ".git/karo-lane/lane.jsonl", &lane);
    let a = read(root);
    assert_eq!(a.waiting, ["b2", "b12"]);
    assert_eq!(a.asking, ["b1", "b3"]);
    assert!(a.empty.is_empty());
}

// Would catch `empty: b7` of 2026-12-29, which told the GM neither the task nor what was wrong.
// Asserts STATUS_SEGMENT_KEPT.empty_says_why.
#[test]
fn an_empty_tree_is_said_with_its_task_and_why_nobody_works_on_it() {
    let dir = repo("lane-segment-active-why");
    let root = dir.path();
    let tree = |name: &str| format!("{}/{name}", root.display());
    let held = |name: &str, key: &str, task: &str| json!({"tree": tree(name), "feature": key, "tasks": [task], "since": stamp(9000)});
    let registry = json!({"trees": [
        held("b1", "standalone", "S1"), held("b2", "524", "T2"), held("b3", "524", "T3"), held("b4", "524", "T4"),
        held("b5", "524", "T5"), held("b6", "524", "T6"),
    ]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    let brief = |name: &str, secs: u64| json!({"utc": stamp(secs), "event": "brief", "tree": tree(name), "hand": true});
    let mut repair = brief("b6", 8000);
    repair["repair"] = json!("r9");
    let gone = root.join("gone.jsonl");
    let end = json!({"utc": stamp(2000), "event": "builder-ended", "tree": tree("b4"), "started": stamp(7900), "transcript": gone});
    let log = [
        brief("b1", 8000),
        brief("b2", 8000),
        // briefed again since its report
        brief("b3", 1000),
        brief("b4", 8000),
        repair,
        end,
    ];
    let log: String = log.iter().map(|l| format!("{l}\n")).collect();
    put(root, ".git/builder-pool.log", &log);
    for (name, state) in [
        ("standalone-S1", "NOT met: its trial"),
        ("524-T2", "STOP POINT met; refused: its tick"),
        ("524-T3", "NOT met: its trial"),
    ] {
        let rel = format!(".git/karo-reports/{name}.md");
        put(
            root,
            &rel,
            &format!("STATE: x; {state}\nFOR THE SESSION: none\n"),
        );
        let f = std::fs::File::options().write(true).open(root.join(rel));
        let at = SystemTime::now() - Duration::from_secs(2100);
        f.unwrap().set_modified(at).unwrap();
    }
    let a = read(root);
    assert_eq!(a.empty, ["b1", "b2", "b3", "b4", "b5", "b6"]);
    assert_eq!(
        a.empty_why,
        [
            "S1 in b1 (its builder stopped unfinished)",
            "524 T2 in b2 (its hand-in was refused)",
            "524 T3 in b3 (its builder died)",
            "524 T4 in b4 (its builder ended with no report)",
            "524 T5 in b5 (none was started)",
            "repair r9 in b6 (its builder died)",
        ]
    );
}

// Asserts STATUS_SEGMENT_KEPT.asking_not_empty.
#[test]
fn the_knob_moves_how_long_a_question_stands_before_it_is_named() {
    let given = |v: &str| asking_s(Some(v.to_owned())).to_string();
    assert_eq!(given(" 60 "), "60");
    assert_eq!(given("soon"), "900");
    assert_eq!(asking_s(None).to_string(), "900");
}

// A tree whose restart is under review, or whose review ruled STOP, has no builder in it, so it is named and not counted; else
// more builders would be shown than are at work.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.at_work_over_allowed.
#[test]
fn a_tree_under_restart_review_or_held_idle_is_named_not_counted() {
    let dir = repo("lane-segment-active-restart");
    let root = dir.path();
    let registry = json!({"trees": [
        {"tree": format!("{}/b1", root.display()), "feature": "470", "tasks": ["T1"], "since": "2026-12-19T17:00:00Z"},
        {"tree": format!("{}/b7", root.display()), "feature": "497", "tasks": ["T07"], "since": "2026-12-19T17:57:00Z"},
    ]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    events(root, "470-x.jsonl", &line(root, "b1", 5));
    let b7 = format!("{}/b7", root.display());
    let mut lane = vec![
        json!({"utc": "2026-12-19T21:11:27Z", "event": "move", "move": "run-dispatch", "task": "497 T07", "agent_log": "/l/a.log", "builder": b7}),
        json!({"utc": "2026-12-19T22:08:07Z", "event": "move", "move": "restart-review", "task": "497 T07", "of": "/l/a.log"}),
        json!({"utc": "2026-12-19T22:08:07Z", "event": "move", "move": "run-ended", "task": "497 T07", "agent_log": "/l/a.log"}),
    ];
    let write = |lane: &[serde_json::Value]| {
        let text: String = lane.iter().map(|l| l.to_string() + "\n").collect();
        put(root, ".git/karo-lane/lane.jsonl", &text);
    };
    write(&lane);
    let b7_empty = || {
        let a = read(root);
        assert_eq!((a.counted, a.empty), (1, vec!["b7".to_owned()]));
    };
    b7_empty();
    lane.push(json!({"utc": "2026-12-19T22:10:00Z", "event": "move", "move": "restart-verdict", "verdict": "STOP", "of": "/l/a.log"}));
    write(&lane);
    b7_empty();
}
