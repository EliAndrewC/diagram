//! THE FIX-UP RIDES EVERY PREFIX OF A BISECTION (feature 464 T82; 461 T120's "the commit RIDES every later set of the batch"): a
//! snapshot batch red, after its one fix-up arrived, in a red placed on no change is bisected by prefix - and each prefix is gated
//! with the fix-up's commit on top, so a prefix is red only in what it holds of the batch, never in the one-pass red the fix-up
//! answered. WHY: batch lane-26 (2026-11-30, 01:29Z to 01:41Z) bisected its chain with the fix-up 7bfec7c7ab left off every
//! prefix, so each prefix was red again in the lint the fix-up had fixed and the halving read that red as the prefix's own.

use super::*;

#[test]
fn a_bisection_after_the_fix_up_gates_each_prefix_with_its_commit_and_ejects_only_the_bad_change() {
    let w = bad_world("lane-snapshot-bisect-fixup");
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let t03 = w.on_develop("T03", "c.txt", "c\n");
    let four = w.on_develop("T04", "d.txt", "d\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    let name = "refs/l7r/batch/lane-1";
    let tree = w.dir.path().join("fix-lane-1");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    put(&tree, "fixed.txt", "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    git(
        &w.clone,
        &["update-ref", name, &git(&tree, &["rev-parse", "HEAD"])],
    );
    // the fix-up's attempt red in a red placed on no change: the bisection's
    std::fs::write(w.common.join("bad"), "c.txt\n").unwrap();
    assert_eq!(step(&l), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["ejected"], json!([t03]), "{:?}", w.events());
    assert_eq!(landed[0]["landed"], json!([one, two, four]));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert!(!tree_holds(&w, "origin/main", "c.txt"));
    // one fix-up, never a second
    assert_eq!(of(&w, "fixup").len(), 1);
}

/// A fix-up a prefix cannot take whole (its pick stops: the prefix lacks a file it edits) rides that prefix with each hunk that
/// applies (468 T119, lane-125: left off whole, its fixes of the prefix's own files went with it); the bisection goes on.
#[test]
fn a_prefix_that_cannot_take_the_fix_up_whole_takes_each_hunk_that_applies() {
    let w = bad_world("lane-snapshot-bisect-fixup-off");
    std::fs::write(w.common.join("gap"), "c.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let t03 = w.on_develop("T03", "c.txt", "c\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    let name = "refs/l7r/batch/lane-1";
    let tree = w.dir.path().join("fix-lane-1");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    // the fix-up edits c.txt, which no prefix short of T03 holds
    put(&tree, "c.txt", "c, fixed\n");
    put(&tree, "fixed.txt", "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    git(
        &w.clone,
        &["update-ref", name, &git(&tree, &["rev-parse", "HEAD"])],
    );
    // the gap no longer red anywhere, so a prefix gated without the fix-up is green on its own
    std::fs::remove_file(w.common.join("gap")).unwrap();
    std::fs::write(w.common.join("bad"), "c.txt\n").unwrap();
    assert_eq!(step(&l), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["ejected"], json!([t03]), "{:?}", w.events());
    assert_eq!(landed[0]["landed"], json!([one, two]));
    // the prefix pushed with the fix-up's hunks that apply: its own file rode, its edit of T03's file did not
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert!(!tree_holds(&w, "origin/main", "c.txt"));
}
