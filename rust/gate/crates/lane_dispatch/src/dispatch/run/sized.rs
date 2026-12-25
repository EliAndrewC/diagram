// PROCESS: `POOL_TREES_KEPT_BUSY.oversized_set_aside`
// A LISTED TASK SET ASIDE FOR ITS SIZE: where the sizing rule refuses the brief of a task of the standing run list, the ranking
// sets the task aside (`policy::passed::set_aside`, `unlisted_aside`) and the runner never briefs it, so no refusal of the
// runner's says why it stands unbuilt. Each such task gets one `owed` line a list, naming it, what holds it and what mends it.
// The line is written [`INFO`], to be summed up at the session's next wake, because the tasks below it on the list fill the trees
// meanwhile.
//
// It is read after the sweep's briefs, as `super::dry` is, and only where the sweep wrote a line or a tree stands free, so that a
// quiet poll with every tree at work ranks nothing.

use std::path::Path;

use l7r_queue::builder_queue::{builders, policy};
use serde_json::{json, Value};

use super::{INFO, WHY};
use crate::{log, moves};

// The move a listed task set aside for its size logs, once a list.
pub const SIZED: &str = "run-sized";

// The lines of the standing list's tasks set aside for their size, each with its move, at `now`, where the sweep `moved` or a
// tree stands free; none for a task already said of this list. The lines written are returned.
#[must_use]
pub fn said(common: &Path, now: &str, moved: bool) -> Vec<Value> {
    let Some(run) = l7r_lane::pool_hold::run::read(common) else {
        return Vec::new();
    };
    let clone = crate::git::pool_tree(common);
    let read = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    if !moved && super::dry::room(&read, builders(Some(&clone))) == 0 {
        return Vec::new();
    }
    let lines = log::read(common);
    let told = |name: &str| {
        lines.iter().any(|l| {
            l["event"] == moves::MOVE
                && l["move"] == SIZED
                && l["run"] == run.utc.as_str()
                && l["task"] == name
        })
    };
    let mut made = Vec::new();
    for u in policy::kept::ranked(&clone, &read).oversized {
        if run.place(&u.name).is_none() || told(&u.name) {
            continue;
        }
        let line = format!(
            "lane: the run list's {} is passed over, the next tasks briefed - make builder-brief refuses its size ({}): split it, or recount it on a queue line (make queue-add); its brief: {}",
            u.name, u.why, u.command
        );
        let owed = json!({"why": WHY, "task": u.name, "line": line, INFO: true});
        let mv = json!({"move": SIZED, "task": u.name, "run": run.utc});
        made.extend(super::said(common, now, &owed, &mv));
    }
    made
}
