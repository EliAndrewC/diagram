// ONE RANKING'S MEMO: what the class walks read the same way several times in one ranking - the open features no queue names, the
// features' last starts, a feature's set-down hold - read once while a [`Scope`] stands. WHY: [`super::policy::ranked`] asks
// `readings`' walk several times (the performance class, the bugfix class, the unqueued features), and each walk by itself reads
// every feature's spec, the task-start log and every feature's arbiter log, a quarter of a ranking's work. Outside a scope nothing is
// kept: a caller of one walk reads afresh, and no long-lived process (the lane's runner) holds a stale reading past its ranking.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use l7r_os::ref_tips::Reading;

// A reading kept: what it is and where it was read, to the reading.
type Kept = HashMap<(&'static str, PathBuf), Box<dyn Any>>;

thread_local! {
    // How many scopes stand on this thread: a ranking inside a ranking keeps the outer one's memo.
    static DEPTH: Cell<usize> = const { Cell::new(0) };
    // Each reading kept, by what it is and where it was read.
    static KEPT: RefCell<Kept> = RefCell::new(HashMap::new());
}

// A ranking's length: readings are kept while it stands, and dropped with the outermost. Where a branch stands is asked anew by each, the
// inner too ([`Reading`] says why).
#[must_use = "the memo lasts only while the scope is held"]
pub struct Scope {
    _tips: Reading,
}

impl Scope {
    // A scope begun on this thread.
    pub fn begin() -> Self {
        DEPTH.set(DEPTH.get() + 1);
        Self {
            _tips: Reading::begin(),
        }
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

// The one reading of the lane's and the pool's logs under the git common directory `common` that all the askers of a [`Scope`] share; one of
// its own for each asker outside a scope. WHY: `make builder-next` asks the owed repairs, the runners' trees and the ranking one after
// another, and each parsed both logs and sorted their repairs again. A command that writes either log begins no scope around the write.
#[must_use]
pub fn reading(common: &Path) -> Rc<l7r_lane::lane_wake::Reading> {
    kept("the lane's reading", common, || {
        Rc::new(l7r_lane::lane_wake::Reading::new(common.to_path_buf()))
    })
}

// Whether the knob `name` of `clone`'s switch record reads `word`; false where it cannot be read. Kept a ranking, since one ranking
// asks for a knob many times, each a read of the record.
pub fn knob_is(clone: &Path, name: &'static str, word: &str) -> bool {
    let read = || l7r_lane_facts::knobs::value(clone, name).unwrap_or_default();
    kept(name, clone, read) == word
}

// [`knob_is`] of the record the repository whose git common directory is `common` reads ([`l7r_lane_facts::knobs::clone_of`]).
pub fn shared_knob_is(common: &Path, name: &'static str, word: &str) -> bool {
    let clone = kept("switch home", common, || {
        l7r_lane_facts::knobs::clone_of(common)
    });
    knob_is(&clone, name, word)
}

#[cfg(test)]
mod tests {
    use super::{kept, knob_is, reading, shared_knob_is, Rc, Scope};
    use std::path::Path;

    // A reading is kept while a scope stands - an inner scope keeping the outer's - and read afresh outside one.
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

    // Would catch: each asker of a command parsing the lane's logs for itself, or a reading outliving its scope and hiding a later line.
    #[test]
    fn the_askers_of_a_scope_share_one_reading_of_the_lane() {
        let dir = l7r_os::tempdir::TempDir::new("memo-reading");
        let common = dir.path();
        assert!(!Rc::ptr_eq(&reading(common), &reading(common)));
        let command = Scope::begin();
        let first = reading(common);
        {
            let _ranking = Scope::begin();
            assert!(Rc::ptr_eq(&first, &reading(common)));
        }
        assert!(!Rc::ptr_eq(&first, &reading(&common.join("other"))));
        drop(command);
        let _next = Scope::begin();
        assert!(!Rc::ptr_eq(&first, &reading(common)));
    }

    // Would catch: a ranking whose reads each ask git where `staging` stands, and one given the answer of the walk it is made in, older
    // than the print of the refs it is kept under.
    #[test]
    fn a_ranking_asks_where_staging_stands_once_and_for_itself() {
        let clone = l7r_os::testkit::clone_at("memo-tips");
        let git = |args: &[&str]| crate::builder_queue::facts::git_ok(&clone, args).unwrap();
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let commit = ["commit", "-q", "--allow-empty", "-m", "more"];
        let moved = || {
            git(&[&who[..], &commit[..]].concat());
            git(&["update-ref", l7r_text::names::STAGING, "HEAD"]);
            git(&["rev-parse", "HEAD"]).trim().to_owned()
        };
        let tip = || l7r_os::ref_tips::id(&clone, l7r_text::names::STAGING).unwrap();
        let first = moved();
        let walk = Scope::begin();
        assert_eq!(tip(), first);
        let second = moved();
        assert_eq!(tip(), first);
        let ranking = Scope::begin();
        assert_eq!(tip(), second);
        drop(ranking);
        assert_eq!(tip(), first);
        drop(walk);
        assert_eq!(tip(), second);
    }

    // Would catch: a knob read from another tree's record or outliving its ranking, or one that cannot be read taken for a word.
    #[test]
    fn a_knob_is_read_once_a_ranking_and_afresh_after_it() {
        let dir = l7r_os::tempdir::TempDir::new("memo-knob");
        let clone = dir.path().join("clone");
        let common = clone.join(".git");
        std::fs::create_dir_all(clone.join("docs/settings")).unwrap();
        std::fs::create_dir_all(&common).unwrap();
        let set = |word: &str| {
            let text = format!("{{\"hand-in-base\": {{\"state\": \"{word}\"}}}}");
            std::fs::write(clone.join(l7r_lane_facts::switches::FILE), text).unwrap();
        };
        let name = l7r_lane_facts::knobs::HAND_IN_BASE;
        let both = |word: &str| {
            [
                knob_is(&clone, name, word),
                shared_knob_is(&common, name, word),
            ]
        };
        set("staged");
        assert_eq!(both("staged"), [true, true]);
        {
            let _ranking = Scope::begin();
            assert_eq!(both("staged"), [true, true]);
            set("origin");
            assert_eq!(both("staged"), [true, true]);
        }
        assert_eq!(both("staged"), [false, false]);
        set("no such base");
        assert_eq!(both("no such base"), [false, false]);
    }
}
