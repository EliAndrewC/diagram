//! A BATCH WHOSE CHANGES MAIN TOOK BY ANOTHER ROUTE, ITS FIX-UP NOT (feature 464 T175): lane-45's shape. Its fix-up r84
//! (e0c5c5af22) arrived on `refs/l7r/batch/lane-45`; the session's direct route carried `develop` - which never held it - to main;
//! the batch then ended with every change on main, its ref deleted, and the fix-up reached neither `staging` nor main, so its two
//! lint errors charged 464 T169/T170 at lane-47. Now a batch's end carries a fix-up whose delta `origin/main` lacks onto `staging`
//! (as `make lane-end` does, 464 T69 (4)), and says so; a fix-up the batch's own push took to main is carried nowhere.

use super::*;

/// lane-45's shape: a batch red only in what one pass fixes, its fix-up arrived on the ref, and its changes then pushed to main by
/// another route, the fix-up left behind. The world, the batch's two changes and the step that ends it.
fn lane45(tag: &str) -> (World, String, String) {
    let w = bad_world(tag);
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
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
    // the direct route: develop, which never held the fix-up, carried to main
    git(&w.clone, &["push", "-q", "origin", &format!("{two}:main")]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    (w, one, two)
}

#[test]
fn lane_45_a_batch_ended_with_its_changes_on_main_carries_its_fix_up_onto_staging() {
    let (w, one, two) = lane45("lane-snapshot-superseded-fixup");
    let fix = tip(&w, "refs/l7r/batch/lane-1");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    // its one run the red that asked the fix-up: the end gates nothing
    assert_eq!(of(&w, "run").len(), 1);
    assert!(!tree_holds(&w, "origin/main", "fixed.txt"), "main lacks it");
    // the fix-up's delta carried onto staging, one commit naming the batch and its repair
    assert!(tree_holds(&w, "refs/heads/staging", "fixed.txt"));
    let subject = git(
        &w.clone,
        &["log", "-1", "--format=%s", "refs/heads/staging"],
    );
    assert!(
        subject.contains("lane-1") && subject.contains("r1"),
        "{subject}"
    );
    let said = w.owed().join("\n");
    let carried = format!("its fix-up r1 ({}) carried onto staging as", &fix[..10]);
    assert!(said.contains(&carried), "{said}");
    assert_eq!(w.refs(), "");
}

/// A fix-up the batch's own push took to main is held there: nothing carried, nothing kept, nothing said of it.
#[test]
fn a_fix_up_the_batch_s_own_push_landed_is_carried_nowhere() {
    let w = bad_world("lane-snapshot-fixup-pushed");
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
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
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    let said = w.owed().join("\n");
    assert!(!said.contains("its fix-up r1 ("), "{said}");
    let staging = git(&w.clone, &["log", "--format=%s", "refs/heads/staging"]);
    assert!(!staging.contains("carried onto staging"), "{staging}");
    assert_eq!(w.refs(), "");
}

/// LANE-54'S SHAPE (465 T19): a batch red only in what one pass fixes, its fix-up arrived on the ref; its next attempt refused on its
/// first change, ejected from `staging` but not revertible on the candidate, so the batch ends with nothing landed (since 468 T176 that
/// change and the one built on it held out, nothing left to run) - r94 (0b31645d3b) was kept nowhere and lane-55 met its reds. Its fix-up, which touches none of the ejected change's files, is carried onto `staging`
/// and the `owed` line says so (468 T123; 465 T19 kept it whole, `ejected.rs` has a fix-up that mends the ejected files too).
#[test]
fn lane_54_a_batch_ended_by_an_unrevertible_ejection_carries_its_fix_up_and_says_so() {
    let w = bad_world("lane-snapshot-fixup-unrevertible");
    std::fs::write(w.common.join("gap"), "x.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "x.txt", "x\n");
    w.on_develop("T02", "x.txt", "y\n");
    // past the snapshot, on staging alone: a third change to the same file, which the candidate's pick cannot take
    let develop = tip(&w, "refs/heads/develop");
    w.on_develop("T03", "x.txt", "s\n");
    git(&w.clone, &["update-ref", "refs/heads/develop", &develop]);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let name = "refs/l7r/batch/lane-1";
    let tree = w.dir.path().join("fix-lane-1");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    put(&tree, "fixed.txt", "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    let fix = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", name, &fix]);
    let row = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  T01: owes its claims round\n";
    std::fs::write(w.common.join("refuse-T01"), row).unwrap();
    assert_eq!(step(&l), Ok(true));
    let said = w.owed().join("\n");
    assert!(
        said.contains("whose revert on the candidate cannot be made"),
        "{said}"
    );
    assert_eq!(of(&w, "landed")[0]["landed"], json!([]));
    let carried = format!("its fix-up r1 ({}) carried onto staging as", &fix[..10]);
    assert!(said.contains(&carried), "{said}");
    assert_eq!(
        git(&w.clone, &["show", "refs/heads/staging:fixed.txt"]),
        "fixed"
    );
}
