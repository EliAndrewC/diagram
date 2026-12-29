use std::rc::Rc;

use super::cites;
use crate::claims::tests::fixture;
use l7r_gate_core::ci::fixtures::{commit_all, put};

// Catches the claims read again for a commit that differs under `specs/` alone, and those of another commit's code or pages kept.
#[test]
fn claims_are_kept_across_commits_that_differ_under_specs_alone() {
    let root = fixture("impl-check-kept");
    commit_all(&root, "all of it");
    let one = cites(&root).unwrap();
    put(&root, "specs/open/features/500-x/spec.md", "# x\n");
    commit_all(&root, "a spec");
    assert!(Rc::ptr_eq(&one, &cites(&root).unwrap()));
    put(&root, "docs/new.md", "n\n");
    commit_all(&root, "a document");
    let two = cites(&root).unwrap();
    assert!(!Rc::ptr_eq(&one, &two));
    assert!(Rc::ptr_eq(&two, &cites(&root).unwrap()));
    // a landing reads the index's history too, so nothing is kept for it
    l7r_gate_core::build::with(None, true, || {
        assert!(!Rc::ptr_eq(&two, &cites(&root).unwrap()));
    });
}
