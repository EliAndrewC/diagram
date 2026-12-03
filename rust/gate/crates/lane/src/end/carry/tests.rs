//! The carry of an ended batch's fix-up onto `staging` (464 T69 (4)) where it cannot be made: no `staging`, a commit git refuses,
//! and a swap lost on every try.

use std::cell::Cell;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, repo};

use super::{onto, Ended, STAGING, TRIES};

/// A repository with `staging` at its first commit and the fix-up one commit past it.
fn world(tag: &str) -> (l7r_shared::tempdir::TempDir, Ended) {
    let dir = repo(tag);
    commit(dir.path(), "rust/a.rs", "a\n");
    git(dir.path(), &["update-ref", STAGING, "HEAD"]);
    commit(dir.path(), "rust/fix.rs", "the fix-up's lines\n");
    let commit = git(dir.path(), &["rev-parse", "HEAD"]);
    let fix = Ended {
        commit,
        repair: "r34".to_owned(),
        dropped: false,
    };
    (dir, fix)
}

#[test]
fn a_swap_lost_on_every_try_gives_up_naming_the_tries() {
    let (dir, fix) = world("lane-end-carry-lost");
    let p: &Path = dir.path();
    let moves = Cell::new(0);
    // another hand-in moves staging between each commit and its swap
    let other = || {
        moves.set(moves.get() + 1);
        let tip = git(p, &["rev-parse", STAGING]);
        let tree = git(p, &["rev-parse", &format!("{tip}^{{tree}}")]);
        let next = git(
            p,
            &["commit-tree", &tree, "-p", &tip, "-m", "another hand-in"],
        );
        git(p, &["update-ref", STAGING, &next]);
    };
    let why = onto(p, &fix, "lane-13", "t", &other).unwrap_err();
    assert_eq!(why, format!("{STAGING} moved under each of {TRIES} swaps"));
    assert_eq!(moves.get(), TRIES);
}

#[test]
fn no_staging_and_a_commit_git_refuses_are_said() {
    let (dir, fix) = world("lane-end-carry-refused");
    let p: &Path = dir.path();
    let quiet = || ();
    // the carry made once, staging moved onto it
    let made = onto(p, &fix, "lane-13", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), made);
    // an empty committer name: git's commit-tree refuses it
    git(p, &["config", "user.name", ""]);
    let why = onto(p, &fix, "lane-13", "t", &quiet).unwrap_err();
    assert_eq!(why, "git commit-tree failed");
    git(p, &["update-ref", "-d", STAGING]);
    let why = onto(p, &fix, "lane-13", "t", &quiet).unwrap_err();
    assert_eq!(why, format!("{STAGING} does not exist"));
}

/// 463 T049: the ended batch's fix-up is carried in the coordinator's tree - in the develop branch layout the registry's entry,
/// never the main checkout that holds the git common directory; today the clone, the common directory's parent.
#[test]
fn the_fix_up_is_carried_in_the_coordinator_s_tree_in_either_layout() {
    use l7r_shared::builder_pool::{self, Tree, COORDINATOR};
    let dir = l7r_gate_core::ci::fixtures::scratch("end-carry-layout");
    let common = dir.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    assert_eq!(super::tree_of(&common), dir.path());
    let coordinator = dir.path().join(".worktrees").join(COORDINATOR);
    let entry = Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(&common, &[entry]).unwrap();
    assert_eq!(super::tree_of(&common), coordinator);
}

/// 468 T111: the fix-up's delta held on a rev but for the named files is read so, those files named; one the rev lacks elsewhere, or
/// holds whole, is not.
#[test]
fn a_fix_up_held_but_for_the_ejected_files_names_only_those() {
    use std::collections::BTreeSet;
    let (dir, fix) = world("lane-end-carry-outside");
    let p: &Path = dir.path();
    let files = |f: &[&str]| {
        f.iter()
            .map(|x| (*x).to_owned())
            .collect::<BTreeSet<String>>()
    };
    // staging lacks rust/fix.rs: held but for it, not held but for another file
    let got = super::held_outside(p, STAGING, &fix.commit, &files(&["rust/fix.rs"]));
    assert_eq!(got, Some(vec!["rust/fix.rs".to_owned()]));
    assert_eq!(
        super::held_outside(p, STAGING, &fix.commit, &files(&["rust/a.rs"])),
        None
    );
    // the fix-up's own commit holds it whole: nothing differs, so nothing is named
    assert_eq!(
        super::held_outside(p, &fix.commit, &fix.commit, &files(&["rust/fix.rs"])),
        None
    );
}
