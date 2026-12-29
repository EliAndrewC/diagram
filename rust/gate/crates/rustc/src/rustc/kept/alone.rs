// IS THIS TEST BUILD ONE CRATE ALONE? Told before the build starts, so that it takes the small lane and never waits in the queue for a
// wide build slot (`slot.rs`; it takes a wide one only where the lane is held and one is free, or on the critical path). A test build
// whose dependencies are all fresh compiles the crate's library and its tests and nothing else - two rustc at once, 1.42 GiB at the
// most (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-26/small-build-memory/results.md`) - where the builds the slot is for run a dozen.
//
// THE TELLING, two tests of each key, both needed:
//
// 1. THE KEY: the content id of every file a build compiles of the crates this one builds from by path (`compiled`: their manifests and
//    Rust files, not their tests or notes; and the files those compile in), the workspace's manifests, lockfile and
//    `.cargo/config.toml`, the compiler, the build's words (its features) and the `RUSTFLAGS` it inherits - NOT what its tests read at
//    run time. It is kept in the target directory the build writes (`<target>/karo-alone/`), so a new or wiped one holds none and a
//    cold build is never told small.
// 2. THE TIMES: every one of those files is older than the key's file, whose time is the START of the build that kept it (it is
//    written beside itself before the build and moved into place when the build passes; a rename keeps the time). Content alone
//    is not enough: cargo judges a path crate by its files' times, so a dependency's file put back by `git checkout` at its
//    committed content is compiled again though no content id moved. A file at the key's own instant counts as newer.
//
// A manifest and `.cargo/config.toml` are keyed by what they say and asked no time: cargo judges them by that, so a comment written in
// one compiles nothing (`said.rs`, and the one time a lint keeps). Such a file put back after a build of other words that failed may be
// told alone where cargo compiles more: that costs a place in the lane, never a compile past the count. The workspace's manifest and
// its lock are keyed by what they say beyond the workspace's own crates (`outside.rs`), so a crate added or split tells no build of
// another wide; the lock is asked no time either.
//
// Where both hold, cargo finds every dependency's unit fresh. Anything else - a dependency edited or rewritten, a manifest, the
// first build in a target directory, a fresh run or one outside a repository, which ask no binary key - is a wide slot.
//
// A DEPENDENCY ANOTHER CRATE'S BUILD COMPILED. The crate's own key says only what ITS last build found, so by it alone every crate built
// on an edited one would wait for a wide slot, though the first of their builds compiled the edited one for them all. So a passing
// build also keeps a key for each crate it builds from (`karo-alone/units/`: that crate's files and its own dependencies', by the same
// two tests), and a crate is told alone where each dependency's key stands, whichever build kept it. Its own library's key is kept too:
// a test build compiles it for the doctests, a check as one of its targets.
//
// AND AN OUTSIDE CRATE IT COMPILED. Were a crate's outside crates known built only by its own key, a crate whose own key is missing or
// old would wait for a wide slot with every dependency built. So each line of a manifest's dependency sections, its path left out, has a
// key as a dependency does, kept by any build of the family: the same words at the same workspace files are the same build.
//
// A KEY SERVES ONE FAMILY, the crates under one directory of `rust/` (`units/<family>+<crate>-<check>`): a library is one unit for every
// dependent only where its features are one set, which holds within a family (checked by `checks`' `guard_deps/feature_sets.rs`) and not
// across them - `embed` and `building_maps` pull other features of outside
// crates than the guard and the gate do. That check does not see an outside crate's features, so `rust/Cargo.toml` names those that would differ between the gate's
// roots. A telling wrong for this cause costs a place in the lane, never a compile past the count, since the build still takes the
// pool's tokens; its sign is a `slot-tell` 0 before `compiled` over 1.
//
// NOTHING TO COMPILE. The crate's own key holds its own sources and its dependencies': where it stands too, cargo compiles nothing and
// the call takes no slot and no token, at -j 1 (`run.rs`'s `cargo_current`), so it waits for nobody.
//
// ONE TELLING A CRATE A RUN, asked beside the binary key's build (`Verdict::ask`) and kept on the verdict, so the second asking
// of a red build (`stepped`) runs in the same lane by construction. A build that passes keeps its keys; one that fails keeps none of
// its own and leaves those there as they are, so a red build told alone is told alone again: no dependency moved.
//
// A LINT PASS IS TOLD THE SAME WAY, BY A KEY OF ITS OWN (`lint.rs`): clippy's check units have their own fingerprints, which a test
// build does not freshen, and one pass's are not another's, so each pass keeps a key named by its words
// (`<crate>-lint--all-targets`) and is told alone only by what the same pass last built, for this crate or another of its family.
//
// Each telling writes a `Phase` line, `slot-tell`: its span is the telling's cost (some milliseconds: one `stat` a dependency's
// file), its code 0 where the build was told alone, 1 where not and 2 where it has nothing to compile. A line of code 1 says why in
// `wide`: each key that did not stand, a crate or a manifest's line, and how ([`Record::fault`]), three and a count. With no lane
// (`KARO_BUILD_SLOTS_SMALL=0`, no wide slots) nothing is told and no key is kept.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use karo_base::sha256;

