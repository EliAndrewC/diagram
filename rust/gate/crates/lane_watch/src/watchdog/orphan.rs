// A held tree with no live builder: a pool tree that a task or repair has held past [`ORPHAN_S`] while its builder is gone. No
// process stands in it ([`standing`]: a headless builder runs in its tree, and every command a
// builder runs changes directory there), and no running agent of the session names it in its brief ([`named`]: a builder the
// session briefs carries `TREE=<its tree>`).
//
// It is a finding because nothing else would tell of it: a tree still held reads as work under way, so whatever waits behind that
// task or repair, promotion included, would stand with no one working it. It is said once for a hold and then hourly, from the
// tree and `since` in the watchdog's own wake lines ([`said`]). A tree that waits on purpose ([`on_hold`]: `make pool-hold`, or a
// run-early hold that names what it waits for) is none: its builder ended on purpose. Nor is one left by work outside the designated set ([`told`]), nor one whose run-list builder has just ended, while a
// live runner has still to read its end ([`unread`]), nor one whose hand-briefed builder was just briefed or ended ([`by_hand`]).

use std::path::Path;

use karo_lane::pool_hold::{holding, Held};
use karo_queue::builder_queue::policy::designated::Set;
use karo_queue::builder_queue::policy::early::Early;
use karo_queue::handout::idle::hand;
use karo_text::builder_pool::Tree;

use super::heal::{at, is, sent};
use crate::dispatch::reap::REAP;
use crate::dispatch::run::ENDED;

// GUESS knob (`LANE_WATCHDOG_ORPHAN_S`): how long a tree must have been held before a hold with no live builder is said. Ten
// minutes is well past the seconds between `make builder-brief` taking a tree and its builder's launch, and is unmeasured.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub const ORPHAN_S: f64 = 600.0;
pub const ORPHAN_KNOB: &str = "LANE_WATCHDOG_ORPHAN_S";
// The finding's kind in the watchdog's log.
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
        .filter(|t| karo_os::iso::parse(&t.since).is_some_and(|s| now - s >= ceiling))
        .filter(|t| {
            let key = (t.tree.display().to_string(), t.since.clone());
            !said.contains(&key)
        })
        .filter(|t| !lives(&t.tree))
        .cloned()
        .collect()
}

// Whether the tree `t` waits on purpose. One briefed for a repair, by the pool's log's lines `pool`, does where `make pool-hold` holds
// the repair, by the holds `held` (`pool_hold::read_at_work`, which leaves out one whose date has passed). Any other does where each of
// its tasks is held so, or is held off in `off` (`early::standing`) by a hold that names what it waits for, a time or a landing: one
// held for the bound alone names nothing to wait for. One task not held is work that could go on. A task's name holds no repair of
// it. The status line asks this too, so that the line and the watchdog never differ over a tree.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub fn on_hold(held: &[Held], off: &[Early], pool: &[serde_json::Value], t: &Tree) -> bool {
    // most checks find no hold, and then the pool's log is not searched
    if (held.is_empty() && off.is_empty()) || t.free() {
        return false;
    }
    if let Some(r) = super::heal::repair_of(pool, t) {
        return holding(held, &r).is_some();
    }
    let key = t.feature.split('-').next().unwrap_or_default();
    t.tasks.iter().all(|x| {
        let name = format!("{key} {x}");
        holding(held, x).is_some()
            || holding(held, &name).is_some()
            || off.iter().any(|e| e.named && e.name == name)
    })
}

// `trees` less those held for work outside the designated set `all` alone, which nobody works while `make designate` stands. A lane
// repair's, by the pool's log's lines `pool`, is always in. Both are read only where a tree asks.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub fn told<'a>(
    trees: &mut Vec<Tree>,
    all: &dyn Fn() -> Option<&'a Set>,
    pool: &dyn Fn() -> Vec<serde_json::Value>,
) {
    if trees.is_empty() {
        return;
    }
    if let Some(all) = all() {
        let pool = pool();
        trees.retain(|t| !all.untold(t) || super::heal::repair_of(&pool, t).is_some());
    }
}

