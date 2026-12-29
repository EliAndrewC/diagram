// Past review-tier `builder` a builder writes no plan section and a stub would never be filled, so a filing writes none there; at
// `builder` it does. Neither adds to plan.md, which `check md-size` may hold at its size.

use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;

use karo_gate_core::ci::fixtures::put;

use super::env_of;
use super::{landed, quick_repo, words};
use crate::held::one_check;
use crate::tests::at_tier;

// A plan.md held at its size, as `check md-size` holds a baselined file to its row: quick's stand-in fails once it grows.
fn held(at: &Path, row: usize) -> (i32, String) {
    let read = |file: &str| {
        std::fs::read_to_string(at.join("specs/open/features/9001-x").join(file)).unwrap()
    };
    if super::listed(at).contains("red finding") {
        return (1, "red\n".to_owned());
    }
    if read("plan.md").len() <= row {
        return (0, String::new());
    }
    let past =
        "md-size: specs/open/features/9001-x/plan.md is past the bytes its baseline row records\n";
    (1, past.to_owned())
}

#[test]
fn a_filing_writes_a_stub_at_the_builder_s_review_tier_alone_and_never_in_plan_md() {
    let (_dir, root) = quick_repo("task-add-md-size");
    // a plan.md with no finished task's section
    let plan = "# Plan\n\n## Notes\n";
    let row = plan.len();
    one_check("held", move |at| held(at, row));
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 done\n");
    put(&root, "specs/open/features/9001-x/plan.md", plan);
    landed(&root);
    let add = |title: &str| super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&[]));
    at_tier(&root, "develop-to-main");
    let said = add("a finding at its row");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("task-add: T02 filed in specs/open/features/9001-x/tasks/F9001.T02.md\n"),
        "{}",
        said.stdout
    );
    let own = |id: &str| {
        let at = root.join(format!("specs/open/features/9001-x/tasks/F9001.{id}.md"));
        std::fs::read_to_string(at).unwrap_or_default()
    };
    assert!(own("T02").contains("title: a finding at its row\n"));
    assert!(!own("T02").contains("### T02 ("), "{}", own("T02"));
    let withdrawn = add("a red finding");
    assert_eq!(withdrawn.code, 2, "{}", withdrawn.stdout);
    assert!(
        withdrawn.stderr.contains("T03 withdrawn"),
        "{}",
        withdrawn.stderr
    );
    assert_eq!(own("T03"), "");
    // at review-tier `builder` the stub is written, into the task's file
    at_tier(&root, "builder");
    let said = add("a finding at builder");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(own("T03").contains("### T03 (<why:"), "{}", own("T03"));
    let kept = std::fs::read_to_string(root.join("specs/open/features/9001-x/plan.md")).unwrap();
    assert_eq!(kept, plan);
}
