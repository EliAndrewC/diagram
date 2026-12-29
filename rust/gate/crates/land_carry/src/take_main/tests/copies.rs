// Main's copies of what `staging` holds. A batch that ejected or held out a change lands the rest as picks, so main holds under another
// commit what `staging` holds and has since built on. Each case merges such a main.

use super::*;

const CODE: &str = "rust/code.rs";

// `sha` picked onto main as the lane's hold-out picks it (`pick_copy`: author, author time and subject kept), `origin/main` moved to
// it: the copy's sha.
fn picked(w: &World, sha: &str) -> String {
    assert!(carry::pick_copy(&w.root, sha).unwrap().is_some());
    git(&w.root, &["update-ref", MAIN_REF, "HEAD"]);
    w.main()
}

// A change on `staging` in `files` under `subject`, its own so that no other commit of the case shares its key.
fn change(w: &World, subject: &str, files: &[(&str, &str)]) -> String {
    w.on_staging(files);
    git(&w.tree, &["commit", "-q", "--amend", "-m", subject]);
    git(&w.tree, &["update-ref", STAGING, "HEAD"]);
    w.staging()
}

// `staging` holds a change main never took, then one that main holds as a copy, and a later one that edits the same line again.
fn relaid(tag: &str) -> (World, String, String) {
    let w = World::new(tag, &[(CODE, "fn code() { 1 }\n")]);
    change(&w, "T1: ejected", &[("rust/ejected.rs", "fn e() {}\n")]);
    let two = change(&w, "T2: landed", &[(CODE, "fn code() { 2 }\n")]);
    change(&w, "T3: built on it", &[(CODE, "fn code() { 3 }\n")]);
    let copy = picked(&w, &two);
    assert_ne!(copy, two);
    (w, two, copy)
}

// Asserts MAIN_COPIES_TAKEN_BY_STEPS.branch_side_kept.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.one_commit_at_end.
#[test]
fn a_copy_staging_has_built_on_is_taken_as_stagings_own_in_one_merge() {
    let (w, _, copy) = relaid("take-main-copy");
    let old = w.staging();
    let took = take_main(&w.tree, NOW).unwrap();
    let to = w.staging();
    let said = format!(
        "1 commit(s) staging holds as copies of main's ({} - its own side kept)",
        &copy[..10]
    );
    assert_eq!(took, merged(&w, copy.clone(), vec![said]));
    // one merge commit of the two tips, `staging`'s tree whole
    let parents = git(&w.root, &["rev-list", "--parents", "-n1", &to]);
    assert_eq!(parents, format!("{to} {old} {copy}"));
    assert_eq!(git(&w.root, &["diff", "--name-only", &old, &to]), "");
    assert_eq!(write::repairs(&w.common()), Vec::<Value>::new());
}

// Main's own commits between and after the copies still reach `staging`.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.own_commits_merged.
#[test]
fn mains_own_commits_among_the_copies_are_merged() {
    let (w, ..) = relaid("take-main-copy-own");
    w.on_main(&[("rust/fixup.rs", "fn fixup() {}\n")]);
    let four = change(&w, "T4: landed too", &[("rust/four.rs", "fn four() {}\n")]);
    change(
        &w,
        "T5: built on it",
        &[("rust/four.rs", "fn four() { 5 }\n")],
    );
    picked(&w, &four);
    let main = w.on_main(&[("rust/rows.rs", "fn rows() {}\n")]);
    let took = take_main(&w.tree, NOW).unwrap();
    assert!(matches!(took, Took::Merged { .. }), "{took:?}");
    for (rel, text) in [
        (CODE, "fn code() { 3 }\n"),
        ("rust/four.rs", "fn four() { 5 }\n"),
        ("rust/fixup.rs", "fn fixup() {}\n"),
        ("rust/rows.rs", "fn rows() {}\n"),
        ("rust/ejected.rs", "fn e() {}\n"),
    ] {
        assert_eq!(w.text(rel), text, "{rel}");
    }
    let held = git(&w.root, &["merge-base", "--is-ancestor", &main, STAGING]);
    assert_eq!(held, "");
}

// One of main's own commits that truly conflicts still stops the merge, `staging` and the tree where they stood, the repair filed.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.own_commits_merged.
#[test]
fn a_true_conflict_after_a_copy_is_filed_and_nothing_moved() {
    let (w, ..) = relaid("take-main-copy-conflict");
    w.on_main(&[(CODE, "fn code() { 9 }\n")]);
    let old = w.staging();
    let took = take_main(&w.tree, NOW).unwrap();
    let Took::Conflict { files, .. } = took else {
        unreachable!("{took:?}")
    };
    assert!(files[0].starts_with(CODE), "{files:?}");
    assert_eq!((w.staging(), w.head()), (old.clone(), old));
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
    assert_eq!(write::repairs(&w.common()).len(), 1);
}

