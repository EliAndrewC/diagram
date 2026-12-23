// What a moved file's copy may differ by: its paths, and nothing else. The kept deletions end to end are in
// `rust/gate/crates/land_carry/src/carry/tests/held.rs`.

use super::{kept, moved_from, repathed};
use l7r_gate_core::ci::fixtures::git;
use l7r_gate_land_base::testkit::repo;

#[test]
fn a_text_whose_paths_alone_changed_is_repathed() {
    for (old, new) in [
        ("", ""),
        ("fn a() {}\n", "fn a() {}\n"),
        // what splitting a crate does to a file: a crate's own path becomes the new crate's
        (
            "    if crate::builder_brief::mechanism(line, known).is_some() {\n",
            "    if l7r_lane::builder_brief::mechanism(line, known).is_some() {\n",
        ),
        (
            "a constant of rust/guard/shared/src/builder_pool.rs\\n",
            "a constant of rust/guard/shared/queue/src/sched_pass.rs\\n",
        ),
        (
            "share its crate (rust/guard/shared); T3",
            "share its crate (rust/guard/shared/queue); T3",
        ),
        ("in rust/a/src.", "in rust/b/a/src."),
    ] {
        assert!(repathed(old, new), "{old:?} to {new:?}");
    }
}

#[test]
fn a_text_changed_in_anything_else_is_not() {
    for (old, new) in [
        ("f(line)", "f(line) || true"),
        ("f(1)", "f(2)"),
        // another item, another type's constant, a path no more
        ("crate::a::one()", "l7r_lane::a::two()"),
        ("u32::MAX", "u64::MAX"),
        ("crate::a::one()", "one()"),
        // another tree, another kind of file, a division
        ("docs/a.md", "specs/a.md"),
        ("rust/a/b.rs", "rust/a/b.md"),
        ("1/2", "1/3"),
        // spaces and line breaks are the text's own
        ("\"a b\"", "\"a  b\""),
        // bytes that are no text, read alike whatever they were
        ("crate::a::b \u{FFFD}", "l7r_lane::a::b \u{FFFD}"),
    ] {
        assert!(!repathed(old, new), "{old:?} to {new:?}");
    }
}

#[test]
fn a_commit_with_no_parent_moved_nothing() {
    let (_dir, root) = repo("carry-deleted-root");
    let sha = git(&root, &["rev-parse", "HEAD"]);
    let from = moved_from(&root, &format!("{sha}^"), &sha, "rust/lib.rs");
    assert_eq!(from, Ok(None));
}

// A file the base still holds was deleted by no base: its absence from the tree is the resolution's own.
#[test]
fn a_file_the_base_still_holds_is_no_kept_deletion() {
    let (_dir, root) = repo("carry-deleted-standing");
    let sha = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(kept(&root, &sha, &sha, "rust/lib.rs"), Ok(false));
}
