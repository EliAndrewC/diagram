// The edits a page's checks have proposed in its round (`edits`, by page), kept a file a page under [`PAGE_LISTS`], since only a call on
// the page reads them.
//
// A round resets its page's edits, so this list is replaced whole where `readings` are only added to. The call that judges or changes a
// page's lists takes them from its file first ([`take_lists`]), which notes the page under [`TAKEN`]. [`file_lists`] writes each page
// the state then holds edits of, one taken or not (an earlier build's, or one whose file could not be written). What else a file holds
// stays in it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use super::page_file;
use crate::checks::{empty, load, map_mut, save};

// The directory of the pages' files.
pub(crate) const PAGE_LISTS: &str = "check-rounds";
const EDITS: &str = "edits";
// The pages whose lists the state holds whole for this call; it never reaches the disk.
const TAKEN: &str = "lists_taken";

// `subject`'s file of lists beside the state at `path`.
pub(crate) fn lists_path(path: &Path, subject: &str) -> PathBuf {
    page_file(path, PAGE_LISTS, subject)
}

// Each page's edits in `from` that `to` has none of put into it.
fn join(to: &mut Value, mut from: Value) {
    for (page, edits) in std::mem::take(map_mut(&mut from, EDITS)) {
        map_mut(to, EDITS).entry(page).or_insert(edits);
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

// The pages a call has taken.
fn taken(state: &Value) -> Vec<String> {
    let pages = state.get(TAKEN).and_then(Value::as_object);
    pages.into_iter().flat_map(|m| m.keys().cloned()).collect()
}

// The lists in `state` moved to their pages' files, the state's lock held by the caller. A file that says the same already is not
// written; the lists of a page whose file cannot be written stay in the state.
pub(super) fn file_lists(path: &Path, state: &mut Value) {
    let mut pages: BTreeMap<String, Value> =
        taken(state).into_iter().map(|s| (s, empty())).collect();
    for (page, edits) in std::mem::take(map_mut(state, EDITS)) {
        let lists = pages.entry(page.clone()).or_insert_with(empty);
        map_mut(lists, EDITS).insert(page, edits);
    }
    for (subject, mut lists) in pages {
        let file = lists_path(path, &subject);
        let was = load(&file);
        for (key, kept) in was.as_object().into_iter().flatten() {
            if key != EDITS {
                lists[key] = kept.clone();
            }
        }
        if lists != was && save(&file, &lists).is_err() {
            join(state, lists);
        }
    }
    if let Some(m) = state.as_object_mut() {
        m.retain(|k, v| k != TAKEN && !(k == EDITS && v.as_object().is_some_and(Map::is_empty)));
    }
}

#[cfg(test)]
mod tests;
