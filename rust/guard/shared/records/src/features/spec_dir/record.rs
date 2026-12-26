// A feature's archived record read as a revision holds it. A guard asks this at each commit of a push or of a walk, and must not take
// longer with each part the archive is cut into.

use std::collections::HashMap;
use std::path::Path;

use crate::features::{archive, tasks};

// The files `files` of the feature directory `home` (from the root, a `/` after it or not) as `rev` holds it, with its archived `record`
// (`tasks-done.md`, `plan-done.md`): the index, every part it names and the flat file, for [`archive::text`]. Two readings of
// `tasks::blobs`, since the parts are known only from the index. A file `rev` lacks has no entry. A `git show` a file made feature 477
// more than 400 processes at each revision asked.
// PROCESS: STOP_HOOKS_TIME_BUDGET.other_hook_asked_why
#[must_use]
pub fn record_at(
    tree: &Path,
    rev: &str,
    home: &str,
    files: &[&str],
    record: &str,
) -> HashMap<String, String> {
    let home = home.trim_end_matches('/');
    let there = |rels: &[&str]| {
        let read = tasks::blobs(tree, rev, home, rels).into_iter();
        read.filter_map(|(rel, text)| Some((rel, text?)))
    };
    let firsts = [files, &[archive::INDEX, record]].concat();
    let mut held: HashMap<String, String> = there(&firsts).collect();
    let parts = archive::part_paths(&|rel| held.get(rel).cloned(), record);
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    held.extend(there(&parts));
    held
}

#[cfg(test)]
mod tests;
