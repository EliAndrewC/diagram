use super::{feature_dir, plan_file, record_file, spec_file, tasks_md};

// A feature's files are read alike in both layouts of the spec directories; a deeper path or a standalone task's is none of them.
#[test]
fn a_features_files_are_read_in_either_layout() {
    for home in [
        "specs/451-x",
        "specs/open/features/451-x",
        "specs/closed/features/451-x",
    ] {
        assert!(spec_file(&format!("{home}/plan.md"), "plan.md"), "{home}");
        assert!(plan_file(&format!("{home}/plan.md")), "{home}");
        assert!(tasks_md(&format!("{home}/tasks.md")), "{home}");
        let deeper = spec_file(&format!("{home}/sub/plan.md"), "plan.md");
        assert!(!deeper, "{home}");
        assert_eq!(feature_dir(&format!("{home}/tasks.md")), format!("{home}/"));
    }
    assert!(!spec_file("specs/open/standalone-tasks/S1.md", "S1.md"));
    assert!(!spec_file("docs/plan.md", "plan.md"));
    assert_eq!(feature_dir("docs/x/y.md"), "docs/x/");
}

// Catches the standalone tasks' review record taken for a file no rule names, as [`spec_file`] alone takes it.
#[test]
fn a_review_record_is_a_features_or_the_standalone_tasks() {
    for held in [
        "specs/451-x/plan-review.json",
        "specs/open/features/451-x/plan-review.json",
        "specs/open/standalone-tasks/plan-review.json",
    ] {
        assert!(record_file(held), "{held}");
    }
    for other in [
        "specs/open/standalone-tasks/S1.md",
        "specs/open/plan-review.json",
        "docs/plan-review.json",
    ] {
        assert!(!record_file(other), "{other}");
    }
}
