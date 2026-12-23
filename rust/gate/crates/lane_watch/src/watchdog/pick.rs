// A free tree with work offered, and who is to fill it. Where the session hands out the work, the pick is a finding at once.
// Where the lane's runner does (`dispatch::run::refused::hands_out`), it briefs the tree itself and tries a refused brief again
// within a minute. The pick is then a finding only once the runner has had `bound` seconds (`dispatch::run::refused::FREE_S`) and
// has no brief under way, and the line names what the runner said when it was refused.
//
// The bound runs from the later of the tree's release and the task's first standing refusal, so that a tree long free with
// nothing to hand out still gives the runner its whole bound once a task can be handed out. It is said once for a free tree and
// then hourly ([`super::stall::AGAIN_S`]).

use crate::dispatch::run::refused::Standing;
use serde_json::{json, Value};

use super::Finding;

// The finding's kind in the watchdog's log.
pub const KIND: &str = "pick";

// How the runner's hand-out of one pick stands.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stood {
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

// Whether a wake line of the watchdog's `log` written at `after` or later said the free tree keyed `key`.
fn said(log: &[Value], key: &str, after: f64) -> bool {
    log.iter()
        .filter(|l| l["event"] == "wake" && l["t"].as_f64().is_some_and(|t| t >= after))
        .flat_map(|l| l["found"].as_array().into_iter().flatten())
        .any(|f| f["kind"] == KIND && f["evidence"]["key"] == key)
}

#[cfg(test)]
mod tests;
