// WHAT A HAND-IN'S MESSAGE COMPLETES (461 T247, moved here by 477 T27): the one reading of a commit message's `Completes:` and
// `Leaves open:` lines (464 T69's account of a measurement), shared by every reader that asks which of a hand-in's tasks are done -
// the landing's tick and the lane's (`l7r_gate_land`'s `hand_in_completed`, re-exported from here) and `make builder-next`'s owed
// tick ([`super::on_main::owed`]). Why one: the lane's owed tick (477 T24) read these lines and builder-next's did not, so a task a
// measurement left open was listed owed its tick with a `make tick` line the lane rightly never made.
// GUARD_EDIT_OK: feature 477 T27 - the Completes:/Leaves open: reading moved here so builder-next and the lane share it

// The line naming what a hand-in completes (`Completes: T92`).
pub const COMPLETES: &str = "Completes:";
// The line naming what it leaves open, and the task its rest was filed as (`Leaves open: T148 -> T206`).
pub const LEAVES: &str = "Leaves open:";

// GUARD_EDIT_OK: feature 477 T161 - a late note's lettered box (T07a) is read as a task here too
// The task ids (`T<n>` or a late note's `T<n><letter>`, [`l7r_base::py_text::is_task`]; a `<feature>:` prefix dropped) of
// `text`, in order.
#[must_use]
pub fn ids(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == ':'))
        .map(|w| w.rsplit(':').next().unwrap_or(w))
        .filter(|w| l7r_base::py_text::is_task(w))
        .map(str::to_owned)
        .collect()
}

// Those of `tasks` (each `T<n>` or `<feature>:T<n>`) a hand-in whose commit says `message` completes, in order (461 T247): every
// one where the message has neither line (a fix's hand-in: the done line's tasks, as before); else each a `Completes:` line names
// and no `Leaves open:` line does - a task on both (part done, its rest filed) stays open. Why: a tick made from a done line alone
// (the lane's of a hand-in main reached by another route, 461 T235, and the direct route's, T233) ticked 461 T198 and T202 from
// 22a0b96ac6's done line (336b688000), a measurement that completed neither; a tick follows the `Completes:` line. Each id, of
// `tasks` and of the two lines, is read with its own feature ([`owned`]; a bare id `feature`'s, the hand-in's). Why (477 T275):
// matched bare, `Completes: T5` on a hand-in of `462 T5,464:T5` ticked both, and `Leaves open: T5` kept both open.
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
            let (f, id) = l7r_base::names::own(feature, t);
            let t = (f.to_owned(), id.to_owned());
            !said || (done.contains(&t) && !left.contains(&t))
        })
        .cloned()
        .collect()
}

// GUARD_EDIT_OK: feature 477 T261 - a Leaves open: line's filed rest read as the task's queue wait
// GUARD_EDIT_OK: feature 477 T271 (review f424 of lane-363) - each side's feature kept, not dropped
// Each `Leaves open: <task> -> <filed>` line of `message` (`make builder-done`'s form, 464 T69): the tasks before its `->` with the
// tasks after it, the task its rest was filed as (`Leaves open: T250 -> T254`), each id with its own feature: a `<feature>:` prefix
// kept, a bare id `feature`'s, the hand-in's ([`l7r_base::names::own`]). A line with no `->` (prose: `T198's rerun - filed as 461
// T242`) names no rest: none is read from it. Why its feature (477 T271, review f424 of lane-363): read bare, `-> 461:T206` was looked up as the hand-in's own feature's T206, an unrelated task.
#[must_use]
pub fn rests(message: &str, feature: &str) -> Vec<(Vec<Task>, Vec<Task>)> {
    message
        .lines()
        .filter_map(|l| l.trim().strip_prefix(LEAVES)?.split_once("->"))
        .map(|(tasks, filed)| (owned(tasks, feature), owned(filed, feature)))
        .filter(|(tasks, filed)| !tasks.is_empty() && !filed.is_empty())
        .collect()
}

// GUARD_EDIT_OK: feature 477 T298 - a task left open is done once every rest it was filed as is closed; no guard loosened
// THE RESTS OF `task` THAT `message` LEAVES IT OPEN TO, EVERY ONE CLOSED (477 T298): where each `Leaves open:` line naming `task`
// names a rest with `->` ([`rests`], a bare id `feature`'s) and none of those rests is open by `is_open` (ticked, or withdrawn -
// `make task-withdraw` ticks its box), the rests, in order; none where no line leaves it open, a line names it with no rest
// (prose: nothing filed carries it), or a rest is open still. The hand-in's own check (`l7r_gate_land_hand_in`'s `hand_in/completes.rs`)
// refuses a rest that names no open task when it is handed in, so a rest not open here was closed since, never a typo. Why (the
// 2026-12-09 case): 477 T01's hand-in said `Leaves open: T01 -> T270`, T270 was withdrawn moot, and T01 stayed open - nothing
// read it done - until the session ticked it by hand.
#[must_use]
pub fn closed_rests(
    feature: &str,
    task: &Task,
    message: &str,
    is_open: &dyn Fn(&Task) -> bool,
) -> Option<Vec<Task>> {
    let naming = message
        .lines()
        .filter_map(|l| l.trim().strip_prefix(LEAVES))
        .filter(|l| {
            let left = l.split_once("->").map_or(*l, |(t, _)| t);
            owned(left, feature).contains(task)
        })
        .count();
    let with_rest: Vec<(Vec<Task>, Vec<Task>)> = rests(message, feature)
        .into_iter()
        .filter(|(tasks, _)| tasks.contains(task))
        .collect();
    let filed: Vec<Task> = with_rest
        .iter()
        .flat_map(|(_, f)| f.iter().filter(|f| *f != task).cloned())
        .collect();
    (naming > 0 && naming == with_rest.len() && !filed.is_empty() && !filed.iter().any(is_open))
        .then_some(filed)
}

// A task with its feature: `("461", "T206")`.
pub type Task = (String, String);

// The task ids of `text` as [`ids`] reads them, each with its own feature ([`l7r_base::names::own`]; a bare id `feature`'s).
// GUARD_EDIT_OK: feature 477 T275 - made public for the hand-in's account check, which reads the same way
// GUARD_EDIT_OK: feature 499 T49 - a `499 T46` id read as 499's, as `make task-add` prints a successor's filing; no guard loosened
// A bare id standing right after a feature number of its own (`-> 499 T46`, a word of three digits or more, a space between) is that
// feature's. Why (499 T49): `make task-add` files a capped feature's rest in its successor and says `499 T46`; read bare, 497 T51's
// `Leaves open: T51 -> 499 T46` was looked for as 497's T46 and refused.
#[must_use]
pub fn owned(text: &str, feature: &str) -> Vec<Task> {
    let mut out = Vec::new();
    let mut number: Option<&str> = None;
    for chunk in text.split_whitespace() {
        let words = chunk
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == ':'))
            .filter(|w| !w.is_empty());
        for (i, w) in words.enumerate() {
            let (f, t) = l7r_base::names::own(feature, w);
            let f = number.filter(|_| i == 0 && !w.contains(':')).unwrap_or(f);
            if l7r_base::py_text::is_task(t) {
                out.push((f.to_owned(), t.to_owned()));
            }
        }
        number = (chunk.len() >= 3 && chunk.bytes().all(|b| b.is_ascii_digit())).then_some(chunk);
    }
    out
}

#[cfg(test)]
mod tests;
