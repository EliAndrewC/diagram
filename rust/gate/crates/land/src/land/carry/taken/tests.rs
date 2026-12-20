// The boxes a re-applied change filed again, dropped (464 T134): by id and words, the lines under each with it.

use l7r_gate_core::ci::fixtures::{commit, git, repo};

use super::{added, dropped, pick_copy, task, unstubbed, withdrawn};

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
    let dir = l7r_base::tempdir::TempDir::new("taken-unstubbed");
    let plan = l7r_gate_plan::plan::template::TEMPLATE.replace("{T}", "T1");
    std::fs::write(dir.path().join("plan.md"), &plan).unwrap();
    let boxes = "- [ ] T1 one\n- [x] T2 two\n";
    let ids = ["T1".to_owned(), "T2".to_owned()];
    assert_eq!(unstubbed(dir.path(), "", boxes, &ids), Ok(Vec::new()));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("plan.md")).unwrap(),
        plan
    );
}

// A LANE'S PICK OF ITS CHAIN FILES NO BOX AGAIN (477 T183, lane-324's 484 T27): main holds the box mid-file, the pick's clean merge
// would append it after the filing - dropped, the copy still made with its change's subject; a pick that stops is None, a copy git
// refuses to commit an error.
#[test]
fn a_pick_copy_lays_no_box_head_holds_and_still_makes_its_copy() {
    let dir = repo("land-pick-copy");
    let rel = "specs/484-x/tasks.md";
    commit(&dir, rel, "- [ ] T01 one\n- [ ] T02 two\n");
    let b0 = git(&dir, &["rev-parse", "HEAD"]);
    let boxed = "- [ ] T27 three\n      research: rendering\n";
    commit(&dir, rel, &format!("- [ ] T01 one\n{boxed}- [ ] T02 two\n"));
    let main = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &b0]);
    let filed = "- [ ] T01 one\n- [ ] T02 two\n- [ ] T26 four\n";
    commit(&dir, rel, filed);
    let f = git(&dir, &["rev-parse", "HEAD"]);
    commit(&dir, rel, &format!("{filed}{boxed}"));
    let change = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &main]);
    assert_eq!(pick_copy(&dir, &f), Ok(Some(Vec::new())));
    let said = pick_copy(&dir, &change).unwrap().unwrap();
    assert!(said[0].contains("dropped: T27"), "{said:?}");
    let text = git(&dir, &["show", &format!("HEAD:{rel}")]);
    assert_eq!(text.matches("T27").count(), 1, "{text}");
    let of = |c: &str| git(&dir, &["log", "-1", "--format=%s%x00%at", c]);
    assert_eq!(of("HEAD"), of(&change));
    // a pick that stops: None, its stop the caller's
    git(&dir, &["reset", "-q", "--hard"]);
    git(&dir, &["checkout", "-q", "--detach", &b0]);
    commit(&dir, rel, "- [ ] T01 other\n- [ ] T02 two\n");
    let clash = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &main]);
    assert_eq!(pick_copy(&dir, &clash), Ok(None));
    git(&dir, &["reset", "-q", "--hard"]);
    // a copy git refuses to commit (a signing that fails): said
    git(&dir, &["config", "commit.gpgSign", "true"]);
    git(&dir, &["config", "gpg.program", "false"]);
    let e = pick_copy(&dir, &f).unwrap_err();
    assert!(e.contains("the copy of"), "{e}");
}

// 497 T62: a merge of the chain is copied as what it changes against its first parent, so a filing only a merge brings is laid, under
// the merge's own message, as one commit, and a box of it main holds already is not laid again.
#[test]
fn a_pick_copy_of_a_merge_lays_what_the_merge_brings() {
    let dir = repo("land-pick-copy-merge");
    let rel = "specs/484-x/tasks.md";
    let two = "- [ ] T01 one\n- [ ] T02 two\n";
    commit(&dir, rel, two);
    let base = git(&dir, &["rev-parse", "HEAD"]);
    let boxed = "- [ ] T27 three\n      research: rendering\n";
    commit(&dir, rel, &format!("- [ ] T01 one\n{boxed}- [ ] T02 two\n"));
    let main = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &base]);
    commit(&dir, rel, &format!("{two}{boxed}"));
    commit(&dir, "clone.txt", "the clone's filing\n");
    let filed = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &base]);
    commit(&dir, "held.txt", "held\n");
    let args = ["merge", "-q", "--no-ff", "-m", "the clone's filed", &filed];
    git(&dir, &args);
    let merge = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "--detach", &main]);
    let dropped = pick_copy(&dir, &merge).unwrap().unwrap();
    assert!(dropped[0].contains("dropped: T27"), "{dropped:?}");
    let said = git(&dir, &["show", "--name-only", "--format=%s", "HEAD"]);
    assert_eq!(said, "the clone's filed\n\nclone.txt");
    assert_eq!(git(&dir, &["rev-parse", "HEAD^"]), main);
}
