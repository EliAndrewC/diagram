//! A MEASUREMENT HANDS IN NAMING WHAT IT COMPLETES (464 T69 (3); the GM 2026-11-29: "Are your process mistakes still things you need
//! to remember not to do ... If not that should be a task"). A hand-in's tasks are ticked by its landing, and `make builder-done`'s
//! `T=` must name every task the tree holds - so on 2026-11-29 461 T83 (its after-window NOT LIKE, the count not yet owed) and 461
//! T148 (its verdict ARISEN, its build owed) were ticked by the landing of measurements that completed neither, and T148's build was
//! filed by hand afterwards (461 T206) so its tick lost nothing.
//!
//! So a measurement's commit message accounts for EVERY task of the hand-in, one of two ways: on a `Completes:` line (the record
//! finishes it: `Completes: T92`), or on a `Leaves open:` line naming it and the OPEN task its rest was filed as with `make task-add`
//! (`Leaves open: T148 -> T206`), which carries the work the tick would otherwise lose. A task on neither line, or a `Leaves open:`
//! line naming no task of tasks.md still open beside it, refuses the hand-in, nothing committed. A decision: the account is asked of
//! the message, not by moving which tasks the landing ticks - the pool holds a tree for the whole `T=` and every landing ticks a done
//! line's tasks, so a declared rest filed as its own task is the algorithmically easier route that loses no work. The truth of a
//! `Completes:` is the tier review's to judge (it reads the record), never this check's.

use super::Asked;
// the one reading of the two lines (477 T27): `make builder-next`'s owed tick reads it too, so the two never disagree
pub use l7r_shared::builder_queue::policy::completes::ticked;
use l7r_shared::builder_queue::policy::completes::{ids, owned, COMPLETES, LEAVES};
use l7r_shared::lane_log::own;

/// The first task id `message` says work was filed as (`filed as T32-T39`, `Filed as 484 T39`, any case), or none (477 T217).
fn filed_as(message: &str) -> Option<String> {
    let low = message.to_ascii_lowercase();
    low.match_indices("filed as ").find_map(|(at, said)| {
        let next: Vec<&str> = message[at + said.len()..]
            .split_whitespace()
            .take(2)
            .collect();
        let first = ids(next.first()?).into_iter().next();
        first.or_else(|| {
            let feature = next.first()?.chars().all(|c| c.is_ascii_digit());
            ids(next.get(1)?).into_iter().next().filter(|_| feature)
        })
    })
}

/// Why a measurement's `message`, or another kind's that says work was filed as a task (477 T217: 484 T05's fix said its rest
/// was `filed as T32-T39` and was taken as completing T05), does not account for each of `tasks`, `open` saying whether a task id
/// is open in the feature's tasks.md; none where every task is accounted for, or for another kind saying nothing filed. Each id is
/// read with its own feature (`feature`'s where bare, 477 T275): `Completes: T5` accounts for a `462 T5,464:T5` hand-in's 462 T5
/// alone, as the landing's tick ([`ticked`]) reads it.
pub(super) fn refusal_of(
    kind: &str,
    feature: &str,
    tasks: &[String],
    message: &str,
    open: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let filed = filed_as(message);
    if kind != "measurement" && filed.is_none() {
        return None;
    }
    let (mut done, mut left, mut whys) = (Vec::new(), Vec::new(), Vec::new());
    for line in message.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix(COMPLETES) {
            done.extend(owned(rest, feature));
        } else if let Some(rest) = line.strip_prefix(LEAVES) {
            let named = ids(rest);
            let Some((task, filed)) = named.split_first() else {
                continue;
            };
            if !filed.iter().any(|f| open(f)) {
                whys.push(format!("its `{LEAVES}` line for {task} names no open task its rest was filed as - make task-add F=<feature> TITLE=\"<the rest of {task}>\", then `{LEAVES} {task} -> T<the id it printed>`"));
            }
            left.extend(owned(rest, feature).into_iter().take(1));
        }
    }
    let missing: Vec<String> = tasks
        .iter()
        .filter(|t| {
            let (f, id) = own(feature, t);
            let t = (f.to_owned(), id.to_owned());
            !done.contains(&t) && !left.contains(&t)
        })
        .cloned()
        .collect();
    if !missing.is_empty() {
        whys.push(format!("its message accounts for no task of {} - each task of the hand-in is ticked by its landing, so name the tasks the record completes on a `{COMPLETES} T<n>, ...` line and each it leaves open on a `{LEAVES} T<n> -> T<the task its rest was filed as by make task-add>` line", missing.join(", ")));
    }
    let who = match filed {
        Some(t) if kind != "measurement" => format!("a hand-in that says work was filed as {t} names what it completes (477 T217: 484 T05's rest, filed as T32-T39, was ticked with it)"),
        _ => "a measurement's hand-in names only what it completes (464 T69: 461 T83 and T148 were ticked unbuilt)".to_owned(),
    };
    (!whys.is_empty()).then(|| {
        format!(
            "{who}: {} - then run make builder-done again",
            whys.join("; and ")
        )
    })
}

/// [`refusal_of`] over the hand-in `asked`, the open tasks read from the feature's tasks.md in its tree.
pub(super) fn refusal(asked: &Asked) -> Option<String> {
    let tasks_md = l7r_gate_task::tick::spec_dir(asked.tree, asked.feature)
        .and_then(|d| std::fs::read_to_string(d.join("tasks.md")).ok())
        .unwrap_or_default();
    let open = |t: &str| {
        tasks_md
            .lines()
            .any(|l| l.starts_with(&format!("- [ ] {t} ")))
    };
    refusal_of(asked.kind, asked.feature, asked.tasks, asked.message, &open)
}

#[cfg(test)]
mod tests;
