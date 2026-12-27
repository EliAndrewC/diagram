// Each file read once in a call, across crates: inside [`held`], a file read through this module is read from disk once and
// served from memory after; outside it every read goes to disk. A hold inside a hold joins it, so a caller that holds a whole
// call shares one reader between the crates it asks. `make decide` is why: it runs the checks crate's spec lint and then the plan
// crate's own reading over the same spec files, some of them large.
//
// What is made of the files is made once too ([`made`]): a directory's task files listed and parsed, its joined texts.
//
// Hold only a call that writes none of the files it reads: a text served from memory is the one read first.

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

// The texts read while held, by path (`None`: no file there, or not text).
type Texts = HashMap<PathBuf, Option<String>>;

// What was made while held, by its maker's own word and the directory it was made of.
type Made = HashMap<(&'static str, PathBuf), Rc<dyn Any>>;

thread_local! {
    static HELD: RefCell<Option<Texts>> = const { RefCell::new(None) };
    static MADE: RefCell<Made> = RefCell::default();
    // How often each thing [`made`] names was made on this thread, for the same tests.
    static MAKES: RefCell<HashMap<&'static str, usize>> = RefCell::default();
    // Each path's reads from disk through this module on this thread, for the tests of every crate that reads through it.
    static READS: RefCell<HashMap<PathBuf, usize>> = RefCell::new(HashMap::new());
}

// Ends the outermost hold, a panic's unwinding included.
struct Release;

impl Drop for Release {
    fn drop(&mut self) {
        HELD.with(|h| *h.borrow_mut() = None);
        MADE.take();
    }
}

// `f`'s value, every read through this module during it held: each file read from disk once. Inside a hold, `f` joins it.
pub fn held<T>(f: impl FnOnce() -> T) -> T {
    let _release = begin();
    f()
}

// The outermost hold begun, and its release; none inside a hold, which the call joins. Not generic, so no caller's `T` adds a copy
// of it that only a nested hold reaches.
fn begin() -> Option<Release> {
    if HELD.with(|h| h.borrow().is_some()) {
        return None;
    }
    HELD.with(|h| *h.borrow_mut() = Some(Texts::new()));
    Some(Release)
}

// The text of `path`, or None where it cannot be read as text.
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

// What `make` gives as `what` of the directory `dir`: made once inside [`held`], each time outside it. One word names one type.
pub fn made<T: 'static>(what: &'static str, dir: &Path, make: impl FnOnce() -> T) -> Rc<T> {
    let key = (what, dir.to_owned());
    let kept = MADE.with_borrow(|m| m.get(&key).cloned());
    if let Some(kept) = kept.and_then(|k| k.downcast().ok()) {
        return kept;
    }
    MAKES.with_borrow_mut(|n| *n.entry(what).or_default() += 1);
    let new = Rc::new(make());
    if HELD.with(|h| h.borrow().is_some()) {
        MADE.with_borrow_mut(|m| m.insert(key, Rc::clone(&new) as Rc<dyn Any>));
    }
    new
}

// The text of `path`, or "".
#[must_use]
pub fn text(path: &Path) -> String {
    read(path).unwrap_or_default()
}

// The reader of feature directory `d` for `features::archive`, each file read through here.
pub fn files(d: &Path) -> impl Fn(&str) -> Option<String> + '_ {
    move |rel| read(&d.join(rel))
}

// This thread's reads from disk through this module, by path, since the last call; the count is cleared. For tests.
#[must_use]
pub fn reads() -> HashMap<PathBuf, usize> {
    READS.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

// How often this thread has made each thing [`made`] names since the last call; the count is cleared. For tests.
#[must_use]
pub fn makes() -> HashMap<&'static str, usize> {
    MAKES.take()
}

#[cfg(test)]
mod tests;
