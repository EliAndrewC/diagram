// A hand-in's work kept as a commit whatever stops it.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_text::builder_pool::Base;

use super::super::tests::{holds, pool};
use super::super::{none as clear, run, Asked};
use super::{snapshot_by, snapshot_of, WORK};

const T01: &str = "refs/l7r/hand-in-work/9001-T01";

// A builder's edits after a first refusal would otherwise stand in the tree alone. Each run keeps the tree as it finds it, new
// files too, and the hand-in that ends drops it.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.hand_in_work_kept.
#[test]
fn a_refused_hand_in_s_work_is_a_commit_with_the_last_edits_and_a_landed_one_s_is_dropped() {
    let (_dir, root, tree) = pool("hand-in-work");
    let refuse = |_: &Asked| vec!["not yet".to_owned()];
    let hand = |first: &dyn Fn(&Asked) -> Vec<String>| {
        let args = ["T01".to_owned(), "9001".to_owned()];
        run(
            &args,
            &tree,
            ("9001 T01: the work", "", ""),
            &Ok(Base::Clone),
            first,
        )
    };
    put(&tree, "rust/new.rs", "fn one() {}\n");
    let said = hand(&refuse);
    assert_eq!(said.code, 2, "{}", said.stdout);
    let kept = git(&root, &["rev-parse", "--short=10", T01]);
    let line = format!("is kept whole, a commit: {T01} {kept}\n");
    assert!(said.stderr.ends_with(&line), "{}", said.stderr);
    put(&tree, "rust/new.rs", "fn two() {}\n");
    assert_eq!(hand(&refuse).code, 2);
    assert_eq!(
        git(&root, &["show", &format!("{T01}:rust/new.rs")]),
        "fn two() {}"
    );
    assert_eq!(hand(&clear).code, 0);
    assert!(!holds(&root, WORK));
}

// The work at a few paths alone is the tree git writes of the whole work, where nothing else changed: an edit, a file gone and a new one. A path git refuses to add is answered by the whole.
#[test]
fn the_work_written_from_its_paths_alone_is_the_whole_works_tree() {
    let (dir, _root, tree) = pool("hand-in-snapshot");
    put(&tree, "rust/a/one.rs", "fn one() {}\n");
    put(&tree, "rust/a/gone.rs", "fn gone() {}\n");
    put(&tree, "rust/b.rs", "fn b() {}\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "base"]);
    let from = git(&tree, &["rev-parse", "HEAD"]);
    put(&tree, "rust/a/one.rs", "fn two() {}\n");
    put(&tree, "rust/a/new.rs", "fn new() {}\n");
    std::fs::remove_file(tree.join("rust/a/gone.rs")).unwrap();
    let index = dir.join("index");
    let whole = snapshot_by(&tree, &index).unwrap();
    let of = |paths: &[&str]| {
        let paths: Vec<String> = paths.iter().map(|p| (*p).to_owned()).collect();
        snapshot_of(&tree, &index, &from, &paths).unwrap()
    };
    let changed = ["rust/a/one.rs", "rust/a/gone.rs", "rust/a/new.rs"];
    assert_eq!(of(&changed), whole);
    // one neither side ever held is no change
    assert_eq!(of(&[&changed[..], &["rust/none.rs"]].concat()), whole);
    // and one git refuses, a directory by its name, is answered by the whole
    assert_eq!(of(&["rust/a"]), whole);
    assert_ne!(of(&["rust/a/one.rs"]), whole);
    assert!(!index.exists());
}

// A git that cannot write the commit refuses the hand-in before anything of the tree has moved.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.hand_in_work_kept.
#[test]
fn work_that_cannot_be_kept_is_refused_with_nothing_done() {
    let (_dir, _root, tree) = pool("hand-in-work-unkept");
    // a repository inside the tree with no commit, which git cannot add
    put(&tree, "rust/new.rs", "fn one() {}\n");
    git(&tree, &["init", "-q", "rust/inner"]);
    let args = ["T01".to_owned(), "9001".to_owned()];
    let said = run(
        &args,
        &tree,
        ("9001 T01: the work", "", ""),
        &Ok(Base::Clone),
        &clear,
    );
    assert_eq!(said.code, 2);
    assert!(said.stderr.starts_with("hand-in: refused - nothing done, the work not yet kept as a commit: git add -A failed in "), "{}", said.stderr);
    assert!(git(&tree, &["status", "--porcelain"]).contains("rust/new.rs"));
}
