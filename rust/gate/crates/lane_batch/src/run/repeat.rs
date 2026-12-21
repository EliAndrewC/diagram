// NO REFUSED ATTEMPT RUN AGAIN, AND A BAR ON A BATCH'S RUNS (feature 499 T36; the GM's words of 499's lane-628 tasks): before each
// attempt's `make land` ([`guard`], called by `attempt::land`), the lane's lines are read ([`before`]) for two stops.
//
// - THE SAME SET ON THE SAME CONTENT: a red attempt's `run` line names its candidate's content ([`CONTENT`], HEAD's tree in the
//   lane's tree when the gate started, [`content`]), and each refusal that stops the runner with its batch open names its attempt on
//   its stop's `owed` line ([`REFUSED`], [`refused`]): the first pass's rows naming no change (`unowned::refused`, lane-628's) and the
//   stops after green gates (`again.rs`: the ledger row's second refusal, the claims round's, the green-gate stamp's). An attempt
//   whose set and content are those of a red run at or before such a refusal is not run - nothing it runs on has moved: its changes,
//   `origin/main` (the tools are built from the tree), a fix-up's commit, a hold-out - so it would end as it did. The runner stops
//   with the batch open and nothing ejected, its line said once. A stop after green gates asks the session to answer it in the clone
//   and start the lane, which the content cannot see, so its refusal stands until a runner started by hand ([`ANSWER`], [`answered`]:
//   a `start` line no supervisor's `restart` line led to) - a restart by the supervisor runs it no more than lane-628's did.
// - THE BAR: a batch that has run [`RUNS`] red attempts, or whose first began [`MINUTES`] ago, runs no more - a red attempt one
//   whose `run` line names its content, so a gate the lock or the disk floor refused, a killed make and a prefix gated alone
//   (`lane_tier`'s) are not counted: `make arbiter-ask` asked once with those attempts' files, the runner stopped with the batch
//   open, its stop's `owed` line holding the ask ([`BAR`]). Counted from the batch's `batch` line, and again from the first `eject`
//   after a bar's stop (`make lane-eject`, the round arbiter's ruling acted on, so the ruling runs afresh); `make lane-end` ends the
//   batch. Its supervisor restarts no runner so stopped: the batch's last line the guard's stop, its repeat's marked
//   [`REPEAT`], [`stopped_before`] reads it as no work (`lane_runner/src/runner/supervise.rs`'s `lane_work`, T47).
//
// WHY: lane-628 (2026-12-20) ran 15 attempts over two hours: each restart of its runner ran the full set red (attempts 3, 5, 7, 9,
// 10, 12, 14) and its same first half refused (attempts 4, 6, 8, 11, 13, 15), the candidate unchanged between them.

use std::path::Path;

use serde_json::{json, Value};

use super::{git, short, Lane};
use crate::left::same;

// The red attempts a batch runs before the round arbiter is asked: a GUESS knob, the task line's start (lane-628's halving refused
// from attempt 4).
// PROCESS: GUESS
pub(super) const RUNS: usize = 6;
// The minutes from a batch's first red attempt before the round arbiter is asked: a GUESS knob, the task line's start.
// PROCESS: GUESS
pub(super) const MINUTES: f64 = 90.0;
// A stop's `owed` line's field: the attempt a refusal stopped the runner at (no new event: the lane log's are the guard's
// `lane_log/write.rs`).
pub(super) const REFUSED: &str = "refused";
// A refusal's field beside it where a runner started by hand answers it: the start it waits for.
pub(super) const ANSWER: &str = "answer";
// A stop's `owed` line's field: the bar it stopped at - runs, minutes, attempts and the arbiter's ask.
pub(super) const BAR: &str = "bar";
// A repeat's stop's `owed` line's field: the red attempt it would repeat, which the supervisor reads (T47, [`stopped_before`]).
pub(super) const REPEAT: &str = "repeat";
// A red `run` line's field: its candidate's content.
pub(super) const CONTENT: &str = "content";

// The candidate's content in the lane's `tree`: HEAD's tree, none where it cannot be read ([`content_of`] on git's reading).
pub(super) fn content(tree: &Path) -> String {
    let (code, out, _) = git(tree, &["rev-parse", "HEAD^{tree}"]);
    content_of(code, &out)
}

// The content `git rev-parse HEAD^{tree}` read, exiting `code` with `out` (491 T20: the decision on values, no git): its tree
// trimmed, none where it failed or could not start.
fn content_of(code: Option<i32>, out: &str) -> String {
    if code == Some(0) {
        out.trim().to_owned()
    } else {
        String::new()
    }
}

// What an attempt meets before its gate.
#[derive(Debug, PartialEq)]
pub(super) enum Before {
    Run,
    // its set on its content red at attempt `red`, then a refusal stopped the runner at attempt `refused`, one a hand start answers
    // where `by_hand`
    Repeat {
        red: u64,
        refused: u64,
        by_hand: bool,
    },
    // past the bar: the runs and minutes counted, their attempts' files, and the ask a stop's `owed` line already holds
    Bar {
        runs: usize,
        minutes: f64,
        attempts: Vec<String>,
        asked: Option<String>,
    },
}

