// The promotion's heartbeat. The lane's own heartbeat (`l7r_lane::lane_wake::heartbeat`) says that work waits too long to reach
// `develop` and what waits, but not why the correctness tier takes no snapshot, and nothing else tells of a repair that no
// builder takes up. So `make lane-wait` also looks for two stalls, and writes each as an `owed` line, which ends the wait and
// which the prompt hook (`clone-sync-hooks`) shows like any other:
//
// - The tier frozen ([`frozen`]): `staging` is ahead of `develop` and the correctness tier has taken no snapshot for
//   [`FROZEN_S`]. The clock starts at the later of its last snapshot and the oldest waiting change's commit time. A change
//   carried onto `staging` keeps the time it was made, so the clock can start early, which costs an early wake and never a missed
//   one. The line names the oldest wait and why the tier stands, read from the tier's own lines since that snapshot. It is said
//   once for each period of [`FROZEN_S`] that the freeze lasts, keyed by the clock's start and the period's number and not by
//   `develop`'s tip, which a filing moves.
// - A repair no builder holds ([`unheld`]): an open repair entry, filed [`UNHELD_S`] or more ago, that no pool tree holds and the
//   lane's runner does not own, with why `make builder-next` passes it over (or `ready` where it does not). It is said once a
//   repair, because one set aside on purpose would otherwise wake the session again and again.
//
// Both are asked only where nothing is stranded, so that a line naming a dead runner comes first.

use std::path::Path;

use serde_json::{json, Value};

use crate::log;
use crate::tier::TIER;
use crate::waiting::{ahead, Change};

// GUESS knob (`LANE_TIER_FROZEN_S`): how long the correctness tier may take no snapshot while `staging` stands ahead of `develop`
// before the wait says so, and the period at which it says so again. A healthy tier starts a snapshot within a poll of `staging`
// moving (`check-tier-wait-s` at 0). Over 1,725 runs measured, a snapshot took a median 1.2 minutes, 10.4 at the 95th percentile
// and 78.5 at the longest, so half an hour is about three times the 95th percentile.
// PROCESS: GUESS
pub const FROZEN_S: f64 = 30.0 * 60.0;
pub const FROZEN_KNOB: &str = "LANE_TIER_FROZEN_S";
// GUESS knob (`LANE_REPAIR_UNHELD_S`): how long an open repair entry may stand with no builder's tree holding it before the wait
// says so. Over 280 entries measured, the brief came a median 1 minute after the filing and 11 at the 90th percentile, so half an
// hour is well past an ordinary wait.
// PROCESS: GUESS
pub const UNHELD_S: f64 = 30.0 * 60.0;
pub const UNHELD_KNOB: &str = "LANE_REPAIR_UNHELD_S";
// GUESS: the least seconds between two askings of the open repairs ([`Watch::unheld`]), which read two logs and call git. A
// repair waits its [`UNHELD_S`] anyway, so a minute more is nothing. The heartbeat is asked no more often than this either
// (`crate::wake::step`).
// PROCESS: GUESS
pub const ASK_S: f64 = 60.0;
// The `why` of the frozen tier's `owed` line. With the line's `since` and `period` it tells the wait that this period has been
// said.
pub const FROZEN: &str = "frozen";
// What an unheld repair `make builder-next` would offer is said to wait on.
pub const READY: &str = "ready: no builder briefed for it";
// The `why` of the unheld repairs' `owed` line, whose `repairs` tell the wait which repairs have been said.
pub const UNHELD: &str = "unheld";

// What the wait asks for these wakes, handed in so a test drives them.
#[derive(Clone, Copy)]
pub struct Watch<'a> {
    // [`FROZEN_S`], or its knob.
    pub frozen_s: f64,
    // [`UNHELD_S`], or its knob.
    pub unheld_s: f64,
    // Whether the correctness tier's runner holds its lock.
    pub tier_alive: &'a dyn Fn() -> bool,
    // The open repair entries no builder holds and the lane's runner does not own, each id with why ([`unheld_of`]).
    pub unheld: &'a dyn Fn() -> Vec<(String, String)>,
}

// A line's `utc` as epoch seconds.
fn at(l: &Value) -> Option<f64> {
    l7r_base::iso::parse(l["utc"].as_str()?)
}

// The first ten characters of a sha.
fn short(s: &str) -> &str {
    s.get(..10).unwrap_or(s)
}

// The index of the tier's last `snapshot` line of `full` (the lane's log whole, the tier's lines kept).
fn last_snapshot(full: &[Value]) -> Option<usize> {
    full.iter()
        .rposition(|l| l["event"] == "snapshot" && l["tier"] == TIER)
}

