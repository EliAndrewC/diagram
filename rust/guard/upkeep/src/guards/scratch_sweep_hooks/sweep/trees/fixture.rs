// A test's scratch worktrees: `<clones>/git-clone`, a repository with one commit on `main`, and its worktrees aged by hand.

use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

// Run git in `dir`, its repository held in memory (`l7r_base::testkit::git`); panics where it fails.
pub(crate) fn git(dir: &Path, args: &[&str]) {
    let ran = l7r_base::testkit::git::run(&dir.to_string_lossy(), args);
    assert!(ran.ok(), "{args:?}");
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

// The pipe at `path`, last written at `when`: opened with `O_NONBLOCK`, since opening it to read waits for a writer otherwise.
pub(crate) fn pipe_at(path: &Path, when: SystemTime) {
    // PROCESS: NONE - Linux's own number for the flag
    const O_NONBLOCK: i32 = 0o4000;
    let opened = std::fs::File::options()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(path);
    opened.unwrap().set_modified(when).unwrap();
}

// A pipe at `path`, it and its directory `days` ago.
pub(crate) fn pipe(path: &Path, days: u64) {
    let dir = path.parent().unwrap();
    std::fs::create_dir_all(dir).unwrap();
    let made = Command::new("mkfifo").arg(path).status();
    assert!(made.is_ok_and(|s| s.success()));
    let when = SystemTime::now() - Duration::from_secs(days * 86_400);
    pipe_at(path, when);
    std::fs::File::open(dir)
        .unwrap()
        .set_modified(when)
        .unwrap();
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
