// PROCESS: FEATURE_TASK_CAP.old_reference_followed
//
// THE TASK MAP'S READER: `specs/task-map.tsv`, outside every feature directory, holds one line a moved task - the old reference,
// the new and the date, tab-separated (`477 T241	489 T07	2026-12-16`) - written by the move tool (`make task-move`) when a closing
// feature's open tasks are carried into its successors. A reader of a task reference asks [`resolve`], which follows the map until
// no line names the reference, so a task moved twice (closed into a successor that is itself later closed) resolves through both
// moves. An unmoved task resolves to itself.
//
// Read once a process for each root ([`moves`]): a reader resolving many references reads the file once. A map that is absent moves
// nothing. A malformed line is [`read`]'s error, which the move tool's own check reads; [`resolve`] reads such a map as moving
// nothing, the reference read as written, so that a reader never fails on the map. A loop, which the move refuses to write
// ([`would_loop`]), stops [`follow`] where a reference first comes round again, never spinning.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use karo_text::names::STANDALONE;

// The map, relative to the repository root: outside every feature directory, so no feature's close removes it.
pub const MAP: &str = "specs/task-map.tsv";

// A task as a reader names it across features: its feature's key and its id: `("477", "T241")`, and `("standalone", "S123")` of a
// standalone one, whose key is [`STANDALONE`] here as for every reader. The map's file alone names it by its bare id.
pub type Reference = (String, String);

// One line of the map: a task moved from `from` to `to` on `date`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    pub from: Reference,
    pub to: Reference,
    pub date: String,
}

// `477 T241` read as a reference: a feature number and a task id, one space between. A standalone task is its id alone, `S123`, its
// key [`STANDALONE`]: a feature's open task may be moved to a standalone one.
fn reference(text: &str) -> Option<Reference> {
    if super::lookup::is_standalone(text) {
        return Some((STANDALONE.to_owned(), text.to_owned()));
    }
    let (feature, task) = text.split_once(' ')?;
    let digits = !feature.is_empty() && feature.bytes().all(|b| b.is_ascii_digit());
    (digits && karo_text::py_text::is_feature_task(task))
        .then(|| (feature.to_owned(), task.to_owned()))
}

