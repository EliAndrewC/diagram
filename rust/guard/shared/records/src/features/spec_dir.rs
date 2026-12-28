// A feature's directory and a path under the spec root, asked of the one lookup (`lookup.rs`), by the guards and the gate alike. The
// callers name a feature by its directory's name or number and read a changed path by its words, never building `specs/<name>`
// themselves, so an open feature and a closed one are read alike. A feature that stands nowhere is given
// the place a new one takes, so a caller that tests `is_dir()` or writes there needs no case of its own.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::lookup::{self, At, Folder, Unit, Which};
use super::tasks;

mod record;
pub use record::record_at;

pub use super::lookup::{pathspecs, read, read_in, PathRead, PATTERN};

// The tree feature directory `d` stands in and its spec root; nothing is read.
#[must_use]
pub fn tree_of(d: &Path) -> (PathBuf, PathBuf) {
    let tree = lookup::place_of(d).0;
    let specs = root_of(&tree);
    (tree, specs)
}

// The spec root under `root`.
#[must_use]
pub fn root_of(root: &Path) -> PathBuf {
    root.join("specs")
}

// The directory of the feature named `name` (its directory's whole name) under `root`, open or closed; where none stands,
// where a new one would be.
#[must_use]
pub fn dir(root: &Path, name: &str) -> PathBuf {
    lookup::dir_named(root, name).unwrap_or_else(|| root.join(nowhere(name)))
}

// The path from the root given to a feature named `name` that stands nowhere: where a new one would be.
fn nowhere(name: &str) -> String {
    format!("{}/{name}", lookup::features_in(Folder::Open))
}

// [`dir`]'s path from `root`, `/`-joined: `specs/498-x`, or `specs/open/features/498-x`.
#[must_use]
pub fn rel(root: &Path, name: &str) -> String {
    match lookup::dir_named(root, name) {
        Some(d) => lookup::place_of(&d).1,
        None => nowhere(name),
    }
}

// The file `file` of the feature named `name` under `root`, open or closed ([`dir`]): code that names one feature's file as a constant
// gives the feature's name and the file's (`312-x`, `kept.jsonl`).
#[must_use]
pub fn file(root: &Path, name: &str, file: &str) -> PathBuf {
    dir(root, name).join(file)
}

// [`file`]'s path from `root`.
#[must_use]
pub fn file_rel(root: &Path, name: &str, file: &str) -> String {
    format!("{}/{file}", rel(root, name))
}

// The file a path from the root names, written as before the move of 2026-12-25 (`specs/312-x/kept.jsonl`, a constant's): read by the feature's
// name in it ([`read`]) wherever that feature stands now, or by its number (`F312/kept.jsonl`); any other path joined to `root` as
// it is.
#[must_use]
pub fn resolve(root: &Path, rel: &str) -> PathBuf {
    root.join(found(root, rel))
}

// Where the file `rel` names stands among the features `homes`, for a reader with many to place: [`found`]'s forms, and the number form of
// one of two features that share a number (`196-x/plan.md`). Any other path, and one of a feature not there or not told apart, is itself.
#[must_use]
pub fn placed(homes: &[lookup::Feature], rel: &str) -> String {
    let (key, file) = match lookup::in_numbered(rel).or_else(|| feature_of(rel)) {
        Some(found) => found,
        None => rel.split_once('/').unwrap_or_default(),
    };
    let mut found = homes.iter().filter(|h| {
        h.name == key
            || h.name
                .split_once('-')
                .is_some_and(|(number, _)| number == key)
    });
    match (found.next(), found.next()) {
        (Some(home), None) if !file.is_empty() => format!("{}/{file}", home.path),
        _ => rel.to_owned(),
    }
}

// Whether `said` names the file at `path`, both from the root: its path, or its number form.
#[must_use]
pub fn names(said: &str, path: &str) -> bool {
    said == path
        || feature_of(path).is_some_and(|(name, file)| {
            let (key, at) = lookup::in_numbered(said)
                .or_else(|| said.split_once('/'))
                .unwrap_or_default();
            at == file && (key == name || name.split('-').next() == Some(key))
        })
}

// [`resolve`]'s path from `root`, `/`-joined.
#[must_use]
pub fn found(root: &Path, rel: &str) -> String {
    if let Some((number, file)) = lookup::in_numbered(rel) {
        return lookup::feature(At::Tree(root), number)
            .map_or_else(|_| rel.to_owned(), |f| format!("{}/{file}", f.path));
    }
    match feature_of(rel) {
        Some((name, file)) if !file.is_empty() && lookup::dir_named(root, name).is_some() => {
            file_rel(root, name, file)
        }
        _ => rel.to_owned(),
    }
}

