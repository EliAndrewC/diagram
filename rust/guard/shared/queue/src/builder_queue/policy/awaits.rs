// WHAT A TASK LEFT OUT WAITS FOR, read from the reason the ranking gives (`super::run::left_out`), so that a reader can ask whether that
// thing is itself under way. The reasons are sentences made in several places of this policy; this is the one place that reads them
// back, and its tests hold the forms.

// What a reason says its task waits for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Awaits {
    // Nothing anybody owes: it is in work or handed in, or its own line gives a time still to come.
    Itself,
    // The task that has its files in a held tree (`491 T61`).
    Tasks(Vec<String>),
    // These tasks, which its line or its queue line waits on, still open.
    Landing(Vec<String>),
    // Something else: a ruling, a hold, the sizing rule, or no reason found.
    Other,
}

// What the reason `why` of a task of feature `key` says it waits for.
#[must_use]
pub fn awaits(key: &str, why: &str) -> Awaits {
    if [
        "in flight",
        "handed in",
        "it waits on the time its line gives",
    ]
    .iter()
    .any(|w| why.starts_with(w))
    {
        return Awaits::Itself;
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

// `n` as a task's whole name, one with no feature of its own being `key`'s; none where it names no task. What follows it in brackets or
// as a possessive says more of it (`497:T05 (ticked on staging`, `T23's earlier entry`), a feature may carry its name (`497-x T05`),
// and a repair's tree names another feature's task after its own (`498 461:T82`).
fn task(key: &str, n: &str) -> Option<String> {
    let digits = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
    let n = n.split(" (").next().unwrap_or_default();
    let n = n.split("'s ").next().unwrap_or_default();
    let n = n
        .rsplit(' ')
        .next()
        .filter(|t| t.contains(':'))
        .unwrap_or(n);
    let (feature, id) = n.split_once([' ', ':']).unwrap_or((key, n));
    let feature = feature.split('-').next().unwrap_or_default();
    let is_id = id.strip_prefix('T').is_some_and(digits);
    (digits(feature) && is_id).then(|| format!("{feature} {id}"))
}

#[cfg(test)]
mod tests;
