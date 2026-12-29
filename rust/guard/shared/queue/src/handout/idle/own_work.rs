// The work of its own that goes on in a held tree with no builder in it: a hand-in (`make builder-done`) or a filing (`make
// task-add`). Such a run outlives the builder that asked for it, and a hand-in can stand in line for minutes, so the tree
// is neither empty, as the status line names one (the lane crate's `segment/active.rs`), nor stopped, to be given a fresh builder in
// the middle of it ([`super::stopped`]).
//
// A run is known by its own words, make's goal or the gate's verb, and never by a mention of them: a shell whose script holds
// `make builder-done` somewhere is no hand-in. It is the tree's by its working directory. A hand-in may also be asked from another
// tree, so the gate's `land --hand-in <tasks> <feature>` is matched by the tasks it names too.

use std::path::{Path, PathBuf};

use karo_text::builder_pool::Tree;

// What a run does for the tree it is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Work {
    HandIn,
    Filing,
}

// One live run: its work, its working directory, and the tasks and feature it names, where it names them.
pub struct Run {
    work: Work,
    dir: PathBuf,
    names: Option<(String, String)>,
}

// The hand-ins and filings alive under `proc` (`/proc`); a process gone meanwhile, or another user's, is skipped.
#[must_use]
pub fn runs(proc: &Path) -> Vec<Run> {
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let argv = std::fs::read(e.path().join("cmdline")).ok()?;
            let (work, names) = asked(&argv)?;
            let dir = std::fs::read_link(e.path().join("cwd")).ok()?;
            Some(Run { work, dir, names })
        })
        .collect()
}

// The work a command line `argv` (its words parted by NUL) runs, with the tasks and feature it names; none for any other command.
fn asked(argv: &[u8]) -> Option<(Work, Option<(String, String)>)> {
    let text = String::from_utf8_lossy(argv);
    let words: Vec<&str> = text.split('\0').collect();
    let (program, rest) = words.split_first()?;
    let program = program.rsplit('/').next().unwrap_or_default();
    if program == "make" {
        let goal = |g: &str| rest.contains(&g);
        return if goal("builder-done") {
            Some((Work::HandIn, None))
        } else {
            goal("task-add").then_some((Work::Filing, None))
        };
    }
    if !program.starts_with("karo-gate") {
        return None;
    }
    match rest {
        ["land", "--hand-in", tasks, feature, ..] => Some((
            Work::HandIn,
            Some(((*tasks).to_owned(), (*feature).to_owned())),
        )),
        ["task-add", ..] => Some((Work::Filing, None)),
        _ => None,
    }
}

// What `runs` do for the held tree `t`; a hand-in is named before a filing that runs beside it.
#[must_use]
pub fn of(t: &Tree, runs: &[Run]) -> Option<Work> {
    runs.iter()
        .filter(|r| r.dir.starts_with(&t.tree) || r.names.as_ref().is_some_and(|n| holds(t, n)))
        .map(|r| r.work)
        .min()
}

// Whether `t` is held for one of `tasks` (`T1,T2` or `T1 T2`) of `feature`, given by its number or its whole name.
fn holds(t: &Tree, (tasks, feature): &(String, String)) -> bool {
    let number = |f: &str| f.split('-').next().unwrap_or_default().to_owned();
    number(feature) == number(&t.feature)
        && tasks
            .split([',', ' '])
            .any(|x| t.tasks.iter().any(|own| own == x))
}

#[cfg(test)]
mod tests;
