// The repository's git settings, set where a tree is made: `cold.rs` runs the container setup's git-config section there.

use karo_gate_core::ci::fixtures::git;

use super::{env, layout_world, words};
use crate::builder_tree::run;

// A tree's making runs the container setup's git-config section once, in the new tree; a warm handout runs none.
#[test]
fn a_made_tree_sets_the_git_settings_and_a_warm_handout_asks_none() {
    let (dir, root) = layout_world("pool-git-settings");
    let setup = root.join("scripts/container/setup-dev-env.sh");
    std::fs::create_dir_all(setup.parent().unwrap()).unwrap();
    std::fs::write(
        &setup,
        format!(
            "echo \"$* $(pwd -P)\" >> '{}'\n",
            super::common_of(&root).join("set-up").display()
        ),
    )
    .unwrap();
    git(&root, &["add", "scripts/container/setup-dev-env.sh"]);
    git(&root, &["commit", "-q", "-m", "setup"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let e = env(&dir);
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(first.code, 0, "{}", first.stderr);
    let ran = || std::fs::read_to_string(super::common_of(&root).join("set-up")).unwrap();
    let b1 = dir.join("repo/.worktrees/b1").canonicalize().unwrap();
    assert_eq!(ran(), format!("--git-config {}\n", b1.display()));
    let released = run(&words(&["release", "T01"]), &root, &e);
    assert_eq!(released.code, 0, "{}", released.stdout);
    let warm = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(warm.code, 0, "{}", warm.stderr);
    assert_eq!(ran().lines().count(), 1);
}
