// The folder of the project's data: its path, which the project's settings name, and the name git knows it by in a revision made before
// the folder moved, where they name one.
//
// The history does not move: a revision of that time holds each file under the old name, and a file's last check may stand on such a
// revision for years. So what asks git for a file of the folder, or reads a path git told, asks here for the other name.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Mutex;

// The folder, from the tree's top; none for a project that names none.
#[must_use]
pub fn dir() -> Option<&'static str> {
    karo_project::here().folder("data")
}

// The path of `rest` in the folder; with `""`, the folder's own, a `/` at its end. In a project with no such folder it opens with `/`, so no
// path from a tree's top is it or lies in it. Each path is kept for as long as the process runs, so ask for fixed ones alone.
#[must_use]
pub fn path(rest: &'static str) -> &'static str {
    static KEPT: Mutex<BTreeMap<(&str, &str), &str>> = Mutex::new(BTreeMap::new());
    let dir = dir().unwrap_or_default();
    let made = || &*format!("{dir}/{rest}").leak();
    let mut kept = KEPT.lock().unwrap();
    kept.entry((dir, rest)).or_insert_with(made)
}

// The folder's name today and before.
type Dirs = (&'static str, &'static str);

fn dirs() -> Option<Dirs> {
    Some((dir()?, karo_project::here().folder("data-before")?))
}

// What follows `dir` in `path`: nothing, or a `/` and the rest. None where `path` is not the folder and not under it.
fn within<'a>(path: &'a str, dir: &str) -> Option<&'a str> {
    path.strip_prefix(dir)
        .filter(|rest| rest.is_empty() || rest.starts_with('/'))
}

fn other_of(path: &str, (now, before): Dirs) -> Option<String> {
    within(path, before)
        .map(|rest| format!("{now}{rest}"))
        .or_else(|| within(path, now).map(|rest| format!("{before}{rest}")))
}

// `path`'s name on the move's other side; None for a path outside the folder.
#[must_use]
pub fn other(path: &str) -> Option<String> {
    other_of(path, dirs()?)
}

fn named_of(path: &str, (now, before): Dirs) -> Option<String> {
    let bare = path.strip_prefix('"').unwrap_or(path);
    let quote = &path[..path.len() - bare.len()];
    within(bare, before).map(|rest| format!("{quote}{now}{rest}"))
}

// `path` as it is named today, whichever name git told. A name git quotes opens with `"`, which stays.
#[must_use]
pub fn named(path: &str) -> Cow<'_, str> {
    dirs()
        .and_then(|dirs| named_of(path, dirs))
        .map_or(Cow::Borrowed(path), Cow::Owned)
}

// Each line of a git listing of paths, as it is named today, and ended by a newline.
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
