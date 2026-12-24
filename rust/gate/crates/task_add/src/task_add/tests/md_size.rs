// `check md-size` holds a feature's plan.md that is over the bar to the size in its baseline row, so a filing that added a plan
// stub to one would be refused by quick's run of the check. Past review-tier `builder` a builder writes no plan section and the
// stub would never be filled, so the filing writes none there; at `builder` it does.

use std::path::Path;

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::held::one_check;
use crate::tests::{at_tier, env_of};

// A plan.md held at its size, as `check md-size` holds a baselined file to its row: quick's stand-in fails once it grows.
fn held(at: &Path, row: usize) -> (i32, String) {
    let read = |file: &str| std::fs::read_to_string(at.join("specs/9001-x").join(file)).unwrap();
    if read("tasks.md").contains("red finding") {
        return (1, "red\n".to_owned());
    }
    if read("plan.md").len() <= row {
        return (0, String::new());
    }
    let past = "md-size: specs/9001-x/plan.md is past the bytes its baseline row records\n";
    (1, past.to_owned())
}

#[test]
fn a_filing_past_the_builder_s_review_tier_writes_no_plan_stub_so_a_plan_at_its_row_takes_it() {
    let (_dir, root) = quick_repo("task-add-md-size");
    // a plan.md with no finished task's section
    let plan = "# Plan\n\n## Notes\n";
    let row = plan.len();
    one_check("held", move |at| held(at, row));
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", plan);
    landed(&root);
    let add = |title: &str| super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&[]));
    at_tier(&root, "develop-to-main");
    let said = add("a finding at its row");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("task-add: T02 filed in specs/9001-x/tasks.md - no plan section: review-tier develop-to-main, where a builder writes none (484 T56)\n"), "{}", said.stdout);
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/plan.md")).unwrap(),
        plan
    );
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    assert!(
        tasks.contains("- [ ] T02 a finding at its row\n"),
        "{tasks}"
    );
    // a red filing withdrawn there takes out its box alone, plan.md never written
    let withdrawn = add("a red finding");
    assert_eq!(withdrawn.code, 2, "{}", withdrawn.stdout);
    assert!(
        withdrawn.stderr.contains("T03 withdrawn"),
        "{}",
        withdrawn.stderr
    );
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap(),
        tasks
    );
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/plan.md")).unwrap(),
        plan
    );
    // at review-tier `builder` the stub is written, and the held plan refuses it
    at_tier(&root, "builder");
    let refused = add("a finding at builder");
    assert_eq!(refused.code, 2, "{}", refused.stdout);
    assert!(
        refused.stderr.contains("T03 withdrawn"),
        "{}",
        refused.stderr
    );
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/plan.md")).unwrap(),
        plan
    );
}
