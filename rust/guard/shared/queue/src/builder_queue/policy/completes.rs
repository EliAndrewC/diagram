// WHAT A HAND-IN'S MESSAGE COMPLETES: the one reading of a commit message's `Completes:` and `Leaves open:` lines, in which a
// measurement says which of its tasks it finished. Every reader that asks which of a hand-in's tasks are done shares it - the
// landing's tick (`l7r_gate_land_hand_in::completed`, re-exported from here) and `make builder-next`'s owed tick
// ([`super::on_main::owed`]) - since two readings that differ would name a task owed a tick that nothing makes.

// The line naming what a hand-in completes (`Completes: T92`).
pub const COMPLETES: &str = "Completes:";
// The line naming what it leaves open, and the task its rest was filed as (`Leaves open: T148 -> T206`).
pub const LEAVES: &str = "Leaves open:";

// The task ids (`T<n>`, or `T<n><letter>` as a late note's box is lettered, [`l7r_base::py_text::is_task`]; a `<feature>:` prefix
// dropped) of `text`, in order.
#[must_use]
pub fn ids(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == ':'))
        .map(|w| w.rsplit(':').next().unwrap_or(w))
        .filter(|w| l7r_base::py_text::is_task(w))
        .map(str::to_owned)
        .collect()
}

// Those of `tasks` (each `T<n>` or `<feature>:T<n>`) a hand-in whose commit says `message` completes, in order: every one where
// the message has neither line, as a fix's has not; else each a `Completes:` line names and no `Leaves open:` line does, so a
// task on both (part done, its rest filed) stays open. A tick made from the done line alone would tick a measurement's task that
// its hand-in did not complete. Each id, of `tasks` and of the two lines, is read with its own feature ([`owned`]; a bare id is
// `feature`'s, the hand-in's): matched bare, `Completes: T5` on a hand-in of `462 T5,464:T5` would tick both.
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

// Each `Leaves open: <task> -> <filed>` line of `message` (`make builder-done`'s form): the tasks before its `->` with the tasks
// after it, the ones its rest was filed as (`Leaves open: T250 -> T254`). Each id has its own feature: a `<feature>:` prefix is
// kept, and a bare id is `feature`'s, the hand-in's ([`l7r_base::names::own`]); read without it, `-> 461:T206` would be looked up
// as an unrelated task of the hand-in's feature. A line with no `->` (prose: `T198's rerun - filed as 461 T242`) names no rest,
// and none is read from it.
#[must_use]
pub fn rests(message: &str, feature: &str) -> Vec<(Vec<Task>, Vec<Task>)> {
    message
        .lines()
        .filter_map(|l| l.trim().strip_prefix(LEAVES)?.split_once("->"))
        .map(|(tasks, filed)| (owned(tasks, feature), owned(filed, feature)))
        .filter(|(tasks, filed)| !tasks.is_empty() && !filed.is_empty())
        .collect()
}

// THE RESTS OF `task` THAT `message` LEAVES IT OPEN TO, EVERY ONE CLOSED: where each `Leaves open:` line naming `task` names a
// rest with `->` ([`rests`], a bare id `feature`'s) and none of those rests is open by `is_open` (ticked, or withdrawn - `make
// task-withdraw` ticks its box), the rests, in order; none where no line leaves it open, a line names it with no rest (prose:
// nothing filed carries it), or a rest is open still. The hand-in's own check (`l7r_gate_land_hand_in`'s `hand_in/completes.rs`)
// refuses a rest that names no open task when it is handed in, so a rest not open here was closed since, never a typo. Without
// this reading a task whose rest was withdrawn would stay open until someone ticked it by hand.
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

// The task ids of `text` as [`ids`] reads them, each with its own feature ([`l7r_base::names::own`]; a bare id `feature`'s). A
// bare id standing right after a feature number of its own (`-> 499 T46`, a word of three digits or more, a space between) is
// that feature's: `make task-add` files a capped feature's rest in its successor and prints it so.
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
