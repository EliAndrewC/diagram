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
}
