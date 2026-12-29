// The sweep a busy machine can run. The cache's other sweeps hold back most of what they could take while any build runs, and on a busy
// day one always does. This one asks of each tree by itself whether its own build runs, passes over that tree alone, and goes on to the
// next. The lane's runners start it each hour, or sooner when the disk runs short (`rust/gate/crates/lane_dispatch/src/dispatch/disk.rs`),
// and `make disk-sweep` lists what it would take, or takes it with `DRY=0`.
//
// What it takes, in this order:
// - from each build directory ([`Round::tree`]): all of it, where its tree is gone; else the cargo stores of a builder's `tool/`, where no
//   tool was built in it lately; each incremental directory unwritten for `KARO_SWEEP_INCREMENTAL_HOURS`; and the artifacts older than
//   `KARO_SWEEP_OLD_HOURS` that a later build has replaced (`old.rs`);
// - from `<main checkout>/.git/karo-tmp-kept`, each entry that has stood there `KARO_SWEEP_KEPT_DAYS`, deleted ([`Round::kept`]), and the same
//   from the external drive's folder of builders' large scratch;
// - the check bundles' folder and the search passes', whose place in `/tmp` is made a link into the kept folder (`homed.rs`);
// - from `/tmp`, our scratch idle for `KARO_SWEEP_SCRATCH_HOURS`, moved to the kept folder and never deleted where it stands
//   ([`Round::scratch`]).
//
// Bounds: it begins nothing more once `KARO_SWEEP_SECS` have passed, two thirds of them at most on the build directories, and the next
// sweep begins at the tree where this one stopped. The build directories come first, since they hold the most and one slow walk of the kept
// scratch could otherwise use up their share; the kept scratch begins nothing in the last sixth, which is left for `/tmp`. The sweep pauses `KARO_SWEEP_PAUSE_MS` between trees; its starters run it at idle priority.
//
// Safety: a path is removed only as [`under`] gives it back, which refuses the root itself, a name with an empty part, a step upward and
// anything reached through a symbolic link. What a live process holds stays, as in every sweep. An artifact goes under its profile's own
// cargo lock, so no build of that profile runs meanwhile, and its fingerprint goes first, so a sweep cut short leaves a unit that cargo
// builds again, never one it trusts.

use std::fs::Metadata;
use std::io::Write as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use karo_hooks::protocol::Reply;
use karo_os::tool::flock_within;
use karo_text::builder_pool;
use karo_text::names;
use serde_json::json;

use super::{cargo, children, idle, leftovers, live_paths, old, prune, tmp, walk};
use super::{Config, Item};

mod homed;
mod passed;

// How long an incremental directory goes unwritten before it goes (GUESS, a knob: `KARO_SWEEP_INCREMENTAL_HOURS`): longer than a builder's
// pause between two builds of a crate. One wrongly taken costs one compile of its crate from scratch.
// PROCESS: DISK_SWEPT_BY_AGE.busy_incremental
const INCREMENTAL_HOURS: f64 = 6.0;
// How long ago a replaced artifact was built before it goes (GUESS, a knob: `KARO_SWEEP_OLD_HOURS`).
// PROCESS: DISK_SWEPT_BY_AGE.old_versions
const OLD_HOURS: f64 = 24.0;
// How long our scratch in `/tmp` sits idle before it is moved (GUESS, a knob: `KARO_SWEEP_SCRATCH_HOURS`): the age of the moves that were
// made by hand before this sweep (516 T34).
// PROCESS: DISK_SWEPT_BY_AGE.scratch_moved
const SCRATCH_HOURS: f64 = 6.0;
// How long the moved scratch is kept before it is deleted (GUESS, a knob: `KARO_SWEEP_KEPT_DAYS`).
// PROCESS: DISK_SWEPT_BY_AGE.scratch_moved
const KEPT_DAYS: f64 = 3.0;
// How long a sweep may go on beginning things (GUESS, a knob: `KARO_SWEEP_SECS`): a quarter of the hour between two sweeps.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
const SECS: f64 = 900.0;
// How long a sweep waits for the lock the sweeps share (GUESS, a knob: `KARO_SWEEP_LOCK_SECS`): past the longest a session's own sweep held
// it, 338 s, over 171 of them on 2026-12-25. Those held it 43% of the time, so a sweep that waited one second was often never made.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
const LOCK_SECS: f64 = 600.0;
// What a sweep may take past its bounds, in seconds, before its start reads as one that never ended (GUESS): the removal under way as its
// time runs out goes on to its end.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
const SLACK_SECS: f64 = 300.0;
// The pause between two trees, in milliseconds (GUESS, a knob: `KARO_SWEEP_PAUSE_MS`), in which the disk serves the builds alone.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
const PAUSE_MS: f64 = 500.0;
// The least a loose file at the top of `/tmp` holds before it is moved, in bytes: small ones are locks, stamps and notes that a tool may
// read again by name, and all of them together hold little.
// PROCESS: DISK_SWEPT_BY_AGE.scratch_moved
const LOOSE: u64 = 1_000_000;

