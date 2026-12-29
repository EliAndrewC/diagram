// Why a wait a builder writes for its task is refused: the task waited on has no box, so it would hold the task for what never comes.

use std::path::Path;

use super::{boxes, dir_of};
use crate::builder_tree::Pool;

// Feature directory `dir`'s list of open tasks, by its path under the clone.
pub(super) fn list_of(p: &Pool, dir: &Path) -> String {
    let list = dir.join("tasks.md");
    list.strip_prefix(&p.clone)
        .unwrap_or(&list)
        .display()
        .to_string()
}

// Whether a feature's open tasks' text `tasks` holds a box of `t`.
fn boxed(tasks: &str, t: &str) -> bool {
    let named = format!("] {t} ");
    tasks
        .lines()
        .any(|l| l.trim_start().starts_with("- [") && format!("{l} ").contains(&named))
}

// Whether a feature's `tasks`, its open tasks' text and its archived tasks', hold a box of `t`.
fn filed(tasks: (&str, &str), t: &str) -> bool {
    let archived = |l: &str| format!("{} ", l.trim_start()).starts_with(&format!("- [x] {t} "));
    boxed(tasks.0, t) || tasks.1.lines().any(archived)
}

// Why the wait `w` of a line of the feature keyed `key` names no task, if it does not. A bare id is the line's own feature's, so a task
// of another feature written bare is refused here and not looked for elsewhere; `<feature>:T<n>` is that feature's, read through the
// task map. `tasks` and `at` are the line's own feature's texts and its list of open tasks ([`list_of`]).
fn unfiled(p: &Pool, key: &str, tasks: (&str, &str), at: &str, w: &str) -> Option<String> {
    let Some((f, t)) = w.split_once(':') else {
        return (!filed(tasks, w)).then(|| format!(
            "WAITS={w}: {w} has no box in {} or tasks-done.md - a bare id is the task's own feature's: file it first (make task-add F={key} KIND=<kind>/<domain> TITLE=\"...\"), or name the task meant, where another feature's is <feature>:{w}",
            at
        ));
    };
    let (f, t) = karo_records::features::moved::resolve(&p.clone, f, t);
    let f = f.as_str();
    let (found, at) = if f == key {
        (filed(tasks, &t), at.to_owned())
    } else {
        let dir = match dir_of(p, f) {
            Ok(dir) => dir,
            Err(why) => return Some(format!("WAITS={w}: {why}")),
        };
        let (open, done) = boxes(p, &dir);
        (filed((&open, &done), &t), list_of(p, &dir))
    };
    (!found).then(|| {
        format!(
            "WAITS={w}: {t} has no box in {} or tasks-done.md - file it first (make task-add F={f} KIND=<kind>/<domain> TITLE=\"...\"), or name the task meant",
            at
        )
    })
}

// Why the waits `on` of a task of the feature keyed `key` are refused, if they are: the first that names no task; `tasks` the boxes of
// its feature ([`boxes`]).
pub fn refused(
    p: &Pool,
    key: &str,
    tasks: (&str, &str),
    at: &str,
    on: &[String],
) -> Option<String> {
    on.iter().find_map(|w| unfiled(p, key, tasks, at, w))
}
