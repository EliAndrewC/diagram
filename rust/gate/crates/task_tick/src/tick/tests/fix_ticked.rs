// A round-arbiter fix pending on a task ticked in the tree is done there, and one pending on an open task is done once that task ticks,
// with nothing written by the tick.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;

use super::super::tick;
use crate::ask::ask;
use crate::tests::{held_repo, root_of};

// A round-arbiter fix made and pending on another feature's task whose box is ticked in this tree, if only in its tasks-done.md, holds no
// tick of its home. One pending on a task still open holds the tick until that task ticks. The pending state is the row in the home's log,
// read in the tree the tick judges: neither tick writes a row, and the log stands as it was.
#[test]
fn a_fix_pending_on_a_task_ticked_here_holds_no_tick() {
    let dir = held_repo("fix-ticked");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let open =
        |t: &str| serde_json::json!({"trigger": t, "fix": "open", "tooling_fix": "build it"});
    let pending = |t: &str, task: &str| serde_json::json!({"fix_of": t, "status": "pending", "note": format!("{t} built"), "test": "tests/t.rs", "task": task});
    let rows = format!(
        "{}\n{}\n{}\n{}\n",
        open("ask:r376"),
        open("ask:t13"),
        pending("ask:r376", "9002 T187"),
        pending("ask:t13", "9002 T175")
    );
    put(&d, "arbiter.jsonl", &rows);
    // the carrier feature: T187 ticked in this tree's archive only, T175 open
    let y = root.join("specs/open/features/9002-y");
    put(&y, "spec.md", crate::tests::SPEC);
    put(&y, "plan.md", &crate::tests::plan(&["T175"]));
    task_files(&y, "# Tasks\n\n- [ ] T175 the chain\n- [ ] T176 another\n");
    put(&y, "tasks-done.md", "- [x] T187 the snapshot box\n");
    let log = || std::fs::read_to_string(d.join("arbiter.jsonl")).unwrap();
    let first = tick(&ask(&root, &d, "T02", "n"), false, false);
    assert_eq!(first.code, 2, "{}", first.stdout);
    let held = first.stderr.contains("ask:t13") && !first.stderr.contains("ask:r376");
    assert!(held, "{}", first.stderr);
    assert_eq!(log(), rows);
    // T175 ticks: the fix pending on it is done here, and T02 goes
    let t175 = tick(&ask(&root, &y, "T175", "n"), false, false);
    assert_eq!(t175.code, 0, "{}", t175.stderr);
    let t02 = tick(&ask(&root, &d, "T02", "n"), false, false);
    assert_eq!(t02.code, 0, "{}", t02.stderr);
    assert_eq!(log(), rows);
}
