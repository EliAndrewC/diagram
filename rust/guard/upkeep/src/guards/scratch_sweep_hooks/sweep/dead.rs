// The dead builds: what its own tree's code can no longer use goes from a build directory, proven by that tree's Cargo.lock and
// manifests. Splitting a crate leaves its old builds behind in every tree that built it, where they come to a large part of the cache.
//
// The rule, for each profile. A unit (`.fingerprint/<package>-<hash>/`, with its `deps/` files and `build/` directory of that hash) is
// dead in any of four cases:
// - (a) it is a workspace crate's and its package is not in the tree's Cargo.lock;
// - (b) it is a workspace crate's and its fingerprint's deps name a workspace crate the package no longer depends on there;
// - (c) a unit it was built on is dead: the dep's fingerprint hash is what that unit's own hash file holds, little-endian;
// - (d) it is a workspace crate's, not its build script's, and its fingerprint's deps lack a crate its Cargo.toml's `[dependencies]`
//   now name (`dead/manifest.rs`): cargo gives every build of a crate all of them, so one built without it is never used again. Most
//   of what crate splits leave is found by this case alone.
//
// A name that (d) cannot vouch for is not asked: an outside crate's library may be named otherwise than its package, which no manifest
// here says, so its name counts only where some build of the profile was given it.
//
// An incremental directory is tied to its unit exactly: the 13 base-36 digits of `incremental/<crate>-<id>` are the crate's stable id,
// whose 8 bytes stand little-endian in that unit's `.rmeta`; a test or a binary has none, and its linked file holds the directory's
// codegen unit names (its `.o` files' stems). The directory goes where a dead unit owns it and no live one does; one tied to no unit
// is left to the age rule (`prune.rs`). Only the crates of dead units are read, so a profile with none costs only the reading of its
// fingerprints.
//
// Which tree: a build directory is named for its tree's basename, so one whose name two trees share, or none has, is not judged, nor
// is one a suite or the head start builds into (`BUILT_INTO`); and a Cargo.lock with a conflict's marks, or no workspace crate, proves
// nothing.
//
// When: a prompt starts `--scratch-sweep dead` where none was started within ten minutes (`due`), detached at idle priority, and that
// sweeps where a tree's Cargo.lock or a crate's Cargo.toml was written since the tree was last swept whole (`moved`). It asks the
// file and not a git hook, since a tree takes a commit by checkout, reset, merge, apply and cherry-pick, and `reset` runs no hook.
// The cache's other sweeps and the disk floor take the dead builds first too.
//
// Beside builds: each unit goes under the profile's own cargo lock (`.cargo-lock`), taken only where it is free within a second, so no
// build in that profile runs meanwhile and one that starts waits for a unit's removal at most; a build elsewhere holds nothing. The
// fingerprint goes first, so a removal cut short leaves a unit cargo builds again, never one it trusts. The tree's Cargo.lock is read
// again, and its manifests' times, before each unit, and the sweep stops where one moved.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use l7r_base::tool::flock_within;

use super::cargo::BUILT_INTO;
use super::{bytes, children, Config, Item};

mod manifest;

// Why a profile's dead builds go: the item names the profile, its bytes the dead builds' alone.
pub(crate) const WHY: &str =
    "only the builds in it that its tree's Cargo.lock and Cargo.toml files say no code there can use";
// How every workspace crate is named, one gone from the lock too.
const OURS: &str = "l7r";
// The crate names cargo gives a package's own build script, as a dep of its other units.
const SCRIPTS: [&str; 2] = ["build_script_build", "build_script_main"];
// A prompt starts the sweep at most this often, a guess: a profile in use is left for the next start, and a crate split's landing
// moves every tree's Cargo.lock within minutes.
// PROCESS: DISK_SWEPT_BY_AGE.dead_builds
const RETRY: Duration = Duration::from_secs(600);

// How long a unit waits for the profile's cargo lock, in seconds, as `locked_by` waits for the sweep's. With no wait a unit would now
// and then be refused: a process forked meanwhile holds the lock just let go until its exec.
// PROCESS: NONE
pub(crate) const WAIT: f64 = 1.0;

