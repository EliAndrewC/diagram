// What the checks have read of each page and proposed on it, kept a file a page under [`READINGS`]: the sentences seen (`seen`), the
// notes read (`notes_read`) and the texts of the check's own EDITs (`own_edits`), each a list by unit, `<check>|<page>`.
//
// They would make up half the check state, and only a dispatch on the page reads them. So in the state these keys hold what a call has
// added and no more: [`file_readings`] adds it to the pages' files as the state is saved, and a dispatch asks for its own pages' lists by
// [`take_readings`]. Each list is a set, so an entry added twice stands there once: a call that stopped between the files and the state,
// or a build that still keeps the lists in the state, costs nothing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::page_file;
use crate::checks::rounds::extend_unique;
use crate::checks::{array_mut, load, map_mut, save};

// The directory of the pages' files.
pub(crate) const READINGS: &str = "check-readings";
const KEYS: [&str; 3] = ["seen", "own_edits", "notes_read"];

// `subject`'s file of readings beside the state at `path`.
pub(crate) fn readings_path(path: &Path, subject: &str) -> PathBuf {
    page_file(path, READINGS, subject)
}

// Every list of `from` added to `to`'s, key by key and unit by unit.
fn add(to: &mut Value, from: &Value) {
    for key in KEYS {
        let units = from.get(key).and_then(Value::as_object);
        for (unit, items) in units.into_iter().flatten() {
            extend_unique(array_mut(map_mut(to, key), unit), Some(items));
        }
    }
}

// The readings of `subjects` put into `state`, for a dispatch to judge by.
pub(crate) fn take_readings(path: &Path, state: &mut Value, subjects: &[String]) {
    for s in subjects {
        add(state, &load(&readings_path(path, s)));
    }
}

// The readings in `state` moved to their pages' files, the state's lock held by the caller. A file that has them all already is not
// written; those of a page whose file cannot be written stay in the state.
pub(super) fn file_readings(path: &Path, state: &mut Value) {
    let mut pages: BTreeMap<String, Value> = BTreeMap::new();
    for key in KEYS {
        for (unit, items) in std::mem::take(map_mut(state, key)) {
            let subject = unit.split_once('|').map_or(unit.as_str(), |(_, s)| s);
            let page = pages
                .entry(subject.to_owned())
                .or_insert_with(|| Value::Object(Map::new()));
            map_mut(page, key).insert(unit, items);
        }
    }
    for (subject, page) in pages {
        let file = readings_path(path, &subject);
        let was = load(&file);
        let mut all = was.clone();
        add(&mut all, &page);
        if all != was && save(&file, &all).is_err() {
            add(state, &page);
        }
    }
    if let Some(m) = state.as_object_mut() {
        m.retain(|k, v| {
            !KEYS.contains(&k.as_str()) || v.as_object().is_some_and(|u| !u.is_empty())
        });
    }
}

#[cfg(test)]
mod tests;
