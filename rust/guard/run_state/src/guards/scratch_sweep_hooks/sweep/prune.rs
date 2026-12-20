// THE PRUNE INSIDE A LIVE BUILD DIRECTORY (451 T515; the GM 2026-11-27: "we are reusing builder worktrees for efficiency, then maybe
// that means that a lot of the cleanup that we are relying on never actually happens"): the eviction (`evict.rs`) takes only whole
// idle profiles, never a pool tree's, and a reused tree is never idle. What a Cargo.lock proves dead is `dead.rs`'s (494 T97); this is
// the age rule for the rest.
//
// The rule, per PROFILE (a directory holding `.fingerprint/`: `debug`, `tool`, `cover-gate/target/debug`, ...): an
// `incremental/<crate>-<id>/` directory goes when (a) nothing was written in it in the `L7R_CACHE_STALE_HOURS` before the profile's
// own last build, and (b) it is not its crate's newest in the profile - an exemption only a crate its tree's manifests still name
// has (494 T97): a package of the tree's Cargo.lock, or a target (a test, a binary) a unit of such a package was built for. A
// profile a live process holds a path under (a cargo's `.cargo-lock`, a rustc's output: `cargo::in_use`'s first half, at the profile)
// and a build directory whose run record names a live member (its second half) are skipped whole. A build running ELSEWHERE holds
// nothing here, unlike the cache's other shares, and a pool tree's profiles are pruned like any other's. Measured "before the
// profile's own last build", not "before now", so a profile no one has built for a while keeps its working set whole (the
// eviction's to take).
//
// NO UNIT GOES BY AGE, AND NO RULE READS AN ACCESS TIME (494 T97). The cache's disk is mounted `noatime` and stays so (the GM
// 2026-12-19: recording reads slows the builds), so "48 h unread" was only 48 h unwritten, and a `deps/` library every build reads is
// written once: the rule could take one in use. What our builds used is known only where cargo's JSON messages are read, and the
// launchers' builds of the tools and the guard, the lints and the coverage builds ask for none, so that record would call their units
// unused. An incremental directory is different: rustc writes it at every compile of its crate, and one taken costs its crate one
// compile from scratch, on its next edit, never a wrong build. A build that starts in the profile after the plan is met by
// `still_stale` at removal: its compile writes the directory.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::dead::{lock_of, Lock};
use super::{children, newest, Config};

// Why an entry the prune takes goes; `take` reads it to let the entry go while a build runs elsewhere.
pub(crate) const WHY: &str =
    "a crate's stale build in a live profile, unwritten in the knob's hours before the profile's last build";
// How deep under a build directory a profile is looked for (`cover-gate/target/debug` is three down).
pub(super) const DEPTH: usize = 4;

// Every stale incremental directory, in every profile no live process holds, each with why.
//
// EACH PROFILE WALKED ON ITS OWN THREAD (477 T370), the plan the same and in the same order: the walk stats every file of the
// cache - 797,864 entries in 19 build directories, 697,618 of them under `incremental/` (2026-12-12) - and was `make scratch-sweep
// DRY=1`'s largest share, 3.2 to 6.4 s of a 5.2 to 11.6 s run at load 35 to 46, the kernel's stat time most of it.
pub(super) fn plan(c: &Config, held: &[PathBuf]) -> Vec<(PathBuf, &'static str)> {
    let mut profiles: Vec<(PathBuf, Arc<Option<Lock>>)> = Vec::new();
    for (target, name, meta) in children(&c.cargo) {
        if !meta.is_dir() || super::cargo::run_member_alive(&target, 3, &c.proc) {
            continue;
        }
        let lock = Arc::new(lock_of(c, &name));
        let mut found = Vec::new();
        profiles_in(&target, DEPTH, &mut found);
        profiles.extend(found.into_iter().map(|p| (p, Arc::clone(&lock))));
    }
    profiles.retain(|(profile, _)| !held.iter().any(|h| h.starts_with(profile)));
    std::thread::scope(|s| {
        let walks: Vec<_> = profiles
            .iter()
            .map(|(profile, lock)| s.spawn(move || stale(profile, c.stale, lock.as_ref().as_ref())))
            .collect();
        walks
            .into_iter()
            .flat_map(|w| w.join().unwrap_or_default())
            .map(|p| (p, WHY))
            .collect()
    })
}

