// The builders that the lane's runners started, which the builder count does not bound, stand apart from the rest, so that they
// do not make the line show more builders than the system allows; and the run list's tasks queued for a builder follow them.

use std::path::Path;

use crate::asks::tests::{commit, openable, repo, tip};
use l7r_gate_core::ci::fixtures::put;
use serde_json::{json, Value};

use super::slots::{stamp_now, whole};

// Each of `trees` (its feature and task) held in the registry, its holder at work just now.
fn held(root: &Path, trees: &[(&str, &str)]) {
    let rows: Vec<Value> = trees
        .iter()
        .enumerate()
        .map(|(i, (f, t))| json!({"tree": format!("{}/b{i}", root.display()), "feature": f, "tasks": [t], "since": "x"}))
        .collect();
    put(
        root,
        ".git/builder-pool.json",
        &json!({ "trees": rows }).to_string(),
    );
    let lines: String = (0..trees.len())
        .map(|i| {
            json!({"t": stamp_now(), "ev": "Phase", "tree": format!("{}/b{i}", root.display())})
                .to_string()
                + "\n"
        })
        .collect();
    put(root, ".git/l7r-events/_unassigned.jsonl", &lines);
}

// The repairs `rows` (id, feature, kind, why, batch), each task `T<n>` of repair `r<n>`, a batch's fix-up on its batch's tip and a
// feature's change ejected, the lane's runner having started each of `moved`.
fn owed(root: &Path, rows: &[(&str, &str, &str, &str, &str)], moved: &[&str]) {
    let entries: String = rows
        .iter()
        .map(|(r, f, kind, why, batch)| {
            let tasks: Vec<String> = if f.is_empty() {
                Vec::new()
            } else {
                vec![r.replace('r', "T")]
            };
            json!({"utc": "2026-12-18T15:00:00Z", "repair": r, "feature": f, "tasks": tasks, "kind": kind, "why": why,
                "batch": batch, "ejected": [], "units": ["x test"], "attempt": "/a.log"})
            .to_string()
                + "\n"
        })
        .collect();
    put(root, ".git/l7r-lane/repairs.jsonl", &entries);
    commit(root, "the batch");
    // a fix-up's entry is open while its batch's ref stands where the fix-up was asked, which the queue asks of `git`
    if rows.iter().any(|r| r.2 == "fixup") {
        openable(root);
    }
    let tip = tip(root, "HEAD");
    let mut lane = String::new();
    for (r, f, kind, _, batch) in rows {
        if *kind == "fix" && !f.is_empty() {
            lane += &(json!({"utc": "2026-12-18T15:00:01Z", "event": "eject", "batch": batch, "change": r, "repair": r})
                .to_string()
                + "\n");
        }
        if *kind == "fixup" {
            lane += &(json!({"utc": "2026-12-18T15:00:01Z", "event": "batch", "batch": batch, "changes": ["a"]})
                .to_string()
                + "\n");
            lane += &(json!({"utc": "2026-12-18T15:00:02Z", "event": "fixup", "batch": batch, "n": 1, "repair": r,
                "base": tip.trim(), "ref": "HEAD", "units": [], "carried": ["a"]})
            .to_string()
                + "\n");
        }
    }
    for r in moved {
        lane += &(json!({"utc": "2026-12-18T15:01:00Z", "event": "owed", "repair": r, "line": "lane", "moved": true})
            .to_string()
            + "\n");
    }
    put(root, ".git/l7r-lane/lane.jsonl", &lane);
    put(
        root,
        "docs/settings/switches.json",
        &json!({"lane-dispatch": {"state": "runner"}, "builders": {"state": "6"}}).to_string(),
    );
}

// The switches [`owed`] writes, with validation off.
fn validation_off(root: &Path) {
    put(
        root,
        "docs/settings/switches.json",
        &json!({"lane-dispatch": {"state": "runner"}, "builders": {"state": "6"}, "validation": {"state": "off"}}).to_string(),
    );
}

// The line's head, before the count of the system's builders.
fn head(root: &Path) -> String {
    let line = whole(root);
    line.split_once(" / ").unwrap().0.to_owned()
}

