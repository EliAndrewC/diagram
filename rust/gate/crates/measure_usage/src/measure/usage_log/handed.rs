// THE TASKS A HAND-IN ENDED, read from the pool's log by the memory sampler at each sample, so that no builder waits on their lines
// (S2537). `make builder-done` writes one row there for each hand-in it takes: `done` for a commit, a fix-up's or a repair's among
// them, and `withdrawn` for a task found already built. A refused hand-in, and one that only brings work onto `staging`, write none.
// PROCESS: BUILDER_STEP_WEIGHED.row_judged

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

use serde_json::{json, Value};

use super::super::events::ts;
use super::after::{key_of, time_of, Key};
use super::{append, finished, log, unknown_state, utc_of, Homes, FILE};

// How far back the first look reads, in bytes: some hours of the pool's log, past any time the sampler was down between two runs. GUESS.
// PROCESS: NONE (a record's reading, no process decision)
const FIRST: u64 = 1 << 20;
// How long after a hand-in the login's reading is still taken for its own, in seconds: some samples. GUESS.
// PROCESS: TASK_USAGE_LOGGED.unread_is_unknown
const OWN_S: f64 = 60.0;

// The looks of one sampler's run, which hold how far the pool's log is read.
#[derive(Debug, Default)]
pub struct Looks {
    read: Option<u64>,
}

impl Looks {
    // A line for each hand-in the pool's log says ended since the last look, at its own time. The first look leaves those that have one.
    // PROCESS: TASK_USAGE_LOGGED.logged_as_task_finishes
    pub fn look(&mut self, common: &Path, homes: &Homes, now: u64) {
        let pool = common.join(karo_text::names::POOL_LOG);
        let Some((text, end)) = added(&pool, self.read) else {
            return;
        };
        let first = self.read.replace(end).is_none();
        let mut ends: Vec<(Key, f64)> = text.lines().filter_map(ended).collect();
        if first && !ends.is_empty() {
            let had = log(common);
            let had: Vec<_> = had.iter().map(|r| (key_of(r), time_of(r))).collect();
            ends.retain(|(key, at)| {
                let of = |(k, t): &(Option<Key>, Option<f64>)| {
                    k.as_ref() == Some(key) && t.is_some_and(|t| t >= *at)
                };
                !had.iter().any(of)
            });
        }
        for ((feature, tasks), at) in ends {
            let tasks: Vec<String> = tasks.split(',').map(str::to_owned).collect();
            if super::secs(now) - at <= OWN_S {
                finished(common, (&feature, &tasks), homes, whole(at));
                continue;
            }
            // the reading of now is not that hour's
            let mut row = unknown_state();
            row.insert("utc".to_owned(), utc_of(at).into());
            row.insert("feature".to_owned(), feature.into());
            row.insert("tasks".to_owned(), json!(tasks));
            append(&common.join(FILE), row);
        }
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "epoch seconds, whose part of a second is dropped"
)]
fn whole(at: f64) -> u64 {
    at as u64
}

// The whole lines of `file` past the byte `read`, and the byte they end at; its last [`FIRST`] bytes where none was read yet.
fn added(file: &Path, read: Option<u64>) -> Option<(String, u64)> {
    let mut f = std::fs::File::open(file).ok()?;
    let len = f.metadata().ok()?.len();
    let from = read.unwrap_or_else(|| len.saturating_sub(FIRST));
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).ok()?;
    // a line still being written is left to the next look
    bytes.truncate(bytes.iter().rposition(|b| *b == b'\n').map_or(0, |n| n + 1));
    let end = from + bytes.len() as u64;
    Some((String::from_utf8_lossy(&bytes).into_owned(), end))
}

// The task a row of the pool's log says a hand-in ended, and when: its detail is the feature's number and the tasks, by commas.
fn ended(line: &str) -> Option<(Key, f64)> {
    // most rows are others'
    if !line.contains("\"done\"") && !line.contains("\"withdrawn\"") {
        return None;
    }
    let row: Value = serde_json::from_str(line).ok()?;
    if !matches!(row["event"].as_str()?, "done" | "withdrawn") {
        return None;
    }
    let (feature, tasks) = row["detail"].as_str()?.split_once(' ')?;
    let at = ts(row["utc"].as_str()?).ok()?;
    Some(((feature.to_owned(), tasks.to_owned()), at))
}

#[cfg(test)]
mod tests;
