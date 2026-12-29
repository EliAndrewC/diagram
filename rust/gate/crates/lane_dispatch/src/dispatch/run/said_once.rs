// WHAT A PASSED-OVER TASK IS SAID UNDER, for the two that say one ([`super::sized`], [`super::built`]): the run list standing, or the
// designated work (`make designate`), which stands as the runs' stand-in with no tasks of its own. Its tasks are those the ranking
// offers or sets aside, since the ranking drops all other work.

use std::path::Path;

use karo_lane::pool_hold::run::Run;
use karo_queue::builder_queue::{builders, policy};
use serde_json::Value;

use crate::{log, moves};

// What the move of a task said under `run` names it by: when the list was set, or when the designation was (its stand-in's own time names
// none), so that each new one says its tasks again and `ADD=` does not.
pub(super) fn key(run: &Run) -> &str {
    run.designated.as_ref().map_or(&run.utc, |d| &d.utc)
}

// The tasks the moves `mv` of the lane's log under `common` name under `run`.
pub(super) fn told(common: &Path, run: &Run, mv: &str) -> Vec<String> {
    let lines = log::read(common);
    let ours = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == mv && l["run"] == key(run));
    ours.filter_map(|l| l["task"].as_str().map(str::to_owned))
        .collect()
}

// The ranking of the clone `clone` of `common`, where the sweep `moved` or a tree stands free: a quiet poll with every tree at work ranks
// nothing.
pub(super) fn ranking(common: &Path, clone: &Path, moved: bool) -> Option<policy::Ranking> {
    let read = karo_lane::lane_wake::Reading::new(common.to_path_buf());
    let asked = moved || super::dry::room(&read, builders(Some(clone))) > 0;
    asked.then(|| policy::kept::ranked(clone, &read))
}
