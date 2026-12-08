//! A feature's tasks.md merged from three texts by the carry's rules (468 T174), the lane's carry of an ended batch's fix-up taking
//! it in process: both sides' boxes kept, a removal over an edit of the open box, two edits of one box left to a hand.

use super::super::{tasks_md, tasks_union};
use std::fmt::Write as _;

const BASE: &str = "- [ ] T1 one\n- [ ] T2 two\n";

#[test]
fn a_tasks_md_is_merged_as_its_sides_union() {
    assert!(tasks_md("specs/468-x/tasks.md"));
    assert!(!tasks_md("specs/468-x/plan.md"));
    let dir = l7r_shared::tempdir::TempDir::new("l7r-land-union");
    let root = dir.path();
    let ours = "- [ ] T1 one\n- [ ] T3 three\n";
    let theirs = "- [ ] T1 one\n- [ ] T2 two, restated\n- [ ] T4 four\n";
    assert_eq!(
        tasks_union(root, BASE, ours, theirs).unwrap(),
        "- [ ] T1 one\n- [ ] T3 three\n- [ ] T4 four\n"
    );
    let why = tasks_union(root, BASE, "- [ ] T1 one\n- [ ] T2 two, mine\n", theirs).unwrap_err();
    assert!(!why.is_empty());
}

/// One merge's task ids: the base's, ours, theirs and the ids the merge must hold.
type Shape = (
    [&'static str; 3],
    [&'static str; 5],
    [&'static str; 3],
    [&'static str; 5],
);

/// Two-line task blocks under a head, a section after them.
fn blocks(ids: &[&str]) -> String {
    let each = ids.iter().fold(String::new(), |mut out, id| {
        let _ = write!(out, "- [ ] {id} filed\n      research: rendering\n");
        out
    });
    format!("# Tasks\n\n{each}\n## After\n")
}

/// 477 T231, RED FIRST: a block BOTH sides hold and the base lacks (a filing laid onto develop, which a tick made there carries,
/// met by `staging`'s own copy) was laid twice - git's merge-file reads the side that archived the box before it as REPLACING that
/// box's line by the filed one, the research line under both as shared, and takes that beside the other side's addition as a clean
/// change, outside any conflict hunk the union reads. On the old code 8 of these 10 shapes held T10 twice.
#[test]
fn a_block_both_sides_hold_is_laid_once() {
    let dir = l7r_shared::tempdir::TempDir::new("l7r-land-union-once");
    let root = dir.path();
    let shapes: [Shape; 10] = [
        (
            ["T7", "T8", ""],
            ["T7", "T8", "T10", "", ""],
            ["T7", "T10", ""],
            ["T7", "T10", "", "", ""],
        ),
        (
            ["T7", "T8", ""],
            ["T7", "T10", "", "", ""],
            ["T7", "T8", "T10"],
            ["T7", "T10", "", "", ""],
        ),
        (
            ["T7", "T8", ""],
            ["T7", "T8", "T10", "T11", ""],
            ["T7", "T10", ""],
            ["T7", "T10", "T11", "", ""],
        ),
        (
            ["T7", "T8", ""],
            ["T7", "T8", "T9", "T10", ""],
            ["T7", "T10", ""],
            ["T7", "T10", "T9", "", ""],
        ),
        (
            ["T7", "T8", ""],
            ["T7", "T8", "T10", "T11", ""],
            ["T10", "", ""],
            ["T10", "T11", "", "", ""],
        ),
        (
            ["T7", "T8", ""],
            ["T7", "T8", "T10", "", ""],
            ["T10", "T7", ""],
            ["T10", "T7", "", "", ""],
        ),
        (
            ["T6", "T7", "T8"],
            ["T6", "T7", "T10", "T8", ""],
            ["T6", "T10", "T7"],
            ["T6", "T10", "T7", "", ""],
        ),
        (
            ["T6", "T7", "T8"],
            ["T6", "T7", "T8", "T9", "T10"],
            ["T6", "T8", "T10"],
            ["T6", "T8", "T9", "T10", ""],
        ),
        (
            ["T6", "T7", "T8"],
            ["T6", "T10", "T7", "T8", ""],
            ["T6", "T7", "T10"],
            ["T6", "T10", "T7", "", ""],
        ),
        (
            ["T6", "T7", "T8"],
            ["T6", "T7", "T8", "T10", ""],
            ["T8", "T10", ""],
            ["T8", "T10", "", "", ""],
        ),
    ];
    let ids = |s: &[&str]| -> Vec<String> {
        s.iter()
            .filter(|i| !i.is_empty())
            .map(|i| (*i).to_owned())
            .collect()
    };
    let text = |s: &[&str]| blocks(&ids(s).iter().map(String::as_str).collect::<Vec<_>>());
    let mut wrong = Vec::new();
    for (base, ours, theirs, want) in shapes {
        let got = tasks_union(root, &text(&base), &text(&ours), &text(&theirs)).unwrap();
        if got != text(&want) {
            wrong.push(format!("{ours:?} with {theirs:?}: {got}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of 10 wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// 477 T231: the two copies differing (one side ticked or edited its copy) is a choice between them, left to a hand; an id a side
/// already holds twice is not this merge's doubling, and stands.
#[test]
fn two_different_copies_stop_and_a_side_s_own_duplicate_stands() {
    let dir = l7r_shared::tempdir::TempDir::new("l7r-land-union-copies");
    let root = dir.path();
    let base = blocks(&["T7", "T8"]);
    let edited = blocks(&["T7", "T10"]).replace("T10 filed", "T10 filed, restated");
    let why = tasks_union(root, &base, &blocks(&["T7", "T8", "T10"]), &edited).unwrap_err();
    assert!(why.contains("T10") && why.contains("twice"), "{why}");
    let twice = blocks(&["T7", "T8", "T10", "T10"]);
    let got = tasks_union(root, &base, &twice, &blocks(&["T7", "T10"])).unwrap();
    assert_eq!(got.matches("- [ ] T10 filed").count(), 3, "{got}");
}
