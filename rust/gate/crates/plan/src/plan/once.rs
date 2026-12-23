// ONE READ OF EACH FILE A CALL (462 T543): inside [`held`], a file read through this module is read from disk once and served from
// memory after, the review record parsed once; outside it every read goes to disk, as before. WHY: `make plan-delta` read 451's
// plan-done.md eleven times a call (40,017,934 bytes of a 3,637,994-byte file) and plan-review.json twice (10,052,046 bytes), its
// helpers each reading the records afresh - the earlier-text check of every changed block read all of plan-done.md (observed
// 2026-11-27, an `LD_PRELOAD` read counter on a copy, `docs/records/measurements/2026-11-27/t536-record-readers/results.md`).
//
// Only `plan delta` and `decide` (462 T547) hold their reads: they write none of the files they read (the bundle goes under the
// bundles root, an escape to the guard log), so nothing served is stale. A caller that writes a record between its reads (tick,
// record) holds nothing, and its reads through here are plain reads.
//
// The texts are `l7r_base::held`'s (462 T564): the gate's `make decide` and `make plan-delta` hold the spec lint and the plan's
// call together, so the checks crate's lint and this crate read each file once between them; only the parsed review records are
// held here.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde_json::{json, Value};

use super::status::RECORD;

thread_local! {
    // The review records parsed while held, by feature directory.
    static RECORDS: RefCell<Option<HashMap<PathBuf, Rc<Value>>>> = const { RefCell::new(None) };
}

// Ends the records' hold, a panic's unwinding included, and puts back the one it replaced.
struct Release(Option<HashMap<PathBuf, Rc<Value>>>);

impl Drop for Release {
    fn drop(&mut self) {
        let before = self.0.take();
        RECORDS.with(|h| *h.borrow_mut() = before);
    }
}

// `f`'s value, every read through this module during it held: each file read from disk once (a caller's hold joined).
pub(super) fn held<T>(f: impl FnOnce() -> T) -> T {
    let before = RECORDS.with(|h| h.borrow_mut().replace(HashMap::new()));
    let _release = Release(before);
    l7r_base::held::held(f)
}

// The text of `path`, or None where it cannot be read as text. A feature's `plan.md` is read WHOLE (477 T238): where it is rolled
// over into `plan/` parts, its head, every part's sections and its tail, as it stood unsplit (`archive::plan_parts::full_with`),
// each file read through the hold - so every reader of the plan here reads a section wherever it stands. A writer of plan.md never
// writes back what it read here: it edits the file holding a section (`plan_parts::files`), as the archive does. A feature's
// `tasks.md` is read whole likewise (477 T330): where it is rolled over into `tasks/` parts, its open tasks as they stood unsplit.
pub(super) fn read(path: &Path) -> Option<String> {
    use l7r_records::features::archive::{plan_parts, series::Series, tasks_parts};
    use l7r_records::features::{task_view, tasks::joined};
    let series: Option<&Series> = match path.file_name().and_then(|n| n.to_str()) {
        Some(plan_parts::PLAN) => Some(&plan_parts::SERIES),
        Some(n) if n == tasks_parts::SERIES.file => Some(&tasks_parts::SERIES),
        _ => None,
    };
    match (series, path.parent()) {
        (Some(series), Some(dir)) => {
            let head = l7r_base::held::read(path)?;
            let whole = series.full_with(&|rel| {
                if rel == series.file {
                    Some(head.clone())
                } else {
                    l7r_base::held::read(&dir.join(rel))
                }
            });
            // a task that is a file of its own is read with them (498 T07): its text with the plan, its line with the tasks
            let files = task_view::of_dir(dir);
            Some(if series.file == plan_parts::PLAN {
                task_view::with_sections(whole, &files, true)
            } else {
                joined(&whole, &task_view::lines(&files, true))
            })
        }
        _ => l7r_base::held::read(path),
    }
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
    use l7r_records::features::archive;
    let done = archive::text(&|rel| read(&dir.join(rel)), archive::PLAN_DONE);
    let files = l7r_records::features::task_view::of_dir(dir);
    l7r_records::features::task_view::with_sections(done, &files, false)
}

// The archived tasks of `dir`, or "" (`tasks::done_text`, its parts and flat file read through here).
pub(super) fn tasks_done(dir: &Path) -> String {
    use l7r_records::features::{archive, task_view, tasks};
    let done = if dir.join(archive::DIR).is_dir() {
        archive::text(&|rel| read(&dir.join(rel)), tasks::DONE)
    } else {
        text(&dir.join(tasks::DONE))
    };
    tasks::joined(&done, &task_view::lines(&task_view::of_dir(dir), false))
}

// `dir`'s review record, parsed (an empty object where it is missing or no JSON).
pub(super) fn record(dir: &Path) -> Rc<Value> {
    if let Some(have) = RECORDS.with(|h| h.borrow().as_ref().and_then(|r| r.get(dir).cloned())) {
        return have;
    }
    let parsed =
        Rc::new(serde_json::from_str(&text(&dir.join(RECORD))).unwrap_or_else(|_| json!({})));
    RECORDS.with(|h| {
        if let Some(records) = h.borrow_mut().as_mut() {
            records.insert(dir.to_owned(), Rc::clone(&parsed));
        }
    });
    parsed
}

// This thread's reads from disk through this module, by path, since the last call; the count is cleared.
#[cfg(test)]
pub(super) fn reads() -> HashMap<PathBuf, usize> {
    l7r_base::held::reads()
}

#[cfg(test)]
mod tests;
