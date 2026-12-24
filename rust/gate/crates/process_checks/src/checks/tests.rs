// The shared test helpers: a scratch repository, a file put in it, a commit and its origin/main.

use std::path::Path;
use std::process::{Command, Output};
use std::rc::Rc;

use l7r_base::tempdir::TempDir;

// `git -C <dir> <args>`, answered from memory in a repository of [`held`] and by the real git in one of [`repo`].
pub(super) fn asked(dir: &Path, args: &[&str]) -> Output {
    l7r_base::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).unwrap()
}

// [`asked`], its output where it exits 0, as a fixture's own command must.
pub(super) fn git(dir: &Path, args: &[&str]) -> String {
    let out = asked(dir, args);
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

pub(super) fn repo(tag: &str) -> TempDir {
    let dir = l7r_gate_core::checks::scratch(tag);
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.email", "t@t"],
        &["config", "user.name", "t"],
    ] {
        git(&dir, args);
    }
    dir
}

// The day a check run in a repository of [`held`] is told it is.
const TODAY: &str = "2026-12-24";

// [`repo`], its commits, refs and index held in memory (`l7r_held_git`) and its files on disk: every `git` this thread starts through
// `l7r_base::spawn` from here on is answered from values, with no process. A directory this thread holds no repository for is the
// real git's. `date +%F` is answered [`TODAY`], so a run of the check starts no process for the day.
pub(super) fn held(tag: &str) -> TempDir {
    l7r_base::spawn::answering(Some(Rc::new(|cmd: &Command, input: &str| {
        let day = cmd.get_program() == "date" && cmd.get_args().eq(["+%F"]);
        if day {
            return Some(Output {
                status: std::process::ExitStatus::default(),
                stdout: format!("{TODAY}\n").into_bytes(),
                stderr: Vec::new(),
            });
        }
        l7r_held_git::output(cmd, input)
    })));
    let dir = l7r_gate_core::checks::scratch(tag);
    let at = dir.path().to_string_lossy().into_owned();
    l7r_held_git::run(&at, &["init", "-q", "-b", "main"]);
    dir
}

pub(super) fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

pub(super) fn commit(dir: &Path) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "c"]);
}

pub(super) fn based(dir: &Path) {
    git(dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
}