// Where the moved scratch stands, under the main checkout's git directory.
const KEPT: &str = "karo-tmp-kept";

// The sweep's knobs.
#[derive(Clone)]
pub(crate) struct Knobs {
    pub incremental: Duration,
    pub old: Duration,
    pub scratch: Duration,
    pub kept: Duration,
    pub within: Duration,
    pub pause: Duration,
    // Under this many bytes freed of a disk, what the sweep passed over there is sized, for at most `sizing`.
    pub little: u64,
    pub sizing: Duration,
    // How long the sweeps' lock is waited for.
    pub lock: Duration,
}

impl Knobs {
    // The knobs as `knob` reads them: a name and its default.
    pub(crate) fn of(knob: &dyn Fn(&str, f64) -> f64) -> Self {
        let hours = |k: &str, d: f64| Duration::from_secs_f64(knob(k, d) * 3600.0);
        Self {
            incremental: hours("KARO_SWEEP_INCREMENTAL_HOURS", INCREMENTAL_HOURS),
            old: hours("KARO_SWEEP_OLD_HOURS", OLD_HOURS),
            scratch: hours("KARO_SWEEP_SCRATCH_HOURS", SCRATCH_HOURS),
            kept: Duration::from_secs_f64(
                knob("KARO_SWEEP_KEPT_DAYS", KEPT_DAYS) * super::super::DAY,
            ),
            within: Duration::from_secs_f64(knob("KARO_SWEEP_SECS", SECS)),
            pause: Duration::from_secs_f64(knob("KARO_SWEEP_PAUSE_MS", PAUSE_MS) / 1000.0),
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a finite, non-negative knob"
            )]
            little: (knob(names::SWEEP_LITTLE_KNOB, names::SWEEP_LITTLE_GB) * 1e9) as u64,
            sizing: Duration::from_secs_f64(knob("KARO_SWEEP_SIZING_SECS", passed::SIZING_SECS)),
            lock: Duration::from_secs_f64(knob("KARO_SWEEP_LOCK_SECS", LOCK_SECS)),
        }
    }

    // The seconds after its start by which a sweep that lives has ended.
    fn limit(&self) -> f64 {
        (self.lock + self.within + self.sizing).as_secs_f64() + SLACK_SECS
    }
}

// The parts of a sweep, as its record and its report name them.
#[derive(Clone, Copy)]
enum Part {
    Gone,
    Tool,
    Incremental,
    Old,
    Kept,
    Moved,
}

const PARTS: [(Part, &str, &str); 6] = [
    (Part::Gone, "gone", "build output of trees that are gone"),
    (Part::Tool, "tool", "tool build state in builders' trees"),
    (
        Part::Incremental,
        "incremental",
        "incremental folders unwritten past their hours",
    ),
    (Part::Old, "old", "artifacts a later build replaced"),
    (Part::Kept, "kept", "moved scratch past its days"),
    (
        Part::Moved,
        "moved",
        "/tmp scratch moved to karo-tmp-kept (freed on /tmp's disk alone)",
    ),
];

