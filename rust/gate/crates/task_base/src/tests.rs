// The base's helpers, tested.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put, scratch};

#[test]
fn the_crate_s_helpers_read_as_python_reads() {
    let dir = scratch("task-helpers");
    put(&dir, "a.txt", "one\r\ntwo\rthree\n");
    assert_eq!(
        crate::read_strict(&dir.join("a.txt")).unwrap(),
        "one\ntwo\nthree\n"
    );
    std::fs::write(dir.join("b.txt"), [0xff]).unwrap();
    assert!(crate::read_strict(&dir.join("b.txt"))
        .unwrap_err()
        .starts_with("UnicodeDecodeError"));
    assert!(crate::read_strict(&dir.join("none")).is_err());
    // outside a repository: no common directory, and the top level is `.`
    assert_eq!(crate::common_text(&dir), Ok(String::new()));
    assert_eq!(crate::toplevel_or_dot(&dir), Ok(PathBuf::from(".")));
    // ...and a directory gone is no repository, as git says it (463 T96)
    assert_eq!(
        crate::common_text(Path::new("/nonexistent-dir")),
        Ok(String::new())
    );
    assert_eq!(
        crate::git(Path::new("/nonexistent-dir"), &["status"]).0,
        Some(128)
    );
    assert_eq!(crate::utc_text(0), "1970-01-01T00:00:00Z");
    assert!(crate::now_secs() > 0);
    assert!(crate::write_file(&dir.join("no/such/dir/x"), b"x").is_err());
    assert!(crate::write_file(&dir.join("x"), b"x").is_ok());
    let r = crate::raised("tick", "out\n".to_owned(), "err\n", "why");
    assert_eq!((r.code, r.stdout.as_str()), (1, "out\n"));
    assert_eq!(
        r.stderr,
        "err\nTraceback (most recent call last):\n  l7r-gate tick\nwhy\n"
    );
}

// 463 T96: a git that FAILED - here a repository whose config git cannot read (exit 128, "bad config line") - is no answer: never
// the "" or "." a relative path is built from. Only git's own "not a git repository" (or a directory gone) is no repository.
#[test]
fn a_git_that_fails_is_an_error_never_an_empty_or_dot_path() {
    let dir = scratch("task-git-fails");
    git(&dir, &["init", "-q"]);
    std::fs::write(dir.join(".git/config"), "[[[bad\n").unwrap();
    let common = format!("{:?}", crate::common_text(&dir));
    let top = format!("{:?}", crate::toplevel_or_dot(&dir));
    let at = dir.display().to_string();
    for said in [&common, &top] {
        let words = said.starts_with("Err(")
            && said.contains(&at)
            && said.contains("exit 128")
            && said.contains("bad config");
        assert!(words, "{said}");
    }
}

// The start no test can fail, and a signal's exit, in their words (lane-74's fix-up r118).
#[test]
fn a_start_that_failed_and_a_signal_s_exit_are_said() {
    let failed: std::io::Result<std::process::Output> = Err(std::io::Error::other("no git"));
    let said = crate::unstarted(failed, "git did not start: ").unwrap_err();
    assert_eq!(said, "git did not start: no git");
    assert_eq!(crate::exit_words(None), "by a signal");
    assert_eq!(crate::exit_words(Some(3)), "3");
}

// A feature is found in either layout through the one lookup, by number or name, in the tree or at a revision; twice or nowhere is
// said as the lookup says it (498 T04).
#[test]
fn a_feature_is_found_in_either_layout() {
    let dir = crate::testkit::repo("feature-at");
    let root = dir.join("repo");
    put(
        &root,
        "specs/open/features/9002-n/spec.md",
        crate::testkit::SPEC,
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "moved"]);
    let moved = root.join("specs/open/features/9002-n");
    assert_eq!(crate::feature_at(&root, "9002"), Ok(moved.clone()));
    assert_eq!(
        crate::feature_at(&root, "9001"),
        Ok(root.join("specs/9001-x"))
    );
    assert_eq!(crate::place::spec_dir(&root, "9002"), Some(moved.clone()));
    assert_eq!(crate::place::spec_dir(&root, "9002-n"), Some(moved));
    assert_eq!(
        crate::feature_path_at(&root, "HEAD", "9002").as_deref(),
        Some("specs/open/features/9002-n")
    );
    assert_eq!(crate::feature_path_at(&root, "HEAD", "9003"), None);
    assert!(crate::feature_at(&root, "9003")
        .unwrap_err()
        .contains("no feature 9003"));
    put(
        &root,
        "specs/closed/features/9002-m/spec.md",
        crate::testkit::SPEC,
    );
    let twice = crate::feature_at(&root, "9002").unwrap_err();
    assert!(twice.contains("found twice"), "{twice}");
}

// Catches a repository's top level read as `.`: inside a repository it is git's answer; and a task pattern built for searching.
#[test]
fn inside_a_repository_its_top_level_is_git_s_answer() {
    let dir = scratch("task-toplevel");
    git(&dir, &["init", "-q"]);
    let top = crate::toplevel_or_dot(&dir).unwrap();
    assert_eq!(top.canonicalize().unwrap(), dir.canonicalize().unwrap());
    assert!(crate::re(r"\bT\d+\b").is_match("- [ ] T05 x").unwrap());
}

mod pieces;