// A tree's Cargo.lock: where, its text as read, each package's dependencies by crate name, what each member's manifest asks for,
// and the stamp of them all (`manifest::written`).
pub(super) struct Lock {
    path: PathBuf,
    text: String,
    packages: BTreeMap<String, BTreeSet<String>>,
    asked: BTreeMap<String, BTreeSet<String>>,
    written: String,
}

impl Lock {
    // None where it cannot be read, is in conflict, or names no workspace crate.
    fn read(path: PathBuf) -> Option<Self> {
        // the time before the texts: a write between the two is swept again
        let written = manifest::written(&path);
        let text = std::fs::read_to_string(&path).ok()?;
        if text.contains("<<<<<<<") {
            return None;
        }
        let mut packages: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for block in text.split("[[package]]").skip(1) {
            let quoted = |s: &str| s.split('"').nth(1).map(str::to_owned);
            let Some(name) = block
                .lines()
                .find(|l| l.starts_with("name = "))
                .and_then(quoted)
            else {
                continue;
            };
            let listed = block
                .split_once("dependencies = [")
                .and_then(|(_, rest)| rest.split_once(']'))
                .map_or("", |(list, _)| list);
            // `serde`, or `serde 1.0.1 (registry...)` where two versions stand
            let deps = listed
                .lines()
                .filter_map(quoted)
                .filter_map(|d| d.split(' ').next().map(crate_name));
            packages.entry(name).or_default().extend(deps);
        }
        packages
            .keys()
            .any(|p| p.starts_with(OURS))
            .then_some(Self {
                asked: manifest::asked(path.parent().unwrap_or(&path)),
                path,
                text,
                packages,
                written,
            })
    }

    // The files still say what was read.
    fn stands(&self) -> bool {
        std::fs::read_to_string(&self.path).is_ok_and(|t| t == self.text)
            && manifest::written(&self.path) == self.written
    }

    // A package of the lock has this crate name.
    pub(super) fn names(&self, krate: &str) -> bool {
        self.packages.keys().any(|p| crate_name(p) == krate)
    }

    // The rule's (a) and (b): `package` is gone, or was built on a workspace crate it no longer depends on.
    fn outgrew(&self, package: &str, deps: &[(String, u64)]) -> bool {
        package.starts_with(OURS)
            && self.packages.get(package).is_none_or(|now| {
                deps.iter().any(|(d, _)| {
                    d.starts_with(OURS)
                        && !now.contains(d)
                        && *d != crate_name(package)
                        && !SCRIPTS.contains(&d.as_str())
                })
            })
    }

    // The rule's (d): `unit` was built without a crate its package's manifest asks for, one of ours or one in `given`, the names
    // some build of the profile was given.
    fn lacks(&self, unit: &Unit, given: &HashSet<&str>) -> bool {
        unit.judged
            && self.asked.get(&unit.package).is_some_and(|asked| {
                asked
                    .iter()
                    .filter(|a| a.starts_with(OURS) || given.contains(a.as_str()))
                    .any(|a| unit.deps.iter().all(|(d, _)| d != a))
            })
    }
}

fn crate_name(package: &str) -> String {
    package.replace('-', "_")
}

// The Cargo.lock the build directory `name` is judged by: its one tree's.
fn lock_path(c: &Config, name: &str) -> Option<PathBuf> {
    if BUILT_INTO.contains(&name) {
        return None;
    }
    let trees: BTreeSet<PathBuf> = super::worktrees(c)
        .into_iter()
        .map(|w| w.tree)
        .chain([c.mirror.clone(), c.clones.join(name)])
        .filter(|t| t.is_dir() && t.file_name().is_some_and(|n| n == name))
        .collect();
    let mut trees = trees.into_iter();
    match (trees.next(), trees.next()) {
        (Some(tree), None) => Some(tree.join("rust/Cargo.lock")),
        _ => None,
    }
}

