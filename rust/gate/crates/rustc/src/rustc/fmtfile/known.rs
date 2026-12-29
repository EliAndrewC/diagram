// The texts rustfmt has given back unchanged, kept so that a builder's format starts no rustfmt for one of them again: a tree of 2,380
// changed files had them all formatted anew at each of its checks, about 46 ms of processor time a file.
//
// A kept line is a hash over all that decides rustfmt's answer: the text, the crate's edition, the configuration rustfmt finds from the
// file's directory, and the version it says there. It names no path and no tree, so one file serves every tree. rustup chooses the
// toolchain, by the `rust-toolchain.toml` above a file, so the version is asked of rustfmt itself, once a run for each such file met.
//
// Only a text rustfmt was given and left as it was is kept: it does not promise that its own output stands. What cannot be read or
// written here only has a text formatted again.

use std::collections::{BTreeMap, HashSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use karo_base::sha256;

use super::{rustfmt, World};

// The kept file, under the common git directory.
pub(in crate::rustc) const FILE: &str = "karo-cache/formatted-texts";

// How many lines the file may hold before it is cut: a line is 33 bytes, so 3.3 MB at most. A knob.
// PROCESS: GUESS
pub(in crate::rustc) const MOST: usize = 100_000;
// How many of its newest lines a cut leaves. A knob.
// PROCESS: GUESS
pub(in crate::rustc) const LEFT: usize = 50_000;

// What rustfmt is told by where a file stands, once found.
#[derive(Default)]
struct Places {
    // by the toolchain file that rules there, none where none does: the version rustfmt says, none where it says none
    versions: BTreeMap<Option<PathBuf>, Option<String>>,
    // by directory: the version and the configuration, as one text
    dirs: BTreeMap<PathBuf, Option<String>>,
}

pub(super) struct Known {
    at: PathBuf,
    stood: HashSet<String>,
    places: Mutex<Places>,
    new: Mutex<Vec<String>>,
    met: AtomicUsize,
}

// The nearest file of `names` in `dir` or above it.
fn nearest(dir: &Path, names: [&str; 2]) -> Option<PathBuf> {
    dir.ancestors()
        .flat_map(|d| names.map(|n| d.join(n)))
        .find(|f| f.is_file())
}

// The text of the configuration rustfmt takes for a file of `dir`: the nearest above it, else the home's, else the user's own.
fn configuration(world: &World, dir: &Path) -> String {
    const NAMES: [&str; 2] = [".rustfmt.toml", "rustfmt.toml"];
    let var = |name: &str| (world.root.reader())(name).filter(|v| !v.is_empty());
    let home = var("HOME").map(PathBuf::from);
    let user = var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| home.as_ref().map(|h| h.join(".config")))
        .map(|c| c.join("rustfmt"));
    nearest(dir, NAMES)
        .or_else(|| {
            [home, user]
                .into_iter()
                .flatten()
                .flat_map(|d| NAMES.map(|n| d.join(n)))
                .find(|f| f.is_file())
        })
        .and_then(|f| std::fs::read_to_string(f).ok())
        .unwrap_or_default()
}

impl Known {
    // What the repository of the world's tree keeps; none outside a repository.
    pub(super) fn of(world: &World) -> Option<Self> {
        let at = karo_gate_core::codeid::common_git_dir(&world.root)?.join(FILE);
        let stood = std::fs::read_to_string(&at).unwrap_or_default();
        Some(Self {
            stood: stood.lines().map(str::to_owned).collect(),
            at,
            places: Mutex::default(),
            new: Mutex::default(),
            met: AtomicUsize::new(0),
        })
    }

    // The version and the configuration rustfmt has in `dir`; none where it says no version, and then nothing there is kept. The lock
    // is held while the version is asked, so that files side by side ask it once.
    fn place(&self, world: &World, dir: &Path) -> Option<String> {
        let mut places = self.places.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(found) = places.dirs.get(dir) {
            return found.clone();
        }
        let version = places
            .versions
            .entry(nearest(dir, ["rust-toolchain", "rust-toolchain.toml"]))
            .or_insert_with(|| {
                rustfmt(world, dir, &["--version"], "")
                    .ok()
                    .filter(|said| !said.trim().is_empty())
            })
            .clone();
        let place = version.map(|v| [v, configuration(world, dir)].join("\0"));
        places.dirs.insert(dir.to_path_buf(), place.clone());
        place
    }

    // `text`'s line, as rustfmt would be given it in `dir` with `edition`: half a hash, which is enough to tell texts apart.
    pub(super) fn line(
        &self,
        world: &World,
        dir: &Path,
        edition: &str,
        text: &str,
    ) -> Option<String> {
        let place = self.place(world, dir)?;
        let mut line = sha256::hex([&place, edition, text].join("\0").as_bytes());
        line.truncate(32);
        Some(line)
    }

    // Whether `line` was kept before this run, counted where it was.
    pub(super) fn has(&self, line: &str) -> bool {
        let has = self.stood.contains(line);
        self.met.fetch_add(usize::from(has), Ordering::Relaxed);
        has
    }

    pub(super) fn keep(&self, line: String) {
        self.new
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(line);
    }

    // The run's end: its new lines written, in one write since another tree's run may be at its own end, and the file cut to its newest
    // lines where it has grown past [`MOST`]. How many texts were known.
    pub(super) fn close(self) -> usize {
        let new = self
            .new
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        if !new.is_empty() {
            let _ = std::fs::create_dir_all(self.at.parent().unwrap_or(&self.at));
            let file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.at);
            let _ = file.and_then(|mut f| f.write_all((new.join("\n") + "\n").as_bytes()));
        }
        if self.stood.len() + new.len() > MOST {
            cut(&self.at);
        }
        self.met.into_inner()
    }
}

// The file cut to its last [`LEFT`] lines, by a new file moved into its place, so that no reader meets half of it.
fn cut(at: &Path) {
    let text = std::fs::read_to_string(at).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let from = lines.len().saturating_sub(LEFT);
    let beside = at.with_extension(std::process::id().to_string());
    let _ = std::fs::write(&beside, lines[from..].join("\n") + "\n")
        .and_then(|()| std::fs::rename(&beside, at));
}
