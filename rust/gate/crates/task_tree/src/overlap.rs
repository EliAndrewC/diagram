// The overlap a tree's handout says: the tasks in flight whose paths the new task's own meet. Moved out of `builder_queue.rs` at the
// 1,000-line bar (494 T67, repair r652).

use std::fmt::Write as _;
use std::path::Path;

use l7r_base::builder_pool;
use l7r_queue::builder_queue::{self as queue, policy, Board, State};

use crate::builder_tree::Pool;
use crate::tasks_of::{spec_of, task_line};

// THE OVERLAP AT A HANDOUT (451 T408, the first half of T297's line: "at dispatch, name the overlap"): a tree handed to `tasks` of
// `feature` - by `make builder-tree`, or `make builder-brief T=<a task picked by hand>` through it - says on stderr each task in
// flight, in any queue of the clone, whose entry the task's own open entry overlaps ([`queue::overlap`], the one rule `make
// builder-next` passes an entry over by). A notice, never a refusal: the second of the two to land meets the first's edits at its
// carry. Nothing where the task's paths overlap no held tree's.
//
// WHOSE PATHS (470 T30): `policy::held`'s (470 T27), the ranking's own - the task's open queue entry's, else the paths its box line
// names ([`policy::held::named_in`], its Rust names read as their crates, r132); a held builder tree's, its entry in flight's,
// else its tasks' box lines'. Until T30 only queue entries were read, so a task no queue line names - every task of features 467
// to 474 - briefed by hand beside a held tree on its crate said nothing. `staged` reads the lines as the brief does, at `staging`
// under `hand-in-base` `staged`.
pub(crate) fn overlapping(p: &Pool, tasks: &[String], feature: &str, staged: bool) -> String {
    let trees = builder_pool::read(&p.common);
    let all: Vec<(Board, String)> = queue::queues(&p.clone)
        .iter()
        .filter_map(|dir| {
            let b = queue::board(&p.clone, &p.common, dir, &trees).ok()?;
            Some((b, under(p, dir)))
        })
        .collect();
    let crates = policy::held::Crates::read(&p.clone);
    let lined = |key: &str, ids: &[String]| -> queue::Entry {
        let all = spec_of(&p.clone, key, false, staged)
            .map(|(_, all)| all)
            .unwrap_or_default();
        let mut files: Vec<String> = Vec::new();
        for line in ids.iter().filter_map(|t| task_line(&all, t)) {
            let open = line.trim_start().starts_with("- [ ]");
            for path in policy::held::named_in(&line, &crates)
                .into_iter()
                .filter(|_| open)
            {
                if !files.contains(&path) {
                    files.push(path);
                }
            }
        }
        queue::Entry {
            files,
            ..queue::Entry::default()
        }
    };
    let open = |(e, s): &(&queue::Entry, &State)| {
        e.tasks.iter().any(|t| tasks.contains(t)) && !matches!(s, State::Landed | State::Built(_))
    };
    let own = all
        .iter()
        .find(|(b, _)| b.key == feature)
        .and_then(|(b, at)| {
            let (e, _) = b.entries.iter().zip(&b.states).find(open)?;
            Some((
                e.clone(),
                format!("queue entry (line {} of {at})", e.line),
                e.name(),
            ))
        });
    let (mine, said, who) = own.unwrap_or_else(|| {
        (
            lined(feature, tasks),
            "task line".to_owned(),
            tasks.join(","),
        )
    });
    let mut out = String::new();
    for t in trees.iter().filter(|t| !t.free() && !t.reserved()) {
        if t.feature == feature && t.tasks.iter().any(|x| tasks.contains(x)) {
            continue;
        }
        let flying = all
            .iter()
            .find(|(b, _)| b.key == t.feature)
            .and_then(|(b, _)| {
                let ours = |(e, s): &(&queue::Entry, &State)| {
                    e.tasks.iter().any(|x| t.tasks.contains(x)) && matches!(s, State::InFlight(_))
                };
                b.entries
                    .iter()
                    .zip(&b.states)
                    .find(ours)
                    .map(|(e, _)| e.clone())
            });
        // ...else its brief's crates where its lines name nothing, as the ranking reads it (470 T35)
        let (theirs, name) = if let Some(e) = flying {
            (e.clone(), e.name())
        } else {
            let mut e = lined(&t.feature, &t.tasks);
            if e.files.is_empty() {
                e.files = builder_pool::crates_of(&p.common, &t.tree);
            }
            (e, t.tasks.join(","))
        };
        let Some(path) = queue::overlap(&mine, &theirs) else {
            continue;
        };
        let _ = writeln!(out, "builder-tree: NOTICE - {feature} {}'s {said} overlaps {} {name} in flight at {path} ({}): the second of the two to land meets the first's edits; make builder-next names an entry that overlaps nothing in flight", who, t.feature, t.tree.display());
    }
    out
}

// `dir` as a reader names it: its path under the clone.
#[must_use]
pub fn under(p: &Pool, dir: &Path) -> String {
    let file = dir.join(l7r_base::names::QUEUE_FILE);
    file.strip_prefix(&p.clone)
        .unwrap_or(&file)
        .display()
        .to_string()
}
