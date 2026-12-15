//! THE REVIEW TIER A TASK WAS BRIEFED AT (477 T309, `ask:pre-review-switch-blocks-old-ticks`, ruled process-fault): the switch to
//! review-tier builder (477 T290) refused 477 T307's promotion tick for a plan review its brief, at develop-to-main, had told its
//! builder not to ask - a rule applied to work briefed before it. The tick's plan asks follow the tier on the task's brief line of
//! the pool's log (`make builder-brief` writes it as `tier`), so a switch is never applied to work already in flight.

use std::path::Path;

use l7r_shared::tiers::ReviewTier;
use serde_json::Value;

/// THE FIRST BRIEF AT REVIEW-TIER BUILDER (477 T308's, the pool's log): a brief line with no `tier` written from it on was briefed at
/// builder, one before it at develop-to-main, the default then in force. PROCESS: `ask:pre-review-switch-blocks-old-ticks`'s ruling
/// (specs/477-lane-builder-followups/arbiter.jsonl, 2026-12-09T14:50:00Z) - the trial's start is the first brief line carrying builder,
/// a task briefed before it baseline-side, and a builder-briefed task's review never waived wholesale.
const SWITCHED: &str = "2026-12-09T14:48:38Z";

/// The tier `task` of the feature in `dir` was briefed at: the last `brief` line of the pool's log naming it (its `detail`, `<feature
/// number> <task>[,<task>...]`) - a task briefed twice across a switch is judged by its later brief. A brief line with no `tier`
/// (every one written before 477 T309) reads by its time against [`SWITCHED`]. A task no brief names (the session's own work) is
/// asked as the tier in force at `root` says.
/// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
pub(crate) fn tier(root: &Path, dir: &Path, task: &str) -> ReviewTier {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    of(root, &name, &[task.to_owned()])
}

/// The tier the last brief naming any of `tasks` of `feature` (its number, or its spec directory's name) was written at, read as
/// [`tier`] reads one task's - the hand-in's Decisions ask (477 T313, `land`'s `hand_in/decisions.rs`), whose tasks one brief
/// held. PROCESS: `ask:pre-review-switch-blocks-old-ticks`'s ruling (specs/477-lane-builder-followups/arbiter.jsonl) - a switch is
/// never applied to work briefed before it.
/// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
#[must_use]
pub fn of(root: &Path, feature: &str, tasks: &[String]) -> ReviewTier {
    let now = l7r_shared::tiers::review_tier_at(root);
    let log = l7r_shared::tiers::common_of(root)
        .and_then(|c| std::fs::read_to_string(c.join(l7r_shared::builder_queue::LOG)).ok())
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
