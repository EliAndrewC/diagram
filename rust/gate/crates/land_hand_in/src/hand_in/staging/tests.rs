// The staging is tested on the real git alone, since what `git add -A` stages is what it is held to.

mod e2e;

// Would catch a git that did not run taken for a path staged, or for nothing new.
#[test]
fn a_git_that_refuses_is_said_in_its_words() {
    let nowhere = std::path::Path::new("/nonexistent");
    let paths = vec!["a".to_owned()];
    let said = super::only(nowhere, nowhere, &paths).unwrap_err();
    assert!(said.starts_with("git update-index: fatal: "), "{said}");
    let said = super::new_below(nowhere, &paths).unwrap_err();
    assert!(said.contains("ls-files"), "{said}");
    let said = super::all(nowhere).unwrap_err();
    assert!(said.starts_with("git status --porcelain -z "), "{said}");
}

// Would catch a tree whose changes git could not list taken for one with none.
#[test]
fn a_tree_git_cannot_read_is_the_error() {
    let (_dir, _root, tree) = super::super::tests::pool("staging-none");
    let refuses = super::super::tests::refusing("status --porcelain -z", "fatal: not read");
    super::super::tests::stepping(refuses);
    let why = super::all(&tree).unwrap_err();
    assert!(why.starts_with("git status --porcelain -z "), "{why}");
    assert!(why.contains("fatal: not read"), "{why}");
}
