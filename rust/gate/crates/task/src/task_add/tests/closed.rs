//! 470 T153: a box filed into a feature its spec's Status closes (Done, Superseded by, Withdrawn) is kept, and the filing says that no
//! walk of the scheduling policy offers it. On 2026-12-05 467 T60 and T61 (467's Status `Done 2026-12-04`) and 464 T179 and T180
//! (`Done 2026-12-01`) sat open where `make builder-next` neither offered nor named them.

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::tests::env_of;

#[test]
fn a_box_filed_into_a_closed_feature_is_kept_and_said_unoffered() {
    let (_dir, root) = quick_repo("task-add-closed");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    put(
        &root,
        "specs/9001-x/spec.md",
        "# X\n\n**Status**: Done 2026-12-04 - every task ticked or moved\n",
    );
    landed(&root);
    let add = |title: &str| super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&[]));
    let said = add("a late finding");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("task-add: T02 is filed into 9001-x, whose spec's Status closes it (Done 2026-12-04 - every task ticked or moved): no walk of the scheduling policy offers its box, and make builder-next names it passed over only when it has no pick - reopen the feature's Status (a spec amendment) or move the box to an open feature (470 T153)\n"), "{}", said.stdout);
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    assert!(tasks.contains("- [ ] T02 a late finding\n"), "{tasks}");
    // an open feature's filing says nothing of it
    put(
        &root,
        "specs/9001-x/spec.md",
        "# X\n\n**Status**: Open - reopened for T02\n",
    );
    let said = add("another");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("closes it"), "{}", said.stdout);
}