// `path` where it stands strictly under `root` with no symbolic link on the way, else None: `root` is absolute, is not `/`, and is a
// directory and no link; the rest of `path` is one plain name or more, none of them empty, `.` or `..`; no part of it is a link, itself
// included; and resolved, it is still that same place under the resolved root. Every removal and every move asks this just before it acts.
// PROCESS: DISK_SWEPT_BY_AGE.only_under_root
pub(super) fn under(root: &Path, path: &Path) -> Option<PathBuf> {
    // `Path` drops an empty part and a `.` between two names, so the text is asked for them
    let text = path.to_str()?.strip_prefix('/')?;
    if text.split('/').any(|part| matches!(part, "" | "." | "..")) || root.parent().is_none() {
        return None;
    }
    let rest = path.strip_prefix(root).ok()?;
    let named = |c: Component| matches!(c, Component::Normal(_));
    if rest.as_os_str().is_empty()
        || !rest.components().all(named)
        || !std::fs::symlink_metadata(root).ok()?.is_dir()
    {
        return None;
    }
    let mut at = root.to_path_buf();
    for part in rest.components() {
        at.push(part);
        if std::fs::symlink_metadata(&at).ok()?.is_symlink() {
            return None;
        }
    }
    let real = std::fs::canonicalize(root).ok()?;
    (std::fs::canonicalize(path).ok()? == real.join(rest)).then_some(at)
}

// The bytes that go with `path`: a file with several names counts its share for each, since its blocks are freed only with the last.
pub(super) fn size(path: &Path) -> u64 {
    let mut total = 0;
    walk(path, |_, m| {
        total += m.blocks() * 512 / if m.is_dir() { 1 } else { m.nlink().max(1) };
        true
    });
    total
}

// Whether what `m` describes last changed, and was put where it is, before `cutoff`: by the content's time, which a copy keeps, and by the
// inode's, which a copy or a move sets anew, so that moved scratch counts its days from the move.
fn aged(m: &Metadata, cutoff: SystemTime) -> bool {
    let inode = UNIX_EPOCH + Duration::from_secs(u64::try_from(m.ctime()).unwrap_or(0));
    inode.max(m.modified().unwrap_or(UNIX_EPOCH)) < cutoff
}

// Whether `path` and all in it is [`aged`]; false where a directory in it cannot be read. The walk begins at `path` itself and ends at the
// first thing too young, so an entry moved here lately costs one look, whatever it holds.
fn stood(path: &Path, cutoff: SystemTime) -> bool {
    walk(path, |_, m| aged(m, cutoff))
}

// How many entries `path` holds, itself included, and their files' lengths together.
fn shape(path: &Path) -> (u64, u64) {
    let (mut count, mut length) = (0, 0);
    walk(path, |_, m| {
        count += 1;
        length += if m.is_dir() { 0 } else { m.len() };
        true
    });
    (count, length)
}

// One sweep under way.
struct Round<'a> {
    c: &'a Config,
    now: SystemTime,
    // Whether it removes and moves, or only lists.
    act: bool,
    began: Instant,
    // What each part came to: the entries and their bytes.
    sums: [(u64, u64); PARTS.len()],
    lines: Vec<String>,
    // The build directories passed over because their own build runs.
    skipped: Vec<String>,
    // The build directories come to before the time ran out, those passed over among them.
    reached: Vec<String>,
    // How many build directories there are to come to.
    folders: usize,
    // Whether the time ran out with something left.
    cut: bool,
}

