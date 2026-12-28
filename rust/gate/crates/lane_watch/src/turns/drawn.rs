// Everything drawn on the GM's screen that they did not ask for, by the hour (`make screen-drawn`, S1877). `make screen-turns`
// ([`super::screen`]) counts turns, and could be brought to nothing with the screen as full as before: a marked message takes its whole
// turn out of that count, and a wake that comes into a running turn opens none. So this counts the things drawn, and nothing takes one
// out: news is allowed for by the bar that is set on the figure.
//
// The screen itself is recorded nowhere, so a thing is known by the record of what draws it:
// - each notice, one that opens a turn and one that arrives while any turn runs, the GM's own too;
// - each "Stop hook feedback" label, a hook's wake and a Stop that a hook held, in the GM's turns too;
// - each line of a text shown, as it was written, blank ones left out: one the screen wraps is one;
// - each tool call;
// - each line that a hook puts on the screen itself (`systemMessage`), or a wake's words could move there and be counted no more.
//
// A text and a tool call count in a turn the GM did not start, and in one of theirs once a notice has come into it, until they write again:
// what the session does after that may still be their answer, so those counted within their turns are told apart. What Claude Code draws
// of itself is left out: its recap of the session, its warnings.
//
// The last line is `NUMBER <a figure> WORK <a count>`, as [`super::screen`] has it.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_lane_facts::shown;
use serde_json::Value;

use super::screen::{read, Reads};
use super::{cause, commands, holds, notified, text};
use crate::watchdog::reply;

const WATCHDOG: &str = "watchdog";
const NEWS: &str = "news";
const HOOK: &str = "hook";
const HOLD: &str = "hold";
const TEXT: &str = "text";
const CALL: &str = "call";
const LINE: &str = "line";

// What is drawn, by its cause, and as the report names it.
const KINDS: [(&str, &str); 12] = [
    ("command", "notices of a command's end"),
    ("agent", "notices of an agent's end"),
    ("session", "messages of other sessions and agents"),
    ("check", "scheduled checks"),
    ("other", "other notices"),
    (WATCHDOG, "Stop hook labels, the watchdog's"),
    (NEWS, "Stop hook labels, news for the GM"),
    (HOOK, "Stop hook labels, another hook's wake"),
    (HOLD, "Stop hook labels, a Stop held"),
    (TEXT, "lines of text"),
    (CALL, "tool calls"),
    (LINE, "lines of a hook's own"),
];

// What a transcript drew within the window, and how the turn stands where it is read to.
#[derive(Default)]
struct Drawn {
    // whether the line now read stands within the window; the lines are not all in order of time, so one from before it may come after one within
    inside: bool,
    // by kind: how many in all, and how many of them within a turn of the GM's
    things: HashMap<&'static str, [u64; 2]>,
    // whether the GM did not start the turn, and whether what it draws now is unasked: so in one of theirs too once a notice came into it
    not_theirs: bool,
    unasked: bool,
    // whether its texts are held back, and whether a hook's wake still has its verdict to show
    held: bool,
    woken: bool,
}

impl Drawn {
    fn count(&mut self, kind: &'static str, n: u64) {
        if !self.inside {
            return;
        }
        let [all, within] = self.things.entry(kind).or_default();
        *all += n;
        *within += if self.not_theirs { 0 } else { n };
    }

    // What came: a turn's start, a Stop held, or a notice into a turn that runs.
    fn came(&mut self, by: &'static str, opens: bool) {
        if by == "gm" {
            (self.not_theirs, self.unasked) = (false, false);
            (self.held, self.woken) = (false, false);
            return;
        }
        if by != HOLD {
            self.unasked = true;
            self.not_theirs |= opens;
            self.held &= !opens;
            self.woken = [WATCHDOG, NEWS, HOOK].contains(&by);
        }
        self.count(by, 1);
    }

