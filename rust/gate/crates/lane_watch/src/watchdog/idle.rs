// PROCESS: `COORDINATOR_KEPT_AWAKE.promotion_idle`
//
// Promotion standing idle: changes wait on `staging` to be promoted and no batch is in test. A check that runs too long and a red
// that stands are found elsewhere ([`super::progress`], [`super::stall`]), and neither sees a tier that has nothing in test at all.
//
// - The clock ([`idle`]) starts when both are true: at the later of the last batch's end ([`ended`]) and the oldest waiting
//   change's arrival on `staging`, by the branch's reflog ([`live::staged`]). A batch's own minutes of testing are never counted.
// - The line says since when, and what the runner has done in that time ([`doing`]), so that its reader can act: the lock it waits
//   for and whose it is, its tools asked for, no runner alive, how often it was started again, a repair nobody works.
// - It is said once past [`IDLE_S`] and again each [`AGAIN_S`] that the freeze lasts.
// - What is held on purpose ([`purpose`]) is named as that, once, and called no freeze: a lane hold with no runner alive, or a
//   change that waits on a repair in work. A hold under which the tier has run stopped validation alone, and promotion goes on, so
//   it silences nothing here, a runner that died under it least of all.
//
// This is the one alarm for it. `make lane-wait` has none of its own, and its heartbeat stands back once this has been said
// ([`said_since`]).

use std::path::Path;

use serde_json::{json, Value};

use super::stall::{period, said};
use super::{stamp, Finding};
use crate::tier::TIER;

// GUESS knob (`LANE_PROMOTION_IDLE_S`): how long changes may wait on `staging` with no batch in test before it is said. Over the 392
// gaps between batches of 2026-12-21T18:33Z to 2026-12-24T18:31Z the median was 28 seconds, the 95th percentile 130 and the 97th 392;
// 17 were 3 minutes or longer, each a real stop.
// PROCESS: GUESS
pub const IDLE_S: f64 = 3.0 * 60.0;
pub const IDLE_KNOB: &str = "LANE_PROMOTION_IDLE_S";
// GUESS knob (`LANE_PROMOTION_IDLE_AGAIN_S`): the period at which a freeze that lasts is said again.
// PROCESS: GUESS
pub const AGAIN_S: f64 = 10.0 * 60.0;
pub const AGAIN_KNOB: &str = "LANE_PROMOTION_IDLE_AGAIN_S";

// The finding's kind in the watchdog's log.
pub const IDLE: &str = "promotion-idle";

// The bounds, each its knob's value or its default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub idle_s: f64,
    pub again_s: f64,
}

impl Bounds {
    // The bounds from `env`, a knob that is no number the error.
    //
    // # Errors
    // A knob that is no number.
    pub fn of(env: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        Ok(Self {
            idle_s: crate::locks::knob(env, IDLE_KNOB, IDLE_S)?,
            again_s: crate::locks::knob(env, AGAIN_KNOB, AGAIN_S)?,
        })
    }
}

// What waits on `staging`: its tip, how many changes `develop` lacks, the oldest in a few words, and when that one arrived.
#[derive(Debug, Clone, PartialEq)]
pub struct Staged {
    pub tip: String,
    pub count: usize,
    pub oldest: String,
    pub since: f64,
}

// How a repair that promotion waits on stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Repair {
    // A builder or the lane's runner has it.
    Worked,
    // Open with nobody at work on it, and why.
    Unworked(String),
    Closed,
}

// What the finding is read from. The two that cost most are handed in as calls, made only once the bound has passed.
pub struct Seen<'a> {
    // The lane's log.
    pub lines: &'a [Value],
    pub staged: &'a Staged,
    // Whether the tier's runner lives, and whether its supervisor does, which starts a dead runner again.
    pub runner: bool,
    pub supervisor: bool,
    // The standing lane hold: when it was placed (none where its time does not parse), and the hold said in a few words.
    pub hold: Option<(Option<f64>, String)>,
    // The repair for which `develop` is held short of a change (`lane_log::promotion::held_short`); empty for a ruling awaited.
    pub short: &'a dyn Fn() -> Option<String>,
    pub repair: &'a dyn Fn(&str) -> Repair,
}

// A line's `utc` as epoch seconds.
fn at(l: &Value) -> Option<f64> {
    l7r_base::iso::parse(l["utc"].as_str()?)
}

