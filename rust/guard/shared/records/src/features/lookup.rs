// THE ONE LOOKUP: a feature or a task found by its number wherever it stands, so no reader builds a path under the spec root. It
// reads both layouts at once, since a tree may hold one half moved:
//
// - the flat layout: every feature a directory of the spec root, its tasks lines of `tasks.md`, of its rolled-over parts and of the
//   archive;
// - the new layout: `open/` and `closed/`, each with `features/` and `standalone-tasks/`, a task one file - `S123.md`, or
//   `F498.T06.md` in its feature's `tasks/` or `tasks/closed/`.
//
// It answers from a working tree or from a revision ([`At`]). What is found twice or nowhere is an error that says so ([`Missed`]),
// never a first match taken: two features share the number 196, and a half-moved feature stands in two places.
//
// The calls: [`feature`], [`features`], [`file`], [`task`], [`read`] (a path's own words, no disk read), [`pathspecs`], [`home`].
// The shell asks `l7r-gate find`. [`word`] lists the forms a reference takes.
// PROCESS: FEATURE_NAMED_BY_NUMBER.one_lookup

use std::fmt;
use std::path::{Path, PathBuf};

pub use l7r_base::py_text::is_standalone;

use super::{py_name, py_parent};

mod at;
mod task;
mod words;

pub use task::{task, Place, Task};
pub use words::{
    in_numbered, is_feature_id, is_task_id, read, read_in, same_number, task_file, word, PathRead,
    Unit, Word,
};

// The spec root, from the repository's.
pub(super) const SPECS: &str = "specs";
// The two kinds of folder under `open/` and `closed/`.
const FEATURES: &str = "features";
const STANDALONE: &str = "standalone-tasks";
// THE STANDALONE TASKS' HOME, AS A FEATURE: the tools that work a task take it by its feature and its id, so the folder of the open
// standalone tasks answers as one named `standalone-tasks`, whose key is this word where another feature's is its number, and whose
// tasks are `S<n>`. No listing of the features holds it, since it has no spec and is never closed.
// PROCESS: TASK_IS_ITS_OWN_FILE.standalone_task
const HOME: &str = l7r_base::names::STANDALONE;

// Where a question is asked: a working tree by its root, or a revision of the repository a directory stands in.
#[derive(Debug, Clone, Copy)]
pub enum At<'a> {
    Tree(&'a Path),
    Rev(&'a Path, &'a str),
}

// The folder a feature or a task stands in, in the new layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folder {
    Open,
    Closed,
}

impl Folder {
    const ALL: [Self; 2] = [Self::Open, Self::Closed];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
        }
    }
}

// A feature's directory: its name (`498-standalone-tasks`), its path from the repository's root, and its folder, none in the flat
// layout, where the state rule alone says whether it is closed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feature {
    pub name: String,
    pub path: String,
    pub folder: Option<Folder>,
}

impl Feature {
    // As a message names it where its number is not enough: its name, and its folder where it has one.
    fn said(&self) -> String {
        match self.folder {
            Some(f) => format!("{} ({})", self.name, f.name()),
            None => self.name.clone(),
        }
    }
}

// Why a lookup gives no one answer: `Display` is the sentence a caller prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Missed<T> {
    // The reference is in no form [`word`] reads, or names the other kind of thing.
    NotOne(String),
    Nowhere(String),
    // Every match, and the sentence naming each.
    Many(Vec<T>, String),
    // The revision could not be read, so nothing is known.
    Unread(String),
}

impl<T> Missed<T> {
    // The same miss for a caller that looks for something else, its matches turned by `turn`.
    fn turned<U>(self, turn: impl FnOnce(Vec<T>) -> Vec<U>) -> Missed<U> {
        match self {
            Self::NotOne(why) => Missed::NotOne(why),
            Self::Nowhere(why) => Missed::Nowhere(why),
            Self::Many(all, why) => Missed::Many(turn(all), why),
            Self::Unread(why) => Missed::Unread(why),
        }
    }
}

impl<T> fmt::Display for Missed<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotOne(why) | Self::Nowhere(why) | Self::Many(_, why) | Self::Unread(why) => {
                f.write_str(why)
            }
        }
    }
}

// The one of `found`, else why not: `what` is the thing asked for in its number form, `said` a match's own name.
fn one<T>(
    mut found: Vec<T>,
    at: At,
    what: &str,
    said: impl Fn(&T) -> String,
) -> Result<T, Missed<T>> {
    match found.len() {
        0 => Err(Missed::Nowhere(format!("no {what} {at}"))),
        1 => Ok(found.remove(0)),
        n => {
            let times = if n == 2 {
                "twice".to_owned()
            } else {
                format!("{n} times")
            };
            let each: Vec<String> = found.iter().map(said).collect();
            let why = format!("{what} is found {times} {at}: {}", each.join(", "));
            Err(Missed::Many(found, why))
        }
    }
}

