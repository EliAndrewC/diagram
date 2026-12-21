// 494 T61: THE FREE TREES PAST THE POOL'S COUNT ARE DROPPED BY THE TOOL. On 2026-12-19 at 05:5xZ batch lane-604 stopped at 14.0 GB
// free with b7, b8 and b9 free and clean and 55 GB of build cache in them, two of them dropped by hand. A release drops them now, each
// clean, at a commit staging or develop holds, with no process in it; and the drop takes a tree's bare name.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool;
use l7r_gate_core::ci::fixtures::{commit, git, put};

use super::{common_of, env, layout_world, pool_of, words};
use crate::builder_tree::{run, shed, Env};

// The world with b1 to b`n` held by T01 to T`n`, each with a build cache, `staging` and `develop` at the coordinator's HEAD, and
// the pool's count then set to `count`.
fn pool(tag: &str, n: usize, count: usize) -> (l7r_base::tempdir::TempDir, PathBuf, Env) {
    let (dir, root) = layout_world(tag);
    let mut e = env(&dir);
    e.cap = n;
    e.builders = n;
    for i in 1..=n {
        let task = format!("T0{i}");
        assert_eq!(run(&words(&["take", &task, "9001"]), &root, &e).code, 0);
        std::fs::create_dir_all(e.cache.join(format!("b{i}/debug"))).unwrap();
    }
    for r in ["refs/heads/staging", "refs/heads/develop"] {
        git(&root, &["update-ref", r, "HEAD"]);
    }
    e.cap = count;
    (dir, root, e)
}

// The names of the pool's trees, in the registry's order.
fn names(root: &Path) -> Vec<String> {
    pool_of(root)
        .iter()
        .map(|t| t.tree.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

fn release(root: &Path, task: &str, e: &Env) -> String {
    // a hand-in's and a landing's own release; the hand release, refused while a process stands in the tree, is `occupied.rs`'s
    let said = run(&words(&["landed", "9001", task]), root, e);
    assert_eq!(said.code, 0, "{}", said.stderr);
    said.stdout
}

// The trees the pool's log says were dropped, in order, each with its reason.
fn dropped(root: &Path) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(common_of(root).join("builder-pool.log")).unwrap();
    text.lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|l| l["event"] == "drop")
        .map(|l| {
            let name = l["tree"].as_str().unwrap().rsplit('/').next().unwrap();
            (name.to_owned(), l["detail"].as_str().unwrap().to_owned())
        })
        .collect()
}

// Asserts BUILDER_TREES_FROM_POOL.shed_past_count.
#[test]
fn a_release_drops_the_free_clean_trees_past_the_count_the_longest_idle_first() {
    let (dir, root, mut e) = pool("pool-shed", 5, 5);
    // within the count every freed tree stays, warm
    for (task, at) in [("T05", "03"), ("T04", "01"), ("T01", "02")] {
        e.now = format!("2026-12-19T{at}:00:00Z");
        release(&root, task, &e);
    }
    assert_eq!(names(&root), ["b1", "b2", "b3", "b4", "b5"]);
    // the count lowered to 2, b3's release drops b4 (idle since 01) and b5 (since 03) before b3 itself; b1, within the count, stays
    e.cap = 2;
    e.now = "2026-12-19T04:00:00Z".to_owned();
    let said = release(&root, "T03", &e);
    assert_eq!(names(&root), ["b1", "b2"]);
    let gone = dropped(&root);
    let order: Vec<&str> = gone.iter().map(|d| d.0.as_str()).collect();
    assert_eq!(order, ["b4", "b5", "b3"]);
    assert!(
        gone[0].1.contains("past the pool's cap of 2")
            && gone[0].1.contains("since 2026-12-19T01:00:00Z"),
        "{gone:?}"
    );
    assert!(said.contains("b4 and its build cache"), "{said}");
    for n in 3..=5 {
        assert!(!dir.join(format!("repo/.worktrees/b{n}")).exists());
        assert!(!e.cache.join(format!("b{n}")).exists());
    }
    assert!(e.cache.join("b1/debug").is_dir() && e.cache.join("b2/debug").is_dir());
}

