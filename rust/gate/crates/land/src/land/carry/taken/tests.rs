//! The boxes a re-applied change filed again, dropped (464 T134): by id and words, the lines under each with it.

use super::{added, dropped, task, unstubbed, withdrawn};

#[test]
fn a_box_s_id_and_words_are_read_and_anything_else_is_no_box() {
    assert_eq!(task("- [ ] T126 a task\n"), Some(("T126", "a task")));
    assert_eq!(task("- [X] T7 done"), Some(("T7", "done")));
    assert_eq!(task("- [ ] T12"), Some(("T12", "")));
    for no in [
        "- none: T5 - tooling only",
        "- [ ] Tx words",
        "- [ ] T words",
        "      research: rendering",
    ] {
        assert_eq!(task(no), None, "{no}");
    }
}

#[test]
fn a_zero_context_diff_names_the_new_side_s_added_lines() {
    let diff =
        "diff --git a/t b/t\n--- a/t\n+++ b/t\n@@ -3 +3,2 @@\n-x\n+y\n+z\n@@ -9,0 +10 @@ x\n+w\n";
    assert_eq!(added(diff), [3, 4, 10]);
}

#[test]
fn only_an_added_box_of_a_held_id_and_words_is_dropped_with_the_lines_under_it() {
    let base = "- [ ] T1 one\n  r\n- [ ] T2 two\n  r\n";
    // line 5-6 add T1 again, 7-8 add T2 with other words, 9 a new T3
    let merged = "- [ ] T1 one\n  r\n- [ ] T2 two\n  r\n- [ ] T1 one\n  r\n- [ ] T2 other\n  r\n- [ ] T3 new\n";
    let (kept, ids) = dropped(base, merged, "", &[5, 6, 7, 8, 9]);
    assert_eq!(ids, ["T1"]);
    assert_eq!(
        kept,
        "- [ ] T1 one\n  r\n- [ ] T2 two\n  r\n- [ ] T2 other\n  r\n- [ ] T3 new\n"
    );
    // the same box not added by the apply (both stood before it) is left
    let (kept, ids) = dropped(base, merged, "", &[9]);
    assert_eq!((kept.as_str(), ids.len()), (merged, 0));
}

#[test]
fn an_added_box_the_base_holds_only_in_its_archive_is_dropped() {
    // 468 T12: the base's tasks.md and its archive read as one - r105's T641, ticked and archived, filed again open
    let (open, done) = ("- [ ] T2 two\n", "- [x] T1 one\n  r\n");
    let base = format!("{open}{done}");
    let merged = "- [ ] T2 two\n- [ ] T1 one\n  r\n";
    assert_eq!(
        dropped(&base, merged, done, &[2, 3]),
        (open.to_owned(), vec!["T1".to_owned()])
    );
    // a box the change itself ticked and archived is no second line
    let (kept, ids) = dropped("- [ ] T1 one\n", "", done, &[]);
    assert_eq!((kept.as_str(), ids.len()), ("", 0));
}

#[test]
fn a_withdrawal_and_its_open_copy_stand_once_withdrawn_whichever_side_added_which() {
    // 468 T70: the base's withdrawal, an open copy added - the copy goes
    let gone = "- [x] T1 one Withdrawn 2026-12-02: a duplicate\n  r\n";
    let merged = format!("{gone}- [ ] T1 one\n  r\n");
    assert_eq!(
        dropped(gone, &merged, "", &[3, 4]),
        (gone.to_owned(), vec!["T1".to_owned()])
    );
    // the base's open box, a withdrawal added: the open box goes with its lines, whichever of the two `  r` git called added
    let open = "- [ ] T1 one\n  r\n";
    let merged = format!("{open}{gone}");
    let want = (gone.to_owned(), vec!["T1".to_owned()]);
    for at in [[3, 4], [2, 3]] {
        let got = dropped(open, &merged, "", &at);
        assert_eq!(got, want, "{at:?}");
    }
    // another task's words with ` Withdrawn` in them are not this one's
    assert!(!withdrawn("one Withdrawnish", "one") && withdrawn("one Withdrawn x", "one"));
}

#[test]
fn an_open_box_s_stub_and_a_closed_box_with_no_stub_leave_the_plan_as_it_is() {
    // 468 T70: only a closed box's unfilled stub goes; an open box's stub stands, and a closed box with no stub drops nothing
    let dir = l7r_shared::tempdir::TempDir::new("taken-unstubbed");
    let plan = l7r_gate_plan::plan::template::TEMPLATE.replace("{T}", "T1");
    std::fs::write(dir.path().join("plan.md"), &plan).unwrap();
    let boxes = "- [ ] T1 one\n- [x] T2 two\n";
    let ids = ["T1".to_owned(), "T2".to_owned()];
    assert_eq!(unstubbed(dir.path(), "", boxes, &ids), Ok(None));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("plan.md")).unwrap(),
        plan
    );
}
