// A task filed into a feature its spec's Status closes (Done, Superseded by, Withdrawn) is refused whatever its count, nothing
// written, its successors named: `make builder-next` neither offers nor names a box in a closed feature, so one kept there would
// sit open unseen.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;

use super::env_of;
use super::{landed, quick_repo, words};

// Asserts FEATURE_TASK_CAP.closed_takes_none.
#[test]
fn a_task_filed_into_a_closed_feature_is_refused_its_successors_named() {
    let (_dir, root) = quick_repo("task-add-closed");
    task_files(&root.join("specs/open/features/9001-x"), "# Tasks\n");
    put(&root, "specs/open/features/9001-x/plan.md", "");
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Done 2026-12-04 - every task ticked or moved\n**Successors**: 9002\n",
    );
    landed(&root);
    let add = |title: &str| super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&[]));
    let said = add("a late finding");
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert_eq!(said.stderr, "task-add: refused, nothing written - 9001-x's spec Status closes it (Done 2026-12-04 - every task ticked or moved): a Closed feature takes no task, whatever its count (489 FR-010). File it in a successor its spec's **Successors**: line names - 9002 - `make task-add F=9002` (the last one whose spec is not Closed, 489 D1)\n");
    let tasks = super::listed(&root);
    assert_eq!(tasks, "# Tasks\n");
    // none named: one claimed and recorded first
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Superseded by 9002\n",
    );
    let said = add("a late finding");
    assert!(said.stderr.ends_with("(489 FR-010). Its spec names no **Successors**:, so claim one first (`make claim SLUG=<slug>`), record it on that line by a spec amendment and file there\n"), "{}", said.stderr);
    // an open feature's filing is kept and says nothing of it
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Open - reopened for T02\n",
    );
    let said = add("another");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("closes it"), "{}", said.stdout);
}

// What a program asks before it files: no for a feature the filing would refuse - closed, full, or none - and yes for an open one and the
// standalone tasks.
// Asserts FEATURE_TASK_CAP.closed_takes_none.
// Asserts FEATURE_TASK_CAP.task_cap.
#[test]
fn a_feature_takes_a_task_only_where_the_filing_would_not_be_refused() {
    use karo_records::features::TASK_CAP;
    let (_dir, root) = quick_repo("task-add-takes");
    let takes = |f: &str| super::super::takes(&root, f);
    let feature = |status: &str, held: usize| {
        let boxes: String = (1..=held).map(|n| format!("- [x] T{n:02} a\n")).collect();
        let tasks = format!("# Tasks\n{boxes}");
        put(&root, "specs/open/features/9001-x/tasks.md", &tasks);
        let spec = format!("# X\n\n**Status**: {status}\n");
        put(&root, "specs/open/features/9001-x/spec.md", &spec);
    };
    feature("Open", 1);
    assert!(takes("9001") && takes("standalone"));
    feature("Done 2026-12-04", 1);
    assert!(!takes("9001"));
    feature("Open", TASK_CAP - 1);
    assert!(!takes("9001"));
    assert!(!takes("8888") && !takes("main") && !takes(""));
}
