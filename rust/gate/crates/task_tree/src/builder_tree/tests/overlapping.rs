// The overlap at a handout (`overlap.rs`), asked of the take itself: the notice naming each held tree whose paths, read from its
// task lines or its brief's crates, meet those of the task handed out.

use std::path::PathBuf;

use l7r_gate_core::ci::fixtures::put;

use crate::builder_tree::{self, Env};
use crate::told::{layout_world, Told};
use crate::world::{common_of, env, words};

const TASKS: &str = "- [ ] T01 the guard, rust/guard\n- [ ] T02 its lib, rust/guard/src/lib.rs\n- [ ] T03 (waits: T05 lands) docs/a.md\n- [ ] T05 open\n- [x] T08 rust/guard/src/lib.rs\n";

// The fixture's clone with [`TASKS`], T01 holding a pool tree.
fn queued(tag: &str) -> (Told, PathBuf, Env, PathBuf) {
    let (dir, root) = layout_world(tag);
    put(&root, "specs/open/features/9001-x/tasks.md", TASKS);
    let e = env(&dir);
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    assert!(tree.is_dir());
    (dir, root, e, tree)
}

// A tree handed out by hand, by `make builder-tree` or by `make builder-brief T=<a task picked by hand>` through it, names on
// stderr each task in flight that its line overlaps. It is a notice and never a refusal; nothing is said where the line
// overlaps none.
#[test]
fn a_handout_by_hand_names_the_tasks_in_flight_its_line_overlaps() {
    let (dir, root, mut e, held) = queued("queue-take-overlap");
    e.cap = 4;
    let took = builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let notice = format!("builder-tree: NOTICE - 9001 T02's task line overlaps 9001 T01 in flight at rust/guard ({}): the second of the two to land meets the first's edits; make builder-next names a task that overlaps nothing in flight\n", held.display());
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    assert_eq!(took.stderr.matches("NOTICE").count(), 1);
    // its own line, in flight in the tree just taken, is not named against itself; asked again, the notice again
    let again = builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    assert!(again.stderr.contains(&notice), "{}", again.stderr);
    // no overlap, a landed task, no such task, no such feature: nothing
    for (task, feature) in [
        ("T03", "9001"),
        ("T08", "9001"),
        ("T09", "9001"),
        ("T01", "77"),
    ] {
        let quiet = builder_tree::run(&words(&["take", task, feature]), &root, &e);
        assert!(!quiet.stderr.contains("NOTICE"), "{task}: {}", quiet.stderr);
        builder_tree::run(&words(&["release", task, feature]), &root, &e);
    }
    drop(dir);
}

// The notice reads every tree by the paths that `policy::held` reads, its tasks' lines', so a task briefed by hand beside a held tree
// says so.
#[test]
fn a_handout_by_hand_names_the_held_trees_its_task_line_overlaps() {
    let (dir, root, mut e, held) = queued("queue-take-unlisted");
    // five builders, since the count bounds the trees held
    (e.cap, e.builders) = (5, 5);
    let tasks = std::fs::read_to_string(root.join("specs/open/features/9001-x/tasks.md")).unwrap();
    put(
        &root,
        "specs/open/features/9001-x/tasks.md",
        &format!("{tasks}- [ ] T20 fix rust/guard/src/x.rs's reader\n- [ ] T21 fix `docs/a.md`\n- [ ] T22 fix (docs/a.md, docs/c.md)\n- [ ] T23 fix docs/z.md\n- [ ] T24 no path at all\n"),
    );
    // a task whose line names a file of the crate a task in flight holds
    let took = builder_tree::run(&words(&["take", "T20", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let notice = format!("builder-tree: NOTICE - 9001 T20's task line overlaps 9001 T01 in flight at rust/guard ({}): the second of the two to land meets the first's edits; make builder-next names a task that overlaps nothing in flight\n", held.display());
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    assert_eq!(took.stderr.matches("NOTICE").count(), 1);
    // two tasks beside a held tree whose line names their file say so
    let t21 = PathBuf::from(
        builder_tree::run(&words(&["take", "T21", "9001"]), &root, &e)
            .stdout
            .trim(),
    );
    let took = builder_tree::run(&words(&["take", "T22", "9001"]), &root, &e);
    let notice = format!("builder-tree: NOTICE - 9001 T22's task line overlaps 9001 T21 in flight at docs/a.md ({}): ", t21.display());
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    assert_eq!(took.stderr.matches("NOTICE").count(), 1);
    builder_tree::run(&words(&["release", "T22", "9001"]), &root, &e);
    let took = builder_tree::run(&words(&["take", "T03", "9001"]), &root, &e);
    let notice = format!("builder-tree: NOTICE - 9001 T03's task line overlaps 9001 T21 in flight at docs/a.md ({}): ", t21.display());
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    builder_tree::run(&words(&["release", "T03", "9001"]), &root, &e);
    // a line overlapping none, a line naming no path: nothing
    for task in ["T23", "T24"] {
        let quiet = builder_tree::run(&words(&["take", task, "9001"]), &root, &e);
        assert!(!quiet.stderr.contains("NOTICE"), "{task}: {}", quiet.stderr);
        builder_tree::run(&words(&["release", task, "9001"]), &root, &e);
    }
    drop(dir);
}

// A held tree whose task lines name no path is read by its brief's crates, kept on its registry entry, as the ranking reads it
// (`policy::held`).
#[test]
fn a_handout_by_hand_names_a_held_tree_its_brief_s_crates_overlap() {
    let (dir, root, mut e, _held) = queued("queue-take-brief-crates");
    e.cap = 5;
    let tasks = std::fs::read_to_string(root.join("specs/open/features/9001-x/tasks.md")).unwrap();
    put(
        &root,
        "specs/open/features/9001-x/tasks.md",
        &format!("{tasks}- [ ] T23 fix docs/z.md\n- [ ] T24 no path at all\n"),
    );
    let t24 = PathBuf::from(
        builder_tree::run(&words(&["take", "T24", "9001"]), &root, &e)
            .stdout
            .trim(),
    );
    let quiet = builder_tree::run(&words(&["take", "T23", "9001"]), &root, &e);
    assert!(!quiet.stderr.contains("NOTICE"), "{}", quiet.stderr);
    builder_tree::run(&words(&["release", "T23", "9001"]), &root, &e);
    l7r_text::builder_pool::set_crates(&common_of(&root), &t24, &["docs".to_owned()]).unwrap();
    let took = builder_tree::run(&words(&["take", "T23", "9001"]), &root, &e);
    let notice = format!(
        "builder-tree: NOTICE - 9001 T23's task line overlaps 9001 T24 in flight at docs ({}): ",
        t24.display()
    );
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    drop(dir);
}
