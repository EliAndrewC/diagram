// Check 13: a list of tasks in an open feature, and the checks of a feature that has none.

use super::*;

// Catches a `tasks.md` or `tasks-done.md` that comes back into an open feature, where each task is a file, and one named in a closed
// feature, which keeps the lists it closed with.
// Asserts TASK_IS_ITS_OWN_FILE.no_list_in_open.
#[test]
fn check_13_a_list_of_tasks_in_an_open_feature() {
    let (_dir, dir) = feature("# A\n", None, None);
    let root = dir.join("../..");
    let named = |at: &str, files: &[&str]| {
        let d = root.join(at);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("spec.md"), "# A\n").unwrap();
        for f in files {
            std::fs::write(d.join(f), "# Tasks\n").unwrap();
        }
        let found = lint(&d, &root);
        found
            .iter()
            .filter(|f| f.contains("an open feature keeps no list of tasks"))
            .count()
    };
    assert_eq!(named("specs/open/features/700-a", &[]), 0);
    assert_eq!(named("specs/open/features/701-a", &["tasks.md"]), 1);
    let both = ["tasks.md", "tasks-done.md"];
    assert_eq!(named("specs/open/features/702-a", &both), 2);
    assert_eq!(named("specs/closed/features/703-a", &both), 0);
}

// Catches a feature with no `tasks.md` read as one with no task, whose spec and tasks would then go unchecked.
// Asserts SPEC_LINTED_BEFORE_REVIEW.landed_spec_delta.
#[test]
fn a_feature_with_no_list_has_its_tasks_checked() {
    let (_dir, dir) = feature("# A\n", None, None);
    let named = || lint(&dir, &dir.join("../..")).join("\n").contains("FR-099");
    assert!(!named());
    std::fs::create_dir_all(dir.join("tasks")).unwrap();
    let task = "---\nid: F999.T01\ntitle: build it (FR-099)\ntype: Move\n---\n";
    std::fs::write(dir.join("tasks/F999.T01.md"), task).unwrap();
    assert!(named());
}
