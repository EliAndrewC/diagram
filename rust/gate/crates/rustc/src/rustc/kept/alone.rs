// IS THIS TEST BUILD ONE CRATE ALONE (feature 451 T347)? Told before the build starts, so that it takes the small lane and never
// one of the wide build slots (`slot.rs`). Measured 2026-11-26 (`docs/records/measurements/2026-11-26/small-build-memory/results.md`): a
// test build whose dependencies are all fresh compiles the crate's library and its tests and nothing else - two rustc at once,
// 0.19-0.64 GiB anonymous after a body edit, 1.42 GiB at the most - where the builds the slot is for run a dozen.
//
// THE TELLING, two tests, both needed:
//
// 1. THE KEY: the content id of every file of the crates this one builds from by path (and the files those compile in), the
//    workspace's manifests, lockfile and `.cargo/config.toml`, the crate's own `Cargo.toml`, the compiler, the build's words (its
//    features) and the `RUSTFLAGS` it inherits - NOT what its tests read at run time. It is kept in the target directory the build
//    writes (`<target>/l7r-alone/<crate>-<check>`), so a new or wiped one holds none and a cold build is never told small.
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
// Its own key's first line (its manifest, the workspace, the words) must stand still: it is what says its outside crates are built.
//
// A KEY SERVES ONE FAMILY, the crates under one directory of `rust/` (`units/<family>+<crate>-<check>`): a library is one unit for every
// dependent only where its features are one set, which holds within a family (451 T325, `checks`' `guard_deps/feature_sets.rs`) and not
// across them - the guard's crates build the shared ones with `test-env`, `embed` and `mode_a` pull other features of outside crates
// (read from cargo's unit graph, 489 T47's record). An outside crate's features T325 cannot see: `aho-corasick`'s differed between the
// gate's roots until `rust/Cargo.toml` named them, and 8 crates compiled under a telling of one. Such a build takes a lane place and the
// pool's tokens, so a wrong telling costs a place, never a compile past the count; its sign is a `slot-tell` 0 before `compiled` over 1.
//
// NOTHING TO COMPILE (489 T47). The own key's last line is the crate's own sources: where it stands too, cargo compiles nothing and
// the call takes no slot and no token, at -j 1 (`run.rs`'s `cargo_current`) - 115 such builds waited 18 min in the same window.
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
// file), its code 0 where the build was told alone, 1 where not and 2 where it has nothing to compile. With no lane (`L7R_BUILD_SLOTS_SMALL=0`, no wide slots)
// nothing is told and no key is kept.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use l7r_base::sha256;

use super::super::{cargo, cargo_current, cargo_small, phase, shown, Ran, World};
use super::{built_from, rel_dir, relative, Kept, WORKSPACE};

// The keys' directory, under the target directory a build writes.
pub(in crate::rustc) const DIR: &str = "l7r-alone";
// A dependency's keys, under the keys' directory.
const UNITS: &str = "units";
// A telling's `Phase` step.
pub(in crate::rustc) const STEP: &str = "slot-tell";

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

    // Does it stand by `line`, a key kept at `when`?
    fn stands(&self, line: Option<&str>, when: SystemTime) -> bool {
        line == Some(&self.key) && self.newest < when
    }
}

// What a crate's build was told before it started.
pub(in crate::rustc) struct Told {
    // Where its key is kept; none for a build nothing told.
    at: Option<PathBuf>,
    key: String,
    // The keys of the crates it builds from that do not stand: each one's file and text, kept where the build passes.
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
    own: RefCell<BTreeMap<PathBuf, Part>>,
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

    fn own(&self, manifest: &Path) -> Part {
        if let Some(part) = self.own.borrow().get(manifest) {
            return part.clone();
        }
        let files = self.files.get(&rel_dir(manifest, self.root));
        let part = self.part(files.map_or(&[], Vec::as_slice));
        self.own
            .borrow_mut()
            .insert(manifest.to_path_buf(), part.clone());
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
        let parts = |of: &BTreeSet<PathBuf>| of.iter().map(|m| tree.own(m)).collect::<Vec<_>>();
        let path = relative(manifest, &world.root);
        let id = kept.ids.get(&path).map_or("", String::as_str);
        let head = Part::of("head", &[&base, &tree.part(&[(path.as_str(), id)])]);
        let from = tree.closure(manifest, true);
        let deps = parts(&from);
        let deps = Part::of("deps", &deps.iter().collect::<Vec<_>>());
        let own = tree.own(manifest);
        let family = path.split('/').nth(1).unwrap_or_default();
        let units: Vec<(PathBuf, String)> = from
            .iter()
            .map(|m| {
                let mut below = tree.closure(m, false);
                below.insert(m.clone());
                let below = parts(&below);
                let all: Vec<&Part> = std::iter::once(&base).chain(&below).collect();
                (
                    dir.join(UNITS).join(format!("{family}+{}", name(m))),
                    Part::of("unit", &all),
                )
            })
            .filter(|(at, unit)| {
                let kept = std::fs::read_to_string(at).ok();
                !modified(at).is_some_and(|when| unit.stands(kept.as_deref(), when))
            })
            .map(|(at, unit)| (at, unit.key))
            .collect();
        let text = std::fs::read_to_string(&at).unwrap_or_default();
        let mut lines = text.lines();
        let mut line = |part: &Part, when| part.stands(lines.next(), when);
        let work = match modified(&at) {
            Some(when) if line(&head, when) => match (line(&deps, when), line(&own, when)) {
                (true, true) => Work::Nothing,
                (true, false) => Work::Alone,
                _ if units.is_empty() => Work::Alone,
                _ => Work::More,
            },
            _ => Work::More,
        };
        let code = match work {
            Work::Alone => 0,
            Work::More => 1,
            Work::Nothing => 2,
        };
        phase::wrote(world, STEP, &[manifest], began, code);
        Self {
            at: Some(at),
            key: format!("{}\n{}\n{}\n", head.key, deps.key, own.key),
            units,
            work,
        }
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
                Work::Nothing => cargo_current(world, args, manifest),
                Work::Alone => cargo_small(world, args, manifest, &[]),
                Work::More => cargo(world, args, manifest, &[]),
            };
            let passed = ran.code == 0;
            (ran, passed)
        })
    }

    // `cargo` for a lint pass (461 T258), with the words `after` handed on to clippy: the small lane whatever it was told. A lint pass is serial whatever it compiles - 1.2 threads mean, 3 at most, 0.30 GiB anonymous for a pass told wide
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
            let ran = cargo_small(world, args, manifest, after);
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