// PROCESS: DISK_SWEPT_BY_AGE.dead_builds
pub(super) fn lock_of(c: &Config, name: &str) -> Option<Lock> {
    Lock::read(lock_path(c, name)?)
}

// A unit of a profile: its package, its hash, what it was built on (a crate's name, its fingerprint), and whether what it lacks
// says anything: not for a build script, nor for a unit whose fingerprint is not written yet or cannot be read.
//
// `same` is what two units share where one is only the later build of the other: the package and all that its fingerprint says of the
// build but the compiler and what it was built on. It is empty where the fingerprint cannot be read. `written` is when the unit was
// last built, the newest time in its fingerprint's directory.
pub(super) struct Unit {
    pub(super) package: String,
    pub(super) hash: String,
    pub(super) deps: Vec<(String, u64)>,
    judged: bool,
    pub(super) same: String,
    pub(super) written: Option<SystemTime>,
}

// A profile's units, and the unit each fingerprint is of.
pub(super) fn units(profile: &Path) -> (Vec<Unit>, HashMap<u64, usize>) {
    let (mut out, mut prints) = (Vec::new(), HashMap::new());
    for (dir, name, _) in children(&profile.join(".fingerprint")) {
        let Some((package, hash)) = name.rsplit_once('-') else {
            continue;
        };
        let (mut deps, mut read, mut script) = (Vec::new(), false, false);
        let mut same: Vec<String> = Vec::new();
        for (file, kind, _) in children(&dir) {
            if file.extension().is_none_or(|x| x != "json") {
                continue;
            }
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
            read |= v["deps"].is_array();
            script |= kind.contains("build-script");
            if v["deps"].is_array() {
                let said = [
                    "features",
                    "declared_features",
                    "target",
                    "profile",
                    "path",
                    "rustflags",
                    "config",
                    "compile_kind",
                ]
                .map(|k| v[k].to_string());
                same.push(format!("{package} {kind} {}", said.join(" ")));
            }
            deps.extend(
                v["deps"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|d| Some((d[1].as_str()?.to_owned(), d[3].as_u64()?))),
            );
            let print = std::fs::read_to_string(file.with_extension("")).unwrap_or_default();
            if let Ok(n) = u64::from_str_radix(print.trim(), 16) {
                prints.insert(n.swap_bytes(), out.len());
            }
        }
        same.sort();
        out.push(Unit {
            package: package.to_owned(),
            hash: hash.to_owned(),
            deps,
            judged: read && !script,
            same: same.join("\n"),
            written: super::newest(&dir),
        });
    }
    (out, prints)
}

// The dead units' places in `units`: the rule's (a), (b) and (d), then (c) until nothing more dies.
// PROCESS: DISK_SWEPT_BY_AGE.dead_builds
fn dead(units: &[Unit], prints: &HashMap<u64, usize>, lock: &Lock) -> BTreeSet<usize> {
    let given: HashSet<&str> = units
        .iter()
        .flat_map(|u| u.deps.iter().map(|(d, _)| d.as_str()))
        .collect();
    let mut dead: BTreeSet<usize> = (0..units.len())
        .filter(|i| {
            let unit = &units[*i];
            lock.outgrew(&unit.package, &unit.deps) || lock.lacks(unit, &given)
        })
        .collect();
    loop {
        let more: Vec<usize> = (0..units.len())
            .filter(|i| !dead.contains(i))
            .filter(|i| {
                let on = |(_, f): &(String, u64)| prints.get(f).is_some_and(|u| dead.contains(u));
                units[*i].deps.iter().any(on)
            })
            .collect();
        if more.is_empty() {
            return dead;
        }
        dead.extend(more);
    }
}

// A `deps/` file: its path, its crate and whether it is a library's metadata or a linked file, the two that name a unit's
// incremental directory.
pub(super) struct Built {
    pub(super) path: PathBuf,
    krate: String,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Metadata,
    Linked,
    Other,
}

