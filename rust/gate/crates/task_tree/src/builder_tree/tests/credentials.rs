// The clone's GitHub credential file in each tree the pool makes. The container's credential helper reads `<git rev-parse
// --absolute-git-dir>/github-credentials`, which in a linked worktree is a path of its own under `<common>/worktrees/<name>`. So a
// tree the pool makes - a builder's cold tree, the correctness tier's, the lane's made again - gets the clone's file copied into
// its own git directory, mode 600, and a clone with none gives none. Every value here is a dummy.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use karo_gate_core::ci::fixtures::git;

use super::{common_of, env, layout_world, words};
use crate::builder_tree::{run, tree_git_dir};

const FILE: &str = "github-credentials";
const DUMMY: &str = "https://x-access-token:dummy-not-a-token@github.com\n";

fn credentials(root: &Path) {
    let path = common_of(root).join(FILE);
    std::fs::write(&path, DUMMY).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
}

// The tree's own copy: its text and its mode, or None where it has none.
fn copy_of(tree: &Path) -> Option<(String, u32)> {
    let path = tree_git_dir(tree).ok()?.join(FILE);
    let mode = std::fs::metadata(&path).ok()?.permissions().mode() & 0o777;
    Some((std::fs::read_to_string(&path).ok()?, mode))
}

#[test]
fn a_cold_builder_tree_gets_the_clone_s_credential_file_mode_600() {
    let (dir, root) = layout_world("pool-cred-cold");
    credentials(&root);
    let made = run(&words(&["take", "T01", "9001"]), &root, &env(&dir));
    assert_eq!(made.code, 0, "{}", made.stderr);
    let b1 = dir.join("repo/.worktrees/b1");
    assert!(tree_git_dir(&b1).unwrap().ends_with("worktrees/b1"));
    assert_eq!(copy_of(&b1), Some((DUMMY.to_owned(), 0o600)));
    // the note says it was copied and never what it holds
    assert!(
        made.stderr.contains("github-credentials copied into"),
        "{}",
        made.stderr
    );
    assert!(!made.stderr.contains("dummy-not-a-token"));
}

#[test]
fn a_clone_with_no_credential_file_makes_trees_with_none() {
    let (dir, root) = layout_world("pool-cred-none");
    let made = run(&words(&["take", "T01", "9001"]), &root, &env(&dir));
    assert_eq!(made.code, 0, "{}", made.stderr);
    assert_eq!(copy_of(&dir.join("repo/.worktrees/b1")), None);
    assert!(
        !made.stderr.contains("github-credentials"),
        "{}",
        made.stderr
    );
}

#[test]
fn the_correctness_tier_s_tree_gets_it_when_made_and_when_made_again() {
    let (dir, root) = layout_world("pool-cred-check");
    credentials(&root);
    let e = env(&dir);
    let tree = dir.join("repo/.worktrees/check");
    assert_eq!(run(&words(&["check"]), &root, &e).code, 0);
    assert_eq!(copy_of(&tree), Some((DUMMY.to_owned(), 0o600)));
    // gone from disk with its git directory: made again, the file with it
    std::fs::remove_dir_all(&tree).unwrap();
    git(&root, &["worktree", "prune"]);
    assert_eq!(copy_of(&tree), None);
    assert_eq!(run(&words(&["check"]), &root, &e).code, 0);
    assert_eq!(copy_of(&tree), Some((DUMMY.to_owned(), 0o600)));
}

#[test]
fn the_lane_s_tree_made_again_gets_it() {
    let (dir, root) = layout_world("pool-cred-lane");
    crate::told::origin(&dir, &root);
    credentials(&root);
    let e = env(&dir);
    let land = dir.join("repo/.worktrees/land");
    let land_text = land.to_string_lossy().into_owned();
    git(
        &root,
        &["worktree", "add", "-q", "--detach", &land_text, "HEAD"],
    );
    assert_eq!(run(&words(&["adopt", &land_text]), &root, &e).code, 0);
    std::fs::remove_dir_all(&land).unwrap();
    git(&root, &["worktree", "prune"]);
    let again = run(&words(&["lane"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(copy_of(&land), Some((DUMMY.to_owned(), 0o600)));
}

#[test]
fn a_tree_s_own_file_is_left_as_it_stands() {
    let (dir, root) = layout_world("pool-cred-own");
    credentials(&root);
    let tree = dir.join("repo/.worktrees/check");
    let e = env(&dir);
    assert_eq!(run(&words(&["check"]), &root, &e).code, 0);
    let own = tree_git_dir(&tree).unwrap().join(FILE);
    std::fs::write(&own, "https://x-access-token:another-dummy@github.com\n").unwrap();
    assert!(!crate::builder_tree::credentials::carry(
        &common_of(&root),
        &tree
    ));
    assert_eq!(
        std::fs::read_to_string(&own).unwrap(),
        "https://x-access-token:another-dummy@github.com\n"
    );
    // the main checkout, whose git directory is the common one, is never its own copy's target
    assert!(!crate::builder_tree::credentials::carry(
        &common_of(&root),
        &dir.join("repo")
    ));
}

// Catches a directory with no `.git` of its own read as a tree because git names the checkout above it.
#[test]
fn a_directory_with_no_git_of_its_own_names_no_git_directory() {
    let (_dir, root) = layout_world("pool-git-dir-none");
    let inner = root.join("scripts");
    std::fs::create_dir_all(&inner).unwrap();
    let why = tree_git_dir(&inner).unwrap_err();
    assert!(why.contains("has no .git of its own - git names "), "{why}");
}

// Catches a brief's crates not kept on its tree's registry entry, or kept with their trailing slash and empty words.
#[test]
fn a_brief_s_crates_are_kept_on_its_held_tree_s_entry() {
    let (dir, root) = layout_world("pool-record-crates");
    let e = env(&dir);
    let took = run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = std::path::PathBuf::from(took.stdout.trim());
    let common = common_of(&root);
    let said = crate::builder_tree::record_crates(&common, &e, &tree, "rust/a/, docs");
    assert_eq!(said, "");
    assert_eq!(
        karo_text::builder_pool::crates_of(&common, &tree),
        ["rust/a", "docs"]
    );
}

// Catches a brief's crates that could not be kept (no registry entry for the tree) said as kept.
#[test]
fn a_brief_s_crates_for_a_tree_the_registry_lacks_are_said_unrecorded() {
    let (dir, root) = layout_world("pool-record-crates-none");
    let said = crate::builder_tree::record_crates(
        &common_of(&root),
        &env(&dir),
        Path::new("/not/held"),
        "docs",
    );
    assert!(
        said.starts_with("builder-brief: the brief's crates are not recorded: "),
        "{said}"
    );
}
