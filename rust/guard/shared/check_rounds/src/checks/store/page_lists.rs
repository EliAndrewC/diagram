// The edits a page's checks have proposed in its round (`edits`, by page) and the footnotes they flagged (`flags`, by note), kept a file a
// page under [`PAGE_LISTS`], since only a call on the page reads them.
//
// A round resets its page's edits and a footnote that passes loses its flag, so these lists are replaced whole where `readings` are only
// added to. The call that judges or changes a page's lists takes them from its file first ([`take_lists`]), which notes the page under
// [`TAKEN`]. [`file_lists`] writes a page taken as the state then holds it, and joins what the state holds of any other page (an earlier
// build's, or one whose file could not be written) to its file's.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::page_file;
use crate::checks::fixloop::note_page;
use crate::checks::{empty, load, map_mut, save};

// The directory of the pages' files.
pub(crate) const PAGE_LISTS: &str = "check-rounds";
const KEYS: [&str; 2] = ["edits", "flags"];
// The pages whose lists the state holds whole for this call; it never reaches the disk.
const TAKEN: &str = "lists_taken";

// `subject`'s file of lists beside the state at `path`.
pub(crate) fn lists_path(path: &Path, subject: &str) -> PathBuf {
    page_file(path, PAGE_LISTS, subject)
}

// Each entry of `from`'s two lists that `to` has none of put into it.
fn join(to: &mut Value, mut from: Value) {
    for key in KEYS {
        for (name, value) in std::mem::take(map_mut(&mut from, key)) {
            map_mut(to, key).entry(name).or_insert(value);
        }
    }
}

// The lists of `subjects` put into `state`, for a call that judges by them or changes them.
pub(crate) fn take_lists(path: &Path, state: &mut Value, subjects: &[String]) {
    for s in subjects {
        if map_mut(state, TAKEN)
            .insert(s.clone(), json!(true))
            .is_none()
        {
            join(state, load(&lists_path(path, s)));
        }
    }
}

// The pages a call has taken, for a state read afresh to take them too.
pub(crate) fn taken(state: &Value) -> Vec<String> {
    let pages = state.get(TAKEN).and_then(Value::as_object);
    pages.into_iter().flat_map(|m| m.keys().cloned()).collect()
}

// The lists in `state` moved to their pages' files, the state's lock held by the caller. A file that says the same already is not
// written; the lists of a page whose file cannot be written stay in the state.
pub(super) fn file_lists(path: &Path, state: &mut Value) {
    let whole: BTreeSet<String> = taken(state).into_iter().collect();
    let mut pages: BTreeMap<String, Value> = whole.iter().map(|s| (s.clone(), empty())).collect();
    for key in KEYS {
        for (name, value) in std::mem::take(map_mut(state, key)) {
            let page = if key == "flags" {
                note_page(&name)
            } else {
                name.clone()
            };
            let lists = pages.entry(page).or_insert_with(empty);
            map_mut(lists, key).insert(name, value);
        }
    }
    for (subject, mut lists) in pages {
        let file = lists_path(path, &subject);
        let was = load(&file);
        if !whole.contains(&subject) {
            join(&mut lists, was.clone());
        }
        if lists != was && save(&file, &lists).is_err() {
            join(state, lists);
        }
    }
    if let Some(m) = state.as_object_mut() {
        m.retain(|k, v| {
            k != TAKEN
                && !(KEYS.contains(&k.as_str()) && v.as_object().is_some_and(|l| l.is_empty()))
        });
    }
}

#[cfg(test)]
mod tests;
