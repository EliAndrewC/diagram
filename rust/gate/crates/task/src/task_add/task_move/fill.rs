// The move's order and fill (489 D8, FR-011, FR-012): which open tasks go to which successor.
//
// THE ORDER is the lane's: the run list's tasks of the closing feature first, then its queue's entries, then its boxes in the order
// [`super::gather`] read them. A queue entry naming several tasks is one UNIT and moves whole into one successor (the plan's choice:
// the entry is one handout), so a successor may stop short of the fill by that entry's size.
//
// THE FILL: each successor is filled to `min(fill, cap - 1)` tasks by FR-001's count, its own tasks among them - never to the cap,
// whatever the fill says (FR-012) - and the units left go to the next successor, the further ones claimed at the move starting
// empty. A unit no empty successor could hold is refused by name, never split.

use std::collections::BTreeSet;

// The units of `open` (the closing feature's open ids, in box order) in the lane's order: `run`'s ids first, then each of `queue`'s
// entries, then the boxes - each id once, an id an entry names carried with that entry's other open tasks.
pub(crate) fn units(open: &[String], run: &[String], queue: &[Vec<String>]) -> Vec<Vec<String>> {
    let is_open = |t: &String| open.contains(t);
    let entry_of = |t: &String| -> Vec<String> {
        queue.iter().find(|e| e.contains(t)).map_or_else(
            || vec![t.clone()],
            |e| e.iter().filter(|x| is_open(x)).cloned().collect(),
        )
    };
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    let firsts = run.iter().chain(queue.iter().flatten()).chain(open.iter());
    for t in firsts.filter(|t| is_open(t)) {
        if seen.contains(t) {
            continue;
        }
        let unit = entry_of(t);
        seen.extend(unit.iter().cloned());
        out.push(unit);
    }
    out
}

// The most a successor is filled to: the fill, never past the task before the cap (FR-012).
pub(crate) fn limit(fill: usize, cap: usize) -> usize {
    fill.min(cap.saturating_sub(1))
}

// Each successor's units, by index into `units`: one list for each of `held` (the named successors' counts, in order), then one a
// further successor the move claims, empty at its start. Units keep their order; one that does not fit goes to the next successor.
//
// # Errors
// A unit larger than `limit`, which no successor could take: its tasks named.
pub(crate) fn assign(
    units: &[Vec<String>],
    held: &[usize],
    limit: usize,
) -> Result<Vec<Vec<usize>>, String> {
    if let Some(big) = units.iter().find(|u| u.len() > limit) {
        return Err(format!(
            "the queue entry of {} names {} open tasks, more than a successor is filled to ({limit}): split the entry first",
            big.join(","),
            big.len()
        ));
    }
    let mut out: Vec<Vec<usize>> = vec![Vec::new()];
    let mut at = held.first().copied().unwrap_or(0);
    for (i, unit) in units.iter().enumerate() {
        while at + unit.len() > limit {
            out.push(Vec::new());
            at = held.get(out.len() - 1).copied().unwrap_or(0);
        }
        at += unit.len();
        if let Some(last) = out.last_mut() {
            last.push(i);
        }
    }
    while out.len() < held.len() {
        out.push(Vec::new());
    }
    Ok(out)
}
