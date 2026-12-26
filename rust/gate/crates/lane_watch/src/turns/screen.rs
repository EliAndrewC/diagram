// The turns that the GM did not start and that drew a line on their screen all the same, by the hour (`make screen-turns`): the number of
// their complaint that the session is chatty (S1842). The words shown were counted before it, and fell by nine tenths while the GM
// complained four times more, since each such turn still draws its notice and its tool lines.
//
// A turn that carried a marked message is left out: that one was news. The screen itself is recorded nowhere, so a line is known by what
// draws one: the notice that opened the turn, a text shown, a call of a tool.
//
// What the session said of a wake, needed or not, stands at the end of its line (the look at finished tasks counts by it, the `pace` crate).
//
// The last line is what a complaint's number is read by (the escalation guard's `complaint.rs`): `NUMBER <a figure> WORK <a count>`. The work
// is the jobs and agents that ended, since a night with none is quiet with nothing mended.

use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_lane_facts::shown;
use serde_json::Value;

use super::{cause, commands, text, theirs, wrote};
use crate::watchdog::reply;

// The causes whose own notice is a line on the screen.
const DRAWN: [&str; 4] = ["command", "agent", "hook", "watchdog"];

// A turn the GM did not start.
#[derive(Debug, Default)]
struct Turn {
    at: String,
    by: &'static str,
    texts: u64,
    calls: u64,
    held: bool,
    news: bool,
    // what the session said of the wake: needed, or not
    verdict: Option<String>,
}

impl Turn {
    fn drew(&self) -> bool {
        !self.news && (DRAWN.contains(&self.by) || self.texts + self.calls > 0)
    }
}

// The turns of a transcript's window as they are read.
#[derive(Default)]
struct Seen {
    turns: Vec<Turn>,
    // whether the last of `turns` still runs: not where the GM has the turn, nor before the window's first
    open: bool,
}

impl Seen {
    fn add(&mut self, r: &Value) {
        let by = (r["type"] == "user").then(|| cause(r)).flatten();
        match (theirs(r, by), by) {
            (Some(true), _) => {
                // one they write into while it runs is theirs
                if self.open && by.is_none() {
                    self.turns.pop();
                }
                self.open = false;
            }
            (Some(false), Some(by)) => {
                let at = r["timestamp"].as_str().unwrap_or_default().to_owned();
                self.turns.push(Turn {
                    at,
                    by,
                    ..Turn::default()
                });
                self.open = true;
            }
            _ => {}
        }
        let Some(turn) = self.turns.last_mut().filter(|_| self.open) else {
            return;
        };
        let said = |k: &str| r["attachment"][k].as_str().unwrap_or_default().to_owned();
        turn.held |= r["attachment"]["hookEvent"] == "UserPromptSubmit"
            && (said("content") + &said("stdout")).contains(shown::HELD_WORDS);
        if r["type"] == "assistant" {
            turn.texts += wrote(r, turn.held).1;
            turn.calls += commands(r);
            let marked = text(&r["message"]["content"]).and_then(|t| shown::marked(&t));
            turn.news |= turn.held && marked.is_some();
            let said = text(&r["message"]["content"]).and_then(|t| shown::verdict_within(&t));
            turn.verdict = turn.verdict.take().or(said);
        }
    }
}

// The moment of a transcript's line, read without parsing the line: most lie outside the window. The last on it, since a record's own
// stands after its content.
fn moment(line: &str) -> Option<&str> {
    let key = "\"timestamp\":\"";
    let from = line.rfind(key)? + key.len();
    line.get(from..from + 19)
}

// The turns of `transcript` from `since` to `until`, each a time as the transcript writes it.
fn window(transcript: &Path, since: &str, until: &str) -> std::io::Result<Vec<Turn>> {
    let mut seen = Seen::default();
    for line in BufReader::new(std::fs::File::open(transcript)?).split(b'\n') {
        let line = line?;
        let line = String::from_utf8_lossy(&line);
        let inside = moment(&line).is_some_and(|m| since <= m && m < until);
        if let Some(r) = inside.then(|| serde_json::from_str(&line).ok()).flatten() {
            seen.add(&r);
        }
    }
    Ok(seen.turns)
}

// `make screen-turns SINCE=<utc> [UNTIL=<utc>]`, `now` where the second is left out.
#[must_use]
pub fn cli(common: &Path, (since, until): (&str, &str), now: &str) -> Reply {
    let until = if until.is_empty() { now } else { until };
    let refused = |why: String| reply(String::new(), format!("screen-turns: {why}\n"), 2);
    let time = l7r_os::iso::parse;
    let hours = match (time(since), time(until)) {
        (Some(a), Some(b)) if a < b => (b - a) / 3600.0,
        _ => {
            return refused(format!(
                "SINCE=\"{since}\" UNTIL=\"{until}\" is no stretch of time, as 2026-12-25T22:03:00Z"
            ))
        }
    };
    let (from, to) = (since.trim_end_matches('Z'), until.trim_end_matches('Z'));
    let mut turns = Vec::new();
    // a transcript the harness has deleted holds no turn of the window
    for at in l7r_lane_facts::turns::transcripts(common)
        .iter()
        .filter(|t| t.exists())
    {
        match window(at, from, to) {
            Ok(more) => turns.extend(more),
            Err(e) => return refused(format!("{} could not be read: {e}", at.display())),
        }
    }
    let drew: Vec<&Turn> = turns.iter().filter(|t| t.drew()).collect();
    let ended = |t: &&Turn| ["command", "agent"].contains(&t.by);
    let mut said = String::new();
    for t in &drew {
        let verdict = t.verdict.as_ref().map(|v| format!(", {v}"));
        let _ = writeln!(
            said,
            "{} {}: {} texts shown, {} tool calls{}",
            t.at,
            t.by,
            t.texts,
            t.calls,
            verdict.unwrap_or_default()
        );
    }
    #[allow(clippy::cast_precision_loss)]
    let rate = drew.len() as f64 / hours;
    let _ = writeln!(
        said,
        "{} of the {} turns the GM did not start drew a line with no news in it, in {hours:.1} hours\nNUMBER {rate:.1} WORK {}",
        drew.len(),
        turns.len(),
        turns.iter().filter(ended).count()
    );
    reply(said, String::new(), 0)
}

#[cfg(test)]
mod tests;