// A profile's `deps/` files by their unit's hash.
pub(super) fn built(profile: &Path) -> HashMap<String, Vec<Built>> {
    let mut out: HashMap<String, Vec<Built>> = HashMap::new();
    for (path, name, _) in children(&profile.join("deps")) {
        let Some((stem, hash, rest)) = split(&name) else {
            continue;
        };
        let (krate, kind) = match rest {
            ".rmeta" => (stem.strip_prefix("lib").unwrap_or(stem), Kind::Metadata),
            "" => (stem, Kind::Linked),
            _ => (stem, Kind::Other),
        };
        out.entry(hash.to_owned()).or_default().push(Built {
            krate: krate.to_owned(),
            path,
            kind,
        });
    }
    out
}

// `<stem>-<16 hex digits><rest>`, the rest empty or from a dot on.
fn split(name: &str) -> Option<(&str, &str, &str)> {
    name.match_indices('-').find_map(|(at, _)| {
        let hash = name.get(at + 1..at + 17)?;
        let rest = &name[at + 17..];
        (hash.bytes().all(|b| b.is_ascii_hexdigit()) && (rest.is_empty() || rest.starts_with('.')))
            .then_some((&name[..at], hash, rest))
    })
}

// An incremental directory and the bytes that tie it: the stable id in a metadata file, the codegen unit names in a linked one.
struct Incremental {
    path: PathBuf,
    id: Option<[u8; 8]>,
    stems: Vec<Vec<u8>>,
}

// A profile's incremental directories by their crate, those of `crates` alone.
fn incrementals(profile: &Path, crates: &HashSet<&str>) -> HashMap<String, Vec<Incremental>> {
    let mut out: HashMap<String, Vec<Incremental>> = HashMap::new();
    for (path, name, _) in children(&profile.join("incremental")) {
        let Some((krate, id)) = name.rsplit_once('-').filter(|(k, _)| crates.contains(k)) else {
            continue;
        };
        // one name of each session directory: a linked file holds every codegen unit's
        let stems = children(&path)
            .into_iter()
            .filter_map(|(session, _, _)| {
                children(&session)
                    .into_iter()
                    .find_map(|(_, n, _)| n.strip_suffix(".o").map(|s| s.as_bytes().to_vec()))
            })
            .collect();
        out.entry(krate.to_owned()).or_default().push(Incremental {
            id: stable_id(id).map(u64::to_le_bytes),
            path,
            stems,
        });
    }
    out
}

// The number an incremental directory's 13 base-36 digits write; None for a name of another form.
fn stable_id(digits: &str) -> Option<u64> {
    (digits.len() == 13).then_some(())?;
    digits.chars().try_fold(0u64, |n, d| {
        n.checked_mul(36)?.checked_add(u64::from(d.to_digit(36)?))
    })
}

// Which of `needles` (each 8 bytes or more; a shorter one is never found) `hay` holds, in one pass: every window of 8 bytes is looked
// up, a table of 2^16 bits leaving out nearly all of them.
fn held(hay: &[u8], needles: &[&[u8]]) -> Vec<bool> {
    let mut found = vec![false; needles.len()];
    let mut maybe = vec![false; 1 << 16];
    let mut heads: HashMap<[u8; 8], Vec<usize>> = HashMap::new();
    for (i, needle) in needles.iter().enumerate() {
        if let Some(head) = needle.first_chunk::<8>() {
            maybe[usize::from(u16::from_le_bytes([head[0], head[1]]))] = true;
            heads.entry(*head).or_default().push(i);
        }
    }
    for (at, window) in hay.windows(8).enumerate() {
        if maybe[usize::from(u16::from_le_bytes([window[0], window[1]]))] {
            for i in heads.get(window).into_iter().flatten() {
                found[*i] |= hay[at..].starts_with(needles[*i]);
            }
        }
    }
    found
}

