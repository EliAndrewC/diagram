// Why `make queue-add` refuses an entry's waits: a waited-on task with no box, a GM wait no open question names, or a lane wait the
// lane's log names no batch for. Each would hold the entry for something that never comes, or not hold it at all.

use l7r_queue::builder_queue as queue;

use super::{boxes, dir_of, under};
use crate::builder_tree::Pool;

// Whether a feature's open tasks' text `tasks` holds a box of `t`.
pub fn boxed(tasks: &str, t: &str) -> bool {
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
// task map as the queue's state reads it. `tasks` and `at` are the line's own feature's texts and queue.
fn unfiled(p: &Pool, key: &str, tasks: (&str, &str), at: &str, w: &str) -> Option<String> {
    let file = |at: &str| at.replace(l7r_base::names::QUEUE_FILE, "tasks.md");
    let Some((f, t)) = w.split_once(':') else {
        return (!filed(tasks, w)).then(|| format!(
            "waits={w}: {w} has no box in {} or tasks-done.md - a waits= task is its own feature's: file it first (make task-add F={key}), or name the task meant, where another feature's is <feature>:{w}",
            file(at)
        ));
    };
    let (f, t) = l7r_records::features::moved::resolve(&p.clone, f, t);
    let f = l7r_base::names::key_for(&f, &t);
    let (found, at) = if f == key {
        (filed(tasks, &t), at.to_owned())
    } else {
        let dir = match dir_of(p, f) {
            Ok(dir) => dir,
            Err(why) => return Some(format!("waits={w}: {why}")),
        };
        let (open, done) = boxes(p, &dir);
        (filed((&open, &done), &t), under(p, &dir))
    };
    (!found).then(|| {
        format!(
            "waits={w}: {t} has no box in {} or tasks-done.md - file it first (make task-add F={f}), or name the task meant",
            file(&at)
        )
    })
}

// Why `make queue-add` refuses `entry`'s waits, if it does (the module's doc); `tasks` the boxes of its feature ([`boxes`]).
pub fn refused(
    p: &Pool,
    key: &str,
    tasks: (&str, &str),
    at: &str,
    entry: &queue::Entry,
) -> Option<String> {
    let missing = |w: &String| unfiled(p, key, tasks, at, w);
    if let Some(why) = entry.waits.iter().find_map(missing) {
        return Some(why);
    }
    // a GM wait holds only while an open GM question names it: refused here, flagged and not held where a plain edit wrote it
    if entry.gm && queue::gm::asked(&p.clone, key, entry).is_none() {
        return Some(format!("waits=GM: no open GM question names {} (make gm-review lists them) - ask it first (make gm-question ABOUT=<the task> Q=\"<the question>\" SOURCE=\"<what raised it>\" LEVEL=urgent|normal) and write WAITS=\"GM:<the id it prints>\"; a lane condition is no GM wait: WAITS=\"lane:lane-<n>\" or WAITS=\"lane:r<n>\", ended when that batch lands; a task wait WAITS=\"T<n>\"", entry.name()));
    }
    // a lane wait holds only while the lane's log forms its batch: refused here, flagged and not held where a plain edit wrote it
    let batches = l7r_lane::lane_log::batches(&l7r_lane::lane_log::lines_of(
        &l7r_lane::lane_log::write::path(&p.common),
    ));
    let repairs = l7r_lane::lane_log::write::repairs(&p.common);
    let id = entry
        .lane
        .iter()
        .find(|id| queue::lane::resolve(id, &batches, &repairs).is_none())?;
    Some(format!("waits=lane:{id}: the lane's log names no such batch or repair (make lane lists them) - name a batch (lane-<n>) or a repair (r<n>) whose batch must land first"))
}
