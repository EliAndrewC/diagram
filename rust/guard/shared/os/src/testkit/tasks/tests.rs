// A test's task files are the ones the filing writes: their places, their fields and what stays in `tasks.md`.

use super::{add, files, path, put};
use crate::testkit::dir;

// Would catch: a tag, a wait or a line under a box lost on its way to the file, or a ticked task left among the open ones.
#[test]
fn each_line_is_a_file_with_its_tags_as_fields() {
    let list = "# Tasks\n\n- [ ] T1 [bugfix] [kind: local/tooling] (waits: T2, T3 land) mend it\n      research: rendering\n      a note\n- [x] T2 [type: Hook] done\n      verify: DONE. seen\n- [ ] T3\n- [ ] T4 (waits: 477 T1 lands) later\n- [x] T5 plain\n- [ ] GM review\n";
    let want = [
        ("tasks/F451.T1.md", "---\nid: F451.T1\ntitle: mend it\ntype: Check\nbugfix: yes\nkind: local/tooling\nwaits-on: F451.T2, F451.T3\nresearch: rendering\n---\n\n      a note\n"),
        ("tasks/closed/F451.T2.md", "---\nid: F451.T2\ntitle: done\ntype: Hook\nverify: DONE. seen\n---\n\n"),
        ("tasks/F451.T3.md", "---\nid: F451.T3\ntitle: T3\ntype: Check\n---\n\n"),
        ("tasks/F451.T4.md", "---\nid: F451.T4\ntitle: (waits: 477 T1 lands) later\ntype: Check\n---\n\n"),
        ("tasks/closed/F451.T5.md", "---\nid: F451.T5\ntitle: plain\nverify: DONE.\n---\n\n"),
        ("tasks.md", "# Tasks\n\n- [ ] GM review\n"),
    ];
    let want = want.map(|(rel, text)| (rel.to_owned(), text.to_owned()));
    assert_eq!(files("451-x", list), want);
    // a number's leading zeros are not in a task's id
    let names = ["007-x", "000-y"].map(|name| files(name, "- [ ] T1 a\n").remove(0).0);
    assert_eq!(names, ["tasks/F7.T1.md", "tasks/F0.T1.md"]);
}

// Would catch: a task ticked by a second writing still open from the first, or a `tasks.md` left where no line is for it.
#[test]
fn a_second_writing_leaves_nothing_of_the_first() {
    let root = dir("testkit-tasks");
    let d = root.join("451-x");
    put(&d, "- [ ] T1 a\n- [ ] GM review\n");
    assert!(path(&d, "T1", true).is_file() && d.join("tasks.md").is_file());
    put(&d, "- [x] T1 a\n");
    assert!(path(&d, "T1", false).is_file());
    assert!(!path(&d, "T1", true).exists() && !d.join("tasks.md").exists());
    add(&d, "- [ ] T2 b\n");
    assert!(path(&d, "T1", false).is_file() && path(&d, "T2", true).is_file());
}
