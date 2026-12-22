// A HELD TREE WITH NO LIVE BUILDER (477 T487): a pool tree a task or repair holds past [`ORPHAN_S`] whose builder is gone - no
// process but its pre-warm (494 T76) stands in it ([`builders`]: a headless builder the runner starts runs IN its tree, and every
// command a builder runs `cd`s there) and no agent the session's transcript reads as running names it in its brief ([`named`]: a builder the session briefs
// carries `TREE=<its tree>`) - is a finding of the watchdog's, said once for that hold and then hourly (477 T617; its tree and
// `since` read back from the watchdog's own wake lines, [`said`]). WHY: on 2026-12-13 repair r497's builder (477 T440, tree b4)
// ended by about 14:15Z with nothing handed in and no report; its tree stayed held, the watchdog's busy rule read the hold
// as work under way, and the
// correctness tier's snapshot, cut short behind that repair, froze promotion with 19 commits queued for 45 minutes and more, nothing
// working it. The re-dispatch of the runner's own repairs is 477 T482's; this wakes the session, naming the tree.

use std::path::Path;

use l7r_base::builder_pool::Tree;

// GUESS knob (`LANE_WATCHDOG_ORPHAN_S`, 477 T487): how long a tree must have been held before a hold with no live builder is
// said. Ten minutes: past the seconds between `make builder-brief` taking a tree and its builder's launch, short against r497's
// 45 minutes and more of frozen promotion. A GUESS, unmeasured.
// PROCESS: GUESS
pub const ORPHAN_S: f64 = 600.0;
// The knob's variable.
pub const ORPHAN_KNOB: &str = "LANE_WATCHDOG_ORPHAN_S";
// The finding's kind, in the watchdog's log.
pub const KIND: &str = "orphan";

// The held builder trees of `trees` held `ceiling` seconds or more at `now` whose builder `lives` says is gone and whose hold
// (tree, `since`) is not in `said` already; a `since` that does not parse is passed over.
#[must_use]
pub fn orphaned(
    trees: &[Tree],
    now: f64,
    ceiling: f64,
    lives: &dyn Fn(&Path) -> bool,
    said: &[(String, String)],
) -> Vec<Tree> {
    trees
        .iter()
        .filter(|t| !t.free())
        .filter(|t| l7r_base::iso::parse(&t.since).is_some_and(|s| now - s >= ceiling))
        .filter(|t| {
            let key = (t.tree.display().to_string(), t.since.clone());
            !said.contains(&key)
        })
        .filter(|t| !lives(&t.tree))
        .cloned()
        .collect()
}

// The watchdog's test of a live builder, its two halves: a process standing in the tree, a running agent's brief naming it -
// the `task` crate's since 477 T554, whose hand release (`make builder-tree-release`) reads the same test.
pub use l7r_gate_task_tree::builder_tree::occupied::{builders, named};

// The holds already said: each (tree, since) of an [`KIND`] finding in the watchdog's wake lines `lines` written at `after` or
// later (477 T617: once, then hourly - `after` an hour back, [`super::stall::AGAIN_S`]); a wake line with no time is read as said.
#[must_use]
pub fn said(lines: &[serde_json::Value], after: f64) -> Vec<(String, String)> {
    lines
        .iter()
        .filter(|l| l["event"] == "wake" && l["t"].as_f64().is_none_or(|t| t >= after))
        .flat_map(|l| l["found"].as_array().cloned().unwrap_or_default())
        .filter(|f| f["kind"] == KIND)
        .flat_map(|f| {
            f["evidence"]["trees"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .filter_map(|t| {
            Some((
                t["tree"].as_str()?.to_owned(),
                t["since"].as_str()?.to_owned(),
            ))
        })
        .collect()
}

// The STATE line of the report the hold `t` under `common` left (501 T34; `<common>/l7r-reports/<feature>-<task>.md`, its tasks
// in order, the feature's number), written at or after the hold's `since` - an older report is an earlier run's, not read. WHY: on
// 2026-12-21 b1 and b4 stood held 20 minutes to 3 hours with a hand-in report and no builder; the report says what is left.
#[must_use]
pub fn state(common: &Path, t: &Tree) -> Option<String> {
    let since = l7r_base::iso::parse(&t.since)?;
    let number = t.feature.split('-').next().unwrap_or(&t.feature);
    let dir = common.join("l7r-reports");
    t.tasks.iter().find_map(|task| {
        let path = dir.join(format!("{number}-{task}.md"));
        let at = std::fs::metadata(&path).ok()?.modified().ok()?;
        let at = at.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs_f64();
        if !crate::dispatch::reap::not_before(at, since) {
            return None;
        }
        std::fs::read_to_string(&path)
            .ok()?
            .lines()
            .map(str::trim)
            .find(|l| l.starts_with("STATE"))
            .map(|l| l.chars().take(240).collect())
    })
}

#[cfg(test)]
mod tests;
