// THE FREE TREES PAST THE POOL'S COUNT ARE DROPPED BY THE TOOL (494 T61): on 2026-12-19 at 05:5xZ batch lane-604 stopped at the disk
// floor (14.0 GB free of the 15 `L7R_DISK_FLOOR_GB` asks) with b7, b8 and b9 free and clean, 55 GB of build cache in them, and `make
// cache-clean` able to free nothing because a build always runs; the session dropped b8 and b9 by hand and 43 GB were free.
//
// WHEN: as a tree comes free ([`super::release`]: a hand-in's, a landing's or a hand release), and before a lane or tier runner stops
// at the floor ([`for_floor`], the lane_batch crate's `run/disk_floor.rs`), which then asks the floor again.
//
// WHAT: each tree past the pool's cap - past the first `env.cap` builders' trees on disk in the registry's order, held or free, the
// cap the count `make builders-set` records plus its `tree-spare` trees (499 T89), `L7R_BUILDER_POOL` over both, as the cache's
// budget keeps trees by position (`scratch_sweep_hooks/sweep/evict.rs`, 451 T526): a handout takes the first free tree in that order
// - that is free, not a tool's, and CLEAN: no uncommitted or untracked path, its HEAD a commit `staging` or `develop` holds, no
// process standing in it or its build cache and no builder the runner launched there alive. The longest idle goes first. The count
// is the recorded one, never the sampler's stepped one: a step down is minutes long, a dropped tree cold for 14 to 30 (2026-11-26).
//
// THE SPARE TREES (499 T89): the cap stands `tree-spare` (3) trees past the builder count, so the trees a repair's or fix-up's builder
// takes (468 T219) while every builder is at work stay warm; at a cap of the count alone such a tree was dropped at its first release
// and made cold the next time one was needed (b4, four times on 2026-12-21). A tree released by its own builder has that builder's
// shell standing in it, so it goes at the next release or at the floor, never under its builder. A repair's re-handout (`rehand.rs`)
// frees and takes in one step and drops nothing.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Tree};

use super::base::DEVELOP;
use super::occupied::cwd_in;
use super::start::STAGING;
use super::{git, launched, lock, pool, save, standing, Env, Pool};

// `tree`'s HEAD is a commit `staging` or `develop` holds and nothing in it is uncommitted, its ignored files aside; a git that did
// not answer says neither.
fn clean(tree: &Path) -> bool {
    let on =
        |branch: &str| git(tree, &["merge-base", "--is-ancestor", "HEAD", branch]).0 == Some(0);
    let (code, changed) = git(tree, &["status", "--porcelain", "-uall"]);
    code == Some(0) && changed.is_empty() && (on(STAGING) || on(DEVELOP))
}

// The trees of `trees` this rule drops, the longest idle first (the module's doc).
fn past(p: &Pool, trees: &[Tree], env: &Env) -> Vec<Tree> {
    let mut out: Vec<Tree> = trees
        .iter()
        // 497 T07: a light tree holds no build cache and no place of the count's, so it stays
        .filter(|t| !t.reserved() && !t.light() && t.tree.is_dir())
        .skip(env.cap)
        .filter(|t| t.free() && clean(&t.tree))
        // 500 T06: a tree a close-out holds stays
        .filter(|t| super::close_out::holding(&p.common, &t.tree).is_none())
        .filter(|t| {
            !cwd_in(&env.proc, &t.tree)
                && !cwd_in(&env.proc, &builder_pool::cache(&env.cache, &t.tree))
                && launched::working(&p.common, &env.proc, &t.tree).is_none()
        })
        .cloned()
        .collect();
    out.sort_by(|a, b| a.since.cmp(&b.since));
    out
}

// PROCESS: BUILDER_TREES_FROM_POOL.shed_past_count
// The free clean trees past the count dropped, each with its build cache, its registry entry and a `drop` line of the pool's log
// naming why: what was said, and the trees gone. `git worktree remove` runs without `--force`, so a tree locked, or changed since it
// was read, stays with its cache.
pub(super) fn shed(p: &Pool, env: &Env) -> (String, Vec<PathBuf>) {
    let _turn = lock(&p.common, env.lock_tries);
    let mut trees = builder_pool::read_all(&p.common);
    let (mut said, mut gone) = (String::new(), Vec::new());
    for t in past(p, &trees, env) {
        let at = t.tree.to_string_lossy().into_owned();
        if git(&p.clone, &["worktree", "remove", &at]).0 != Some(0) {
            continue;
        }
        trees.retain(|x| x.tree != t.tree);
        let why = format!(
            "free and clean past the pool's cap of {}, idle since {} (494 T61)",
            env.cap, t.since
        );
        let cache = standing::forget(p, env, &t.tree, &why);
        let _ = writeln!(
            said,
            "builder-tree: {at} and its build cache {} are dropped - {why}",
            cache.display()
        );
        gone.push(t.tree);
    }
    if !gone.is_empty() {
        said.push_str(&save(p, &trees));
    }
    (said, gone)
}

// The runner's ask at the disk floor: [`shed`] in the pool of the coordinator's tree `at`, the trees gone. The build cache's root and
// the count's `L7R_BUILDER_POOL` are read from the runner's environment `var` alone, and where that names no cache nothing is dropped:
// a cache is named for its tree, so a fixture's `b9` must never reach the machine's, and a builder's own `L7R_BUILDER_POOL` never
// moves a fixture's count (500 T23: 9 in 500 T16's builder kept the fixture's `b5`).
#[must_use]
pub fn for_floor(at: &Path, var: &dyn Fn(&str) -> Option<String>) -> Vec<PathBuf> {
    let set = |k: &str| var(k).filter(|v| !v.is_empty());
    let cache = set("L7R_BUILDER_CACHE")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(set("HOME")?).join(".cache/l7r-cargo-target")));
    let (Some(cache), Ok(p)) = (cache, pool(at)) else {
        return Vec::new();
    };
    let env = Env {
        cache,
        cap: builder_pool::cap(
            &set("L7R_BUILDER_POOL").unwrap_or_default(),
            l7r_lane::tiers::builders_at(at),
            l7r_lane::tiers::tree_spare_at(at),
        ),
        ..Env::at(at)
    };
    shed(&p, &env).1
}
