// A SMALL FILING THAT COULD RIDE ON AN OPEN TASK. Small fixes that share a crate or a group of files are folded into one task, up to a
// brief's three jobs, since each task costs a builder of its own. So a filing that is kept is told of the open tasks of its feature that
// name a path it names. Its paths are its title's ([`named_in`], as the scheduling policy reads a box line, a path in a crate widened to
// the crate) and those of `FILES=` (`TASK_FILES`); an open task's are its box line's or its queue entry's; and two meet by the queue's
// overlap rule ([`overlap`]).
//
// It is told and never refused: when a filing must be folded is not settled, so this one stands, and the hint names the way to withdraw
// it and fold it with `FOLD_INTO=T<n>` ([`into`]).

use std::fmt::Write as _;
use std::path::Path;

use l7r_base::names::QUEUE_FILE;
use l7r_queue::builder_queue::policy::held::{named_in, Crates};
use l7r_queue::builder_queue::{overlap, parse, Entry};

use crate::tick::Env;
use crate::Reply;

// The most open tasks one hint names (a GUESS, a knob). More than a brief's three jobs is already too many to fold together, and a line
// naming a common crate would otherwise list a feature's whole backlog.
// PROCESS: SMALL_FILING_TOLD_TO_FOLD.told_never_refused
const MOST: usize = 5;

// The paths a filing names: those [`named_in`] reads in its title and in each word of `FILES=`. A word in which it finds none
// (`Makefile`) is taken as written.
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
    // every open task, those of a rolled-over part too
    let tasks = l7r_records::features::tasks::open_text(d).unwrap_or_default();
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

// `said` with the hint after it, for the filing `tid` of `title`; unchanged for a filing not kept or one naming no open task's files.
// PROCESS: SMALL_FILING_TOLD_TO_FOLD.told_never_refused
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