// Which of `dirs` a unit's `file` names; None where the file cannot be read.
fn tied(file: &Built, dirs: &[Incremental]) -> Option<Vec<bool>> {
    let needles: Vec<(usize, &[u8])> = dirs
        .iter()
        .enumerate()
        .flat_map(|(i, d)| -> Vec<(usize, &[u8])> {
            match file.kind {
                Kind::Metadata => d.id.iter().map(|id| (i, &id[..])).collect(),
                Kind::Linked => d.stems.iter().map(|s| (i, &s[..])).collect(),
                Kind::Other => Vec::new(),
            }
        })
        .collect();
    let mut out = vec![false; dirs.len()];
    if needles.is_empty() {
        return Some(out);
    }
    let hay = std::fs::read(&file.path).ok()?;
    let asked: Vec<&[u8]> = needles.iter().map(|(_, n)| *n).collect();
    for ((i, _), yes) in needles.iter().zip(held(&hay, &asked)) {
        out[*i] |= yes;
    }
    Some(out)
}

// The incremental directories a dead unit of `gone` owns and no live one does, by that unit's hash.
// PROCESS: DISK_SWEPT_BY_AGE.dead_builds
fn owned(
    profile: &Path,
    files: &HashMap<String, Vec<Built>>,
    gone: &HashSet<&str>,
) -> HashMap<String, Vec<PathBuf>> {
    let crates: HashSet<&str> = gone
        .iter()
        .filter_map(|h| files.get(*h))
        .flatten()
        .filter(|f| f.kind != Kind::Other)
        .map(|f| f.krate.as_str())
        .collect();
    let mut out: HashMap<String, Vec<PathBuf>> = HashMap::new();
    for (krate, dirs) in incrementals(profile, &crates) {
        let mut owner: Vec<Option<&str>> = vec![None; dirs.len()];
        let (dead, live): (Vec<_>, Vec<_>) = files
            .iter()
            .flat_map(|(h, fs)| fs.iter().map(move |f| (h.as_str(), f)))
            .filter(|(_, f)| f.krate == krate)
            .partition(|(h, _)| gone.contains(h));
        for (hash, file) in dead {
            for (i, yes) in tied(file, &dirs)
                .unwrap_or_default()
                .into_iter()
                .enumerate()
            {
                if yes {
                    owner[i] = Some(hash);
                }
            }
        }
        for (_, file) in live {
            if owner.iter().all(Option::is_none) {
                break;
            }
            // a live unit's file that cannot be read may own any of them
            let theirs = tied(file, &dirs).unwrap_or_else(|| vec![true; dirs.len()]);
            for (i, yes) in theirs.into_iter().enumerate() {
                if yes {
                    owner[i] = None;
                }
            }
        }
        for (dir, hash) in dirs.into_iter().zip(owner) {
            if let Some(hash) = hash {
                out.entry(hash.to_owned()).or_default().push(dir.path);
            }
        }
    }
    out
}

// A profile's dead units, each the paths to remove in their order: the fingerprint, its incremental directories, then the rest.
fn plan(profile: &Path, lock: &Lock) -> Vec<Vec<PathBuf>> {
    let (units, prints) = units(profile);
    let dead = dead(&units, &prints, lock);
    if dead.is_empty() {
        return Vec::new();
    }
    let mut files = built(profile);
    let gone: HashSet<&str> = dead.iter().map(|i| units[*i].hash.as_str()).collect();
    let mut incremental = owned(profile, &files, &gone);
    dead.iter()
        .map(|i| {
            let Unit { package, hash, .. } = &units[*i];
            let name = format!("{package}-{hash}");
            let mut paths = vec![profile.join(".fingerprint").join(&name)];
            paths.extend(incremental.remove(hash).unwrap_or_default());
            paths.push(profile.join("build").join(&name));
            paths.extend(files.remove(hash).into_iter().flatten().map(|f| f.path));
            paths
        })
        .collect()
}

