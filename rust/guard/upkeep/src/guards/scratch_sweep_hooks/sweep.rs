// What the sweep removes. The root's own children and its slug directories' children are read with `lstat` - a symlink is never
// followed, never descended, never removed - and judged idle by the newest mtime anywhere inside, a session by its transcript as well
// where it has one. Every live process's cwd, binary and open files are read from `/proc` first; an entry holding one is kept, and
// where `/proc` cannot be read nothing is removed.

use std::fs::Metadata;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::Config;

mod cargo;
pub(super) mod dead;
mod evict;
pub(crate) mod hourly;
pub(crate) use dead::{due as dead_due, moved as dead_moved, sweep as dead_builds};
pub(crate) mod leftovers;
mod old;
mod prune;
pub(crate) mod replaced;
#[cfg(test)]
pub(crate) use prune::WHY as PRUNED;
mod tmp;
mod trees;
mod variants;

// An entry the sweep removes: where, its size on disk, and why it is finished.
pub(crate) struct Item {
    pub path: PathBuf,
    pub bytes: u64,
    pub why: &'static str,
}

// Every entry idle past the threshold and held by no live process, the current session's excepted: the age shares, then the
// cache's. `listed` is what a dry run's dead builds would free, still on the disk.
pub(crate) fn plan(c: &Config, now: SystemTime, listed: u64) -> Vec<Item> {
    let (Some(root), Some(live)) = (real_root(&c.root), live_paths(&c.proc)) else {
        return Vec::new();
    };
    let mut out = aged(c, &root, now);
    out.extend(share(c, &live, budgeted(c, now, (0, listed))));
    let mut out = items(out, &live);
    out.extend(outside_plan(c, now));
    out
}

// The cache's share of each folder on the external drive that is there.
// PROCESS: DISK_SWEPT_BY_AGE.outside_swept_too
pub(crate) fn outside_plan(c: &Config, now: SystemTime) -> Vec<Item> {
    let all = c.outside_there();
    all.iter()
        .flat_map(|o| cache_plan(o, now, (0, 0)))
        .collect()
}

// The cache's whole share: the dead build directories and the idle profiles, the prune's stale builds and the loose files, then live
// variants for what those leave short (`variants.rs`). A build holds the build directory it is in and no other (`cargo::in_use`): were
// the share to wait until none ran anywhere, it would seldom get its turn, since one nearly always does, and nothing would hold the
// cache to its budget.
// PROCESS: DISK_SWEPT_BY_AGE.variants_last
fn share(c: &Config, live: &[PathBuf], budget: cargo::Budget) -> Vec<(PathBuf, &'static str)> {
    let planned = cargo::plan(c, budget.idle, live, budget);
    let mut out = merge(planned, prune::plan(c, live));
    out.extend(cargo::loose(c, budget.idle));
    out.extend(variants::plan(c, budget.need, live, &out));
    out
}

