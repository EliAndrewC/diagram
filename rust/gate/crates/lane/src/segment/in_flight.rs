// WHAT A RUNNER STOPPED AT ONCE WOULD LOSE (497 T86): the words `make lane-stop NOW=1` says of each runner where no `TIER=` names the
// one to end, read from the lane's log as the status line reads it - the open batch or the snapshot, its state, and the minutes
// of the work in flight. A batch is resumed at the runner's next start, so what it loses is the attempt in flight, counted from the line
// that began it; a snapshot is cut afresh, so the whole of it is lost, its bisection too, counted from its `snapshot` line. WHY: on 2026-12-20
// promotion's check-3369 was thrown away after 23 minutes to end validation's batch, by a stop that said nothing of it.

use std::path::Path;

use l7r_gate_reviews::reviews::tier_review;
use serde_json::Value;

use super::{last_batch, promoting, promotion_line, promotion_run, Promoting};
use crate::log;

// The lane's log under `common`, its lines newest first, for a reading of it.
fn newest<T>(common: &Path, read: impl FnOnce(&[&str]) -> T) -> T {
    let text = std::fs::read_to_string(log::path(common)).unwrap_or_default();
    read(&text.lines().rev().collect::<Vec<_>>())
}

// The whole minutes from `utc` to `now` (seconds since the epoch), none below 0.
fn minutes(utc: &Value, now: f64) -> String {
    let from = l7r_base::iso::epoch(utc.as_str().unwrap_or_default());
    format!("{:.0} min", ((now - from) / 60.0).max(0.0).floor())
}

// Whether a batch's line `x` begins an attempt: the gate runs, or runs again, from it.
fn begins(x: &Value) -> bool {
    match x["event"].as_str().unwrap_or_default() {
        "batch" | "carry" | "again" | "run" | "fixed" | "taken" | "eject" => true,
        "flaky" => x["again"] == true,
        "stop" => x[l7r_lane::lane_log::OPEN_FIELD] == true,
        _ => false,
    }
}

// What the lane's runner (validation) would lose at `now`.
pub(crate) fn validation(common: &Path, now: f64) -> String {
    let replies = std::fs::read_to_string(tier_review::path(common)).unwrap_or_default();
    newest(common, |lines| {
        let Some(b) = last_batch(lines, &replies) else {
            return "no batch open, nothing to lose".to_owned();
        };
        let id = b.line["batch"].as_str().unwrap_or_default();
        if l7r_lane::validation::off(common) {
            return format!("batch {id} parked (validation is off), nothing to lose");
        }
        let words = format!("batch {id} ({})", b.state);
        let runs = ["gate", "rechecking", "pushing", "splitting", "ejecting"];
        if !runs.iter().any(|w| b.state.starts_with(w)) {
            return format!("{words}, no attempt in flight");
        }
        // the runner's own last start too: a batch it resumed is gated again from there
        let began = lines
            .iter()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .find(|x| {
                (x["batch"] == b.line["batch"] && begins(x))
                    || (x["event"] == "start" && x["tier"].is_null())
            })
            .unwrap_or_default();
        format!(
            "{words}, its attempt {} in: run again from its start at the next make lane-start",
            minutes(&began["utc"], now)
        )
    })
}

// What the correctness tier's runner (promotion) would lose at `now`.
pub(crate) fn promotion(common: &Path, now: f64) -> String {
    let none = "no check in flight, nothing to lose".to_owned();
    let ours: Vec<Value> = newest(common, |lines| {
        lines
            .iter()
            .filter(|l| promotion_line(l))
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect()
    });
    let Some(at) = ours.iter().position(|v| v["event"] == "snapshot") else {
        return none;
    };
    let v = &ours[at];
    match promoting(v, &ours[..at], promotion_run(&ours[at..]) > 1) {
        Some(Promoting::Is(state)) => format!(
            "{} ({state}), {} in: thrown away, a new check cut at the next make lane-start",
            v["id"].as_str().unwrap_or_default(),
            minutes(&v["utc"], now)
        ),
        _ => none,
    }
}

#[cfg(test)]
mod tests;
