// `make split-count`: every file git tracks, counted by its side ([`crate::sides`]), and the unplaced with the folders that hold them;
// below them the process decisions and the open tasks, each by the side of its own file. `LIST=<side>` or `LIST=unplaced` prints that list's
// files instead. It counts files, not lines, as the index of the tree names them, so a new file counts once git tracks it. Each file is
// counted once, so the counts add up to the total, which is `git ls-files`'s.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_tree::checks::git_z;

use crate::sides::{Lists, Side, DECISIONS};
use crate::tasks;

const UNPLACED: &str = "unplaced";
const USAGE: &str =
    "usage: make split-count [LIST=\"factory|map project|project settings|unplaced\"]\n";
// How many folders deep the unplaced are grouped: `specs/closed/features/` is one line, and no feature is a line of its own.
// PROCESS: NONE
const DEPTH: usize = 3;

// The count of `root`, or the one list that `args` names.
#[must_use]
pub fn cli(args: &[String], root: &Path) -> Reply {
    answer(args, root, git_z(root, &["ls-files", "-z"]))
}

fn answer(args: &[String], root: &Path, tracked: Option<Vec<String>>) -> Reply {
    let wanted = args.first().map_or("", String::as_str);
    let side = Side::named(wanted);
    if args.len() > 1 || (side.is_none() && !["", UNPLACED].contains(&wanted)) {
        return refused(USAGE.to_owned(), 2);
    }
    let Some(paths) = tracked else {
        let why = format!("split-count: git lists no files of {}\n", root.display());
        return refused(why, 1);
    };
    match placed(root, &paths) {
        Err(e) => refused(format!("split-count: {e}\n"), 1),
        Ok((lists, open)) if wanted.is_empty() => said(counts(&lists, &paths, &open)),
        Ok((lists, _)) => said(listed(&lists, &paths, side)),
    }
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

// The files on `side`, one a line; the unplaced for none.
fn listed(lists: &Lists, paths: &[String], side: Option<Side>) -> String {
    let on = paths.iter().filter(|p| lists.side(p) == side);
    on.map(|p| format!("{p}\n")).collect()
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
