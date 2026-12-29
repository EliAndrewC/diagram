// The checklist headings of a feature's plan.

// An open task's heading is read from its own file, with a `plan.md` and with none; one written into `plan.md` is not. An unreadable
// `plan.md` is an error.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn an_open_task_s_heading_is_read_from_its_own_file_with_a_plan_or_none() {
    karo_os::log::quiet();
    let home = karo_os::tempdir::TempDir::new("queue-marked");
    let d = home.join("specs/open/features/385-x");
    karo_os::testkit::tasks::put(&d, "- [ ] T02 one\n- [ ] T03 two\n");
    assert_eq!(super::headings(&d).unwrap(), "");
    let own = karo_os::testkit::tasks::path(&d, "T02", true);
    let text = std::fs::read_to_string(&own).unwrap();
    std::fs::write(&own, text + "\n### T02 Performance checklist (prompts)\n").unwrap();
    let marked = "### T02 Performance checklist (prompts)\n";
    assert_eq!(super::headings(&d).unwrap(), marked);
    let plan = d.join("plan.md");
    std::fs::write(&plan, "# P\n\n### T03 Performance checklist (prompts)\n").unwrap();
    assert_eq!(super::headings(&d).unwrap(), marked);
    std::fs::write(&plan, [0xff_u8]).unwrap();
    assert!(super::headings(&d).is_err());
}
