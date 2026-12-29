// A stage whose usual time has grown over days ([`CLIMB`]). [`super::slow`] holds a run to the median of the runs just before it, and that
// median climbs with them, so a landing once went from a few minutes to over half an hour in two days with nobody told. Here the green runs of the last day
// are held against those of the week around the same time a week before.
//
// The time a run takes is not enough. The GM, 2026-12-26: "greater build efficiency means more changes in each promotion, so theoretically promotion
// might get "worse" in terms of taking longer because of greater efficiency". So a climb is said only where the minutes a change
// carried cost have grown as well: fuller runs alone are no climb.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::{firsts, mid, Finding, Tier, CHECK, LAND};

pub const CLIMB: &str = "slow-climb";

// PROCESS: NONE - the seconds of a day
pub(super) const DAY_S: f64 = 86_400.0;
// GUESS: how many times its figure of a week before a stage's median, and its minutes a change, must stand at to be said. Over the lane's log of
// 2026-11-28 to 2026-12-27, asked every hour, it is said four times, each of validation as it slowed, and never of promotion.
// PROCESS: `COORDINATOR_KEPT_AWAKE.slow_climb_told`
const CLIMB_X: f64 = 1.5;
// GUESS: the least minutes the median must have grown by, since most of promotion's runs compile little and take under one.
// PROCESS: `COORDINATOR_KEPT_AWAKE.slow_climb_told`
const CLIMB_MIN: f64 = 2.0;
// GUESS: the least runs either time must hold, below which one odd run is the median.
// PROCESS: `COORDINATOR_KEPT_AWAKE.slow_climb_told`
const RUNS: usize = 5;
// How long the runs before are taken over, centered on a week before, so that one odd day is not what a stage is held to.
// PROCESS: `COORDINATOR_KEPT_AWAKE.slow_climb_told`
const BEFORE_D: (f64, f64) = (10.5, 3.5);
// GUESS: how long a climb said is not said again, unless the median has grown by [`CLIMB_X`] once more.
// PROCESS: `COORDINATOR_KEPT_AWAKE.slow_climb_told`
const QUIET_S: f64 = 7.0 * DAY_S;

// A stage's green runs over some time: their median minutes, the minutes each change they carried cost, the mean changes a run, and how many runs.
struct Usual {
    median: f64,
    a_change: f64,
    changes: f64,
    runs: usize,
}

// The [`Usual`] of `runs`, each its end, its minutes and its changes, over those ended after `from` and by `to`; none under [`RUNS`].
fn usual(runs: &[(f64, f64, f64)], from: f64, to: f64) -> Option<Usual> {
    let of: Vec<_> = runs.iter().filter(|r| r.0 > from && r.0 <= to).collect();
    if of.len() < RUNS {
        return None;
    }
    let changes: f64 = of.iter().map(|r| r.2).sum();
    #[expect(clippy::cast_precision_loss, reason = "the runs of a week")]
    let n = of.len() as f64;
    Some(Usual {
        median: mid(of.iter().map(|r| r.1).collect()),
        a_change: of.iter().map(|r| r.1).sum::<f64>() / changes,
        changes: changes / n,
        runs: of.len(),
    })
}

// `tier`'s green runs in `lines`: each one's end in seconds, its minutes and the changes its start line names. A run whose start names none is left out.
fn runs(lines: &[Value], tier: &Tier) -> Vec<(f64, f64, f64)> {
    let starts = lines
        .iter()
        .filter(|l| tier.holds(l) && l["event"] == tier.start);
    let carried: BTreeMap<&str, usize> = starts
        .filter_map(|l| Some((l[tier.id].as_str()?, l["changes"].as_array()?.len())))
        .filter(|(_, n)| *n > 0)
        .collect();
    firsts(lines, tier)
        .into_iter()
        .filter_map(|l| {
            let at = karo_os::iso::parse(l["utc"].as_str()?)?;
            let n = *carried.get(l[tier.id].as_str()?)?;
            #[expect(clippy::cast_precision_loss, reason = "the changes of a run")]
            let n = n as f64;
            Some((at, l["minutes"].as_f64()?, n))
        })
        .collect()
}

// The days a climb at `now` is held against, and the day it is said of.
pub(super) fn spans(now: f64) -> ((f64, f64), (f64, f64)) {
    let ago = |days: f64| now - days * DAY_S;
    ((ago(BEFORE_D.0), ago(BEFORE_D.1)), (ago(1.0), now))
}

// Whether the watchdog's log `log` said a climb of `tier` in the [`QUIET_S`] before `now`, at a median `median` is not far past.
fn told(log: &[Value], tier: &Tier, now: f64, median: f64) -> bool {
    log.iter()
        .filter(|l| l["event"] == "wake")
        .flat_map(|l| l["found"].as_array().into_iter().flatten())
        .filter(|f| f["kind"] == CLIMB && f["evidence"]["check"] == tier.check)
        .any(|f| {
            let e = &f["evidence"];
            let recent = e["at"].as_f64().is_some_and(|t| now - t < QUIET_S);
            recent && e["median"].as_f64().is_some_and(|m| median < m * CLIMB_X)
        })
}

// The climb of `tier` at `now` by the lane's `lines`, where it stands and `log` has not said it.
#[must_use]
pub fn climb(lines: &[Value], log: &[Value], tier: &Tier, now: f64) -> Option<Finding> {
    let runs = runs(lines, tier);
    let (was, day) = spans(now);
    let last = usual(&runs, day.0, day.1)?;
    let before = usual(&runs, was.0, was.1)?;
    let grown = last.median >= before.median * CLIMB_X
        && last.median - before.median >= CLIMB_MIN
        && last.a_change >= before.a_change * CLIMB_X;
    if !grown || told(log, tier, now, last.median) {
        return None;
    }
    let of = |u: &Usual| {
        format!(
            "{:.1} minutes, {:.1} a change, {:.1} change(s) a run, over {} green runs",
            u.median, u.a_change, u.changes, u.runs
        )
    };
    let line = format!(
        "watchdog: {}'s usual time has climbed: {} in the last day, where a week before it was {} - more changes a run do not explain it: the \
         checks of its run lines in karo-lane/lane.jsonl give each step's minutes; find the step that grew, and name the open task that mends it or file \
         one (make task-add)",
        tier.name,
        of(&last),
        of(&before)
    );
    Some(Finding {
        kind: CLIMB,
        line,
        evidence: json!({"at": now, "check": tier.check, "median": last.median, "median_before": before.median, "a_change": last.a_change,
            "a_change_before": before.a_change}),
    })
}

// The climbs of both tiers.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.slow_climb_told`
pub fn found(lines: &[Value], log: &[Value], now: f64) -> Vec<Finding> {
    [CHECK, LAND]
        .iter()
        .filter_map(|t| climb(lines, log, t, now))
        .collect()
}

#[cfg(test)]
mod tests;
