// What a builder's change is held to of the baseline, told from the files that bear on it and not from every tooling file. Of the last 250
// changes of the tooling (2026-12-28), 62 touched a file with a new setting, or one that a line carries under its older place, and each
// check of each of them read the settings of all 2,400 files, over half of its work (S2391).
//
// A setting that no line names and a line that no setting stands for are held to each other alone where the one could be the other,
// moved or renamed (`moved`). So the changed files' own are followed from the one to the other until nothing is added. What is left out
// could take no line of these, nor give them one, and is judged as before: by the landing.
// PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{each, in_files, moved, read_here, Key, Setting, MAKEFILE, RUST, SCRIPTS};

// The settings and the lines of `listed` that settle what is owed of `delta`'s files, `own` the settings of them, each in its order in
// the whole reading.
pub(super) fn of(
    root: &Path,
    listed: &[Key],
    delta: &[String],
    own: impl Iterator<Item = Setting>,
) -> (Vec<Setting>, Vec<Key>) {
    let mut read: BTreeMap<String, Vec<Setting>> = BTreeMap::new();
    for s in own {
        read.entry(s.file.clone()).or_default().push(s);
    }
    let by_line: BTreeSet<&Key> = listed.iter().collect();
    let loose = |s: &&Setting| !s.cited && !by_line.contains(&s.key());
    let mut kin: BTreeSet<Key> = (read.values().flatten().filter(loose))
        .map(Setting::key)
        .collect();
    let mut lines: BTreeSet<&Key> = listed.iter().filter(|k| delta.contains(&k.0)).collect();
    let mut texts: Option<Vec<(String, String)>> = None;
    loop {
        let before = (kin.len(), lines.len(), read.len());
        lines.extend(
            listed
                .iter()
                .filter(|line| kin.iter().any(|key| moved(key, line))),
        );
        // whether a line's own setting stands is told by its file
        let homes = lines.iter().map(|k| k.0.clone()).collect();
        add(root, homes, &mut read);
        let keys: BTreeSet<Key> = read.values().flatten().map(Setting::key).collect();
        let spare: Vec<&Key> = (lines.iter().filter(|k| !keys.contains(**k)))
            .copied()
            .collect();
        if !spare.is_empty() {
            let texts = texts.get_or_insert_with(|| tooling(root));
            add(root, naming(texts, &spare), &mut read);
        }
        kin.extend(
            (read.values().flatten().filter(loose))
                .map(Setting::key)
                .filter(|key| spare.iter().any(|line| moved(key, line))),
        );
        if before == (kin.len(), lines.len(), read.len()) {
            break;
        }
    }
    let bears = |s: &Setting| kin.contains(&s.key()) || lines.contains(&s.key());
    let lines = (listed.iter().filter(|k| lines.contains(k)))
        .cloned()
        .collect();
    (read.into_values().flatten().filter(bears).collect(), lines)
}

// The settings of those of `files` that `read` does not hold, put into it.
fn add(root: &Path, files: BTreeSet<String>, read: &mut BTreeMap<String, Vec<Setting>>) {
    let new: Vec<String> = (files.into_iter())
        .filter(|f| read_here(f) && !read.contains_key(f))
        .collect();
    for s in in_files(root, &new) {
        read.entry(s.file.clone()).or_default().push(s);
    }
    // one that holds none is read too
    for file in new {
        read.entry(file).or_default();
    }
}

// Every file whose settings are read, with its text.
fn tooling(root: &Path) -> Vec<(String, String)> {
    let specs = [RUST[0], RUST[1], MAKEFILE, SCRIPTS];
    let mut paths = l7r_base::untracked::with_tracked(root, &specs).unwrap_or_default();
    paths.retain(|p| read_here(p));
    let text = |p: &String| std::fs::read_to_string(root.join(p)).unwrap_or_default();
    let texts = each(&paths, text);
    paths.into_iter().zip(texts).collect()
}

// The files of `texts` that set the name of one of `lines`, past the type or functions it stands in: where one of them went, if it moved.
fn naming(texts: &[(String, String)], lines: &[&Key]) -> BTreeSet<String> {
    let names: BTreeSet<&str> = lines
        .iter()
        .map(|k| k.1.rsplit('.').next().unwrap_or_default())
        .collect();
    let named = |(path, text): &&(String, String)| names.iter().any(|n| sets(path, text, n));
    (texts.iter().filter(named))
        .map(|(path, _)| path.clone())
        .collect()
}

// Whether the text at `path` could set `name`: the whole word, an item's in Rust and else a knob's or a default's. That it merely holds the
// name is no reason to read it: a baseline line is of an `N`, a letter that nine files in ten hold.
fn sets(path: &str, text: &str, name: &str) -> bool {
    let rust = path.ends_with(".rs");
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(name).any(|(at, _)| {
        let (before, after) = (&text[..at], &text[at + name.len()..]);
        if before.ends_with(word) || after.starts_with(word) {
            return false;
        }
        if rust {
            let before = before.trim_end();
            return ["const", "static", "mut"]
                .iter()
                .any(|w| before.ends_with(w));
        }
        after
            .trim_start_matches([' ', '\t'])
            .starts_with([':', '?', '+', '=', '-'])
    })
}

#[cfg(test)]
mod tests;