impl<'a> Round<'a> {
    fn new(c: &'a Config, now: SystemTime, act: bool) -> Self {
        Self {
            c,
            now,
            act,
            began: Instant::now(),
            sums: [(0, 0); PARTS.len()],
            lines: Vec::new(),
            skipped: Vec::new(),
            reached: Vec::new(),
            folders: 0,
            cut: false,
        }
    }

    // The build directories on the external drive, before those here, which are more and would leave them no time: the bytes freed on each
    // drive, by its folder. They are kept apart from the sums of this sweep, which are the laptop's disk's.
    // PROCESS: DISK_SWEPT_BY_AGE.outside_swept_too
    fn outside(&mut self) -> serde_json::Value {
        let mut freed = serde_json::Map::new();
        for o in self.c.outside_there() {
            let _ = std::fs::create_dir_all(&o.state);
            let mut there = Round {
                began: self.began,
                ..Round::new(&o, self.now, self.act)
            };
            there.trees();
            self.lines.push(format!(
                "  {:>9}  on {}",
                gb(there.freed()),
                o.cargo.display()
            ));
            freed.insert(o.cargo.display().to_string(), json!(there.freed()));
        }
        // PROCESS: DISK_SWEPT_BY_AGE.scratch_moved
        if let Some(home) = karo_lane_facts::builds_outside::scratch(&self.c.mirror.join(".git")) {
            let mut there = Round {
                began: self.began,
                ..Round::new(self.c, self.now, self.act)
            };
            let entries = children(&home).into_iter().map(|(p, _, _)| p).collect();
            let live = live_paths(&self.c.proc);
            there.aged(&home, entries, live.as_deref());
            self.lines
                .push(format!("  {:>9}  in {}", gb(there.freed()), home.display()));
            freed.insert(home.display().to_string(), json!(there.freed()));
        }
        freed.into()
    }

    fn before(&self, age: Duration) -> SystemTime {
        self.now.checked_sub(age).unwrap_or(UNIX_EPOCH)
    }

    // Whether `share` of the sweep's time has passed; what is left waits for the next sweep.
    fn late(&mut self, share: f64) -> bool {
        let late = self.began.elapsed() >= self.c.hourly.within.mul_f64(share);
        self.cut |= late;
        late
    }

    fn sum(&mut self, part: Part, bytes: u64) {
        let (count, total) = &mut self.sums[part as usize];
        *count += 1;
        *total += bytes;
    }

    fn freed(&self) -> u64 {
        self.sums.iter().map(|(_, bytes)| bytes).sum()
    }

    // The bytes freed of the image, less the scratch moved onto it, and of `/tmp`'s disk ([`passed::DISKS`]).
    fn by_disk(&self) -> [u64; 2] {
        let (_, moved) = self.sums[Part::Moved as usize];
        [(self.freed() - moved).saturating_sub(moved), moved]
    }

    // Removes `path`, which stands under `root`, or only counts it: whether it went.
    fn remove(&mut self, part: Part, root: &Path, path: &Path) -> bool {
        let Some(path) = under(root, path) else {
            return false;
        };
        let item = Item {
            bytes: size(&path),
            path,
            why: "",
        };
        if self.act && !super::remove(&item) {
            return false;
        }
        self.sum(part, item.bytes);
        true
    }

    // Removes `paths` of `profile` as one, under the profile's cargo lock and only while `still` holds: false where a build has the lock or
    // a path would not go, and the profile is then left.
    fn unit(
        &mut self,
        part: Part,
        profile: &Path,
        paths: &[PathBuf],
        still: &dyn Fn() -> bool,
    ) -> bool {
        let lock = self
            .act
            .then(|| flock_within(&profile.join(".cargo-lock"), self.c.cargo_wait));
        if matches!(lock, Some(Ok(None) | Err(_))) {
            return false;
        }
        let root = &self.c.cargo;
        !still() || paths.iter().all(|p| self.remove(part, root, p))
    }

    // The parts of a sweep, in their order. The build directories come first, so that nothing else can use up their share of the time.
    // PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
    fn sweep(&mut self, live: &[PathBuf]) {
        self.trees();
        self.kept(live);
        self.homed();
        self.scratch(live);
    }