// Whether the last run-list builder sent into `t` is one whose end the lane's log `lines` does not hold yet, though it was at work within
// `bound` seconds of `now`: sent, ended by the runner (a `reap` move) or writing its output, by `written`, a file's last write. The
// runner reads an end on its next sweep, up to some minutes on, and then says what is owed or briefs the task again, so till then the
// tree is no orphan. The hold's age cannot tell this, since it counts from the first builder's start.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
#[must_use]
pub fn unread(
    lines: &[serde_json::Value],
    t: &Tree,
    (now, bound): (f64, f64),
    written: &dyn Fn(&str) -> Option<f64>,
) -> bool {
    let Some(d) = lines.iter().rfind(|d| sent(d, t)) else {
        return false;
    };
    let out = &d["agent_log"];
    let its = |l: &&serde_json::Value, m: &str| is(l, m) && l["agent_log"] == *out;
    if lines.iter().any(|l| its(&l, ENDED)) {
        return false;
    }
    lines
        .iter()
        .filter(|l| its(l, REAP))
        .chain([d])
        .filter_map(at)
        .chain(out.as_str().and_then(written))
        .any(|s| now - s < bound)
}

// Whether the builder the session last briefed by hand into `t` was briefed, or ended, within `bound` seconds of `now`, by the pool's
// log `pool`. Its end is the session's to answer, which is told of it at once and may take a moment to brief the next, and a brief
// comes some seconds before its builder is up. The hold's age cannot tell either, since it counts from the tree's taking. A run-list
// builder's end is [`unread`]'s.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
#[must_use]
pub fn by_hand(pool: &[serde_json::Value], t: &Tree, (now, bound): (f64, f64)) -> bool {
    let tree = t.tree.display().to_string();
    let on: Vec<&serde_json::Value> = pool.iter().filter(|l| l["tree"] == tree.as_str()).collect();
    let Some(brief) = on.iter().rfind(|l| l["event"] == "brief") else {
        return false;
    };
    if brief["hand"] != true {
        return false;
    }
    let ended = hand::ended(&on, t);
    let young = |s: &str| karo_os::iso::parse(s).is_some_and(|s| now - s < bound);
    brief["utc"].as_str().is_some_and(young) || ended.as_deref().is_some_and(young)
}

// The two halves of the test for a live builder: a process standing in the tree, and a running agent's brief naming it. A release
// by hand (`make builder-tree-release`) reads the same test.
pub use karo_gate_task_tree::builder_tree::occupied::{named, standing};

// The holds already said: each (tree, since) of a [`KIND`] finding in the watchdog's wake lines `lines` written at `after` or
// later. The caller gives an hour back ([`super::stall::AGAIN_S`]), which makes the finding hourly. A wake line with no time
// counts as said.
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

// The report that the hold `t` left under `common` (`<common>/karo-reports/<feature number>-<task>.md`, its tasks tried in order), with
// the time it was written. One older than the hold's `since` is an earlier run's and is not read.
#[must_use]
pub fn report(common: &Path, t: &Tree) -> Option<(f64, String)> {
    let since = karo_os::iso::parse(&t.since)?;
    let number = t.feature.split('-').next().unwrap_or(&t.feature);
    let dir = common.join("karo-reports");
    t.tasks.iter().find_map(|task| {
        let path = dir.join(format!("{number}-{task}.md"));
        let at = std::fs::metadata(&path).ok()?.modified().ok()?;
        let at = at.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs_f64();
        if !crate::dispatch::reap::not_before(at, since) {
            return None;
        }
        Some((at, std::fs::read_to_string(&path).ok()?))
    })
}

// The STATE line of the hold's report ([`report`]), which tells the session what is left to do.
#[must_use]
pub fn state(common: &Path, t: &Tree) -> Option<String> {
    report(common, t)?
        .1
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("STATE"))
        .map(|l| l.chars().take(240).collect())
}

// When the builder of the hold `t` ended with a question for the session, by its report ([`report`],
// `crate::dispatch::run::asks`): the report's time in seconds since the epoch. None where it asked nothing, or where a brief of the
// tree in the pool's log `pool` is later than the report, since that brief is the answer.
#[must_use]
pub fn asked(common: &Path, pool: &[serde_json::Value], t: &Tree) -> Option<f64> {
    let (at, text) = report(common, t)?;
    let tree = t.tree.display().to_string();
    let answered = pool
        .iter()
        .filter(|l| l["event"] == "brief" && l["tree"] == tree.as_str())
        .filter_map(|l| l["utc"].as_str().and_then(karo_os::iso::parse))
        .any(|b| b > at);
    (crate::dispatch::run::asks(&text) && !answered).then_some(at)
}

#[cfg(test)]
mod tests;
