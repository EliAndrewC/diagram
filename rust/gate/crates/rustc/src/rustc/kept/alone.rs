// IS THIS TEST BUILD ONE CRATE ALONE (feature 451 T347)? Told before the build starts, so that it takes the small lane and never
// one of the wide build slots (`slot.rs`). Measured 2026-11-26 (`docs/records/measurements/2026-11-26/small-build-memory/results.md`): a
// test build whose dependencies are all fresh compiles the crate's library and its tests and nothing else - two rustc at once,
// 0.19-0.64 GiB anonymous after a body edit, 1.42 GiB at the most - where the builds the slot is for run a dozen.
//
// THE TELLING, two tests of each key, both needed:
//
// 1. THE KEY: the content id of every file a build compiles of the crates this one builds from by path (`compiled`, 499 T45: their
//    manifests and Rust files, not their tests or notes; and the files those compile in), the
//    workspace's manifests, lockfile and `.cargo/config.toml`, the compiler, the build's words (its features) and the
//    `RUSTFLAGS` it inherits - NOT what its tests read at run time. It is kept in the target directory the build
//    writes (`<target>/l7r-alone/`), so a new or wiped one holds none and a cold build is never told small.
// 2. THE TIMES: every one of those files is older than the key's file, whose time is the START of the build that kept it (it is
//    written beside itself before the build and moved into place when the build passes; a rename keeps the time). Content alone
//    is not enough: cargo judges a path crate by its files' times, and a dependency's file put back by `git checkout` at its
//    committed content made `land` recompile `reviews` (4 rustc) at an unchanged content key (the record's run `w`). A file at
//    the key's own instant counts as newer.
//
// Where both hold, cargo finds every dependency's unit fresh. Anything else - a dependency edited or rewritten, a manifest, the
// first build in a target directory, a fresh run or one outside a repository, which ask no binary key - is a wide slot, as before.
//
// A DEPENDENCY ANOTHER CRATE'S BUILD COMPILED (489 T47). The crate's own key says what ITS last build found, so after an edit of one
// crate every crate built on it was told wide though the first of their builds had compiled the edited one for them all: 708 of the
// 1,090 pool-tree test builds told not alone from 2026-12-19 01:35Z to 13:35Z compiled one crate, 704 of them after a build of the
// same tree whose dependencies covered theirs, and they waited 332 min (`docs/records/measurements/2026-12-19/489-t47-express-lane/`).
// So a passing build also keeps a key for each crate it builds from (`l7r-alone/units/`: that crate's files and its
// own dependencies', by the same two tests), and a crate is told alone where each dependency's key stands, whichever build kept it.
// Its own library's key is kept too: a test build compiles it for the doctests, a check as one of its targets (497 T46).
//
// AND AN OUTSIDE CRATE IT COMPILED (497 T46). What said a crate's outside crates are built was the first line of its own key, which
// only its own build renews: 880 of the 939 one-crate builds and checks told wide from 2026-12-19 18:21Z to 12-20 03:00Z had every
// dependency's key standing and no key of their own (374), one a workspace file had moved past (281) or was newer than (225), and
// waited 501 min (`docs/records/measurements/2026-12-20/497-t46-wide-telling/`). So each line of a manifest's dependency sections,
// its path left out, has a key as a dependency does, kept by any build of the family: the same words at the same workspace files
// are the same build.
//
// A KEY SERVES ONE FAMILY, the crates under one directory of `rust/` (`units/<family>+<crate>-<check>`): a library is one unit for every
// dependent only where its features are one set, which holds within a family (451 T325, `checks`' `guard_deps/feature_sets.rs`) and not
// across them - the guard's crates build the shared ones with `test-env`, `embed` and `mode_a` pull other features of outside crates
// (read from cargo's unit graph, 489 T47's record). An outside crate's features T325 cannot see: `aho-corasick`'s differed between the
// gate's roots until `rust/Cargo.toml` named them, and 8 crates compiled under a telling of one. Such a build takes a lane place and the
// pool's tokens, so a wrong telling costs a place, never a compile past the count; its sign is a `slot-tell` 0 before `compiled` over 1.
//
// NOTHING TO COMPILE (489 T47). The crate's own key holds its own sources and its dependencies': where it stands too, cargo compiles
// nothing and the call takes no slot and no token, at -j 1 (`run.rs`'s `cargo_current`) - 115 such builds waited 18 min in the same window.
//
// ONE TELLING A CRATE A RUN, asked beside the binary key's build (`Verdict::ask`) and kept on the verdict, so the second asking
// of a red build (`stepped`) runs in the same lane by construction. A build that passes keeps its keys; one that fails keeps none of
// its own and leaves those there as they are, so a red build told alone is told alone again: no dependency moved. The pre-warm's passing test build keeps the same key (`keeping`, feature 451 T367), so
// a builder's first test build after a handout is told alone.
//
// A LINT PASS IS TOLD THE SAME WAY, BY A KEY OF ITS OWN (feature 451 T355, `lint.rs`): clippy's check units have their own
// fingerprints, which a test build does not freshen, and one pass's are not another's, so each pass keeps a key named by its words
// (`<crate>-lint--all-targets`) and is told alone only by what that pass last built - a checks' lint or the pre-warm's (451 T411).
//
// Each telling writes a `Phase` line, `slot-tell`: its span is the telling's cost (some milliseconds: one `stat` a dependency's
// file), its code 0 where the build was told alone, 1 where not and 2 where it has nothing to compile. A line of code 1 says why in
// `wide` (497 T46): each key that did not stand, a crate or a manifest's line, and how ([`Record::fault`]), three and a count. With no lane (`L7R_BUILD_SLOTS_SMALL=0`, no wide slots)
// nothing is told and no key is kept.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use l7r_base::sha256;

