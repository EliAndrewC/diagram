// The cargo target cache's share of the sweep. Every tree that builds gets its own `~/.cache/l7r-cargo-target/<tree name>/`
// (`scripts/gates/l7r-gate.sh`), which outlives the tree, and inside it cargo keeps one variant of a crate for each path and flag set
// it was ever built with. Nothing but this sweep removes either.
//
// The rule: a build directory named for no live tree - neither the mirror nor any clone under the clones directory - goes once proven
// dead, with no idle wait. The mirror's and every clone's are never removed whole; past the budget a live tree's idle profiles go
// instead (`evict.rs`), and then its crates' old variants (`variants.rs`). Where the clones directory cannot be read, no build
// directory is removed whole, unless the main checkout has the develop branch layout, whose registered worktrees name the live trees.
//
// Proven dead: no current code path builds into its name and every tree its dep-info names is gone. One whose dep-info cannot be read
// is kept. That no registered worktree has the name is no proof: it may be a plain clone's outside the clones directory, or a name
// that the hooks suites build into (`BUILT_INTO`).
//
// What at the cache's root is no build directory goes once idle past the threshold and held by none: a loose file (`loose`), and a
// shell of cargo's markers alone (`shell`). The root's own `CACHEDIR.TAG` stays, since it marks the whole cache as one to backup
// tools.
//
// The live trees: a tree's build directory is named for its basename, so a worktree made outside the clones directory builds into a
// directory shared by every tree of that name. A name any registered worktree of the mirror or a clone still has is live, and so are a
// clone's landing trees (`LANDING`), whether or not they are on disk. A build directory a live process holds (its cwd, binary or an
// open file under it, cargo's build lock among them) or whose run record (`rust-checks-run.json`, `l7r-gate rust`'s run lock) names a
// live member is kept whole, nothing inside it removed.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use l7r_base::layout;

use super::{children, Config};

// The stores where cargo keeps one entry a variant.
pub(super) const STORES: [&str; 4] = ["deps", "incremental", ".fingerprint", "build"];
// The names a current code path builds into whatever tree last used them. `clone` is the hooks suites' fixture clones, which run the
// real wrapper. `land-head` is the tree in which the landing lane runs `make lint-fix` on a batch's red crates while the batch's
// review still runs, its head start (`SIDE` in the lane crate's `lane_batch/src/run/fixup/head.rs`). Its worktree is made anew and
// removed at each head start, so between them its directory would read as dead, and the next head start would build `l7r-gate` from
// nothing, which takes minutes. Kept, the binary there is run, and a build it owes starts warm.
pub(crate) const BUILT_INTO: [&str; 2] = ["clone", "land-head"];
// A clone's landing trees beside it: the landing's worktree, the tooling landing's worktree and that landing's guard build.
const LANDING: [&str; 3] = ["-land", "-tooling", "-land-tooling"];
// What the cache's sweep removes, each with why.
pub(super) fn plan(
    c: &Config,
    cutoff: SystemTime,
    held: &[PathBuf],
    budget: Budget,
) -> Vec<(PathBuf, &'static str)> {
    let mut out = Vec::new();
    if !std::fs::symlink_metadata(&c.cargo).is_ok_and(|m| m.is_dir()) {
        return out;
    }
    let live = trees(c);
    for (target, name, meta) in children(&c.cargo) {
        if in_use(&target, held, &c.proc) {
            continue;
        }
        // what at the root is no build directory: a shell of cargo's markers goes here, once idle; a loose file is `loose`'s, planned
        // while a build runs too
        if !meta.is_dir() {
            continue;
        }
        if shell(&target, &name, live.as_deref()) {
            if super::idle(&target, cutoff) {
                out.push((target, LOOSE));
            }
            continue;
        }
        // no idle wait: proven dead, nothing builds into it again, and a build running in it is `in_use`
        if dead(&target, &name, live.as_deref()) {
            out.push((target, DEAD));
        }
    }
    // past the budget, an idle profile of a live tree's (`evict.rs`), for what the dead ones leave short
    let dead: u64 = out.iter().map(|(p, _)| super::bytes(p)).sum();
    let profiles = super::evict::choose(c, budget.need.saturating_sub(dead), budget.idle, held);
    out.extend(profiles);
    out
}

// Why a dead build directory goes; `take` lets it go while a build runs elsewhere, asking `still_dead` again.
pub(super) const DEAD: &str =
    "a build directory proven dead (no code path builds into its name, every tree it was built from gone)";
// Why a removed scratch worktree's build directory goes, taken as a `DEAD` one is.
pub(super) const WITH_TREE: &str = "the build directory of the scratch worktree removed with it";