// The ejection of `two` logged as the lane logs it, its repair r9 filed; `revert` the commit that took it off `staging`, where one did.
fn ejected(w: &World, two: &str, revert: Option<&str>) {
    let common = w.common();
    let eject = json!({"change": two, "repair": "r9", "why": "red"});
    write::append(&common, NOW, "eject", &eject).unwrap();
    if let Some(to) = revert {
        let line = json!({"branch": STAGING, "reverted": two, "to": to, "with": []});
        write::append(&common, NOW, "revert", &line).unwrap();
    }
}

// A change reverted on `staging` is there by its history alone: main's copy of it is no copy of what `staging` holds, and stops.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.reverted_is_no_copy.
#[test]
fn a_change_reverted_on_staging_is_read_as_mains_own() {
    let (w, two, _) = relaid("take-main-copy-reverted");
    let revert = change(&w, "eject: revert T2", &[(CODE, "fn code() { 4 }\n")]);
    ejected(&w, &two, Some(&revert));
    let took = take_main(&w.tree, NOW).unwrap();
    assert!(matches!(took, Took::Conflict { .. }), "{took:?}");
}

// ...and is `staging`'s own again once the repair's hand-in puts it back.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.reverted_is_no_copy.
#[test]
fn a_reverted_change_its_repair_put_back_is_a_copy_again() {
    let (w, two, _) = relaid("take-main-copy-back");
    let revert = change(&w, "eject: revert T2", &[(CODE, "fn code() { 4 }\n")]);
    ejected(&w, &two, Some(&revert));
    let back = change(&w, "T2: put back", &[(CODE, "fn code() { 5 }\n")]);
    let done = json!({"event": "done", "commit": back, "repair_of": "r9"});
    let pool = w.common().join(karo_text::names::POOL_LOG);
    std::fs::write(pool, format!("{done}\n")).unwrap();
    let took = take_main(&w.tree, NOW).unwrap();
    assert!(matches!(took, Took::Merged { .. }), "{took:?}");
    assert_eq!(w.text(CODE), "fn code() { 5 }\n");
}

// An ejection that reverted nothing, as when `develop` holds the change and the red is fixed on top, leaves the change `staging`'s own.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.reverted_is_no_copy.
#[test]
fn a_change_ejected_with_nothing_reverted_is_still_a_copy() {
    let (w, two, _) = relaid("take-main-copy-on-top");
    ejected(&w, &two, None);
    let took = take_main(&w.tree, NOW).unwrap();
    assert!(matches!(took, Took::Merged { .. }), "{took:?}");
    assert_eq!(w.text(CODE), "fn code() { 3 }\n");
}

// Main merged onto a commit with no branch moved takes the copies by the same steps.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.every_taking_asks.
#[test]
fn a_merge_onto_a_commit_takes_the_copies_too() {
    let (w, _, copy) = relaid("take-main-copy-base");
    let old = w.staging();
    let based = super::super::base::merge_onto(&w.tree, "origin/main", STAGING).unwrap();
    assert!(
        matches!(&based, super::super::base::Based::Merged { resolved, .. } if resolved[0].contains(&copy[..10])),
        "{based:?}"
    );
    assert_eq!(git(&w.tree, &["diff", "--name-only", &old, "HEAD"]), "");
    assert_eq!(w.staging(), old);
}

// A joining git refuses is told in its words, never read as a merge.
#[test]
fn a_joining_git_refuses_is_an_error() {
    let (w, ..) = relaid("take-main-copy-refused");
    let tip = w.staging();
    let refused = super::super::copies::joined(&w.tree, "nosuch", [&tip, &tip], "a merge");
    assert!(
        refused
            .unwrap_err()
            .starts_with("the merge's commit failed: "),
        "git's own words"
    );
}

// Copies that follow each other on main are one step, and only a main holding one is taken by steps.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.copy_known_by_pick.
#[test]
fn copies_in_a_row_are_one_step_and_a_main_with_none_is_no_copy() {
    let w = World::new("take-main-copy-row", &[(CODE, "fn code() { 1 }\n")]);
    change(&w, "T1: ejected", &[("rust/ejected.rs", "fn e() {}\n")]);
    let two = change(&w, "T2: landed", &[(CODE, "fn code() { 2 }\n")]);
    let four = change(&w, "T4: landed", &[("rust/four.rs", "fn four() {}\n")]);
    let (main, staging) = (w.main(), w.staging());
    assert!(!super::super::copies::any(&w.tree, &main, &staging));
    picked(&w, &two);
    let to = picked(&w, &four);
    assert!(super::super::copies::any(&w.tree, &to, &staging));
    let steps = super::super::copies::steps(&w.tree, &to, &staging).unwrap();
    assert_eq!(steps, [super::super::copies::Step { to, copies: 2 }]);
}

// A revert `staging` does not hold (one made on another branch) reverted nothing there.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.reverted_is_no_copy.
#[test]
fn a_revert_staging_does_not_hold_leaves_the_change_a_copy() {
    let (w, two, copy) = relaid("take-main-copy-elsewhere");
    ejected(&w, &two, Some(&copy));
    let took = take_main(&w.tree, NOW).unwrap();
    assert!(matches!(took, Took::Merged { .. }), "{took:?}");
    assert_eq!(w.text(CODE), "fn code() { 3 }\n");
}
