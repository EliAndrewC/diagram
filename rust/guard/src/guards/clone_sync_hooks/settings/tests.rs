//! In a tree of the main checkout the local settings gain the exclusion naming the checkout's root CLAUDE.md - once, and keeping
//! every other key; the checkout itself is never touched. Each world is the develop branch layout (476 T12, step 11's unit R-H2):
//! the checkout's `.git`, the coordinator's tree under `.worktrees/` (its `.git` a file naming it), the registry naming that tree.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::ensure;
use crate::shared::builder_pool::{self, Tree, COORDINATOR};

/// The checkout (canonical) and its coordinator's tree, the registry naming the tree.
fn world(tag: &str) -> (crate::shared::tempdir::TempDir, PathBuf, PathBuf) {
    let dir = crate::shared::tempdir::TempDir::new(&format!("guard-settings-{tag}"));
    let checkout = dir.canonicalize().unwrap();
    let common = checkout.join(".git");
    let gd = common.join("worktrees").join(COORDINATOR);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    let tree = checkout.join(".worktrees").join(COORDINATOR);
    std::fs::create_dir_all(&tree).unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
    let entry = Tree {
        tree: tree.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(&common, &[entry]).unwrap();
    (dir, checkout, tree)
}

fn read(tree: &Path) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(tree.join(".claude/settings.local.json")).unwrap(),
    )
    .unwrap()
}

#[test]
fn the_world_is_the_develop_branch_layout() {
    let (_dir, checkout, tree) = world("shape");
    let l = crate::shared::layout::Layout::of(&tree).unwrap();
    assert_eq!(l.shape(), crate::shared::layout::Shape::Layout);
    assert_eq!(l.main_checkout(), checkout);
}

#[test]
fn a_tree_gains_the_exclusion_once_and_keeps_its_other_keys() {
    let (_dir, checkout, tree) = world("once");
    let target = checkout.join("CLAUDE.md").to_string_lossy().into_owned();
    std::fs::create_dir_all(tree.join(".claude")).unwrap();
    std::fs::write(
        tree.join(".claude/settings.local.json"),
        "{\"other\": 1, \"claudeMdExcludes\": [\"/x\"]}",
    )
    .unwrap();
    let said = ensure(&tree);
    assert!(said.starts_with("clone-settings:") && said.contains(&target));
    let got = read(&tree);
    assert_eq!(got["other"], 1);
    assert_eq!(got["claudeMdExcludes"], serde_json::json!(["/x", target]));
    assert_eq!(ensure(&tree), "");
}

#[test]
fn a_fresh_tree_and_an_empty_file_are_written() {
    let (_dir, checkout, tree) = world("fresh");
    assert!(!ensure(&tree).is_empty());
    let target = checkout.join("CLAUDE.md").to_string_lossy().into_owned();
    assert_eq!(read(&tree)["claudeMdExcludes"], serde_json::json!([target]));
    let (_dir, _, empty) = world("empty");
    std::fs::create_dir_all(empty.join(".claude")).unwrap();
    std::fs::write(empty.join(".claude/settings.local.json"), "").unwrap();
    assert!(!ensure(&empty).is_empty());
}

#[test]
fn the_checkout_is_left_alone_and_a_bad_file_is_reported() {
    let (_dir, checkout, tree) = world("alone");
    // the checkout itself, its `.git` a directory, loads its own copy once
    assert_eq!(ensure(&checkout), "");
    assert!(!checkout.join(".claude").exists());
    std::fs::create_dir_all(tree.join(".claude")).unwrap();
    std::fs::write(tree.join(".claude/settings.local.json"), "not json").unwrap();
    assert!(ensure(&tree).contains("is not JSON"));
    assert_eq!(
        std::fs::read_to_string(tree.join(".claude/settings.local.json")).unwrap(),
        "not json"
    );
}

/// THE OLD SHAPE'S CUT, until R0 (476 T12): where no `.git` stands above the tree, its path is cut at its `.clones` component - the
/// session clone's fallback, which no tree of the develop branch layout reaches; a path in no `.clones/` names no checkout.
#[test]
fn a_tree_with_no_git_above_it_is_cut_at_its_clones_component() {
    let dir = crate::shared::tempdir::TempDir::new("guard-settings-cut");
    let mirror = dir.canonicalize().unwrap();
    let clone = mirror.join(".clones/c");
    std::fs::create_dir_all(&clone).unwrap();
    assert!(ensure(&clone).contains(mirror.join("CLAUDE.md").to_string_lossy().as_ref()));
    assert_eq!(ensure(&mirror.join("absent")), "");
}
