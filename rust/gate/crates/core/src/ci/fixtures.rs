// What the gate crates' tests share to make a repository: git itself, a file put or committed, a scratch directory, and a
// repository with an `origin/main`.

use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

pub mod kept;

use kept::Kept;

// # Panics
//
// Where the fixture cannot be made, which fails the test that asked for it.
#[expect(
    clippy::must_use_candidate,
    reason = "a fixture runs git for what it does; most callers drop what it printed"
)]
pub fn git(dir: &Path, args: &[&str]) -> String {
    // a start that failed for a passing reason (EFAULT under load) is made again
    let done = crate::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).unwrap();
    assert!(done.status.success(), "git {args:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

// `git -C dir <args>`, its author and committer fixed and both dates `when`: for a report that reads a commit's time.
//
// # Panics
//
// Where git fails, its arguments named.
#[expect(
    clippy::must_use_candidate,
    reason = "a fixture runs git for what it does; most callers drop what it printed"
)]
pub fn git_at(dir: &Path, when: &str, args: &[&str]) -> String {
    let mut run = Command::new("git");
    run.arg("-C")
        .arg(dir)
        .args(["-c", "user.name=a", "-c", "user.email=a@b"])
        .args(args)
        .env("GIT_AUTHOR_DATE", when)
        .env("GIT_COMMITTER_DATE", when);
    let done = crate::spawn::output(&mut run).unwrap();
    assert!(done.status.success(), "{args:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

// # Panics
//
// Where the fixture cannot be made, which fails the test that asked for it.
pub fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// The settings folder moved whole to its new name, a link left at the old one (F503 FR-027), nothing committed.
//
// # Panics
//
// Where the folder cannot be moved.
pub fn settings_moved(dir: &Path) {
    use l7r_text::settings_dir::{NEW, OLD};
    std::fs::create_dir_all(dir.join(OLD)).unwrap();
    std::fs::rename(dir.join(OLD), dir.join(NEW)).unwrap();
    std::os::unix::fs::symlink(format!("../{NEW}"), dir.join(OLD)).unwrap();
}

pub fn commit(dir: &Path, rel: &str, text: &str) {
    put(dir, rel, text);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "c"]);
}

// A scratch directory of the test, removed when it is dropped.
pub fn scratch(tag: &str) -> l7r_os::tempdir::TempDir {
    l7r_os::tempdir::TempDir::new(&format!("gate-ci-{tag}"))
}

// `dir` made a repository of `main` with an identity, by git. `maintenance.auto` is off because each commit would start a process
// for it.
fn init(dir: &Path) {
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["config", "user.email", "t@t"]);
    git(dir, &["config", "user.name", "t"]);
    git(dir, &["config", "maintenance.auto", "false"]);
}

// A repository, with `origin/main` at its first commit, and one engine file. Git makes it once in a process; each call writes that one
// again and starts no git.
pub fn repo(tag: &str) -> l7r_os::tempdir::TempDir {
    static REPO: LazyLock<Kept> = LazyLock::new(|| {
        Kept::of("kept-repo", |dir| {
            init(dir);
            commit(dir, "l7r/diagram/m.py", "x = 1\n");
            git(dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        })
    });
    let dir = scratch(tag);
    REPO.write(&dir);
    dir
}

// `dir` made a repository held in memory by `git init -q <more>`, its files on disk: from here on each `git` this thread starts through
// [`crate::spawn`] is answered from values, with no process, a repository made after it too.
//
// # Panics
//
// Where the repository cannot be made.
pub fn held(dir: &Path, more: &[&str]) {
    let words = [&["init", "-q"], more].concat();
    l7r_os::testkit::git::run(&dir.to_string_lossy(), &words);
}

// A scratch directory in no repository, for a test whose code asks git about one: each question is answered from values, as [`held`]'s are,
// that there is none here.
pub fn no_repo(tag: &str) -> l7r_os::tempdir::TempDir {
    let dir = scratch(tag);
    held(&dir.join(".held"), &[]);
    dir
}

// [`repo`], held in memory ([`l7r_os::testkit::git`]): no process is started for it, nor for what is asked of it through
// [`crate::spawn`].
pub fn held_repo(tag: &str) -> l7r_os::tempdir::TempDir {
    let dir = scratch(tag);
    held(&dir, &["-b", "main"]);
    based(&dir);
    dir
}

fn based(dir: &Path) {
    git(dir, &["config", "user.email", "t@t"]);
    git(dir, &["config", "user.name", "t"]);
    commit(dir, "l7r/diagram/m.py", "x = 1\n");
    git(dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
}
