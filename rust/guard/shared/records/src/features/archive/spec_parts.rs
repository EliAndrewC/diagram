// A feature's spec with its parts: a `spec.md` past the md-size bar keeps its sections in `spec/<nn>-<name>.md` beside it, each linked from
// `spec.md` (three open features on 2026-12-25). The parts were written by hand, with no end mark to put them back at (`plan_parts` has
// one), so a reader takes the files one by one, or [`full_with`], the parts laid after `spec.md`. An id may stand in both, a line of its
// own in `spec.md` and its whole text in the part, so a reader of one id looks in every file.

use std::path::{Path, PathBuf};

pub const SPEC: &str = "spec.md";
const DIR: &str = "spec";

// `spec.md` of feature directory `d`, then each part by its name's order; no part where there is no `spec/`. `spec.md` is named whether
// or not it is there, as the caller's read says.
#[must_use]
pub fn files(d: &Path) -> Vec<PathBuf> {
    let mut parts: Vec<PathBuf> = std::fs::read_dir(d.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    parts.sort();
    parts.insert(0, d.join(SPEC));
    parts
}

// Is `rel`, a path relative to its feature's directory, one of [`files`]?
#[must_use]
pub fn is_file(rel: &str) -> bool {
    let part = rel.strip_prefix(DIR).and_then(|r| r.strip_prefix('/'));
    rel == SPEC || part.is_some_and(|p| p.ends_with(".md") && !p.contains('/'))
}

// The whole spec of `d`, each file read by `read` and a blank line between two.
#[must_use]
pub fn full_with(d: &Path, read: &dyn Fn(&Path) -> String) -> String {
    let texts: Vec<String> = files(d).iter().map(|f| read(f)).collect();
    texts.join("\n")
}

#[cfg(test)]
mod tests;
