// The clean scratch worktree's removal on a real repository: a clone with one commit on `main`, its scratch worktrees in a fixture
// `/tmp`, each aged by hand.

use std::time::{Duration, SystemTime};

use super::fixture::{age, git, worktree, worktree_of};
use super::remove_clean;
use crate::guards::scratch_sweep_hooks::Config;
use l7r_base::tempdir::TempDir;

// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn a_clean_idle_worktree_on_a_ref_goes_and_every_other_stays() {
    let base = TempDir::new("guard-sweep-trees");
    let mut c = Config::from_env(&|_| None, 4242);
    c.clones = base.join("clones");
    c.mirror = base.join("diagram");
    let wt = |name: &str| worktree(&c.clones, &base.join("tmp").join(name));
    // clean, idle, HEAD on main: goes
    let clean = wt("t1/clean");
    // an untracked probe: git refuses it
    let probe = wt("t2/probe");
    std::fs::write(probe.join("probe.py"), "x").unwrap();
    // a commit no ref holds: kept
    let unique = wt("t3/unique");
    std::fs::write(unique.join("g"), "y").unwrap();
    git(&unique, &["add", "g"]);
    git(&unique, &["commit", "-qm", "two"]);
    // a live process's path under it: kept
    let held = wt("t4/held");
    // a worktree inside the clones directory is a clone's own landing tree, never scratch
    let landing = worktree(&c.clones, &c.clones.join("git-clone-land"));
    let admin = c.clones.join("git-clone/.git/worktrees");
    for t in [&clean, &probe, &unique, &held, &landing, &admin] {
        age(t, 9);
    }
    // touched lately: kept
    let fresh = wt("t5/fresh");
    let cutoff = SystemTime::now() - Duration::from_secs(86_400);
    let gone = remove_clean(&c, cutoff, &[held.join("x.log")]);
    assert_eq!(gone, [clean.clone()]);
    assert!(!clean.exists());
    for kept in [&probe, &unique, &held, &landing, &fresh] {
        assert!(kept.join("f").exists(), "{}", kept.display());
    }
}

// 463 T023 (FR-008): in the develop branch layout - the mirror's registry naming the coordinator's tree, the layout resolver's switch
// - the mirror's own trees under `.worktrees/` (the coordinator's, a builder's) are the pool's, never scratch, however clean and
//   idle; a worktree of the mirror elsewhere still goes.
// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn in_the_develop_branch_layout_the_main_checkout_s_own_trees_are_never_scratch() {
    let base = TempDir::new("guard-sweep-trees-layout");
    let mut c = Config::from_env(&|_| None, 4242);
    c.clones = base.join("diagram/.clones");
    c.mirror = base.join("diagram");
    let own = c.mirror.join(".worktrees");
    let coordinator = worktree_of(&c.mirror, &own.join("coordinator"));
    let b1 = worktree_of(&c.mirror, &own.join("b1"));
    let scratch = worktree_of(&c.mirror, &base.join("tmp/t9/scratch"));
    l7r_base::builder_pool::write(
        &c.mirror.join(".git"),
        &[l7r_base::builder_pool::Tree {
            tree: coordinator.clone(),
            feature: String::new(),
            tasks: vec![l7r_base::builder_pool::COORDINATOR.to_owned()],
            since: String::new(),
        }],
    )
    .unwrap();
    for t in [
        &coordinator,
        &b1,
        &scratch,
        &c.mirror.join(".git/worktrees"),
    ] {
        age(t, 9);
    }
    let cutoff = SystemTime::now() - Duration::from_secs(86_400);
    assert_eq!(remove_clean(&c, cutoff, &[]), [scratch.clone()]);
    for kept in [&coordinator, &b1] {
        assert!(kept.join("f").exists(), "{}", kept.display());
    }
    // the same trees in today's shape (no coordinator's entry): `.worktrees/` is no clones directory, its idle tree scratch as before
    std::fs::remove_file(c.mirror.join(".git/builder-pool.json")).unwrap();
    age(&c.mirror.join(".git/worktrees"), 9);
    let mut gone = remove_clean(&c, cutoff, &[]);
    gone.sort();
    assert_eq!(gone, [b1, coordinator]);
}

// 463 T143: step 7's trees, registered in the mirror's registry FREE (no coordinator's hold, today's shape), clean and idle, are the
// pool's: the sweep keeps them; an unregistered worktree of the mirror beside them still goes.
// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn a_tree_the_registry_names_free_is_never_swept() {
    let base = TempDir::new("guard-sweep-trees-registered");
    let mut c = Config::from_env(&|_| None, 4242);
    c.clones = base.join("diagram/.clones");
    c.mirror = base.join("diagram");
    let b1 = worktree_of(&c.mirror, &c.mirror.join(".worktrees/b1"));
    let scratch = worktree_of(&c.mirror, &base.join("tmp/t9/m"));
    l7r_base::builder_pool::write(
        &c.mirror.join(".git"),
        &[l7r_base::builder_pool::Tree {
            tree: b1.clone(),
            feature: String::new(),
            tasks: Vec::new(),
            since: String::new(),
        }],
    )
    .unwrap();
    for t in [&b1, &scratch, &c.mirror.join(".git/worktrees")] {
        age(t, 9);
    }
    let cutoff = SystemTime::now() - Duration::from_secs(86_400);
    assert_eq!(remove_clean(&c, cutoff, &[]), [scratch]);
    assert!(b1.join("f").exists());
}
