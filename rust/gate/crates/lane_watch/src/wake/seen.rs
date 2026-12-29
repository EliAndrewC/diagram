// The lane's log as the wait reads it, followed as it grows (`karo_lane::lane_log::follow`). The wait polls every few seconds for as long as
// its session lives, and the log holds weeks of lines: parsed whole at each poll it was over 90 MB of rows, made and freed every 5 seconds.
// Here a poll parses only the lines added since the last one, and only the lines some question of the wait's can still turn on are kept
// ([`needed`]).

use std::path::{Path, PathBuf};

use karo_lane::lane_log::{follow::Mark, tail::exact};
use karo_lane::lane_wake::heartbeat;
use serde_json::Value;

use super::{promotion, DEAD, GAVE_UP, HOLD, MOVES};
use crate::lines::{PARKED, UNPARKED};
use crate::tier::{lane_only, TIER};
use crate::{log, supervised};

// The rows added before the kept ones are gone through again. GUESS: a knob. Each row is about 2 KB.
// PROCESS: GUESS
const MORE: usize = 256;

// The `why` of the `owed` lines the wait writes of no batch, each of which tells it later that the thing was said.
const SAID: [&str; 5] = [DEAD, GAVE_UP, HOLD, heartbeat::WHY, promotion::UNHELD];

// One reader's place in the lane's log, and the lines it keeps of it.
pub struct Seen {
    file: PathBuf,
    mark: Mark,
    rows: Vec<Value>,
    // whether the last of `rows` is a line its writer has not ended yet, read again at the next reading
    unended: bool,
    // how many rows the last [`needed`] left
    left: usize,
}

impl Seen {
    // The lane's log under `common`, not read yet.
    #[must_use]
    pub fn of(common: &Path) -> Self {
        Self {
            file: log::path(common),
            mark: Mark::default(),
            rows: Vec::new(),
            unended: false,
            left: 0,
        }
    }

    // The log's lines to its end now that the wait can still turn on, in order; none for a missing log.
    pub fn read(&mut self) -> &[Value] {
        if std::mem::take(&mut self.unended) {
            self.rows.pop();
        }
        let (rows, left) = (&mut self.rows, &mut self.left);
        let row = |line: &str| {
            let v = serde_json::from_str::<Value>(line).ok();
            v.filter(Value::is_object).map(exact)
        };
        let last = self.mark.follow(&self.file, &mut |line| {
            let Some(line) = line else {
                rows.clear();
                *left = 0;
                return;
            };
            rows.extend(row(line));
            if rows.len() >= *left + MORE {
                *rows = needed(std::mem::take(rows));
                *left = rows.len();
            }
        });
        let Some(last) = last else {
            self.rows = Vec::new();
            return &[];
        };
        let last = row(&last);
        self.unended = last.is_some();
        self.rows.extend(last);
        &self.rows
    }
}

// Those of `rows`, lines of the lane's log in order, that a question of the wait's can still turn on, in order. A line it drops changes no
// answer of `super`, [`promotion`] or [`super::drained`], now or after more lines: a batch that landed or stopped is taken up again only while
// no later one has formed.
fn needed(rows: Vec<Value>) -> Vec<Value> {
    let batches = log::batches(&lane_only(&rows));
    let last = batches.len().saturating_sub(1);
    let standing = batches.iter().enumerate();
    let standing: Vec<&str> = standing
        .filter(|(i, b)| *i == last || b.open())
        .map(|(_, b)| b.id.as_str())
        .collect();
    // of the tier, its last snapshot tells whether promotion idle was said since (`crate::watchdog::idle::said_since`)
    let snapshot = rows
        .iter()
        .rposition(|l| l["event"] == "snapshot" && l["tier"] == TIER);
    // whether the lane moves is read from the time of its newest move
    let moved = |l: &Value| {
        let of = l["tier"] != TIER && l["event"].as_str().is_some_and(|e| MOVES.contains(&e));
        of.then(|| karo_os::iso::parse(l["utc"].as_str()?))?
    };
    let newest = rows
        .iter()
        .enumerate()
        .filter_map(|(i, l)| Some((i, moved(l)?)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i);
    // of the runner's starts and stops only the newest are asked, a start with no batch apart (`crate::lines::runner_parked`), and every
    // error stop, which a wait counts (`super::error_stops`)
    let newest_of = |event: &str, bare: bool| {
        let of = |l: &Value| l["event"] == event && l["tier"] != TIER;
        rows.iter()
            .rposition(|l| of(l) && (!bare || l["batch"].is_null()))
    };
    let ends = [("start", false), ("start", true), ("stop", false)];
    let ends = ends.map(|(event, bare)| newest_of(event, bare));
    let error = |l: &Value| {
        l["event"] == "stop" && l["why"].as_str().is_some_and(|w| w.starts_with("error"))
    };
    let kept = |i: usize, l: &Value| {
        let is = |k: &str, of: &[&str]| l[k].as_str().is_some_and(|v| of.contains(&v));
        if l["tier"] == TIER {
            return Some(i) == snapshot || is("event", &[supervised::GAVE_UP]);
        }
        Some(i) == newest
            || ends.contains(&Some(i))
            || error(l)
            || is("batch", &standing)
            || is("event", &[supervised::GAVE_UP])
            || is("move", &[PARKED, UNPARKED])
            || (l["event"] == "owed" && is("why", &SAID))
    };
    let keep: Vec<bool> = rows.iter().enumerate().map(|(i, l)| kept(i, l)).collect();
    rows.into_iter()
        .zip(keep)
        .filter_map(|(l, k)| k.then_some(l))
        .collect()
}

#[cfg(test)]
mod tests;
