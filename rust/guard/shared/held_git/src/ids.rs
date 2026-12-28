// The ids of the texts this thread has asked for, each worked out once: SHA-1 is built unoptimized in a test, and a repository's few texts
// are named again by nearly every command: a file looked for by its id has every file held asked for its own, a third of the instructions of
// a test of the tier while each was worked out again (S2348). A text's id never changes, so nothing kept here can go stale.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Default)]
struct Ids {
    // each text with its id, under its length: two texts are compared only where they are as long
    of: HashMap<usize, Vec<(Rc<str>, String)>>,
    texts: HashMap<String, Rc<str>>,
    // how many were worked out
    #[cfg(test)]
    made: usize,
}

thread_local! {
    static IDS: RefCell<Ids> = RefCell::default();
}

// The id of `text`, `make`'s the first time it is asked.
pub(super) fn of(text: &str, make: impl FnOnce() -> String) -> String {
    IDS.with_borrow_mut(|ids| {
        let alike = ids.of.entry(text.len()).or_default();
        if let Some((_, id)) = alike.iter().find(|(t, _)| **t == *text) {
            return id.clone();
        }
        let (id, text) = (make(), Rc::<str>::from(text));
        alike.push((Rc::clone(&text), id.clone()));
        ids.texts.insert(id.clone(), text);
        #[cfg(test)]
        {
            ids.made += 1;
        }
        id
    })
}

// The text whose id is `id`, where this thread worked it out.
pub(super) fn text(id: &str) -> Option<Rc<str>> {
    IDS.with_borrow(|ids| ids.texts.get(id).cloned())
}

// How many ids this thread worked out.
#[cfg(test)]
pub(super) fn made() -> usize {
    IDS.with_borrow(|ids| ids.made)
}
