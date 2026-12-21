// A WAIT CLAUSE'S DAY (477 T526, moved out of `set_down_hooks.rs` under the file-scale bar): the day after a landing that a `(waits: a
// full day after ...)` clause names, the clause read by `l7r_records::features::waits` (494 T60).
// GUARD_EDIT_OK: feature 477 T526 - the day reading's own file

use std::path::Path;

use l7r_records::features::waits::landing;

use super::{landings, now, Lands, DAY_MICROS};

// GUARD_EDIT_OK: feature 477 T526 - the day form shared with the builders' queue
// A DAY-AFTER CLAUSE STILL WITHIN ITS DAY (477 T526): `title`'s `(waits: a full day after ...)` clause, its tasks' latest landing in
// `feature`'s event log less than a day ago - whatever their boxes say, which the caller reads by its own rules (the builders' queue
// joins the clause's tasks to an entry's `waits=`, `builder_queue/lined.rs`). False for any other line; `lands` read once a ranking.
//
// # Errors
// An event log that cannot be read.
pub fn day_after_waits(
    root: &Path,
    feature: &str,
    title: &str,
    lands: &mut Lands,
) -> Result<bool, String> {
    match landing(title) {
        Some((true, named)) => within_day(root, feature, &named, lands),
        _ => Ok(false),
    }
}

// Is `now` less than a day past the latest landing in `feature`'s event log of a task `named` names?
pub(super) fn within_day(
    root: &Path,
    feature: &str,
    named: &dyn Fn(&str) -> bool,
    lands: &mut Lands,
) -> Result<bool, String> {
    if !lands.contains_key(feature) {
        lands.insert(feature.to_owned(), landings(root, feature)?);
    }
    let last = lands[feature]
        .iter()
        .filter(|(t, _)| named(t))
        .map(|(_, at)| *at)
        .max();
    let now = now();
    Ok(last.is_some_and(|at| now < at + DAY_MICROS))
}