// Is `inside`, what a parenthesis on a task's line holds, a moved task's old reference: `moved from 477 T241` as the move tool writes it, or
// an earlier move's `470 T86`?
#[must_use]
pub fn is_old_reference(inside: &str) -> bool {
    reference(inside.strip_prefix("moved from ").unwrap_or(inside)).is_some()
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
    // looked up in the list, the last line naming a reference holding: a map of all the lines, made at each walk, cost more than the walk
    let next = |at: &Reference| moves.iter().rev().find(|m| m.from == *at).map(|m| &m.to);
    let (mut path, mut seen) = (vec![start], BTreeSet::from([start]));
    while let Some(to) = next(path[path.len() - 1]) {
        if !seen.insert(to) {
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

// Every reference `moves` leads to `at`, in the map's order, `at` itself left out: the names a task had before it was moved there.
//
// It is walked back from `at`, and only what that reaches is followed: every reader of a task's old names asks it for each open task. With
// every line of the map followed for each, a Stop took 12 to 41 s on 2026-12-25 and a builder's start over two minutes (934 lines).
fn before(moves: &[Move], at: &Reference) -> Vec<Reference> {
    // most tasks never moved: told by one pass that compares, where the walk below looks each line up twice
    if !moves.iter().any(|m| m.to == *at) {
        return Vec::new();
    }
    let mut reached = BTreeSet::from([at]);
    loop {
        let count = reached.len();
        for m in moves {
            if reached.contains(&m.to) {
                reached.insert(&m.from);
            }
        }
        if reached.len() == count {
            break;
        }
    }
    moves
        .iter()
        .map(|m| &m.from)
        .filter(|from| *from != at && reached.contains(from))
        .filter(|from| follow(moves, from).as_ref() == Some(at))
        .cloned()
        .collect()
}

// Every feature and id a commit may name task `task` of feature `number` by: what it has now, then each it had before `moves` brought it
// there (`493 T34`, then `477 T622`).
#[must_use]
pub fn ids(moves: &[Move], number: &str, task: &str) -> Vec<Reference> {
    let before = before(moves, &keyed(number, task));
    std::iter::once((number.to_owned(), task.to_owned()))
        .chain(before)
        .collect()
}

// Whether a line moving `from` to `to` would close a loop in `moves`: `to` is `from`, or already leads back to it.
#[must_use]
pub fn would_loop(moves: &[Move], from: &Reference, to: &Reference) -> bool {
    walk(moves, to).contains(&from)
}

// Where task `task` of feature `feature` (its number, `477`) stands now, by the map under `root`: itself where it never moved.
#[must_use]
pub fn resolve(root: &Path, feature: &str, task: &str) -> Reference {
    let from = keyed(feature, task);
    follow(&moves(root), &from).unwrap_or(from)
}

// Task `task` as a [`Reference`], where its caller gave `feature`: a standalone one's key is [`STANDALONE`] whatever was given.
fn keyed(feature: &str, task: &str) -> Reference {
    let key = karo_text::names::key_for(feature, task);
    (key.to_owned(), task.to_owned())
}

// The key a feature argument names: `477` of `477`, `477-slug` or `F477`, [`STANDALONE`] of the standalone tasks' home; none where it opens
// with neither.
fn number(feature: &str) -> Option<&str> {
    let name = feature.trim().trim_end_matches('/').rsplit('/').next()?;
    if name.split('-').next() == Some(STANDALONE) {
        return Some(STANDALONE);
    }
    let end = name.bytes().take_while(u8::is_ascii_digit).count();
    (end > 0).then(|| &name[..end])
}

// A STATE READER'S PAIR RESOLVED: where task `task` of the feature `feature` names - its number, its directory's name or path -
// stands now by the map under `root`; `None` where the map never moved it, so a reader keeps its own form of the reference (a slug,
// a path) wherever nothing moved.
#[must_use]
pub fn moved_to(root: &Path, feature: &str, task: &str) -> Option<Reference> {
    moved_in(&moves(root), feature, task)
}

// [`moved_to`] by the map `moves` as given: one a rev holds (`tasks::TextsAt::moves`), not a tree's.
#[must_use]
pub fn moved_in(moves: &[Move], feature: &str, task: &str) -> Option<Reference> {
    follow(moves, &keyed(number(feature)?, task))
}

// The feature number a text naming feature `number` and a task stands under now: an arbiter trigger (`ask:477-T241-...`) or a plan
// trigger (`round:plan-review|plan:477-slug#T241@3`, a repair's `#T241-r640@3`) read by the first task id after the number, through the map under `root`;
// `number` itself where the text names no task after it or the task never moved.
#[must_use]
pub fn feature_in(root: &Path, number: &str, text: &str) -> String {
    let after = text
        .find(&format!("{number}-"))
        .map_or("", |at| &text[at + number.len()..]);
    after
        .split(|c: char| !c.is_ascii_alphanumeric())
        .find(|w| karo_text::py_text::is_task(w))
        .and_then(|t| moved_to(root, number, t))
        .map_or_else(|| number.to_owned(), |(f, _)| f)
}

// A hand-in ref's name `<feature>-<task>` (`karo_lane_facts::ref_names::names`) read where its task stands now: `477-T5` as `489-T7` where the map
// under `root` moved it, or as `standalone-S123` where it is now a standalone task: the form every
// other hand-in ref of it has and every reader compares (`karo_lane::lane_log::ref_name`). Any other name as
// written.
#[must_use]
pub fn resolve_name(root: &Path, name: &str) -> String {
    match name.rsplit_once('-') {
        Some((f, t)) if number(f) == Some(f) && karo_text::py_text::is_feature_task(t) => {
            let (f, t) = resolve(root, f, t);
            format!("{f}-{t}")
        }
        _ => name.to_owned(),
    }
}

// MAKE'S ARGUMENTS RESOLVED: a feature argument (`F=`, `477` or its slug) and a task list (`T=`, commas or spaces between, another
// feature's task as `<feature>:T<n>`) read where each task stands now by the map under `root` - the feature of the first task,
// every other task bare where it shares that feature and `<feature>:T<n>` where it does not (the hand-in's form,
// `karo_text::names::own`), and a task that is now a standalone one as its id alone, `S123`. `None` where nothing moved, or where
// the arguments are not a feature and task ids alone (`T=D10`, a step or a heading, a repair `r<n>`): the command then reads them
// as written.
#[must_use]
pub fn resolve_args(root: &Path, feature: &str, tasks: &str) -> Option<(String, String)> {
    let given = number(feature)?;
    let words: Vec<&str> = tasks
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|w| !w.is_empty())
        .collect();
    let mut moved = false;
    let mut now = Vec::new();
    for w in &words {
        let (f, t) = karo_text::names::own(given, w);
        if number(f) != Some(f) || !karo_text::py_text::is_task(t) {
            return None;
        }
        let r = resolve(root, f, t);
        moved |= r.0 != f || r.1 != t;
        now.push(r);
    }
    let lead = now.first()?.0.clone();
    let joined: Vec<String> = now
        .into_iter()
        .map(|(f, t)| {
            if f == lead || karo_text::py_text::is_standalone(&t) {
                t
            } else {
                format!("{f}:{t}")
            }
        })
        .collect();
    moved.then(|| {
        (
            lead,
            joined.join(if tasks.contains(',') { "," } else { " " }),
        )
    })
}

#[cfg(test)]
mod tests;
