// The old versions of a profile's artifacts. Cargo names a unit by a hash of all it was built from, so a crate built again after one it
// builds on has changed leaves its last build standing, in `deps/`, `build/` and `.fingerprint/`, and nothing but a sweep takes it.
//
// The rule: a unit is old where all of this holds.
// - Later builds of the same thing, as many as the caller keeps, stand in the profile: the same package, features, target, profile and flags (`Unit::same`), built
//   on something else or by another compiler.
// - It was built before the cutoff (`KARO_SWEEP_OLD_HOURS`).
// - Nothing that stays was built on it. Without this a build still current for one crate would lose a library it links, and cargo would
//   build both again.
//
// It proves less than `dead.rs` does: two commands that give a crate's dependencies different features keep two builds of it in use, of
// which this calls the earlier one old. The cost of that is one build of the crate, never a wrong one, since cargo makes again whatever is
// missing. An age alone would take the libraries every build reads, whose files are written once; no unit goes here with no later one
// beside it.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::dead::{built, units};

// The profile's old units, those past the newest `keep` of the same, each the paths to remove in their order, the fingerprint first.
// PROCESS: DISK_SWEPT_BY_AGE.old_versions
pub(super) fn plan(profile: &Path, cutoff: SystemTime, keep: usize) -> Vec<Vec<PathBuf>> {
    let (units, prints) = units(profile);
    let mut builds: HashMap<&str, Vec<SystemTime>> = HashMap::new();
    for (same, written) in units.iter().filter_map(|u| Some((&*u.same, u.written?))) {
        builds.entry(same).or_default().push(written);
    }
    let later = |same: &str, w| builds[same].iter().filter(|b| **b > w).count();
    let mut old: BTreeSet<usize> = (0..units.len())
        .filter(|i| {
            let u = &units[*i];
            !u.same.is_empty()
                && u.written
                    .is_some_and(|w| w < cutoff && later(&u.same, w) >= keep)
        })
        .collect();
    loop {
        let needed: BTreeSet<usize> = (0..units.len())
            .filter(|i| !old.contains(i))
            .flat_map(|i| units[i].deps.iter())
            .filter_map(|(_, print)| prints.get(print).copied())
            .filter(|i| old.contains(i))
            .collect();
        if needed.is_empty() {
            break;
        }
        old.retain(|i| !needed.contains(i));
    }
    if old.is_empty() {
        return Vec::new();
    }
    let mut files = built(profile);
    old.iter()
        .map(|i| {
            let name = format!("{}-{}", units[*i].package, units[*i].hash);
            let build = profile.join("build").join(&name);
            let mut paths = vec![profile.join(".fingerprint").join(&name)];
            paths.extend(build.exists().then_some(build));
            paths.extend(
                files
                    .remove(&units[*i].hash)
                    .into_iter()
                    .flatten()
                    .map(|f| f.path),
            );
            paths
        })
        .collect()
}

#[cfg(test)]
mod tests;