use super::super::{cargo, cargo_current, cargo_small, phase, shown, Ran, World};
use super::{built_from, rel_dir, relative, said, Kept, WORKSPACE};
use serde_json::{json, Map};

// The keys' directory, under the target directory a build writes.
pub(in crate::rustc) const DIR: &str = "karo-alone";
// The keys of dependencies and manifests' lines, under the keys' directory.
const UNITS: &str = "units";
// A telling's `Phase` step.
pub(in crate::rustc) const STEP: &str = "slot-tell";

// What a manifest's line naming its own crate holds.
const ITSELF: &str = "path = \".\"";
// How many keys a wide telling's line names before it counts the rest.
// PROCESS: GUESS
const NAMED: usize = 3;

// What a build will compile, as told before it starts.
#[derive(Clone, Copy, PartialEq)]
enum Work {
    // Nothing: no slot.
    Nothing,
    // Its crate alone: the small lane.
    Alone,
    // More, or it cannot be told: a wide slot.
    More,
}

// A key and the newest time of the files in it.
#[derive(Clone)]
struct Part {
    key: String,
    newest: SystemTime,
}

impl Part {
    // The parts as one: their keys under `what`, the newest of their times.
    fn of(what: &str, parts: &[&Part]) -> Self {
        let keys: Vec<&str> = parts.iter().map(|p| p.key.as_str()).collect();
        Self {
            key: sha256::hex(format!("{what}\n{}", keys.join("\n")).as_bytes()),
            newest: parts
                .iter()
                .map(|p| p.newest)
                .max()
                .unwrap_or(SystemTime::UNIX_EPOCH),
        }
    }
}

// A key and where it is kept: what every build of these words is keyed on, then its own.
struct Record {
    at: PathBuf,
    base: Part,
    part: Part,
}

impl Record {
    // Why the kept key does not stand; none where it does.
    fn fault(&self) -> Option<&'static str> {
        let kept = std::fs::read_to_string(&self.at).ok();
        let Some((text, when)) = kept.zip(modified(&self.at)) else {
            return Some("no record");
        };
        let mut lines = text.lines();
        if lines.next() != Some(&self.base.key) {
            return Some("a workspace file, the compiler or the build's words moved");
        }
        if lines.next() != Some(&self.part.key) {
            return Some("its sources moved");
        }
        (self.base.newest.max(self.part.newest) >= when).then_some("a file's time")
    }

    fn text(&self) -> String {
        format!("{}\n{}\n", self.base.key, self.part.key)
    }
}

// What a crate's build was told before it started.
pub(in crate::rustc) struct Told {
    // Where its key is kept; none for a build nothing told.
    at: Option<PathBuf>,
    key: String,
    // The keys of what it compiles for others that do not stand - the crates it builds from, its own library, their manifests'
    // lines - each one's file and text, kept where the build passes.
    units: Vec<(PathBuf, String)>,
    work: Work,
}

// The run's crates and files as the telling reads them.
struct Tree<'a> {
    root: &'a Path,
    kept: &'a Kept,
    // The check whose build is told.
    cmd: &'a str,
    // Each crate's files with their content ids, a path the crate's whose directory holds it most nearly.
    files: BTreeMap<String, Vec<(&'a str, &'a str)>>,
    // The crates each names by path, and each one's `Part`, read once.
    edges: RefCell<BTreeMap<PathBuf, Vec<PathBuf>>>,
    own: RefCell<BTreeMap<(PathBuf, bool), Part>>,
}

impl<'a> Tree<'a> {
    fn of(root: &'a Path, kept: &'a Kept, cmd: &'a str) -> Self {
        let mut dirs: Vec<String> = kept.all.iter().map(|m| rel_dir(m, root)).collect();
        dirs.sort_by_key(|d| std::cmp::Reverse(d.len()));
        let mut files: BTreeMap<String, Vec<(&str, &str)>> = BTreeMap::new();
        for (path, id) in &kept.ids {
            if let Some(dir) = dirs.iter().find(|d| path.starts_with(d.as_str())) {
                files.entry(dir.clone()).or_default().push((path, id));
            }
        }
        Self {
            root,
            kept,
            cmd,
            files,
            edges: RefCell::default(),
            own: RefCell::default(),
        }
    }

