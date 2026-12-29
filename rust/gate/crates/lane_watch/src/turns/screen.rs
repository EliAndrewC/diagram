// The turns that the GM did not start and that drew a line on their screen all the same, by the hour (`make screen-turns`): the number of
// their complaint that the session is chatty (S1842). The words shown were counted before it, and fell by nine tenths while the GM
// complained four times more, since each such turn still draws its notice and its tool lines.
//
// From 2026-12-25 to 2026-12-28 a mark told the GM's news from the rest, and a turn that carried it is left out (S1588). Since then all is
// shown with no mark (S2284), so every turn that drew a line counts, one with news too. The screen itself is recorded nowhere, so a line is known by what
// draws one: the notice that opened the turn, a text shown, a call of a tool.
//
// What the session said of a wake, needed or not, stands at the end of its line (the look at finished tasks counts by it, the `pace` crate).
//
// `BY CAUSE` gives the turns of each cause by the hour, every cause named: a change that takes away the wakes of one kind is judged
// by that kind, since most of all the turns are the ends of the session's own commands, which it cannot move (S2574).
//
// The last line is what a complaint's number is read by (the escalation guard's `complaint.rs`): `NUMBER <a figure> WORK <a count>`. The work
// is the jobs and agents that ended, since a night with none is quiet with nothing mended.
// The line before it gives the same figure with its standard error, for the looks at landed changes, which read the first `NUMBER` (S2714): the last
// keeps the form its other readers take.

use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use karo_gate_core::scatter;
use karo_gate_core::Reply;
use karo_lane_facts::shown;
use serde_json::Value;

use super::{cause, commands, holds, text, theirs, wrote, CAUSES};
use crate::watchdog::reply;

// The causes whose own notice is a line on the screen.
const DRAWN: [&str; 5] = ["command", "agent", "hook", "watchdog", "news"];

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
        turn.held |= holds(r);
        if r["type"] == "assistant" {
            turn.texts += wrote(r, turn.held).1;
            turn.calls += commands(r);
            let marked = text(&r["message"]["content"]).is_some_and(|t| shown::marked(&t));
            turn.news |= turn.held && marked;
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

impl Reads for Seen {
    // PROCESS: NONE
    const BACK_S: f64 = 0.0;

    fn line(&mut self, line: &str, _inside: bool) {
        if let Ok(r) = serde_json::from_str(line) {
            self.add(&r);
        }
    }
}

// What reads a transcript line by line: each `inside` the window, and each of the [`Reads::BACK_S`] seconds before it.
pub(super) trait Reads: Default {
    const BACK_S: f64;
    fn line(&mut self, line: &str, inside: bool);
}

// `transcript` read by an `R` from `back` to `until`, the window opening at `since`, each a time as the transcript writes it.
fn window<R: Reads>(transcript: &Path, [back, since, until]: [&str; 3]) -> std::io::Result<R> {
    let mut seen = R::default();
    for line in BufReader::new(std::fs::File::open(transcript)?).split(b'\n') {
        let line = line?;
        let line = String::from_utf8_lossy(&line);
        if let Some(m) = moment(&line).filter(|m| back <= *m && *m < until) {
            seen.line(&line, since <= m);
        }
    }
    Ok(seen)
}

// The hours from `since` to `until`, `now` where that is empty, and every transcript of the session's read by an `R` of its own; the refusal
// of the target `name` where they are no stretch of time or a transcript cannot be read.
pub(super) fn read<R: Reads>(
    common: &Path,
    name: &str,
    (since, until): (&str, &str),
    now: &str,
) -> Result<(f64, Vec<R>), Reply> {
    let until = if until.is_empty() { now } else { until };
    let refused = |why: String| reply(String::new(), format!("{name}: {why}\n"), 2);
    let time = karo_os::iso::parse;
    let (opens, hours) = match (time(since), time(until)) {
        (Some(a), Some(b)) if a < b => (a, (b - a) / 3600.0),
        _ => {
            return Err(refused(format!(
                "SINCE=\"{since}\" UNTIL=\"{until}\" is no stretch of time, as 2026-12-25T22:03:00Z"
            )))
        }
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let back = karo_os::iso::utc((opens - R::BACK_S) as u64);
    let times = [&back, since, until].map(|t| t.trim_end_matches('Z'));
    // a transcript the harness has deleted holds nothing of the window
    let read = karo_lane_facts::turns::transcripts(common)
        .iter()
        .filter(|t| t.exists())
        .map(|at| {
            window(at, times)
                .map_err(|e| refused(format!("{} could not be read: {e}", at.display())))
        })
        .collect::<Result<_, _>>()?;
    Ok((hours, read))
}

// `make screen-turns SINCE=<utc> [UNTIL=<utc>]`, `now` where the second is left out.
#[must_use]
pub fn cli(common: &Path, asked: (&str, &str), now: &str) -> Reply {
    let (hours, seen) = match read::<Seen>(common, "screen-turns", asked, now) {
        Ok(read) => read,
        Err(refused) => return refused,
    };
    let turns: Vec<Turn> = seen.into_iter().flat_map(|s| s.turns).collect();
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
    let rate = |n: usize| n as f64 / hours;
    let error = |n: usize| scatter::behind(scatter::rate(n, hours));
    // all but the GM's own, which are none of these
    // PROCESS: GM_ESCALATIONS_FILTERED.gm_news_kept
    let causes: Vec<String> = CAUSES[1..]
        .iter()
        .map(|(by, _)| {
            let of = drew.iter().filter(|t| t.by == *by).count();
            format!("{by} {:.1}{}", rate(of), error(of))
        })
        .collect();
    let _ = writeln!(
        said,
        "{} of the {} turns the GM did not start drew a line on their screen, in {hours:.1} hours\nBY CAUSE, an hour: {}\nNUMBER {:.1}{}, with its standard error\nNUMBER {:.1} WORK {}",
        drew.len(),
        turns.len(),
        causes.join(", "),
        rate(drew.len()),
        error(drew.len()),
        rate(drew.len()),
        turns.iter().filter(ended).count()
    );
    reply(said, String::new(), 0)
}

#[cfg(test)]
pub(super) mod tests;
