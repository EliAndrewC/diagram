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

const COMPLETES: &str = "Completes:";
const LEAVES: &str = "Leaves open:";

/// The task ids (`T<n>`, a `<feature>:` prefix dropped) of `text`, in order.
fn ids(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == ':'))
        .map(|w| w.rsplit(':').next().unwrap_or(w))
        .filter(|w| w.len() > 1 && w.starts_with('T') && w[1..].chars().all(|c| c.is_ascii_digit()))
        .map(str::to_owned)
        .collect()
}

/// Those of `tasks` (each `T<n>` or `<feature>:T<n>`) a hand-in whose commit says `message` completes, in order (461 T247): every
/// one where the message has neither line (a fix's hand-in: the done line's tasks, as before); else each a `Completes:` line names
/// and no `Leaves open:` line does - a task on both (part done, its rest filed) stays open. Why: a tick made from a done line alone
/// (the lane's of a hand-in main reached by another route, 461 T235, and the direct route's, T233) ticked 461 T198 and T202 from
/// 22a0b96ac6's done line (336b688000), a measurement that completed neither; a tick follows the `Completes:` line.
#[must_use]
pub fn ticked(tasks: &[String], message: &str) -> Vec<String> {
    let (mut done, mut left, mut said) = (Vec::new(), Vec::new(), false);
    for line in message.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix(COMPLETES) {
            done.extend(ids(rest));
            said = true;
        } else if let Some(rest) = line.strip_prefix(LEAVES) {
            left.extend(ids(rest));
            said = true;
        }
    }
    let bare = |t: &String| t.rsplit(':').next().unwrap_or(t).to_owned();
    tasks
        .iter()
        .filter(|t| !said || (done.contains(&bare(t)) && !left.contains(&bare(t))))
        .cloned()
        .collect()
}

/// Why a measurement's `message` does not account for each of `tasks`, `open` saying whether a task id is open in the feature's
/// tasks.md; none where every task is accounted for, or for any other kind.
pub(super) fn refusal_of(
    kind: &str,
    tasks: &[String],
    message: &str,
    open: &dyn Fn(&str) -> bool,
) -> Option<String> {
    if kind != "measurement" {
        return None;
    }
    let (mut done, mut left, mut whys) = (Vec::new(), Vec::new(), Vec::new());
    for line in message.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix(COMPLETES) {
            done.extend(ids(rest));
        } else if let Some(rest) = line.strip_prefix(LEAVES) {
            let named = ids(rest);
            let Some((task, filed)) = named.split_first() else {
                continue;
            };
            if !filed.iter().any(|f| open(f)) {
                whys.push(format!("its `{LEAVES}` line for {task} names no open task its rest was filed as - make task-add F=<feature> TITLE=\"<the rest of {task}>\", then `{LEAVES} {task} -> T<the id it printed>`"));
            }
            left.push(task.clone());
        }
    }
    let bare = |t: &String| t.rsplit(':').next().unwrap_or(t).to_owned();
    let missing: Vec<String> = tasks
        .iter()
        .map(bare)
        .filter(|t| !done.contains(t) && !left.contains(t))
        .collect();
    if !missing.is_empty() {
        whys.push(format!("its message accounts for no task of {} - each task of the hand-in is ticked by its landing, so name the tasks the record completes on a `{COMPLETES} T<n>, ...` line and each it leaves open on a `{LEAVES} T<n> -> T<the task its rest was filed as by make task-add>` line", missing.join(", ")));
    }
    (!whys.is_empty()).then(|| format!("a measurement's hand-in names only what it completes (464 T69: 461 T83 and T148 were ticked unbuilt): {} - then run make builder-done again", whys.join("; and ")))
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
    refusal_of(asked.kind, asked.tasks, asked.message, &open)
}

#[cfg(test)]
mod tests;
