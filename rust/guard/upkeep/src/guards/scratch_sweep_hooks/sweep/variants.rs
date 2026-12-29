// The old variants, past the budget alone. Cargo keeps one variant of a crate for each path and flag set it was ever built with, so a
// live tree's profile gathers them. None goes for its age by itself: the cache's disk is `noatime`, so a library every build reads
// looks as old as one nobody uses. What no build of a tree can use is `dead.rs`'s to prove and to take, first; a unit it leaves may be
// in use, whatever its age.
//
// The rule: within the budget, and with the disk not short of its free share, nothing goes here. Past either (`cargo::Budget`'s
// `need`), once the dead builds, the prune and the idle profiles (`evict.rs`) are counted and leave it short, the units and
// incremental directories past their kind's newest `KEPT` (`KEPT_COVER` in a coverage directory) go, the oldest written first, until
// the shortfall is met. The idle profiles go first because no one has built in them for half a day, where these may stand in profiles
// built today. A unit goes whole - its fingerprint first, then its `build/` directory and `deps/` files of that hash - since cargo
// builds it again once any part is gone.
//
// A unit's kind is its fingerprint's, not its crate's name alone: by the name, a crate's library, build-script compile and
// build-script run would share a group, and the newest few could leave out one in use. An incremental directory names no unit, so a
// crate's are one group.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::{bytes, children, newest, Config};

// Why a live variant goes: the guard log's word on each.
pub(super) const WHY: &str =
    "the cache past its budget or the disk short, the dead builds not enough: a live build past its crate kind's newest, oldest written first";
// The newest variants of a crate's kind a profile always keeps: above the 13 that one landing's gate was seen to touch of a single
// crate (its library, its binary and its test builds, each built and linted).
// PROCESS: DISK_SWEPT_BY_AGE.variants_last
const KEPT: usize = 16;
// The same in a coverage directory (a `cover-<family>` on its path), which builds one feature set a family and so touches far fewer
// variants: keeping 4 lost no build time when measured
// (`docs/process/DISK_SWEPT_BY_AGE/measurements/2026-11-27/t278-variants/results.md`).
// PROCESS: DISK_SWEPT_BY_AGE.variants_last
const KEPT_COVER: usize = 4;

// A unit or an incremental directory: when any of it was last written, and its paths in the order they go.
struct Variant {
    written: SystemTime,
    paths: Vec<PathBuf>,
}

// The live variants to remove so that `need` bytes are freed with what is `planned` already, each with why; none where that suffices.
// PROCESS: DISK_SWEPT_BY_AGE.variants_last
pub(super) fn plan(
    c: &Config,
    need: u64,
    held: &[PathBuf],
    planned: &[(PathBuf, &'static str)],
) -> Vec<(PathBuf, &'static str)> {
    if need == 0 {
        return Vec::new();
    }
    let mut short = need.saturating_sub(planned.iter().map(|(p, _)| bytes(p)).sum());
    if short == 0 {
        return Vec::new();
    }
    let going = |path: &Path| planned.iter().any(|(p, _)| path.starts_with(p));
    let mut old = Vec::new();
    for (target, _, meta) in children(&c.cargo) {
        if !meta.is_dir() || super::cargo::in_use(&target, held, &c.proc) {
            continue;
        }
        let mut profiles = Vec::new();
        super::prune::profiles_in(&target, super::prune::DEPTH, &mut profiles);
        for profile in profiles.iter().filter(|p| !going(p)) {
            old.extend(past_newest(profile, keep(&target, profile), &going));
        }
    }
    old.sort_by_key(|v| v.written);
    let mut out = Vec::new();
    for variant in old {
        if short == 0 {
            break;
        }
        short = short.saturating_sub(variant.paths.iter().map(|p| bytes(p)).sum());
        out.extend(variant.paths.into_iter().map(|p| (p, WHY)));
    }
    out
}

// The cargo lock of the profile a variant's path is in (`<profile>/<store>/<entry>`), None where a build holds it.
pub(super) fn locked(c: &Config, path: &Path) -> Option<std::fs::File> {
    let profile = path.ancestors().nth(2)?;
    karo_os::tool::flock_within(&profile.join(".cargo-lock"), c.cargo_wait).ok()?
}

// How many of a kind the profile keeps.
fn keep(target: &Path, profile: &Path) -> usize {
    let cover = profile.strip_prefix(target).is_ok_and(|rel| {
        rel.components()
            .any(|c| c.as_os_str().to_string_lossy().starts_with("cover-"))
    });
    if cover {
        KEPT_COVER
    } else {
        KEPT
    }
}

// A profile's variants beyond each kind's newest `keep`, those `going` already left out; one whose age cannot be read is kept.
fn past_newest(profile: &Path, keep: usize, going: &dyn Fn(&Path) -> bool) -> Vec<Variant> {
    let mut kinds: BTreeMap<(String, String), Vec<Variant>> = BTreeMap::new();
    let mut add = |name: &str, kind: String, paths: Vec<PathBuf>| {
        let written: Option<Vec<SystemTime>> = paths.iter().map(|p| newest(p)).collect();
        if let Some(written) = written.and_then(|w| w.into_iter().max()) {
            let key = (super::prune::crate_of(name).to_owned(), kind);
            let variants = kinds.entry(key).or_default();
            variants.push(Variant { written, paths });
        }
    };
    let mut files = super::dead::built(profile);
    for (print, name, _) in children(&profile.join(".fingerprint")) {
        let kind = super::prune::kind_of(&print);
        let hash = name.rsplit_once('-').map_or("", |(_, h)| h);
        let build = profile.join("build").join(&name);
        let mut paths = vec![print];
        paths.extend(build.exists().then_some(build));
        paths.extend(files.remove(hash).into_iter().flatten().map(|f| f.path));
        add(&name, kind, paths);
    }
    for (path, name, _) in children(&profile.join("incremental")) {
        if !going(&path) {
            add(&name, "incremental".to_owned(), vec![path]);
        }
    }
    kinds
        .into_values()
        .flat_map(|mut variants| {
            variants.sort_by_key(|v| std::cmp::Reverse(v.written));
            variants.into_iter().skip(keep)
        })
        .collect()
}

#[cfg(test)]
mod tests;
