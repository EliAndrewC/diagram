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

// The tree read once stands for it, and what the lists' writer wrote after is in the next reading, alone looked at. Would catch a first
// pass told of a tree without the lists just written, and a reading that takes the work's own later edits for them.
#[test]
fn a_tree_read_again_holds_what_was_named_as_written_and_no_other_edit() {
    let (_dir, _root, tree) = super::super::tests::pool("staging-read");
    let git = |args: &[&str]| karo_gate_core::ci::fixtures::git(&tree, args);
    let put = |path, text| karo_gate_core::ci::fixtures::put(&tree, path, text);
    put("docs/work.md", "the work\n");
    let read = super::read(&tree).unwrap();
    assert_eq!(git(&["show", &format!("{read}:docs/work.md")]), "the work");
    let again = |ruled: &[String]| super::super::generated::read_again(&tree, ruled);
    assert_eq!(again(&[]).unwrap(), read);
    put("docs/list.json", "[]\n");
    put("docs/work.md", "edited\n");
    let now = again(&["docs/list.json (regenerated)".to_owned()]).unwrap();
    let names = git(&["diff", "--name-only", &read, &now]);
    assert_eq!(names, "docs/list.json");
    // read so, the tree is asked of git's store: the edit made since is not seen
    let seen = || karo_base::untracked::moved(&tree);
    assert_eq!(seen(), ["docs/work.md"]);
    assert!(super::super::by_reading(&tree, Some(&now), seen).is_empty());
    assert_eq!(
        super::super::by_reading(&tree, None, seen),
        ["docs/work.md"]
    );
}
