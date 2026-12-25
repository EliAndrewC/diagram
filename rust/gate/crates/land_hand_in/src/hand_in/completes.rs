// PROCESS: TASK_TICK_BRANCH.hand_in_accounts_for_tasks
// A measurement's hand-in names what it completes. A hand-in's tasks are ticked with it, and `make builder-done`'s `T=` must name
// every task the tree holds, so without this a task whose record only found that something must be built would be ticked with that
// work unbuilt.
//
// So the commit message accounts for every task of the hand-in, one of two ways: on a `Completes:` line where the record finishes
// it (`Completes: T92`), or on a `Leaves open:` line naming it and the open task its rest was filed as with `make task-add`
// (`Leaves open: T148 -> T206`), which carries the work the tick would otherwise lose. A task on neither line, or a `Leaves open:`
// line naming no open task beside it, refuses the hand-in, nothing committed.
//
// A task whose procedure replaces the plan review is not asked: its recorded close-out completes it, which its tick asks, so a
// conversion may say that it filed a code fault it found.
//
// A decision: the account is asked of the message, and which tasks a tree holds stays as it is. A rest filed as its own task is the
// easier route, and it loses no work. Whether a `Completes:` is true is the tier review's to judge, since that reads the record.

use super::Asked;
use l7r_text::names::own;
// the one reading of the two lines, which `make builder-next`'s owed tick uses too, so that the two never disagree
pub use l7r_queue::builder_queue::policy::completes::ticked;
use l7r_queue::builder_queue::policy::completes::{ids, owned, Task, COMPLETES, LEAVES};

// The first task id `message` says work was filed as (`filed as T32-T39`, `Filed as 484 T39`, any case), or none.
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

// Why `message` does not account for each of `tasks`; none where it does. It is asked of a measurement, and of another kind only
// where its message says work was filed as a task, since a fix whose rest was filed elsewhere may not have completed its own.
// `closed_out` says whether a task's procedure closes it out, which leaves it out of the account.
// `open` says whether a task id is open in its own feature's tasks.md. Each id is read with its own feature (`feature`'s where
// bare), as the tick ([`ticked`]) reads it: `Completes: T5` accounts for the 462 T5 of a `462 T5,464:T5` hand-in alone.
pub(super) fn refusal_of(
    kind: &str,
    feature: &str,
    tasks: &[String],
    message: &str,
    closed_out: &dyn Fn(&Task) -> bool,
    open: &dyn Fn(&Task) -> bool,
) -> Option<String> {
    // a build half's task is left open to its closing half, a rest no task is filed for (`staged::left_open`)
    if kind == "build-half" {
        return None;
    }
    let filed = filed_as(message);
    if kind != "measurement" && filed.is_none() {
        return None;
    }
    let (mut done, mut left, mut whys) = (Vec::new(), Vec::new(), Vec::new());
    for line in message.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix(COMPLETES) {
            done.extend(owned(rest, feature));
        } else if let Some(rest) = line.strip_prefix(LEAVES) {
            let named = owned(rest, feature);
            let Some((own, filed)) = named.split_first() else {
                continue;
            };
            let task = &own.1;
            if !closed_out(own) && !filed.iter().any(open) {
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
            !done.contains(&t) && !left.contains(&t) && !closed_out(&t)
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

// [`refusal_of`] over the hand-in `asked`. Each task's openness is read from its own feature's tasks.md in its tree, since a task's
// rest may be filed in another feature, and each file is read once.
pub fn refusal(asked: &Asked) -> Option<String> {
    let read = std::cell::RefCell::new(std::collections::BTreeMap::<String, String>::new());
    let open = |(f, t): &Task| {
        read.borrow_mut()
            .entry(f.clone())
            .or_insert_with(|| {
                l7r_gate_task_base::place::spec_dir(asked.tree, f)
                    .map(|d| l7r_records::features::task_view::open_tasks(&d))
                    .unwrap_or_default()
            })
            .lines()
            .any(|l| l.starts_with(&format!("- [ ] {t} ")))
    };
    let closed_out = |(f, t): &Task| {
        l7r_gate_task_base::place::spec_dir(asked.tree, f)
            .is_some_and(|d| l7r_gate_plan::plan::replaces_plan_review(&d, t))
    };
    let (kind, tasks, message) = (asked.kind, asked.tasks, asked.message);
    refusal_of(kind, asked.feature, tasks, message, &closed_out, &open)
}

#[cfg(test)]
mod tests;
