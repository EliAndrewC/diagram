// ONE RANKING'S MEMO (470 T135): what the class walks read the same way several times in one ranking - the open features no queue
// names, the features' last starts, a feature's set-down hold - read once while a [`Scope`] stands. WHY: [`super::policy::ranked`]
// asks `readings`' walk three times (the performance class, the bugfix class and the unqueued features), and each walked
// every spec (`unqueued::features`: one `git cat-file` of some 330 `spec.md` files at `staging`, parsed), the task-start log and
// every feature's arbiter log again - 0.38 of the ranking's 1.5 billion instructions on 2026-12-05, once the lane log's scans were
// gone. Outside a scope nothing is kept: a caller of one walk reads afresh, as before, and no long-lived process (the lane's
// runner) holds a stale reading past its ranking.
// GUARD_EDIT_OK: feature 470 T135 - a new operation: one ranking's reads kept for its own length

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

// A reading kept: what it is and where it was read, to the reading.
type Kept = HashMap<(&'static str, PathBuf), Box<dyn Any>>;

thread_local! {
    // How many scopes stand on this thread: a ranking inside a ranking keeps the outer one's memo.
    static DEPTH: Cell<usize> = const { Cell::new(0) };
    // Each reading kept, by what it is and where it was read.
    static KEPT: RefCell<Kept> = RefCell::new(HashMap::new());
}

// A ranking's length: readings are kept while it stands, and dropped with the outermost.
#[must_use = "the memo lasts only while the scope is held"]
pub struct Scope(());

impl Scope {
    // A scope begun on this thread.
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

// The reading `what` of `at`: kept from its first `read` while a [`Scope`] stands, `read` each time otherwise.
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

// GUARD_EDIT_OK: feature 491 T36 - a new operation: one ranking's reads of the switch record and the coordinator's tree kept
// Whether the knob `name` of `clone`'s switch record reads `word`; false where it cannot be read. Kept a ranking (491 T36): one
// ranking of a scratch clone opened the record some 18 times and walked to its git common directory 11 (observed 2026-12-22, method:
// callgrind of one `builder_queue` test, 7 rankings).
pub fn knob_is(clone: &Path, name: &'static str, word: &str) -> bool {
    let read = || l7r_lane::tiers::value(clone, name).unwrap_or_default();
    kept(name, clone, read) == word
}

// [`knob_is`] of the record the repository whose git common directory is `common` reads ([`l7r_lane::tiers::clone_of`]).
pub fn shared_knob_is(common: &Path, name: &'static str, word: &str) -> bool {
    let clone = kept("switch home", common, || l7r_lane::tiers::clone_of(common));
    knob_is(&clone, name, word)
}

#[cfg(test)]
mod tests {
    use super::{kept, knob_is, shared_knob_is, Scope};
    use std::path::Path;

    // 470 T135: a reading is kept while a scope stands - an inner scope keeping the outer's - and read afresh outside one.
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

    // Would catch: a knob read from another tree's record or outliving its ranking, or one that cannot be read taken for a word.
    #[test]
    fn a_knob_is_read_once_a_ranking_and_afresh_after_it() {
        let dir = l7r_base::tempdir::TempDir::new("memo-knob");
        let clone = dir.path().join("clone");
        let common = clone.join(".git");
        std::fs::create_dir_all(clone.join("docs/settings")).unwrap();
        std::fs::create_dir_all(&common).unwrap();
        let set = |word: &str| {
            let text = format!("{{\"start-base\": {{\"state\": \"{word}\"}}}}");
            std::fs::write(clone.join(l7r_lane::switches::FILE), text).unwrap();
        };
        let name = l7r_lane::tiers::START_BASE;
        let both = |word: &str| {
            [
                knob_is(&clone, name, word),
                shared_knob_is(&common, name, word),
            ]
        };
        set("develop");
        assert_eq!(both("develop"), [true, true]);
        {
            let _ranking = Scope::begin();
            assert_eq!(both("develop"), [true, true]);
            set("origin");
            assert_eq!(both("develop"), [true, true]);
        }
        assert_eq!(both("develop"), [false, false]);
        set("no such base");
        assert_eq!(both("no such base"), [false, false]);
    }
}
