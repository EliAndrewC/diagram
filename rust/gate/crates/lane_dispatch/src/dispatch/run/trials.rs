// THE LOOK AT A SETTING'S TRIAL, STARTED BY THE RUNNER once the trial's hours have passed (529 T11). A set of a setting leaves a line in
// `karo-lane/trials.jsonl` with the time of its look (`measure trials`, the `trials` crate); at that time [`LOOK`] is let go, which judges
// every trial due and writes each one's line. Where such a line has something under `tell`, the session is told it once, by an `owed` line.
//
// Each step is a `move` line of the lane's log: [`LOOKED`], a look started; [`TOLD`], a trial told. Nothing of the lane waits for a look: it
// runs apart at a low priority and builds nothing. One that left a trial without its line is started again after [`AGAIN_S`], and a trial
// still without one [`LATE_S`] past its time is filed as a task.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at

use karo_lane_facts::watch_filing::Filing;
use karo_text::names::lane_dir;
use serde_json::{json, Value};

use super::super::builder::SHELL;
use super::restart::{is, text, At};
use crate::{log, moves};

pub const LOOKED: &str = "trials-looked";
pub const TOLD: &str = "trial-told";
// The seconds before a look that left a trial without its line is started again.
// PROCESS: GUESS
const AGAIN_S: f64 = 3_600.0;
// The seconds past its time after which a trial with no line is filed.
// PROCESS: GUESS
const LATE_S: f64 = 14_400.0;
// The look, let go at once: its words go to a file of their own, since a pipe held open would hold the runner.
const LOOK: &str = "d=\"$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/trials\"; mkdir -p \"$d\" && setsid -f nice -n 10 make -s trial-look > \"$d/look.out\" 2>&1 < /dev/null";

fn wrote(at: At<'_>, mv: Value) -> Option<Value> {
    let written = log::append(at.common, at.now, moves::MOVE, &mv);
    written.ok().map(|()| mv)
}

// The words of each trial looked at, and of the earlier answers that no longer hold (`measure trials moved`), that the session has not been told.
fn untold<'a>(
    rows: &'a [Value],
    lines: &'a [Value],
) -> impl Iterator<Item = (String, String)> + 'a {
    let told = |trial: &Value| lines.iter().any(|l| is(l, TOLD) && l["trial"] == *trial);
    rows.iter()
        .filter(|r| (r["event"] == "look" || r["event"] == "moved") && r["tell"].is_string())
        .filter(move |r| !told(&r["trial"]))
        .map(|r| (text(r, "trial"), text(r, "tell")))
}

// The time of the oldest look that is due at `clock` and has left no line.
fn due(rows: &[Value], clock: f64) -> Option<f64> {
    let looked = |s: &Value| {
        rows.iter()
            .any(|r| r["event"] == "look" && r["trial"] == s["trial"])
    };
    rows.iter()
        .filter(|r| r["event"] == "set" && !looked(r))
        .filter_map(|r| karo_os::iso::parse(&text(r, "look_at")))
        .filter(|t| *t <= clock)
        .reduce(f64::min)
}

// The task for a trial that has long had no look.
fn late() -> Filing {
    Filing {
        key: "setting-trials-late".to_owned(),
        mark: "a setting's trial gets no look".to_owned(),
        title: "a setting's trial is hours past its look and has no line: find why (karo-lane/trials/look.out) and mend it".to_owned(),
        note: "make trials lists the trials that are due".to_owned(),
        asks: "It is done when make trials shows no trial as due.".to_owned(),
        ..Filing::default()
    }
}

// The sweep at `at`: what a look found told, and a look started where a trial is due. The move lines written.
#[must_use]
pub fn sweep(at: At<'_>) -> Vec<Value> {
    // a test harness is no runner, unless it names the shell
    if crate::gate::exe().is_none() && (at.env)(SHELL).is_none() {
        return Vec::new();
    }
    let rows = log::lines_of(&lane_dir(at.common).join("trials.jsonl"));
    if rows.is_empty() {
        return Vec::new();
    }
    let lines = log::read(at.common);
    let mut made = Vec::new();
    for (trial, words) in untold(&rows, &lines) {
        // the move is written once the words are, so that a line that failed is tried again
        if log::append(at.common, at.now, "owed", &json!({"line": words})).is_ok() {
            made.extend(wrote(at, json!({"move": TOLD, "trial": trial})));
        }
    }
    let clock = karo_os::iso::parse(at.now).unwrap_or(0.0);
    let Some(since) = due(&rows, clock) else {
        return made;
    };
    // the looks started since the oldest trial due was
    let tried: Vec<&Value> = lines
        .iter()
        .filter(|l| is(l, LOOKED) && super::started_at(l) >= since)
        .collect();
    let last = tried.last().map(|l| super::started_at(l));
    if last.is_some_and(|t| clock - t < AGAIN_S) {
        return made;
    }
    // filed once, and not again at each hour after it
    let filed =
        clock - since > LATE_S && !tried.is_empty() && !tried.iter().any(|l| l["late"] == true);
    let unfiled = filed.then(|| late().keep(at.common)).and_then(Result::err);
    let refused = super::launch::release(at.common, at.env, LOOK).err();
    made.extend(wrote(
        at,
        json!({"move": LOOKED, "late": filed && unfiled.is_none(), "refused": refused, "unfiled": unfiled.map(|e| e.to_string())}),
    ));
    made
}