// The path from the root of the feature named `name` (a whole name or a number) as revision `rev` of the repository `tree` holds it;
// the open folder's where the revision holds no one such feature.
#[must_use]
pub fn rel_at(tree: &Path, rev: &str, name: &str) -> String {
    lookup::feature(At::Rev(tree, rev), name).map_or_else(|_| nowhere(name), |f| f.path)
}

// The one feature directory under `root` whose name is `word` or opens with `word-` (a number, or a whole name), open or closed; none
// where none or several do.
#[must_use]
pub fn one(root: &Path, word: &str) -> Option<PathBuf> {
    lookup::feature(At::Tree(root), word)
        .ok()
        .map(|f| root.join(f.path))
}

// Every feature directory whose name opens with `prefix-` or is `prefix`, open or closed, in number order.
#[must_use]
pub fn matching(root: &Path, prefix: &str) -> Vec<PathBuf> {
    if lookup::is_home(prefix) {
        return vec![dir(root, prefix)];
    }
    all(root)
        .into_iter()
        .filter(|d| {
            let n = name(d);
            n == prefix || n.starts_with(&format!("{prefix}-"))
        })
        .collect()
}

// Every feature directory under `root`, open or closed, in number order.
#[must_use]
pub fn all(root: &Path) -> Vec<PathBuf> {
    super::feature_dirs(&root_of(root))
}

// Every feature's path from the root as revision `rev` of `tree` holds it; none where it cannot be read.
#[must_use]
pub fn all_at(tree: &Path, rev: &str) -> Vec<String> {
    lookup::features(At::Rev(tree, rev), Which::All)
        .map(|fs| fs.into_iter().map(|f| f.path).collect())
        .unwrap_or_default()
}

// Whether the feature directory `d` keeps tasks: its `tasks/`, whose files they are, a `tasks.md`, or the standalone tasks' home, which
// has neither.
#[must_use]
pub fn has_tasks(d: &Path) -> bool {
    lookup::is_home_dir(d) || d.join(tasks::DIR).is_dir() || d.join(tasks::OPEN).is_file()
}

// Whether the feature directory `d` keeps plan sections: in a `plan.md`, or in its tasks' own files, as the standalone tasks' home and a
// feature with no `plan.md` keep them.
// PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read
#[must_use]
pub fn has_plan(d: &Path) -> bool {
    lookup::is_home_dir(d) || d.join("plan.md").is_file() || d.join(tasks::DIR).is_dir()
}

