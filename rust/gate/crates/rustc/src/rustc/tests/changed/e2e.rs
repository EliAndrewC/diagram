// The changed crates picked on real `git` (491 D4). No description stands in for it: the subject is git's own merge base and its list of
// what differs from it, committed, edited and untracked, which the pick is made of.

use super::*;

// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn the_crates_run_are_those_git_says_changed_since_the_merge_base() {
    let (root, ..) = two_crates();
    git(&root, &["init", "-q"]);
    let world = marked(&root, built_in(&root, "real"));
    let run = || {
        let from = calls(&world).len();
        let done = answer(&world, "test", &[], false);
        assert_eq!(done.code, 0, "{}", done.stderr);
        ran(&world, from)
    };
    assert_eq!(run(), Vec::<String>::new());
    std::fs::write(root.join("rust/a/src/lib.rs"), "pub fn moved() {}\n").unwrap();
    git(&root, &["commit", "-qam", "a moved"]);
    assert_eq!(run(), ["a"]);
    // untracked, in the crate built on it: the first one's green is kept
    // a program of its own, which no `mod` line has to name
    std::fs::create_dir_all(root.join("rust/b/src/bin")).unwrap();
    std::fs::write(root.join("rust/b/src/bin/new.rs"), "fn main() {}\n").unwrap();
    assert_eq!(run(), ["b"]);
}