// Why the tier stands, read from its lines of `full` since its last snapshot (all of them where it took none) and its runner.
fn why(full: &[Value], tier_alive: bool, now: f64) -> Vec<String> {
    let last = last_snapshot(full);
    let after: Vec<&Value> = full[last.map_or(0, |i| i + 1)..]
        .iter()
        .filter(|l| l["tier"] == TIER)
        .collect();
    let mut why = Vec::new();
    if !tier_alive {
        why.push(
            "the correctness tier's runner is not running (make lane-start starts it)".to_owned(),
        );
    }
    if let Some(s) = last.map(|i| &full[i]) {
        let id = s["id"].as_str().unwrap_or_default();
        let run = after
            .iter()
            .rev()
            .find(|l| l["event"] == "run" && l["id"] == id);
        match run {
            None => why.push(format!(
                "its snapshot {id} has not finished ({:.0} minutes since it started; its attempt file l7r-lane/attempts/{id}.log)",
                at(s).map_or(0.0, |t| (now - t) / 60.0)
            )),
            Some(r) if r["red"].as_array().is_some_and(|a| !a.is_empty()) => why.push(format!(
                "its snapshot {id} ended red ({}) and was not run again",
                r["red"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")
            )),
            Some(_) => {}
        }
    }
    if let Some(w) = after.iter().rev().find(|l| l["event"] == "waits") {
        why.push(format!(
            "its snapshot is cut short at {}, which waits on repair {}",
            short(w["change"].as_str().unwrap_or_default()),
            w["repair"].as_str().unwrap_or("?")
        ));
    }
    let mut owes: Vec<String> = Vec::new();
    for o in after.iter().filter(|l| l["event"] == "owed") {
        let said = match o["repair"].as_str() {
            Some(r) => format!("repair {r} ({})", o["why"].as_str().unwrap_or("?")),
            None => o["why"].as_str().unwrap_or("?").to_owned(),
        };
        if !owes.contains(&said) {
            owes.push(said);
        }
    }
    if !owes.is_empty() {
        why.push(format!("it owes {}", owes.join(", ")));
    }
    let starts = after.iter().filter(|l| l["event"] == "start").count();
    if starts > 0 {
        why.push(format!(
            "its runner started {starts} time(s) since with no snapshot taken"
        ));
    }
    if why.is_empty() {
        why.push("no line of the tier says why".to_owned());
    }
    why
}

// The fields of the frozen tier's `owed` line at `now`, where one is owed: `changes` (`develop..staging`, oldest first, `develop`
// at `develop`) is not empty, the tier has taken no snapshot in `full` for `bound` seconds - counted from the later of its last
// snapshot and the oldest change's commit time - and this period of this freeze has not been said.
#[must_use]
pub fn frozen(
    full: &[Value],
    develop: &str,
    changes: &[Change],
    tier_alive: bool,
    now: f64,
    bound: f64,
) -> Option<Value> {
    let oldest = changes.first()?;
    let snap = last_snapshot(full).map(|i| &full[i]);
    let since = snap.and_then(at).map_or(oldest.at, |t| t.max(oldest.at));
    let quiet = now - since;
    if quiet < bound {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "quiet >= bound > 0 here, so the floored ratio is a small positive count"
    )]
    let period = (quiet / bound).floor() as u64;
    let said = full.iter().any(|l| {
        l["event"] == "owed"
            && l["why"] == FROZEN
            && l["period"] == period
            && l["since"].as_f64() == Some(since)
    });
    if said {
        return None;
    }
    let last = snap.map_or("none in the log".to_owned(), |s| {
        format!(
            "its last {} at {}",
            s["id"].as_str().unwrap_or("?"),
            s["utc"].as_str().unwrap_or("?")
        )
    });
    let subject: String = oldest.subject.chars().take(60).collect();
    let line = format!(
        "lane: the correctness tier has taken no snapshot for {:.0} minutes ({last}) while staging stands {} commit(s) ahead of develop ({}) - the oldest waiting: {} {subject} ({:.0} minutes); why: {} - make lane shows its state; this line comes again each {:.0} minutes the freeze lasts (477 T104)",
        quiet / 60.0,
        changes.len(),
        short(develop),
        short(&oldest.sha),
        (now - oldest.at) / 60.0,
        why(full, tier_alive, now).join("; "),
        bound / 60.0
    );
    Some(json!({"why": FROZEN, "develop": develop, "since": since, "period": period, "line": line}))
}

