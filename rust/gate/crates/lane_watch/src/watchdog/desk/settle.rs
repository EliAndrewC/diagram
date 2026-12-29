// A helper only for what still stands. Promotion idle mostly ends by itself within minutes, and an owed item may be done by the session
// before a place on the desk comes free; a helper started on it read much and found nothing left to do (S2536).
//
// - Promotion idle, a stall below, is noted when first found and given to a helper once a check finds it again [`SETTLE_S`] later
//   ([`stood`]). One that ended is found no more, and so starts none.
// - An owed item ([`owed`]) waits for nothing. It is asked of the list as its helper starts, and dropped if it has been closed ([`open`]).
//
// Each one that came to nothing so is a line of the watchdog's log ([`EVENT`]).
//
// PROCESS: COORDINATOR_KEPT_AWAKE.desk_answers_first

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use karo_lane::owed_due;
use serde_json::json;

use super::super::{idle, record, stall, stamp, Finding};
use super::dir;

// How long promotion must stand idle before a helper is started on it. Of the 13 times one was, 2026-12-26 to 2026-12-28, its next
// snapshot began within 5 minutes in 9 (`watchdog.jsonl`, `lane.jsonl`). No other finding waits: none was seen to end by itself so soon,
// but a tree whose hand-briefed builder had just ended, which S2199 mends.
// PROCESS: GUESS
pub const SETTLE_S: f64 = 300.0;
// The log's line of a stall or an item that came to nothing before a helper was started.
pub const EVENT: &str = "lapsed";
// The stalls found, each with when it first was, its line, and whether it has been given to a helper.
const FILE: &str = "settling.json";
type Seen = BTreeMap<String, (f64, String, bool)>;

// What names the stall of `f` for as long as it lasts: its key less the count of the times it was said.
fn name(f: &Finding) -> String {
    let key = f.evidence["key"].as_str().unwrap_or_default();
    key.split('#').next().unwrap_or_default().to_owned()
}

fn lapsed(common: &Path, now: f64, asks: &str) -> Result<(), String> {
    record(
        common,
        &json!({"utc": stamp(now), "t": now, "event": EVENT, "asks": asks}),
    )
}

// Of `asks` at `now`, what goes on the desk: all that is no stall, and each stall that has stood for `wait`, with the time to lay it at.
//
// # Errors
// The note of the stalls or the watchdog's log cannot be written.
pub fn stood(
    common: &Path,
    now: f64,
    wait: f64,
    asks: Vec<Finding>,
) -> Result<(Vec<Finding>, Vec<(f64, Finding)>), String> {
    let (stalls, rest): (Vec<_>, Vec<_>) = asks.into_iter().partition(|f| f.kind == idle::IDLE);
    let at = dir(common).join(FILE);
    let text = std::fs::read_to_string(&at).unwrap_or_default();
    let mut seen: Seen = serde_json::from_str(&text).unwrap_or_default();
    let mut out = Vec::new();
    for f in stalls {
        let (first, _, given) = seen
            .entry(name(&f))
            .or_insert_with(|| (now, f.line.clone(), false));
        if now - *first >= wait {
            // its wait for a place counts from when it was found; one said again waits anew
            let laid = if *given { now } else { *first };
            *given = true;
            out.push((laid, f));
        }
    }
    let old = |t: f64| now - t > stall::AGAIN_S;
    for (t, line, given) in seen.values() {
        if old(*t) && !given {
            lapsed(common, now, line)?;
        }
    }
    seen.retain(|_, (t, _, _)| !old(*t));
    let new = json!(seen).to_string();
    if new != text && !(seen.is_empty() && text.is_empty()) {
        std::fs::create_dir_all(dir(common))
            .and_then(|()| std::fs::write(&at, new))
            .map_err(|e| format!("desk: {}: {e}", at.display()))?;
    }
    Ok((rest, out))
}

// The number of the owed item that the line `ask` says is due, by the wait's step or by the watchdog.
#[must_use]
pub fn owed(ask: &str) -> Option<usize> {
    let opens = ["owed: #", "watchdog: owed item due - #"];
    let item = opens.iter().find_map(|o| ask.strip_prefix(o))?;
    let id = item.split(|c: char| !c.is_ascii_digit()).next()?;
    id.parse().ok()
}

// The asks `asks` less each whose owed item has been closed, its file removed. An item stands where there is no list to ask.
//
// # Errors
// The watchdog's log cannot be written.
pub fn open(
    common: &Path,
    now: f64,
    asks: Vec<(PathBuf, String)>,
) -> Result<Vec<(PathBuf, String)>, String> {
    let any = asks.iter().any(|(_, t)| owed(t).is_some());
    if !any || !common.join(owed_due::FILE).exists() {
        return Ok(asks);
    }
    // locked, since a writer that rewrites the list could be read halfway
    let ids = owed_due::locked(common, || owed_due::open_ids(common));
    let (stand, gone): (Vec<_>, Vec<_>) = asks
        .into_iter()
        .partition(|(_, t)| owed(t).is_none_or(|id| ids.contains(&id)));
    for (_, ask) in &gone {
        lapsed(common, now, ask)?;
    }
    super::remove(gone);
    Ok(stand)
}

#[cfg(test)]
mod tests;
