// The pool's own release and handout on real `git`, whose index holds each file's time: the git in memory (`told`) keeps none, and would
// write a file anew at each `checkout -f` whatever its time.

use karo_gate_core::ci::fixtures::{commit, git, put};

use super::{aged, time};
use crate::builder_tree::run;
use crate::world::{develops, env, layout_world, words};

// Would catch a handout after a release that leaves a source newer than the build made of it, though it holds what that build read (as
// `checkout -f` does to a file whose time was put back behind the index), and one that gives a source a time older than a change the
// build has not seen.
// Asserts BUILDER_TREES_FROM_POOL.built_times_kept.
#[test]
fn a_tree_parked_and_handed_out_again_keeps_the_times_its_build_read() {
    let (dir, root) = layout_world("built-times-pool");
    commit(&root, "rust/moved.rs", "one\n");
    commit(&root, "rust/same.rs", "one\n");
    develops(&root);
    let was = git(&root, &["rev-parse", "HEAD"]);
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    let asks = |w: &[&str]| assert_eq!(run(&words(w), &root, &e).code, 0);
    asks(&["take", "T01", "9001"]);
    let old = aged(&b1.join("rust/same.rs"), 3600);
    aged(&b1.join("rust/moved.rs"), 3600);
    put(&dir, "cache/b1/debug/libx.rlib", "");
    aged(&dir.join("cache/b1/debug/libx.rlib"), 1800);
    // parked where both sources say something else, and handed out where one is as it was built
    commit(&root, "rust/same.rs", "two\n");
    commit(&root, "rust/moved.rs", "two\n");
    asks(&["release", "T01", "9001"]);
    assert!(time(&b1.join("rust/same.rs")) > old);
    commit(&root, "rust/same.rs", "one\n");
    develops(&root);
    asks(&["take", "T02", "9001"]);
    assert_ne!(git(&b1, &["rev-parse", "HEAD"]), was);
    assert_eq!(time(&b1.join("rust/same.rs")), old);
    assert!(time(&b1.join("rust/moved.rs")) > old);
}
