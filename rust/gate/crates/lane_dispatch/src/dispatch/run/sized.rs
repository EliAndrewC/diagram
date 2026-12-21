// A LISTED TASK SET ASIDE FOR ITS SIZE (499 T17): where the ranking sets a task of the standing run list aside, its own brief refused by
// the sizing rule (`policy::passed::set_aside`, `unlisted_aside`), the runner never briefs it, so no refusal of its says why it
// stands unbuilt: one `owed` line a list names it, what holds it and what mends it. Written [`INFO`]: the trees are filled by the
// tasks below it, so it is summed up at the session's next wake. WHY: on 2026-12-20 the run list's 494 T98, over a brief's six
// things measured, was tried about once a minute from 15:36Z.
//
// READ AFTER THE SWEEP'S BRIEFS, as `super::dry` is, and only where the sweep wrote a line or a tree stands free: a quiet poll
// with every tree at work ranks nothing.

use std::path::Path;

use l7r_queue::builder_queue::{builders, policy};
use serde_json::{json, Value};

use super::{INFO, WHY};
use crate::{log, moves};

// The move a listed task set aside for its size logs, once a list.
pub const SIZED: &str = "run-sized";

// The lines of the standing list's tasks set aside for their size, each with its move, at `now`, where the sweep `moved` or a tree
// stands free; none for a task said of this list already. The lines written.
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
