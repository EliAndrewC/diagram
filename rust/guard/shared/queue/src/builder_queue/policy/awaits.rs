// WHAT A TASK LEFT OUT WAITS FOR, read from the reason the ranking gives (`super::run::left_out`), so that a reader can ask whether that
// thing is itself under way. The reasons are sentences made in several places of this policy; this is the one place that reads them
// back, and its tests hold the forms.

use l7r_records::features::lookup::task_file;
use l7r_text::names::STANDALONE;
use l7r_text::py_text::is_standalone;

// What a reason says its task waits for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Awaits {
    // Nothing anybody owes: it is in work or handed in, a time given for it is still to come, or a ruling, a reviewer's note or its
    // parked stage holds it on record.
    Itself,
    // The task that has its files in a held tree (`491 T61`).
    Tasks(Vec<String>),
    // These tasks, which its line or its queue line waits on, still open.
    Landing(Vec<String>),
    // Something else: a hold, the sizing rule, or no reason found.
    Other,
}

// What the reason `why` of a task of feature `key` says it waits for.
#[must_use]
pub fn awaits(key: &str, why: &str) -> Awaits {
    if [
        "in flight",
        "handed in",
        "it waits on the time its line gives",
        "held for the process reviewer in ",
        "a ruling holds it by name",
    ]
    .iter()
    .any(|w| why.starts_with(w))
        || (why.starts_with("its stage ") && why.ends_with(" is parked"))
    {
        return Awaits::Itself;
    }
    if let Some((_, end)) = why.split_once("): held off ") {
        return held_off(key, end);
    }
    let between = |from: &str, to: &str| {
        let (task, _) = why.strip_prefix(from)?.split_once(to)?;
        // a tree that holds several tasks is one tree: its first names it
        task.split(',').next()
    };
    let clash =
        between("overlaps ", "'s held tree").or_else(|| between("it overlaps ", " in flight"));
    let on = ["it waits on ", "its queue line waits on "]
        .iter()
        .find_map(|w| why.strip_prefix(w));
    let named: Vec<String> = clash
        .or(on)
        .unwrap_or_default()
        .split(',')
        .filter_map(|n| task(key, n.trim()))
        .collect();
    if named.is_empty() {
        Awaits::Other
    } else if clash.is_none() {
        Awaits::Landing(named)
    } else {
        Awaits::Tasks(named)
    }
}

// What a task held off once its builder stopped before building waits for (`super::early`): a time to come, or the task it is held until.
fn held_off(key: &str, end: &str) -> Awaits {
    if end.starts_with("not before ") {
        return Awaits::Itself;
    }
    let on = end
        .strip_prefix("until ")
        .and_then(|e| e.strip_suffix(" lands"));
    on.and_then(|n| task(key, n))
        .map_or(Awaits::Other, |t| Awaits::Landing(vec![t]))
}

// `n` as a task's whole name, one with no feature of its own being `key`'s; none where it names no task. What follows it in brackets or
// as a possessive says more of it (`497:T05 (ticked on staging`, `T23's earlier entry`), a feature may carry its name (`497-x T05`),
// and a repair's tree names another feature's task after its own (`498 461:T82`).
//
// A task that is a file of its own is named by its whole id, `F444.T42`; a standalone one by its id alone, whatever stands before it.
fn task(key: &str, n: &str) -> Option<String> {
    let digits = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
    let n = n.split(" (").next().unwrap_or_default();
    let n = n.split("'s ").next().unwrap_or_default();
    let n = n
        .rsplit(' ')
        .next()
        .filter(|t| t.contains(':'))
        .unwrap_or(n);
    let last = n.rsplit([' ', ':']).next().unwrap_or(n);
    if is_standalone(last) {
        return Some(format!("{STANDALONE} {last}"));
    }
    let (feature, id) = task_file(n)
        .or_else(|| n.split_once([' ', ':']))
        .unwrap_or((key, n));
    let feature = feature.split('-').next().unwrap_or_default();
    let is_id = id.strip_prefix('T').is_some_and(digits);
    (digits(feature) && is_id).then(|| format!("{feature} {id}"))
}

#[cfg(test)]
mod tests;
