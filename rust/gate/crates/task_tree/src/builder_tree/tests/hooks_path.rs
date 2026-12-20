// THE PRE-COMMIT FORMAT'S SETTING (477 T665): a handout leaves the clone's `core.hooksPath` at the
// relative scripts/git-hooks, read by every pool tree, and puts it back where it was changed.

use l7r_gate_core::ci::fixtures::git;

use super::{env, layout_world, words};
use crate::builder_tree::hooks_path::{KEY, VALUE};
use crate::builder_tree::run;

// PROCESS: RUST_FORMATTED_ON_COMMIT.set_in_every_tree
// Asserts RUST_FORMATTED_ON_COMMIT.set_in_every_tree.
#[test]
fn a_handout_sets_the_clone_s_hooks_path_and_every_pool_tree_reads_it() {
    // RED FIRST (477 T665): no handout set it, so a builder's commit ran no hook
    let (dir, root) = layout_world("pool-hooks-path");
    let e = env(&dir);
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(first.code, 0, "{}", first.stderr);
    let b1 = dir.join("repo/.worktrees/b1");
    assert_eq!(git(&root, &["config", "--local", "--get", KEY]), VALUE);
    assert_eq!(git(&b1, &["config", "--get", KEY]), VALUE);
    // warm: a value changed on the clone is put back
    let released = run(&words(&["release", "T01"]), &root, &e);
    assert_eq!(released.code, 0, "{}", released.stdout);
    git(&root, &["config", "--local", KEY, "/elsewhere"]);
    let warm = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(warm.code, 0, "{}", warm.stderr);
    assert_eq!(git(&b1, &["config", "--get", KEY]), VALUE);
}
