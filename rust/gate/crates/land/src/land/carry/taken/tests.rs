//! The boxes a re-applied change filed again, dropped (464 T134): by id and words, the lines under each with it.

use super::{added, dropped, task};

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
