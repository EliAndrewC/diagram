//! ONE READ OF EACH FILE A CALL, ACROSS CRATES (462 T564): inside [`held`], a file read through this module is read from disk once
//! and served from memory after; outside it every read goes to disk. A hold inside a hold joins it, so a caller holding a whole call
//! shares one reader between the crates it asks. WHY: `make decide` runs the checks crate's spec lint and then the plan crate's
//! decide, each with a reader of its own, so it read 451's ten tasks-done parts and `archive/index.json` twice a call (1,215,848
//! bytes of 607,924), and the lint, holding none, read spec.md three times and research.md twice (observed 2026-11-28 and again
//! 2026-11-29, an `LD_PRELOAD` read counter on a copy of 451's records).
//!
//! Hold only a call that writes none of the files it reads while held: a text served from memory is the one read first.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The texts read while held, by path (`None`: no file there, or not text).
type Texts = HashMap<PathBuf, Option<String>>;

thread_local! {
    static HELD: RefCell<Option<Texts>> = const { RefCell::new(None) };
    /// Each path's reads from disk through this module on this thread, for the tests of every crate that reads through it.
    static READS: RefCell<HashMap<PathBuf, usize>> = RefCell::new(HashMap::new());
}

/// Ends the outermost hold, a panic's unwinding included.
struct Release;

impl Drop for Release {
    fn drop(&mut self) {
        HELD.with(|h| *h.borrow_mut() = None);
    }
}

/// `f`'s value, every read through this module during it held: each file read from disk once. Inside a hold, `f` joins it.
pub fn held<T>(f: impl FnOnce() -> T) -> T {
    let _release = begin();
    f()
}

/// The outermost hold begun, and its release; none inside a hold, which the call joins. Not generic, so no caller's `T` adds a copy
/// of it that only a nested hold reaches.
fn begin() -> Option<Release> {
    if HELD.with(|h| h.borrow().is_some()) {
        return None;
    }
    HELD.with(|h| *h.borrow_mut() = Some(Texts::new()));
    Some(Release)
}

/// The text of `path`, or None where it cannot be read as text.
#[must_use]
pub fn read(path: &Path) -> Option<String> {
    if let Some(have) = HELD.with(|h| h.borrow().as_ref().and_then(|t| t.get(path).cloned())) {
        return have;
    }
    READS.with(|r| *r.borrow_mut().entry(path.to_owned()).or_default() += 1);
    let got = std::fs::read_to_string(path).ok();
    HELD.with(|h| {
        if let Some(texts) = h.borrow_mut().as_mut() {
            texts.insert(path.to_owned(), got.clone());
        }
    });
    got
}

/// The text of `path`, or "".
#[must_use]
pub fn text(path: &Path) -> String {
    read(path).unwrap_or_default()
}

/// The reader of feature directory `d` for `speckit::archive`, each file read through here.
pub fn files(d: &Path) -> impl Fn(&str) -> Option<String> + '_ {
    move |rel| read(&d.join(rel))
}

/// This thread's reads from disk through this module, by path, since the last call; the count is cleared. For tests.
#[must_use]
pub fn reads() -> HashMap<PathBuf, usize> {
    READS.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

#[cfg(test)]
mod tests;