// Every profile at most `depth` below `dir`: a directory holding `.fingerprint/`, never looked inside.
pub(super) fn profiles_in(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    for (path, _, meta) in children(dir) {
        if !meta.is_dir() {
            continue;
        }
        if path.join(".fingerprint").is_dir() {
            out.push(path);
        } else if depth > 1 {
            profiles_in(&path, depth - 1, out);
        }
    }
}

// A profile's stale incremental directories; with no `lock` (no one tree answers for the profile) every crate keeps its newest. One
// something in which cannot be read is kept.
fn stale(profile: &Path, knob: Duration, lock: Option<&Lock>) -> Vec<PathBuf> {
    let units = children(&profile.join(".fingerprint"));
    let entries: Vec<(String, PathBuf, SystemTime)> = children(&profile.join("incremental"))
        .into_iter()
        .filter_map(|(path, name, _)| {
            let written = newest(&path)?;
            Some((crate_of(&name).to_owned(), path, written))
        })
        .collect();
    let latest = units
        .iter()
        .filter_map(|(unit, _, _)| newest(unit))
        .chain(entries.iter().map(|(_, _, t)| *t))
        .max()
        .unwrap_or(UNIX_EPOCH);
    // the targets of the packages the lock still holds, as their fingerprints name them (`test-integration-test-world`)
    let targets: Vec<String> = units
        .iter()
        .filter(|(_, name, _)| lock.is_some_and(|l| l.names(&crate_of(name).replace('-', "_"))))
        .map(|(unit, _, _)| kind_of(unit).replace('-', "_"))
        .collect();
    let named = |krate: &str| {
        lock.is_none_or(|l| l.names(krate))
            || targets.iter().any(|t| t.ends_with(&format!("_{krate}")))
    };
    let mut kept: BTreeMap<&str, SystemTime> = BTreeMap::new();
    for (krate, _, t) in &entries {
        if named(krate) {
            let n = kept.entry(krate).or_insert(*t);
            *n = (*t).max(*n);
        }
    }
    entries
        .iter()
        .filter(|(krate, _, t)| {
            *t + knob < latest && kept.get(krate.as_str()).is_none_or(|newest| t < newest)
        })
        .map(|(_, path, _)| path.clone())
        .collect()
}

// A `deps/` file's unit, `<crate>-<hash>`: `libserde-ab12.rlib` -> `serde-ab12`, `l7r_gate-0f.d` -> `l7r_gate-0f`, a test binary as
// it is.
pub(super) fn unit_of(name: &str) -> String {
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let lib = matches!(ext, "rlib" | "rmeta" | "so" | "a");
    let unit = if lib { stem.strip_prefix("lib") } else { None };
    unit.unwrap_or(stem).to_owned()
}

// A unit's or an incremental directory's crate: its name less the trailing `-<hash>`.
fn crate_of(name: &str) -> &str {
    name.rsplit_once('-').map_or(name, |(c, _)| c)
}

// A fingerprint's kind: the first of its files that holds the unit's hash (`lib-serde`, `test-lib-x`, `run-build-script-...`) - not
// its `.json`, dep-info, output or timestamp; empty where there is none.
pub(super) fn kind_of(fingerprint: &Path) -> String {
    let mut kinds: Vec<String> = children(fingerprint)
        .into_iter()
        .filter(|(p, _, _)| {
            p.extension()
                .is_none_or(|x| !x.eq_ignore_ascii_case("json"))
        })
        .map(|(_, n, _)| n)
        .filter(|n| {
            !(n.starts_with("dep-") || n.starts_with("output-") || n == "invoked.timestamp")
        })
        .collect();
    kinds.sort();
    kinds.into_iter().next().unwrap_or_default()
}

// At removal: the directory still unwritten for the knob's hours before `now`.
pub(crate) fn still_stale(c: &Config, path: &Path, now: SystemTime) -> bool {
    path.exists() && newest(path).is_some_and(|t| t + c.stale < now)
}

#[cfg(test)]
mod tests;
