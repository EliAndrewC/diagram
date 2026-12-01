//! The paths a row names and their owners (468 T11); the batch's end on them is `tests/snapshot/unowned.rs`'s and
//! `tests/snapshot/review/first_pass.rs`'s.

use super::*;
use l7r_gate_core::ci::fixtures::{commit, git as run, repo};

#[test]
fn a_row_names_the_files_of_its_tree_and_every_feature_s_spec_each_once_with_its_owner() {
    let dir = repo("lane-unowned-paths");
    commit(&dir, "specs/470-c/spec.md", "# 470\n");
    let head = run(&dir, &["rev-parse", "HEAD"]);
    let row = "speckit-todo: | specs/467-a/spec.md  (no spec.md - write one first) | \u{1b}[1mreview-gate FAILED: specs/470-c/spec.md\u{1b}[0m | /l7r/diagram/m.py:3: here, l7r/diagram/m.py again | dev/audits/<slug>.md | specs/*/tasks.md | rust/none.rs | specs/470-c/spec.md.";
    let files = paths(&dir, row);
    assert_eq!(
        files,
        [
            "specs/467-a/spec.md",
            "specs/470-c/spec.md",
            "l7r/diagram/m.py"
        ]
    );
    assert_eq!(
        by_owner(&dir, &files),
        format!("feature 467-a's spec: specs/467-a/spec.md; the session's filing {} (\"c\"): specs/470-c/spec.md; main's own file: l7r/diagram/m.py", short(&head))
    );
    assert!(paths(&dir, "the clone's lock is held (pid 42)").is_empty());
    // two files of one owner: one group, each named in order
    let two = ["l7r/diagram/m.py".to_owned(), "l7r/diagram/n.py".to_owned()];
    assert_eq!(
        by_owner(&dir, &two),
        "main's own file: l7r/diagram/m.py, l7r/diagram/n.py"
    );
}

#[test]
fn a_batch_waits_only_on_the_snapshot_it_froze_and_reads_frozen_from_its_batch_line_alone() {
    let lane = [
        json!({"event": "batch", "batch": "lane-1", "mode": "snapshot", "snapshot": "d1"}),
        json!({"event": "batch", "batch": "lane-2", "changes": []}),
        json!({"event": EVENT, "batch": "lane-1", "frozen": "d1"}),
    ];
    assert!(waits(&lane, "d1"));
    assert!(!waits(&lane, "d2"));
    assert_eq!(frozen(&lane, "lane-1").as_deref(), Some("d1"));
    assert_eq!(frozen(&lane, "lane-2"), None);
    assert_eq!(frozen(&lane, "lane-3"), None);
}
