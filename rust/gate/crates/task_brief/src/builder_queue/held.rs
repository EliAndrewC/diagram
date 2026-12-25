// THE WAITS THAT ARE STATUS, given to `make queue-add WAITS=`: the GM's answer, a lane batch, the session. They change while the task
// stays what it is, so they are taken out of the entry and set as a hold beside the pool (`pool_hold::on`), and no tracked file says
// them. A wait on a task, and `alone`, are what the task is and stay in its line.

use std::path::Path;

use l7r_lane::pool_hold::on::SESSION;
use l7r_queue::builder_queue as queue;

use super::open;
use crate::builder_tree::Pool;

// `entry`'s words of the GM, the lane and the session, taken out of it, each as a hold's condition; a bare `GM` by the row of the open
// question that names its task, which `waits::refused` has found.
pub(super) fn taken(p: &Pool, key: &str, entry: &mut queue::Entry) -> Vec<String> {
    let mut out: Vec<String> = queue::gm::asked(&p.clone, key, entry)
        .map(|q| format!("GM:{q}"))
        .into_iter()
        .collect();
    out.extend(entry.lane.iter().map(|id| format!("lane:{id}")));
    out.extend(entry.session.then(|| SESSION.to_owned()));
    (entry.gm, entry.gm_row, entry.lane, entry.session) = Default::default();
    out
}

// The hold of `entry`'s tasks on `words`, its reason the entry's note where it has one; what was done, "" with no word.
//
// # Errors
// Why the hold is refused (`pool_hold::on::set`).
pub(super) fn set(
    p: &Pool,
    key: &str,
    entry: &queue::Entry,
    words: &[String],
) -> Result<String, String> {
    if words.is_empty() {
        return Ok(String::new());
    }
    let names: Vec<String> = entry.tasks.iter().map(|t| format!("{key} {t}")).collect();
    let reason = if entry.note.is_empty() {
        "its wait, make queue-add"
    } else {
        &entry.note
    };
    let utc = l7r_gate_core::record::repo::utc_now();
    let said = crate::pool_hold::on::set(p, &names, words, (reason, &utc))?;
    Ok(format!("queue-add: {said}"))
}

// Whether `entry`, its status taken out, leaves the queue nothing to write: an entry open already with nothing more to add to it, or a
// new one that names its task alone.
pub(super) fn says_nothing(p: &Pool, dir: &Path, at: &str, entry: &queue::Entry) -> bool {
    if open::stands(p, dir, entry) {
        return open::amended(p, dir, at, entry).is_none();
    }
    let plain = queue::Entry {
        line: entry.line,
        ordinal: entry.ordinal,
        note: entry.note.clone(),
        tasks: entry.tasks.clone(),
        kind: "fix".to_owned(),
        ..queue::Entry::default()
    };
    *entry == plain
}
