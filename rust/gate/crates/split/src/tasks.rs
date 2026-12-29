// Which side a task is on. Its own file's path often tells nothing: a standalone task's says that it is a task and no more, and so does
// one in a feature whose folder no pattern places. Such a file, open or closed, takes the side of the work:
//
// - of most of the files its header names, in its title and its `touches`;
// - naming none, of its kind's second half, `tooling` or `map`.
//
// The files come first, since a tool of the research record is `tooling` by its kind and the map project's by its files. An even split, or
// neither, leaves the task unplaced. A file the lists place keeps that side, and the task with it, so the two never disagree.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_os::change_kind;
use karo_records::features::lookup::{features, At, Which};
use karo_records::features::task_file::{listed, Listed, TaskFile};

use crate::sides::{Lists, Side};

// Every task file that no list places is placed in `lists` by what its header says; back come the paths of the open tasks' files. Only
// files among `tracked` are read, as in the count of files.
//
// # Errors
// The spec folders of `root` could not be read.
pub fn place(lists: &mut Lists, root: &Path, tracked: &[String]) -> Result<Vec<String>, String> {
    let at = At::Tree(root);
    let mut files = listed(at, None)?;
    for home in features(at, Which::All)? {
        files.extend(listed(at, Some(&home))?);
    }
    let known: BTreeSet<&str> = tracked.iter().map(String::as_str).collect();
    files.retain(|f| known.contains(f.path.as_str()));
    let names = Names::of(tracked, lists);
    let found: Vec<(String, Side)> = files
        .iter()
        .filter(|f| lists.side(&f.path).is_none())
        .filter_map(|f| Some((f.path.clone(), names.side_of(f.task.as_ref().ok()?)?)))
        .collect();
    for (path, side) in found {
        lists.place(path, side);
    }
    Ok(files.into_iter().filter(is_open).map(|f| f.path).collect())
}

// A malformed file among the open ones is an open task all the same: it is counted, on no side but what a list gives its file.
fn is_open(file: &Listed) -> bool {
    file.open && !file.task.as_ref().is_ok_and(TaskFile::finished)
}

// Each tracked file that has a side, found by any folder's or file's name in its path.
struct Names<'t> {
    by_part: BTreeMap<&'t str, Vec<(&'t str, Side)>>,
}

impl<'t> Names<'t> {
    fn of(tracked: &'t [String], lists: &Lists) -> Self {
        let mut by_part: BTreeMap<&str, Vec<(&str, Side)>> = BTreeMap::new();
        for path in tracked {
            let Some(side) = lists.side(path) else {
                continue;
            };
            for part in path.split('/').collect::<BTreeSet<_>>() {
                by_part.entry(part).or_default().push((path, side));
            }
        }
        Self { by_part }
    }

    fn side_of(&self, task: &TaskFile) -> Option<Side> {
        // the title is prose with paths in it, `touches` paths alone, a bare folder such as `rust` too
        let named = task.touches.iter().map(|p| p.trim_end_matches('/'));
        let titled = task.title.split(parts_words).filter_map(as_path);
        let words: BTreeSet<&str> = named.chain(titled).collect();
        // a folder named beside a file in it says nothing more than the file
        let narrow = words.iter().filter(|w| {
            let within = format!("{w}/");
            !words.iter().any(|other| other.starts_with(&within))
        });
        let votes: Vec<Side> = narrow.filter_map(|w| self.named(w)).collect();
        if votes.is_empty() {
            return by_kind(task);
        }
        most(&votes)
    }

    // The side of the file or folder that a task calls `name`: of most of its files where the name is its path from the root, else of
    // every file whose path holds it, if they are all on one side; `tests.rs` alone tells nothing.
    fn named(&self, name: &str) -> Option<Side> {
        let holding = self.by_part.get(name.rsplit('/').next()?)?;
        let inner = format!("/{name}/");
        let whole = |path: &str| format!("/{path}/");
        let from_root = holding.iter().filter(|f| whole(f.0).starts_with(&inner));
        let sides: Vec<Side> = from_root.map(|f| f.1).collect();
        if !sides.is_empty() {
            return most(&sides);
        }
        let anywhere = holding.iter().filter(|f| whole(f.0).contains(&inner));
        let mut sides = anywhere.map(|f| f.1);
        let first = sides.next()?;
        sides.all(|s| s == first).then_some(first)
    }
}

// What stands between a header's words, a line number's colon and a tag's `#` among it.
fn parts_words(c: char) -> bool {
    c.is_whitespace() || "`'\"()[]{},;:#=".contains(c)
}

// `word` where it can be a path or a process decision's name, and no word of the sentence.
fn as_path(word: &str) -> Option<&str> {
    let word = word.trim_end_matches(['.', '/']);
    let decision = word.contains('_') && !word.contains(|c: char| c.is_ascii_lowercase());
    (decision || word.contains(['/', '.'])).then_some(word)
}

// The side more of `votes` are for than for any other.
fn most(votes: &[Side]) -> Option<Side> {
    let of = |side: Side| votes.iter().filter(|v| **v == side).count();
    let ahead = |side: &Side| Side::ALL.iter().all(|s| s == side || of(*s) < of(*side));
    Side::ALL.iter().copied().find(ahead)
}

// The side of the second half of the task's kind, from its header or, in a task moved out of a list, from its title.
fn by_kind(task: &TaskFile) -> Option<Side> {
    let kind = task.other("kind").map(change_kind::parse);
    let tag = kind.or_else(|| change_kind::of(&task.title))?.ok()?;
    Some(if tag.domain == "map" {
        Side::MapProject
    } else {
        Side::Factory
    })
}

#[cfg(test)]
mod tests;
