// The ranking's spec reads: a rolled-over plan or tasks.md read whole, and which directory is a feature's.

use karo_records::features::archive::plan_parts::{END, MARK};

// A plan rolled over into `plan/` parts is read whole, a part's section of an open task aside, which only the task's file says.
#[test]
fn a_rolled_over_plan_is_read_with_its_parts() {
    let plan = format!("# plan\n\n{MARK}\n- `plan/01-t5.md`\n{END}\n\n### T9 (why)\n");
    let read = |n: &str| match n {
        "tasks.md" => "- [ ] T5 perf\n".to_owned(),
        "plan.md" => plan.clone(),
        // the one other file read is the plan's part, so no arm stands unreached
        n => {
            assert_eq!(n, "plan/01-t5.md");
            "<!-- Part 1 -->\n\n### T4 repair r1 (why)\n### T5 Performance checklist\n".to_owned()
        }
    };
    let (open, text) = super::boxes_by(&read);
    assert_eq!(open, [("T5".to_owned(), "perf".to_owned())]);
    assert_eq!(text, "# plan\n\n### T4 repair r1 (why)\n### T9 (why)\n");
}

// The task map `specs/task-map.tsv`, a file beside the feature directories, is no feature's directory.
#[test]
fn the_task_map_file_beside_the_features_is_no_feature_s_directory() {
    let dir = karo_os::tempdir::TempDir::new("spec-reads-task-map");
    std::fs::create_dir_all(dir.join("specs/open/features/489-x")).unwrap();
    karo_os::testkit::tasks::put(&dir.join("specs/open/features/489-x"), "- [ ] T1 open\n");
    std::fs::write(
        dir.join("specs/task-map.tsv"),
        "477 T1\t489 T1\t2026-12-17\n",
    )
    .unwrap();
    assert_eq!(
        super::dir_of(&dir, "489"),
        Some(dir.join("specs/open/features/489-x"))
    );
    assert_eq!(super::dir_of(&dir, ""), None);
}