use super::super::{cargo, cargo_current, cargo_small, phase, shown, Ran, World};
use super::{built_from, rel_dir, relative, Kept, WORKSPACE};
use serde_json::{json, Map};

// The keys' directory, under the target directory a build writes.
pub(in crate::rustc) const DIR: &str = "l7r-alone";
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
    // Each crate's files with their content ids, a path the crate's whose directory holds it most nearly.
    files: BTreeMap<String, Vec<(&'a str, &'a str)>>,
    // The crates each names by path, and each one's `Part`, read once.
    edges: RefCell<BTreeMap<PathBuf, Vec<PathBuf>>>,
    own: RefCell<BTreeMap<(PathBuf, bool), Part>>,
}

impl<'a> Tree<'a> {
    fn of(root: &'a Path, kept: &'a Kept) -> Self {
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
            files,
            edges: RefCell::default(),
            own: RefCell::default(),
        }
    }

    // The key and newest time of `files` and what those compile in. A file that is gone is in the key as gone and has no time; one
    // the tree was read with that cannot be asked its time now is newer than any key.
    fn part(&self, files: &[(&'a str, &'a str)]) -> Part {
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
            let _ = writeln!(text, "{path} {id}");
            if !id.is_empty() {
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
        let part = self.part(&compiled(self.root, &dir, files, &self.kept.tests, tests));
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
// each, its features with it; its line naming itself asks nothing of another. The dev-dependencies' where `dev`. A table of its own (`[dependencies.x]`) is its header and its lines.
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

// WHAT A BUILD COMPILES OF A CRATE (499 T45): of `files`, the crate's under `dir`, its manifest and its Rust files - the files those
// compile in are added by `Tree::part` - less those only its own tests compile (`kept.tests`, 464 T65's `test_only`, and its `tests/`,
// `benches/` and `examples/`) but where `tests`. Its notes, guides and data files no rustc reads, and cargo judges a path crate by
// the files rustc read (its dep-info), so their move left it fresh; a crate with a build script (`build.rs`, or a `build =` the
// manifest names) keeps every file, which that script may read. WHY: 38 one-crate builds and checks waited 37 min in 15.92 h, told
// wide because a path dependency's sources moved and compiling their own crate alone (2026-12-20,
// `docs/records/measurements/2026-12-20/497-t51-wide-after/`): b2's build of `lane` at 09:10:54Z, after `lane_dispatch`'s test file
// was mended past a red test at 09:08:55Z, named `lane_batch`, `lane_runner` and `lane_tier`, each built on `lane_dispatch`.
fn compiled<'a>(
    root: &Path,
    dir: &str,
    files: &[(&'a str, &'a str)],
    tests: &BTreeSet<String>,
    with_tests: bool,
) -> Vec<(&'a str, &'a str)> {
    let manifest = format!("{dir}Cargo.toml");
    let scripted = files.iter().any(|(p, _)| *p == format!("{dir}build.rs"))
        || std::fs::read_to_string(root.join(&manifest))
            .unwrap_or_default()
            .lines()
            .any(|l| l.trim_start().starts_with("build ="));
    let test_target = |p: &str| {
        ["tests/", "benches/", "examples/"]
            .iter()
            .any(|t| p.strip_prefix(dir).is_some_and(|r| r.starts_with(t)))
    };
    files
        .iter()
        .filter(|(p, _)| {
            scripted
                || *p == manifest
                || p.ends_with(".rs") && (with_tests || !tests.contains(*p) && !test_target(p))
        })
        .copied()
        .collect()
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
    Part::of(&text, &[&tree.part(&files)])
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
        let began = SystemTime::now();
        let target = world
            .target_override
            .as_ref()
            .map_or_else(|| world.target.clone(), PathBuf::from);
        let name = |m: &Path| format!("{}-{cmd}", shown(world, m).replace('/', "_"));
        let dir = target.join(DIR);
        let at = dir.join(name(manifest));
        let tree = Tree::of(&world.root, kept);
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
    #[cfg(test)]
    pub(in crate::rustc) fn alone(&self) -> bool {
        self.work != Work::More
    }

    // The build, in the lane it was told: no slot where it compiles nothing, the small lane where its crate alone, a wide slot
    // otherwise; its keys written before it starts and kept where it passes.
    pub(in crate::rustc) fn cargo(&self, world: &World, args: &[&str], manifest: &Path) -> Ran {
        self.keeping("new", || {
            let ran = match self.work {
                Work::Nothing => cargo_current(world, args, manifest, &[]),
                Work::Alone => cargo_small(world, args, manifest, &[]),
                Work::More => cargo(world, args, manifest, &[]),
            };
            let passed = ran.code == 0;
            (ran, passed)
        })
    }

    // `cargo` for a lint pass (461 T258), with the words `after` handed on to clippy: no slot where it was told nothing is left to compile (497 T98: each crate's
    // own pass after a joined one), else the small lane. A lint pass is serial whatever it compiles - 1.2 threads mean, 3 at most, 0.30 GiB anonymous for a pass told wide
    // after a `core` edit (461 T249, `docs/records/measurements/2026-11-30/build-slots/runs.txt`) - so a wide slot held for it idled 21 of
    // its 22 cores: 125.7 of 789.0 wide-held minutes in 7 h (461 T259, 979c462f30).
    pub(in crate::rustc) fn lane_with(
        &self,
        world: &World,
        args: &[&str],
        manifest: &Path,
        after: &[&str],
    ) -> Ran {
        self.keeping("new", || {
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
    // (`<key>.<beside>`) before `go` starts and moved into place after, so the key's time is the build's start, and the same time
    // given to each dependency's key. Told nothing, or told nothing is left to compile, it keeps nothing. The checks' own builds
    // and the pre-warm's (`prewarm.rs`, feature 451 T367, T411: so a builder's first test build and lint after a handout are told
    // alone) - each beside the key by its own name, since the pre-warm joins no run lock and a run's build of the same crate can
    // start while its own is in flight.
    pub(in crate::rustc) fn keeping<T>(&self, beside: &str, go: impl FnOnce() -> (T, bool)) -> T {
        let Some(at) = self.at.as_ref().filter(|_| self.work != Work::Nothing) else {
            return go().0;
        };
        let new = PathBuf::from(format!("{}.{beside}", at.display()));
        let _ = std::fs::create_dir_all(at.with_file_name(UNITS));
        let _ = std::fs::write(&new, &self.key);
        let (done, passed) = go();
        if !passed {
            let _ = std::fs::remove_file(&new);
            return done;
        }
        if let Some(when) = modified(&new) {
            for (unit, key) in &self.units {
                let _ = keep_at(unit, beside, key, when);
            }
        }
        let _ = std::fs::rename(&new, at);
        done
    }
}

// `key` at `at` with the time `when`, put there in one rename.
fn keep_at(at: &Path, beside: &str, key: &str, when: SystemTime) -> std::io::Result<()> {
    let new = PathBuf::from(format!("{}.{beside}", at.display()));
    std::fs::write(&new, key)?;
    std::fs::File::options()
        .write(true)
        .open(&new)?
        .set_modified(when)?;
    std::fs::rename(&new, at)
}