// A stop's `owed` line past its bar.
fn barred(x: &Value) -> bool {
    x["event"] == "owed" && x[BAR].is_object()
}

// Batch `id`'s lines with their places in `lines`: from its last `batch` line on, and past the first `eject` after its last bar stop.
fn window<'a>(lines: &'a [Value], id: &str) -> Vec<(usize, &'a Value)> {
    let mut own: Vec<(usize, &Value)> = lines
        .iter()
        .enumerate()
        .filter(|(_, x)| x["batch"] == id)
        .collect();
    if let Some(i) = own.iter().rposition(|(_, x)| x["event"] == "batch") {
        own.drain(..i);
    }
    let bar = own.iter().rposition(|(_, x)| barred(x));
    let eject =
        bar.and_then(|b| Some(b + own[b..].iter().position(|(_, x)| x["event"] == "eject")?));
    if let Some(e) = eject {
        own.drain(..=e);
    }
    own
}

// A line of the lane's runner itself (not the correctness tier's, not a batch's): its `start` or `stop`.
fn runner_line(x: &Value) -> bool {
    (x["event"] == "start" || x["event"] == "stop") && x["batch"].is_null() && x["tier"].is_null()
}

// Whether a runner was started by hand after `lines[at]`: a `start` line of the lane's runner no supervisor's `restart` led to.
pub(super) fn answered(lines: &[Value], at: usize) -> bool {
    let mut restarted = false;
    for x in lines.iter().skip(at + 1) {
        if x["event"] == "restart" && x["supervisor"] == "lane" {
            restarted = true;
        } else if runner_line(x) {
            if x["event"] == "start" && !restarted {
                return true;
            }
            restarted = false;
        }
    }
    false
}

// Two sets of commit names, equal name by name.
fn same_set(a: &[Value], b: &[String]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| same(x.as_str().unwrap_or_default(), y))
}

// The refusal standing in `own` (batch lines with their places in `lines`): its attempt and whether a hand start answers it - none
// where one has.
fn standing(lines: &[Value], own: &[(usize, &Value)]) -> Option<(u64, bool)> {
    let (at, x) = own
        .iter()
        .rfind(|(_, x)| x["event"] == "owed" && x[REFUSED].is_u64())?;
    let by_hand = x[ANSWER].is_string();
    if by_hand && answered(lines, *at) {
        return None;
    }
    Some((x[REFUSED].as_u64()?, by_hand))
}

// The decision before batch `id`'s attempt over `set` on `content`, at `now` (seconds since the epoch), from the lane's `lines`.
pub(super) fn before(lines: &[Value], id: &str, set: &[String], content: &str, now: f64) -> Before {
    let own = window(lines, id);
    let runs: Vec<&Value> = own
        .iter()
        .map(|(_, x)| *x)
        .filter(|x| x["event"] == "run" && x[CONTENT].is_string())
        .collect();
    let red = standing(lines, &own)
        .filter(|_| !content.is_empty())
        .and_then(|(r, by_hand)| {
            runs.iter()
                .filter(|x| x["n"].as_u64().is_some_and(|n| n <= r))
                .filter(|x| x[CONTENT] == content)
                .find(|x| same_set(x["set"].as_array().map_or(&[], Vec::as_slice), set))
                .and_then(|x| x["n"].as_u64())
                .map(|red| Before::Repeat {
                    red,
                    refused: r,
                    by_hand,
                })
        });
    if let Some(repeat) = red {
        return repeat;
    }
    let began = runs.first().and_then(|x| {
        let at = x["utc"].as_str().and_then(l7r_base::iso::parse)?;
        Some(at - x["minutes"].as_f64().unwrap_or_default() * 60.0)
    });
    let minutes = began.map_or(0.0, |b| ((now - b).max(0.0) / 6.0).round() / 10.0);
    if runs.len() < RUNS && minutes < MINUTES {
        return Before::Run;
    }
    let attempts = runs
        .iter()
        .filter_map(|x| x["attempt"].as_str().map(str::to_owned))
        .collect();
    let asked = own
        .iter()
        .rfind(|(_, x)| barred(x))
        .and_then(|(_, x)| x[BAR]["asked"].as_str().map(str::to_owned));
    Before::Bar {
        runs: runs.len(),
        minutes,
        attempts,
        asked,
    }
}

// Why batch `id` stands stopped (T47): its last line in the lane's `lines` is [`guard`]'s stop - a bar's, or a repeat's whose
// refusal no hand start has answered since - so a runner its supervisor restarts would stop again at once, no gate run; none where
// anything of the batch came after (an `eject`, a run) or a hand start answers its refusal.
#[must_use]
pub fn stopped_before(lines: &[Value], id: &str) -> Option<&'static str> {
    let own = window(lines, id);
    let (_, last) = own.last()?;
    if barred(last) {
        return Some("past its bar");
    }
    let repeat = last["event"] == "owed" && last[REPEAT].is_u64();
    (repeat && standing(lines, &own).is_some()).then_some("a repeat of a refused set")
}