// Asserts BUILDER_TREES_FROM_POOL.shed_past_count.
#[test]
fn a_tree_held_changed_off_the_branches_or_in_use_is_kept() {
    let (dir, root, e) = pool("pool-shed-kept", 6, 1);
    let at = |n: usize| dir.join(format!("repo/.worktrees/b{n}"));
    // b2 holds a change, a process stands in b3, b4's HEAD is on neither branch, a process builds in b5's cache, b6 stays held
    put(&at(2), "scripts/new.py", "y = 1\n");
    for (pid, place) in [("41", at(3)), ("42", e.cache.join("b5/debug"))] {
        std::fs::create_dir_all(e.proc.join(pid)).unwrap();
        std::os::unix::fs::symlink(place, e.proc.join(pid).join("cwd")).unwrap();
    }
    for task in ["T02", "T03", "T05"] {
        release(&root, task, &e);
    }
    commit(&root, "scripts/ahead.py", "z = 1\n");
    release(&root, "T04", &e);
    assert_eq!(names(&root), ["b1", "b2", "b3", "b4", "b5", "b6"]);
    assert_eq!(dropped(&root), []);
    // b4's commit promoted, b3's and b5's processes ended: the next release takes them, b2 still holding its change
    git(&root, &["update-ref", "refs/heads/develop", "HEAD"]);
    std::fs::remove_dir_all(&e.proc).unwrap();
    release(&root, "T01", &e);
    assert_eq!(names(&root), ["b1", "b2", "b6"]);
}

// A tree git will not remove (locked, or a change written since it was read) stays in the pool with its cache.
// Asserts BUILDER_TREES_FROM_POOL.shed_past_count.
#[test]
fn a_tree_git_will_not_remove_stays_with_its_cache() {
    let (dir, root, e) = pool("pool-shed-locked", 2, 1);
    let b2 = dir.join("repo/.worktrees/b2");
    git(&root, &["worktree", "lock", &b2.to_string_lossy()]);
    release(&root, "T02", &e);
    assert_eq!(names(&root), ["b1", "b2"]);
    assert!(b2.is_dir() && e.cache.join("b2/debug").is_dir());
    assert_eq!(dropped(&root), []);
}

// The floor's ask, as a runner makes it: the cache's root from the runner's own environment, and nothing where it names none - a
// test's or a stray process's, whose trees' names could be a real pool's.
// Asserts BUILDER_TREES_FROM_POOL.shed_past_count.
#[test]
fn the_floor_s_ask_drops_what_is_past_the_count_and_nothing_without_a_cache_named() {
    let (dir, root, e) = pool("pool-shed-floor", 8, 8);
    release(&root, "T08", &e);
    assert_eq!(shed::for_floor(&root, &|_| None), Vec::<PathBuf>::new());
    assert_eq!(names(&root).len(), 8);
    // a runner's environment names HOME alone (the live one's, 2026-12-19), its cache under it
    let home = dir.path().to_string_lossy().into_owned();
    let var = |k: &str| (k == "HOME").then(|| home.clone());
    let cached = dir.join(".cache/l7r-cargo-target/b8");
    std::fs::create_dir_all(cached.join("debug")).unwrap();
    // a count the runner's environment names stands over the default: 9 keeps all eight (500 T23)
    let nine = |k: &str| match k {
        "HOME" => Some(home.clone()),
        "L7R_BUILDER_POOL" => Some("9".to_owned()),
        _ => None,
    };
    assert_eq!(shed::for_floor(&root, &nine), Vec::<PathBuf>::new());
    // the count recorded nowhere here and named by no environment but the process's (a builder's own L7R_BUILDER_POOL), so the
    // pool's own default, 4 builders and 3 spare trees (499 T89), stands
    assert_eq!((builder_pool::CAP, builder_pool::SPARE), (4, 3));
    let b8 = dir.join("repo/.worktrees/b8");
    assert_eq!(shed::for_floor(&root, &var), [b8.clone()]);
    assert!(!b8.exists() && !cached.exists());
    // none left past the count; no repository, nothing dropped
    assert_eq!(shed::for_floor(&root, &var), Vec::<PathBuf>::new());
    assert_eq!(shed::for_floor(dir.path(), &var), Vec::<PathBuf>::new());
}

