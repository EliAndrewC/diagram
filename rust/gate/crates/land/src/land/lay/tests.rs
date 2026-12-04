//! A change laid onto another writer's text (468 T139): the three-way merge where it is clean, the inserted lines beside their line
//! where it is not, and nothing where the change does more than insert or its place cannot be told.

use l7r_gate_core::ci::fixtures::scratch;

use super::{inserted, lay};

#[test]
fn a_clean_merge_is_the_merge_and_an_insertion_beside_the_other_writer_s_is_put_beside_its_line() {
    let dir = scratch("lay-merge");
    // apart: git merge-file's own answer
    let laid = lay(&dir, "a\nb\nc\nd\n", "a\nc\nd\n", "a\nc\nd\ne\n").unwrap();
    assert_eq!(laid.as_deref(), Some("a\nb\nc\nd\ne\n"));
    // the session's box and the carry's, each before the GM's line: merge-file's conflict, laid by the insertion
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
