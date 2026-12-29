// `make split-count`: every file git tracks, counted by its side ([`crate::sides`]), and the unplaced with the folders that hold them;
// below them the process decisions and the open tasks, each by the side of its own file. `LIST=<side>` or `LIST=unplaced` prints that list's
// files instead, an unplaced one after its number of map words. Files are counted as the index of the tree names them, so a new file
// counts once git tracks it. Each is counted once, so the counts add up to the total, which is `git ls-files`'s.
//
// Last come the ties between the two sides, by their kind ([`tied`]); `TIES=<kind>` prints that kind's, each with its file and line. A file
// marked as holding the factory's rules or code, which names nothing of the factory's, is told as one of its first line.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_tree::checks::git_z;

use crate::sides::{Lists, Side, DECISIONS};
use crate::source::Source;
use crate::tasks;
use crate::ties::{Kind, Reader};

mod tied;
use tied::Ties;

const UNPLACED: &str = "unplaced";
const USAGE: &str = "usage: make split-count [LIST=\"factory|map project|project settings|unplaced\" | TIES=\"dependencies|paths|words|documents|candidates|needs|names|one-project\"]\n";
const TIES: &str = "--ties";
// How many folders deep the unplaced are grouped: `specs/closed/features/` is one line, and no feature is a line of its own.
// PROCESS: NONE
const DEPTH: usize = 3;

// The count of `root`, or the one list that `args` names.
#[must_use]
pub fn cli(args: &[String], root: &Path) -> Reply {
    answer(args, root, git_z(root, &["ls-files", "-z"]))
}

// What is to be printed.
#[derive(Clone, Copy)]
enum Wanted {
    Counts,
    Files(Side),
    Unplaced,
    Ties(Kind),
}

fn wanted(args: &[String]) -> Option<Wanted> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        [] | [""] => Some(Wanted::Counts),
        [UNPLACED] => Some(Wanted::Unplaced),
        [side] => Side::named(side).map(Wanted::Files),
        [TIES, kind] => Kind::named(kind).map(Wanted::Ties),
        _ => None,
    }
}

fn answer(args: &[String], root: &Path, tracked: Option<Vec<String>>) -> Reply {
    let Some(wanted) = wanted(args) else {
        return refused(USAGE.to_owned(), 2);
    };
    let Some(paths) = tracked else {
        let why = format!("split-count: git lists no files of {}\n", root.display());
        return refused(why, 1);
    };
    match printed(wanted, root, &paths) {
        Err(e) => refused(format!("split-count: {e}\n"), 1),
        Ok(text) => said(text),
    }
}

fn printed(wanted: Wanted, root: &Path, paths: &[String]) -> Result<String, String> {
    karo_os::steps::at("split-count:lists");
    let (lists, open) = placed(root, paths)?;
    if let Wanted::Files(side) = wanted {
        return Ok(listed(&lists, paths, side));
    }
    karo_os::steps::at("split-count:reader");
    let mut reader = Reader::of(&Source::Tree(root.to_owned()), paths, &lists)?;
    karo_os::steps::at("split-count:ties");
    Ok(match wanted {
        Wanted::Unplaced => unplaced(&reader, &lists, paths, root),
        Wanted::Ties(kind) => Ties::of(&mut reader, root, paths, &lists, Some(kind)).lines(kind),
        _ => {
            let ties = Ties::of(&mut reader, root, paths, &lists, None);
            karo_os::steps::at("split-count:table");
            counts(&lists, paths, &open) + &ties.table(&lists)
        }
    })
}

// The lists of `root` with its task files placed too, and the open ones among these.
fn placed(root: &Path, paths: &[String]) -> Result<(Lists, Vec<String>), String> {
    let mut lists = Lists::read(root)?;
    let open = tasks::place(&mut lists, root, paths)?;
    Ok((lists, open))
}

const fn said(stdout: String) -> Reply {
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

const fn refused(stderr: String, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

// The files on `side`, one a line.
fn listed(lists: &Lists, paths: &[String], side: Side) -> String {
    let on = paths.iter().filter(|p| lists.side(p) == Some(side));
    on.map(|p| format!("{p}\n")).collect()
}

// The unplaced files, one a line, each after its number of map words. The number helps whoever places the file, and never places it: it
// measures ties, not use.
fn unplaced(reader: &Reader, lists: &Lists, paths: &[String], root: &Path) -> String {
    let on = paths.iter().filter(|p| lists.side(p).is_none());
    let row = |path: &String| {
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        format!("{:>7}  {path}\n", reader.map_words(&text))
    };
    on.map(row).collect()
}

fn counts(lists: &Lists, paths: &[String], open: &[String]) -> String {
    let decisions: Vec<String> = paths.iter().filter(|p| is_decision(p)).cloned().collect();
    let mut out = table(lists, paths, "files git tracks");
    out.push_str(&table(lists, &decisions, "process decisions"));
    out.push_str(&table(lists, open, "open tasks"));
    let mut folders: BTreeMap<String, usize> = BTreeMap::new();
    for path in paths.iter().filter(|p| lists.side(p).is_none()) {
        *folders.entry(folder(path)).or_default() += 1;
    }
    if !folders.is_empty() {
        out.push_str("the unplaced, by folder (each file: LIST=unplaced):\n");
    }
    for (name, n) in folders {
        let _ = writeln!(out, "{n:>7}  {name}");
    }
    for pattern in lists.idle(paths) {
        let _ = writeln!(out, "fits no file: {pattern}");
    }
    out
}

// `of` by side, a row each, and their number as `what`.
fn table(lists: &Lists, of: &[String], what: &str) -> String {
    let mut on: BTreeMap<&str, usize> = BTreeMap::new();
    for path in of {
        *on.entry(lists.side(path).map_or(UNPLACED, Side::name))
            .or_default() += 1;
    }
    let mut out = String::new();
    for name in Side::ALL.iter().map(|s| s.name()).chain([UNPLACED]) {
        let _ = writeln!(out, "{:>7}  {name}", on.get(name).unwrap_or(&0));
    }
    let _ = writeln!(out, "{:>7}  {what}", of.len());
    out
}

// Whether `path` is a process decision's `ident.json`, which each has one of. Its folder's side is its mark's, so no other record is asked.
// PROCESS: MAP_DECISIONS_MARKED_APART.mark_alone_places
fn is_decision(path: &str) -> bool {
    let name = path
        .strip_prefix(DECISIONS)
        .and_then(|p| p.strip_suffix("/ident.json"));
    name.is_some_and(|n| !n.trim_start_matches('/').contains('/'))
}

// The first [`DEPTH`] folders of `path`; a file at the root under its own name.
fn folder(path: &str) -> String {
    let Some((folders, _)) = path.rsplit_once('/') else {
        return path.to_owned();
    };
    let first: Vec<&str> = folders.split('/').take(DEPTH).collect();
    format!("{}/", first.join("/"))
}

#[cfg(test)]
mod tests;