// `make builder-tree-drop TREE=b9` was refused as "not a pool tree" where `TREE=<path>` passed.
// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
#[test]
fn the_drop_takes_a_tree_s_bare_name() {
    let (dir, root, mut e) = pool("pool-drop-name", 2, 2);
    release(&root, "T02", &e);
    e.reason = "the pool shrinks".to_owned();
    for not in ["b", "b3", "b2/x"] {
        let said = run(&words(&["drop", not]), &root, &e);
        assert!(said.stderr.contains("is not a pool tree"), "{not}");
    }
    let done = run(&words(&["drop", "b2"]), &root, &e);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(names(&root), ["b1"]);
    assert!(!dir.join("repo/.worktrees/b2").exists() && !e.cache.join("b2").exists());
}

// 497 T07: a light tree holds no build cache and no place of the count's: past the count it stays, and it pushes no Rust tree past it.
// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
#[test]
fn a_light_tree_is_never_dropped_and_takes_no_place_of_the_count() {
    let (_dir, root, e) = pool("pool-shed-light", 2, 1);
    let light = root.join(".worktrees/light1");
    let at = light.to_string_lossy().into_owned();
    git(
        &root,
        &["worktree", "add", "-q", "--detach", &at, "staging"],
    );
    let mut trees = builder_pool::read_all(&common_of(&root));
    let first = builder_pool::Tree {
        tree: light.clone(),
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    };
    trees.insert(0, first);
    builder_pool::write(&common_of(&root), &trees).unwrap();
    release(&root, "T01", &e);
    release(&root, "T02", &e);
    assert_eq!(names(&root), ["light1", "b1"]);
    assert!(light.is_dir());
}

// 499 T89 (the GM 2026-12-21 ~06:05Z: "the tree limit should effectively be the builder limit plus three ... two repairs and one
// fix-up running while all builders were active"): with every builder of the recorded count at work, the three trees two repairs
// and a fix-up took are released and none is dropped - each builder keeps a warm tree and the spare ones keep their caches, at a
// release and at the floor; the clone's `tree-spare` set to 0, read at the next ask with no rebuild, drops them as before.
// Asserts BUILDER_TREES_FROM_POOL.shed_past_count.
#[test]
fn the_trees_a_repair_or_fix_up_took_past_the_builder_count_stay_warm() {
    let (dir, root, mut e) = pool("pool-shed-spare", 7, 7);
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    let record = |body: &str| std::fs::write(root.join(l7r_lane::switches::FILE), body).unwrap();
    record(r#"{"builders": {"state": "4"}}"#);
    assert_eq!(l7r_lane::tiers::builders_at(&root), Some(4));
    let cap = || {
        builder_pool::cap(
            "",
            l7r_lane::tiers::builders_at(&root),
            l7r_lane::tiers::tree_spare_at(&root),
        )
    };
    assert_eq!(cap(), 7);
    e.cap = cap();
    // b5 and b6 two repairs', b7 a fix-up's, released while T01 to T04's builders still work in b1 to b4
    for task in ["T05", "T06", "T07"] {
        release(&root, task, &e);
    }
    let home = dir.path().to_string_lossy().into_owned();
    let var = |k: &str| (k == "HOME").then(|| home.clone());
    for n in 5..=7 {
        std::fs::create_dir_all(dir.join(format!(".cache/l7r-cargo-target/b{n}/debug"))).unwrap();
    }
    assert_eq!(shed::for_floor(&root, &var), Vec::<PathBuf>::new());
    assert_eq!(names(&root), ["b1", "b2", "b3", "b4", "b5", "b6", "b7"]);
    assert_eq!(dropped(&root), []);
    for n in 1..=7 {
        assert!(e.cache.join(format!("b{n}/debug")).is_dir(), "b{n}");
    }
    // no spare recorded: the cap is the builder count, and the floor drops the three
    record(r#"{"builders": {"state": "4"}, "tree-spare": {"state": "0"}}"#);
    assert_eq!(cap(), 4);
    let gone = shed::for_floor(&root, &var);
    assert_eq!(gone.len(), 3, "{gone:?}");
    assert_eq!(names(&root), ["b1", "b2", "b3", "b4"]);
}
