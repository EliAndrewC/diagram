// A STOPPED BUILDER'S TASK BRIEFED AGAIN FIRST: where a hand, stand-in, repair or fix-up builder stopped in the tree its task
// still holds (`karo_queue::handout::idle::stopped`), or a killed runner's brief left one with none, a fresh builder takes the task on
// there before any new pick, since the held tree stands empty meanwhile. It is looked for at each pick of a sweep ([`super::several`])
// and not at its start alone: a sweep runs for minutes, and a brief runs on past `make lane-stop NOW=1`, so it may end only once the next
// runner's sweep has begun. A run-list builder's stop is [`super::resume`]'s instead.
//
// The runner's brief of it is a run-list dispatch like any other, whose block names the handoff (`make builder-brief`'s GO ON
// FROM IT line). So its next stop is `resume`'s to read, which counts the hold's earlier briefs too ([`BEFORE`]).
//
// Passed over here: a task past the restart limit (`make builder-next` tells the session of it), one held back after a refused
// brief ([`super::held_back`]), one whose dispatch's end is not read yet, one with no place at the recorded builder count
// ([`super::places`]), and every task while the runner works no list and no stand-in for one (`karo_lane::pool_hold::run::dispatching`)
// or the pool is paused for it.

use std::path::Path;

use karo_queue::handout::idle::stopped::Stopped;

use super::{heads, held_back, places, several, unread, RETRY_S};
use crate::log;

// The field of a dispatch's move: how many builders its hold had before it.
pub const BEFORE: &str = "before";

// The next stopped task under `common` to brief again at `at` (epoch seconds, and how long a refused one is held back) as a pick of the
// sweep, those of `back` passed over: its name and its brief command. One of `back` that still reads as stopped is being briefed beside
// this one, so its place is counted as taken.
pub(super) fn pick(
    common: &Path,
    back: &[String],
    (now, retry_s): (f64, f64),
    keyed: bool,
) -> Option<(String, String)> {
    if crate::offer::runner_pause(common, keyed).is_some() {
        return None;
    }
    let (beside, due): (Vec<_>, Vec<_>) = due_at(common, now, retry_s)
        .into_iter()
        .partition(|s| back.contains(&s.name()));
    let first = (0..due.len()).find(|&i| places::has(common, &due[i..], &beside))?;
    Some((due[first].name(), due[first].command()))
}

// How many builders the tree held for the pick `name` had in this hold; 0 where none is held for it.
pub(super) fn before(common: &Path, name: &str) -> usize {
    let trees = karo_text::builder_pool::read(common);
    let held = trees.iter().find(|t| several::is_for(t, name));
    held.map_or(0, |t| {
        karo_queue::handout::idle::stopped::briefed(common, t)
    })
}

// The stopped builders the runner is to brief again now, whatever the pause or the room.
pub(super) fn due(common: &Path) -> Vec<Stopped> {
    let now = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    due_at(common, now.as_secs_f64(), RETRY_S)
}

// [`due`] at `now`, epoch seconds, those refused under `retry_s` ago passed over.
fn due_at(common: &Path, now: f64, retry_s: f64) -> Vec<Stopped> {
    let Some(run) = karo_lane::pool_hold::run::dispatching(common) else {
        return Vec::new();
    };
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(now.max(0.0));
    let mut out = karo_queue::handout::idle::stopped::stopped(common, &crate::dispatch::proc(), at);
    out.retain(|s| !s.over());
    if !out.is_empty() {
        let mut back = held_back(&log::read(common), &run.utc, now, retry_s, &heads(common));
        back.extend(unread(common));
        out.retain(|s| !back.contains(&s.name()));
    }
    out
}
