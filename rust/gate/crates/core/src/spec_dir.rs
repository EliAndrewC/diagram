// A feature's directory and a path under the spec root, asked of the one lookup (498 T03; spec FR-006): the gate's callers name a
// feature by its directory's name or number and read a changed path by its words, never building `specs/<name>` themselves, so both
// layouts - today's and `open/`/`closed/` - are read alike. A feature that stands nowhere is given where today's layout puts it, so a
// caller that tests `is_dir()` or writes there does as it did.

use std::path::{Path, PathBuf};

use l7r_records::features::lookup::{self, At, Unit, Which};

pub use l7r_records::features::lookup::{pathspecs, read, read_in, PathRead};

// The tree feature directory `d` stands in and its spec root, either layout; nothing is read.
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

// The directory of the feature named `name` (its directory's whole name) under `root`, in either layout; where none stands, where
// today's layout puts it.
#[must_use]
pub fn dir(root: &Path, name: &str) -> PathBuf {
    lookup::dir_named(root, name).unwrap_or_else(|| root.join(lookup::old_path(name, "")))
}

// [`dir`]'s path from `root`, `/`-joined: `specs/498-x`, or `specs/open/features/498-x`.
#[must_use]
pub fn rel(root: &Path, name: &str) -> String {
    match lookup::dir_named(root, name) {
        Some(d) => lookup::place_of(&d).1,
        None => lookup::old_path(name, "").trim_end_matches('/').to_owned(),
    }
}

// The file `file` of the feature named `name` under `root`, either layout ([`dir`]): a constant naming one feature's file (312's
// `kept.jsonl`, 328's `audit/`) is its feature's name and the file's.
#[must_use]
pub fn file(root: &Path, name: &str, file: &str) -> PathBuf {
    dir(root, name).join(file)
}

// [`file`]'s path from `root`.
#[must_use]
pub fn file_rel(root: &Path, name: &str, file: &str) -> String {
    format!("{}/{file}", rel(root, name))
}

// The file a path from the root names, written in today's layout (`specs/312-x/kept.jsonl`, a constant's): read by the feature's
// name in it ([`read`]) wherever that feature stands now; any other path joined to `root` as it is.
#[must_use]
pub fn resolve(root: &Path, rel: &str) -> PathBuf {
    root.join(found(root, rel))
}

// [`resolve`]'s path from `root`, `/`-joined.
#[must_use]
pub fn found(root: &Path, rel: &str) -> String {
    match feature_of(rel) {
        Some((name, file)) if !file.is_empty() && lookup::dir_named(root, name).is_some() => {
            file_rel(root, name, file)
        }
        _ => rel.to_owned(),
    }
}

// The path from the root of the feature named `name` (a whole name or a number) as revision `rev` of the repository `tree` holds it;
// today's layout's where the revision holds no one such feature.
#[must_use]
pub fn rel_at(tree: &Path, rev: &str, name: &str) -> String {
    lookup::feature(At::Rev(tree, rev), name).map_or_else(
        |_| lookup::old_path(name, "").trim_end_matches('/').to_owned(),
        |f| f.path,
    )
}

// The one feature directory under `root` whose name is `word` or opens with `word-` (a number, or a whole name), either layout; none
// where none or several do.
#[must_use]
pub fn one(root: &Path, word: &str) -> Option<PathBuf> {
    lookup::feature(At::Tree(root), word)
        .ok()
        .map(|f| root.join(f.path))
}

// Every feature directory whose name opens with `prefix-` or is `prefix`, either layout, in number order.
#[must_use]
pub fn matching(root: &Path, prefix: &str) -> Vec<PathBuf> {
    all(root)
        .into_iter()
        .filter(|d| {
            let n = name(d);
            n == prefix || n.starts_with(&format!("{prefix}-"))
        })
        .collect()
}

// Every feature directory under `root`, either layout, in number order.
#[must_use]
pub fn all(root: &Path) -> Vec<PathBuf> {
    l7r_records::features::feature_dirs(&root_of(root))
}

// Every feature's path from the root as revision `rev` of `tree` holds it; none where it cannot be read.
#[must_use]
pub fn all_at(tree: &Path, rev: &str) -> Vec<String> {
    lookup::features(At::Rev(tree, rev), Which::All)
        .map(|fs| fs.into_iter().map(|f| f.path).collect())
        .unwrap_or_default()
}

// A directory's own name.
#[must_use]
pub fn name(d: &Path) -> String {
    d.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// The feature a path from the root names and the file inside it (`""` for the directory itself), either layout; none for a path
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

// Git's pathspecs for every file of the features numbered `number` (`specs/498-*`), in both layouts: a plain `*` crosses a `/`.
#[must_use]
pub fn pathspecs_of(number: &str) -> [String; 3] {
    ["", "open/features/", "closed/features/"].map(|dir| format!("specs/{dir}{number}-*"))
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
