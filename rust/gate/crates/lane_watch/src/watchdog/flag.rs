// A slow run's flag: a wake that names a run, which stays open until the session says what the run's time went to. The questions it goes
// through are `docs/process/question-lists/slow-run.md`, and `make slow-run` prints a figure for each ([`figures`]).
//
// Everything is a line of the watchdog's log:
//
// - A flag is a finding of a `wake` line whose evidence holds `flag`, the run's name.
// - An answer ([`ANSWER`]) gives its cause, why, and the task that mends it or why none is owed. "A big change" is refused while the count
//   shows a crate compiled twice, since that is the answer check-4027 was given with no look.
// - A mark ([`MARK`]) says later whether the flag was right, a false alarm, or the run a miss: one that no flag told of, or whose answer was
//   wrong. The two counts are what the bar and the questions are moved by, first at [`DUE`] flags.
//
// An open flag is said again every [`AGAIN_S`]. One said as a one-off is not: the change explains it, so it wakes the session once.

use serde_json::{json, Value};

use super::twice::Count;
use super::{stamp, Finding};

// GUESS: how long an unanswered flag waits before it is said again.
// PROCESS: `COORDINATOR_KEPT_AWAKE.slow_run_answered`
pub const AGAIN_S: f64 = 600.0;
// GUESS: the flags after which the counts of false alarms and misses are first read. The GM named no figure; the task did.
// PROCESS: `COORDINATOR_KEPT_AWAKE.slow_run_answered`
pub const DUE: usize = 10;

// The log's events, and the findings' kinds.
pub const ANSWER: &str = "flag-answer";
pub const MARK: &str = "flag-mark";
pub const OPEN: &str = "flag-open";
pub const READ: &str = "flags-to-read";

// The causes an answer may give, each as the refusal explains it.
const BIG: &str = "big-change";
const CAUSES: [(&str, &str); 6] = [
    (
        "compiled-twice",
        "crates compiled again with nothing changed",
    ),
    (BIG, "one change made the rest compile, each once"),
    ("mixed", "both of these"),
    ("waited", "it waited for a compiler place, a lock or memory"),
    ("failed", "a red, and the search for it"),
    ("other", "none of these: WHY= says what"),
];
const RIGHT: &str = "right";
const FALSE: &str = "false-alarm";
const MISS: &str = "miss";

// What to run about the flag of `run`.
#[must_use]
pub fn ask(run: &str) -> String {
    format!("make slow-run RUN={run} prints a figure for each question and takes the answer")
}

// A run's flag as the log shows it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Flag {
    pub run: String,
    // When it was last raised and last said, in epoch seconds.
    pub raised: f64,
    pub said: f64,
    pub one_off: bool,
    // The answer that closed it, none while it is open.
    pub answer: Option<Value>,
}

// Every flag of `log`, in the order they were first raised.
#[must_use]
pub fn flags(log: &[Value]) -> Vec<Flag> {
    let mut out: Vec<Flag> = Vec::new();
    for l in log {
        let t = l["t"].as_f64().unwrap_or(0.0);
        if l["event"] == ANSWER {
            if let Some(f) = out.iter_mut().find(|f| l["flag"] == f.run.as_str()) {
                f.answer = Some(l.clone());
            }
            continue;
        }
        let found = l["found"].as_array().filter(|_| l["event"] == "wake");
        for f in found.into_iter().flatten() {
            let Some(run) = f["evidence"]["flag"].as_str() else {
                continue;
            };
            let at = out.iter().position(|x| x.run == run).unwrap_or_else(|| {
                out.push(Flag {
                    run: run.to_owned(),
                    ..Flag::default()
                });
                out.len() - 1
            });
            let one = &mut out[at];
            one.said = t;
            if f["kind"] != OPEN {
                one.raised = t;
                one.one_off = f["evidence"]["one_off"] == true;
                one.answer = None;
            }
        }
    }
    out
}

// The flag of `run`, where `log` holds one.
#[must_use]
pub fn of(log: &[Value], run: &str) -> Option<Flag> {
    flags(log).into_iter().find(|f| f.run == run)
}

// Whether `log` holds a flag of `run`, open or answered.
#[must_use]
pub fn known(log: &[Value], run: &str) -> bool {
    of(log, run).is_some()
}

// Whether the slow run `run` may be flagged at `now`: no flag of it yet, or one answered, or said as a one-off that it no longer is
// (`one_off`), an hour (`again_s`) or more ago.
#[must_use]
pub fn may(log: &[Value], run: &str, now: f64, again_s: f64, one_off: bool) -> bool {
    let Some(f) = of(log, run) else {
        return true;
    };
    let closed = f.answer.as_ref().map(|a| a["t"].as_f64().unwrap_or(0.0));
    let from = closed.or_else(|| (f.one_off && !one_off).then_some(f.raised));
    from.is_some_and(|t| now - t >= again_s) && !(f.one_off && one_off)
}