    // The key and newest time of `files` and what those compile in. A file that is gone is in the key as gone and has no time; one
    // the tree was read with that cannot be asked its time now is newer than any key. A manifest and cargo's configuration are in it by
    // what they say, their time left out where cargo compiles nothing for it (`said.rs`), but `whole` for a crate with a build script.
    fn part(&self, files: &[(&'a str, &'a str)], whole: bool) -> Part {
        let mut all = files.to_vec();
        all.extend(
            files
                .iter()
                .filter_map(|(p, _)| self.kept.includes.get(*p))
                .flatten()
                .map(|p| (p.as_str(), self.kept.ids.get(p).map_or("", String::as_str))),
        );
        all.sort_unstable();
        all.dedup();
        let mut text = String::new();
        let mut newest = SystemTime::UNIX_EPOCH;
        let unasked = SystemTime::now() + std::time::Duration::from_secs(86400);
        for (path, id) in all {
            // the workspace's two files by what they say beyond its crates (`outside.rs`), but whole where a source compiles one in
            let named = files.iter().any(|(p, _)| *p == path);
            let said = self.kept.outside.get(path).filter(|_| named).or_else(|| {
                let code = self.kept.code.get(path);
                code.filter(|_| !whole && said::read_so(path))
            });
            let _ = writeln!(text, "{path} {}", said.map_or(id, String::as_str));
            if !id.is_empty() && (said.is_none() || said::timed(self.cmd, path)) {
                newest = newest.max(modified(&self.root.join(path)).unwrap_or(unasked));
            }
        }
        Part {
            key: sha256::hex(text.as_bytes()),
            newest,
        }
    }

    // The part of `manifest`'s crate a build compiles: its own test files with it where `tests`, the crate built and never one it
    // builds from (`compiled`).
    fn own(&self, manifest: &Path, tests: bool) -> Part {
        let at = (manifest.to_path_buf(), tests);
        if let Some(part) = self.own.borrow().get(&at) {
            return part.clone();
        }
        let dir = rel_dir(manifest, self.root);
        let files = self.files.get(&dir).map_or(&[][..], Vec::as_slice);
        let whole = scripted(self.root, &dir, files);
        let part = if whole {
            self.part(files, whole)
        } else {
            self.part(&compiled(&dir, files, &self.kept.tests, tests), whole)
        };
        self.own.borrow_mut().insert(at, part.clone());
        part
    }

    // The crates `manifest`'s build compiles before it: those it names by path, its dev-dependencies with them where `dev` (the
    // crate built, never one it builds from), and those they name. Itself only where one of them builds from it.
    fn closure(&self, manifest: &Path, dev: bool) -> BTreeSet<PathBuf> {
        let mut found = BTreeSet::new();
        let mut todo = built_from(self.root, manifest, &self.kept.all, dev);
        while let Some(at) = todo.pop() {
            if found.insert(at.clone()) {
                let mut edges = self.edges.borrow_mut();
                let named = edges
                    .entry(at)
                    .or_insert_with_key(|m| built_from(self.root, m, &self.kept.all, false));
                todo.extend(named.iter().cloned());
            }
        }
        found
    }
}

// The lines of `manifest`'s dependency sections, the paths in them left out (they differ by the crate's own depth): what it asks of
// each, its features with it; its line naming itself asks nothing of another. The dev-dependencies' where `dev`. A table of its own
// (`[dependencies.x]`) is its header and its lines.
fn entries(manifest: &Path, dev: bool) -> BTreeSet<String> {
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let (mut on, mut table) = (false, String::new());
    let mut found = BTreeSet::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            on = line.contains("dependencies") && (dev || !line.contains("dev-dependencies"));
            table = line
                .split_once("dependencies.")
                .map_or_else(String::new, |(_, name)| format!("[{name} "));
        } else if on && !line.is_empty() && !line.starts_with('#') && !line.contains(ITSELF) {
            let pathless = line
                .split_once("path = \"")
                .and_then(|(before, rest)| Some((before, rest.split_once('"')?.1)))
                .map(|(before, after)| format!("{before}{}", after.trim_start_matches([',', ' '])));
            found.insert(format!("{table}{}", pathless.as_deref().unwrap_or(line)));
        }
    }
    found
}

