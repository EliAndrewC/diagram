// A tree held again by its own tasks (`builder_tree/rehold.rs`) while their done commit waits on its carry: applied where the tree
// stands clean for a process in it, named and logged where it holds work, so the hand-in has an answer either way.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};

use super::build_on::{handed, take};
use super::whole::held;
use crate::builder_tree::{pool, Env};
use crate::dones::{built_on, rest};
use crate::told::carrying;
use crate::world::pool_of;

// A process standing in `tree`, as `e` reads the processes.
fn stand_in(e: &Env, tree: &Path) {
    let dir = e.proc.join("4242");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("comm"), "claude\n").unwrap();
    std::fs::write(dir.join("stat"), "4242 (claude) S 1 4242 4242 0 -1\n").unwrap();
    std::os::unix::fs::symlink(tree, dir.join("cwd")).unwrap();
}

// Catches a clean tree held again for the process in it without its task's done commit (494 T49, 2026-12-19), whose hand-in is then
// refused for that commit; and the commit named again as missing when the tree is held once more with it applied.
// Asserts BUILDER_TREES_FROM_POOL.freed_work_held_again.
#[test]
fn a_clean_tree_held_again_builds_on_its_task_s_done_commit() {
    let (_dir, root, mut e, b1) = held("tree-reheld-clean", "T01");
    e.apply = carrying();
    put(&b1, "scripts/n.py", "n = 1\n");
    let first = handed(&root, &e, &b1, "T01", "9001 T01: the build half");
    stand_in(&e, &b1);
    let again = take(&root, &e, &["take", "T01", "9001"]);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(again.stderr.contains("is held again by 9001 T01"));
    assert!(again
        .stderr
        .contains("it builds on refs/heads/task/9001-T01 ("));
    assert_eq!(git(&b1, &["status", "--porcelain"]), "A  scripts/n.py");
    let p = pool(&root).ok().unwrap();
    assert_eq!(built_on(&p, &b1, "9001 T01"), [first]);
    // freed by hand once more, the applied work in it
    std::fs::remove_dir_all(e.proc.join("4242")).unwrap();
    assert_eq!(take(&root, &e, &["release", "T01", "9001"]).code, 0);
    let more = take(&root, &e, &["take", "T01", "9001"]);
    assert!(more.stderr.contains("is held again by 9001 T01"));
    assert!(!more.stderr.contains("not yet carried"), "{}", more.stderr);
    assert!(rest::standing(&b1).is_empty());
}

// Catches a hold kept, or its tree left dirty, where the done commit could not be applied.
// Asserts BUILDER_TREES_FROM_POOL.freed_work_held_again.
#[test]
fn a_clean_tree_held_again_whose_apply_fails_is_refused_and_free() {
    let (dir, root, mut e, b1) = held("tree-reheld-fails", "T01");
    e.apply = carrying();
    put(&b1, "scripts/n.py", "n = 1\n");
    handed(&root, &e, &b1, "T01", "9001 T01: the build half");
    stand_in(&e, &b1);
    dir.carried(1, "NOT VERIFIED\n", "");
    let no = take(&root, &e, &["take", "T01", "9001"]);
    assert_eq!((no.code, no.stdout.as_str()), (2, ""));
    assert!(no.stderr.contains("carry it first: make carry FROM="));
    assert!(pool_of(&root)[0].free());
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
}

// Catches a done commit applied over a builder's own work, one passed over in silence, a rest written over the one that stood, and
// a commit the tree's HEAD holds already named as one to apply.
// Asserts BUILDER_TREES_FROM_POOL.freed_work_held_again.
#[test]
fn a_tree_held_again_with_work_in_it_names_its_task_s_done_commit() {
    let (_dir, root, mut e, b1) = held("tree-reheld-work", "T01");
    e.apply = carrying();
    put(&b1, "scripts/n.py", "n = 1\n");
    let first = handed(&root, &e, &b1, "T01", "9001 T01: the build half");
    put(&b1, "scripts/own.py", "o = 1\n");
    let _ = rest::write(&b1, &["abc123".to_owned()]);
    let again = take(&root, &e, &["take", "T01", "9001"]);
    assert_eq!(again.code, 0, "{}", again.stderr);
    let named = format!(
        "builder-tree: refs/heads/task/9001-T01 ({}) is not yet carried, and the work in the tree is not known to hold it\n",
        &first[..10]
    );
    assert!(again.stderr.contains(&named), "{}", again.stderr);
    assert!(!b1.join("scripts/n.py").exists());
    assert_eq!(rest::standing(&b1), ["abc123", first.as_str()]);
    let p = pool(&root).ok().unwrap();
    assert_eq!(built_on(&p, &b1, "9001 T01"), [first.as_str()]);
    // the hand-in is refused until the commit's file is in the tree
    rest::clear(&b1);
    let _ = rest::write(&b1, std::slice::from_ref(&first));
    let changed = |f: &str| (String::new(), f.to_owned());
    let own = [changed("scripts/own.py")];
    assert!(rest::unapplied(&b1, &own).is_some());
    let both = [changed("scripts/own.py"), changed("scripts/n.py")];
    assert!(rest::unapplied(&b1, &both).is_none());
}

// Asserts BUILDER_TREES_FROM_POOL.freed_work_held_again.
#[test]
fn a_tree_held_again_whose_head_holds_the_done_commit_is_told_to_apply_nothing() {
    let (_dir, root, mut e, b1) = held("tree-reheld-head", "T01");
    e.apply = carrying();
    put(&b1, "scripts/n.py", "n = 1\n");
    let first = handed(&root, &e, &b1, "T01", "9001 T01: the build half");
    git(&b1, &["checkout", "-q", "--detach", &first]);
    put(&b1, "scripts/own.py", "o = 1\n");
    let again = take(&root, &e, &["take", "T01", "9001"]);
    assert!(again.stderr.contains("is held again by 9001 T01"));
    assert!(!again.stderr.contains("not yet carried"));
    assert!(rest::standing(&b1).is_empty());
    let p = pool(&root).ok().unwrap();
    assert_eq!(built_on(&p, &b1, "9001 T01"), [first]);
}

// Catches a take at a ref its brief names (a repair's) told of done commits an ordinary handout there would not build on.
// Asserts BUILDER_TREES_FROM_POOL.freed_work_held_again.
#[test]
fn a_tree_held_again_for_a_take_at_a_ref_names_no_done_commit() {
    let (_dir, root, mut e, b1) = held("tree-reheld-at", "T01");
    e.apply = carrying();
    put(&b1, "scripts/n.py", "n = 1\n");
    handed(&root, &e, &b1, "T01", "9001 T01: the build half");
    put(&b1, "scripts/own.py", "o = 1\n");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let at = "at=refs/heads/staging";
    let again = take(&root, &e, &["take", "T01", "9001", at]);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(again.stderr.contains("is held again by 9001 T01"));
    assert!(!again.stderr.contains("not yet carried"));
}