// The open flags to say again at `now`, and that the counts are due to be read, once.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.slow_run_answered`
pub fn found(log: &[Value], now: f64) -> Vec<Finding> {
    let all = flags(log);
    let mut out: Vec<Finding> = all
        .iter()
        .filter(|f| f.answer.is_none() && !f.one_off && now - f.said >= AGAIN_S)
        .map(|f| Finding {
            kind: OPEN,
            line: format!(
                "watchdog: the flag of {}, raised {}, has no answer - {}",
                f.run,
                stamp(f.raised),
                ask(&f.run)
            ),
            evidence: json!({"flag": f.run}),
        })
        .collect();
    let told = || {
        log.iter()
            .filter_map(|l| l["found"].as_array())
            .flatten()
            .any(|f| f["kind"] == READ)
    };
    if all.len() >= DUE && !told() {
        out.push(Finding {
            kind: READ,
            line: format!(
                "watchdog: {} runs have been flagged as slow, so the counts are due to be read - {} - more false alarms than misses ask \
                 for a looser bar or fewer questions, more misses for a stricter one (LANE_WATCHDOG_TWICE_S; \
                 docs/process/question-lists/slow-run.md; docs/process/audits/slow-run-flags.md)",
                all.len(),
                tally(log)
            ),
            evidence: json!({"flags": all.len()}),
        });
    }
    out
}

// The flags counted by what became of them, for the report. A run's last mark is the one that counts.
#[must_use]
pub fn tally(log: &[Value]) -> String {
    let all = flags(log);
    let open = all.iter().filter(|f| f.answer.is_none()).count();
    let mut marks: std::collections::BTreeMap<&str, &str> = std::collections::BTreeMap::new();
    for l in log.iter().filter(|l| l["event"] == MARK) {
        if let Some((run, mark)) = l["flag"].as_str().zip(l["mark"].as_str()) {
            marks.insert(run, mark);
        }
    }
    let n = |m: &str| marks.values().filter(|x| **x == m).count();
    let unmarked = all.iter().filter(|f| !marks.contains_key(f.run.as_str()));
    format!(
        "{} flag(s), {open} with no answer; {} marked right, {} false alarm(s), {} not marked; {} miss(es)",
        all.len(),
        n(RIGHT),
        n(FALSE),
        unmarked.count(),
        n(MISS)
    )
}

// The words given to `make slow-run`.
#[derive(Debug, Clone, Default)]
pub struct Words {
    pub cause: Option<String>,
    pub why: Option<String>,
    pub task: Option<String>,
    pub no_task: Option<String>,
    pub mark: Option<String>,
}

// Whether `t` names a task: `S1628`, or `F530.T12`.
fn names_task(t: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    let after = |s: &str, c: char| s.strip_prefix(c).is_some_and(digits);
    after(t, 'S')
        || t.split_once('.')
            .is_some_and(|(f, t)| after(f, 'F') && after(t, 'T'))
}

// The line that `w` adds to the log about `run` at `now`: a mark, or an answer checked against `count`, what the run compiled.
//
// # Errors
// Why the words are refused, with what to give instead.
pub fn line(log: &[Value], run: &str, w: &Words, count: &Count, now: f64) -> Result<Value, String> {
    let known = known(log, run);
    let why = w.why.as_deref().unwrap_or("").trim();
    if !karo_base::escape::enough(why) {
        return Err("slow-run: WHY= says what was found, two words or more".to_owned());
    }
    let mut line = json!({"utc": stamp(now), "t": now, "flag": run, "why": why});
    if let Some(mark) = w.mark.as_deref() {
        if ![RIGHT, FALSE, MISS].contains(&mark) {
            return Err(format!(
                "slow-run: MARK={mark} is none of {RIGHT}, {FALSE}, {MISS}"
            ));
        }
        if !known && mark != MISS {
            return Err(format!(
                "slow-run: no flag was raised for {run}, so it can only be marked MARK={MISS}"
            ));
        }
        line["event"] = json!(MARK);
        line["mark"] = json!(mark);
        return Ok(line);
    }
    let cause = w.cause.as_deref().unwrap_or("");
    if !CAUSES.iter().any(|(c, _)| *c == cause) {
        let each: Vec<String> = CAUSES.iter().map(|(c, is)| format!("{c} ({is})")).collect();
        return Err(format!("slow-run: CAUSE= is one of {}", each.join(", ")));
    }
    if !known {
        return Err(format!(
            "slow-run: no flag was raised for {run}; one that should have been is MARK={MISS}"
        ));
    }
    if cause == BIG && count.again > 0 {
        return Err(format!(
            "slow-run: not a big change alone - {} crate(s) were compiled twice, {:.1} minutes: {}. CAUSE=compiled-twice, or CAUSE=mixed \
             where the change was large too",
            count.again,
            count.again_s / 60.0,
            count.named()
        ));
    }
    let owed = w.no_task.as_deref().unwrap_or("").trim();
    match w.task.as_deref().map(str::trim) {
        Some(t) if names_task(t) => line["task"] = json!(t),
        Some(t) => {
            return Err(format!(
                "slow-run: TASK={t} is no task's id (S1628, F530.T12)"
            ))
        }
        None if karo_base::escape::enough(owed) => line["no_task"] = json!(owed),
        None => {
            return Err(
                "slow-run: TASK=<the task that mends it>, or NO_TASK=\"<why none is owed>\""
                    .to_owned(),
            )
        }
    }
    line["event"] = json!(ANSWER);
    line["cause"] = json!(cause);
    line["twice"] = json!(count.again);
    line["twice_s"] = json!(count.again_s);
    Ok(line)
}

pub mod figures;

#[cfg(test)]
mod tests;
