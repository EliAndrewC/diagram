//! The held-back reading's own failure paths and a delta that removes a feature directory (468 T22: lines no test reached).

use l7r_gate_core::ci::fixtures::{commit, git, put, repo, scratch};

use super::{checked, held, write_at};

#[test]
fn a_write_whose_directory_or_file_cannot_be_made_says_which_path() {
    let dir = scratch("held-write-at");
    put(&dir, "a-file", "x\n");
    // under a file: its directory cannot be made
    let under = dir.join("a-file/specs/x.md");
    let err = write_at(&under, "t\n").unwrap_err();
    let named = err.starts_with(&format!("{}: ", dir.join("a-file/specs").display()));
    assert!(named, "{err}");
    // at a directory: the file cannot be written
    std::fs::create_dir_all(dir.join("specs/9-a/spec.md")).unwrap();
    let at = dir.join("specs/9-a/spec.md");
    let err = write_at(&at, "t\n").unwrap_err();
    let named = err.starts_with(&format!("{}: ", at.display()));
    assert!(named, "{err}");
    write_at(&dir.join("new/deep/f.md"), "t\n").unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.join("new/deep/f.md")).unwrap(),
        "t\n"
    );
}

#[test]
fn a_git_call_that_fails_or_cannot_start_says_so() {
    let failed = l7r_gate_core::spawn::output(std::process::Command::new("git").args([
        "-C",
        "/nonexistent-468-t22",
        "status",
    ]));
    let err = checked(&["status"], failed).unwrap_err();
    assert!(err.starts_with("git status failed: "), "{err}");
    let err = checked(&["status"], Err(std::io::Error::other("no git"))).unwrap_err();
    assert_eq!(err, "git: no git");
}

#[test]
fn a_feature_directory_the_delta_removes_holds_nothing_back() {
    let dir = repo("held-removed");
    commit(&dir, "specs/9-a/spec.md", "# Spec\n");
    let tip = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["rm", "-rq", "specs/9-a"]);
    git(&dir, &["commit", "-qm", "9 removed"]);
    let to = git(&dir, &["rev-parse", "HEAD"]);
    assert_eq!(held(dir.path(), &tip, &to).unwrap(), Vec::new());
    // and a git call that fails is said
    let err = held(dir.path(), "no-such-rev", &to).unwrap_err();
    assert!(err.starts_with("git diff "), "{err}");
}
