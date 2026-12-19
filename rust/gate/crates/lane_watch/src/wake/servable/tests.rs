// 494 T65: a free tree is offered no pick whose handout `origin/main` not merging onto `develop` refuses, though `develop` moved
// since the refusal was recorded, or none was.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Tree};
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::put;
use l7r_lane::base_refused::{path, record, standing, DEVELOP, MAIN};

use super::super::pair::tests::{commit, git, repo};
use super::{offered, Passed};

const DEVELOP_START: &str =
    "{\"hand-in-base\": {\"state\": \"staged\"}, \"start-base\": {\"state\": \"develop\"}}\n";

// A clone at `start-base` `develop` with one free tree and 451 T3 to brief, and its base commit, which every side is made on.
fn clone(t: &TempDir) -> (PathBuf, String) {
    let (repo, _) = repo(t);
    for (key, value) in [
        ("user.name", "t"),
        ("user.email", "t@t"),
        ("commit.gpgsign", "false"),
    ] {
        git(&repo, &["config", key, value]);
    }
    put(&repo, "docs/settings/switches.json", DEVELOP_START);
    put(&repo, "specs/451-x/tasks.md", "- [ ] T3 open\n");
    let queue = "T3 fix crates=rust/guard files=-\n";
    put(&repo, "specs/451-x/queue.txt", queue);
    put(&repo, "lib.rs", "assert!(base);\n");
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "tasks"]);
    let base = git(&repo, &["rev-parse", "HEAD"]);
    git(&repo, &["update-ref", "refs/heads/staging", &base]);
    let free = Tree {
        tree: t.path().join("repo-b1"),
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    };
    std::fs::create_dir_all(&free.tree).unwrap();
    builder_pool::write(&repo.join(".git"), &[free]).unwrap();
    (repo, base)
}

// `develop` and `origin/main` at `d` and `m`.
fn tips(repo: &Path, d: &str, m: &str) {
    git(repo, &["update-ref", DEVELOP, d]);
    git(repo, &["update-ref", MAIN, m]);
}

// RED FIRST, 2026-12-19 07:07Z and 07:11Z: 494 T61's handout was refused over `develop` bd737b2adb, `develop` moved on by a filing
// to ae3e05b0b5 with main 0f845c19f0 still not merging onto it, and the watchdog, reading the refusal as ended with its pair,
// woke the session to brief T61 into the same refusal. Quiet now until main merges onto `develop`, the pick then offered.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_free_tree_is_offered_nothing_while_main_still_does_not_merge_onto_a_moved_develop() {
    let t = TempDir::new("lane-wake-servable-moved");
    let (repo, base) = clone(&t);
    let common = repo.join(".git");
    let main = commit(&repo, Some(&base), &[("lib.rs", "assert!(main);\n")]);
    let refused = commit(&repo, Some(&base), &[("lib.rs", "assert!(develop);\n")]);
    let moved = commit(&repo, Some(&refused), &[("other", "a filing\n")]);
    tips(&repo, &refused, &main);
    record(&common, &refused, &main, "merge-main: origin/main NOT merged onto refs/heads/develop - the merge stops in lib.rs (a line that is not prose: `assert!(develop);`) - aborted\n").unwrap();
    let passed = Passed::default();
    let pick = || offered(&common, &passed, &|| crate::offer::free_pick(&common));
    assert!(pick().is_empty(), "the refusal's own pair");
    tips(&repo, &moved, &main);
    assert!(pick().is_empty(), "develop moved, main still conflicting");
    // recorded over the new pair: the pool-idle Stop and make builder-next read it too
    let kept = standing(&common).unwrap();
    assert_eq!((&kept.develop, &kept.main), (&moved, &main));
    assert!(kept.said.contains("stops in lib.rs ("), "{}", kept.said);
    // the repair's merge reaches develop
    git(&repo, &["checkout", "-q", "--detach", &moved]);
    git(&repo, &["merge", "-q", "--no-commit", "-s", "ours", &main]);
    git(&repo, &["commit", "-q", "-m", "main taken"]);
    let taken = git(&repo, &["rev-parse", "HEAD"]);
    tips(&repo, &taken, &main);
    assert_eq!(pick(), ["451 T3"]);
}

// RED FIRST: with no refusal recorded the same question is asked, and a pair found to merge is not asked again.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_pair_no_handout_was_refused_on_is_asked_and_one_that_merges_once() {
    let t = TempDir::new("lane-wake-servable-first");
    let (repo, base) = clone(&t);
    let common = repo.join(".git");
    let main = commit(&repo, Some(&base), &[("lib.rs", "assert!(main);\n")]);
    let develop = commit(&repo, Some(&base), &[("lib.rs", "assert!(develop);\n")]);
    tips(&repo, &develop, &main);
    let passed = Passed::default();
    let pick = || offered(&common, &passed, &|| crate::offer::free_pick(&common));
    assert!(pick().is_empty());
    std::fs::remove_file(path(&common)).unwrap();
    let clean = commit(&repo, Some(&base), &[("other", "clean\n")]);
    tips(&repo, &clean, &main);
    assert_eq!(pick(), ["451 T3"]);
    assert_eq!(*passed.borrow(), Some((clean, main.clone())));
    // a pair remembered as merging is not merged again: the conflicting pair, so remembered, is offered
    tips(&repo, &develop, &main);
    *passed.borrow_mut() = Some((develop, main));
    assert_eq!(pick(), ["451 T3"]);
    assert!(!path(&common).exists());
}

// Where a handout merges no main, or nothing is offered, or a tip is missing, nothing is asked and the offer stands.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn nothing_is_asked_with_no_offer_no_tips_or_a_start_off_develop() {
    let t = TempDir::new("lane-wake-servable-unasked");
    let (repo, base) = clone(&t);
    let common = repo.join(".git");
    let passed = Passed::default();
    let asked = Cell::new(0);
    let offer = |names: &'static [&'static str]| {
        asked.set(0);
        offered(&common, &passed, &|| {
            asked.set(asked.get() + 1);
            names.iter().map(|n| (*n).to_owned()).collect()
        })
    };
    // no tips
    assert_eq!(offer(&["451 T3"]), ["451 T3"]);
    let main = commit(&repo, Some(&base), &[("lib.rs", "assert!(main);\n")]);
    let develop = commit(&repo, Some(&base), &[("lib.rs", "assert!(develop);\n")]);
    tips(&repo, &develop, &main);
    // nothing offered
    assert!(offer(&[]).is_empty());
    assert!(!path(&common).exists());
    // start-base origin: the handout merges no main
    put(&repo, "docs/settings/switches.json", "{}\n");
    assert_eq!(offer(&["451 T3"]), ["451 T3"]);
    assert_eq!(asked.get(), 1);
    assert!(!path(&common).exists());
}
