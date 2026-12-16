// 484 T56: `check md-size` (armed by 484 T08) holds a feature's plan.md over the bar to its baseline row, and a filing appended a
// 2,450-byte template stub to it - so every `make task-add` on a feature whose plan.md sat at its row was refused by quick's run of
// the check (484 plan.md 33,893 bytes against its row on 2026-12-08). Past review-tier `builder` a builder writes no plan section
// (461 T171, T173) and the stub is never filled, so the filing writes none there; at `builder` it still does.

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::tests::{at_tier, env_of};

// A plan.md held at its size, as `check md-size` holds a baselined file to its row: quick's stand-in fails once it grows.
const HELD: &str = "quick:\n\t@sh held.sh\n\t@touch stamped # state write green-local quick\n";
const HELD_SH: &str = "grep -q 'red finding' specs/9001-x/tasks.md && echo red && exit 1\n[ \"$(wc -c < specs/9001-x/plan.md)\" -le \"$(cat row)\" ] && exit 0\necho 'md-size: specs/9001-x/plan.md is past the bytes its baseline row records'\nexit 1\n";

#[test]
fn a_filing_past_the_builder_s_review_tier_writes_no_plan_stub_so_a_plan_at_its_row_takes_it() {
    let (_dir, root) = quick_repo("task-add-md-size");
    put(&root, "Makefile", HELD);
    put(&root, "held.sh", HELD_SH);
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    // no finished task's section, which a builder-tier filing would archive first (484 T59)
    let plan = "# Plan\n\n## Notes\n";
    put(&root, "specs/9001-x/plan.md", plan);
    put(&root, "row", &plan.len().to_string());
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
    // at review-tier `builder` the stub is written as before, and the held plan refuses it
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