// `pruned` added to a plan, but for what lies at or under a path already in it (a dead build directory going whole, a profile evicted).
fn merge(
    mut out: Vec<(PathBuf, &'static str)>,
    pruned: Vec<(PathBuf, &'static str)>,
) -> Vec<(PathBuf, &'static str)> {
    let planned: std::collections::BTreeSet<PathBuf> = out.iter().map(|(p, _)| p.clone()).collect();
    out.extend(
        pruned
            .into_iter()
            .filter(|(p, _)| !p.ancestors().any(|a| planned.contains(a))),
    );
    out
}

// The age shares alone, held by no live process: the low-disk trigger runs them too, a build running or not.
pub(crate) fn aged_plan(c: &Config, now: SystemTime) -> Vec<Item> {
    let (Some(root), Some(live)) = (real_root(&c.root), live_paths(&c.proc)) else {
        return Vec::new();
    };
    items(aged(c, &root, now), &live)
}

// Every share judged by age: the root's sessions, loose entries and finished sessions' scratchpad entries, the task outputs, `/tmp`'s
// scratch, the first-prompt marks, and the clones' review snapshots, dead generation-cache stores and copies of an event log
// (`leftovers.rs`).
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
fn aged(c: &Config, root: &Path, now: SystemTime) -> Vec<(PathBuf, &'static str)> {
    // a session whose process still runs is live however long its transcript has been quiet; where the registry cannot be read, no
    // session directory is judged at all
    let running = running_sessions(&c.sessions, &c.proc);
    let cutoff = now.checked_sub(c.age).unwrap_or(UNIX_EPOCH);
    let mut out = Vec::new();
    for (entry, name, meta) in children(root) {
        if !(name.starts_with('-') && meta.is_dir()) {
            if tmp::unused(&entry, cutoff) {
                out.push((entry, "loose, nothing inside changed"));
            }
            continue;
        }
        let Some(running) = running.as_ref() else {
            continue;
        };
        for (session, id, _) in children(&entry) {
            if id == c.keep || running.contains(&id) {
                continue;
            }
            let transcript = c.projects.join(&name).join(format!("{id}.jsonl"));
            match std::fs::metadata(&transcript).and_then(|m| m.modified()) {
                // both: a subagent writing into its session's scratch moves no line of the session's own transcript
                Ok(t) if t < cutoff && tmp::unused(&session, cutoff) => {
                    out.push((session, "its transcript idle, nothing inside changed"));
                }
                Err(_) if tmp::unused(&session, cutoff) => {
                    out.push((session, "no transcript, nothing inside changed"));
                }
                // A finished session's scratchpad, entry by entry: a session no process runs whose transcript or files moved within
                // the threshold (resumed, or written by a subagent) would else keep its whole scratchpad, however old most of it. Each
                // top-level entry of its `scratchpad/` goes once nothing inside changed; a running session's, and the prompting
                // one's, are never judged.
                Ok(_) | Err(_) => out.extend(
                    children(&session.join("scratchpad"))
                        .into_iter()
                        .filter(|(p, _, _)| tmp::unused(p, cutoff))
                        .map(|(p, _, _)| {
                            (
                                p,
                                "a finished session's scratchpad entry, nothing inside changed",
                            )
                        }),
                ),
            }
        }
    }
    let ago = |d: std::time::Duration| now.checked_sub(d).unwrap_or(UNIX_EPOCH);
    // an output inside a session already going whole is not listed twice
    for output in tmp::outputs(root, ago(c.outputs_age)) {
        if !out.iter().any(|(p, _)| output.0.starts_with(p)) {
            out.push(output);
        }
    }
    out.extend(tmp::idle_scratch(c, ago(c.tmp_age), cutoff));
    // a session's first-prompt mark, kept a month: one gone too soon only sweeps once more
    out.extend(
        children(&c.state.join("seen"))
            .into_iter()
            .filter(|(p, _, _)| idle(p, ago(std::time::Duration::from_secs(30 * 86_400))))
            .map(|(p, _, _)| (p, "a session's first-prompt mark")),
    );
    out.extend(leftovers::snapshots(c, ago(c.snapshot_age)));
    out.extend(leftovers::dead_stores(c, cutoff));
    out.extend(leftovers::event_copies(c, cutoff));
    out
}

// The landed tasks' own directories in the git directory `git` (`leftovers::landed`), held by no live process; none where `/proc`
// cannot be read.
// PROCESS: DISK_SWEPT_BY_AGE.landed_scratch
pub(crate) fn landed_leftovers(c: &Config, git: &Path, numbers: &[u64]) -> Vec<Item> {
    let Some(live) = live_paths(&c.proc) else {
        return Vec::new();
    };
    items(leftovers::landed(git, numbers), &live)
}

// The landed tasks' scratch worlds in the landing session's scratchpad (`leftovers::scratchpad`): a bare `t<N>` entry but for a number
// of `numbers` another feature holds open, started or not (`leftovers::open_elsewhere`); an entry naming this feature (`<F>-t<N>`) for
// every number of `landed`, the shared ones too. Held by no live process; none where `/proc` cannot be read.
// PROCESS: DISK_SWEPT_BY_AGE.landed_scratch
pub(crate) fn landed_scratchpad(
    c: &Config,
    feature: &str,
    starts: &Path,
    (numbers, landed): (&[u64], &[u64]),
) -> Vec<Item> {
    let Some(live) = live_paths(&c.proc) else {
        return Vec::new();
    };
    let held = leftovers::open_elsewhere(starts, feature, numbers);
    let ours: Vec<u64> = numbers
        .iter()
        .copied()
        .filter(|n| !held.contains(n))
        .collect();
    items(leftovers::scratchpad(c, feature, &ours, landed), &live)
}

// The cache's size budget: past `KARO_CACHE_BUDGET_GB` in all, the cache's share takes live trees' idle profiles (`evict.rs`) and then
// every crate's variants past its newest few (`variants.rs`) until the cache is back within it, or `short` more bytes are free (the
// low-disk trigger's shortfall), whichever asks more - never one in a build directory in use. What a dry run `listed` and left on
// the disk is counted as gone.
// Its `idle` is the one age of the whole share, loose files and shells too, whichever sweep asks: never the scratch age (`Config::age`).
// PROCESS: DISK_SWEPT_BY_AGE.idle_profiles
fn budgeted(c: &Config, now: SystemTime, (short, listed): (u64, u64)) -> cargo::Budget {
    let total: u64 = targets(c).iter().map(|t| t.bytes).sum();
    let need = total.saturating_sub(c.budget).max(short);
    cargo::Budget {
        need: need.saturating_sub(listed),
        idle: now.checked_sub(c.cache_age).unwrap_or(UNIX_EPOCH),
    }
}

// The landed tasks' own `/tmp` scratch (`tmp::landed`), held by no live process; with the numbers another feature shares.
// PROCESS: DISK_SWEPT_BY_AGE.landed_scratch
pub(crate) fn landed_plan(
    c: &Config,
    feature: &str,
    numbers: &[u64],
    starts: &Path,
    now: SystemTime,
) -> (Vec<Item>, Vec<u64>) {
    let Some(live) = live_paths(&c.proc) else {
        return (Vec::new(), Vec::new());
    };
    let (gone, shared) = tmp::landed(c, feature, numbers, starts, now);
    (items(gone, &live), shared)
}

// PROCESS: DISK_SWEPT_BY_AGE.live_kept
fn items(found: Vec<(PathBuf, &'static str)>, live: &[PathBuf]) -> Vec<Item> {
    found
        .into_iter()
        .filter(|(p, _)| !live.iter().any(|l| l.starts_with(p)) && !leftovers::credentials_kept(p))
        .map(|(path, why)| Item {
            bytes: bytes(&path),
            path,
            why,
        })
        .collect()
}

// `make cache-clean`'s share alone. Nothing where `/proc` cannot be read. `asked` is `budgeted`'s `short` and
// `listed`.
pub(crate) fn cache_plan(c: &Config, now: SystemTime, asked: (u64, u64)) -> Vec<Item> {
    live_paths(&c.proc).map_or_else(Vec::new, |live| {
        items(share(c, &live, budgeted(c, now, asked)), &live)
    })
}

// Remove one entry of the plan made at `planned`, asked again first: an eviction walks for seconds, and a build may have begun
// meanwhile. The prune's entry goes unless a build wrote it since; a loose file whatever runs, no build reading or writing one; a dead
// build directory once proven dead and unheld again; the rest of the cache by [`untouched`], a variant under its profile's cargo lock
// and a directory by [`remove_aside`]. Whether it went.
// PROCESS: DISK_SWEPT_BY_AGE.live_kept
pub(crate) fn take(c: &Config, item: &Item, planned: SystemTime) -> bool {
    let within = |o: &&Config| item.path.starts_with(&o.cargo);
    if let Some(o) = c.outside().iter().find(within) {
        return take(o, item, planned);
    }
    if item.why == prune::WHY {
        prune::still_stale(c, &item.path, SystemTime::now()) && remove(item)
    } else if item.why == cargo::STRAY || !item.path.starts_with(&c.cargo) {
        remove(item)
    } else if item.why == cargo::DEAD || item.why == cargo::WITH_TREE {
        cargo::still_dead(c, &item.path, live_paths(&c.proc).as_deref()) && remove(item)
    } else if item.why == variants::WHY {
        // the live processes are read before the lock is taken, or our own hold on it would read as a build's; a build that came and
        // went between the two wrote what it used, or finds the unit gone and builds it again
        let live = live_paths(&c.proc);
        variants::locked(c, &item.path)
            .is_some_and(|_held| untouched(c, item, planned, live.as_deref()) && remove(item))
    } else {
        untouched(c, item, planned, live_paths(&c.proc).as_deref()) && remove_aside(item)
    }
}

// Whether a cache entry is as the plan made at `planned` found it: nothing at or under it written since, and its build directory not in
// use. False where `/proc` could not be read.
// PROCESS: DISK_SWEPT_BY_AGE.live_kept
fn untouched(c: &Config, item: &Item, planned: SystemTime, live: Option<&[PathBuf]>) -> bool {
    let mut above = item.path.ancestors();
    let target = above.find(|p| p.parent() == Some(c.cargo.as_path()));
    target.zip(live).is_some_and(|(target, live)| {
        !cargo::in_use(target, live, &c.proc) && idle(&item.path, planned)
    })
}

// Remove a directory by renaming it first, in one step: a profile's tens of gigabytes take a while to delete, and a build that begins in
// it meanwhile then starts from an empty profile, never from one losing files as it reads them. What a sweep that died left under the
// other name goes before it.
fn remove_aside(item: &Item) -> bool {
    let name = item.path.file_name().unwrap_or_default();
    let aside = Item {
        path: item
            .path
            .with_file_name(format!("{}-going", name.to_string_lossy())),
        bytes: item.bytes,
        why: item.why,
    };
    let _ = remove(&aside);
    !leftovers::credentials_kept(&item.path)
        && std::fs::rename(&item.path, &aside.path).is_ok()
        && remove(&aside)
}

// One build directory of the cache: its name, its size on disk, whether a live tree's (never removed whole), and when anything in
// it last changed.
pub(crate) struct Target {
    pub name: String,
    pub bytes: u64,
    pub live: bool,
    pub newest: SystemTime,
}

// Every build directory of the cache, largest first, as the floor's refusal names them.
pub(crate) fn targets(c: &Config) -> Vec<Target> {
    let live = cargo::trees(c).unwrap_or_default();
    let mut out: Vec<Target> = children(&c.cargo)
        .into_iter()
        .filter(|(_, _, m)| m.is_dir())
        .map(|(path, name, _)| Target {
            bytes: bytes(&path),
            live: live.contains(&name),
            newest: newest(&path).unwrap_or(UNIX_EPOCH),
            name,
        })
        .collect();
    out.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    out
}

use cargo::Worktree;
pub(crate) use cargo::{worktrees, BUILT_INTO};
#[cfg(test)]
pub(crate) use trees::fixture;
pub(crate) use trees::{layout_trees, scratch};

// The clean, idle scratch worktrees, removed (`sweep/trees.rs`): the trees that went; none where `/proc` cannot be read.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_by_age
pub(crate) fn clean_trees(c: &Config, now: SystemTime) -> Vec<PathBuf> {
    let Some(live) = live_paths(&c.proc) else {
        return Vec::new();
    };
    let cutoff = now.checked_sub(c.tmp_age).unwrap_or(UNIX_EPOCH);
    trees::remove_clean(c, cutoff, &live)
}

// The build directories of the trees just removed, each named for its tree's basename and taken once proven dead (another tree of that
// name keeps it), none in use. A build elsewhere holds none of them: one into it is `in_use`, and [`take`] asks again.
pub(crate) fn gone_targets(c: &Config, removed: &[PathBuf]) -> Vec<Item> {
    let Some(live) = live_paths(&c.proc) else {
        return Vec::new();
    };
    if removed.is_empty() {
        return Vec::new();
    }
    let names = cargo::trees(c);
    let found = removed
        .iter()
        .filter_map(|t| t.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .map(|n| (c.cargo.join(&n), n))
        .filter(|(t, n)| {
            t.is_dir() && !cargo::in_use(t, &live, &c.proc) && cargo::dead(t, n, names.as_deref())
        })
        .map(|(t, _)| (t, cargo::WITH_TREE))
        .collect();
    items(found, &live)
}

// Remove one entry, a directory's tree without following any symlink in it; whether it went. One holding the credential file stays: it is
// asked here too, since a plan may be older than the file and a dead unit's paths (`dead.rs`) come from no plan [`items`] filters.
// PROCESS: DISK_SWEPT_BY_AGE.live_kept
pub(crate) fn remove(item: &Item) -> bool {
    if leftovers::credentials_kept(&item.path) {
        return false;
    }
    match std::fs::symlink_metadata(&item.path) {
        Ok(m) if m.is_dir() => std::fs::remove_dir_all(&item.path).is_ok(),
        Ok(_) => std::fs::remove_file(&item.path).is_ok(),
        Err(_) => false,
    }
}

// The root, resolved, only where it is itself a directory and not a symlink to one.
fn real_root(root: &Path) -> Option<PathBuf> {
    let m = std::fs::symlink_metadata(root).ok()?;
    if !m.is_dir() {
        return None;
    }
    std::fs::canonicalize(root).ok()
}

// A directory's entries that are not symlinks, with their names and `lstat`.
fn children(dir: &Path) -> Vec<(PathBuf, String, Metadata)> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            let meta = std::fs::symlink_metadata(&path).ok()?;
            let name = e.file_name().to_string_lossy().into_owned();
            (!meta.file_type().is_symlink()).then_some((path, name, meta))
        })
        .collect()
}

// `path` and everything under it, each handed to `visit` with its `lstat`, never through a symlink: false as soon as `visit` says
// stop or a directory cannot be read.
fn walk(path: &Path, mut visit: impl FnMut(&Path, &Metadata) -> bool) -> bool {
    let mut stack: Vec<(PathBuf, Metadata)> = lstat(path).into_iter().collect();
    while let Some((p, m)) = stack.pop() {
        if !visit(&p, &m) {
            return false;
        }
        if m.is_dir() {
            let Ok(entries) = std::fs::read_dir(&p) else {
                return false;
            };
            stack.extend(entries.flatten().filter_map(|e| lstat(&e.path())));
        }
    }
    true
}

fn lstat(p: &Path) -> Option<(PathBuf, Metadata)> {
    std::fs::symlink_metadata(p)
        .ok()
        .map(|m| (p.to_path_buf(), m))
}

// The newest mtime at or under `path`; None where a directory in it cannot be read.
pub(crate) fn newest(path: &Path) -> Option<SystemTime> {
    let mut latest = UNIX_EPOCH;
    let read = walk(path, |_, m| {
        latest = latest.max(m.modified().unwrap_or(UNIX_EPOCH));
        true
    });
    read.then_some(latest)
}

// Nothing at or under `path` modified at or after `cutoff`; a directory that cannot be read is not idle.
fn idle(path: &Path, cutoff: SystemTime) -> bool {
    walk(path, |_, m| m.modified().is_ok_and(|t| t < cutoff))
}

// The blocks `path` and everything under it hold on disk, and the newest mtime there, in one walk (`make disk-audit`).
pub(crate) fn measure(path: &Path) -> (u64, SystemTime) {
    let (mut total, mut latest) = (0, UNIX_EPOCH);
    walk(path, |_, m| {
        total += m.blocks() * 512;
        latest = latest.max(m.modified().unwrap_or(UNIX_EPOCH));
        true
    });
    (total, latest)
}

// A directory's entries that are not symlinks (`make disk-audit`'s listing).
pub(crate) fn entries(dir: &Path) -> Vec<(PathBuf, String, Metadata)> {
    children(dir)
}

// The blocks `path` and everything under it hold on disk, symlinks counted as themselves.
fn bytes(path: &Path) -> u64 {
    let mut total = 0;
    walk(path, |_, m| {
        total += m.blocks() * 512;
        true
    });
    total
}

// The ids of the sessions Claude Code records as running (`~/.claude/sessions/<pid>.json`: `pid`, `sessionId`, `procStart`), each
// only while that pid still runs and started when the record says (`/proc/<pid>/stat`'s 22nd field), so a reused pid keeps nothing;
// None where the registry cannot be listed.
// PROCESS: DISK_SWEPT_BY_AGE.live_kept
fn running_sessions(registry: &Path, proc: &Path) -> Option<Vec<String>> {
    let records = std::fs::read_dir(registry).ok()?;
    let started = |pid: u64| {
        let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
        let after = stat.rsplit_once(") ")?.1;
        after.split_whitespace().nth(19).map(str::to_owned)
    };
    Some(
        records
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
            .filter_map(|e| {
                let v: serde_json::Value =
                    serde_json::from_str(&std::fs::read_to_string(e.path()).ok()?).ok()?;
                let pid = v.get("pid")?.as_u64()?;
                let since = v.get("procStart")?.as_str()?;
                (started(pid)? == since)
                    .then(|| v.get("sessionId")?.as_str().map(str::to_owned))
                    .flatten()
            })
            .collect(),
    )
}

// Every live process's cwd, binary and open files that this user can read; None where the process table cannot be listed.
// PROCESS: DISK_SWEPT_BY_AGE.live_kept
fn live_paths(proc: &Path) -> Option<Vec<PathBuf>> {
    let pids = std::fs::read_dir(proc).ok()?;
    let mut out = Vec::new();
    for pid in pids.flatten() {
        let dir = pid.path();
        if !pid
            .file_name()
            .to_string_lossy()
            .bytes()
            .all(|b| b.is_ascii_digit())
        {
            continue;
        }
        let fds = std::fs::read_dir(dir.join("fd"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path());
        let links = [dir.join("cwd"), dir.join("exe")].into_iter().chain(fds);
        out.extend(links.filter_map(|l| std::fs::read_link(l).ok()));
    }
    Some(out)
}
