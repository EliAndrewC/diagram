// Two stops that keep a batch from running the same red gate over and over, read from the lane's lines ([`before`]) ahead of each
// attempt's `make land` ([`guard`], called by `attempt::land`). Without them each restart of a stopped runner runs the full set
// red and its refused half once more, for as long as the runner is restarted, with nothing changed between.
//
// - The same set on the same content. A red attempt's `run` line names its candidate's content ([`CONTENT`]: HEAD's tree when the
//   gate started), and each refusal that stops the runner with its batch open names its attempt on the stop's `owed` line
//   ([`REFUSED`]). Those are the first pass's rows that name no change (`unowned.rs`) and the stops after green gates
//   (`again.rs`). An attempt whose set and content are those of a red run at or before such a refusal is not run: its changes,
//   `origin/main`, the tools (built from the tree) and any fix-up's commit are all in that content, so it would end the same.
// - The bar. A batch that has run [`RUNS`] red attempts, or whose first began [`MINUTES`] ago, runs no more. `make arbiter-ask` is
//   asked once with those attempts' files, and the stop's `owed` line holds the ask ([`BAR`]).
//
// At both stops the batch stays open, nothing is ejected and the line is said once.
//
// A stop after green gates asks the session for an answer outside the tree, which the content cannot show. So its refusal stands
// until a runner is started by hand ([`ANSWER`], [`answered`]: a `start` line that no supervisor's `restart` line led to).
//
// Only a `run` line that names its content counts toward the bar, so a gate that the lock or the disk floor refused, a killed make
// and a prefix gated alone do not. The count starts at the batch's `batch` line, and again at the first `eject` after a bar's
// stop: that is the round arbiter's ruling acted on with `make lane-eject`, and what it leaves deserves runs of its own. `make
// lane-end` ends the batch.
//
// The supervisor restarts no runner that either stop ended: it reads a batch whose last line is such a stop as no work
// ([`stopped_before`], called by `lane_work` in `rust/gate/crates/lane_runner/src/runner/supervise.rs`).

use std::path::Path;

use serde_json::{json, Value};

use super::{git, short, Lane};
use crate::left::same;

// The red attempts a batch runs before the round arbiter is asked. A guess: in the batch that showed the need the first refusal
// came at the fourth attempt, and every later attempt repeated an earlier one.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.batch_bar_tripped
pub const RUNS: usize = 6;
// The minutes from a batch's first red attempt until the round arbiter is asked, a guess.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.batch_bar_tripped
pub const MINUTES: f64 = 90.0;
// The field of a stop's `owed` line that names the attempt a refusal stopped the runner at. It is a field and not an event of its
// own, because the events the lane's log takes are listed in `rust/guard/shared/lane/src/lane_log/write.rs`.
pub const REFUSED: &str = "refused";
// The field beside it where a runner started by hand answers the refusal: the start it waits for.
pub const ANSWER: &str = "answer";
// The field of a stop's `owed` line for the bar it stopped at: runs, minutes, attempts and the arbiter's ask.
pub const BAR: &str = "bar";
// The field of a repeat's `owed` line: the red attempt it would repeat, which the supervisor reads ([`stopped_before`]).
pub const REPEAT: &str = "repeat";
// The field of a red `run` line that names its candidate's content.
pub const CONTENT: &str = "content";

// The candidate's content in the lane's `tree`: the name of HEAD's tree, empty where it cannot be read.
#[must_use]
pub fn content(tree: &Path) -> String {
    let (code, out, _) = git(tree, &["rev-parse", "HEAD^{tree}"]);
    content_of(code, &out)
}

// The content, from the exit `code` and the output `out` of `git rev-parse HEAD^{tree}`: empty where git failed or could not
// start. It takes values so that a test needs no repository.
fn content_of(code: Option<i32>, out: &str) -> String {
    if code == Some(0) {
        out.trim().to_owned()
    } else {
        String::new()
    }
}

// What an attempt meets before its gate.
#[derive(Debug, PartialEq)]
pub enum Before {
    Run,
    // its set was red on its content at attempt `red`, and then a refusal stopped the runner at attempt `refused`, one that a
    // start by hand answers where `by_hand`
    Repeat {
        red: u64,
        refused: u64,
        by_hand: bool,
    },
    // past the bar: the runs and minutes counted, their attempts' files, and the ask that a stop's `owed` line already holds
    Bar {
        runs: usize,
        minutes: f64,
        attempts: Vec<String>,
        asked: Option<String>,
    },
}

// Whether `x` is the `owed` line of a stop at the bar.
fn barred(x: &Value) -> bool {
    x["event"] == "owed" && x[BAR].is_object()
}

// Batch `id`'s lines that count, with their places in `lines`: from its last `batch` line on, and past the first `eject` after its
// last stop at the bar.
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

// Whether `x` is the lane's runner's own `start` or `stop` line, neither the correctness tier's nor a batch's.
fn runner_line(x: &Value) -> bool {
    (x["event"] == "start" || x["event"] == "stop") && x["batch"].is_null() && x["tier"].is_null()
}

// Whether a runner was started by hand after `lines[at]`: a `start` line of the lane's runner that no supervisor's `restart` led
// to.
// PROCESS: EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun
#[must_use]
pub fn answered(lines: &[Value], at: usize) -> bool {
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

// The refusal that stands in `own` (batch lines with their places in `lines`): its attempt and whether a start by hand answers it.
// None where one has.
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

// What batch `id`'s attempt over `set` on `content` meets, at `now` (seconds since the epoch), from the lane's `lines`.
// PROCESS: EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun
#[must_use]
pub fn before(lines: &[Value], id: &str, set: &[String], content: &str, now: f64) -> Before {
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

// Why batch `id` stands stopped: its last line in the lane's `lines` is [`guard`]'s stop, at the bar or at a repeat whose refusal
// no start by hand has answered, so a restarted runner would stop again at once with no gate run. None where a line of the batch
// came after it, or a start by hand answers the refusal.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.refused_batch_is_no_work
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

// The round arbiter's ask of a batch past its bar: it takes the subject, the why and the files, and gives what its `make`
// answered.
pub type Asker<'a> = dyn Fn(&str, &str, &str) -> String + 'a;

// Runs before batch `id`'s attempt `n` over `shas` on `content`: Ok lets it run, and an error stops the runner ([`before`]). The
// stop's `owed` line is written unless the batch's last one says it already, and `asker` asks the arbiter at the bar's first stop.
//
// # Errors
//
// The stop's line, or a line that could not be written.
pub fn guard(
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

// A first pass's refusal at batch `id`'s attempt `n` that stops the runner on `line`: its `owed` line names the attempt
// ([`REFUSED`]).
//
// # Errors
//
// The stop's line, or a line that could not be written.
pub fn refused<T>(l: &Lane, id: &str, n: usize, line: String) -> Result<T, String> {
    refusal(l, (id, n), line, json!({}))
}

// A stop after green gates at batch `id`'s attempt `n`, on `line`, that the session answers outside the tree: its `owed` line
// names the attempt and the start by hand that answers it ([`ANSWER`]).
//
// # Errors
//
// The stop's line, or a line that could not be written.
pub fn answer_by_hand<T>(l: &Lane, id: &str, n: usize, line: String) -> Result<T, String> {
    refusal(l, (id, n), line, json!({ANSWER: "make lane-start"}))
}

// Writes the refusal's `owed` line, with `more`'s fields.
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
