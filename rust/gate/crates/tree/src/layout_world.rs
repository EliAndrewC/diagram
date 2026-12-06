//! The develop branch layout for the tree crate's test worlds (feature 476 T51, step 11's unit R-T26; the lane crate's
//! `layout_world` of 476 T34 and the measure crate's of T40, which this crate cannot reach): a real repository whose main checkout
//! holds the git common directory, every tree a linked worktree under `<checkout>/.worktrees/<role>`, and the registry naming the
//! coordinator's tree - the world the resolver reads as [`Shape::Layout`] (`l7r_shared::layout`). A world with no such entry is the
//! session clone's old shape, whose answers step 11's R0 deletes.

use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_shared::builder_pool::{self, Tree, COORDINATOR};
use l7r_shared::layout::{Layout, Shape, WORKTREES};
use l7r_shared::tempdir::TempDir;

/// A main checkout in a scratch directory and its coordinator's tree, which the value derefs to: the tree a test runs in.
pub(crate) struct Checkout {
    _dir: TempDir,
    tree: PathBuf,
}

impl Deref for Checkout {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.tree
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    let why = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{why}");
}

/// A fresh main checkout `<scratch>/` (one empty commit on `main`) with its coordinator's tree `.worktrees/coordinator` made and
/// named in the registry.
pub(crate) fn checkout(tag: &str) -> Checkout {
    let dir = TempDir::new(tag);
    git(&dir, &["init", "-q", "-b", "main"]);
    git(&dir, &["config", "user.email", "t@t"]);
    git(&dir, &["config", "user.name", "t"]);
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "root"]);
    let tree = role_tree(&dir, COORDINATOR);
    hold(&common(&dir), &tree, COORDINATOR);
    assert_eq!(Layout::of(&tree).map(|l| l.shape()), Some(Shape::Layout));
    Checkout { _dir: dir, tree }
}

/// A linked worktree of the repository holding `at`, made at `<checkout>/.worktrees/<role>` at the main checkout's commit, detached.
pub(crate) fn tree(at: &Path, role: &str) -> PathBuf {
    let checkout = common(at).parent().unwrap().to_path_buf();
    role_tree(&checkout, role)
}

fn role_tree(checkout: &Path, role: &str) -> PathBuf {
    let tree = checkout.join(WORKTREES).join(role);
    git(
        checkout,
        &["worktree", "add", "-q", "--detach", tree.to_str().unwrap()],
    );
    std::fs::canonicalize(tree).unwrap()
}

/// The git common directory of the repository holding `at`, canonical: the main checkout's `.git`.
pub(crate) fn common(at: &Path) -> PathBuf {
    std::fs::canonicalize(l7r_shared::layout::common_dir(at).unwrap()).unwrap()
}

/// `tree` held by `holder` (the coordinator, the lane) in the registry of the common directory `common`, the holder's earlier entry
/// dropped and every other kept.
pub(crate) fn hold(common: &Path, tree: &Path, holder: &str) {
    let mut trees = builder_pool::read_all(common);
    trees.retain(|t| !t.tasks.iter().any(|h| h == holder));
    trees.push(Tree {
        tree: tree.to_path_buf(),
        feature: String::new(),
        tasks: vec![holder.to_owned()],
        since: "2026-12-06T00:00:00Z".to_owned(),
    });
    builder_pool::write(common, &trees).unwrap();
}
