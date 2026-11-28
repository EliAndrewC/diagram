//! RED FIRST (461 T146): a hand-in resumed after its conflict was resolved committed on the base it had stopped on, though other work
//! had landed there meanwhile - 461 T101 (2026-11-28) was resolved on 3a02076f82 and handed in with `origin/main` three landings on,
//! and the lane's carry met its files again. A resume that ends verified reads the hand-in base again and, where it moved, applies
//! the work as resolved onto the base as it is now.

use std::path::PathBuf;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::{none as clear, Asked};
use super::{
    commit, done, files, handed, holds, landed, nothing_done, pool, pushed, with_origin, DONE,
    SCRATCH,
};

/// A hand-in on `origin/main` stopped on a conflict in rust/lib.rs, `main` then moved by a landing of `later`, and the conflict
/// resolved by hand (461 T146: T101 was resolved on 3a02076f82 and handed in there with origin/main three landings further on).
fn resolved_on_a_main_that_moved(tag: &str, later: &[(&str, &str)]) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, tree) = pool(tag);
    with_origin(&dir, &root);
    pushed(&root, "main's", &[("rust/lib.rs", "fn main_s() {}\n")]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    put(&tree, "rust/own.rs", "fn own() {}\n");
    let said = handed(&tree, "origin", &clear);
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    pushed(&root, "a later landing", later);
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    (dir, root, tree)
}

#[test]
fn a_resumed_hand_in_whose_base_moved_is_re_applied_onto_the_base_as_it_is_now() {
    let later = [("rust/later.rs", "fn later() {}\n")];
    let (_dir, root, tree) = resolved_on_a_main_that_moved("hand-in-moved", &later);
    let main = git(&root, &["rev-parse", "HEAD"]);
    let resumed = handed(&tree, "origin", &clear);
    landed(&resumed);
    has(
        &resumed.stdout,
        "hand-in: the base moved since this hand-in stopped (",
    );
    // the commit stands on main as it is now, holding the work as the builder resolved it and nothing of the later landing
    let names = "rust/lib.rs\nrust/own.rs".to_owned();
    assert_eq!(done(&root), (main, names));
    let lib = git(&root, &["show", &format!("{DONE}:rust/lib.rs")]);
    assert_eq!(lib, "fn both() {}");
    assert!(!holds(&root, SCRATCH));
    assert!(!files(&tree).exists());
}

#[test]
fn a_re_applied_hand_in_stops_on_what_is_new_alone_and_resumes_from_there() {
    // the later landing changes the very file the builder resolved, and a file of the work's own
    let later = [
        ("rust/lib.rs", "fn main_s() {}\nfn later() {}\n"),
        ("rust/own.rs", "fn theirs() {}\n"),
    ];
    let (_dir, root, tree) = resolved_on_a_main_that_moved("hand-in-moved-again", &later);
    let main = git(&root, &["rev-parse", "HEAD"]);
    let said = handed(&tree, "origin", &clear);
    nothing_done(
        &root,
        &said,
        2,
        "hand-in: the base moved since this hand-in stopped (",
    );
    has(&said.stderr, "hand-in: STOPPED - nothing committed: ");
    has(&said.stderr, "rust/own.rs (");
    // the tree stands on main as it is now, the work as resolved kept at the scratch ref
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), main);
    let kept = git(&root, &["show", &format!("{SCRATCH}:rust/lib.rs")]);
    assert_eq!(kept, "fn both() {}");
    put(&tree, "rust/lib.rs", "fn both() {}\nfn later() {}\n");
    put(&tree, "rust/own.rs", "fn ours_and_theirs() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs", "rust/own.rs"]);
    let resumed = handed(&tree, "origin", &clear);
    landed(&resumed);
    assert!(!resumed.stdout.contains("the base moved"));
    assert_eq!(done(&root).0, main);
}

#[test]
fn a_resume_whose_fetch_fails_is_refused_and_still_resumes() {
    let later = [("rust/later.rs", "fn later() {}\n")];
    let (dir, root, tree) = resolved_on_a_main_that_moved("hand-in-moved-no-fetch", &later);
    let main = git(&root, &["rev-parse", "HEAD"]);
    let origin = dir.join("origin.git");
    std::fs::rename(&origin, dir.join("away.git")).unwrap();
    let said = handed(&tree, "origin", &clear);
    nothing_done(
        &root,
        &said,
        2,
        "hand-in: refused - nothing done: git fetch origin failed in ",
    );
    assert!(holds(&root, SCRATCH));
    std::fs::rename(dir.join("away.git"), &origin).unwrap();
    landed(&handed(&tree, "origin", &clear));
    assert_eq!(done(&root).0, main);
}

#[test]
fn a_resume_under_the_clone_knob_follows_the_clone_s_head() {
    // phase 1's base moves too: the rule is the hand-in base as it is now, whichever the knob names
    let (_dir, root, tree) = pool("hand-in-moved-clone");
    commit(&root, "the clone's", &[("rust/lib.rs", "fn clone() {}\n")]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    let said = handed(&tree, "clone", &clear);
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    commit(&root, "later", &[("rust/later.rs", "fn later() {}\n")]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    landed(&handed(&tree, "clone", &clear));
    assert_eq!(done(&root), (head, "rust/lib.rs".to_owned()));
}

#[test]
fn a_resume_holding_nothing_the_base_lacks_is_not_re_applied() {
    // refused by its first pass with nothing the base lacks, then the base moves: no scratch commit of nothing is tried
    let (_dir, root, tree) = pool("hand-in-moved-empty");
    commit(&root, "the same", &[("rust/held.rs", "fn held() {}\n")]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let owed = |_: &Asked| vec!["owed".to_owned()];
    let said = handed(&tree, "clone", &owed);
    nothing_done(&root, &said, 2, "hand-in: refused by the first pass");
    commit(&root, "later", &[("rust/later.rs", "fn later() {}\n")]);
    let again = handed(&tree, "clone", &clear);
    nothing_done(&root, &again, 2, "hand-in: nothing to hand in - the base ");
    assert!(!again.stderr.contains("the base moved"));
}

#[test]
fn a_tree_moved_off_its_recorded_base_is_still_refused_never_resumed() {
    // the refusal's own case (step 5), a base file present: the tree's HEAD is not the base the stop left it on
    let (_dir, root, tree) = pool("hand-in-off-base");
    commit(&root, "the clone's", &[("rust/lib.rs", "fn clone() {}\n")]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    let said = handed(&tree, "clone", &clear);
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    git(&tree, &["checkout", "-q", "-f", "--detach", "HEAD^"]);
    let again = handed(&tree, "clone", &clear);
    nothing_done(
        &root,
        &again,
        2,
        "hand-in: refused - nothing done: refs/l7r/hand-in/9001-T01 stands",
    );
    assert!(holds(&root, SCRATCH));
}
