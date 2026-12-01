//! 463 T057: the answer store and the other sessions' stores, read through the layout resolver (`l7r_shared::layout`) in both
//! shapes. The worlds are files alone - a `.git` directory, or a worktree's `.git` FILE naming its git directory - so no git runs.

use std::path::{Path, PathBuf};

use l7r_shared::builder_pool;

use super::super::answers::{siblings_given, store_given};

fn dir(p: &Path) -> PathBuf {
    std::fs::create_dir_all(p).unwrap();
    std::fs::canonicalize(p).unwrap()
}

/// A worktree `tree` of the repository whose common directory is `common`: its `.git` is a file, as git writes one.
fn worktree(common: &Path, tree: &Path) {
    let name = tree.file_name().unwrap().to_string_lossy().into_owned();
    let gitdir = dir(&common.join("worktrees").join(&name));
    std::fs::write(gitdir.join("commondir"), "../..\n").unwrap();
    dir(tree);
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gitdir.display())).unwrap();
}

/// Today's shape: a builder's tree beside the clone shares the clone's common directory, so the clone's store is its own and
/// never a sibling's; another clone's store is. The old reading took every directory beside the tree, the clone among them.
#[test]
fn a_clone_s_builder_tree_takes_its_own_store_for_no_sibling() {
    let top = crate::checks::scratch("owed-layout-clone");
    let clones = dir(&top.join(".clones"));
    let common = dir(&clones.join("main/.git"));
    dir(&common.join("record-checks"));
    let other = dir(&clones.join("sib/.git/record-checks"));
    let tree = clones.join("main-b1");
    worktree(&common, &tree);
    assert_eq!(siblings_given(&tree, None), vec![other.clone()]);
    assert_eq!(siblings_given(&clones.join("main"), None), vec![other]);
    assert_eq!(store_given(&tree, None), common.join("record-checks"));
    // a repository in no `.clones` directory has no siblings
    let alone = dir(&top.join("alone/.git"));
    assert!(siblings_given(alone.parent().unwrap(), None).is_empty());
}

/// The develop branch layout: the main checkout holds the one common directory and the coordinator's tree is the registry's
/// entry under `.worktrees`; a session clone still standing under the checkout's `.clones` keeps a store of its own.
#[test]
fn in_the_new_layout_the_store_is_the_checkout_s_and_a_standing_clone_s_store_a_sibling() {
    let top = crate::checks::scratch("owed-layout-new");
    let checkout = dir(&top.join("diagram"));
    let common = dir(&checkout.join(".git"));
    let coordinator = checkout.join(".worktrees").join(builder_pool::COORDINATOR);
    worktree(&common, &coordinator);
    let entry = builder_pool::Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(&common, &[entry]).unwrap();
    let old = dir(&checkout.join(".clones/old/.git/record-checks"));
    assert_eq!(
        store_given(&coordinator, None),
        common.join("record-checks")
    );
    assert_eq!(siblings_given(&coordinator, None), vec![old.clone()]);
    assert_eq!(siblings_given(&checkout, None), vec![old]);
    assert!(siblings_given(&coordinator, Some("/t".into())).is_empty());
}

/// Where no `.git` stands above the root the store is today's `<root>/.git/record-checks`, and there are no siblings.
#[test]
fn no_repository_keeps_today_s_store_and_has_no_siblings() {
    let top = crate::checks::scratch("owed-layout-none");
    let root = dir(&top.join("bare"));
    if l7r_shared::layout::common_dir(&root).is_some() {
        return; // the temp directory stands inside a repository: no world without one here
    }
    assert_eq!(store_given(&root, None), root.join(".git/record-checks"));
    assert!(siblings_given(&root, None).is_empty());
}
