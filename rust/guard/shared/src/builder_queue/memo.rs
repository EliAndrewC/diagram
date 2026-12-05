//! ONE RANKING'S MEMO (470 T135): what the class walks read the same way several times in one ranking - the open features no queue
//! names, the features' last starts, a feature's set-down hold - read once while a [`Scope`] stands. WHY: [`super::policy::ranked`]
//! asks `set_down_hooks`' walk three times (the performance class, the bugfix class and the unqueued features), and each walked
//! every spec (`unqueued::features`: one `git cat-file` of some 330 `spec.md` files at `staging`, parsed), the task-start log and
//! every feature's arbiter log again - 0.38 of the ranking's 1.5 billion instructions on 2026-12-05, once the lane log's scans were
//! gone. Outside a scope nothing is kept: a caller of one walk reads afresh, as before, and no long-lived process (the lane's
//! runner) holds a stale reading past its ranking.
// GUARD_EDIT_OK: feature 470 T135 - a new operation: one ranking's reads kept for its own length

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A reading kept: what it is and where it was read, to the reading.
type Kept = HashMap<(&'static str, PathBuf), Box<dyn Any>>;

thread_local! {
    /// How many scopes stand on this thread: a ranking inside a ranking keeps the outer one's memo.
    static DEPTH: Cell<usize> = const { Cell::new(0) };
    /// Each reading kept, by what it is and where it was read.
    static KEPT: RefCell<Kept> = RefCell::new(HashMap::new());
}

/// A ranking's length: readings are kept while it stands, and dropped with the outermost.
#[must_use = "the memo lasts only while the scope is held"]
pub struct Scope(());

impl Scope {
    /// A scope begun on this thread.
    pub fn begin() -> Self {
        DEPTH.set(DEPTH.get() + 1);
        Self(())
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        DEPTH.set(DEPTH.get() - 1);
        if DEPTH.get() == 0 {
            KEPT.with_borrow_mut(HashMap::clear);
        }
    }
}

/// The reading `what` of `at`: kept from its first `read` while a [`Scope`] stands, `read` each time otherwise.
pub fn kept<T: Clone + 'static>(what: &'static str, at: &Path, read: impl FnOnce() -> T) -> T {
    if DEPTH.get() == 0 {
        return read();
    }
    let key = (what, at.to_path_buf());
    if let Some(v) = KEPT.with_borrow(|k| k.get(&key).and_then(|v| v.downcast_ref::<T>()).cloned())
    {
        return v;
    }
    let v = read();
    KEPT.with_borrow_mut(|k| k.insert(key, Box::new(v.clone())));
    v
}

#[cfg(test)]
mod tests {
    use super::{kept, Scope};
    use std::path::Path;

    /// 470 T135: a reading is kept while a scope stands - an inner scope keeping the outer's - and read afresh outside one.
    #[test]
    fn a_reading_is_kept_only_while_a_scope_stands() {
        let reads = std::cell::Cell::new(0);
        let read = || {
            reads.set(reads.get() + 1);
            reads.get()
        };
        let at = Path::new("/c");
        assert_eq!((kept("n", at, read), kept("n", at, read)), (1, 2));
        let outer = Scope::begin();
        assert_eq!(kept("n", at, read), 3);
        {
            let _inner = Scope::begin();
            assert_eq!(kept("n", at, read), 3);
            assert_eq!(kept("m", at, read), 4, "another reading");
            assert_eq!(kept("n", Path::new("/d"), read), 5, "another place");
        }
        let after = kept("n", at, read);
        assert_eq!(after, 3, "the inner scope's end keeps the outer's");
        drop(outer);
        assert_eq!(kept("n", at, read), 6);
    }
}
