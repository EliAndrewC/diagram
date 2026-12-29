use std::rc::Rc;

use karo_gate_core::ci::fixtures::{git, put};

use super::{sizes, Files};

// Catches a size given to the wrong path, and a directory's neighbor taken for a file under it.
#[test]
fn what_a_commit_holds_is_asked_once_for_many_paths() {
    let (_dir, root) = crate::held::repo("filing-objects");
    put(&root, "a/b.md", "four");
    put(&root, "a/b.md2", "x");
    put(&root, "a-c/d.md", "d");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "files"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let got = sizes(&root, &head, &["a/b.md2", "a/none.md", "a/b.md"]).unwrap();
    assert_eq!(got, [Some(1), None, Some(4)]);
    assert_eq!(sizes(&root, &head, &[]).unwrap(), []);
    let files = Files::of(&root, &head).unwrap();
    assert!(files.holds("a") && files.holds("a/b.md") && files.has("a/b.md"));
    assert!(!files.holds("a/b") && !files.has("a") && !files.holds("a/b.md/c"));
    let under: Vec<String> = files.under("a").collect();
    assert_eq!(under, ["a/b.md", "a/b.md2"]);
}

// Catches a commit's whole tree listed again by each check that asks it, and a name that moves answered from what it named before.
#[test]
fn a_commit_is_listed_once_and_a_name_each_time() {
    let (_dir, root) = crate::held::repo("filing-objects-kept");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let first = Files::of(&root, &head).unwrap();
    assert!(Rc::ptr_eq(&first.0, &Files::of(&root, &head).unwrap().0));
    assert!(!Files::of(&root, "HEAD").unwrap().has("new.md"));
    put(&root, "new.md", "n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "new"]);
    assert!(Files::of(&root, "HEAD").unwrap().has("new.md"));
    assert!(!Files::of(&root, &head).unwrap().has("new.md"));
}

// Catches a git that failed read as paths that are not there, which would leave a file past the bar where it stands.
#[test]
fn a_git_that_answers_nothing_is_an_error() {
    let none = std::env::temp_dir().join("filing-objects-no-such-directory");
    let why = sizes(&none, "HEAD", &["a"]).unwrap_err();
    assert!(why.contains("0 of 1 paths"), "{why}");
}