    // The scratch moved here before, each entry gone once it has stood its days. It begins nothing in the last sixth of the time (GUESS),
    // which is left for `/tmp`.
    // PROCESS: DISK_SWEPT_BY_AGE.scratch_moved
    fn kept(&mut self, live: &[PathBuf]) {
        let root = kept_root(self.c);
        for (group, _, meta) in children(&root) {
            let entries = if meta.is_dir() {
                children(&group).into_iter().map(|(p, _, _)| p).collect()
            } else {
                vec![group]
            };
            if !self.aged(&root, entries, Some(live)) {
                return;
            }
        }
    }

    // Those of `entries` under `root` that have stood their days and no process holds, removed: false once the time is out. None goes where
    // the live processes could not be read.
    // PROCESS: DISK_SWEPT_BY_AGE.scratch_moved
    fn aged(&mut self, root: &Path, entries: Vec<PathBuf>, live: Option<&[PathBuf]>) -> bool {
        let cutoff = self.before(self.c.hourly.kept);
        for entry in entries {
            if self.late(5.0 / 6.0) {
                return false;
            }
            if stood(&entry, cutoff) && live.is_some_and(|l| !held(l, &entry)) {
                self.remove(Part::Kept, root, &entry);
            }
        }
        true
    }

    // The build directories, each by itself, beginning after the last one the sweep before this one finished.
    // PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
    fn trees(&mut self) {
        let at = self.c.state.join("hourly-at");
        let last = std::fs::read_to_string(&at).unwrap_or_default();
        let mut all: Vec<(String, PathBuf)> = children(&self.c.cargo)
            .into_iter()
            .filter(|(_, _, m)| m.is_dir())
            .map(|(p, n, _)| (n, p))
            .collect();
        all.sort();
        let first = all.partition_point(|(n, _)| *n <= last);
        all.rotate_left(first);
        self.folders = all.len();
        let builders: Vec<PathBuf> = builder_pool::read_all(&self.c.mirror.join(".git"))
            .into_iter()
            .filter(|t| !t.reserved())
            .map(|t| t.tree)
            .collect();
        for (name, target) in all {
            if self.late(2.0 / 3.0) {
                return;
            }
            self.reached.push(name.clone());
            let was = self.freed();
            let builder = builders
                .iter()
                .any(|t| t.file_name().is_some_and(|n| n == &*name));
            self.tree(&target, &name, builder);
            let freed = self.freed() - was;
            if freed > 0 {
                self.lines.push(format!("  {:>9}  {name}", gb(freed)));
            }
            if self.act {
                let _ = std::fs::write(&at, &name);
                std::thread::sleep(self.c.hourly.pause);
            }
        }
    }

    // One build directory. The live processes are read again for each, since a build may have begun since the last.
    fn tree(&mut self, target: &Path, name: &str, builder: bool) {
        let c = self.c;
        let Some(live) = live_paths(&c.proc) else {
            return;
        };
        let old = self.before(c.hourly.old);
        if gone(c, target, name, &live, old) {
            self.remove(Part::Gone, &c.cargo, target);
            return;
        }
        let mut profiles = Vec::new();
        prune::profiles_in(target, prune::DEPTH, &mut profiles);
        if building(c, target, &profiles, &live) {
            self.skipped.push(name.to_owned());
            return;
        }
        let stale = self.before(c.hourly.incremental);
        for profile in profiles {
            if builder && profile == target.join("tool") && unbuilt(&profile, stale) {
                let stores = stores(&profile);
                self.unit(Part::Tool, &profile, &stores, &|| unbuilt(&profile, stale));
                continue;
            }
            self.incremental(&profile, stale);
            for paths in old::plan(&profile, old, 1) {
                // its fingerprint, the first of its paths, is written at each build of it
                if !self.unit(Part::Old, &profile, &paths, &|| idle(&paths[0], old)) {
                    break;
                }
            }
        }
    }

