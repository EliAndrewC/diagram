// Catches an open task's line read as a task, its lines under it left behind, or anything else of the list lost with it: the GM review
// line, a finished task's line, prose.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn an_open_task_s_line_is_left_out_with_what_stands_under_it() {
    let list = "# T\n- [ ] T01 one\n      research: physical\n      - [ ] a pass\n\nwords\n- [x] T02 two\n  - [ ] under it\n- [ ] GM review (x)\n- [ ] S3 last";
    assert_eq!(
        super::listed_in(list),
        "# T\n\nwords\n- [x] T02 two\n  - [ ] under it\n- [ ] GM review (x)\n"
    );
    let ids = ["- [ ] T1 a", "- [x] T1 a", "- [ ] GM review"].map(super::open_box);
    assert_eq!(ids, [Some("T1"), None, None]);
}
