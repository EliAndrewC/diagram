// `make builder-next` and `make pool-run` name every task of the run list ranked above the pick and passed over, with its reason in one
// clause (here the held tree, the path, and that rewording the line frees it), so that a task at the head of the list is not left
// unoffered with nothing said of why.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;

use super::{ask, queued};
use crate::pool_hold::run::{run as pool_run, Words};

// The line `verb` says of place 1, held back by 9001 T01's tree.
fn line(verb: &str) -> String {
    format!("{verb}: passed over on the run list, above its pick: 1. 9002 T1, 2. 9002 T2 - overlaps 9001 T01's held tree at rust/guard, a path its line names (there as evidence, not a file to edit: rewording the line to name no held path frees it)\n")
}

// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_listed_task_passed_over_above_the_pick_is_named_with_why() {
    let (_dir, root, _e, _tree) = queued("queue-run-passed");
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n\n## Review history\n\n- round 1: FAITHFUL.\n",
    );
    task_files(&root.join("specs/open/features/9002-y"), "- [ ] T1 [bugfix] [touches: rust/guard/src/lib.rs] a stall, as rust/guard/src/lib.rs:40 showed\n- [ ] T2 [touches: rust/guard/src/a.rs] another, seen in rust/guard/src/a.rs\n- [ ] T3 a doc, docs/c.md\n- [ ] T4 [touches: rust/guard/src/lib.rs] the guard's lib, rust/guard/src/lib.rs\n");
    karo_gate_task_tree::world::filed_on_develop(&root);
    let list = |tasks: &str| {
        let words = Words {
            tasks: tasks.to_owned(),
            ..Words::default()
        };
        let set = pool_run(&root, &words, "2026-12-19T07:16:00Z");
        assert_eq!(set.code, 0, "{}", set.stderr);
        set.stdout
    };
    // set, listed and at the handout: the two above the pick (T3) named, never T4 below it
    let set = list("9002 T1 T2 T3 T4");
    assert!(set.ends_with(&line("pool-run")), "{set}");
    let listed = pool_run(&root, &Words::default(), "").stdout;
    assert!(listed.ends_with(&line("pool-run")), "{listed}");
    let said = ask("builder-next", &["9001"], &root).stdout;
    assert!(
        said.contains("make builder-brief T=T3 F=9002") && said.contains(&line("builder-next")),
        "{said}"
    );
    // the pick at the list's head: nothing above it to name
    list("9002 T3 T1");
    let said = ask("builder-next", &["9001"], &root).stdout;
    assert!(!said.contains("passed over on the run list"), "{said}");
}

// With no run list, the priority's tasks left out of the offers are named the same way, a pick standing.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_prioritized_task_left_out_is_named_with_why_beside_the_pick() {
    let (_dir, root, _e, _tree) = queued("queue-priority-over");
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n\n## Review history\n\n- round 1: FAITHFUL.\n",
    );
    task_files(
        &root.join("specs/open/features/9002-y"),
        "- [ ] T1 [touches: rust/guard/src/lib.rs] a stall, as rust/guard/src/lib.rs:40 showed\n- [ ] T3 a doc, docs/c.md\n",
    );
    karo_gate_task_tree::world::filed_on_develop(&root);
    let first = ["9002 T3".to_owned(), "9002 T1".to_owned()];
    karo_lane::pool_hold::run::write_priority(
        &crate::builder_tree::pool(&root).unwrap().common,
        &first,
        "u",
    )
    .unwrap();
    let line = "builder-next: left out of the priority (make prioritize): 2. 9002 T1 - overlaps 9001 T01's held tree at rust/guard, a path its line names";
    // asked of a feature with a queue, and of one with none
    for f in ["9001", "9002"] {
        let said = ask("builder-next", &[f], &root).stdout;
        assert!(
            said.contains("make builder-brief T=T3 F=9002") && said.contains(line),
            "{f}: {said}"
        );
    }
    // `make queue` lists the queues alone
    let said = ask("queue", &["9001"], &root).stdout;
    assert!(!said.contains("left out of the priority"), "{said}");
}
