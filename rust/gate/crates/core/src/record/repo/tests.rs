//! The repository reads and the Python seam.

use std::path::Path;

use super::{cat_blobs, git, git_show, read_text, read_universal, tree_of, universal, utc_now};
use crate::record::testkit::{record, PAGE};

#[test]
fn git_reads() {
    let root = record("repo-reads");
    assert!(git(&root, &["rev-parse", "HEAD"]).len() > 30);
    assert_eq!(git(&root, &["no-such-command"]), "");
    assert!(git_show(&root, "HEAD", PAGE).is_some());
    assert!(git_show(&root, "HEAD", "none").is_none());
    assert!(git_show(Path::new("/nonexistent/x"), "HEAD", "none").is_none());
    let got = cat_blobs(
        &root,
        &[
            format!("HEAD:{PAGE}"),
            "HEAD:none".to_owned(),
            "HEAD:research/questions/0095-other.html".to_owned(),
        ],
    );
    assert!(got[0].contains("Trade") && got[1].is_empty() && got[2].contains("Other"));
    assert!(cat_blobs(&root, &[]).is_empty());
    assert_eq!(
        cat_blobs(Path::new("/nonexistent/x"), &["HEAD:a".to_owned()]),
        [String::new()]
    );
}

#[test]
fn files_and_the_seam() {
    let root = record("repo-files");
    assert_eq!(universal("a\r\nb\rc"), "a\nb\nc");
    std::fs::write(root.join("crlf.txt"), "a\r\nb").unwrap();
    assert_eq!(read_text(&root.join("crlf.txt")).unwrap(), "a\nb");
    assert!(read_text(&root.join("none")).is_err());
    assert_eq!(read_universal(&root.join("none")).unwrap(), None);
    std::fs::write(root.join("bad.txt"), [0xff, 0xfe]).unwrap();
    assert!(read_universal(&root.join("bad.txt")).is_err());
    assert_eq!(utc_now().len(), 20);
}

#[test]
fn the_mirror_and_the_polled_lock() {
    use super::{flock_within, mirror_of};
    assert_eq!(mirror_of(Path::new("/m/.clones/c")), Path::new("/m"));
    assert_eq!(mirror_of(Path::new("/m/c")), Path::new("/m/c"));
    assert_eq!(mirror_of(Path::new("/")), Path::new("/"));
    let dir = crate::checks::scratch("repo-lock");
    let at = dir.join("deep/x.lock");
    let held = flock_within(&at, 1.0).unwrap().unwrap();
    // a second open file cannot take it: refused after the timeout, a negative one at once
    assert!(flock_within(&at, 0.05).unwrap().is_none());
    assert!(flock_within(&at, -1.0).unwrap().is_none());
    drop(held);
    assert!(flock_within(&at, f64::NAN).unwrap().is_some());
    assert!(flock_within(&dir.join("x.lock/y/z"), 0.0).is_ok());
    std::fs::write(dir.join("file"), "").unwrap();
    assert!(flock_within(&dir.join("file/x.lock"), 0.0).is_err());
    std::fs::create_dir(dir.join("adir")).unwrap();
    assert!(flock_within(&dir.join("adir"), 0.0).is_err());
}

#[test]
fn a_scratch_record_is_its_own_tree() {
    let root = record("repo-tree");
    let tree = tree_of(&root);
    assert_eq!(tree, root.to_path_buf());
}

/// `cmd` run in `dir`, which must succeed.
fn run_in(dir: &Path, cmd: &[&str]) {
    let done = std::process::Command::new(cmd[0])
        .args(&cmd[1..])
        .current_dir(dir)
        .output()
        .unwrap();
    let (ok, err) = (done.status.success(), String::from_utf8_lossy(&done.stderr));
    assert!(ok, "{err}");
}

#[test]
fn the_mirror_is_the_resolver_s_main_checkout_in_both_layouts() {
    use super::mirror_of;
    let dir = crate::checks::scratch("repo-mirror");
    let checkout = dir.join("diagram");
    std::fs::create_dir_all(&checkout).unwrap();
    run_in(&checkout, &["git", "init", "-q"]);
    run_in(
        &checkout,
        &[
            "git",
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "c",
        ],
    );
    let checkout = std::fs::canonicalize(&checkout).unwrap();
    // the develop branch layout: a tree under `.worktrees`, its `.git` a file - the mirror is the checkout, not the tree
    run_in(
        &checkout,
        &["git", "worktree", "add", "-q", "--detach", ".worktrees/b1"],
    );
    let tree = checkout.join(".worktrees/b1");
    assert!(tree.join(".git").is_file());
    assert_eq!(mirror_of(&tree), checkout);
    assert_eq!(mirror_of(&tree.join("research")), checkout);
    // today's: the checkout itself, a session clone and the clone's pool tree beside it (its `.git` a file too)
    assert_eq!(mirror_of(&checkout), checkout);
    run_in(&checkout, &["git", "clone", "-q", ".", ".clones/s"]);
    let clone = checkout.join(".clones/s");
    assert_eq!(mirror_of(&clone), checkout);
    run_in(
        &clone,
        &["git", "worktree", "add", "-q", "--detach", "../s-b1"],
    );
    assert_eq!(mirror_of(&checkout.join(".clones/s-b1")), checkout);
}