// WHAT A BUILD COMPILES OF A CRATE: of `files`, the crate's under `dir`, its manifest and its Rust files - the files those compile in
// are added by `Tree::part` - less those only its own tests compile (`kept.tests`, and its `tests/`, `benches/` and `examples/`) but
// where `tests`. Its notes, guides and data files no rustc reads, and cargo judges a path crate by the files rustc read (its dep-info),
// so an edit of one leaves it fresh, and a key that held them would send the crates built on it to a wide slot for nothing.
fn compiled<'a>(
    dir: &str,
    files: &[(&'a str, &'a str)],
    tests: &BTreeSet<String>,
    with_tests: bool,
) -> Vec<(&'a str, &'a str)> {
    let manifest = format!("{dir}Cargo.toml");
    let test_target = |p: &str| {
        ["tests/", "benches/", "examples/"]
            .iter()
            .any(|t| p.strip_prefix(dir).is_some_and(|r| r.starts_with(t)))
    };
    files
        .iter()
        .filter(|(p, _)| {
            *p == manifest
                || p.ends_with(".rs") && (with_tests || !tests.contains(*p) && !test_target(p))
        })
        .copied()
        .collect()
}

// Has the crate under `dir` a build script (`build.rs`, or a `build =` its manifest names)? Such a crate keeps every file in its key, by
// its whole text and its time: the script may read any, and cargo runs one that names no input again when a file of the crate moves.
fn scripted(root: &Path, dir: &str, files: &[(&str, &str)]) -> bool {
    files.iter().any(|(p, _)| *p == format!("{dir}build.rs"))
        || std::fs::read_to_string(root.join(format!("{dir}Cargo.toml")))
            .unwrap_or_default()
            .lines()
            .any(|l| l.trim_start().starts_with("build ="))
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

// What every build of these words is keyed on: the compiler, the words, the flags it inherits and the workspace's files.
fn base(world: &World, tree: &Tree<'_>, args: &[&str]) -> Part {
    let mut text = format!("alone\n{}\n{}\n", tree.kept.compiler, args.join(" "));
    for flags in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"] {
        let _ = writeln!(text, "{flags}={}", world.root.var(flags));
    }
    let files: Vec<(&str, &str)> = tree
        .kept
        .ids
        .iter()
        .filter(|(p, _)| WORKSPACE.contains(&p.as_str()))
        .map(|(p, i)| (p.as_str(), i.as_str()))
        .collect();
    Part::of(&text, &[&tree.part(&files, false)])
}

impl Told {
    // A build nothing told: a wide slot, and no key kept.
    pub(in crate::rustc) fn wide() -> Self {
        Self {
            at: None,
            key: String::new(),
            units: Vec::new(),
            work: Work::More,
        }
    }

    // The telling of `cmd`'s build of `manifest`'s crate, whose words are `args`: a test build (`test`, `test-counters`), a
    // dependent's compile (`check`) or one pass of the lint (`lint--all-targets`, ...); `cmd` names the key's file.
    pub(in crate::rustc) fn of(
        world: &World,
        cmd: &str,
        manifest: &Path,
        kept: &Kept,
        args: &[&str],
    ) -> Self {
        if world.small.count == 0 {
            return Self::wide();
        }
        let began = karo_event_log::guards::event_log_hooks::began();
        let target = world
            .target_override
            .as_ref()
            .map_or_else(|| world.target.clone(), PathBuf::from);
        let name = |m: &Path| format!("{}-{cmd}", shown(world, m).replace('/', "_"));
        let dir = target.join(DIR);
        let at = dir.join(name(manifest));
        let tree = Tree::of(&world.root, kept, cmd);
        let base = base(world, &tree, args);
        let parts = |what: &str, of: &BTreeSet<PathBuf>| {
            let parts: Vec<Part> = of
                .iter()
                .map(|m| tree.own(m, what == "own" && m == manifest))
                .collect();
            Part::of(what, &parts.iter().collect::<Vec<_>>())
        };
        let path = relative(manifest, &world.root);
        let family = path.split('/').nth(1).unwrap_or_default();
        let record = |name: &str, part: Part| Record {
            at: dir.join(UNITS).join(format!("{family}+{name}")),
            base: base.clone(),
            part,
        };
        let unit = |m: &Path| {
            let mut below = tree.closure(m, false);
            below.insert(m.to_path_buf());
            record(&name(m), parts("unit", &below))
        };
        let entry = |line: &str| {
            let id = sha256::hex(line.as_bytes());
            record(&format!("{}-{cmd}", &id[..16]), Part::of(line, &[]))
        };
        let from = tree.closure(manifest, true);
        // what must stand for the crate to be alone, then what its build compiles beside that
        let asked = entries(manifest, true);
        let needs = from
            .iter()
            .map(|m| (shown(world, m), unit(m)))
            .chain(asked.iter().map(|line| (line.clone(), entry(line))));
        let (mut units, mut wide) = (Vec::new(), Vec::new());
        for (what, record) in needs {
            if let Some(fault) = record.fault() {
                wide.push(format!("{what}: {fault}"));
                units.push(record);
            }
        }
        let lines: BTreeSet<String> = from.iter().flat_map(|m| entries(m, false)).collect();
        units.extend(
            lines
                .difference(&asked)
                .map(|line| entry(line))
                .chain([unit(manifest)])
                .filter(|record| record.fault().is_some()),
        );
        let mut all = from;
        all.insert(manifest.to_path_buf());
        let own = Record {
            at,
            base: base.clone(),
            part: parts("own", &all),
        };
        let (work, code) = match (wide.is_empty(), own.fault()) {
            (true, None) => (Work::Nothing, 2),
            (true, _) => (Work::Alone, 0),
            _ => (Work::More, 1),
        };
        let mut fields = Map::new();
        fields.insert("crates".into(), json!([shown(world, manifest)]));
        if !wide.is_empty() {
            let more = wide.len().saturating_sub(NAMED);
            wide.truncate(NAMED);
            wide.extend((more > 0).then(|| format!("{more} more")));
            fields.insert("wide".into(), json!(wide));
        }
        phase::wrote_with(world, STEP, (began, code), fields);
        Self {
            key: own.text(),
            at: Some(own.at),
            units: units
                .into_iter()
                .map(|r| (r.at.clone(), r.text()))
                .collect(),
            work,
        }
    }

