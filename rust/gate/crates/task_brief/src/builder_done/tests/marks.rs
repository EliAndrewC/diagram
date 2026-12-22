// 461 T110: a hand-in ends its tasks' start marks in its own tree (`l7r_records::features::marks::end_in`), split from `tests.rs` for
// file-scale.

use std::path::Path;

use l7r_gate_core::ci::fixtures::put;
use l7r_records::features::marks;
use serde_json::{json, Value};

use super::world;

// 461 T110: a hand-in ends its tasks' starts IN ITS TREE - their marks there removed, so the hold (`features::holding_with`, which
// reads the marks) no longer holds the lane on them - while another tree's mark of the same task, another task's and another
// feature's stay, and the start log keeps every row (no `unstart` row: the landing's "was it started" and the time breakdown read
// it).
#[test]
fn a_hand_in_ends_its_tasks_marks_in_its_tree_and_nothing_else() {
    let w = world("done-marks", "T01,T02");
    let mark = |tree: &Path, feature: &str, task: &str, tasks: &[&str]| {
        let value = json!({"feature": feature, "task": task, "tasks": tasks});
        marks::write(&w.common, tree, value, "2026-11-28T11:42:00Z").unwrap();
    };
    mark(&w.b1, "9001-x", "T01", &["T01", "T02"]);
    mark(&w.b1, "9001-x", "T03", &[]);
    mark(&w.b1, "9002-y", "T01", &[]);
    mark(&w.coord, "9001-x", "T01", &[]);
    let starts =
        "{\"feature\": \"9001-x\", \"task\": \"T01\", \"utc\": \"2026-11-28T11:42:00Z\"}\n";
    put(&w.common, "task-starts.jsonl", starts);
    let kept = |tasks: &str| {
        let f = w.found(tasks, "handed in").ok().unwrap();
        f.kept(super::SHA, None).stdout
    };
    let said = kept("T01,T02");
    let at = |m: &Value| {
        let mine = marks::same_tree(Path::new(m["tree"].as_str().unwrap()), &w.b1);
        let tree = if mine { "b1" } else { "clone" };
        format!(
            "{tree} {} {}",
            m["feature"].as_str().unwrap(),
            m["task"].as_str().unwrap()
        )
    };
    let mut left: Vec<String> = marks::all(&w.common).iter().map(at).collect();
    left.sort();
    assert_eq!(left, ["b1 9001-x T03", "b1 9002-y T01", "clone 9001-x T01"]);
    let ended = "builder-done: the start of 9001 T01,T02 in";
    assert!(said.contains(ended), "{said}");
    let log = std::fs::read_to_string(w.common.join("task-starts.jsonl")).unwrap();
    assert_eq!(log, starts);
}

// A hand-in of a task no mark names ends nothing and says nothing of it.
#[test]
fn a_hand_in_of_an_unstarted_task_says_nothing_of_a_start() {
    let w = world("done-marks-none", "T04");
    let f = w.found("T04", "9001 T04: no start").ok().unwrap();
    let quiet = f.kept(super::SHA, None).stdout;
    assert!(!quiet.contains("builder-done: the start of"), "{quiet}");
}
