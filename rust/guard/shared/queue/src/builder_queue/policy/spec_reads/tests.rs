// The ranking's spec reads (472 T13). `GUARD_EDIT_OK`: 477 T329 the plan read whole, its rolled-over parts too; 477 T330 the tasks likewise.

use l7r_records::features::archive::plan_parts::{END, MARK};

// 477 T329: a plan rolled over into `plan/` parts is read whole, so a checklist heading in a part is the plan's.
#[test]
fn a_rolled_over_plan_is_read_with_its_parts() {
    let plan = format!("# plan\n\n{MARK}\n- `plan/01-t5.md`\n{END}\n\n### T9 (why)\n");
    let read = |n: &str| match n {
        "tasks.md" => "- [ ] T5 perf\n".to_owned(),
        "plan.md" => plan.clone(),
        // GUARD_EDIT_OK: 477 T329 fix-up r441 - the one other file read is the plan's part, so no arm stands unreached
        n => {
            assert_eq!(n, "plan/01-t5.md");
            "<!-- Part 1 -->\n\n### T5 Performance checklist\n".to_owned()
        }
    };
    let (open, text) = super::boxes_by(&read);
    assert_eq!(open, [("T5".to_owned(), "perf".to_owned())]);
    assert_eq!(
        text,
        "# plan\n\n### T5 Performance checklist\n### T9 (why)\n"
    );
}

// 477 T330: a tasks.md rolled over into `tasks/` parts is read whole, so an open box in a part is ranked.
#[test]
fn a_rolled_over_tasks_md_is_read_with_its_parts() {
    use l7r_records::features::archive::tasks_parts;
    let tasks = format!(
        "# tasks\n\n{}\n- `tasks/01-t5.md`\n{}\n\n- [ ] T9 nine\n",
        tasks_parts::MARK,
        tasks_parts::END
    );
    let read = |n: &str| match n {
        "tasks.md" => tasks.clone(),
        "tasks/01-t5.md" => "<!-- Part 1 -->\n\n- [ ] T5 five\n".to_owned(),
        _ => String::new(),
    };
    let (open, _) = super::boxes_by(&read);
    assert_eq!(
        open,
        [
            ("T5".to_owned(), "five".to_owned()),
            ("T9".to_owned(), "nine".to_owned())
        ]
    );
}

// 489 T04 (plan D5): the task map `specs/task-map.tsv`, a file beside the feature directories, is no feature's directory.
#[test]
fn the_task_map_file_beside_the_features_is_no_feature_s_directory() {
    let dir = l7r_base::tempdir::TempDir::new("spec-reads-task-map");
    std::fs::create_dir_all(dir.join("specs/489-x")).unwrap();
    std::fs::write(dir.join("specs/489-x/tasks.md"), "- [ ] T1 open\n").unwrap();
    std::fs::write(
        dir.join("specs/task-map.tsv"),
        "477 T1\t489 T1\t2026-12-17\n",
    )
    .unwrap();
    assert_eq!(super::dir_of(&dir, "489"), Some(dir.join("specs/489-x")));
    assert_eq!(super::dir_of(&dir, ""), None);
}
