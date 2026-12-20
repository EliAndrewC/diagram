// 489 T02 (FR-010), reversing 470 T153's "said, not refused": a task filed into a feature its spec's Status closes (Done, Superseded
// by, Withdrawn) is refused whatever its count, nothing written, its successors named. On 2026-12-05 470 T153 kept such boxes, said
// unoffered (467 T60 and T61, 464 T179 and T180 had sat open where `make builder-next` neither offered nor named them).

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::tests::env_of;

#[test]
fn a_task_filed_into_a_closed_feature_is_refused_its_successors_named() {
    let (_dir, root) = quick_repo("task-add-closed");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    put(
        &root,
        "specs/9001-x/spec.md",
        "# X\n\n**Status**: Done 2026-12-04 - every task ticked or moved\n**Successors**: 9002\n",
    );
    landed(&root);
    let add = |title: &str| super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&[]));
    let said = add("a late finding");
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert_eq!(said.stderr, "task-add: refused, nothing written - 9001-x's spec Status closes it (Done 2026-12-04 - every task ticked or moved): a Closed feature takes no task, whatever its count (489 FR-010). File it in a successor its spec's **Successors**: line names - 9002 - `make task-add F=9002` (the last one whose spec is not Closed, 489 D1)\n");
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    assert_eq!(tasks, "- [x] T01 done\n");
    // none named: one claimed and recorded first
    put(
        &root,
        "specs/9001-x/spec.md",
        "# X\n\n**Status**: Superseded by 9002\n",
    );
    let said = add("a late finding");
    assert!(said.stderr.ends_with("(489 FR-010). Its spec names no **Successors**:, so claim one first (`make claim SLUG=<slug>`), record it on that line by a spec amendment and file there\n"), "{}", said.stderr);
    // an open feature's filing is kept and says nothing of it
    put(
        &root,
        "specs/9001-x/spec.md",
        "# X\n\n**Status**: Open - reopened for T02\n",
    );
    let said = add("another");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("closes it"), "{}", said.stdout);
}
