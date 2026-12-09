//! A TICKED TASK WHOSE WORK IS EJECTED (477 T264): `make lane` names each task `origin/main` holds ticked whose newest hand-in the
//! lane's log reads ejected (`lane_log`'s `Mentions::ejected`). A box ticks at its promotion onto develop (477 T198) and an eject
//! keeps the record as the tip has it (`land`'s `eject_revert`), so a change ejected after its promotion leaves its task ticked over
//! reverted work: 477 T241, ticked at 9c4bc70f34 and reverted 5 minutes later by 026e6863aa, was found only by another builder's red
//! test. A listing, never a refusal; an entry clears once a later hand-in of the task is made, or the repair its last `eject` line
//! names is answered by a `done` or `moot` line of the pool's log (`repair_of`) - a held change's eject names none until the
//! arbiter's ruling files one. A task whose work came back by another task's commit (T241's by 477 T263) stays listed.

use std::collections::{BTreeMap, BTreeSet};

use l7r_shared::lane_log::{own, HandIn, Mentions};
use l7r_shared::speckit::tasks::{archived, TextsAt};
use serde_json::Value;

/// The `make lane` line naming each ticked task whose newest hand-in of `all` (the pool's, in its order) `log` reads ejected,
/// ticked as `texts` (`origin/main`'s) reads it and its eject's repair not of `answered` ([`answered`]); "" where none is.
pub(super) fn line(
    all: &[HandIn],
    log: &[Value],
    answered: &BTreeSet<String>,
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
            index.ejected(c, log)
                && !repaired(&index, c, log, answered)
                && archived(texts.get(f), t)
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

/// Whether the repair the last `eject` line naming `commit` names is of `answered`.
fn repaired(index: &Mentions, commit: &str, log: &[Value], answered: &BTreeSet<String>) -> bool {
    index
        .lines(commit, log)
        .rev()
        .find(|l| l["event"] == "eject")
        .and_then(|l| l["repair"].as_str())
        .is_some_and(|r| answered.contains(r))
}

/// The repairs the pool's log `pool` answers: each `done` or `moot` line's `repair_of`.
pub(super) fn answered(pool: &[Value]) -> BTreeSet<String> {
    pool.iter()
        .filter(|l| l["event"] == "done" || l["event"] == "moot")
        .filter_map(|l| l["repair_of"].as_str().map(str::to_owned))
        .collect()
}

#[cfg(test)]
mod tests;
