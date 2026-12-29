// PROCESS: `POOL_TREES_KEPT_BUSY.oversized_set_aside`
// A LISTED OR DESIGNATED TASK SET ASIDE FOR ITS SIZE: where the sizing rule refuses the brief of a task of the standing run list or of the
// designated work, the ranking sets the task aside (`policy::passed::unlisted_aside`) and the runner never briefs it, so no refusal of the
// runner's says why it stands unbuilt. Each such task gets one `owed` line a list or designation, naming it, what holds it and what mends
// it. A listed one's is written [`INFO`], so that it wakes no one, because the tasks below it on the list fill the trees meanwhile, and a
// list left with none says it runs dry. A designated one's wakes: nothing says that designated work runs dry (`super::dry`), so the
// last ones left could all be too large with nobody told.
//
// It is read after the sweep's briefs, as `super::dry` is, and only where the sweep wrote a line or a tree stands free
// ([`said_once::ranking`]).

use std::path::Path;

use serde_json::{json, Value};

use super::{said_once, INFO, WHY};

// The move a task set aside for its size logs, once a list or designation.
pub const SIZED: &str = "run-sized";

// The lines of the tasks of the standing list or designated work set aside for their size, each with its move, at `now`, where the
// sweep `moved` or a tree stands free; none for a task already said under it. The lines written are returned.
#[must_use]
pub fn said(common: &Path, now: &str, moved: bool) -> Vec<Value> {
    let Some(run) = karo_lane::pool_hold::run::read(common) else {
        return Vec::new();
    };
    let clone = crate::git::pool_tree(common);
    let Some(ranking) = said_once::ranking(common, &clone, moved) else {
        return Vec::new();
    };
    let told = said_once::told(common, &run, SIZED);
    let designated = run.designated.is_some();
    let whose = if designated {
        "the designated"
    } else {
        "the run list's"
    };
    let mut made = Vec::new();
    for u in ranking.oversized {
        let ours = designated || run.place(&u.name).is_some();
        if !ours || told.contains(&u.name) {
            continue;
        }
        let line = format!(
            "lane: {whose} {} is passed over, the next tasks briefed - make builder-brief refuses its size ({}): split it; its brief: {}",
            u.name, u.why, u.command
        );
        let mut owed = json!({"why": WHY, "task": u.name, "line": line});
        if !designated {
            owed[INFO] = true.into();
        }
        let mv = json!({"move": SIZED, "task": u.name, "run": said_once::key(&run)});
        made.extend(super::said(common, now, &owed, &mv));
    }
    made
}
