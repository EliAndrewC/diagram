//! ONE READ OF EACH FILE A CALL (462 T543): inside [`held`], a file read through this module is read from disk once and served from
//! memory after, the review record parsed once; outside it every read goes to disk, as before. WHY: `make plan-delta` read 451's
//! plan-done.md eleven times a call (40,017,934 bytes of a 3,637,994-byte file) and plan-review.json twice (10,052,046 bytes), its
//! helpers each reading the records afresh - the earlier-text check of every changed block read all of plan-done.md (observed
//! 2026-11-27, an `LD_PRELOAD` read counter on a copy, `docs/records/measurements/2026-11-27/t536-record-readers/results.md`).
//!
//! Only `plan delta` and `decide` (462 T547) hold their reads: they write none of the files they read (the bundle goes under the
//! bundles root, an escape to the guard log), so nothing served is stale. A caller that writes a record between its reads (tick,
//! record) holds nothing, and its reads through here are plain reads.
//!
//! The texts are `l7r_shared::held`'s (462 T564): the gate's `make decide` and `make plan-delta` hold the spec lint and the plan's
//! call together, so the checks crate's lint and this crate read each file once between them; only the parsed review records are
//! held here.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde_json::{json, Value};

use super::status::RECORD;

thread_local! {
    /// The review records parsed while held, by feature directory.
    static RECORDS: RefCell<Option<HashMap<PathBuf, Rc<Value>>>> = const { RefCell::new(None) };
}

/// Ends the records' hold, a panic's unwinding included, and puts back the one it replaced.
struct Release(Option<HashMap<PathBuf, Rc<Value>>>);

impl Drop for Release {
    fn drop(&mut self) {
        let before = self.0.take();
        RECORDS.with(|h| *h.borrow_mut() = before);
    }
}

/// `f`'s value, every read through this module during it held: each file read from disk once (a caller's hold joined).
pub(super) fn held<T>(f: impl FnOnce() -> T) -> T {
    let before = RECORDS.with(|h| h.borrow_mut().replace(HashMap::new()));
    let _release = Release(before);
    l7r_shared::held::held(f)
}

/// The text of `path`, or None where it cannot be read as text.
pub(super) fn read(path: &Path) -> Option<String> {
    l7r_shared::held::read(path)
}

/// The text of `path`, or "".
pub(super) fn text(path: &Path) -> String {
    read(path).unwrap_or_default()
}

/// Every archived plan section of `dir` (`archive::plan_done`, its parts and flat file read through here).
pub(super) fn plan_done(dir: &Path) -> String {
    use l7r_shared::speckit::archive;
    archive::text(&|rel| read(&dir.join(rel)), archive::PLAN_DONE)
}

/// The archived tasks of `dir`, or "" (`tasks::done_text`, its parts and flat file read through here).
pub(super) fn tasks_done(dir: &Path) -> String {
    use l7r_shared::speckit::{archive, tasks};
    if dir.join(archive::DIR).is_dir() {
        return archive::text(&|rel| read(&dir.join(rel)), tasks::DONE);
    }
    text(&dir.join(tasks::DONE))
}

/// `dir`'s review record, parsed (an empty object where it is missing or no JSON).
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

/// This thread's reads from disk through this module, by path, since the last call; the count is cleared.
#[cfg(test)]
pub(super) fn reads() -> HashMap<PathBuf, usize> {
    l7r_shared::held::reads()
}

#[cfg(test)]
mod tests;