    // Was the build told anything to compile?
    pub(in crate::rustc) fn compiles(&self) -> bool {
        self.work != Work::Nothing
    }

    // Was the build told to compile its crate alone, or nothing?
    pub(in crate::rustc) fn alone(&self) -> bool {
        self.work != Work::More
    }

    // The build, in the lane it was told: no slot where it compiles nothing, the small lane where its crate alone, a wide slot
    // otherwise; its keys written before it starts and kept where it passes.
    pub(in crate::rustc) fn cargo(&self, world: &World, args: &[&str], manifest: &Path) -> Ran {
        self.keeping(|| {
            let ran = match self.work {
                Work::Nothing => cargo_current(world, args, manifest, &[]),
                Work::Alone => cargo_small(world, args, manifest, &[]),
                Work::More => cargo(world, args, manifest, &[]),
            };
            let passed = ran.code == 0;
            (ran, passed)
        })
    }

    // `cargo` for a lint pass, with the words `after` handed on to clippy: no slot where it was told nothing is left to compile (each
    // crate's own pass after a joined one), else the small lane, even for a pass told wide. A lint pass is all but serial in a
    // directory that holds check units, so a wide slot held for it would leave nearly all its cores idle.
    pub(in crate::rustc) fn lane_with(
        &self,
        world: &World,
        args: &[&str],
        manifest: &Path,
        after: &[&str],
    ) -> Ran {
        self.keeping(|| {
            let ran = if self.compiles() {
                cargo_small(world, args, manifest, after)
            } else {
                cargo_current(world, args, manifest, after)
            };
            let passed = ran.code == 0;
            (ran, passed)
        })
    }

    // The build `go` runs, which says whether it passed, its keys kept where it did: the crate's own written beside itself
    // (`<key>.new`) before `go` starts and moved into place after, so the key's time is the build's start, and the same time
    // given to each dependency's key. Told nothing, or told nothing is left to compile, it keeps nothing.
    pub(in crate::rustc) fn keeping<T>(&self, go: impl FnOnce() -> (T, bool)) -> T {
        let Some(at) = self.at.as_ref().filter(|_| self.work != Work::Nothing) else {
            return go().0;
        };
        let new = PathBuf::from(format!("{}.new", at.display()));
        let _ = std::fs::create_dir_all(at.with_file_name(UNITS));
        let _ = std::fs::write(&new, &self.key);
        let (done, passed) = go();
        if !passed {
            let _ = std::fs::remove_file(&new);
            return done;
        }
        if let Some(when) = modified(&new) {
            for (unit, key) in &self.units {
                let _ = keep_at(unit, key, when);
            }
        }
        let _ = std::fs::rename(&new, at);
        done
    }
}

// `key` at `at` with the time `when`, put there in one rename.
fn keep_at(at: &Path, key: &str, when: SystemTime) -> std::io::Result<()> {
    let new = PathBuf::from(format!("{}.new", at.display()));
    std::fs::write(&new, key)?;
    std::fs::File::options()
        .write(true)
        .open(&new)?
        .set_modified(when)?;
    std::fs::rename(&new, at)
}
