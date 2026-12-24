// What a handout says of overlap: the tasks in flight whose paths meet those of the task being handed out.

use std::fmt::Write as _;
use std::path::Path;

use l7r_base::builder_pool;
use l7r_queue::builder_queue::{self as queue, policy, Board, State};

use crate::builder_tree::Pool;
use crate::tasks_of::{spec_of, task_line};

// The notice a tree handed to `tasks` of `feature` prints on stderr: each task in flight, in any queue of the clone, whose paths
// the task's own overlap ([`queue::overlap`], the rule by which `make builder-next` passes an entry over). It refuses nothing: the
// second of the two to land meets the first's edits at its carry. Empty where nothing overlaps.
//
// The paths are read as the ranking reads them (`policy::held`), because many tasks are in no queue line. The task's own are its
// open queue entry's, else those its open box line names ([`policy::held::named_in`], which reads a Rust name as its crate). A held
// tree's are those of its entry in flight, else of its tasks' open box lines, else its brief's crates. `staged` reads the box lines
// as `staging` holds them, as the brief does.
pub(crate) fn overlapping(p: &Pool, tasks: &[String], feature: &str, staged: bool) -> String {
    let trees = builder_pool::read(&p.common);
    // the logs read once for all the queues, as the ranking reads them: read again for each, they were half of a brief's processor time
    let reads = queue::Reads::of(&p.clone, &p.common);
    let all: Vec<(Board, String)> = queue::queues(&p.clone)
        .iter()
        .filter_map(|dir| {
            let b = queue::board_in(&p.clone, dir, &trees, &reads).ok()?;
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
        // else its brief's crates where its lines name nothing, as the ranking reads it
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
