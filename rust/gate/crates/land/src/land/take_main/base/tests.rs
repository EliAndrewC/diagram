//! A builder's own base (feature 461 T134, plan D18) on a scratch repository: held where `develop` holds main, merged by the taking's
//! rules where it does not - no branch moved - and a conflict aborted with nothing filed.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::lane_log::write;
use l7r_shared::tempdir::TempDir;

use super::super::super::branches::DEVELOP;
use super::super::super::unfinished::tests::{repo, TASKS};
use super::{cli, merge_main, Based};

const MAIN_REF: &str = "refs/remotes/origin/main";
const TASKS_MD: &str = "specs/451-x/tasks.md";

/// The clone (`origin/main` and `develop` at its HEAD) and a tool-owned tree detached beside it.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root) = repo(tag);
    git(&root, &["commit", "-q", "--allow-empty", "-m", "the world"]);
    git(&root, &["update-ref", MAIN_REF, "HEAD"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let tree = dir.join("tool");
    git(
        &root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    (dir, root, tree)
}

/// A commit of `files` in `tree` on what it stands at, `to` moved to it: its sha.
fn commit_to(tree: &Path, at: &str, files: &[(&str, &str)], to: &str) -> String {
    git(tree, &["checkout", "-q", "--detach", at]);
    for (rel, text) in files {
        put(tree, rel, text);
    }
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", "a commit"]);
    git(tree, &["update-ref", to, "HEAD"]);
    git(tree, &["rev-parse", "HEAD"])
}

fn with_line(line: &str) -> String {
    TASKS.replace(
        "tooling only\n",
        &format!("tooling only\n- none: {line} - tooling only\n"),
    )
}

#[test]
fn a_develop_that_holds_main_is_the_base_itself_and_nothing_is_made() {
    let (_dir, root, tree) = world("base-held");
    let develop = commit_to(&tree, DEVELOP, &[("rust/ran.rs", "fn ran() {}\n")], DEVELOP);
    git(&tree, &["checkout", "-q", "--detach", MAIN_REF]);
    assert_eq!(
        merge_main(&tree, DEVELOP),
        Ok(Based::Held {
            base: develop.clone()
        })
    );
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), develop);
    let said = cli(&tree, DEVELOP);
    assert_eq!((said.code, said.stdout), (0, format!("{develop}\n")));
    assert!(
        said.stderr.contains("already holds origin/main"),
        "{}",
        said.stderr
    );
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), develop);
}

#[test]
fn main_ahead_is_merged_onto_develop_by_the_carrys_rules_and_no_branch_moves() {
    let (_dir, root, tree) = world("base-merged");
    let develop = commit_to(
        &tree,
        DEVELOP,
        &[
            (TASKS_MD, &with_line("T7")),
            ("rust/ran.rs", "fn ran() {}\n"),
        ],
        DEVELOP,
    );
    let main = commit_to(&tree, MAIN_REF, &[(TASKS_MD, &with_line("T8"))], MAIN_REF);
    git(&tree, &["checkout", "-q", "--detach", &develop]);
    let said = cli(&tree, DEVELOP);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let base = said.stdout.trim().to_owned();
    // a merge commit, develop its first parent and main its second; develop and main where they stood
    assert_eq!(
        git(&root, &["rev-list", "--parents", "-n1", &base]),
        format!("{base} {develop} {main}")
    );
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), develop);
    assert_eq!(git(&root, &["rev-parse", MAIN_REF]), main);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), base);
    assert!(
        said.stderr
            .contains(&format!("resolved {TASKS_MD} (both sides' list lines)")),
        "{}",
        said.stderr
    );
    let tasks = std::fs::read_to_string(tree.join(TASKS_MD)).unwrap();
    assert!(tasks.contains("- none: T7 - tooling only\n- none: T8 - tooling only\n"));
    assert!(tree.join("rust/ran.rs").exists());
    assert!(git(&root, &["log", "-1", "--format=%s", &base]).contains("merged into develop"));
}

#[test]
fn a_conflict_is_aborted_nothing_filed_and_a_dirty_tree_or_a_missing_ref_refused() {
    let (_dir, root, tree) = world("base-conflict");
    let develop = commit_to(
        &tree,
        DEVELOP,
        &[("rust/lib.rs", "fn a() { ran() }\n")],
        DEVELOP,
    );
    commit_to(
        &tree,
        MAIN_REF,
        &[("rust/lib.rs", "fn a() { filed() }\n")],
        MAIN_REF,
    );
    git(&tree, &["checkout", "-q", "--detach", &develop]);
    let said = cli(&tree, DEVELOP);
    assert_eq!(said.code, 3);
    assert!(
        said.stderr
            .contains("NOT merged onto refs/heads/develop - the merge stops in rust/lib.rs")
            && said.stderr.contains("aborted"),
        "{}",
        said.stderr
    );
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), develop);
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
    assert!(write::repairs(&root.join(".git")).is_empty());
    // refused: a ref naming nothing, a tree with changes
    let none = cli(&tree, "refs/heads/nowhere");
    assert_eq!(none.code, 2);
    assert!(
        none.stderr.contains("refs/heads/nowhere names no commit"),
        "{}",
        none.stderr
    );
    put(&tree, "rust/lib.rs", "changed\n");
    let dirty = cli(&tree, DEVELOP);
    assert_eq!(dirty.code, 2);
    assert!(dirty.stderr.contains("is not clean"), "{}", dirty.stderr);
}

#[test]
fn a_clean_merge_through_the_gate_names_nothing_resolved_and_a_missing_main_or_a_refused_checkout_is_refused(
) {
    let (_dir, root, tree) = world("base-clean");
    let develop = commit_to(&tree, DEVELOP, &[("rust/ran.rs", "fn ran() {}\n")], DEVELOP);
    commit_to(
        &tree,
        MAIN_REF,
        &[("rust/filed.rs", "fn filed() {}\n")],
        MAIN_REF,
    );
    git(&tree, &["checkout", "-q", "--detach", &develop]);
    let said = super::super::super::cli(&["--merge-main".to_owned(), DEVELOP.to_owned()], &tree);
    let base = said.stdout.trim().to_owned();
    let line = format!(
        "merge-main: origin/main merged onto {DEVELOP} as {} - verified, no branch moved\n",
        &base[..10]
    );
    assert_eq!((said.code, said.stderr), (0, line));
    // develop holds main once it stands at that merge: a checkout git refuses is said with its words
    git(&root, &["update-ref", DEVELOP, &base]);
    let lock = root.join(".git/worktrees/tool/index.lock");
    std::fs::write(&lock, "").unwrap();
    let why = merge_main(&tree, DEVELOP).unwrap_err();
    let opens = format!("git checkout --detach {} failed in ", &base[..10]);
    let said = why.starts_with(&opens) && why.contains("index.lock");
    assert!(said, "{why}");
    std::fs::remove_file(&lock).unwrap();
    git(&root, &["update-ref", "-d", MAIN_REF]);
    assert_eq!(
        merge_main(&tree, DEVELOP),
        Err("origin/main names no commit".to_owned())
    );
}
