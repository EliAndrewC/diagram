//! A TASK LINE'S LANDING CLAUSE AND ITS DAY (477 T526, moved out of `set_down_hooks.rs` under the file-scale bar): the one reading of a
//! `(waits: ...)` landing clause, which the hook's `waits` and the builders' queue (`builder_queue/lined.rs`) both ask.
// GUARD_EDIT_OK: feature 477 T526 - the day reading's own file

use std::path::Path;

use super::{landings, now, Lands, DAY_MICROS, ID, LANDS, WAITS};

// GUARD_EDIT_OK: feature 477 T526 - the landing clause's reading split out, its day form shared with the builders' queue
/// A line's `(waits: ...)` clause that is a landing (`WAITS`, `LANDS`): whether it is a day after it, and the test of a task id it
/// names - one task by its id, a range by every number in it, whatever its letter.
pub(crate) fn landing(title: &str) -> Option<(bool, impl Fn(&str) -> bool)> {
    let when = WAITS.captures(title).ok().flatten()?[1].trim().to_owned();
    let c = LANDS.captures(&when).ok().flatten()?;
    let num = |s: &str| s.parse::<u64>().unwrap_or_default();
    let (lo, letter, hi) = (
        num(&c[2]),
        c[3].to_owned(),
        c.get(4).map(|m| num(m.as_str())),
    );
    let named = move |t: &str| {
        ID.captures(t).ok().flatten().is_some_and(|i| {
            let n = num(&i[1]);
            hi.map_or(n == lo && i[2] == letter, |hi| (lo..=hi).contains(&n))
        })
    };
    Some((c.get(1).is_some(), named))
}

// GUARD_EDIT_OK: feature 477 T526 - the day form shared with the builders' queue
/// A DAY-AFTER CLAUSE STILL WITHIN ITS DAY (477 T526): `title`'s `(waits: a full day after ...)` clause, its tasks' latest landing in
/// `feature`'s event log less than a day ago - whatever their boxes say, which the caller reads by its own rules (the builders' queue
/// joins the clause's tasks to an entry's `waits=`, `builder_queue/lined.rs`). False for any other line; `lands` read once a ranking.
///
/// # Errors
/// An event log that cannot be read.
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

/// Is `now` less than a day past the latest landing in `feature`'s event log of a task `named` names?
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
