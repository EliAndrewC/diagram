// GUARD_EDIT_OK: feature 489 T04 - a new operation: the task map's reader (plan D5), no guard rule changes
// THE TASK MAP'S READER (489 T04; plan D5, spec FR-004, FR-005): `specs/task-map.tsv`, outside every feature directory, holds one
// line a moved task - the old reference, the new and the date, tab-separated (`477 T241	489 T07	2026-12-16`) - written by the move
// tool (`make task-move`, 489 T05) when a closing feature's open tasks are carried into its successors. A reader of a task
// reference asks [`resolve`], which follows the map until no line names the reference, so a task moved twice (closed into a
// successor that is itself later closed) resolves through both moves. An unmoved task resolves to itself.
//
// Read once a process for each root ([`moves`]): a reader resolving many references reads the file once. A map that is absent (as
// before the first move) moves nothing. A malformed line is [`read`]'s error, which the move tool's own check reads; [`resolve`]
// reads such a map as moving nothing, the reference read as written (a reader never fails on the map). A loop, which the move
// refuses to write ([`would_loop`]), stops [`follow`] where a reference first comes round again, never spinning.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

// The map, relative to the repository root (plan D5: outside every feature directory, so no feature's close removes it).
pub const MAP: &str = "specs/task-map.tsv";

// A task as a reader names it across features: its feature's number and its id (`("477", "T241")`).
pub type Reference = (String, String);

// One line of the map: a task moved from `from` to `to` on `date`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    pub from: Reference,
    pub to: Reference,
    pub date: String,
}

// `477 T241` read as a reference: a feature number and a task id, one space between.
fn reference(text: &str) -> Option<Reference> {
    let (feature, task) = text.split_once(' ')?;
    let digits = !feature.is_empty() && feature.bytes().all(|b| b.is_ascii_digit());
    (digits && crate::builder_queue::is_task(task)).then(|| (feature.to_owned(), task.to_owned()))
}

// The map's lines in order, a blank line passed over.
//
// # Errors
// Each malformed line, one a line: `specs/task-map.tsv line <n>: <why>: <the line>`.
pub fn parse(text: &str) -> Result<Vec<Move>, String> {
    let (mut moves, mut errors) = (Vec::new(), Vec::new());
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let read = match line.split('\t').collect::<Vec<_>>().as_slice() {
            [from, to, date] => reference(from).zip(reference(to)).map(|(from, to)| Move {
                from,
                to,
                date: (*date).to_owned(),
            }),
            _ => None,
        };
        match read {
            Some(m) => moves.push(m),
            None => errors.push(format!(
                "{MAP} line {}: not `<feature> T<n><tab><feature> T<n><tab><date>`: {line}",
                i + 1
            )),
        }
    }
    if errors.is_empty() {
        Ok(moves)
    } else {
        Err(errors.join("\n"))
    }
}

// The map under `root`, read now: none where the file is absent.
//
// # Errors
// The file cannot be read for another reason, or holds a malformed line ([`parse`]'s).
pub fn read(root: &Path) -> Result<Vec<Move>, String> {
    match std::fs::read_to_string(root.join(MAP)) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{MAP}: {e}")),
    }
}

static MAPS: LazyLock<Mutex<BTreeMap<PathBuf, Arc<Vec<Move>>>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

// The map under `root`, read once a process ([`read`]; one it cannot read moves nothing).
#[must_use]
pub fn moves(root: &Path) -> Arc<Vec<Move>> {
    let mut maps = MAPS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Arc::clone(
        maps.entry(root.to_path_buf())
            .or_insert_with(|| Arc::new(read(root).unwrap_or_default())),
    )
}

// The references `start` passes through by `moves`, in turn, `start` first; the walk stops before a reference comes round again.
fn walk<'a>(moves: &'a [Move], start: &'a Reference) -> Vec<&'a Reference> {
    let next: BTreeMap<&Reference, &Reference> = moves.iter().map(|m| (&m.from, &m.to)).collect();
    let (mut path, mut seen) = (vec![start], BTreeSet::from([start]));
    while let Some(to) = next.get(path[path.len() - 1]) {
        if !seen.insert(*to) {
            break;
        }
        path.push(to);
    }
    path
}

// Where `from` stands after every move of `moves` that names it, in turn; `None` where no line moves it.
#[must_use]
pub fn follow(moves: &[Move], from: &Reference) -> Option<Reference> {
    let path = walk(moves, from);
    (path.len() > 1).then(|| path[path.len() - 1].clone())
}

// Whether a line moving `from` to `to` would close a loop in `moves`: `to` is `from`, or already leads back to it.
#[must_use]
pub fn would_loop(moves: &[Move], from: &Reference, to: &Reference) -> bool {
    walk(moves, to).contains(&from)
}

// Where task `task` of feature `feature` (its number, `477`) stands now, by the map under `root`: itself where it never moved.
#[must_use]
pub fn resolve(root: &Path, feature: &str, task: &str) -> Reference {
    let from = (feature.to_owned(), task.to_owned());
    follow(&moves(root), &from).unwrap_or(from)
}

#[cfg(test)]
mod tests;