// The round arbiter's ask of a batch past its bar: its subject, why and files, to what its `make` answered.
pub(super) type Asker<'a> = dyn Fn(&str, &str, &str) -> String + 'a;

// Before batch `id`'s attempt `n` over `shas` on `content`: run it, or stop the runner ([`before`]) - its `owed` line written unless
// the batch's last one says it already - the arbiter asked by `asker` at the bar's first stop.
//
// # Errors
//
// The stop's line, or a line that could not be written.
pub(super) fn guard(
    l: &Lane,
    id: &str,
    n: usize,
    (shas, content): (&[&str], &str),
    asker: &Asker,
) -> Result<(), String> {
    let lines = crate::log::read(l.common);
    let set: Vec<String> = shas.iter().map(|s| short(s)).collect();
    let (line, bar, repeat) = match before(&lines, id, &set, content, (l.now)()) {
        Before::Run => return Ok(()),
        Before::Repeat {
            red,
            refused,
            by_hand,
        } => {
            let then = if by_hand {
                "answer what it refused in the clone, then make lane-start runs it (a supervisor's restart does not)".to_owned()
            } else {
                format!("make lane-eject BATCH={id} C=<change> REASON=\"<the round arbiter's ruling>\" takes a change out, make lane-end ends the batch to re-form")
            };
            let line = format!(
                "lane: batch {id}: attempt {n} not run - its {} change(s) on the same content ({}) were red at attempt {red}, and a refusal stopped the runner at attempt {refused} with nothing since moved, so it would end the same (499 T36) - the runner stopped, the batch open, nothing ejected: {then}",
                set.len(),
                short(content)
            );
            (line, None, Some(red))
        }
        Before::Bar {
            runs,
            minutes,
            attempts,
            asked,
        } => {
            let asked = asked.unwrap_or_else(|| {
                let why = format!(
                    "batch {id} ran {runs} attempt(s) over {minutes} minutes without landing, past its bar of {RUNS} runs or {MINUTES} minutes (GUESS knobs, 499 T36). Rule: continue (make lane-eject BATCH={id} C=<change> on the change at fault, its count started again), end it (make lane-end), or a process fault."
                );
                asker(&format!("{id}-bar"), &why, &attempts.join(" "))
            });
            let line = format!(
                "lane: batch {id} stopped before attempt {n}, past its bar ({runs} attempt(s), {minutes} minutes; {RUNS} runs or {MINUTES} minutes, 499 T36) - the runner stopped, the batch open, nothing ejected: the round arbiter is owed - {asked}; its ruling acts by make lane-eject BATCH={id} C=<change> or make lane-end"
            );
            let bar =
                json!({"runs": runs, "minutes": minutes, "attempts": attempts, "asked": asked});
            (line, Some(bar), None)
        }
    };
    let line = super::said(l, line);
    let last = lines
        .iter()
        .rfind(|x| x["event"] == "owed" && x["batch"] == id);
    if last.is_some_and(|x| x["line"] == line.as_str()) {
        return Err(line);
    }
    let mut owed = json!({"batch": id, crate::lines::STOPPED: true, "line": line});
    if let Some(bar) = bar {
        owed[BAR] = bar;
    } else if let Some(red) = repeat {
        owed[REPEAT] = json!(red);
    }
    l.append("owed", &owed)?;
    Err(line)
}

// A first pass's refusal at batch `id`'s attempt `n` that stops the runner on `line`: its `owed` line, naming the attempt
// ([`REFUSED`]).
//
// # Errors
//
// The stop's line, or a line that could not be written.
pub(super) fn refused<T>(l: &Lane, id: &str, n: usize, line: String) -> Result<T, String> {
    refusal(l, (id, n), line, json!({}))
}

// A stop after green gates at batch `id`'s attempt `n`, on `line`, that the session answers in the clone: its `owed` line, naming the
// attempt and the hand start that answers it ([`ANSWER`]).
//
// # Errors
//
// The stop's line, or a line that could not be written.
pub(super) fn answer_by_hand<T>(l: &Lane, id: &str, n: usize, line: String) -> Result<T, String> {
    refusal(l, (id, n), line, json!({ANSWER: "make lane-start"}))
}

// The refusal's `owed` line, with `more`'s fields.
fn refusal<T>(
    l: &Lane,
    (id, n): (&str, usize),
    line: String,
    mut more: Value,
) -> Result<T, String> {
    let line = super::said(l, line);
    more["batch"] = json!(id);
    more[crate::lines::STOPPED] = json!(true);
    more["line"] = json!(line);
    more[REFUSED] = json!(n);
    l.append("owed", &more)?;
    Err(line)
}

#[cfg(test)]
mod tests;
