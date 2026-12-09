//! WHAT A HAND-IN'S MESSAGE COMPLETES (461 T247, moved here by 477 T27): the one reading of a commit message's `Completes:` and
//! `Leaves open:` lines (464 T69's account of a measurement), shared by every reader that asks which of a hand-in's tasks are done -
//! the landing's tick and the lane's (`l7r_gate_land`'s `hand_in_completed`, re-exported from here) and `make builder-next`'s owed
//! tick ([`super::on_main::owed`]). Why one: the lane's owed tick (477 T24) read these lines and builder-next's did not, so a task a
//! measurement left open was listed owed its tick with a `make tick` line the lane rightly never made.
// GUARD_EDIT_OK: feature 477 T27 - the Completes:/Leaves open: reading moved here so builder-next and the lane share it

/// The line naming what a hand-in completes (`Completes: T92`).
pub const COMPLETES: &str = "Completes:";
/// The line naming what it leaves open, and the task its rest was filed as (`Leaves open: T148 -> T206`).
pub const LEAVES: &str = "Leaves open:";

// GUARD_EDIT_OK: feature 477 T161 - a late note's lettered box (T07a) is read as a task here too
/// The task ids (`T<n>` or a late note's `T<n><letter>`, [`crate::builder_queue::is_task`]; a `<feature>:` prefix dropped) of
/// `text`, in order.
#[must_use]
pub fn ids(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == ':'))
        .map(|w| w.rsplit(':').next().unwrap_or(w))
        .filter(|w| crate::builder_queue::is_task(w))
        .map(str::to_owned)
        .collect()
}

/// Those of `tasks` (each `T<n>` or `<feature>:T<n>`) a hand-in whose commit says `message` completes, in order (461 T247): every
/// one where the message has neither line (a fix's hand-in: the done line's tasks, as before); else each a `Completes:` line names
/// and no `Leaves open:` line does - a task on both (part done, its rest filed) stays open. Why: a tick made from a done line alone
/// (the lane's of a hand-in main reached by another route, 461 T235, and the direct route's, T233) ticked 461 T198 and T202 from
/// 22a0b96ac6's done line (336b688000), a measurement that completed neither; a tick follows the `Completes:` line. Each id, of
/// `tasks` and of the two lines, is read with its own feature ([`owned`]; a bare id `feature`'s, the hand-in's). Why (477 T275):
/// matched bare, `Completes: T5` on a hand-in of `462 T5,464:T5` ticked both, and `Leaves open: T5` kept both open.
// GUARD_EDIT_OK: feature 477 T275 - each id matched with its own feature, not bare; no guard loosened
#[must_use]
pub fn ticked(feature: &str, tasks: &[String], message: &str) -> Vec<String> {
    let (mut done, mut left, mut said) = (Vec::new(), Vec::new(), false);
    for line in message.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix(COMPLETES) {
            done.extend(owned(rest, feature));
            said = true;
        } else if let Some(rest) = line.strip_prefix(LEAVES) {
            left.extend(owned(rest, feature));
            said = true;
        }
    }
    tasks
        .iter()
        .filter(|t| {
            let (f, id) = crate::lane_log::own(feature, t);
            let t = (f.to_owned(), id.to_owned());
            !said || (done.contains(&t) && !left.contains(&t))
        })
        .cloned()
        .collect()
}

// GUARD_EDIT_OK: feature 477 T261 - a Leaves open: line's filed rest read as the task's queue wait
// GUARD_EDIT_OK: feature 477 T271 (review f424 of lane-363) - each side's feature kept, not dropped
/// Each `Leaves open: <task> -> <filed>` line of `message` (`make builder-done`'s form, 464 T69): the tasks before its `->` with the
/// tasks after it, the task its rest was filed as (`Leaves open: T250 -> T254`), each id with its own feature: a `<feature>:` prefix
/// kept, a bare id `feature`'s, the hand-in's ([`crate::lane_log::own`]). A line with no `->` (prose: `T198's rerun - filed as 461
/// T242`) names no rest: none is read from it. Why its feature (477 T271, review f424 of lane-363): read bare, `-> 461:T206` was looked up as the hand-in's own feature's T206, an unrelated task.
#[must_use]
pub fn rests(message: &str, feature: &str) -> Vec<(Vec<Task>, Vec<Task>)> {
    message
        .lines()
        .filter_map(|l| l.trim().strip_prefix(LEAVES)?.split_once("->"))
        .map(|(tasks, filed)| (owned(tasks, feature), owned(filed, feature)))
        .filter(|(tasks, filed)| !tasks.is_empty() && !filed.is_empty())
        .collect()
}

/// A task with its feature: `("461", "T206")`.
pub type Task = (String, String);

/// The task ids of `text` as [`ids`] reads them, each with its own feature ([`crate::lane_log::own`]; a bare id `feature`'s).
// GUARD_EDIT_OK: feature 477 T275 - made public for the hand-in's account check, which reads the same way
#[must_use]
pub fn owned(text: &str, feature: &str) -> Vec<Task> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == ':'))
        .map(|w| crate::lane_log::own(feature, w))
        .filter(|(_, t)| crate::builder_queue::is_task(t))
        .map(|(f, t)| (f.to_owned(), t.to_owned()))
        .collect()
}

#[cfg(test)]
mod tests;
