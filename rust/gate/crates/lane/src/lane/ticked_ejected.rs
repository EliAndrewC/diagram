// A ticked task whose work is ejected. A task's box is ticked inside the hand-in that carries its work, and an eject's revert
// unticks it; one an eject left ticked stands over reverted work, which nothing else would
// show. `make lane` therefore names each task that `origin/main` holds ticked and whose newest hand-in the lane's log reads as
// ejected (`Mentions::ejected`). It is a listing and refuses nothing.
//
// An entry clears once the task is handed in again, or once the repair that its last `eject` line names is no longer open. Open
// is the queue's own reading (`karo_queue::builder_queue::repairs::open`), because a repair can also close with no line that
// answers it, as one superseded or landed does. A repair whose ejection found its task ticked already does not count as landed on
// that tick. An ejection that names no repair, as a held change's does until the arbiter rules, stays listed. So does a task
// whose work came back by another task's commit.

use std::collections::{BTreeMap, BTreeSet};

use karo_lane::lane_log::{HandIn, Mentions};
use karo_records::features::tasks::{archived, TextsAt};
use karo_text::names::own;
use serde_json::Value;

// The `make lane` line that names each such task, "" where there is none. `all` are the pool's hand-ins in their order, `log` the
// lane's log, `open` the ids of the open repairs, and `texts` reads the task files as `origin/main` holds them.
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
