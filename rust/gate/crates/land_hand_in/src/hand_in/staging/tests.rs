// The staging is tested on the real git alone, since what `git add -A` stages is what it is held to.

mod e2e;

// Past what one command line names, the caller stages the whole instead.
#[test]
fn more_paths_than_one_command_names_are_refused_before_git_is_asked() {
    let paths = vec!["a".to_owned(); super::PATHS + 1];
    let nowhere = std::path::Path::new("/nonexistent");
    let said = super::only(nowhere, nowhere, &paths).unwrap_err();
    assert_eq!(said, "1001 paths to name in one command");
}
