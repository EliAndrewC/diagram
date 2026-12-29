// ONE READ OF EACH FILE A CALL: inside [`held`], a file read through this module is read from disk once and served from memory after, the
// review record parsed once; outside it every read goes to disk. A plan call's helpers each read the records afresh, and a long
// feature's archived plan is megabytes that every changed block's earlier-text check would read again.
//
// `plan delta`, `plan decide`, `plan section-sha` and a tick up to its first write (`tick::tick`, S2083) hold their reads: they write none of
// the files they read (the bundle goes under the bundles root, an escape to the guard log), so nothing served is stale. A caller that
// writes a record between its reads (record) holds nothing, and its reads through here are plain reads.
//
// The texts are `karo_base::held`'s: the gate's `make decide` and `make plan-delta` hold the spec lint and the plan's call together, so
// that the checks crate's lint and this crate read each file once between them.
//
// WHAT IS MADE OF THE FILES IS MADE ONCE TOO ([`made`]): a feature's task files listed and parsed, its joined texts, its review record, its
// task boxes. A standalone task is a file of its own, so with the files alone held each asker parsed over a thousand of them again.

use std::path::Path;
use std::rc::Rc;

pub use karo_base::held::held;
pub(super) use karo_base::held::made;
#[cfg(test)]
pub(super) use karo_base::held::{makes, reads};
use karo_os::plan_text::task_sections;
use karo_records::features::task_file::Listed;
use serde_json::{json, Value};

type Sections = std::collections::BTreeMap<String, String>;

// [`held`] for a caller outside this crate that asks many questions of one tree before it writes to it, as a tick does: git's list of the
// tree's untracked and edited files is asked once too.
pub fn held_reads<T>(f: impl FnOnce() -> T) -> T {
    karo_base::untracked::held(|| held(f))
}

// The task files of `dir` (`task_view::of_dir`).
pub(super) fn files(dir: &Path) -> Rc<Vec<Listed>> {
    karo_records::features::task_view::once_of(dir)
}

// The text of `path`, or None where it cannot be read as text. A feature's `plan.md` is read WHOLE: where it is rolled over into `plan/`
// parts, its head, every part's sections and its tail, as it stood unsplit (`archive::plan_parts::full_with`), each file read through the
// hold - so every reader of the plan here reads a section wherever it stands. A writer of plan.md never writes back what it read here:
// it edits the file holding a section (`plan_parts::files`), as the archive does. A feature's `tasks.md` is read with a
// line for each open task's file (`task_view::added`).
pub(super) fn read(path: &Path) -> Option<String> {
    use karo_records::features::archive::plan_parts;
    use karo_records::features::{lookup::is_home_dir, task_view, tasks};
    let own = match path.file_name().and_then(|n| n.to_str()) {
        Some(plan_parts::PLAN) => Some(plan_parts::PLAN),
        Some(tasks::OPEN) => Some(tasks::OPEN),
        _ => None,
    };
    match (own, path.parent()) {
        (Some(own), Some(dir)) => made(own, dir, || {
            let head = match karo_base::held::read(path) {
                Some(head) => head,
                // the standalone tasks' home has no plan and no list, an open feature has no list and may have no plan: each of its tasks
                // is a file, its line and its section read there
                // PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read
                None if is_home_dir(dir) || !files(dir).is_empty() => String::new(),
                None => return None,
            };
            // a task that is a file of its own is read with them: its text with the plan, its line with the tasks
            let files = files(dir);
            if own == tasks::OPEN {
                return Some(task_view::added(own, head, &files));
            }
            let whole = own_plan(dir, &head);
            Some(task_view::with_sections(
                task_view::apart(&whole, &files),
                &files,
                true,
            ))
        })
        .as_ref()
        .clone(),
        _ => karo_base::held::read(path),
    }
}

// The plan of the feature directory `dir` as its own files hold it, `head` the text of its plan.md: every part in its place, and nothing of a
// task that is a file of its own.
pub(super) fn own_plan(dir: &Path, head: &str) -> String {
    use karo_records::features::archive::plan_parts;
    plan_parts::SERIES.full_with(&|rel| {
        if rel == plan_parts::PLAN {
            Some(head.to_owned())
        } else {
            karo_base::held::read(&dir.join(rel))
        }
    })
}

// [`text`] of feature directory `dir`'s open tasks, read whole ([`read`]).
pub(super) fn tasks(dir: &Path) -> String {
    text(&dir.join(karo_records::features::tasks::OPEN))
}

// [`read`]'s bytes of a feature directory's whole plan, or None where it has no plan.md: its judges hold a feature for the plan stage it
// owes (`status::base`), which its tasks' own sections do not answer. The standalone tasks' home owes none.
pub(super) fn plan_bytes(dir: &Path) -> Option<Vec<u8>> {
    let path = dir.join(karo_records::features::archive::plan_parts::PLAN);
    if !karo_records::features::lookup::is_home_dir(dir) {
        karo_base::held::read(&path)?;
    }
    read(&path).map(String::into_bytes)
}

// The text of `path`, or "".
pub(super) fn text(path: &Path) -> String {
    read(path).unwrap_or_default()
}

// The sections of `dir`'s open plan by their tasks ([`task_sections`]), parsed once in a held call: the standalone tasks' plan is megabytes, and a
// `make decide` asked for one section of it at a dozen places (S2304).
pub(super) fn sections(dir: &Path) -> Rc<Sections> {
    made("plan sections", dir, || {
        task_sections(&text(
            &dir.join(karo_records::features::archive::plan_parts::PLAN),
        ))
    })
}

// Every archived plan section of `dir` (`archive::plan_done`, its parts and flat file read through here).
pub(super) fn plan_done(dir: &Path) -> String {
    use karo_records::features::{archive, task_view};
    let whole = made(archive::PLAN_DONE, dir, || {
        let done = archive::text(&|rel| read(&dir.join(rel)), archive::PLAN_DONE);
        task_view::with_sections(done, &files(dir), false)
    });
    whole.as_ref().clone()
}

// The archived tasks of `dir`, or "" (`tasks::done_text`, its parts and flat file read through here).
pub(super) fn tasks_done(dir: &Path) -> String {
    use karo_records::features::{archive, task_view, tasks};
    let whole = made(tasks::DONE, dir, || {
        let done = if dir.join(archive::DIR).is_dir() {
            archive::text(&|rel| read(&dir.join(rel)), tasks::DONE)
        } else {
            text(&dir.join(tasks::DONE))
        };
        tasks::joined(&done, &task_view::lines(&files(dir), false))
    });
    whole.as_ref().clone()
}

// `dir`'s review record, parsed (an empty object where it is missing or no JSON).
pub(super) fn record(dir: &Path) -> Rc<Value> {
    made("review record", dir, || {
        super::status::reviewed(dir)
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_else(|| json!({}))
    })
}

#[cfg(test)]
mod tests;
