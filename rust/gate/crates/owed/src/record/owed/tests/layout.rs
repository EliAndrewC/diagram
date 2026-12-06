//! 463 T057: the answer store and the other sessions' stores, read through the layout resolver (`l7r_shared::layout`) in the
//! develop branch layout (476 T42: the session clone shape's world gone with it). The worlds are files alone - a `.git`
//! directory, or a worktree's `.git` FILE naming its git directory - so no git runs.

use std::path::{Path, PathBuf};

use l7r_shared::builder_pool;

use crate::record::testkit::record_at;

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

/// The registry of the repository whose common directory is `common`, naming `coordinator` the coordinator's tree: the develop
/// branch layout to the resolver.
fn registered(common: &Path, coordinator: &Path) {
    let entry = builder_pool::Tree {
        tree: coordinator.to_path_buf(),
        feature: String::new(),
        tasks: vec![builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(common, &[entry]).unwrap();
}

/// A record committed at `<base>/diagram`, the main checkout of the develop branch layout, for the answer tests' worlds (476 T42:
/// they stood under a session clone's `.clones`).
pub(super) fn checkout_at(base: &Path) -> PathBuf {
    let root = record_at(&base.join("diagram"));
    registered(
        &root.join(".git"),
        &root.join(".worktrees").join(builder_pool::COORDINATOR),
    );
    root
}

/// The develop branch layout: the main checkout holds the one common directory and the coordinator's tree is the registry's
/// entry under `.worktrees`; a builder's tree there shares that common directory, so its store is the checkout's and never a
/// sibling's. A session clone still standing under the checkout's `.clones` keeps a store of its own; an entry there with no
/// repository, or with no store, is none.
#[test]
fn in_the_new_layout_the_store_is_the_checkout_s_and_a_standing_clone_s_store_a_sibling() {
    let top = crate::checks::scratch("owed-layout-new");
    let checkout = dir(&top.join("diagram"));
    let common = dir(&checkout.join(".git"));
    let coordinator = checkout.join(".worktrees").join(builder_pool::COORDINATOR);
    worktree(&common, &coordinator);
    let builder = checkout.join(".worktrees/b1");
    worktree(&common, &builder);
    registered(&common, &coordinator);
    dir(&common.join("record-checks"));
    let old = dir(&checkout.join(".clones/old/.git/record-checks"));
    dir(&checkout.join(".clones/bare"));
    dir(&checkout.join(".clones/unanswered/.git"));
    assert_eq!(
        store_given(&coordinator, None),
        common.join("record-checks")
    );
    assert_eq!(store_given(&builder, None), common.join("record-checks"));
    assert_eq!(siblings_given(&coordinator, None), vec![old.clone()]);
    assert_eq!(siblings_given(&builder, None), vec![old.clone()]);
    assert_eq!(siblings_given(&checkout, None), vec![old]);
    assert!(siblings_given(&coordinator, Some("/t".into())).is_empty());
}

/// A repository the registry names no coordinator in (a scratch world) has no siblings, whatever stands beside it.
#[test]
fn a_repository_with_no_coordinator_has_no_siblings() {
    let top = crate::checks::scratch("owed-layout-alone");
    let alone = dir(&top.join("alone/.git"));
    dir(&alone.join("record-checks"));
    dir(&top.join("other/.git/record-checks"));
    let root = alone.parent().unwrap();
    assert_eq!(store_given(root, None), alone.join("record-checks"));
    assert!(siblings_given(root, None).is_empty());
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
