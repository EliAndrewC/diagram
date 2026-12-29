// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
// A TREE GOES BACK TO THE CACHE'S COPY of a library its task no longer changes (S2118). A task's own crates are compiled past the cache
// (`shared.rs`), over the state the compiler keeps, which writes one text in more than one file (S2067). Once the change has landed, that text
// stands in the cache too, in other bytes. Cargo finds the tree's own copy fresh and keeps it, and since a crate's key holds the bytes of
// its libraries, every crate built on it was missed from then on, for each later task in the tree: `karo_os`, compiled by S2083 in b9, cost
// S1698, S2101 and S1765 every library above it, while seven other trees were served the same text (2026-12-27).
//
// So promotion, after its fill, leaves a note of each library that stands in the cache ([`noted`]): its name, cargo's hash of the unit and
// the digest of its text and of all it is built on. As a task's run begins, each library in its tree that was compiled past the cache, is
// none of the task's own now and has a note of its text is taken away ([`given_back`]). Cargo then asks for it, is served, and makes again
// what is built on it, which the cache now has under the same keys.
//
// NO MORE IS COMPILED FOR IT: a library no note tells of is left, since the cache may not have it. Each is given back once: the wrapper
// marks what it asked the cache for ([`ASKED`]), and what was asked for is never taken away, whatever the answer.
//
// ASKED ONCE FOR A TASK AND WHAT IS NOTED ([`TOLD`], S2373): which libraries go rests on the task, whose own stay, on the libraries compiled
// past the cache and on the notes of them. A run that finds all three as the last one left them stops there: it reads no change and no text
// of a crate, which took more than the rest of a run's beginning. NOT SEEN: a task that takes back its change of a crate keeps its own copy
// of that library until the next note of it, or the tree's next task.
// PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
//
// THE NOTES go by the cache's own rule: one last written before the oldest entry of the cache is taken away, since what it tells of may be.
//
// NOT SEEN: a text a crate compiles in from outside itself, and the workspace's manifests. A note then tells of another text, and the
// library is asked for in vain, once. It is never a wrong library, for cargo and the cache each judge it for themselves.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use karo_base::sha256;
use karo_gate_rustc_base::why::SERVED;
use serde_json::json;

use karo_text::layout;

use super::kept::{alone, built_from, sources::holds};
use super::{cover, crates, phase, World};

// The step whose line says how many libraries a run gave back.
pub(super) const STEP: &str = "shared-back";
// The mark in a unit's fingerprint directory that says the cache was asked for it; the wrapper leaves it.
pub(super) const ASKED: &str = "karo-asked";
// What the last asking rested on, in the tree's own git directory.
pub(super) const TOLD: &str = "given-back";

// Whether a file of a crate is one of its tests', which no library holds.
pub(super) fn of_tests(path: &str) -> bool {
    path.contains("/tests/") || path.ends_with("/tests.rs")
}

// Each library of the workspace by its name, with the digest of its files, its tests' apart, and of those of all it is built on.
fn texts(root: &Path) -> BTreeMap<String, String> {
    let all = crates(root, &[]);
    let files: Vec<Vec<(String, String)>> = all
        .iter()
        .map(|m| {
            let mut files = Vec::new();
            read(root, m.parent().unwrap_or(root), "", &mut files);
            files
        })
        .collect();
    let paths: Vec<String> = files.iter().flatten().map(|f| f.0.clone()).collect();
    let held = holds(root, &paths);
    let mut own = BTreeMap::new();
    for (m, files) in all.iter().zip(&files) {
        let line = |(path, at): &(String, String)| {
            let id = held.get(path).map_or("", |h| h.id.as_str());
            format!("{id} {at}\n")
        };
        let text: String = files.iter().map(line).collect();
        own.insert(m, (text, built_from(root, m, &all, false)));
    }
    let whole = |m: &PathBuf| {
        let mut on = BTreeSet::from([m]);
        let mut todo = vec![m];
        while let Some((_, below)) = todo.pop().and_then(|m| own.get(m)) {
            todo.extend(below.iter().filter(|b| on.insert(b)));
        }
        let text: String = on.iter().map(|m| own[*m].0.as_str()).collect();
        sha256::hex(text.as_bytes())[..16].to_owned()
    };
    let named = |m: &PathBuf| Some((cover::package_name(m)?.replace('-', "_"), whole(m)));
    all.iter().filter_map(named).collect()
}

// The files of the crate at `dir`, `at` within it, each by its path from `root` and from the crate; a crate that stands inside it is left out.
fn read(root: &Path, dir: &Path, at: &str, out: &mut Vec<(String, String)>) {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| Some(e.ok()?.path()))
        .collect();
    found.sort();
    for path in found {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let at = format!("{at}/{name}");
        if path.is_dir() {
            if !path.join("Cargo.toml").exists() && name != "target" && name != "tests" {
                read(root, &path, &at, out);
            }
        } else if !of_tests(&at) {
            let from = path.strip_prefix(root).unwrap_or(&path);
            out.push((from.display().to_string(), at));
        }
    }
}

