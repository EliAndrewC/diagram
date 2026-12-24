// Which commits `origin/main` holds, asked at once: the answer `merge-base --is-ancestor` gives each, a missing or non-commit
// object and a missing main holding none.

use std::path::Path;
use std::process::Command;

use super::contained;
use l7r_base::tempdir::TempDir;

mod e2e;

const MAIN: &str = "refs/remotes/origin/main";

// `git -C <repo> <args>`'s trimmed stdout, a repository made here held in memory (`testkit::git`).
fn git(repo: &Path, args: &[&str]) -> String {
    if args.first() == Some(&"init") {
        assert!(l7r_base::testkit::git::run(&repo.to_string_lossy(), args).ok());
        return String::new();
    }
    let out = l7r_base::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn commit(repo: &Path, subject: &str) -> String {
    git(repo, &["commit", "-q", "--allow-empty", "-m", subject]);
    git(repo, &["rev-parse", "HEAD"])
}

// Nothing asked spawns nothing; a repository with no main, or none at all, holds nothing.
#[test]
fn nothing_asked_no_main_or_no_repository_holds_nothing() {
    let t = TempDir::new("ancestry-none");
    let before = l7r_base::spawn::SPAWNED.with(std::cell::Cell::get);
    assert!(contained(t.path(), [], MAIN).is_empty());
    assert_eq!(l7r_base::spawn::SPAWNED.with(std::cell::Cell::get), before);
    assert!(contained(&t.path().join("gone"), ["HEAD"], MAIN).is_empty());
    git(t.path(), &["init", "-q"]);
    let a = commit(t.path(), "a");
    assert!(contained(t.path(), [a.as_str()], MAIN).is_empty());
    assert!(contained(t.path(), ["nonsense"], MAIN).is_empty());
}
