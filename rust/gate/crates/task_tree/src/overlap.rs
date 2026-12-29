// What a handout says of overlap: the tasks in flight whose paths meet those of the task being handed out.

use std::fmt::Write as _;

use karo_queue::builder_queue::{self as queue, policy};
use karo_text::builder_pool;

use crate::builder_tree::Pool;
use crate::tasks_of::{spec_of, task_line};

// The notice a tree handed to `tasks` of `feature` prints on stderr: each task in flight whose paths
// the task's own overlap ([`queue::overlap`], the rule by which `make builder-next` passes a task over). It refuses nothing: the
// second of the two to land meets the first's edits at its carry. Empty where nothing overlaps.
//
// The paths are read as the ranking reads them (`policy::held`): the task's own are those its open box line names
// ([`policy::held::named_in`], which reads a Rust name as its crate); a held tree's are those of its tasks' open box lines, else its
// brief's crates. `staged` reads the box lines as `staging` holds them, as the brief does.
pub(crate) fn overlapping(p: &Pool, tasks: &[String], feature: &str, staged: bool) -> String {
    let trees = builder_pool::read(&p.common);
    let crates = policy::held::Crates::read(&p.clone);
    let lined = |key: &str, ids: &[String]| -> queue::Entry {
        let all = spec_of(&p.clone, key, false, staged)
            .map(|(_, all)| all)
            .unwrap_or_default();
        let mut paths: Vec<String> = Vec::new();
        for line in ids.iter().filter_map(|t| task_line(&all, t)) {
            let open = line.trim_start().starts_with("- [ ]");
            for path in policy::held::named_in(&line, &crates)
                .into_iter()
                .filter(|_| open)
            {
                if !paths.contains(&path) {
                    paths.push(path);
                }
            }
        }
        queue::Entry {
            paths,
            ..queue::Entry::default()
        }
    };
    let mine = lined(feature, tasks);
    let who = tasks.join(",");
    let mut out = String::new();
    for t in trees.iter().filter(|t| !t.free() && !t.reserved()) {
        if t.feature == feature && t.tasks.iter().any(|x| tasks.contains(x)) {
            continue;
        }
        // its brief's crates where its lines name nothing, as the ranking reads it
        let mut theirs = lined(&t.feature, &t.tasks);
        if theirs.paths.is_empty() {
            theirs.paths = builder_pool::crates_of(&p.common, &t.tree);
        }
        let name = t.tasks.join(",");
        let Some(path) = queue::overlap(&mine, &theirs) else {
            continue;
        };
        let _ = writeln!(out, "builder-tree: NOTICE - {feature} {who}'s task line overlaps {} {name} in flight at {path} ({}): the second of the two to land meets the first's edits; make builder-next names a task that overlaps nothing in flight", t.feature, t.tree.display());
    }
    out
}