    // PROCESS: DISK_SWEPT_BY_AGE.busy_incremental
    fn incremental(&mut self, profile: &Path, stale: SystemTime) {
        for (dir, _, _) in children(&profile.join("incremental")) {
            let still = || idle(&dir, stale);
            let paths = std::slice::from_ref(&dir);
            if still() && !self.unit(Part::Incremental, profile, paths, &still) {
                return;
            }
        }
    }

    // Our idle scratch in `/tmp`, moved: the gate's check bundles, the research passes' folders, the task outputs, and the folders and the
    // large loose files at the top of `/tmp`. Never one that a live process holds, that holds a socket, a pipe or the credential file, or
    // that is a registered worktree's or a name a tool reads later (`tmp.rs`).
    // PROCESS: DISK_SWEPT_BY_AGE.scratch_moved
    fn scratch(&mut self, live: &[PathBuf]) {
        let c = self.c;
        let cutoff = self.before(c.hourly.scratch);
        let text =
            |p: Option<&std::ffi::OsStr>| p.unwrap_or_default().to_string_lossy().into_owned();
        let mut found: Vec<(PathBuf, &str, String)> = Vec::new();
        for group in homed::GROUPS {
            let at = c.tmp.join(group);
            // through its link the group stands in the kept folder already, where its entries count their days
            if at.is_symlink() {
                continue;
            }
            let ours = children(&at);
            let ours = ours.into_iter().filter(|(_, _, m)| m.uid() == c.uid);
            found.extend(ours.map(|(path, name, _)| (path, group, name)));
        }
        for (path, _) in tmp::outputs(&c.root, cutoff) {
            // its session's name goes with it, since another session may have an output of the same name
            let session = text(path.ancestors().nth(2).and_then(Path::file_name));
            let name = format!("{session}-{}", text(path.file_name()));
            found.push((path, "tasks", name));
        }
        for (path, _) in tmp::scratch(c) {
            let large = std::fs::symlink_metadata(&path)
                .is_ok_and(|m| m.is_dir() || m.blocks() * 512 >= LOOSE);
            if large {
                let name = text(path.file_name());
                found.push((path, "top", name));
            }
        }
        for (path, group, name) in found {
            if self.late(1.0) {
                return;
            }
            let free = tmp::unused(&path, cutoff) && !held(live, &path);
            if free && !leftovers::credentials_kept(&path) {
                self.shift(&path, group, &name, cutoff);
            }
        }
    }

    // Moves the scratch `from` to `group` of the kept folder, under `name` or that name numbered where it is taken. It is copied, the copy
    // compared, and only then is the scratch removed, unless something wrote it meanwhile. The disk it goes to keeps the floor free.
    fn shift(&mut self, from: &Path, group: &str, name: &str, cutoff: SystemTime) {
        let c = self.c;
        let Some(from) = under(&c.tmp, from) else {
            return;
        };
        let bytes = size(&from);
        if !self.act {
            self.sum(Part::Moved, bytes);
            return;
        }
        let root = kept_root(c);
        let dir = root.join(group);
        let room = std::fs::create_dir_all(&dir).is_ok()
            && super::super::disk::free(&dir).is_some_and(|f| f > c.floor + bytes);
        // a folder of the kept root that is a link leads elsewhere
        if !room || under(&root, &dir).is_none() {
            return;
        }
        let part = dir.join(format!(".part-{name}"));
        let copied = !part.exists()
            && Command::new("cp")
                .args(["-a", "--no-target-directory", "--"])
                .args([&from, &part])
                .stderr(std::process::Stdio::null())
                .status()
                .is_ok_and(|s| s.success());
        // a part left by a copy that failed is taken once it has stood its days
        if !copied || shape(&part) != shape(&from) {
            return;
        }
        let to = std::iter::once(dir.join(name))
            .chain((2..1000).map(|n| dir.join(format!("{name}.{n}"))))
            .find(|p| std::fs::symlink_metadata(p).is_err());
        let there = to.is_some_and(|to| std::fs::rename(&part, to).is_ok());
        let item = Item {
            path: from,
            bytes,
            why: "",
        };
        if there && idle(&item.path, cutoff) && super::remove(&item) {
            self.sum(Part::Moved, bytes);
        }
    }

