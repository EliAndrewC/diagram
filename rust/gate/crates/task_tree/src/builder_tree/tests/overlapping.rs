// THE OVERLAP AT A HANDOUT (451 T408, 470 T30, T35; `overlap.rs`), asked of the take itself: the notice naming each held tree a
// task's queue entry, task line or brief's crates meet. `task_brief`'s `builder_queue/tests.rs` holds the same cases beside the
// queue's own.

use std::path::PathBuf;

use l7r_gate_core::ci::fixtures::put;

use crate::builder_tree::{self, Env};
use crate::world::{common_of, env, layout_world, words};

const QUEUE: &str = "# the order\nT01 fix crates=rust/guard files=-\nT02 fix files=rust/guard/src/lib.rs\nT03 fix files=docs/a.md waits=T05\nT05 measurement measures=2 files=- waits=GM\nT08 fix files=docs/b.md\n";

// An open GM question naming T01 and T05, row 0 of 9001's `gm-review.jsonl` (468 T90: a `waits=GM` holds only while one does).
const ASKED: &str =
    "{\"kind\": \"question\", \"status\": \"kept\", \"question\": \"may T01 and T05 go?\"}\n";

// The fixture's clone with [`QUEUE`], T08 ticked, and T01 holding a pool tree.
fn queued(tag: &str) -> (l7r_base::tempdir::TempDir, PathBuf, Env, PathBuf) {
    let (dir, root) = layout_world(tag);
    put(&root, "specs/9001-x/queue.txt", QUEUE);
    put(&root, "specs/9001-x/gm-review.jsonl", ASKED);
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("{tasks}- [ ] T05 open\n- [x] T08 landed\n"),
    );
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    assert!(tree.is_dir());
    (dir, root, e, tree)
}

// 451 T408: a tree handed out by hand - `make builder-tree`, or `make builder-brief T=<a task picked by hand>` through it -
// names on stderr each task in flight its queue entry overlaps, a notice and never a refusal; nothing where it overlaps none or
// the task has no entry.
#[test]
fn a_handout_by_hand_names_the_tasks_in_flight_its_entry_overlaps() {
    let (dir, root, mut e, held) = queued("queue-take-overlap");
    e.cap = 4;
    // another feature's file of that name in another form is passed, as `make builder-done`'s step 1 passes it
    put(&root, "specs/9002-y/queue.txt", "not a queue line\n");
    let took = builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let notice = format!("builder-tree: NOTICE - 9001 T02's queue entry (line 3 of specs/9001-x/queue.txt) overlaps 9001 T01 in flight at rust/guard ({}): the second of the two to land meets the first's edits; make builder-next names an entry that overlaps nothing in flight\n", held.display());
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    assert_eq!(took.stderr.matches("NOTICE").count(), 1);
    // its own entry, in flight in the tree just taken, is not named against itself; asked again, the notice again
    let again = builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    assert!(again.stderr.contains(&notice), "{}", again.stderr);
    // no overlap, a landed entry, no entry, a feature with no queue: nothing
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

// 470 T30: the notice reads every held tree by the paths `policy::held` reads (470 T27) - a task no queue line names by its box line's
// paths, a held tree no entry in flight names by its tasks' lines' - so an unlisted task briefed by hand beside a held tree says so.
#[test]
fn a_handout_by_hand_names_the_held_trees_its_task_line_overlaps() {
    let (dir, root, mut e, held) = queued("queue-take-unlisted");
    // five builders: the count bounds the trees held (470 T66)
    (e.cap, e.builders) = (5, 5);
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("{tasks}- [ ] T20 fix rust/guard/src/x.rs's reader\n- [ ] T21 fix `docs/a.md`\n- [ ] T22 fix (docs/a.md, docs/c.md)\n- [ ] T23 fix docs/z.md\n- [ ] T24 no path at all\n"),
    );
    // an unlisted task whose line names a file of the crate an entry in flight holds
    let took = builder_tree::run(&words(&["take", "T20", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let notice = format!("builder-tree: NOTICE - 9001 T20's task line overlaps 9001 T01 in flight at rust/guard ({}): the second of the two to land meets the first's edits; make builder-next names an entry that overlaps nothing in flight\n", held.display());
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    assert_eq!(took.stderr.matches("NOTICE").count(), 1);
    // a held tree no queue entry names: an unlisted task, and a queue entry, beside it say so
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
    let notice = format!("builder-tree: NOTICE - 9001 T03's queue entry (line 4 of specs/9001-x/queue.txt) overlaps 9001 T21 in flight at docs/a.md ({}): ", t21.display());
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

// 470 T35: a held tree whose task lines name no path is read by its brief's crates, kept on its registry entry, as the ranking
// reads it (`policy::held`).
#[test]
fn a_handout_by_hand_names_a_held_tree_its_brief_s_crates_overlap() {
    let (dir, root, mut e, _held) = queued("queue-take-brief-crates");
    e.cap = 5;
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    put(
        &root,
        "specs/9001-x/tasks.md",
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
    l7r_base::builder_pool::set_crates(&common_of(&root), &t24, &["docs".to_owned()]).unwrap();
    let took = builder_tree::run(&words(&["take", "T23", "9001"]), &root, &e);
    let notice = format!(
        "builder-tree: NOTICE - 9001 T23's task line overlaps 9001 T24 in flight at docs ({}): ",
        t24.display()
    );
    assert!(took.stderr.contains(&notice), "{}", took.stderr);
    drop(dir);
}
