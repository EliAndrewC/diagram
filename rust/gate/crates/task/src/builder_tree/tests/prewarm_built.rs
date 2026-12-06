//! A POOL TREE'S PRE-WARM BASE ADVANCES ONLY AS FAR AS ITS PRE-WARM BUILT (470 T08): the commit a handout's pre-warm counts the
//! moved crates from is the one the tree's cache was last warm for (`prewarm-built`), never merely its last handout's
//! (`prewarm-base`, which stays the tree's own work's start for `pushed`).

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git};

use super::{common_of, env, warm_world, words};
use crate::builder_tree::run;

/// The `since` of the `n`th pre-warm the fixture's gate wrapper noted for `tree`, waited for (it runs detached).
fn nth_since(tree: &Path, n: usize) -> String {
    let marker = tree.with_extension("prewarm");
    let began = std::time::Instant::now();
    let mut said = String::new();
    while said.lines().count() < n && began.elapsed().as_secs() < 60 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        said = std::fs::read_to_string(&marker).unwrap_or_default();
    }
    let line = said.lines().nth(n - 1).unwrap_or_default();
    line.trim_start_matches("rust prewarm --since ")
        .split(' ')
        .next()
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn a_pool_tree_s_pre_warm_base_advances_only_as_far_as_its_pre_warm_built() {
    let (dir, root) = warm_world("pool-prewarm-built");
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    let built = common_of(&root).join("worktrees/b1/prewarm-built");
    run(&words(&["take", "T01", "9001"]), &root, &e);
    let first = git(&b1, &["rev-parse", "HEAD"]);
    // a cold tree's first handout is what its cache is next measured from
    assert_eq!(
        std::fs::read_to_string(&built).unwrap(),
        format!("{first}\n")
    );
    commit(&root, "rust/a/src/lib.rs", "//! x\n");
    run(&words(&["release", "T01", "9001"]), &root, &e);
    run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(nth_since(&b1, 1), first);
    // the stand-in pre-warm never says it finished (a real run in the tree ended it early): the next handout still counts the
    // crates moved since `first`, not since the second handout's commit (470 T08)
    commit(&root, "rust/a/src/lib.rs", "//! y\n");
    run(&words(&["release", "T02", "9001"]), &root, &e);
    run(&words(&["take", "T03", "9001"]), &root, &e);
    assert_eq!(nth_since(&b1, 2), first);
    // a pre-warm that built everything it was asked writes its commit, and the next handout counts from there
    let third = git(&b1, &["rev-parse", "HEAD"]);
    std::fs::write(&built, format!("{third}\n")).unwrap();
    commit(&root, "rust/a/src/lib.rs", "//! z\n");
    run(&words(&["release", "T03", "9001"]), &root, &e);
    run(&words(&["take", "T04", "9001"]), &root, &e);
    assert_eq!(nth_since(&b1, 3), third);
    // the handout's commit is still kept for the tree's own work (`pushed`)
    let fourth = git(&b1, &["rev-parse", "HEAD"]);
    assert_eq!(
        std::fs::read_to_string(common_of(&root).join("worktrees/b1/prewarm-base")).unwrap(),
        format!("{fourth}\n")
    );
    // commits that moved no crate's build carry the base on to the handout's commit, nothing being unbuilt
    std::fs::write(&built, format!("{fourth}\n")).unwrap();
    commit(&root, "docs/a.md", "words\n");
    run(&words(&["release", "T04", "9001"]), &root, &e);
    let same = run(&words(&["take", "T05", "9001"]), &root, &e);
    assert!(
        same.stderr.contains("nothing to pre-warm"),
        "{}",
        same.stderr
    );
    let fifth = git(&b1, &["rev-parse", "HEAD"]);
    assert_eq!(
        std::fs::read_to_string(&built).unwrap(),
        format!("{fifth}\n")
    );
}
