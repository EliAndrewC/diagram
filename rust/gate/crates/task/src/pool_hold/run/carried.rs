//! A REFUSED TASK CARRIED (477 T477): a list set over a standing one carries onto its end each task the standing list holds whose
//! brief the lane's runner was refused under it (a `run-refused` move, `l7r_shared::builder_queue::policy::run::RUNNER_REFUSED`,
//! keyed by the list's `utc`) and whose box is still open, the new list naming it nowhere - each said once, with the depth it
//! stood with. A list set again without it drops it: its refusal was under the list before. WHY: on 2026-12-13 477 T450, refused at
//! 07:42:51Z for memory under the list of 04:52:52Z, was in none of the lists set at 09:02:53Z or 10:51:24Z - never briefed
//! again, nothing said, and that list's landing (477 T468) waiting on it (`docs/records/measurements/2026-12-13/477-t459-run-list-wakes/results.md`).
//! LABEL: carrying it, rather than only naming it, is a decision (unmeasured): the runner tries a refused task again under its
//! list (477 T453), and a re-set is how the session works a list, not a choice to drop what the runner gave back.

use std::fmt::Write as _;
use std::path::Path;

use l7r_shared::builder_queue::policy::run::{mark, Mark, RUNNER_REFUSED};
use l7r_shared::pool_hold::run::Run;

/// The names `names` with each task of the standing run `was` that the lane's log under `common` holds a [`RUNNER_REFUSED`] move for
/// under `was` and whose box under `clone` is open appended, in `was`'s order, each with its depth there and said on `out`.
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
    let lane = l7r_shared::lane_wake::dir(common).join(l7r_shared::lane_wake::FILE);
    let lines = l7r_shared::lane_log::kept::lines_kept(&lane, common, &["\"run-refused\""]);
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
