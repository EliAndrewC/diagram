// What later builds replaced in a target of the shared tools (`~/.cache/l7r-tools/target`, and `side/target` beside it). Cargo names a
// unit by a hash that takes in its dependencies, so each edge that moves between develop's crates gives every crate above it a new name,
// and the last one's output stays. The refresh that builds there runs this at its end, under the tools' lock
// (`tools_replaced`, `scripts/hooks/lib/tool-refresh.sh`), so no refresh meets a lock this holds.
//
// What stays: all that was written in the last `HOURS`; the newest `KEPT` units of a kind, and every unit one that stays was built on
// (`old.rs`); and of a crate's incremental directories the newest, as many as it has units left and never under `KEPT`. Such a directory
// carries the crate's name alone, which a library and the program of the same name share.
//
// It goes under each profile's cargo lock, begins nothing more once `SECS` have passed, and removes a fingerprint before what it vouches
// for, so a run cut short leaves a unit that cargo builds again and the rest to the next refresh.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use karo_os::tool::flock_within;

use super::hourly::{gb, size, under};
use super::{children, idle, newest, old, prune, Config, Item};

// The builds of a kind that stay whatever their age (GUESS): develop's own and the one before it, which a revert goes back to.
// PROCESS: DISK_SWEPT_BY_AGE.tools_replaced
const KEPT: usize = 2;
// How long ago a replaced build was written before it goes, in hours (GUESS): the hourly sweep's age for an incremental directory.
// PROCESS: DISK_SWEPT_BY_AGE.tools_replaced
const HOURS: u64 = 6;
// How long one run goes on beginning removals, in seconds (GUESS): the next refresh waits for it.
// PROCESS: DISK_SWEPT_BY_AGE.tools_replaced
const SECS: u64 = 60;

// What later builds replaced in `target`, removed; the line that says how much, empty where nothing went.
// PROCESS: DISK_SWEPT_BY_AGE.tools_replaced
pub(crate) fn run(c: &Config, target: &Path, now: SystemTime) -> String {
    within(c, target, now, Duration::from_secs(SECS))
}

fn within(c: &Config, target: &Path, now: SystemTime, time: Duration) -> String {
    let began = Instant::now();
    let cutoff = now
        .checked_sub(Duration::from_secs(HOURS * 3600))
        .unwrap_or(UNIX_EPOCH);
    let mut profiles = Vec::new();
    prune::profiles_in(target, prune::DEPTH, &mut profiles);
    let mut freed = Vec::new();
    for profile in profiles {
        let Ok(Some(_lock)) = flock_within(&profile.join(".cargo-lock"), c.cargo_wait) else {
            continue;
        };
        let units = old::plan(&profile, cutoff, KEPT);
        let dirs = incremental(&profile, cutoff, &units);
        for paths in units.into_iter().chain(dirs.into_iter().map(|d| vec![d])) {
            if began.elapsed() >= time {
                break;
            }
            // a path that would not go keeps those after it
            freed.extend(paths.iter().map_while(|p| taken(target, p)));
        }
    }
    if freed.is_empty() {
        return String::new();
    }
    let of = target.display();
    let all = gb(freed.iter().sum());
    format!("l7r-tools: {all} that later builds replaced removed from {of}\n")
}

// The bytes of `path` once it is removed, where it stands strictly under `target`.
fn taken(target: &Path, path: &Path) -> Option<u64> {
    let path = under(target, path)?;
    let item = Item {
        bytes: size(&path),
        path,
        why: "",
    };
    super::remove(&item).then_some(item.bytes)
}

// The incremental directories to remove once the units `going` are gone.
fn incremental(profile: &Path, cutoff: SystemTime, going: &[Vec<PathBuf>]) -> Vec<PathBuf> {
    let gone: HashSet<&Path> = going.iter().map(|paths| &*paths[0]).collect();
    let mut left: BTreeMap<String, usize> = BTreeMap::new();
    for (print, name, _) in children(&profile.join(".fingerprint")) {
        if !gone.contains(&*print) {
            *left.entry(krate(&name)).or_default() += 1;
        }
    }
    let mut dirs: BTreeMap<String, Vec<(SystemTime, PathBuf)>> = BTreeMap::new();
    for (dir, name, _) in children(&profile.join("incremental")) {
        // one whose age cannot be read stays
        if let Some(written) = newest(&dir) {
            dirs.entry(krate(&name)).or_default().push((written, dir));
        }
    }
    let mut out = Vec::new();
    for (name, mut of) in dirs {
        of.sort_by(|a, b| b.cmp(a));
        let keep = left.get(&name).copied().unwrap_or(0).max(KEPT);
        let past = of.into_iter().skip(keep).map(|(_, dir)| dir);
        out.extend(past.filter(|dir| idle(dir, cutoff)));
    }
    out
}

// The crate a unit or an incremental directory is of, as rustc writes it.
fn krate(name: &str) -> String {
    prune::crate_of(name).replace('-', "_")
}

#[cfg(test)]
mod tests;