// Remove a profile's dead units, each under its cargo lock, waited for `wait` seconds: the bytes freed, and whether every one went - not where a build holds
// the profile or the tree's Cargo.lock moved.
fn remove(profile: &Path, lock: &Lock, units: Vec<Vec<PathBuf>>, wait: f64) -> (u64, bool) {
    let mut freed = 0;
    for paths in units {
        let Ok(Some(_held)) = flock_within(&profile.join(".cargo-lock"), wait) else {
            return (freed, false);
        };
        if !lock.stands() {
            return (freed, false);
        }
        for path in paths {
            let item = Item {
                bytes: bytes(&path),
                path,
                why: WHY,
            };
            if super::remove(&item) {
                freed += item.bytes;
            } else if item.path.exists() {
                // part of it may be gone: the unit's other paths stand for the next sweep, its fingerprint first
                return (freed, false);
            }
        }
    }
    (freed, true)
}

// The dead builds of every build directory one tree answers for, removed, or listed where `dry`: an item a profile. A tree swept whole
// is marked so, for [`moved`]. The flag passes over a tree so marked whose files stand as they did, since what was built there since was
// built from them: a prompt's sweep, started by one tree's change, then reads no other tree's cache.
// PROCESS: DISK_SWEPT_BY_AGE.dead_builds
pub(crate) fn sweep(c: &Config, dry: bool, moved: bool) -> Vec<Item> {
    let mut out = Vec::new();
    for (target, name, meta) in children(&c.cargo) {
        if !meta.is_dir() {
            continue;
        }
        let Some(path) = lock_path(c, &name) else {
            continue;
        };
        if moved && !unswept(c, &name, &manifest::written(&path)) {
            continue;
        }
        let Some(lock) = Lock::read(path) else {
            continue;
        };
        let mut profiles = Vec::new();
        super::prune::profiles_in(&target, super::prune::DEPTH, &mut profiles);
        let mut whole = true;
        for profile in profiles {
            let units = plan(&profile, &lock);
            let (freed, all) = if dry {
                (units.iter().flatten().map(|p| bytes(p)).sum(), true)
            } else {
                remove(&profile, &lock, units, c.cargo_wait)
            };
            whole &= all;
            if freed > 0 {
                out.push(Item {
                    path: profile,
                    bytes: freed,
                    why: WHY,
                });
            }
        }
        if whole && !dry {
            let _ = std::fs::create_dir_all(marks(c));
            let _ = std::fs::write(marks(c).join(&name), &lock.written);
        }
    }
    out
}

// Where each tree swept whole is marked, with the stamp of its Cargo.lock and manifests.
fn marks(c: &Config) -> PathBuf {
    c.state.join("dead")
}

// The tree `name`, its files' stamp now `written`, was not swept whole as they stand.
fn unswept(c: &Config, name: &str, written: &str) -> bool {
    let swept = std::fs::read_to_string(marks(c).join(name)).unwrap_or_default();
    !written.is_empty() && written != swept
}

// No sweep was started within `RETRY`; the start is marked. A prompt asks this alone, one file's time: whether any tree moved takes the
// times of some thousands of files, seconds where they are not in memory, so the sweep it starts asks that ([`moved`]).
// PROCESS: DISK_SWEPT_BY_AGE.dead_builds
pub(crate) fn due(c: &Config, now: SystemTime) -> bool {
    let stamp = c.state.join("dead-stamp");
    let recent = std::fs::metadata(&stamp)
        .and_then(|m| m.modified())
        .is_ok_and(|t| now.duration_since(t).is_ok_and(|d| d < RETRY));
    !recent
        && std::fs::create_dir_all(&c.state).is_ok()
        && std::fs::File::create(&stamp)
            .and_then(|f| f.set_modified(now))
            .is_ok()
}

// A tree with a build directory has a Cargo.lock or a manifest written since it was last swept whole.
// PROCESS: DISK_SWEPT_BY_AGE.dead_builds
pub(crate) fn moved(c: &Config) -> bool {
    children(&c.cargo)
        .into_iter()
        .filter(|(_, _, m)| m.is_dir())
        .any(|(_, name, _)| {
            lock_path(c, &name).is_some_and(|path| unswept(c, &name, &manifest::written(&path)))
        })
}

#[cfg(test)]
mod tests;
