// The cache's budget held. Live trees fill the cache by themselves, and their build directories are never removed whole, so without
// this the sweep could free next to nothing and the budget would be a number that nothing held.
//
// The rule: past the budget (or, from the low-disk trigger, short of the free-space share), whole profiles of live trees' build
// directories go - `debug/`, `cover-gate/`, `tool/`, each a child directory, never the build directory's own files (the guard's kept
// `l7r-guard.good`, the run lock and record) - until the shortfall is met. A profile goes only where
// - it is not in the mirror's build directory (the guard hook runs its kept binary), not in a kept builder pool tree's (below), and
//   not in a build directory in use (`cargo::in_use`: a live process holds a path under it, or its run record names a live member);
// - nothing in it changed in the last `L7R_CACHE_IDLE_HOURS`.
//
// The order: idle trees' profiles first. A tree is idle where none of its trees exists (a landing tree between landings, a name the
// suites build into), or where each one's HEAD log (`.git/logs/HEAD`: a commit, a checkout, a reset) is older than the knob and no
// live process has its cwd, its binary or an open file in it. Only then an active tree's idle profile goes (a coverage family no gate
// has run since), so a tree in use keeps its working set longest. Within each group, the least recently built goes first.
//
// A profile taken is a cold rebuild of that profile on its tree's next build, minutes of work; it is still better than a full disk,
// which fails every build. Profiles are judged one by one, not a tree at a time, because one small tool build would otherwise keep a
// tree's large, cold coverage set.
//
// The kept pool trees. A pool tree is kept whole where it is held, where it is the landing lane's (at the layout's place for it, named
// `<clone>-land`, or held by `lane`; any of these keeps it), or where it is among the first trees of its own clone's registry that are
// on disk, as many as the pool's cap. Neither the lane's tree, another tool's nor a light builder's is counted. A handout takes the
// first free tree in the registry's order (`builder_tree::take`), so at the cap no handout reaches a tree past them, and a free tree
// past them is an ordinary idle tree here. They are kept by position, not by the count less the held: that would chill a tree early in
// the order while a later one is held, and the next handout would take it cold, its first checks then taking minutes instead of
// seconds.
//
// The cap is `builder_pool::cap`'s, the builder count (`L7R_BUILDERS`, else `make builders-set`'s) plus the `tree-spare` trees that a
// repair or fix-up takes while every builder is at work: the line past which `task_tree`'s `shed.rs` drops trees. At the builder count
// alone a free spare tree, which the pool keeps for its warm cache, would lose it here. `L7R_BUILDER_POOL` is not read: it is one
// command's word over its own pool, never the machine's sweep's. The trees kept may pass the budget by themselves; the disk floor
// stays the guard on the space.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use l7r_base::layout::{self, Layout};

use super::cargo::{in_use, BUILT_INTO};
use super::{bytes, children, newest, Config};

// A profile the budget may take: where, its size, when it was last built, and its tree's rank (0 idle, 1 active).
struct Candidate {
    path: PathBuf,
    bytes: u64,
    built: SystemTime,
    rank: u8,
}

// The profiles to remove to free `need` bytes, in the order taken, each with why; none where `need` is 0.
// PROCESS: DISK_SWEPT_BY_AGE.idle_profiles
pub(super) fn choose(
    c: &Config,
    need: u64,
    cutoff: SystemTime,
    held: &[PathBuf],
) -> Vec<(PathBuf, &'static str)> {
    if need == 0 {
        return Vec::new();
    }
    let mirror = c
        .mirror
        .file_name()
        .map(|n| n.to_string_lossy().into_owned());
    // a kept pool tree's build directory is never the budget's: a free pool tree is idle by this rule's own ranking, so its profiles
    // would go first and the next builder would be handed a cold tree, which the pool exists to prevent
    let pool = kept(c);
    let mut found = Vec::new();
    for (target, name, meta) in children(&c.cargo) {
        if !meta.is_dir()
            || Some(&name) == mirror.as_ref()
            || pool.contains(&name)
            || in_use(&target, held, &c.proc)
        {
            continue;
        }
        let rank = u8::from(active(c, &name, cutoff, held));
        for (profile, _, m) in children(&target) {
            match newest(&profile) {
                Some(built) if m.is_dir() && built < cutoff => found.push(Candidate {
                    bytes: bytes(&profile),
                    path: profile,
                    built,
                    rank,
                }),
                _ => {}
            }
        }
    }
    found.sort_by(|a, b| a.rank.cmp(&b.rank).then(a.built.cmp(&b.built)));
    let mut freed = 0;
    let mut out = Vec::new();
    for cand in found {
        if freed >= need {
            break;
        }
        freed += cand.bytes;
        out.push((
            cand.path,
            if cand.rank == 0 {
                "the cache past its budget: an idle tree's profile, least recently built"
            } else {
                "the cache past its budget: an active tree's profile, idle past the knob"
            },
        ));
    }
    out
}

