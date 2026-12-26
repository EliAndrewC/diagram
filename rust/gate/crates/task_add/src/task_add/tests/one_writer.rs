// A filing writes its task's file alone: no archive move. Only the writer onto `staging` (`make file-staged`, the hand-in's commit)
// archives, after its merge.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_core::ci::fixtures::task_files;

use super::env_of;
use super::{landed, quick_repo, words};
use crate::tests::at_tier;

// At review-tier `builder` the ticked box and the finished section stay where they stand, for the writer's archive. Archived by the
// filing, in a clone or a builder's tree, they would meet the other side's archive as a conflict.
#[test]
fn a_filing_leaves_the_ticked_boxes_and_finished_sections_for_the_writer_s_archive() {
    let (_dir, root) = quick_repo("task-add-one-writer-archive");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [x] T01 done\n- [ ] T02 open\n",
    );
    let plan =
        "# Plan\n\n### T01 (a finished section)\n\nDone.\n\n### T02 (an open section)\n\nOpen.\n";
    put(&root, "specs/open/features/9001-x/plan.md", plan);
    landed(&root);
    at_tier(&root, "builder");
    let (said, wrote) = super::super::cli_wrote_with(
        &words(&["9001"]),
        &root,
        "a finding beside a finished task",
        &env_of(&[]),
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(!said.stdout.contains("archived"), "{}", said.stdout);
    let d = root.join("specs/open/features/9001-x");
    let read = |file: &str| std::fs::read_to_string(d.join(file)).unwrap();
    assert_eq!(read("tasks.md"), "# Tasks\n");
    assert!(d.join("tasks/closed/F9001.T01.md").is_file());
    assert_eq!(read("plan.md"), plan);
    assert!(!d.join("tasks-done.md").exists() && !d.join("plan-done.md").exists());
    assert_eq!(wrote.moved.len(), 1, "{wrote:?}");
}
