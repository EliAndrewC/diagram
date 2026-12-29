// What is logged and wakes nobody ([`left`]), and the news for the GM that has waited its time ([`due`]).
//
// - A finding may ask nothing of the session ([`silent`]). An [`EVENT`] line of the watchdog's log holds it, as a wake's line would, so that
//   it is not found again before its time.
// - News for the GM that stops no work stands on the owed list (`karo_lane::owed_due::news`). The GM's next message has it told, all of it
//   together; without one the watch wakes the session once the first of it is due.
// - [`tally`] counts both, for `make watchdog-report`.
//
// PROCESS: COORDINATOR_KEPT_AWAKE.asks_nothing_kept

use std::path::Path;

use karo_lane::owed_due::{self, news};
use serde_json::{json, Value};

use super::{record, said, stamp, state, Finding};

// The log's line of what was kept without a wake.
pub const EVENT: &str = "kept";
// The kind of news for the GM, kept or due.
pub const NEWS: &str = "gm-news";
// How long the log is read back for the guard gone: it is found hourly, so a second finding within this is of one no turn's end has started.
// PROCESS: GUESS
const GUARD_S: f64 = 1.5 * super::stall::AGAIN_S;

// Whether `kind` asks nothing at `now`: a process change's damage, whose task is filed before it is found; and the guard gone, which the
// end of the session's next turn starts again, at its first finding. An hour on, with no such turn, it wakes the session: the watchdog
// that died then would wake nobody.
// PROCESS: COORDINATOR_KEPT_AWAKE.asks_nothing_kept
fn silent(common: &Path, now: f64, kind: &str) -> bool {
    let kept = |l: &Value| {
        let mut found = l["found"].as_array().into_iter().flatten();
        l["event"] == EVENT && found.any(|f| f["kind"] == kind)
    };
    kind == super::looks::DAMAGE
        || (kind == super::guard::KIND && !state::since(common, now - GUARD_S).iter().any(kept))
}

// Logs at `now` that `found` was kept.
//
// # Errors
// The watchdog's log could not be written.
pub fn log(common: &Path, now: f64, found: &[Finding]) -> Result<(), String> {
    if found.is_empty() {
        return Ok(());
    }
    let line = json!({"utc": stamp(now), "t": now, "event": EVENT, "found": said(found)});
    record(common, &line)
}

// Logs what of `found` asks nothing, and gives the rest.
//
// # Errors
// The watchdog's log could not be written.
pub fn left(common: &Path, now: f64, found: Vec<Finding>) -> Result<Vec<Finding>, String> {
    let (silent, rest): (Vec<_>, Vec<_>) =
        found.into_iter().partition(|f| silent(common, now, f.kind));
    log(common, now, &silent)?;
    Ok(rest)
}

// All the news not told, where some of it is due at `now` and no wake of the last [`news::TELL_S`] said it.
#[must_use]
pub fn due(common: &Path, now: f64) -> Option<Finding> {
    let untold = news::untold(common);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a clock's seconds, never negative"
    )]
    let at = now as u64;
    let words = |r: &Value| r[owed_due::GM_NEWS].as_str().unwrap_or_default().to_owned();
    let ripe: Vec<String> = untold
        .iter()
        .filter(|(_, r)| owed_due::due(r, at))
        .map(|(_, r)| words(r))
        .collect();
    if ripe.is_empty() {
        return None;
    }
    #[allow(clippy::cast_precision_loss, reason = "four hours in seconds")]
    let log = state::since(common, now - news::TELL_S as f64);
    let woke: Vec<&str> = log
        .iter()
        .filter(|l| l["event"] == "wake")
        .flat_map(|l| l["found"].as_array().into_iter().flatten())
        .filter_map(|f| f["line"].as_str())
        .collect();
    if ripe.iter().all(|r| woke.iter().any(|l| l.contains(r))) {
        return None;
    }
    let lines: Vec<String> = untold
        .iter()
        .map(|(_, r)| format!("{} {}", state::NEWS, words(r)))
        .collect();
    Some(Finding {
        kind: NEWS,
        line: lines.join("\n"),
        evidence: json!({"news": lines.len()}),
    })
}

// The report's lines on what came from `since` to `now`: the notices kept, and the news told late or not at all.
#[must_use]
pub fn tally(common: &Path, all: &[Value], since: f64, now: f64) -> [String; 2] {
    let kept: usize = all
        .iter()
        .filter(|l| l["event"] == EVENT && l["t"].as_f64().is_some_and(|t| t >= since))
        .map(|l| l["found"].as_array().map_or(0, Vec::len))
        .sum();
    [
        format!("watchdog: KEPT {kept} notice(s) logged that woke nobody"),
        format!(
            "watchdog: NEWS LATE {} piece(s) of news for the GM untold for over {} hours",
            news::late(common, since, now),
            news::LATE_S / 3600
        ),
    ]
}

#[cfg(test)]
mod tests;
