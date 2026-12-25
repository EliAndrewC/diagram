// The review tier a task was briefed at. The tick's plan asks follow the tier on the task's brief line of the pool's log (`make
// builder-brief` writes it as `tier`), not the tier in force at the tick. Otherwise a switch of the tier would be applied to work already
// in flight, and a tick would be refused for want of a plan review that the task's brief had told its builder not to ask for.

use std::path::Path;

use l7r_lane_facts::knobs::ReviewTier;
use serde_json::Value;

// When the first brief at review-tier `builder` was written. A brief line that holds no `tier` was briefed at `builder` if it was written
// from then on, and at `develop-to-main`, the default until then, if before.
// So a task briefed at `builder` still owes its review, and one briefed before is not asked it.
const SWITCHED: &str = "2026-12-09T14:48:38Z";

// The tier `task` of the feature in `dir` was briefed at: that of the last `brief` line of the pool's log naming it, so a task briefed
// twice across a switch is judged by its later brief. A line's `detail` is `<feature number> <task>[,<task>...]`. One with no `tier` is
// read by its time against [`SWITCHED`]. A task no brief names, the session's own work, is asked as the tier in force at `root` says.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
pub(crate) fn tier(root: &Path, dir: &Path, task: &str) -> ReviewTier {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    of(root, &name, &[task.to_owned()])
}

// The tier of the last brief naming any of `tasks` of `feature` (its number, or its spec directory's name), read as [`tier`] reads one
// task's. The hand-in's ask for a Decisions list (`land`'s `hand_in/decisions.rs`) takes it, since one brief may hold several tasks.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
#[must_use]
pub fn of(root: &Path, feature: &str, tasks: &[String]) -> ReviewTier {
    let now = l7r_lane_facts::knobs::review_tier_at(root);
    let log = l7r_lane_facts::knobs::common_of(root)
        .and_then(|c| std::fs::read_to_string(c.join(l7r_base::names::POOL_LOG)).ok())
        .unwrap_or_default();
    let number = feature.split('-').next().unwrap_or_default();
    let names = |line: &Value| {
        line["detail"]
            .as_str()
            .and_then(|d| d.split_once(' '))
            .is_some_and(|(f, ts)| {
                f == number && ts.split(',').any(|t| tasks.iter().any(|k| t.trim() == k))
            })
    };
    log.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|l| l["event"] == "brief" && names(l))
        .next_back()
        .map_or(now, |l| match l["tier"].as_str() {
            Some("builder") => ReviewTier::Builder,
            Some("staged-to-develop") => ReviewTier::StagedToDevelop,
            None if l["utc"].as_str().is_some_and(|t| t >= SWITCHED) => ReviewTier::Builder,
            _ => ReviewTier::DevelopToMain,
        })
}