    // What the parts came to, as the record holds it.
    fn parts(&self) -> serde_json::Value {
        let mut out = json!({});
        for (part, name, _) in PARTS {
            let (count, bytes) = self.sums[part as usize];
            out[name] = json!({"entries": count, "bytes": bytes});
        }
        out
    }

    fn report(&self, secs: f64) -> String {
        let verb = if self.act { "swept" } else { "would sweep" };
        let mut out = vec![format!("disk-sweep: {verb}, by part:")];
        for (part, _, said) in PARTS {
            let (count, bytes) = self.sums[part as usize];
            out.push(format!("  {:>9}  {count:>6}  {said}", gb(bytes)));
        }
        out.push("by build directory:".to_owned());
        out.extend(self.lines.iter().cloned());
        if !self.skipped.is_empty() {
            out.push(format!(
                "passed over, their own build runs: {}",
                self.skipped.join(", ")
            ));
        }
        if self.cut {
            out.push("its time ran out; the next sweep goes on from there".to_owned());
        }
        let end = if self.act {
            ""
        } else {
            "; nothing was removed or moved - make disk-sweep DRY=0 does it"
        };
        out.push(format!("disk-sweep: {secs:.0} s{end}"));
        out.join("\n") + "\n"
    }
}

pub(super) fn gb(bytes: u64) -> String {
    let hundredths = bytes / 10_000_000;
    format!("{}.{:02} GB", hundredths / 100, hundredths % 100)
}

fn kept_root(c: &Config) -> PathBuf {
    c.mirror.join(".git").join(KEPT)
}

fn held(live: &[PathBuf], path: &Path) -> bool {
    live.iter().any(|l| l.starts_with(path))
}

// Whether the build directory `target` is of a tree that is no longer there: no process is in it, no live tree has its name, no code
// builds into it, and it is proven dead or, where nothing in it names the tree it was built from, has been idle since `cutoff`.
// PROCESS: DISK_SWEPT_BY_AGE.dead_directory
fn gone(c: &Config, target: &Path, name: &str, live: &[PathBuf], cutoff: SystemTime) -> bool {
    let trees = cargo::trees(c);
    let nameless = || {
        trees.as_ref().is_some_and(|t| !t.iter().any(|n| n == name))
            && !cargo::BUILT_INTO.contains(&name)
            && cargo::built_from(target).is_none()
            && idle(target, cutoff)
    };
    !cargo::in_use(target, live, &c.proc)
        && (cargo::dead(target, name, trees.as_deref()) || nameless())
}

// Whether a build of this tree's own runs: its run record names a live process, or one holds a profile's cargo lock or a file in its
// stores. A process that only runs a tool out of the directory is no build and holds up nothing.
// PROCESS: DISK_SWEPT_BY_AGE.live_kept
fn building(c: &Config, target: &Path, profiles: &[PathBuf], live: &[PathBuf]) -> bool {
    let inside = |p: &PathBuf| {
        held(live, &p.join(".cargo-lock")) || cargo::STORES.iter().any(|s| held(live, &p.join(s)))
    };
    cargo::run_member_alive(target, 3, &c.proc) || profiles.iter().any(inside)
}

// The stores of a profile, those that stand, its fingerprints first.
fn stores(profile: &Path) -> Vec<PathBuf> {
    [".fingerprint", "incremental", "build", "deps"]
        .iter()
        .map(|s| profile.join(s))
        .filter(|p| p.exists())
        .collect()
}

