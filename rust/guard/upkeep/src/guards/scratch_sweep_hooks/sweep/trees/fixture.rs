// A test's scratch worktrees: `<clones>/git-clone`, a repository with one commit on `main`, and its worktrees aged by hand.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

// Run git in `dir`; panics where it fails.
pub(crate) fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    assert_eq!(ok.status.code(), Some(0), "{args:?}");
}

// Set every entry under `path` (and `path`) `days` ago.
pub(crate) fn age(path: &Path, days: u64) {
    let when = SystemTime::now() - Duration::from_secs(days * 86_400);
    let mut stack = vec![path.to_path_buf()];
    while let Some(p) = stack.pop() {
        if p.is_dir() {
            stack.extend(std::fs::read_dir(&p).unwrap().flatten().map(|e| e.path()));
        }
        std::fs::File::open(&p).unwrap().set_modified(when).unwrap();
    }
}

// A pipe at `path`, it and its directory `days` ago: set by `touch`, since opening a pipe to set it waits for a writer.
pub(crate) fn pipe(path: &Path, days: u64) {
    let dir = path.parent().unwrap();
    std::fs::create_dir_all(dir).unwrap();
    let made = Command::new("mkfifo").arg(path).status();
    assert!(made.is_ok_and(|s| s.success()));
    let aged = Command::new("touch")
        .args(["-d", &format!("{days} days ago")])
        .args([path, dir])
        .status();
    assert!(aged.is_ok_and(|s| s.success()));
}

// A detached worktree on `main` of `<clones>/git-clone` (a repository with one commit, made on the first call) at `tree`.
pub(crate) fn worktree(clones: &Path, tree: &Path) -> PathBuf {
    worktree_of(&clones.join("git-clone"), tree)
}

// A detached worktree on `main` of the repository at `clone` (one commit, made on the first call) at `tree`: for the mirror's own
// worktrees, the develop branch layout having one repository.
pub(crate) fn worktree_of(clone: &Path, tree: &Path) -> PathBuf {
    let clone = clone.to_path_buf();
    if !clone.join(".git").exists() {
        std::fs::create_dir_all(&clone).unwrap();
        git(&clone, &["init", "-q", "-b", "main"]);
        std::fs::write(clone.join("f"), "x").unwrap();
        git(&clone, &["add", "f"]);
        git(&clone, &["commit", "-qm", "one"]);
    }
    git(
        &clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            tree.to_str().unwrap(),
            "main",
        ],
    );
    tree.to_path_buf()
}

// A clean worktree at `tree`, it and the clone's worktree records idle `days`.
pub(crate) fn clean(clones: &Path, tree: &Path, days: u64) -> PathBuf {
    worktree(clones, tree);
    age(tree, days);
    age(&clones.join("git-clone/.git/worktrees"), days);
    tree.to_path_buf()
}
