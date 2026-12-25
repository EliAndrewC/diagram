// A free tree with work offered, and who is to fill it. Where the session hands out the work, the pick is a finding at once.
// Where the lane's runner does (`dispatch::run::refused::hands_out`), it briefs the tree itself and tries a refused brief again
// within a minute. The pick is then a finding only once the runner has had `bound` seconds (`dispatch::run::refused::FREE_S`) and
// has no brief under way, and the line names what the runner said when it was refused.
//
// The bound runs from the later of the tree's release and the task's first standing refusal, so that a tree long free with
// nothing to hand out still gives the runner its whole bound once a task can be handed out. It is said once for a free tree and
// then hourly ([`super::stall::AGAIN_S`]).
//
// THE LIGHT TREES ARE NOT THE RUNNER'S: a launcher of the session's fills them, one start at a time, up to a count of their own. So a
// light task is a finding only while fewer light builders work than that count and no light tree has changed hands for [`LIGHT_S`]:
// nothing fills them. Timed by the tree longest free, one the count never needs would be said each hour while the others fill
// (`light10`, the tenth tree of a count of nine, 12 times on 2026-12-24).

use crate::dispatch::run::refused::Standing;
use serde_json::{json, Value};

use super::Finding;

// The finding's kind in the watchdog's log.
pub const KIND: &str = "pick";

// How long the light trees stand unfilled before their work is a finding. The launcher waits up to five minutes between its tries, and
// longer while memory is short; of the light trees' 713 changes of hand on 2026-12-23 and 12-24, three came over an hour after the last.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub const LIGHT_S: f64 = 3600.0;

// The light trees, where a pick is a light builder's.
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    // The light builders at work, and how many the clone records at once.
    pub at_work: usize,
    pub count: usize,
    // When a light tree was last taken or freed (epoch seconds); 0 where there is none.
    pub changed: f64,
}

// How the runner's hand-out of one pick stands.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stood {
    // The light trees, for a light task: nothing else of this is read then.
    pub light: Option<Light>,
    // The tree that has been free longest and would take it, and since when (epoch seconds); none where only a tree not yet made
    // would.
    pub tree: Option<(String, f64)>,
    // The runner's refusals of it.
    pub refused: Option<Standing>,
}

// What [`finding`] asks of a clone whose runner hands out the work.
pub struct Runner<'a> {
    // Where the pick named stands.
    pub stood: &'a dyn Fn(&str) -> Stood,
    // Whether a brief of the runner's is under way.
    pub briefing: &'a dyn Fn() -> bool,
    pub now: f64,
    pub bound: f64,
    // The watchdog's log.
    pub log: &'a [Value],
}

// The finding of the work `picks` that a free tree is offered. `runner` is given where the lane's runner hands that work out.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub fn finding(picks: &[String], runner: Option<&Runner>) -> Option<Finding> {
    let first = picks.first()?;
    let Some(r) = runner else {
        return Some(Finding {
            kind: KIND,
            line: format!(
                "watchdog: a builder tree is free and make builder-next offers {first} - brief it"
            ),
            evidence: json!({"picks": picks}),
        });
    };
    picks.iter().find_map(|p| {
        let s = (r.stood)(p);
        if let Some(l) = &s.light {
            return unfilled(p, picks, l, r);
        }
        let free = s.tree.as_ref().map(|(_, at)| *at);
        let refused = s.refused.as_ref().map(|x| x.since);
        let since = free.into_iter().chain(refused).fold(0.0, f64::max);
        let key = s.tree.as_ref().map_or_else(
            || "a tree not made".to_owned(),
            |(tree, at)| format!("{tree} {}", super::stamp(*at)),
        );
        if r.now - since < r.bound || said(r.log, &key, r.now - super::stall::AGAIN_S) || (r.briefing)() {
            return None;
        }
        let tree = s.tree.as_ref().map_or_else(String::new, |(tree, _)| format!(" ({tree})"));
        let why = s.refused.map_or_else(
            || "its log holds no refusal of it".to_owned(),
            |x| format!("its brief, refused since {}, last said: {}", super::stamp(x.since), x.said),
        );
        let line = format!(
            "watchdog: a builder tree{tree} is free and the lane's runner has not filled it in {:.0} minutes - it has not started {p}: {why} - clear what refuses it, or brief {p} (make builder-next)",
            ((r.now - since) / 60.0).floor()
        );
        Some(Finding {
            kind: KIND,
            line,
            evidence: json!({"picks": picks, "key": key}),
        })
    })
}

// The finding of the light task `p` that nothing hands out (the module's doc).
fn unfilled(p: &str, picks: &[String], l: &Light, r: &Runner) -> Option<Finding> {
    let key = format!("light trees {}", super::stamp(l.changed));
    if l.at_work >= l.count
        || r.now - l.changed < LIGHT_S
        || said(r.log, &key, r.now - super::stall::AGAIN_S)
    {
        return None;
    }
    let line = format!(
        "watchdog: {} of {} light builders work and no light tree has been taken since {} - {p} is ready: start what fills them, or brief {p} (make builder-next)",
        l.at_work,
        l.count,
        super::stamp(l.changed)
    );
    Some(Finding {
        kind: KIND,
        line,
        evidence: json!({"picks": picks, "key": key}),
    })
}

// Whether a wake line of the watchdog's `log` written at `after` or later said the free tree keyed `key`.
fn said(log: &[Value], key: &str, after: f64) -> bool {
    log.iter()
        .filter(|l| l["event"] == "wake" && l["t"].as_f64().is_some_and(|t| t >= after))
        .flat_map(|l| l["found"].as_array().into_iter().flatten())
        .any(|f| f["kind"] == KIND && f["evidence"]["key"] == key)
}

#[cfg(test)]
mod tests;
