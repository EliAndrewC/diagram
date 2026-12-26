// WHAT A LINT FIX WROTE, SO THAT IT ALONE IS PUT BACK: a fix that breaks a crate's build is undone (`fix.rs`, `joined.rs`), and the
// tree it runs in can be a builder's, who edits the crate meanwhile. A fix waits for a build slot before each pass and before its
// strict lint, then compiles, so files read once at its start and put back at its end would take the builder's edits with clippy's. So
// each write of the call is noted with what it found and what it left, and [`Wrote::back`] undoes a file only while it still holds what
// the call left there.
//
// A FIX PASS TAKES TIME, so what moved while it ran is not all its own. Cargo says `Fixed <file> (<n> fixes)` of each file it rewrote,
// which `--quiet` keeps back, so a fix pass runs without that word ([`loud`]) and a file it does not name is taken as the builder's.
// Left out: an edit to the very file clippy fixes, inside that one pass, cannot be told from the fix and goes with it. A pass killed
// before it could name its file leaves that fix standing, which the next lint names, rather than risk an edit.
//
// WHAT IS LEFT IS NAMED: a file not put back, because it moved under the call, is named in the call's words ([`Wrote::back`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::super::Ran;

// A crate's Rust sources with their bytes.
pub(in crate::rustc) type Files = BTreeMap<PathBuf, Vec<u8>>;

// The Rust sources of the crate at `dir` with their bytes: no `target`, no dot directory and no crate nested in it (`rust/gate` holds
// its family's `crates/`), whose files are its own.
pub(in crate::rustc) fn sources(dir: &Path) -> Files {
    let mut out = Files::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, name) = (e.path(), e.file_name());
        let skip = name == "target"
            || name.to_string_lossy().starts_with('.')
            || path.join("Cargo.toml").is_file();
        if path.is_dir() && !skip {
            out.extend(sources(&path));
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.extend(std::fs::read(&path).ok().map(|b| (path, b)));
        }
    }
    out
}

// A lint pass's words as a fix pass runs them, so that cargo names the files it fixes.
pub(super) fn loud(words: &[&'static str]) -> Vec<&'static str> {
    let kept = words.iter().filter(|w| **w != "--quiet");
    kept.copied().collect()
}

// The files a fix pass says it fixed, each by the path cargo gives it, from the crate's workspace.
fn named(ran: &Ran) -> Vec<&str> {
    let fixed = |l: &'_ str| l.trim_start().starts_with("Fixed ");
    let lines = ran.stderr.lines().filter(|l| fixed(l));
    lines
        .filter_map(|l| l.trim_start()["Fixed ".len()..].rsplit_once(" ("))
        .map(|(file, _)| file)
        .collect()
}

// What the call wrote in a crate.
#[derive(Default)]
pub(in crate::rustc) struct Wrote {
    // each file, with what the call found there and what it left
    files: BTreeMap<PathBuf, (Vec<u8>, Vec<u8>)>,
    // the files that moved during a fix pass and that cargo did not name
    beside: BTreeSet<PathBuf>,
}

impl Wrote {
    // A fix pass over the crate at `at`, which held `before` as the pass began: the files it names are its own.
    pub(in crate::rustc) fn pass(&mut self, before: &Files, at: &Path, ran: &Ran) {
        let named = named(ran);
        let (own, others): (Files, Files) = sources(at)
            .into_iter()
            .partition(|(path, _)| named.iter().any(|n| path.ends_with(n)));
        let moved = others
            .into_iter()
            .filter(|(path, now)| before.get(path) != Some(now));
        self.beside.extend(moved.map(|(path, _)| path));
        self.note(before, own);
    }

    // A rewrite of the crate at `at` that took no time to speak of, a format or the call's own: every file that moved is its own.
    pub(in crate::rustc) fn rewrite(&mut self, before: &Files, at: &Path) {
        self.note(before, sources(at));
    }

    // Each file of `now` that `before` held otherwise. A file the call wrote before and nobody moved since keeps what was first found
    // there; one edited in between is found again as that edit left it.
    fn note(&mut self, before: &Files, now: Files) {
        for (path, left) in now {
            let Some(found) = before.get(&path).filter(|f| **f != left) else {
                continue;
            };
            let first = match self.files.remove(&path) {
                Some((first, was)) if was == *found => first,
                _ => found.clone(),
            };
            self.files.insert(path, (first, left));
        }
    }

    // Each file that still holds what the call left there put back as the call found it. Returns how many, and the words naming the files
    // that moved under the call and so stand as they are, each by its path from `root`, empty where there are none.
    pub(in crate::rustc) fn back(&self, root: &Path) -> (usize, String) {
        let (mut count, mut left) = (0, self.beside.clone());
        for (path, (first, wrote)) in &self.files {
            let now = std::fs::read(path).unwrap_or_default();
            if now != *wrote {
                left.insert(path.clone());
            } else if first != wrote && std::fs::write(path, first).is_ok() {
                count += 1;
            }
        }
        let names: Vec<String> = left
            .iter()
            .map(|p| p.strip_prefix(root).unwrap_or(p).display().to_string())
            .collect();
        let words = match names.is_empty() {
            true => String::new(),
            false => format!("left as edited meanwhile: {}", names.join(", ")),
        };
        (count, words)
    }
}
