// A STOPPED BUILDER'S TASK BRIEFED AGAIN FIRST: where a hand, stand-in, repair or fix-up builder stopped in the tree its task
// still holds (`l7r_queue::handout::idle::stopped`), a fresh builder takes the task on there before [`super::dispatch_all`] takes
// any new pick, since the held tree stands empty meanwhile. A run-list builder's stop is [`super::resume`]'s instead.
//
// The runner's brief of it is a run-list dispatch like any other, whose block names the handoff (`make builder-brief`'s GO ON
// FROM IT line). So its next stop is `resume`'s to read, which counts the hold's earlier briefs too ([`BEFORE`]).
//
// Passed over here: a task past the restart limit (`make builder-next` tells the session of it), one held back after a refused
// brief ([`super::held_back`]), one whose dispatch's end is not read yet, and every task while no run list stands or the pool is
// paused for the runner.

use std::path::Path;

use serde_json::{json, Value};

use super::{heads, held_back, next_as, unread};
use crate::log;

// The field of a dispatch's move: how many builders its hold had before it.
pub const BEFORE: &str = "before";

// Briefs each stopped task under `common` again at `now`, passing over those refused under `retry_s` ago; the lines written.
pub(super) fn again(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    (now, retry_s): (&str, f64),
    keyed: bool,
) -> Vec<Value> {
    let Some(run) = l7r_lane::pool_hold::run::read(common) else {
        return Vec::new();
    };
    if crate::offer::runner_pause(common, keyed).is_some() {
        return Vec::new();
    }
    let secs = l7r_base::iso::parse(now).unwrap_or(0.0).max(0.0);
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(secs);
    let proc = Path::new("/proc");
    let mut back = held_back(&log::read(common), &run.utc, secs, retry_s, &heads(common));
    back.extend(unread(common));
    l7r_queue::handout::idle::stopped::stopped(common, proc, at)
        .iter()
        .filter(|s| !s.over() && !back.contains(&s.name()))
        .flat_map(|s| {
            let pick = Some((s.name(), s.command()));
            next_as(common, env, now, pick, &json!({ BEFORE: s.briefs }))
        })
        .collect()
}
