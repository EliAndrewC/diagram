// A SMALL FILING THAT COULD RIDE ON AN OPEN TASK (477 T25; the GM 2026-12-06: fold small fixes that share a crate or file group into
// one task, up to a brief's three jobs). A filing kept, [`told`] lists the open tasks of its own feature whose box line or queue entry
// names a path the filing names - its title's paths ([`named_in`], the scheduling policy's reading of a box line: a path under a
// crate's `src/` or `tests/` widened to the crate, a module path or a `.rs` name to the crates holding it) and `FILES=`
// (`TASK_FILES`, any path as written) - by the queue's overlap rule ([`overlap`], whole path components), with the way to fold it
// there. A filing that names no open task's files is said as before.
//
// TOLD, NEVER REFUSED (the task line): when to require or default to folding is the process reviewer's question
// (`port-talk-gm-goal.md`, 2026-12-06), so the filing stands and the hint follows it. The way named is `FOLD_INTO=T<n>` ([`into`],
// 477 T26: the finding as a note under the open task's box, no box of its own), this filing's box withdrawn by `make task-withdraw`.

use std::fmt::Write as _;
use std::path::Path;

use l7r_shared::builder_queue::policy::held::{named_in, Crates};
use l7r_shared::builder_queue::{overlap, parse, Entry};
use l7r_shared::names::QUEUE_FILE;

use crate::tick::Env;
use crate::Reply;

// The most open tasks one hint names (a GUESS, a knob): past a brief's three jobs a fourth fold is already too many, and a line
// naming a common crate would otherwise list a feature's whole backlog.
const MOST: usize = 5;

// The paths a filing names: its title's, read as a box line is, and `FILES=`'s words, each as the same reading takes it or, naming
// nothing that reading knows (`Makefile`), as written.
fn filed_paths(title: &str, files: &str, crates: &Crates) -> Vec<String> {
    let mut out = named_in(title, crates);
    for word in files.split([' ', ',']).filter(|w| !w.is_empty()) {
        let read = named_in(word, crates);
        let read = if read.is_empty() {
            vec![word.trim_end_matches('/').to_owned()]
        } else {
            read
        };
        for p in read {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

// `paths` as an entry, so [`overlap`] reads them.
fn as_entry(paths: Vec<String>) -> Entry {
    Entry {
        files: paths,
        ..Entry::default()
    }
}

// The open boxes of `tasks` (a top-level `- [ ] T<n> ...` line), each its id and its whole line.
fn open_boxes(tasks: &str) -> Vec<(String, String)> {
    tasks
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("- [ ] T")?;
            let digits = rest.find(|c: char| !c.is_ascii_alphanumeric())?;
            Some((format!("T{}", &rest[..digits]), l.to_owned()))
        })
        .collect()
}

// Each open task of the feature at `d` but `tid` that a path of `mine` lies under or holds: its id, what named the path (its line or
// its queue entry) and the path shared.
fn sharing(
    d: &Path,
    tid: &str,
    mine: &Entry,
    crates: &Crates,
) -> Vec<(String, &'static str, String)> {
    // the whole open tasks, a rolled-over part's too (477 T330)
    let tasks = l7r_shared::speckit::tasks::open_text(d).unwrap_or_default();
    let queue = std::fs::read_to_string(d.join(QUEUE_FILE))
        .ok()
        .and_then(|q| parse(&q).ok())
        .unwrap_or_default();
    open_boxes(&tasks)
        .into_iter()
        .filter(|(id, _)| id != tid)
        .filter_map(|(id, line)| {
            let by_line =
                overlap(mine, &as_entry(named_in(&line, crates))).map(|at| ("its line", at));
            let by_queue = || {
                queue
                    .iter()
                    .filter(|e| e.tasks.contains(&id))
                    .find_map(|e| overlap(mine, e))
                    .map(|at| ("its queue entry", at))
            };
            let (how, at) = by_line.or_else(by_queue)?;
            Some((id, how, at))
        })
        .collect()
}

// `said` with the hint (the module's doc) after it, for the filing `tid` of `title` into the feature at `d` of the tree `root`; a
// filing not kept, or naming no open task's files, as it was.
pub(super) fn told(
    root: &Path,
    d: &Path,
    tid: &str,
    title: &str,
    env: Env,
    mut said: Reply,
) -> Reply {
    if said.code != 0 {
        return said;
    }
    let files = env("TASK_FILES").unwrap_or_default();
    let crates = Crates::read(root);
    let mine = filed_paths(title, &files, &crates);
    if mine.is_empty() {
        return said;
    }
    let shared = sharing(d, tid, &as_entry(mine), &crates);
    if shared.is_empty() {
        return said;
    }
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let number = name.split('-').next().unwrap_or_default();
    for (id, how, at) in shared.iter().take(MOST) {
        let _ = writeln!(said.stdout, "task-add: {tid} and open {id} ({how}) both name {at} - a small finding could ride on {id} instead (477 T25; the GM 2026-12-06: fold small fixes sharing a crate or file group into one task, up to a brief's three jobs): make task-withdraw F={number} T={tid} WHY=\"folded into {id}\", then make task-add F={number} TITLE=\"<the same title>\" FOLD_INTO={id} (a note under {id}'s box, 477 T26); told, not refused");
    }
    if shared.len() > MOST {
        let _ = writeln!(
            said.stdout,
            "task-add: and {} more open task(s) of {name} name the same files",
            shared.len() - MOST
        );
    }
    said
}

pub(super) mod into;

#[cfg(test)]
mod tests;