// The tier's lines of `lines` from its last snapshot on, that snapshot first; all of them where it took none.
fn batch(lines: &[Value]) -> Vec<&Value> {
    let last = lines
        .iter()
        .rposition(|l| l["event"] == "snapshot" && l["tier"] == TIER);
    lines[last.unwrap_or(0)..]
        .iter()
        .filter(|l| l["tier"] == TIER)
        .collect()
}

// Whether `l` shows the batch `id` over. A red batch is still in work while its cause is searched for: runs and moves of a `prefix`
// follow its first `run`, minutes apart, and an `owed` line that names neither a repair nor a mend comes before the search. A line
// of the runner's own round (its tools asked for, a start, a stop, a change waited for) is written between batches alone.
fn ends(l: &Value, id: &Value) -> bool {
    let event = l["event"].as_str().unwrap_or_default();
    if ["rebuild", "start", "stop", "restart", "waits", "kept"].contains(&event) {
        return true;
    }
    if l["id"] != *id || !l["prefix"].is_null() {
        return false;
    }
    match event {
        "moved" => true,
        "run" => super::progress::green(l),
        "owed" => l["repair"].is_string() || !l["fixed"].is_null() || l["why"] != "check-red",
        _ => false,
    }
}

// When the tier's last batch ended (epoch seconds); none while one is in test. With nothing `alive` to go on with it, a batch is over
// at its last line. A tier that has written no line has been idle from the start.
#[must_use]
pub fn ended(lines: &[Value], alive: bool) -> Option<f64> {
    let batch = batch(lines);
    let Some(first) = batch.first() else {
        return Some(0.0);
    };
    let over = batch.iter().find(|l| ends(l, &first["id"]));
    match over {
        Some(l) => at(l),
        None if alive => None,
        None => batch.iter().rev().find_map(|l| at(l)),
    }
}

// The repair that promotion waits on: the one it is held short for, or the one a red batch of `staging`'s very tip filed, since the
// tier runs no commit twice that ran red. Empty where it waits for a ruling of the round arbiter.
fn waited(s: &Seen) -> Option<String> {
    let red = || {
        let run = s.lines.iter().rev().find(|l| {
            l["event"] == "run"
                && l["tier"] == TIER
                && l["snapshot"] == s.staged.tip.as_str()
                && !super::progress::green(l)
        })?;
        s.lines
            .iter()
            .rev()
            .find(|l| l["event"] == "owed" && l["tier"] == TIER && l["id"] == run["id"])?["repair"]
            .as_str()
            .map(str::to_owned)
    };
    (s.short)().or_else(red)
}

// What holds promotion on purpose, in a few words: a lane hold with no runner alive, under which the tier has neither started nor
// taken a snapshot, or the repair `waits` being worked.
fn purpose(s: &Seen, waits: Option<&(String, Repair)>) -> Option<String> {
    let ran = |placed: f64| {
        let batch = batch(s.lines);
        let mut began = batch
            .iter()
            .filter(|l| l["event"] == "start" || l["event"] == "snapshot");
        began.any(|l| at(l).is_some_and(|t| t > placed))
    };
    let held = s
        .hold
        .as_ref()
        .filter(|(placed, _)| !s.runner && !s.supervisor && !placed.is_some_and(ran));
    if let Some((_, h)) = held {
        return Some(format!(
            "a lane hold stands ({h}); make lane-release lifts it"
        ));
    }
    waits
        .filter(|(_, r)| *r == Repair::Worked)
        .map(|(id, _)| format!("it waits on repair {id}, which is in work"))
}

// The lock that the runner waits for, by the tier's lines `after`: the last `lock-wait` with no `lock-waited` of its lock nor a start
// since.
fn lock<'a>(after: &[&'a Value]) -> Option<&'a Value> {
    let i = after.iter().rposition(|l| l["event"] == "lock-wait")?;
    let over = after[i + 1..].iter().any(|l| {
        l["event"] == "start" || (l["event"] == "lock-waited" && l["lock"] == after[i]["lock"])
    });
    (!over).then_some(after[i])
}