// The features of `listed` that `key` names - a directory name, or a number, its leading zeros dropped. A whole name is matched first,
// so it tells two features of one number apart; a name that stands nowhere is read by its number.
pub(super) fn named<'f>(listed: &'f [Feature], key: &str) -> Vec<&'f Feature> {
    let whole: Vec<&Feature> = listed.iter().filter(|f| f.name == key).collect();
    if whole.is_empty() {
        listed
            .iter()
            .filter(|f| same_number(&f.name, key))
            .collect()
    } else {
        whole
    }
}

// Whether `name`, a feature's key or its directory's name, is the standalone tasks' home's ([`HOME`]).
#[must_use]
pub fn is_home(name: &str) -> bool {
    name == HOME || name == STANDALONE
}

// The standalone tasks' home as a feature ([`HOME`]). It stands whether or not its folder does: git keeps no empty one.
pub(super) fn standalone_home() -> Feature {
    Feature {
        name: STANDALONE.to_owned(),
        path: format!("{SPECS}/{}/{STANDALONE}", Folder::Open.name()),
        folder: Some(Folder::Open),
    }
}

// Whether the directory `d` is that home.
#[must_use]
pub fn is_home_dir(d: &Path) -> bool {
    d.ends_with(standalone_home().path)
}

// The directory whose started tasks a push of the changed `path` asks after: its feature's, or the standalone tasks' home for one of
// their files, open or closed, and for a file beside them. None for any other path, and for a feature's directory named alone.
#[must_use]
pub fn holder_of(path: &str) -> Option<String> {
    let home = standalone_home().path;
    if let Some(r) = read(path) {
        return match r.unit {
            Unit::Feature(_) => (!r.file.is_empty()).then(|| r.home.to_owned()),
            Unit::Standalone(_) => Some(home),
        };
    }
    path.strip_prefix(&home)
        .is_some_and(|rest| rest.starts_with('/'))
        .then_some(home)
}

// The feature `reference` names ([`word`]'s forms; of a task's, its feature), or the standalone tasks' home ([`HOME`]).
//
// # Errors
// [`Missed`]: no reference, found nowhere, found twice or more, or the revision unreadable.
pub fn feature(at: At, reference: &str) -> Result<Feature, Missed<Feature>> {
    if is_home(reference) {
        return Ok(standalone_home());
    }
    let key = match word(reference) {
        Some(Word::Feature { key, .. } | Word::Task { feature: key, .. }) => key,
        Some(Word::Standalone(id)) => {
            let why = format!("{id} is a standalone task, of no feature");
            return Err(Missed::NotOne(why));
        }
        None => return Err(Missed::NotOne(no_word(reference))),
    };
    let listed = at.listed().map_err(Missed::Unread)?;
    let found = named(&listed, &key).into_iter().cloned().collect();
    one(found, at, &format!("feature {key}"), Feature::said)
}

// What is said of text in none of [`word`]'s forms.
fn no_word(reference: &str) -> String {
    format!("`{reference}` names no feature or task: 498, F498, its directory's name, F498.T06, 498 T06, S123, F498/spec.md or a path to one")
}

// Which features [`features`] gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Open,
    Closed,
    All,
}

// The features, in number order. Open or closed is the folder's word where a feature has one; in the flat layout it is the state
// rule's (`features::state`), which a revision answers by the Status line and the ticks alone: a feature whose one open box is the
// GM's is read there as open, since its close check reads a working tree.
//
// # Errors
// The revision, or a file the state rule reads, that cannot be read.
pub fn features(at: At, which: Which) -> Result<Vec<Feature>, String> {
    let listed = at.listed()?;
    if which == Which::All {
        return Ok(listed);
    }
    let flat: Vec<&Feature> = listed.iter().filter(|f| f.folder.is_none()).collect();
    let closed = at.closed(&flat)?;
    let is_closed = |f: &Feature| match f.folder {
        Some(folder) => folder == Folder::Closed,
        None => closed.contains(&f.path),
    };
    Ok(listed
        .iter()
        .filter(|f| is_closed(f) == (which == Which::Closed))
        .cloned()
        .collect())
}

// The path from the root of the file `name` inside the feature `reference` names; with no `name`, of the file the reference itself
// names (an old path's), or the feature's directory where it names none.
//
// # Errors
// [`feature`]'s, or a feature that holds no such file.
pub fn file(at: At, reference: &str, name: &str) -> Result<String, Missed<String>> {
    let paths = |all: Vec<Feature>| all.into_iter().map(|f| f.path).collect();
    let found = feature(at, reference).map_err(|m| m.turned(paths))?;
    let own = match word(reference) {
        Some(Word::Feature { file, .. }) => file,
        _ => String::new(),
    };
    let name = if name.is_empty() { &own } else { name };
    if name.is_empty() {
        return Ok(found.path);
    }
    let path = format!("{}/{name}", found.path);
    if at.holds(&path).map_err(Missed::Unread)? {
        Ok(path)
    } else {
        let why = format!("feature {} has no {name} {at}", found.name);
        Err(Missed::Nowhere(why))
    }
}