// The names of the pool trees whose build directories the budget never takes: in each registry ([`registries`]), a held tree, the
// lane's tree, and the first of the rest that are on disk (a handout skips a tree gone from disk), in the registry's order, up to the
// pool's cap. The builder count in that cap is the clone's own recorded one (`make builders-set`) where the environment names none.
// PROCESS: DISK_SWEPT_BY_AGE.idle_profiles
fn kept(c: &Config) -> Vec<String> {
    let mut out = Vec::new();
    for (clone, common) in registries(c) {
        let mut handed = 0;
        let cap = l7r_base::builder_pool::cap(
            "",
            c.builders.or_else(|| l7r_lane::tiers::builders_at(&clone)),
            l7r_lane::tiers::tree_spare_at(&clone),
        );
        // the lane's tree by its role's name, wherever the layout makes it (`<clone>-land`, or `.worktrees/land` in the develop branch
        // layout)
        let land_tree = Layout::from_common(&common).role_tree("land");
        // the registry whole: `read` leaves the lane's tree out
        for t in l7r_base::builder_pool::read_all(&common) {
            let Some(name) = t.tree.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                continue;
            };
            let lane = name.ends_with("-land")
                || t.tree == land_tree
                || t.feature == "lane"
                || t.tasks.iter().any(|k| k == "lane");
            // a tool's tree (the correctness tier's, the coordinator's) is no builder's and is not counted; it is kept while it is
            // held. And a light builder's tree, which builds nothing, takes no warm tree's place in the count
            let within = !lane && !t.reserved() && !t.light() && t.tree.is_dir() && handed < cap;
            handed += usize::from(within);
            if lane || within || !t.free() {
                out.push(name);
            }
        }
    }
    out
}

// Each registry the sweep keeps trees of, once, with a tree of it: the main checkout's (`c.mirror`, the develop branch layout's one
// registry), then each tree's under the clones directory in name order. Each is resolved by the layout resolver, because a worktree's
// `.git` is a file naming its clone's, and `<tree>/.git` read as a directory would give an empty registry. A directory with no `.git`
// of its own is skipped, never resolved upward (to the mirror's). `builder_pool::pools` walks the same way.
fn registries(c: &Config) -> Vec<(PathBuf, PathBuf)> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&c.clones)
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    dirs.sort();
    let mut out: Vec<(PathBuf, PathBuf)> = Vec::new();
    for dir in std::iter::once(c.mirror.clone()).chain(dirs) {
        let common = dir
            .join(".git")
            .exists()
            .then(|| layout::common_dir(&dir))
            .flatten();
        if let Some(common) = common.filter(|k| out.iter().all(|(_, o)| o != k)) {
            out.push((dir, common));
        }
    }
    out
}

// A tree of this name is in use: one exists (the clone of that name, a registered worktree of it) whose HEAD moved since `cutoff` or
// where a live process has its cwd, its binary or an open file. A name the suites build into (`BUILT_INTO`) or whose trees are all
// gone is idle.
// PROCESS: DISK_SWEPT_BY_AGE.idle_profiles
fn active(c: &Config, name: &str, cutoff: SystemTime, held: &[PathBuf]) -> bool {
    if BUILT_INTO.contains(&name) {
        return false;
    }
    let mut trees: Vec<PathBuf> = vec![c.clones.join(name)];
    trees.extend(
        super::worktrees(c)
            .into_iter()
            .map(|w| w.tree)
            .filter(|t| t.file_name().is_some_and(|n| n == name)),
    );
    trees.iter().filter(|t| t.is_dir()).any(|t| {
        held.iter().any(|h| h.starts_with(t)) || head_moved(t).is_some_and(|m| m >= cutoff)
    })
}

// When the tree's HEAD last moved: its HEAD log's mtime (`.git/logs/HEAD`, a worktree's in its administrative directory).
fn head_moved(tree: &Path) -> Option<SystemTime> {
    let git = tree.join(".git");
    let dir = if git.is_dir() {
        git
    } else {
        // a relative `gitdir:` is the `.git` file's directory's (`worktree.useRelativePaths`); an absolute one replaces it
        let text = std::fs::read_to_string(&git).ok()?;
        tree.join(text.trim().strip_prefix("gitdir:")?.trim())
    };
    let t = std::fs::metadata(dir.join("logs/HEAD"))
        .ok()?
        .modified()
        .ok()?;
    (t > UNIX_EPOCH).then_some(t)
}

#[cfg(test)]
mod tests;
