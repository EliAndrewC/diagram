// PROCESS: `POOL_TREES_KEPT_BUSY.dry_list_said`
// THE RUN LIST RUNNING DRY: where the standing run list (`make pool-run`) has fewer tasks the runner could start than there are
// trees free under the builder count, one `owed` line for each list says so. Without it, free trees stand empty for hours with
// nobody told that the list has nothing left for them. The line also says how many open tasks could take a free tree but for the
// GM's hold (`make pool-hold`). Only he lifts a hold, so the line wakes the session at once, while he may still be there to ask.
//
// Under `make designate` it says nothing: `super::short` says there when the work that can start runs short.
//
// It is read after the sweep's briefs (`super::handouts`), so a tree still free then is one the list had nothing for. A startable
// task is one the ranking offers with a builder's brief. One that waits, overlaps a held tree or is held does not count; a lane
// repair does, since it fills a tree. So does a task held back after a refused brief, or a refusal that clears by itself would
// make the list look dry. A light task and a light tree are left out, since neither has to do with a Rust tree standing free.

use std::path::Path;

use karo_queue::builder_queue::{builders, held_at, light::Lights, policy};
use serde_json::{json, Value};

use super::{LANDED, WHY};
use crate::{log, moves};

// The move a list running dry logs, once a list.
pub const DRY: &str = "run-dry";

// The line of the standing list running dry and its move, at `now` with a light count of `lights`; the lines written. None once
// the list has been said to be dry or landed, none under a pause that holds the runner (`keyed`: `crate::offer::runner_pause`),
// and none with no tree free under the count.
#[must_use]
pub fn said(common: &Path, now: &str, lights: usize, keyed: bool) -> Vec<Value> {
    let Some(run) = karo_lane::pool_hold::run::worked(common) else {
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
    let read = karo_lane::lane_wake::Reading::new(common.to_path_buf());
    let free = room(&read, builders(Some(&clone)));
    if free == 0 {
        return Vec::new();
    }
    let r = policy::kept::ranked(&clone, &read);
    let startable = startable(&r, &clone, common, lights);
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

// How many pieces of work the ranking `r` offers with a builder's brief, light tasks left out at a light count of `lights`.
pub(super) fn startable(r: &policy::Ranking, clone: &Path, common: &Path, lights: usize) -> usize {
    let light = Lights::at(clone, common, lights);
    r.work
        .iter()
        .filter(|w| w.work.command.starts_with("make builder-brief "))
        .filter(|w| !light.takes(&w.work.key, &w.work.tasks))
        .count()
}

// The Rust trees free on disk that the builder count `builders` still lets be taken, over the pool `read` reads. The runner's own
// repair builders and the trees held idle are outside the count, as the handout counts them (`held_at`).
pub(super) fn room(read: &karo_lane::lane_wake::Reading, builders: usize) -> usize {
    let trees = karo_text::builder_pool::read(read.common());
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