// A directory's own name.
#[must_use]
pub fn name(d: &Path) -> String {
    d.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// The feature a path from the root names and the file inside it (`""` for the directory itself), as it stands now or stood before the move; none for a path
// outside a feature (a standalone task's, the task map, any other).
#[must_use]
pub fn feature_of(path: &str) -> Option<(&str, &str)> {
    let r = read(path)?;
    match r.unit {
        Unit::Feature(name) => Some((name, r.file)),
        Unit::Standalone(_) => None,
    }
}

// [`feature_of`] of a path written from anywhere - absolute, or from a directory above the root ([`read_in`]).
#[must_use]
pub fn feature_in(path: &str) -> Option<(&str, &str)> {
    let r = read_in(path)?;
    match r.unit {
        Unit::Feature(name) => Some((name, r.file)),
        Unit::Standalone(_) => None,
    }
}

// Git's pathspecs for every file of the features numbered `number` (`specs/498-*`), where they stand now and
// where they stood before the move of 2026-12-25, for a reader of a range of commits: a plain `*` crosses a `/`.
#[must_use]
pub fn pathspecs_of(number: &str) -> [String; 3] {
    HOMES.map(|home| format!("specs/{home}{number}-*"))
}

// Where a feature's directory may stand in a RANGE OF COMMITS, from the spec root: in the root itself before the move of 2026-12-25 (498
// T13), in the two folders since. A window of the measures and of the lane's watch reaches over that day.
const HOMES: [&str; 3] = ["", "open/features/", "closed/features/"];

// The folders features stand in, from the root, each ending in `/`: for a listing of a revision, or a walk of a tree.
#[must_use]
pub fn folders() -> [String; 3] {
    HOMES.map(|home| format!("specs/{home}"))
}

// The paths `file` of the feature named `name` may have, the one of before the move first: for a reader of a revision, or of a range of
// commits, that may hold either.
#[must_use]
pub fn places(name: &str, file: &str) -> [String; 3] {
    HOMES.map(|home| format!("specs/{}", held(home, &format!("{name}/{file}"))))
}

// The path from the spec root of `rel` (`<a feature's name>/<file>`) under `home`, one of [`HOMES`]: the standalone tasks' folder stands
// beside `features/`, where a feature stands in it.
fn held(home: &str, rel: &str) -> String {
    let own = rel.split('/').next().is_some_and(lookup::is_home);
    let home = if own {
        home.trim_end_matches("features/")
    } else {
        home
    };
    format!("{home}{rel}")
}

// The files `rels` (`<a feature's name>/<file>`) as `rev` holds them, each under its own words, wherever the revision keeps its
// feature: ONE `git cat-file --batch` ([`tasks::blobs`]), every place asked in it, so no listing is made first.
#[must_use]
pub fn blobs(dir: &Path, rev: &str, rels: &[impl AsRef<str>]) -> HashMap<String, Option<String>> {
    let asked: Vec<[String; 3]> = rels
        .iter()
        .map(|r| HOMES.map(|home| held(home, r.as_ref())))
        .collect();
    let mut held = tasks::blobs(dir, rev, "specs", &asked.concat());
    let there = |p: &&String| held.get(*p).is_some_and(Option::is_some);
    let from: Vec<String> = asked
        .iter()
        .map(|places| places.iter().find(there).unwrap_or(&places[0]).clone())
        .collect();
    let texts = handed(&mut held, &from);
    let names = rels.iter().map(|r| r.as_ref().to_owned());
    names.zip(texts).collect()
}

// The files of the feature directory `home` (from the root) as `rev` holds it, those `wanted` takes by their path in it: one listing and
// `tasks::blobs`' reading, whatever their count. A feature of 800 archive parts read a file a process was 800 processes, minutes of them
// on a loaded machine.
#[must_use]
pub fn texts_at(
    tree: &Path,
    rev: &str,
    home: &str,
    wanted: &dyn Fn(&str) -> bool,
) -> HashMap<String, String> {
    let under = format!("{home}/");
    let listed = At::Rev(tree, rev).under(std::slice::from_ref(&under));
    let listed = listed.unwrap_or_default();
    let root = format!("{}/", lookup::SPECS);
    let rels: Vec<&str> = listed
        .iter()
        .filter(|p| p.strip_prefix(&under).is_some_and(wanted))
        .filter_map(|p| p.strip_prefix(&root))
        .collect();
    let own = under.strip_prefix(&root).unwrap_or(&under);
    let read = tasks::blobs(tree, rev, lookup::SPECS, &rels).into_iter();
    read.filter_map(|(p, text)| Some((p.strip_prefix(own)?.to_owned(), text?)))
        .collect()
}

// The texts of `read` that `names` name, in order, each handed on at the last asking of its name and copied at an earlier one: a ranking
// asks every feature's files, 67 MB (2026-12-24), and each reader's copy stood beside the one it was made from.
pub fn handed<S: std::hash::BuildHasher>(
    read: &mut HashMap<String, Option<String>, S>,
    names: &[impl AsRef<str>],
) -> Vec<Option<String>> {
    let last: HashMap<&str, usize> = names.iter().map(AsRef::as_ref).zip(0..).collect();
    let one = |(n, name): (usize, &str)| {
        if last[name] == n {
            read.remove(name).flatten()
        } else {
            read.get(name).cloned().flatten()
        }
    };
    names
        .iter()
        .map(AsRef::as_ref)
        .enumerate()
        .map(one)
        .collect()
}

// `path` - from the root or from anywhere above it, its parts names or globs - as it was worded before the move of 2026-12-25, for a rule that matches a
// path's parts: `specs/open/features/<name>/..` as `specs/<name>/..`, and a folder of features itself (`specs/closed`,
// `specs/open/features`) as `specs`; any other path as it is.
#[must_use]
pub fn as_today(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    let moved = parts
        .windows(2)
        .position(|w| w[0] == "specs" && matches!(w[1], "open" | "closed"));
    let Some(at) = moved else {
        return path.to_owned();
    };
    match parts[at + 2..] {
        [] | ["" | "features"] => parts[..=at].join("/"),
        ["features", ..] => [&parts[..=at], &parts[at + 3..]].concat().join("/"),
        _ => path.to_owned(),
    }
}

// Whether `path` from the root stands under the spec root.
#[must_use]
pub fn under(path: &str) -> bool {
    path.strip_prefix("./")
        .unwrap_or(path)
        .starts_with("specs/")
}

#[cfg(test)]
mod tests;
