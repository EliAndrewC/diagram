// The commit a builder's delta is read from (`start.rs`): a held tree's own start, else develop's merge base, over a scratch repository.
// Its readers are `make builder-checks`, `test --reaching` and `test --dependents`, which is asked by hand (`dependents::base_of`).

use std::path::Path;
use std::process::Command;

use super::super::dependents::base_of;
use super::super::start::{of, run};

fn git(root: &Path, words: &[&str]) -> String {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(words)
        .output()
        .unwrap();
    assert!(done.status.success(), "git {words:?}");
    String::from_utf8(done.stdout).unwrap().trim().to_owned()
}

// A repository with one commit on `main`, the scratch directory kept alive by the returned guard.
fn repo(name: &str) -> (l7r_base::tempdir::TempDir, std::path::PathBuf) {
    let dir = l7r_base::tempdir::TempDir::new(name);
    let root = std::fs::canonicalize(dir.path()).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    std::fs::write(root.join("lib.rs"), "fn f() {}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "first"]);
    (dir, root)
}

#[test]
fn a_held_tree_s_delta_is_read_from_its_own_start_not_develop_s_merge_base() {
    // a tree taken on staging's tip past develop: read against develop's merge base, its own small change would name every file staged
    // since
    let (_dir, root) = repo("490-t43-start");
    let develop = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["branch", "develop"]);
    std::fs::write(root.join("other.rs"), "fn g() {}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "another task's staged work"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    // no start recorded: develop's merge base, the other task's commit read as the tree's own
    assert_eq!(of(&root), Some(develop.clone()));
    assert_eq!(base_of(&root), develop);
    assert_eq!(run(&root, &[]).stdout, format!("{develop}\n"));
    let pool = serde_json::json!({"trees": [{"tree": root, "tasks": ["T43"], "start": "staging", "base": head}]});
    let file = root.join(".git").join(l7r_base::builder_pool::FILE);
    std::fs::write(file, pool.to_string()).unwrap();
    assert_eq!(of(&root), Some(head.clone()));
    assert_eq!(base_of(&root), head);
    let reply = run(&root, &[]);
    assert_eq!((reply.stdout, reply.code), (format!("{head}\n"), 0));
}

#[test]
fn with_neither_a_start_nor_develop_there_is_no_base() {
    let (_dir, root) = repo("490-t43-none");
    assert_eq!(of(&root), None);
    assert_eq!(base_of(&root), "HEAD");
    assert_eq!(run(&root, &[]).stdout, "\n");
}

#[test]
fn a_word_after_the_step_is_a_usage_error() {
    let reply = crate::rustc::cli(&["base".to_owned(), "--base".to_owned()]);
    assert_eq!(reply.code, 2);
    assert!(
        reply.stderr.contains("usage: l7r-gate rust base"),
        "{}",
        reply.stderr
    );
}
