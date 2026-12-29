// The files a stash brings, over a real repository.

use std::path::Path;

use karo_os::tempdir::TempDir;
use karo_tree_walk::tree::written::git_writes;

use super::stash;

fn git(dir: &Path, args: &[&str]) {
    let mut git = std::process::Command::new("git");
    git.args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE");
    let done = karo_os::spawn::output(&mut git).unwrap();
    assert!(done.status.success(), "{args:?}: {done:?}");
}

// Catches a file that a stash held untracked left out, a stash's number read as it stood before the command moved it, and the command's
// own stash taken for one that stood.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn a_stash_brings_the_files_it_holds() {
    let dir = TempDir::new("brought-stash");
    let d = dir.path();
    let top = d.to_string_lossy().into_owned();
    // what the last stash write of `cmd` brings, a space between
    let brings = |cmd: &str| {
        let writes = git_writes(cmd, &top, "");
        stash(writes.last().unwrap(), &top).map(|f| f.join(" "))
    };
    let some = |files: &str| Some(files.to_owned());
    git(d, &["init", "-q", "-b", "main"]);
    std::fs::write(d.join("a"), "one\n").unwrap();
    git(d, &["add", "-A"]);
    git(d, &["commit", "-qm", "x"]);
    assert_eq!(brings("git stash pop"), None);
    assert_eq!(brings("git stash; git stash pop"), some(""));
    std::fs::write(d.join("new"), "two\n").unwrap();
    git(d, &["stash", "-q", "-u"]);
    std::fs::write(d.join("a"), "two\n").unwrap();
    git(d, &["stash", "-q"]);
    for (cmd, files) in [
        ("git stash pop", some("a")),
        ("git stash apply stash@{1}", some("new")),
        ("git stash apply $SHA", None),
        ("git stash; git stash pop", some("a")),
        ("git stash; git stash pop 1", some("a new")),
        ("git stash drop; git stash pop", some("a new")),
        ("git stash; git stash apply $SHA", None),
    ] {
        assert_eq!(brings(cmd), files, "{cmd}");
    }
}