// The path from the root of whatever `reference` names: a task's file (the one its line stands in, where it is a line), a feature's
// directory, or the file inside a feature that a path names. What `l7r-gate find` prints.
//
// # Errors
// [`task`]'s or [`file`]'s.
pub fn path(at: At, reference: &str) -> Result<String, Missed<String>> {
    match word(reference) {
        Some(Word::Task { .. } | Word::Standalone(_)) => {
            let paths = |all: Vec<Task>| all.into_iter().map(|t| t.path).collect();
            let found = task(at, reference).map_err(|m| m.turned(paths))?;
            Ok(found.path)
        }
        _ => file(at, reference, ""),
    }
}

// Git's pathspecs for the file `name` (`tasks.md`, `plan/*.md`) of every feature, in both layouts. `:(glob)`: a plain `*` crosses a `/`,
// so it would also take a file of that name deeper in a feature.
#[must_use]
pub fn pathspecs(name: &str) -> [String; 3] {
    ["*", "open/features/*", "closed/features/*"].map(|dir| format!(":(glob){SPECS}/{dir}/{name}"))
}

// The regular expression of where a feature's directory stands, up to its name, in both layouts: for a caller that looks for a feature's
// path in a text, its own words before and after it.
pub const PATTERN: &str = r"specs/(?:(?:open|closed)/features/)?";

// What a new file or directory is written for.
#[derive(Debug, Clone, Copy)]
pub enum Kind<'a> {
    Feature,
    Standalone,
    Task(&'a Feature),
}

// The folder the features of `state` stand in, in the new layout, from the root.
pub(super) fn features_in(state: Folder) -> String {
    format!("{SPECS}/{}/{FEATURES}", state.name())
}

// Whether the features stand in the new layout: as soon as one does.
//
// # Errors
// The revision that cannot be read.
pub fn is_laid(at: At) -> Result<bool, String> {
    Ok(at.listed()?.iter().any(|f| f.folder.is_some()))
}

// Whether `path`, from the root, is an open feature's of the new layout, or in one.
#[must_use]
pub fn in_open_feature(path: &str) -> bool {
    path.strip_prefix(&features_in(Folder::Open))
        .is_some_and(|rest| rest.starts_with('/'))
}

// The directory, from the root, a new feature or task is written in. A feature goes where the tree keeps its features: the new
// layout as soon as one stands there. A standalone task has one place in either layout, since the flat one has none for it.
//
// # Errors
// The revision that cannot be read.
pub fn home(at: At, kind: Kind) -> Result<String, String> {
    let open = Folder::Open.name();
    Ok(match kind {
        Kind::Feature if is_laid(at)? => features_in(Folder::Open),
        Kind::Feature => SPECS.to_owned(),
        Kind::Standalone => format!("{SPECS}/{open}/{STANDALONE}"),
        Kind::Task(f) => format!("{}/{}", f.path, super::archive::tasks_parts::DIR),
    })
}

// The directory of the feature whose directory's name is `name`, in either layout under `root`; none where none stands: three looks
// at most, for a caller that holds the name and asks often. Found in two places, the flat layout answers.
#[must_use]
pub fn dir_named(root: &Path, name: &str) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    if is_home(name) {
        return Some(root.join(standalone_home().path));
    }
    let specs = root.join(SPECS);
    let moved = Folder::ALL.map(|f| specs.join(f.name()).join(FEATURES).join(name));
    std::iter::once(specs.join(name))
        .chain(moved)
        .find(|d| d.is_dir())
}

// The feature directory a kept path names (`.tooling/feature.json`'s, an exported `L7R_FEATURE_DIRECTORY`): itself where it stands,
// else where its feature stands now; as written where neither does.
#[must_use]
pub fn dir_at(root: &Path, kept: &str) -> PathBuf {
    let as_written = root.join(kept);
    if as_written.is_dir() {
        return as_written;
    }
    match feature(At::Tree(root), kept) {
        Ok(f) => root.join(f.path),
        Err(_) => as_written,
    }
}

// The root of the tree feature directory `d` stands in, and `d`'s path from it, in either layout; nothing is read.
#[must_use]
pub fn place_of(d: &Path) -> (PathBuf, String) {
    let parent = py_parent(d);
    let over = py_parent(&parent);
    let folder = py_name(&over);
    let (specs, within) = if is_home_dir(d) {
        (over, format!("{}/", Folder::Open.name()))
    } else if py_name(&parent) == FEATURES && Folder::ALL.iter().any(|f| f.name() == folder) {
        (py_parent(&over), format!("{folder}/{FEATURES}/"))
    } else {
        (parent, String::new())
    };
    let rel = format!("{}/{within}{}", py_name(&specs), py_name(d));
    (py_parent(&specs), rel)
}

// The feature directories under the spec root `specs`, whatever its own name, in number order.
pub(super) fn dirs(specs: &Path) -> Vec<PathBuf> {
    at::tree_features(specs)
        .iter()
        .map(|f| specs.join(&f.path[SPECS.len() + 1..]))
        .collect()
}

#[cfg(test)]
mod tests;