// What the runner has done since the last batch, from the tier's lines of it and the repair it `waits` on.
fn doing(s: &Seen, waits: Option<&(String, Repair)>) -> String {
    let batch = batch(s.lines);
    let last = batch.last().map(|l| {
        let why: String = l["why"].as_str().unwrap_or("").chars().take(120).collect();
        let why = if why.is_empty() {
            why
        } else {
            format!(" ({why})")
        };
        format!(
            "{} at {}{why}",
            l["event"].as_str().unwrap_or("?"),
            l["utc"].as_str().unwrap_or("?")
        )
    });
    let last = last.unwrap_or_else(|| "none".to_owned());
    if !s.runner {
        return if s.supervisor {
            format!(
                "no runner is alive and its supervisor is about to start one, the last line {last}"
            )
        } else {
            format!(
                "no runner is alive, the last line {last}: make lane-start TIER=check starts it"
            )
        };
    }
    let mut out = Vec::new();
    let starts = batch.iter().filter(|l| l["event"] == "start").count();
    if starts > 0 {
        out.push(format!("it was started again {starts} time(s)"));
    }
    if let Some(l) = lock(&batch) {
        let whose = l["holder"].as_u64().map_or_else(
            || "its holder not found".to_owned(),
            |pid| format!("held by pid {pid}: {}", l["who"].as_str().unwrap_or("?")),
        );
        out.push(format!(
            "it waits for the lock {}, said at {}, {whose}",
            l["lock"].as_str().unwrap_or("?"),
            l["utc"].as_str().unwrap_or("?")
        ));
    } else if batch.last().is_some_and(|l| l["event"] == "rebuild") {
        out.push(format!("it waits for its tools to be built, {last}"));
    }
    out.extend(waits.map(|(id, r)| match r {
        _ if id.is_empty() => "it waits for the round arbiter's ruling".to_owned(),
        Repair::Unworked(why) => format!("it waits on repair {id}, which nobody works ({why})"),
        _ => format!("it waited on repair {id}, which is closed"),
    }));
    out.push(format!("its last line: {last}"));
    out.join("; ")
}

// The finding of promotion idle at `now`, where `s` shows it so past the bound and `log`, the watchdog's log, has not said it this
// period.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.promotion_idle`
pub fn idle(s: &Seen, log: &[Value], now: f64, b: &Bounds) -> Option<Finding> {
    let since = ended(s.lines, s.runner || s.supervisor)?.max(s.staged.since);
    let n = period(since, now, b.idle_s, b.again_s)?;
    let waits = waited(s).map(|id| {
        let state = (s.repair)(&id);
        (id, state)
    });
    let purpose = purpose(s, waits.as_ref());
    let from = stamp(since);
    let k = purpose
        .as_ref()
        .map_or_else(|| format!("{from}#{n}"), |_| format!("{from}#on-purpose"));
    if said(log, IDLE, &k) {
        return None;
    }
    let work = format!(
        "{} change(s) wait on staging, the oldest {}, and no batch has been in test for {:.0} minutes (since {from})",
        s.staged.count,
        s.staged.oldest,
        ((now - since) / 60.0).floor()
    );
    let line = purpose.as_ref().map_or_else(
        || {
            format!(
                "watchdog: PROMOTION STANDS IDLE: {work} - its runner: {} - make lane shows its state; said again each {:.0} minutes \
                 it lasts",
                doing(s, waits.as_ref()),
                b.again_s / 60.0
            )
        },
        |p| format!("watchdog: promotion is held on purpose, no freeze: {p} - {work}; said once"),
    );
    Some(Finding {
        kind: IDLE,
        line,
        evidence: json!({"key": k, "since": from, "changes": s.staged.count, "on_purpose": purpose.is_some()}),
    })
}

// Whether the watchdog under `common` has said promotion idle since the tier's last snapshot in the lane's log `full`. The wait's
// heartbeat then stands back, because its own stall counts the same work.
#[must_use]
pub fn said_since(common: &Path, full: &[Value]) -> bool {
    let idle = |l: &Value| {
        l["event"] == "wake"
            && l["found"]
                .as_array()
                .is_some_and(|f| f.iter().any(|f| f["kind"] == IDLE))
    };
    let snapshot = full
        .iter()
        .rev()
        .find(|l| l["event"] == "snapshot" && l["tier"] == TIER)
        .and_then(at);
    l7r_lane::lane_wake::watchdog::newest(common, &idle)
        .and_then(|l| l["t"].as_f64())
        .is_some_and(|t| t > snapshot.unwrap_or(0.0))
}

pub mod live;

#[cfg(test)]
mod tests;
