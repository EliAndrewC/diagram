//! A feature's tasks.md merged from three texts by the carry's rules (468 T174), the lane's carry of an ended batch's fix-up taking
//! it in process: both sides' boxes kept, a removal over an edit of the open box, two edits of one box left to a hand.

use std::path::Path;

use super::super::{tasks_md, tasks_union};

const BASE: &str = "- [ ] T1 one\n- [ ] T2 two\n";

#[test]
fn a_tasks_md_is_merged_as_its_sides_union() {
    assert!(tasks_md("specs/468-x/tasks.md"));
    assert!(!tasks_md("specs/468-x/plan.md"));
    let root = Path::new(".");
    let ours = "- [ ] T1 one\n- [ ] T3 three\n";
    let theirs = "- [ ] T1 one\n- [ ] T2 two, restated\n- [ ] T4 four\n";
    assert_eq!(
        tasks_union(root, BASE, ours, theirs).unwrap(),
        "- [ ] T1 one\n- [ ] T3 three\n- [ ] T4 four\n"
    );
    let why = tasks_union(root, BASE, "- [ ] T1 one\n- [ ] T2 two, mine\n", theirs).unwrap_err();
    assert!(!why.is_empty());
}
