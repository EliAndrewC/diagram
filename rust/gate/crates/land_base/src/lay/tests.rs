// A change laid onto another writer's text: the three-way merge where it is clean, the inserted lines beside their line where it is not,
// and nothing where the change does more than insert or its place cannot be told.

use l7r_base::tempdir::TempDir;

use crate::testkit::held;

use super::{inserted, lay};

// A scratch directory, a repository in memory: the merge asked there is answered in place of the real git's.
fn scratch(tag: &str) -> TempDir {
    let dir = l7r_gate_core::ci::fixtures::scratch(tag);
    held::init(&dir);
    dir
}

#[test]
fn a_clean_merge_is_the_merge_and_an_insertion_beside_the_other_writer_s_is_put_beside_its_line() {
    let dir = scratch("lay-merge");
    // apart: git merge-file's own answer
    let laid = lay(&dir, "a\nb\nc\nd\n", "a\nc\nd\n", "a\nc\nd\ne\n").unwrap();
    assert_eq!(laid.as_deref(), Some("a\nb\nc\nd\ne\n"));
    // the session's box and the carry's, each before the last line: merge-file's conflict, laid by the insertion
    let base = "- [ ] T1\n- [ ] T8 session\n- [ ] GM review\n";
    let changed = "- [ ] T1\n- [ ] T8 session\n- [ ] T9 carry\n- [ ] GM review\n";
    let laid = lay(&dir, "- [ ] T1\n- [ ] GM review\n", base, changed).unwrap();
    assert_eq!(
        laid.as_deref(),
        Some("- [ ] T1\n- [ ] T9 carry\n- [ ] GM review\n")
    );
    // both at the end: the change's lines after the other's
    let laid = lay(&dir, "# P\n\n## T11\n", "# P\n", "# P\n\n## T12\n").unwrap();
    assert_eq!(laid.as_deref(), Some("# P\n\n## T11\n\n## T12\n"));
    // a line rewritten on both sides: nothing laid
    assert_eq!(lay(&dir, "x\n", "a\n", "b\n").unwrap(), None);
    // nowhere to write the sides
    let why = lay(&dir.join("no/such"), "a", "b", "c").unwrap_err();
    assert!(why.contains("no/such"), "{why}");
    // git merge-file that cannot be started: said
    let why =
        super::super::unfinished::unstartable("merge-file", || lay(&dir, "a\n", "a\n", "a\n"))
            .unwrap_err();
    assert!(why.starts_with("git merge-file: "), "{why}");
}

#[test]
fn an_insertion_lays_only_beside_a_line_found_once_after_a_final_newline() {
    // two runs, laid from the last back
    let laid = inserted("a\nc\ne\n", "a\nc\ne\n", "a\nb\nc\nd\ne\n");
    assert_eq!(laid.as_deref(), Some("a\nb\nc\nd\ne\n"));
    // into an empty text, at its end
    assert_eq!(inserted("", "", "x\n").as_deref(), Some("x\n"));
    // a line removed is more than an insertion
    assert_eq!(inserted("a\nb\n", "a\nb\n", "a\n"), None);
    // its line found twice, or not at all
    assert_eq!(inserted("g\nx\ng\n", "g\n", "n\ng\n"), None);
    assert_eq!(inserted("x\n", "g\n", "n\ng\n"), None);
    // no final newline to append after
    assert_eq!(inserted("a", "a\n", "a\nb\n"), None);
}

#[test]
fn lines_the_other_text_already_inserted_at_the_place_are_not_inserted_twice() {
    // the session committed the carry's first box, then the carry laid both of its boxes onto that HEAD: merge-file conflicts, and the
    // first box must not stand twice
    let base = "- [ ] T166\n      research: rendering\n- [ ] GM review\n";
    let head = "- [ ] T166\n      research: rendering\n- [ ] T168 f293\n      research: rendering\n- [ ] GM review\n";
    let changed = "- [ ] T166\n      research: rendering\n- [ ] T168 f293\n      research: rendering\n- [ ] T169 f294\n      research: rendering\n- [ ] GM review\n";
    let laid = lay(&scratch("lay-twice"), head, base, changed).unwrap();
    assert_eq!(laid.as_deref(), Some(changed));
    // the session committed the carry's second box first. The `research` line above T169 in head is T166's, not T168's, so it is not taken
    // as laid: T168 is put whole, its own `research` line with it, before the last line and after the session's T169
    let head = "- [ ] T166\n      research: rendering\n- [ ] T169 f294\n      research: rendering\n- [ ] GM review\n";
    let laid = lay(&scratch("lay-twice"), head, base, changed).unwrap();
    let want = "- [ ] T166\n      research: rendering\n- [ ] T169 f294\n      research: rendering\n- [ ] T168 f293\n      research: rendering\n- [ ] GM review\n";
    assert_eq!(laid.as_deref(), Some(want));
    // the plan's stubs at its end, each its blank line, heading, body and two blank lines
    let head = "# P\n\n\n\n### T168 (why)\n- a\n\n\n";
    let changed = format!("{head}\n### T169 (why)\n- a\n\n\n");
    let laid = lay(&scratch("lay-twice"), head, "# P\n\n\n", &changed).unwrap();
    assert_eq!(laid, Some(changed));
    // the other writer's own box between: only what is new is put, before the last line
    let laid = inserted(
        "- [ ] T1\n- [ ] T8 f1\n  r\n- [ ] S9\n  r\n- [ ] GM\n",
        "- [ ] T1\n- [ ] GM\n",
        "- [ ] T1\n- [ ] T8 f1\n  r\n- [ ] T9 f2\n  r\n- [ ] GM\n",
    );
    let want = "- [ ] T1\n- [ ] T8 f1\n  r\n- [ ] S9\n  r\n- [ ] T9 f2\n  r\n- [ ] GM\n";
    assert_eq!(laid.as_deref(), Some(want));
    // a line the base holds before the place is not counted as already inserted
    let laid = inserted("a\nr\ng\n", "a\nr\ng\n", "a\nr\nr\nx\ng\n");
    assert_eq!(laid.as_deref(), Some("a\nr\nr\nx\ng\n"));
}
