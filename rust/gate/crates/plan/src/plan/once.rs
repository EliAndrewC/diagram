// ONE READ OF EACH FILE A CALL: inside [`held`], a file read through this module is read from disk once and served from memory after, the
// review record parsed once; outside it every read goes to disk. A plan call's helpers each read the records afresh, and a long
// feature's archived plan is megabytes that every changed block's earlier-text check would read again.
//
// Only `plan delta`, `plan decide` and `plan section-sha` hold their reads: they write none of the files they read (the bundle goes under
// the bundles root, an escape to the guard log), so nothing served is stale. A caller that writes a record between its reads (tick,
// record) holds nothing, and its reads through here are plain reads.
//
// The texts are `l7r_base::held`'s: the gate's `make decide` and `make plan-delta` hold the spec lint and the plan's call together, so
// that the checks crate's lint and this crate read each file once between them.
//
// WHAT IS MADE OF THE FILES IS MADE ONCE TOO ([`made`]): a feature's task files listed and parsed, its joined texts, its review record, its
// task boxes. A standalone task is a file of its own, so with the files alone held each asker parsed over a thousand of them again.

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use l7r_records::features::task_file::Listed;
use serde_json::{json, Value};

type Made = HashMap<(&'static str, PathBuf), Rc<dyn Any>>;

thread_local! {
    // What was made while held, by its maker's own word and the feature directory it was made of.
    static MADE: RefCell<Option<Made>> = const { RefCell::new(None) };
}

// Ends the hold of what was made, a panic's unwinding included, and puts back the one it replaced.
struct Release(Option<Made>);

impl Drop for Release {
    fn drop(&mut self) {
        let before = self.0.take();
        MADE.with_borrow_mut(|m| *m = before);
    }
}

// `f`'s value, every read through this module during it held: each file read from disk once (a caller's hold joined).
pub(super) fn held<T>(f: impl FnOnce() -> T) -> T {
    let before = MADE.with_borrow_mut(|m| m.replace(HashMap::new()));
    let _release = Release(before);
    l7r_base::held::held(f)
}

// What `make` gives as `what` of the feature directory `dir`: made once inside [`held`], each time outside it. One word names one type.
pub(super) fn made<T: 'static>(what: &'static str, dir: &Path, make: impl FnOnce() -> T) -> Rc<T> {
    let key = (what, dir.to_owned());
    let kept = MADE.with_borrow(|m| m.as_ref().and_then(|m| m.get(&key).cloned()));
    if let Some(kept) = kept.and_then(|k| k.downcast().ok()) {
        return kept;
    }
    #[cfg(test)]
    MAKES.with_borrow_mut(|n| *n.entry(what).or_default() += 1);
    let new = Rc::new(make());
    MADE.with_borrow_mut(|m| {
        if let Some(m) = m.as_mut() {
            m.insert(key, Rc::clone(&new) as Rc<dyn Any>);
        }
    });
    new
}

// The task files of `dir` (`task_view::of_dir`).
pub(super) fn files(dir: &Path) -> Rc<Vec<Listed>> {
    made("task files", dir, || {
        l7r_records::features::task_view::of_dir(dir)
    })
}

// The text of `path`, or None where it cannot be read as text. A feature's `plan.md` is read WHOLE: where it is rolled over into `plan/`
// parts, its head, every part's sections and its tail, as it stood unsplit (`archive::plan_parts::full_with`), each file read through the
// hold - so every reader of the plan here reads a section wherever it stands. A writer of plan.md never writes back what it read here:
// it edits the file holding a section (`plan_parts::files`), as the archive does. A feature's `tasks.md` is read with a
// line for each open task's file (`task_view::added`).
pub(super) fn read(path: &Path) -> Option<String> {
    use l7r_records::features::archive::plan_parts;
    use l7r_records::features::{lookup::is_home_dir, task_view, tasks};
    let own = match path.file_name().and_then(|n| n.to_str()) {
        Some(plan_parts::PLAN) => Some(plan_parts::PLAN),
        Some(tasks::OPEN) => Some(tasks::OPEN),
        _ => None,
    };
    match (own, path.parent()) {
        (Some(own), Some(dir)) => made(own, dir, || {
            let head = match l7r_base::held::read(path) {
                Some(head) => head,
                // the standalone tasks' home has no plan and no list: every one of its tasks is a file
                None if is_home_dir(dir) => String::new(),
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
        _ => l7r_base::held::read(path),
    }
}

// The plan of the feature directory `dir` as its own files hold it, `head` the text of its plan.md: every part in its place, and nothing of a
// task that is a file of its own.
pub(super) fn own_plan(dir: &Path, head: &str) -> String {
    use l7r_records::features::archive::plan_parts;
    plan_parts::SERIES.full_with(&|rel| {
        if rel == plan_parts::PLAN {
            Some(head.to_owned())
        } else {
            l7r_base::held::read(&dir.join(rel))
        }
    })
}

// [`text`] of feature directory `dir`'s open tasks, read whole ([`read`]).
pub(super) fn tasks(dir: &Path) -> String {
    text(&dir.join(l7r_records::features::tasks::OPEN))
}

// [`read`]'s bytes of a feature directory's whole plan, or None where it has no plan.md.
pub(super) fn plan_bytes(dir: &Path) -> Option<Vec<u8>> {
    read(&dir.join(l7r_records::features::archive::plan_parts::PLAN)).map(String::into_bytes)
}

// The text of `path`, or "".
pub(super) fn text(path: &Path) -> String {
    read(path).unwrap_or_default()
}

// Every archived plan section of `dir` (`archive::plan_done`, its parts and flat file read through here).
pub(super) fn plan_done(dir: &Path) -> String {
    use l7r_records::features::{archive, task_view};
    let whole = made(archive::PLAN_DONE, dir, || {
        let done = archive::text(&|rel| read(&dir.join(rel)), archive::PLAN_DONE);
        task_view::with_sections(done, &files(dir), false)
    });
    whole.as_ref().clone()
}

// The archived tasks of `dir`, or "" (`tasks::done_text`, its parts and flat file read through here).
pub(super) fn tasks_done(dir: &Path) -> String {
    use l7r_records::features::{archive, task_view, tasks};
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

// This thread's reads from disk through this module, by path, since the last call; the count is cleared.
#[cfg(test)]
pub(super) fn reads() -> HashMap<PathBuf, usize> {
    l7r_base::held::reads()
}

#[cfg(test)]
thread_local! {
    static MAKES: RefCell<HashMap<&'static str, usize>> = RefCell::default();
}

// How often this thread has made each thing [`made`] names since the last call; the count is cleared.
#[cfg(test)]
pub(super) fn makes() -> HashMap<&'static str, usize> {
    MAKES.take()
}

#[cfg(test)]
mod tests;