// A build directory proven dead, planned while a build runs elsewhere as well as not: no later run can reuse it, and the share of the
// sweep that waits for no build to run anywhere may wait for days, since one nearly always does. A build into it holds a path under it
// (`in_use`, its `.cargo-lock` open), and `take` asks `still_dead` just before removal, so a tree of its name made since the plan
// keeps it. A shell of cargo's markers stays in the plan that waits for builds, since a build may start into one and it holds only a
// few kilobytes.
// PROCESS: DISK_SWEPT_BY_AGE.dead_directory
pub(super) fn gone(c: &Config, held: &[PathBuf]) -> Vec<(PathBuf, &'static str)> {
    let live = trees(c);
    children(&c.cargo)
        .into_iter()
        .filter(|(t, n, m)| m.is_dir() && !in_use(t, held, &c.proc) && dead(t, n, live.as_deref()))
        .map(|(t, _, _)| (t, DEAD))
        .collect()
}

// At removal: the build directory still proven dead and held by no live process; false where `/proc` could not be read.
// PROCESS: DISK_SWEPT_BY_AGE.dead_directory
pub(super) fn still_dead(c: &Config, target: &Path, held: Option<&[PathBuf]>) -> bool {
    let name = target.file_name().map(|n| n.to_string_lossy().into_owned());
    match (held, name) {
        (Some(held), Some(name)) => {
            !in_use(target, held, &c.proc) && dead(target, &name, trees(c).as_deref())
        }
        _ => false,
    }
}

// Why a loose file goes: `take` lets it go while a build runs.
pub(super) const STRAY: &str =
    "a loose file no build reads or writes (at the cache's root, or a profile at a coverage directory's target top)";

// The loose files idle since `cutoff` (a held one is left out with every plan's, `items`): every file at the cache's root but
// `CACHEDIR.TAG`, and a `*.profraw` at the top of a build directory's `cover-<family>/target/`. They are planned while a build runs as
// well as not, since no build reads or writes such a file and the share that waits for no build to run seldom gets its turn.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
pub(super) fn loose(c: &Config, cutoff: SystemTime) -> Vec<(PathBuf, &'static str)> {
    let mut found: Vec<PathBuf> = Vec::new();
    for (entry, name, meta) in children(&c.cargo) {
        if !meta.is_dir() {
            if name != MARKERS[1] {
                found.push(entry);
            }
            continue;
        }
        for (cover, family, m) in children(&entry) {
            if m.is_dir() && family.starts_with("cover-") {
                found.extend(
                    children(&cover.join("target"))
                        .into_iter()
                        .filter(|(_, n, m)| m.is_file() && n.ends_with(".profraw"))
                        .map(|(p, _, _)| p),
                );
            }
        }
    }
    found
        .into_iter()
        .filter(|p| super::idle(p, cutoff))
        .map(|p| (p, STRAY))
        .collect()
}

// A build directory proven dead: no live tree has its name (None, the clones directory unread: none is), no code path builds into
// it, and every tree its dep-info names is gone.
// PROCESS: DISK_SWEPT_BY_AGE.dead_directory
pub(super) fn dead(target: &Path, name: &str, live: Option<&[String]>) -> bool {
    live.is_some_and(|l| !l.iter().any(|n| n == name))
        && !BUILT_INTO.contains(&name)
        && built_from(target).is_some_and(|trees| trees.iter().all(|t| !t.exists()))
}

// The files cargo writes at a target directory's root before it builds anything; a directory holding nothing else is a shell.
const MARKERS: [&str; 2] = [".rustc_info.json", "CACHEDIR.TAG"];
const LOOSE: &str =
    "no build directory at the cache's root (a loose file, or a shell of cargo's markers alone)";

// A shell: a directory of no live tree's name that holds nothing but cargo's markers, so nothing built is lost with it. That it has no
// subdirectory would be no test: a directory with none may hold a kept guard binary. A build starting into a shell is safe whether or
// not the idle wait applies (past the budget the cutoff is now): the cache's share is planned only while no build runs, `take` asks
// again before each removal, and a held path is `in_use`.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
fn shell(target: &Path, name: &str, live: Option<&[String]>) -> bool {
    live.is_some_and(|l| !l.iter().any(|n| n == name))
        && std::fs::read_dir(target).is_ok_and(|d| {
            d.flatten().all(|e| {
                e.file_type().is_ok_and(|t| t.is_file())
                    && MARKERS.iter().any(|m| e.file_name() == *m)
            })
        })
}

// What the cache's budget asks of a plan: the bytes to free (0 within the budget), and the time before which a live tree's profile
// counts idle.
#[derive(Clone, Copy)]
pub(crate) struct Budget {
    pub need: u64,
    pub idle: SystemTime,
}

