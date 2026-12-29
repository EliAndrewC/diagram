// A WAIT CLAUSE'S DAY: the day after a landing that a `(waits: a full day after ...)` clause names, the clause read by
// `karo_records::features::waits`.

use std::path::Path;

use karo_records::features::waits::{landing, until};

use super::{landings, now, Lands, DAY_MICROS};

// Whether `title`'s `(waits: a full day after ...)` clause is still within its day: its tasks' latest landing in `feature`'s event
// log is less than a day ago. The tasks' boxes are not asked: the caller reads them by its own rules (the builders' queue joins the
// clause's tasks to an entry's `waits=`, `builder_queue/lined.rs`). False for any other line; `lands` is read once a ranking.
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

// A TIME STILL AHEAD: the UTC time `title`'s `(waits: <time>)` clause names, where the clock has not reached it; none for any
// other line. The ranking under way is kept no later than it (`policy::kept::lapses_at`), so the wait ends by itself.
#[must_use]
pub fn until_waits(title: &str) -> Option<String> {
    let at = until(title)?;
    let ahead = now() < i64::try_from(at).ok()?.saturating_mul(1_000_000);
    ahead.then(|| {
        crate::builder_queue::policy::kept::lapses_at(at);
        karo_os::iso::utc(at)
    })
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
    let Some(ends) = last.map(|at| at + DAY_MICROS).filter(|end| now() < *end) else {
        return Ok(false);
    };
    // the ranking under way is kept no later than the day's end
    let secs = u64::try_from(ends / 1_000_000).unwrap_or_default();
    crate::builder_queue::policy::kept::lapses_at(secs);
    Ok(true)
}
