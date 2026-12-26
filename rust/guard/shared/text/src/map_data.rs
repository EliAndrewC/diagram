// The map data's folder, `map-data/`: its path, held once here, and the name git knows it by in a revision made before 2026-12-25.
//
// Until then the folder stood at `l7r/diagram/` (feature 503, FR-011). Nothing stands there now, but the history does not move: a
// revision of that time holds each file under the old name, and a pop-up's last check may stand on such a revision for years. So what
// asks git for a file of the folder, or reads a path git told, asks here for the other name.

use std::borrow::Cow;

// The folder, from the tree's top.
pub const DIR: &str = "map-data";
// Where a revision made before the move holds it.
const OLD: &str = "l7r/diagram";

// The path of what the literal names in the folder, a `&'static str`: `map_data_path!("knobs.json")`; with `""`, the folder's own, a `/`
// at its end.
#[macro_export]
macro_rules! map_data_path {
    ($rest:literal) => {
        concat!("map-data/", $rest)
    };
}

// What follows `dir` in `path`: nothing, or a `/` and the rest. None where `path` is not the folder and not under it.
fn within<'a>(path: &'a str, dir: &str) -> Option<&'a str> {
    path.strip_prefix(dir)
        .filter(|rest| rest.is_empty() || rest.starts_with('/'))
}

// `path`'s name on the move's other side; None for a path outside the folder.
#[must_use]
pub fn other(path: &str) -> Option<String> {
    within(path, OLD)
        .map(|rest| format!("{DIR}{rest}"))
        .or_else(|| within(path, DIR).map(|rest| format!("{OLD}{rest}")))
}

// `path` as the code names it, whichever name git told. A name git quotes opens with `"`, which stays.
#[must_use]
pub fn named(path: &str) -> Cow<'_, str> {
    let bare = path.strip_prefix('"').unwrap_or(path);
    let quote = &path[..path.len() - bare.len()];
    within(bare, OLD).map_or(Cow::Borrowed(path), |rest| {
        Cow::Owned(format!("{quote}{DIR}{rest}"))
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