// Asserts STATUS_LINE_SAYS_EACH_ONCE.outside_count_apart.
#[test]
fn the_2026_12_18_case_a_lane_repair_s_builder_reads_apart_from_the_task_builders() {
    let dir = repo("lane-segment-outside");
    let root = dir.path();
    let six = [
        ("489", "T1"),
        ("489", "T2"),
        ("489", "T3"),
        ("490", "T4"),
        ("490", "T5"),
        ("494", "T6"),
        ("main", "r622"),
    ];
    let r622 = [("r622", "", "integrate", "develop", "check-3128")];
    held(root, &six);
    owed(root, &r622, &["r622"]);
    assert_eq!(head(root), "6 + 1fix");
    // no task builder at work: the repair's alone
    held(root, &six[6..]);
    assert_eq!(head(root), "0 + 1fix");
    // given back to the session, or at its dispatch: a builder the count bounds, for the pool-idle Stop too
    owed(root, &r622, &[]);
    assert_eq!(head(root), "1");
    let common = root.join(".git");
    let stop = || {
        let read = l7r_lane::lane_wake::Reading::new(common.clone());
        l7r_queue::builder_queue::held_at(&read, &l7r_text::builder_pool::read(&common), 1)
    };
    assert_eq!(stop(), Some(1));
    // started by the run list's sweep, its `run-dispatch` move alone and no moved `owed` line: outside both counts
    let sent = json!({"move": "run-dispatch", "task": "main r622 (repair r622)", "agent_log": "/a/run.log"});
    crate::log::append(&common, "2026-12-18T15:02:00Z", "move", &sent).unwrap();
    assert_eq!((head(root), stop()), ("0 + 1fix".to_owned(), None));
}

// Asserts STATUS_LINE_SAYS_EACH_ONCE.outside_count_apart.
#[test]
fn each_kind_of_builder_outside_the_count_has_its_own_mark() {
    let dir = repo("lane-segment-outside-kinds");
    let root = dir.path();
    held(
        root,
        &[
            ("489", "T60"),
            ("489", "T7"),
            ("490", "T8"),
            ("490", "T9"),
            ("main", "r10"),
        ],
    );
    let rows = [
        // the batch's one fix-up
        ("r7", "489-x", "fixup", "fixup", "lane-5"),
        // a change the correctness tier ejected, two of them
        ("r8", "490-y", "fix", "red", "check-9"),
        ("r9", "490-y", "fix", "red", "check-9"),
        ("r10", "", "integrate", "main", "main-abc"),
    ];
    owed(root, &rows, &["r7", "r8", "r9", "r10"]);
    // validation off, its batch parked: no phrase names the fix-up, so its mark stands
    validation_off(root);
    assert_eq!(head(root), "1 + 4fix");
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.queued_leaves_out_held.
#[test]
fn the_run_list_s_tasks_queued_for_a_builder_follow_the_builders() {
    let dir = repo("lane-segment-run-queued");
    let root = dir.path();
    l7r_gate_core::ci::fixtures::tasks(
        root,
        "specs/open/features/489-x",
        &[
            "T1 in flight",
            "T2 ready",
            "T3 waits on it",
            "T4 held",
            "T5 off the list",
        ],
    );
    let third = root.join(l7r_gate_core::ci::fixtures::task_file(
        "specs/open/features/489-x",
        "T3",
    ));
    l7r_records::features::task_view::set_field(&third, "waits-on", "F489.T2").unwrap();
    held(root, &[("489", "T1")]);
    let first = || {
        whole(root)
            .split_once(super::super::SEP)
            .unwrap()
            .0
            .to_owned()
    };
    assert!(first().ends_with(" builders"), "{}", first());
    put(
        root,
        ".git/pool-hold.json",
        &json!({"tasks": [{"name": "489 T4", "reason": "the GM's go", "utc": "x"}],
            "run": {"tasks": ["489 T1", "489 T2", "489 T3", "489 T4"], "reason": "r", "utc": "u"}})
        .to_string(),
    );
    assert!(first().ends_with(" builders, 2 queued"), "{}", first());
}

mod once;

// The light builders stand after the Rust ones, `6 + 2doc / 6`, and before any builder outside the count; with none at work there
// is no mark.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.outside_count_apart.
#[test]
fn the_light_builders_stand_after_the_rust_ones() {
    let dir = repo("lane-segment-light");
    let root = dir.path();
    let trees = [
        ("489", "T1"),
        ("489", "T2"),
        ("497", "T3"),
        ("main", "r622"),
    ];
    held(root, &trees);
    owed(
        root,
        &[("r622", "", "integrate", "develop", "check-3128")],
        &["r622"],
    );
    assert_eq!(head(root), "3 + 1fix");
    // b1 and b2 named as light trees
    for file in [
        ".git/builder-pool.json",
        ".git/l7r-events/_unassigned.jsonl",
    ] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        put(
            root,
            file,
            &text
                .replace("/b1\"", "/light1\"")
                .replace("/b2\"", "/light2\""),
        );
    }
    assert_eq!(head(root), "1 + 2doc + 1fix");
    // the repair's own tree a light one (a light task's repair): by its repair's mark alone, never taken from the count twice
    for file in [
        ".git/builder-pool.json",
        ".git/l7r-events/_unassigned.jsonl",
    ] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        put(root, file, &text.replace("/b3\"", "/light3\""));
    }
    assert_eq!(head(root), "1 + 2doc + 1fix");
}