// The names of the trees whose build directories are never removed whole: the mirror's, every clone's, their landing trees' and every
// registered worktree's. None where the clones directory cannot be read, unless the main checkout has the develop branch layout.
pub(super) fn trees(c: &Config) -> Option<Vec<String>> {
    // in the develop branch layout, which the layout resolver tells from the main checkout, the registered worktrees and the landing
    // trees' roles are the live trees, so a clones directory that is gone or was never made reads as none, not as unread
    let layout = layout::Layout::of(&c.mirror).filter(|l| l.shape() == layout::Shape::Layout);
    let clones = match std::fs::read_dir(&c.clones) {
        Ok(d) => d.flatten().collect(),
        Err(_) if layout.is_some() => Vec::new(),
        Err(_) => return None,
    };
    let mut names: Vec<String> = clones
        .iter()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let tooling: Vec<String> = names
        .iter()
        .flat_map(|n| LANDING.iter().map(move |s| format!("{n}{s}")))
        .collect();
    names.extend(tooling);
    // the same landing trees made at their roles under `.worktrees/` (`land`, `tooling`, `land-tooling`), whether or not on disk
    names.extend(layout.iter().flat_map(|l| {
        LANDING.iter().filter_map(|s| {
            l.role_tree(s.trim_start_matches('-'))
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
        })
    }));
    names.extend(
        c.mirror
            .file_name()
            .map(|n| n.to_string_lossy().into_owned()),
    );
    names.extend(
        worktrees(c)
            .into_iter()
            .filter_map(|w| w.tree.file_name().map(|n| n.to_string_lossy().into_owned())),
    );
    Some(names)
}

// The trees a build directory was built from, read from its profiles' top dep-info (`<target>/<profile>/*.d` and one more level,
// `cover-gate/target`'s, never a store): each source path's part before `/rust/`. None where none reads, so a build directory that
// cannot be proven dead is kept.
// PROCESS: DISK_SWEPT_BY_AGE.dead_directory
pub(super) fn built_from(target: &Path) -> Option<Vec<PathBuf>> {
    let mut deps = Vec::new();
    dep_info(target, 3, &mut deps);
    let mut trees: Vec<PathBuf> = Vec::new();
    for d in deps {
        let text = std::fs::read_to_string(&d).unwrap_or_default();
        let sources = text.split_once(": ").map_or("", |(_, s)| s);
        for word in sources.split_whitespace() {
            if let Some((tree, _)) = word.split_once("/rust/") {
                let tree = PathBuf::from(tree);
                if tree.is_absolute() && !trees.contains(&tree) {
                    trees.push(tree);
                }
            }
        }
    }
    (!trees.is_empty()).then_some(trees)
}

fn dep_info(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    for (path, name, meta) in children(dir) {
        if meta.is_dir() && depth > 1 && !STORES.contains(&name.as_str()) {
            dep_info(&path, depth - 1, out);
        } else if meta.is_file() && path.extension().is_some_and(|e| e == "d") {
            out.push(path);
        }
    }
}

// A registered worktree of the mirror or a clone whose tree still exists: the tree, the repository it belongs to, and its
// administrative directory (`<repo>/.git/worktrees/<id>`).
pub(crate) struct Worktree {
    pub tree: PathBuf,
    pub repo: PathBuf,
    pub admin: PathBuf,
}

// Every registered worktree of the mirror and of each clone (`.git/worktrees/*/gitdir`, its tree the `.git` file's directory), the
// ones whose tree is gone left out (`git worktree prune`'s to drop).
pub(crate) fn worktrees(c: &Config) -> Vec<Worktree> {
    let repos = std::fs::read_dir(&c.clones)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .chain(std::iter::once(c.mirror.clone()));
    let mut out = Vec::new();
    for repo in repos {
        for (admin, _, _) in children(&repo.join(".git/worktrees")) {
            let gitdir = std::fs::read_to_string(admin.join("gitdir")).unwrap_or_default();
            let tree = Path::new(gitdir.trim()).parent().unwrap_or(Path::new(""));
            if tree.is_dir() {
                out.push(Worktree {
                    tree: tree.to_path_buf(),
                    repo: repo.clone(),
                    admin,
                });
            }
        }
    }
    out
}

// A build directory something uses now: a live process holds a path under it, or a run record in it (`rust-checks-run.json`, at
// most three down: the target's own and a coverage family's `view/<crate>`) names a member whose process still runs.
// PROCESS: DISK_SWEPT_BY_AGE.live_kept
pub(super) fn in_use(target: &Path, held: &[PathBuf], proc: &Path) -> bool {
    held.iter().any(|h| h.starts_with(target)) || run_member_alive(target, 3, proc)
}

pub(super) fn run_member_alive(dir: &Path, depth: usize, proc: &Path) -> bool {
    let record = std::fs::read_to_string(dir.join("rust-checks-run.json")).unwrap_or_default();
    let v: serde_json::Value = serde_json::from_str(&record).unwrap_or_default();
    let members = v["members"].as_array().map_or(&[][..], Vec::as_slice);
    let live = members.iter().any(|m| {
        let pid = m["pid"].as_u64().unwrap_or(0);
        pid > 0 && started(proc, pid).is_some_and(|s| Some(s) == m["start"].as_u64())
    });
    live || (depth > 1
        && children(dir)
            .into_iter()
            .any(|(p, _, m)| m.is_dir() && run_member_alive(&p, depth - 1, proc)))
}

// A process's start in clock ticks since boot (`/proc/<pid>/stat`'s 22nd field), None where it does not run.
pub(super) fn started(proc: &Path, pid: u64) -> Option<u64> {
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    stat.rsplit_once(") ")?
        .1
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()
}

#[cfg(test)]
mod tests;
