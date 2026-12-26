// The map data's folder by both its names. It stands at `l7r/diagram/`, and moves to `map-data/` with a link left at the old path
// (feature 503, FR-027). A file opened by its path is served by the link. Git is not: at the old path it sees one link and nothing
// under it, and a comparison of path text knows one name alone. What asks git, or compares, asks here for the other name.
//
// Until its readers are changed to the new path (503 T108), a file's name in the code is its old one, whatever git calls it: a
// pop-up's unit and its recorded answers are keyed by it.

use std::borrow::Cow;

// The folder's name in the code today, and the link's place after the move.
pub const OLD: &str = "l7r/diagram";
// Where the folder moves to.
pub const NEW: &str = "map-data";

// What follows `dir` in `path`: nothing, or a `/` and the rest. None where `path` is not the folder and not under it.
fn within<'a>(path: &'a str, dir: &str) -> Option<&'a str> {
    path.strip_prefix(dir)
        .filter(|rest| rest.is_empty() || rest.starts_with('/'))
}

// `path`'s name on the folder's other side; None for a path outside the folder.
#[must_use]
pub fn other(path: &str) -> Option<String> {
    within(path, OLD)
        .map(|rest| format!("{NEW}{rest}"))
        .or_else(|| within(path, NEW).map(|rest| format!("{OLD}{rest}")))
}

// `path` as the code names it. A name git quotes opens with `"`, which stays.
#[must_use]
pub fn named(path: &str) -> Cow<'_, str> {
    let bare = path.strip_prefix('"').unwrap_or(path);
    let quote = &path[..path.len() - bare.len()];
    within(bare, NEW).map_or(Cow::Borrowed(path), |rest| {
        Cow::Owned(format!("{quote}{OLD}{rest}"))
    })
}

// Each line of a git listing of paths, as the code names it, and ended by a newline.
#[must_use]
pub fn named_lines(listing: &str) -> String {
    listing
        .lines()
        .fold(String::new(), |out, l| out + &named(l) + "\n")
}

// `specs` and, for each that is the folder or under it, its other name: what git is asked for.
#[must_use]
pub fn both<S: AsRef<str>>(specs: &[S]) -> Vec<String> {
    let mut out: Vec<String> = specs.iter().map(|s| s.as_ref().to_owned()).collect();
    out.extend(specs.iter().filter_map(|s| other(s.as_ref())));
    out
}

#[cfg(test)]
mod tests;
