// PROCESS: `POOL_TREES_KEPT_BUSY.refused_task_carried`
// A refused task carried. A list set over a standing one carries onto its end each task of the standing list whose brief the lane's
// runner was refused under it (a `run-refused` move, `karo_queue::builder_queue::policy::run::RUNNER_REFUSED`, keyed by the list's
// `utc`), whose box is still open and which the new list does not name. Each is said and keeps the depth it stood with. Otherwise a task
// refused for a passing want, such as memory, and left off the next list would never be briefed again, with nothing said. A list set
// again without the task drops it, because its refusal was under the list before.
//
// Carrying it, and not only naming it, is a decision that rests on no measurement: the runner tries a refused task again under its
// list, and setting a list again is how the session works one, not a choice to drop what the runner gave back.

use std::fmt::Write as _;
use std::path::Path;

use karo_lane::pool_hold::run::Run;
use karo_queue::builder_queue::policy::run::{mark, Mark, RUNNER_REFUSED};

// The names `names` with each task of the standing run `was` that the lane's log under `common` holds a [`RUNNER_REFUSED`] move for
// under `was` and whose box under `clone` is open appended, in `was`'s order, each with its depth there and said on `out`.
pub(super) fn carried(
    common: &Path,
    clone: &Path,
    was: Option<&Run>,
    mut names: Vec<(String, Option<u64>)>,
    out: &mut String,
) -> Vec<(String, Option<u64>)> {
    let Some(was) = was else {
        return names;
    };
    let lane = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let lines = karo_lane::lane_log::kept::lines_kept(&lane, common, &["\"run-refused\""]);
    let refused = |name: &str| {
        lines.iter().any(|l| {
            l["event"] == "move"
                && l["move"] == RUNNER_REFUSED
                && l["run"] == was.utc.as_str()
                && l["task"] == name
        })
    };
    for t in &was.tasks {
        if names.iter().any(|(n, _)| n == t) || !refused(t) || mark(clone, t) != Mark::Open {
            continue;
        }
        names.push((t.clone(), was.depth.get(t).copied()));
        let _ = writeln!(out, "pool-run: {t} carried onto the list's end - the runner's brief of it was refused under the list since {} and its box is open; a list set again without it drops it", was.utc);
    }
    names
}