// Whether nothing was built in a builder's `tool/` since `cutoff`. A builder's tree runs the shared tools and builds its own in another
// folder (`scripts/hooks/lib/tool-source.sh`), so what cargo keeps here is left from before that, unless a build shows otherwise. The
// programs beside the stores stay, since the launcher may still run one.
// PROCESS: DISK_SWEPT_BY_AGE.builder_tools
fn unbuilt(profile: &Path, cutoff: SystemTime) -> bool {
    [".fingerprint", "incremental"]
        .iter()
        .map(|s| profile.join(s))
        .all(|p| !p.exists() || idle(&p, cutoff))
}

// `t` as the record writes a time.
fn stamp(t: SystemTime) -> String {
    karo_lane::owed_due::stamp(t.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs())
}

// `hourly [act]`: the sweep, only listed without `act`. One that acts adds a line to its record before it waits for the sweeps' lock, and
// another as it ends or gives up. One that is killed leaves the first alone, which the watchdog says once its `limit` has passed
// (`rust/gate/crates/lane_watch/src/watchdog/disk.rs`). Where the live processes cannot be read, nothing is judged.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub(crate) fn run(c: &Config, now: SystemTime, act: bool) -> Reply {
    let refused = |why: String| Reply {
        stdout: String::new(),
        stderr: format!("disk-sweep: {why}\n"),
        code: 1,
    };
    let (asked, started, pid) = (Instant::now(), stamp(now), std::process::id());
    if act {
        // a disk too full to take the line is swept all the same
        let limit = c.hourly.limit();
        let _ = record(c, &json!({"started": started, "pid": pid, "limit": limit}));
    }
    let sweep = || {
        let live = live_paths(&c.proc)?;
        let mut round = Round::new(c, now, act);
        let before = super::super::disk::free(&c.cargo);
        let outside = round.outside();
        round.sweep(&live);
        let took = round.began.elapsed();
        let written = if act {
            let freed = round.by_disk();
            let over = passed::over(&round, &live, freed);
            let line = json!({
                "utc": stamp(now + asked.elapsed()),
                "started": started,
                "pid": pid,
                "secs": took.as_secs(),
                "parts": round.parts(),
                "skipped": round.skipped,
                "cut": round.cut,
                "folders": {"reached": round.reached.len(), "of": round.folders},
                "free_before": before,
                "free_after": super::super::disk::free(&c.cargo),
                "tmp_free_after": super::super::disk::free(&c.tmp),
                "freed": json!({(passed::DISKS[0]): freed[0], (passed::DISKS[1]): freed[1]}),
                "passed": over,
                "outside": outside,
            });
            record(c, &line)
        } else {
            Ok(())
        };
        Some((round.report(took.as_secs_f64()), written))
    };
    let done = if act {
        super::super::locked_within(c, c.hourly.lock.as_secs_f64(), sweep)
    } else {
        Some(sweep())
    };
    // its starters read none of its output, so why it gave up goes in the record too
    let gave_up = |why: &str| {
        if act {
            let _ = record(c, &json!({"started": started, "pid": pid, "refused": why}));
        }
        refused(why.to_owned())
    };
    match done {
        Some(Some((stdout, Ok(())))) => Reply {
            stdout,
            stderr: String::new(),
            code: 0,
        },
        Some(Some((_, Err(e)))) => refused(format!("its record could not be written ({e})")),
        Some(None) => gave_up("the live processes could not be read, so nothing is judged"),
        None => gave_up("another sweep holds the lock; run it again once it ends"),
    }
}

// A line added to the sweeps' record, in one write, since a start's is made outside the lock.
fn record(c: &Config, line: &serde_json::Value) -> std::io::Result<()> {
    let dir = names::lane_dir(&c.mirror.join(".git"));
    std::fs::create_dir_all(&dir)?;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(names::DISK_SWEEP))?;
    file.write_all(format!("{line}\n").as_bytes())
}

#[cfg(test)]
mod tests;
