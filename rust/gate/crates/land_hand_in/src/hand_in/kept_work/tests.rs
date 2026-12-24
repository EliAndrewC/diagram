// A hand-in's work kept as a commit whatever stops it.

use l7r_base::builder_pool::Base;
use l7r_gate_core::ci::fixtures::{git, put};

use super::super::tests::{holds, pool};
use super::super::{none as clear, run, Asked};
use super::WORK;

const T01: &str = "refs/l7r/hand-in-work/9001-T01";

// A builder's edits after a first refusal would otherwise stand in the tree alone. Each run keeps the tree as it finds it, new
// files too, and the hand-in that ends drops it.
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

// A git that cannot write the commit refuses the hand-in before anything of the tree has moved.
#[test]
fn work_that_cannot_be_kept_is_refused_with_nothing_done() {
    super::super::tests::on_git();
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
