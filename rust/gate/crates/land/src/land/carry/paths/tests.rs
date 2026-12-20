use super::{feature_dir, plan_file, spec_file, tasks_md};

// 498 T03: a feature's files are read alike in today's layout and the new one; a deeper or a standalone path is none of them.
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