// The fields of the unheld repairs' `owed` line at `now`, where one is owed. It names each of `open` (id, why it is not held)
// whose first entry in `entries` (`repairs.jsonl`) was filed `bound` seconds or more ago and that no [`UNHELD`] line of `lane`
// has named. An entry whose filing time does not parse is not said.
#[must_use]
pub fn unheld(
    entries: &[Value],
    open: &[(String, String)],
    lane: &[Value],
    now: f64,
    bound: f64,
) -> Option<Value> {
    let said = |id: &str| {
        lane.iter().any(|l| {
            l["event"] == "owed"
                && l["why"] == UNHELD
                && l["repairs"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|r| r == id))
        })
    };
    let due: Vec<(&str, f64, &str)> = open
        .iter()
        .filter(|(id, _)| !said(id))
        .filter_map(|(id, why)| {
            let filed = entries
                .iter()
                .find(|e| e["repair"] == id.as_str())
                .and_then(at)?;
            (now - filed >= bound).then_some((id.as_str(), now - filed, why.as_str()))
        })
        .collect();
    if due.is_empty() {
        return None;
    }
    let named: Vec<String> = due
        .iter()
        .map(|(id, age, why)| format!("{id} (filed {:.0} minutes ago; {why})", age / 60.0))
        .collect();
    let said_line = format!(
        "lane: {} repair(s) owed with no builder holding them past {:.0} minutes: {} - make builder-next names what can be handed out, make lane lists the lane's repairs (477 T104)",
        due.len(),
        bound / 60.0,
        named.join(", ")
    );
    let ids: Vec<&str> = due.iter().map(|(id, _, _)| *id).collect();
    Some(json!({"why": UNHELD, "repairs": ids, "line": said_line}))
}

// Whether the correctness tier's runner holds its lock under `common` ([`Watch::tier_alive`]).
pub fn tier_alive_of(common: &Path) -> impl Fn() -> bool + '_ {
    move || l7r_lane::lane_wake::lock_held(common, l7r_lane::lane_wake::CHECK_LOCK)
}

// The open repair entries under `common` no builder's tree holds and the lane's runner does not own (`repairs::offer` over the
// pool's held trees), each id with why it is passed over - `ready` where `make builder-next` would offer it.
pub fn unheld_of(common: &Path) -> impl Fn() -> Vec<(String, String)> + '_ {
    use l7r_queue::builder_queue::repairs::{offer, RUNNER_DUE, RUNNER_OWNS};
    move || {
        let held: Vec<_> = l7r_base::builder_pool::read(common)
            .into_iter()
            .filter(|t| !t.free())
            .collect();
        let o = offer(common, &held);
        // both lists go through one chain, so that a test with either kind of entry runs every closure
        let ready = o.ready.into_iter().map(|r| (r, READY.to_owned()));
        ready
            .chain(o.passed)
            .filter(|(_, w)| !w.starts_with("in flight") && w != RUNNER_OWNS && w != RUNNER_DUE)
            .map(|(r, w)| (r.id, w))
            .collect()
    }
}

// The repair entries of `repairs.jsonl` under `common`.
fn entries(common: &Path) -> Vec<Value> {
    log::lines_of(&common.join(log::DIR).join(crate::repairs::FILE))
}

// One poll's step of the wait: writes the frozen tier's `owed` line, or else the unheld repairs', which are asked only once
// [`ASK_S`] has passed since `asked`, and moves `asked` when it asks them. Whether it wrote one.
//
// # Errors
//
// The line that could not be written.
pub fn step(
    common: &Path,
    p: &Watch,
    full: &[Value],
    now: f64,
    asked: &mut f64,
) -> Result<bool, String> {
    let mut fields = ahead(common).and_then(|(develop, changes)| {
        frozen(full, &develop, &changes, (p.tier_alive)(), now, p.frozen_s)
    });
    if fields.is_none() && now - *asked >= ASK_S {
        *asked = now;
        fields = unheld(&entries(common), &(p.unheld)(), full, now, p.unheld_s);
    }
    let Some(mut fields) = fields else {
        return Ok(false);
    };
    // under a recorded lane hold the lane rests by choice: the line, whichever of the two it is, is kept but wakes no one
    if super::stopped(common) {
        fields[l7r_lane::lane_wake::INFO] = serde_json::json!(true);
    }
    log::append(
        common,
        &l7r_gate_core::record::repo::utc_now(),
        "owed",
        &fields,
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests;
