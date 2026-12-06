//! 461 T110: a hand-in ends its tasks' start marks in its own tree (`l7r_shared::speckit::marks::end_in`), split from `tests.rs` for
//! file-scale.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, put};

use super::done;
use crate::builder_tree;
use crate::builder_tree::tests::{common_of, env, layout_world, words};

/// 461 T110: a hand-in ends its tasks' starts IN ITS TREE - their marks there removed, so the hold (`speckit::holding_with`) no
/// longer holds the lane on them - while another tree's mark of the same task, another task's and another feature's stay, and the
/// start log keeps every row (no `unstart` row: the landing's "was it started" and the time breakdown read it).
#[test]
fn a_hand_in_ends_its_tasks_marks_in_its_tree_and_nothing_else() {
    use l7r_shared::speckit::{holding_with, marks};
    let (dir, root) = layout_world("done-marks");
    commit(&root, ".gitignore", "*.profraw\n");
    let tasks = "- [ ] T01 the handed-in one\n- [ ] T02 its bundle's member\n- [ ] T03 another\n";
    commit(&root, "specs/9001-x/tasks.md", tasks);
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01,T02", "9001"]), &root, &e);
    let b1 = PathBuf::from(took.stdout.trim());
    let common = common_of(&root);
    let mark = |tree: &Path, feature: &str, task: &str, tasks: &[&str]| {
        let value = serde_json::json!({"feature": feature, "task": task, "tasks": tasks});
        marks::write(&common, tree, value, "2026-11-28T11:42:00Z").unwrap();
    };
    mark(&b1, "9001-x", "T01", &["T01", "T02"]);
    mark(&b1, "9001-x", "T03", &[]);
    mark(&b1, "9002-y", "T01", &[]);
    mark(&root, "9001-x", "T01", &[]);
    let starts =
        "{\"feature\": \"9001-x\", \"task\": \"T01\", \"utc\": \"2026-11-28T11:42:00Z\"}\n";
    put(&common, "task-starts.jsonl", starts);
    let spec = b1.join("specs/9001-x");
    let held = holding_with(&spec, "").unwrap();
    assert!(held.iter().any(|h| h.contains("T01 the handed-in one")));
    put(&b1, "scripts/a.py", "x = 4\n");
    let said = done(&b1, &e, "T01,T02", "9001 T01 T02: handed in", "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let at = |m: &serde_json::Value| {
        let mine = marks::same_tree(Path::new(m["tree"].as_str().unwrap()), &b1);
        let tree = if mine { "b1" } else { "clone" };
        format!(
            "{tree} {} {}",
            m["feature"].as_str().unwrap(),
            m["task"].as_str().unwrap()
        )
    };
    let mut left: Vec<String> = marks::all(&common).iter().map(at).collect();
    left.sort();
    assert_eq!(left, ["b1 9001-x T03", "b1 9002-y T01", "clone 9001-x T01"]);
    let held = holding_with(&spec, "").unwrap();
    assert!(!held.iter().any(|h| h.contains("T01 the handed-in one")));
    assert!(held.iter().any(|h| h.contains("T03 another")));
    assert!(said
        .stdout
        .contains("builder-done: the start of 9001 T01,T02 in"));
    assert_eq!(
        std::fs::read_to_string(common.join("task-starts.jsonl")).unwrap(),
        starts
    );
    // a hand-in of a task no mark names ends nothing and says nothing of it
    builder_tree::run(&words(&["take", "T04", "9001"]), &root, &e);
    put(&b1, "scripts/b.py", "y = 4\n");
    let quiet = done(&b1, &e, "T04", "9001 T04: no start", "");
    assert_eq!(quiet.code, 0, "{}", quiet.stderr);
    assert!(!quiet.stdout.contains("builder-done: the start of"));
    assert_eq!(marks::all(&common).len(), 3);
}