    // The lines of `said` that the screen shows. Of a text held back, that is a wake's one verdict.
    fn shows(&mut self, said: &str) -> u64 {
        if !self.held || shown::marked(said).is_some() {
            return lines(said);
        }
        let verdict = self.woken && shown::verdict(said).is_some();
        self.woken &= !verdict;
        u64::from(verdict)
    }

    fn add(&mut self, r: &Value) {
        if let Some((by, opens)) = arrival(r) {
            self.came(by, opens);
        }
        self.held |= holds(r);
        if r["attachment"]["type"] == "hook_system_message" {
            let said = text(&r["attachment"]["content"]).unwrap_or_default();
            self.count(LINE, lines(&said));
        }
        if r["type"] == "assistant" && self.unasked {
            let blocks = r["message"]["content"].as_array().into_iter().flatten();
            for said in blocks.filter_map(|b| b["text"].as_str()) {
                let n = self.shows(said);
                self.count(TEXT, n);
            }
            self.count(CALL, commands(r));
        }
    }
}

impl Reads for Drawn {
    // Within a day before the window stands the start of any turn that runs as it opens.
    // PROCESS: GUESS
    const BACK_S: f64 = 86_400.0;

    // Before the window, only what says whose turn runs as it opens is read, and nothing is counted.
    fn line(&mut self, line: &str, inside: bool) {
        let tells = |l: &str| {
            !l.contains("\"type\":\"tool_result\"")
                && ["\"type\":\"user\"", "\"type\":\"attachment\""]
                    .iter()
                    .any(|k| l.contains(k))
        };
        if !inside && !tells(line) {
            return;
        }
        self.inside = inside;
        if let Ok(r) = serde_json::from_str(line) {
            self.add(&r);
        }
    }
}

// The lines of `said` that hold anything.
fn lines(said: &str) -> u64 {
    said.lines().filter(|l| !l.trim().is_empty()).count() as u64
}

// What `r` brings, and whether it opens a turn; none where it brings nothing.
fn arrival(r: &Value) -> Option<(&'static str, bool)> {
    if r["type"] == "user" {
        let by = cause(r)?;
        let hold = by == HOOK && r["origin"]["kind"].is_null();
        return Some(if hold { (HOLD, false) } else { (by, true) });
    }
    let queued = &r["attachment"];
    if queued["type"] != "queued_command" {
        return None;
    }
    let said = text(&queued["prompt"]).unwrap_or_default();
    let by = match queued["origin"]["kind"].as_str() {
        Some("human") => "gm",
        Some("peer") => "session",
        _ if said.starts_with("<task-notification>") => notified(&said),
        _ => "other",
    };
    Some((by, false))
}

// `make screen-drawn SINCE=<utc> [UNTIL=<utc>]`, `now` where the second is left out.
#[must_use]
pub fn cli(common: &Path, asked: (&str, &str), now: &str) -> Reply {
    let (hours, read) = match read::<Drawn>(common, "screen-drawn", asked, now) {
        Ok(read) => read,
        Err(refused) => return refused,
    };
    let mut said = String::new();
    let [mut all, mut within] = [0, 0];
    // the jobs and agents that ended
    let mut ended = 0;
    for (kind, name) in KINDS {
        let of = |i: usize| -> u64 {
            let each = read.iter().filter_map(|d| d.things.get(kind));
            each.map(|n| n[i]).sum()
        };
        let _ = writeln!(said, "{name}: {}, {} in the GM's own turns", of(0), of(1));
        all += of(0);
        within += of(1);
        if ["command", "agent"].contains(&kind) {
            ended += of(0);
        }
    }
    #[allow(clippy::cast_precision_loss)]
    let rate = all as f64 / hours;
    let _ = writeln!(
        said,
        "{all} things drawn that the GM did not ask for, {within} of them in their own turns, in {hours:.1} hours\nNUMBER {rate:.1} WORK {ended}"
    );
    reply(said, String::new(), 0)
}

#[cfg(test)]
mod tests;
