// A TICKED TASK WHOSE WORK IS EJECTED (477 T264): `make lane` names each task `origin/main` holds ticked whose newest hand-in the
// lane's log reads ejected (`lane_log`'s `Mentions::ejected`). A box ticks at its promotion onto develop (477 T198) and an eject
// keeps the record as the tip has it (`land`'s `eject_revert`), so a change ejected after its promotion leaves its task ticked over
// reverted work: 477 T241, ticked at 9c4bc70f34 and reverted 5 minutes later by 026e6863aa, was found only by another builder's red
// test. A listing, never a refusal; an entry clears once a later hand-in of the task is made, or the repair its last `eject` line
// names no longer reads open (`l7r_queue::builder_queue::repairs::open`, the queue's own reading, 477 T274): answered by a `done`
// or `moot` line, superseded, or landed - the queue's rule 3 or 4 closed 461 T101's r25 and 462 T549's r1 (ejected 2026-11-28,
// before 477 T264's `ticked`) with no line answering them, T101's work landed by 1aad9b90dd and T549 withdrawn, and an answered
// reading alone kept both listed. A held change's eject names no repair until the arbiter's ruling files one, so it stays listed;
// one whose eject found its tasks ticked already the queue keeps open (rule 4's `ticked`, the entry's or any `eject` line's naming
// it: a later eject JOINED to the entry, 468 T200, writes its `ticked` to its line alone; 477 T279, T287). A task whose work came back by another
// task's commit (T241's by 477 T263) stays listed.

use std::collections::{BTreeMap, BTreeSet};

use l7r_base::names::own;
use l7r_lane::lane_log::{HandIn, Mentions};
use l7r_records::features::tasks::{archived, TextsAt};
use serde_json::Value;

// The `make lane` line naming each ticked task whose newest hand-in of `all` (the pool's, in its order) `log` reads ejected,
// ticked as `texts` (`origin/main`'s) reads it and its eject's repair one of `open` (the open repairs' ids) or none; "" where none
// is.
pub(super) fn line(
    all: &[HandIn],
    log: &[Value],
    open: &BTreeSet<String>,
    texts: &mut TextsAt,
) -> String {
    let mut newest: BTreeMap<(String, String), &str> = BTreeMap::new();
    for h in all {
        for t in &h.tasks {
            let (feature, task) = own(&h.feature, t);
            newest.insert((feature.to_owned(), task.to_owned()), &h.commit);
        }
    }
    let index = Mentions::new(log);
    let named: Vec<String> = newest
        .into_iter()
        .filter(|((f, t), c)| {
            index.ejected(c, log) && !closed(&index, c, log, open) && archived(texts.get(f), t)
        })
        .map(|((f, t), c)| format!("{f}:{t} ({})", c.get(..10).unwrap_or(c)))
        .collect();
    if named.is_empty() {
        return String::new();
    }
    format!(
        "lane: ticked, its newest hand-in ejected (477 T264) - {}: its work is reverted under a standing tick; its repair (make builder-next) or the arbiter's ruling builds it again, else restore the revert\n",
        named.join(", ")
    )
}

// Whether the last `eject` line naming `commit` names a repair not of `open`.
fn closed(index: &Mentions, commit: &str, log: &[Value], open: &BTreeSet<String>) -> bool {
    index
        .lines(commit, log)
        .rev()
        .find(|l| l["event"] == "eject")
        .and_then(|l| l["repair"].as_str())
        .is_some_and(|r| !open.contains(r))
}

#[cfg(test)]
mod tests;
