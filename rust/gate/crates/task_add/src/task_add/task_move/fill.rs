// PROCESS: FEATURE_TASK_CAP.successor_part_filled
//
// The move's order and fill: which open tasks go to which successor.
//
// THE ORDER is the lane's: the run list's tasks of the closing feature first, then its boxes in the order [`super::gather`] read them.
//
// THE FILL: each successor is filled to [`limit`], its own tasks counted, and the tasks left go to the next.

use std::collections::BTreeSet;

// The tasks of `open` (the closing feature's open ids, in box order) in the lane's order: `run`'s ids first, then the boxes, each once.
pub(crate) fn ordered(open: &[String], run: &[String]) -> Vec<String> {
    let mut seen: BTreeSet<&String> = BTreeSet::new();
    run.iter()
        .chain(open)
        .filter(|t| open.contains(t))
        .filter(|t| seen.insert(t))
        .cloned()
        .collect()
}

// The most a successor is filled to: the fill, but whatever that says never past the task before the cap, the most a feature may hold.
pub(crate) fn limit(fill: usize, cap: usize) -> usize {
    fill.min(cap.saturating_sub(1))
}

// How many of `count` tasks each successor takes, in order: one figure for each of `held` (the named successors' own counts, in order),
// then one a further successor the move claims, empty at its start.
//
// # Errors
// A `limit` of none, at which no successor could take a task.
pub(crate) fn assign(count: usize, held: &[usize], limit: usize) -> Result<Vec<usize>, String> {
    if limit == 0 && count > 0 {
        return Err(format!(
            "{count} open task(s) to move, and a successor is filled to none"
        ));
    }
    let mut out: Vec<usize> = Vec::new();
    let mut left = count;
    while left > 0 || out.len() < held.len().max(1) {
        let room = limit.saturating_sub(held.get(out.len()).copied().unwrap_or(0));
        out.push(room.min(left));
        left -= room.min(left);
    }
    Ok(out)
}
