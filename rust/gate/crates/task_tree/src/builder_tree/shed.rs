// The free trees past the pool's count are dropped by the tool. Their build caches are large, and the cache's own sweep cannot be
// counted on to free them, since `make cache-clean` can free nothing while a build runs: a batch could stop at the disk floor
// (`L7R_DISK_FLOOR_GB`) with tens of gigabytes held by trees nobody uses.
//
// This runs as a tree comes free ([`super::release`]: a hand-in's, a landing's or a hand release), and before a lane or tier
// runner stops at the floor ([`for_floor`], from the lane_batch crate's `run/disk_floor.rs`), which then asks the floor again.
//
// It drops each tree past the pool's cap, the longest idle first. Past the cap means past the first `env.cap` builders' trees on
// disk in the registry's order, held or free, since a handout takes the first free tree in that order; the build cache's budget
// keeps trees by the same position (`scratch_sweep_hooks/sweep/evict.rs`). The tree must be free, not a tool's, and clean: no
// uncommitted or untracked path, its HEAD a commit that `staging` or `develop` holds, no process standing in it or in its build
// cache, and no builder that the runner launched there alive.
//
// The cap is the count `make builders-set` records plus `tree-spare` more, or `L7R_BUILDER_POOL` in place of both. It is the
// recorded count, never the one the sampler steps down for some minutes, since a tree dropped then would be cold for 14 to 30.
// The spare trees are those that a repair's or a fix-up's builder takes while every other builder is at work: at a cap of the
// count alone each would be dropped at its first release and made again, cold, the next time one was needed.
//
// A tree released by its own builder still has that builder's shell standing in it, so it goes at the next release or at the
// floor, never under its builder. A repair's second handout (`rehand.rs`) frees and takes in one step, and drops nothing.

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
    let (code, changed) = git(tree, &["status", "--porcelain"]);
    code == Some(0) && changed.is_empty() && (on(STAGING) || on(DEVELOP))
}

// The trees of `trees` this rule drops, the longest idle first (the module's doc).
fn past(p: &Pool, trees: &[Tree], env: &Env) -> Vec<Tree> {
    let mut out: Vec<Tree> = trees
        .iter()
        // a light tree has no build cache and no place in the count, so it stays
        .filter(|t| !t.reserved() && !t.light() && t.tree.is_dir())
        .skip(env.cap)
        .filter(|t| t.free() && clean(&t.tree))
        // a tree held for a close-out stays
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

// The runner's ask at the disk floor: [`shed`] in the pool of the coordinator's tree `at`, the trees gone. The build cache's root
// and `L7R_BUILDER_POOL` are read from the runner's environment `var` alone, and where that names no cache nothing is dropped. A
// cache is named for its tree, so a test fixture's `b9` must never reach the machine's own; nor may the `L7R_BUILDER_POOL` of the
// builder that runs a test move the fixture's count.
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
