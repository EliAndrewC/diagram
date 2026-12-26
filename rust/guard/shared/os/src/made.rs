// WHAT A READING MADE OF A COMMIT, KEPT TILL IT ENDS. One ranking parsed the 1,150 task files of `staging` and `develop` seven times, once for
// each asker (S1810, 2026-12-25). So while a [`crate::ref_tips::Reading`] stands on a thread, what a reader makes of a commit is made once. A
// commit's id names its content, so an answer cannot go stale; it is dropped with the outermost reading because it is large, and the lane's
// runner lives for days. Outside a reading, and for a name that is no whole id, it is made each time.

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

type Made = HashMap<(&'static str, String), Rc<dyn Any>>;

thread_local! {
    // By the reader's own word and the commit's id.
    static MADE: RefCell<Made> = RefCell::default();
}

// What `make` gives as the reader `what`'s of the commit `at`, and whether it may be kept: what was made over a git that failed may not.
pub fn of_commit<T: 'static>(
    what: &'static str,
    at: &str,
    make: impl FnOnce() -> (T, bool),
) -> Rc<T> {
    let key = (what, at.to_owned());
    let kept = MADE.with_borrow(|m| m.get(&key).cloned());
    if let Some(kept) = kept.and_then(|k| k.downcast().ok()) {
        return kept;
    }
    let (made, good) = make();
    let made = Rc::new(made);
    let whole = at.len() >= 40 && at.bytes().all(|b| b.is_ascii_hexdigit());
    if good && whole && crate::ref_tips::standing() {
        MADE.with_borrow_mut(|m| m.insert(key, Rc::clone(&made) as Rc<dyn Any>));
    }
    made
}

// The outermost reading's end.
pub(crate) fn end() {
    drop(MADE.take());
}

#[cfg(test)]
mod tests {
    use super::of_commit;
    use crate::ref_tips::Reading;
    use std::cell::Cell;

    // Would catch: a commit's files parsed for each asker, an answer held past its reading, one kept of a branch's name, which may move, and
    // one kept that was made over a git that failed.
    #[test]
    fn a_commit_is_read_once_a_reading() {
        let made = Cell::new(0);
        let ask = |at: &str, good| {
            *of_commit("test", at, || {
                made.set(made.get() + 1);
                (made.get(), good)
            })
        };
        let id = "a".repeat(40);
        assert_eq!((ask(&id, true), ask(&id, true)), (1, 2));
        let outer = Reading::begin();
        assert_eq!((ask(&id, false), ask(&id, true), ask(&id, true)), (3, 4, 4));
        drop(Reading::begin());
        assert_eq!(ask(&id, true), 4, "an inner reading's end keeps it");
        assert_eq!(
            (ask("refs/heads/x", true), ask("refs/heads/x", true)),
            (5, 6)
        );
        drop(outer);
        let _next = Reading::begin();
        assert_eq!(ask(&id, true), 7);
    }
}
