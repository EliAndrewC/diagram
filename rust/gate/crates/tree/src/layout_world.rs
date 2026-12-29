// The develop branch layout for the tree crate's test worlds; other crates have copies of their own, which this one cannot reach. It is
// a repository held in memory (`karo_os::testkit::git`), its files on disk, whose main checkout holds the git common directory, every tree a linked worktree under
// `<checkout>/.worktrees/<role>`, with a registry naming the coordinator's tree: the world that the resolver reads as
// [`Shape::Layout`] (`karo_text::layout`).

use std::ops::Deref;
use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{self, Tree, COORDINATOR};
use karo_text::layout::{Layout, Shape, WORKTREES};

// A main checkout in a scratch directory and its coordinator's tree, which the value derefs to: the tree a test runs in.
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
    let said = karo_os::testkit::git::run(&dir.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
}

// A fresh main checkout `<scratch>/` (one empty commit on `main`) with its coordinator's tree `.worktrees/coordinator` made and
// named in the registry.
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

// A linked worktree of the repository holding `at`, made at `<checkout>/.worktrees/<role>` at the main checkout's commit, detached.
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

// The git common directory of the repository holding `at`, canonical: the main checkout's `.git`.
pub(crate) fn common(at: &Path) -> PathBuf {
    std::fs::canonicalize(karo_text::layout::common_dir(at).unwrap()).unwrap()
}

// `tree` held by `holder` (the coordinator, the lane) in the registry of the common directory `common`, the holder's earlier entry
// dropped and every other kept.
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
