// THE RUN LIST RUNNING DRY (489 T73): where the standing run list (`make pool-run`) has fewer tasks the runner could start than
// trees free under the builder count, one `owed` line a list says so, with how many open tasks only the GM's hold (`make
// pool-hold`) keeps from a free tree, so he can lift some before he leaves; lifting a hold stays his. WHY: from 2026-12-17 21:00Z
// to 12-18 15:05Z 2,700 of 3,727 free tree-minutes stood with every listed task started or done, and 250 more while the list's one
// task was held for him, with 94 to 135 held tasks overlapping no held tree - and the runner said only that a list had landed
// (`docs/records/measurements/2026-12-18/slot-queuing/results.md`).
//
// READ AFTER THE SWEEP'S BRIEFS (`super::handouts`), so a tree free then is one the list had nothing for. A STARTABLE task is one
// the ranking offers with a builder's brief: one that waits, overlaps a held tree or is held is none, and a lane repair counts, as
// it fills a tree. A task in its brief's back-off counts too, so a refusal that clears by itself calls no list dry. A light task
// and a light tree are left out: neither fills, nor is, a Rust tree standing free. The line WAKES: after the GM leaves it is late.

use std::path::Path;

use l7r_queue::builder_queue::{builders, held_at, light::Lights, policy};
use serde_json::{json, Value};

use super::{LANDED, WHY};
use crate::{log, moves};

// The move a list running dry logs, once a list.
pub const DRY: &str = "run-dry";

// The line of the standing list running dry and its move, at `now` with a light count of `lights`; the lines written. None once
// either is said of this list - dry, or landed - nor under the pause as it holds the runner (`keyed`: `crate::offer::runner_pause`,
// 499 T40), nor with no tree free under the count.
#[must_use]
pub fn said(common: &Path, now: &str, lights: usize, keyed: bool) -> Vec<Value> {
    let Some(run) = l7r_lane::pool_hold::run::read(common) else {
        return Vec::new();
    };
    let told = log::read(common).iter().any(|l| {
        l["event"] == moves::MOVE
            && (l["move"] == DRY || l["move"] == LANDED)
            && l["run"] == run.utc.as_str()
    });
    if told || crate::offer::runner_pause(common, keyed).is_some() {
        return Vec::new();
    }
    let clone = crate::git::pool_tree(common);
    let read = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    let free = room(&read, builders(Some(&clone)));
    if free == 0 {
        return Vec::new();
    }
    let r = policy::kept::ranked(&clone, &read);
    let light = Lights::at(&clone, common, lights);
    let startable = r
        .work
        .iter()
        .filter(|w| w.work.command.starts_with("make builder-brief "))
        .filter(|w| !light.takes(&w.work.key, &w.work.tasks))
        .count();
    if startable >= free {
        return Vec::new();
    }
    let left = r.run.map_or(0, |s| s.left.len());
    let held = policy::passed::gm_held(&r.passed);
    let line = format!(
        "lane: the run list set {} is running dry - {startable} task(s) it can start for {free} free tree(s) under the builder count, {left} of its {} not done; {held} more task(s) could start but for the GM's hold (make pool-hold lists them) - tell the GM, whose word alone lifts one, then list it (make pool-run)",
        run.utc,
        run.tasks.len()
    );
    let owed = json!({"why": WHY, "line": line});
    let mv = json!({"move": DRY, "run": run.utc, "startable": startable, "free": free, "left": left, "held": held});
    super::said(common, now, &owed, &mv)
}

// The Rust trees free on disk that the builder count `builders` still lets be taken, over the pool `read` reads: the runners' own
// builders and the trees held idle are outside the count, as the handout counts them (`held_at`).
pub(super) fn room(read: &l7r_lane::lane_wake::Reading, builders: usize) -> usize {
    let trees = l7r_base::builder_pool::read(read.common());
    let free = trees
        .iter()
        .filter(|t| t.free() && !t.light() && t.tree.is_dir())
        .count();
    if free == 0 {
        return 0;
    }
    // asked at a count of 0, `held_at` names the trees counted whatever their number
    let held = held_at(read, &trees, 0).unwrap_or(0);
    free.min(builders.saturating_sub(held))
}