// The library's file `at` as its name and cargo's hash of the unit.
fn unit(at: &Path) -> Option<(&str, &str)> {
    at.file_stem()?
        .to_str()?
        .strip_prefix("lib")?
        .rsplit_once('-')
}

// The name of the note of the library's file `at`, by the `texts` of its tree.
fn note(at: &Path, texts: &BTreeMap<String, String>) -> Option<String> {
    let (name, hash) = unit(at)?;
    Some(format!("{name}-{hash}-{}", texts.get(name)?))
}

// A note in `notes` of each library of promotion's tree at `root` whose file `standing` names, and none left older than `edge`.
pub(super) fn noted<'a>(
    notes: &Path,
    root: &Path,
    standing: impl Iterator<Item = &'a String>,
    edge: SystemTime,
) {
    let _ = std::fs::create_dir_all(notes);
    let texts = texts(root);
    for name in standing.filter_map(|at| note(Path::new(at), &texts)) {
        let _ = std::fs::write(notes.join(name), "\n");
    }
    for old in std::fs::read_dir(notes).into_iter().flatten().flatten() {
        let written = old.metadata().and_then(|m| m.modified());
        if written.is_ok_and(|written| written < edge) {
            let _ = std::fs::remove_file(old.path());
        }
    }
}

// Whether the cache was asked for the library's file `at`: a mark was left since cargo began its unit. None for a file of no unit there.
pub(super) fn asked(at: &Path) -> Option<bool> {
    let time = |at: PathBuf| std::fs::metadata(at).and_then(|m| m.modified()).ok();
    let (name, hash) = unit(at)?;
    let print = at.parent()?.with_file_name(".fingerprint");
    let print = print.join(format!("{name}-{hash}"));
    let begun = time(print.join("invoked.timestamp"))?;
    let marks = [ASKED, SERVED].map(|mark| time(print.join(mark)));
    Some(marks.into_iter().flatten().any(|mark| mark >= begun))
}

// The workspace's libraries of `target`'s test builds that were compiled past the cache.
fn past_the_cache(target: &Path) -> Vec<PathBuf> {
    let libraries = std::fs::read_dir(target.join("debug/deps"));
    let found = libraries.into_iter().flatten().flatten().map(|e| e.path());
    found
        .filter(|at| at.extension().is_some_and(|e| e == "rlib"))
        .filter(|at| asked(at) == Some(false))
        .collect()
}

// The libraries of a task's tree compiled past the cache that are none of the task's `own` crates and that `notes` tell of, taken away, so
// that cargo asks the cache for them: with them the short lane's keys, which say that they stand. `task` names the task as the tree was
// handed to it, none for a tree that is asked at each run.
pub(super) fn given_back(
    world: &World,
    notes: &Path,
    task: Option<&str>,
    own: &dyn Fn() -> String,
) {
    let began = karo_event_log::guards::event_log_hooks::began();
    let mut found = past_the_cache(&world.target);
    // the usual run ends here, or at the next: nothing is read of the crates
    if found.is_empty() {
        return;
    }
    // a library with no note of any text of its unit stays whatever its text is, so neither the change nor a text is read for it
    let mut noted: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for e in std::fs::read_dir(notes).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if let Some((unit, text)) = name.rsplit_once('-') {
            let texts = noted.entry(unit.to_owned()).or_default();
            texts.insert(text.to_owned());
        }
    }
    let of = |at: &PathBuf| unit(at).and_then(|(name, hash)| noted.get(&format!("{name}-{hash}")));
    found.retain(|at| of(at).is_some());
    if found.is_empty() {
        return;
    }
    found.sort();
    let rests: Vec<_> = found.iter().map(|at| (unit(at), of(at))).collect();
    let told = task.map(|task| sha256::hex(format!("{task} {rests:?}").as_bytes()));
    let file = layout::own_git_dir(&world.root).join(TOLD);
    if told.is_some() && std::fs::read_to_string(&file).ok() == told {
        return;
    }
    let gone = taken(world, notes, found, &own());
    if gone > 0 {
        let fields = [("libraries".to_owned(), json!(gone))];
        phase::wrote_with(world, STEP, (began, 0), fields.into_iter().collect());
    }
    // last, so that a run cut short is asked again
    if let Some(told) = told {
        let _ = std::fs::write(file, told);
    }
}

// Those of the libraries `found` that are none of `own` and whose text a note in `notes` tells of, taken away: how many.
fn taken(world: &World, notes: &Path, mut found: Vec<PathBuf>, own: &str) -> usize {
    let own: BTreeSet<String> = own.split(' ').map(|n| n.replace('-', "_")).collect();
    found.retain(|at| unit(at).is_some_and(|(name, _)| !own.contains(name)));
    if found.is_empty() {
        return 0;
    }
    let texts = texts(&world.root);
    found.retain(|at| note(at, &texts).is_some_and(|n| notes.join(n).exists()));
    if found.is_empty() {
        return 0;
    }
    let _ = std::fs::remove_dir_all(world.target.join(alone::DIR));
    for at in &found {
        for made in [at.clone(), at.with_extension("rmeta")] {
            let _ = std::fs::remove_file(made);
        }
    }
    found.len()
}
