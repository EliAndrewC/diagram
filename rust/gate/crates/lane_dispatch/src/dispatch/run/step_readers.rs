// THE READER OF A BUILDER'S STEP, STARTED BY THE RUNNER as the step's row lands on `staging`. A row of `builder-steps.json` that asks more of
// builders wants the verdict of [`AGENT`] (`.claude/agents/builder-step-check.md`), and promotion looked only once the row was in its batch: the
// news of it was a red that held every change behind it (check-4461, 2026-12-28). So the runner looks at each poll and before each promotion, asks
// one reader of all the rows that nobody has been asked of, and files each verdict by `make builder-step-judged`.
//
// The moves of the lane's log are `karo_gate_checks`'s (`builder_steps/readers.rs`), which promotion reads too; [`SETTLED`] is this file's own.
//
// A promotion may take a row whose reader is at work, so a refusal, or a row no reader answered, can come once `develop` holds it, where
// promotion compares nothing any more. A task is then filed for it ([`settled`]).
// PROCESS: BUILDER_STEP_WEIGHED.reader_asked_as_it_lands

use std::collections::BTreeSet;
use std::path::Path;

use karo_gate_checks::checks::builder_steps::readers::{
    held, moves as told, notes, reading, shown, unread, verdicts, Reading, ASKED, JUDGED, PATH,
};
use karo_lane_facts::watch_filing::Filing;
use karo_text::names::lane_dir;
use serde_json::{json, Value};

use super::super::builder::SHELL;
use super::restart::{agent_command, bounded, text, At};
use crate::{log, moves};

// The reader's agent type, and its marker.
pub const AGENT: &str = "builder-step-check";
// The move of a row that `develop` took and that no reader adopted, once its task is filed.
pub const SETTLED: &str = "step-readers-settled";
// The seconds after a reader ended with no verdict before another is asked: one that no account could run would else end again at once.
// PROCESS: GUESS
const AGAIN_S: f64 = 60.0;
// How long a reader may take. With `readers::TRIES` it bounds how long promotion may take a row unread, under an hour. The 32 readings on record by
// 2026-12-28 took 4.5 minutes at the median and 20.5 at the most.
// PROCESS: GUESS
const READ_S: f64 = 1_500.0;
// How long a sweep waits for another that is under way: it starts an agent and files a commit at most.
// PROCESS: GUESS
const TURN_S: f64 = 60.0;
const STAGING: &str = "refs/heads/staging";
const DEVELOP: &str = "refs/heads/develop";

// A step and the key of its row's answers.
type Row = (String, String);

fn rows_of(m: &Value) -> Vec<Row> {
    let rows = m["rows"].as_array().into_iter().flatten();
    rows.map(|r| (text(r, "step"), text(r, "key"))).collect()
}

// The readers asked whose end no later move tells. Two started within one second share a log's name, so an end is looked for after its start.
fn open(lines: &[Value]) -> Vec<&Value> {
    let ends = |l: &Value, a: &Value| l["move"] == JUDGED && l["agent_log"] == a["agent_log"];
    let asked = (0..lines.len()).filter(|i| lines[*i]["move"] == ASKED);
    asked
        .filter(|i| !lines[*i..].iter().any(|l| ends(l, &lines[*i])))
        .map(|i| &lines[i])
        .collect()
}

// Whether a reader still lives: the runner does not count as idle while one does.
#[must_use]
pub fn in_flight(lines: &[Value], proc: &Path) -> bool {
    open(lines).into_iter().any(|a| super::lives(proc, a))
}

fn wrote(at: At<'_>, mv: Value) -> Option<Value> {
    let written = log::append(at.common, at.now, moves::MOVE, &mv);
    written.ok().map(|()| mv)
}

// The sweep at `at`: each reader's end read and its verdicts filed, one past its bound ended, one reader started on the rows that want one,
// and a task filed for each row that `develop` took unadopted. The move lines written. One sweep at a time, since the poll's and the one before a
// promotion would else ask two readers of one row.
// PROCESS: BUILDER_STEP_WEIGHED.reader_asked_as_it_lands
#[must_use]
pub fn sweep(at: At<'_>, proc: &Path) -> Vec<Value> {
    // a test harness is no runner, unless it names the shell
    if crate::gate::exe().is_none() && (at.env)(SHELL).is_none() {
        return Vec::new();
    }
    // nothing asked and nothing to ask: no lock is taken for it at each poll
    if told(at.common).is_empty() && unread(at.common, STAGING).is_empty() {
        return Vec::new();
    }
    let turn = lane_dir(at.common).join("step-readers.lock");
    let Ok(Some(_turn)) = karo_os::tool::flock_within(&turn, TURN_S) else {
        return Vec::new();
    };
    let lines = told(at.common);
    let mut made = Vec::new();
    for a in open(&lines) {
        if super::lives(proc, a) {
            let past = (READ_S, "it read builders' steps past its bound");
            made.extend(bounded(at, proc, &log::read(at.common), a, past));
        } else {
            made.extend(judged(at, a));
        }
    }
    let lines = told(at.common);
    made.extend(asked(at, &lines));
    made.extend(settled(at, &lines));
    made
}

// The end of the reader `a`: each verdict it gave filed onto `staging`. One that could not be filed is no verdict, and the row is read again.
// PROCESS: BUILDER_STEP_WEIGHED.verdict_files_itself
fn judged(at: At<'_>, a: &Value) -> Option<Value> {
    let out = text(a, "agent_log");
    let reply = std::fs::read_to_string(&out).unwrap_or_default();
    let by = Path::new(&out).file_stem().unwrap_or_default();
    let by = by.to_string_lossy();
    let rows = rows_of(a);
    let steps: Vec<&str> = rows.iter().map(|(step, _)| &**step).collect();
    let each = rows.iter().zip(verdicts(&reply, &steps));
    let filed: Vec<Value> = each
        .map(|((step, key), verdict)| {
            let refused = verdict.and_then(|v| {
                let hand = format!(
                    "make builder-step-judged STEP={} VERDICT={v} BY={by} KEY={key}",
                    quoted(step)
                );
                super::launch::release(at.common, at.env, &hand).err()
            });
            let stands = verdict.filter(|_| refused.is_none());
            let noted = notes(&reply, step);
            if stands == Some("adopt") && !noted.is_empty() {
                let _ = narrower(step, key, &noted).keep(at.common);
            }
            json!({"step": step, "key": key, "verdict": stands, "refused": refused, "notes": noted})
        })
        .collect();
    wrote(at, json!({"move": JUDGED, "agent_log": out, "rows": filed}))
}

fn quoted(step: &str) -> String {
    format!("'{}'", step.replace('\'', "'\\''"))
}

// One reader started on every row of `staging` that wants one: a row nobody was asked of, and one whose reader gave no verdict [`AGAIN_S`]
// ago, which `develop` may hold by now.
fn asked(at: At<'_>, lines: &[Value]) -> Option<Value> {
    let clock = karo_os::iso::parse(at.now).unwrap_or(0.0);
    let since = |ended: &str| clock - karo_os::iso::parse(ended).unwrap_or(0.0);
    let due = |(step, key): &Row| match reading(lines, step, key) {
        Reading::Nobody(tried) => tried == 0,
        Reading::Again(_, ended) => since(&ended) >= AGAIN_S,
        Reading::Out | Reading::Said(_) => false,
    };
    let mut rows: BTreeSet<Row> = unread(at.common, STAGING).into_iter().collect();
    let again = lines
        .iter()
        .filter(|l| l["move"] == JUDGED)
        .flat_map(rows_of);
    let unanswered = |(step, key): &Row| {
        matches!(reading(lines, step, key), Reading::Again(..))
            && held(at.common, STAGING, step, key).as_deref() == Some("")
    };
    rows.extend(again.filter(unanswered));
    rows.retain(due);
    if rows.is_empty() || !karo_lane::tiers::run_dispatches(at.common) {
        return None;
    }
    let program = crate::dispatch::program(at.env, crate::gate::exe().is_none())?;
    start(at, &program, &rows)
}

// Starts the reader of `rows` by `program` in the coordinator's tree; the move written, none where it did not start: the rows then stay
// asked of nobody, and promotion says so as before.
fn start(at: At<'_>, program: &str, rows: &BTreeSet<Row>) -> Option<Value> {
    let tree = karo_text::layout::Layout::from_common(at.common).coordinator();
    let tip = karo_gate_core::record::repo::git_out(at.common, &["rev-parse", STAGING]);
    let tip = tip.trim();
    let steps: Vec<String> = rows.iter().map(|(step, _)| format!("- {step}\n")).collect();
    let named: Vec<&str> = rows.iter().map(|(step, _)| &**step).collect();
    let prompt = format!(
        "Judge each of these steps, as your instructions say:\n{}{}",
        steps.concat(),
        shown(at.common, tip, &named)
    );
    let cmd = agent_command(at, &tree, (program, AGENT), &prompt);
    let sent = crate::dispatch::start_said(at.common, &tree, AGENT, &cmd).ok()?;
    let rows: Vec<Value> = rows
        .iter()
        .map(|(step, key)| json!({"step": step, "key": key}))
        .collect();
    wrote(
        at,
        json!({"move": ASKED, "rows": rows, "pid": sent.pid, "marker": AGENT, "agent_log": sent.log.to_string_lossy()}),
    )
}

// The task for what a reader noted of a step it adopted; a refused one is taken out by its own.
// PROCESS: BUILDER_STEP_WEIGHED.reader_notes_filed
fn narrower(step: &str, key: &str, noted: &[String]) -> Filing {
    Filing {
        key: format!("builder-step-notes-{key}"),
        mark: format!("a builders' step its reader would narrow: {step}"),
        title: format!("the builders' step {step:?}: cut what is said or done twice, and ask of few what only few need, as its reader noted"),
        note: noted.join("; "),
        asks: "It is done when each note is cut, moved to those it is for, or answered with why it stays.".to_owned(),
        rule: "serves BUILDER_STEP_WEIGHED.reader_notes_filed".to_owned(),
        ..Filing::default()
    }
}

// The task for a step that `develop` took and that its reader refused, or that nobody could be got to read.
fn task(step: &str, key: &str, refused: bool) -> Filing {
    let (what, asks) = if refused {
        ("its reader refused it once develop held it: take it out of the builders", "It is done when no builder runs the step, or a reader has adopted a row with other answers.")
    } else {
        (
            "no reader gave a verdict on it, and develop holds it: have it read",
            "It is done when its row holds a reader's verdict (make builder-step-judged).",
        )
    };
    Filing {
        key: format!("builder-step-{key}"),
        mark: format!("a builders' step no reader adopted: {step}"),
        title: format!("the builders' step {step:?} of {PATH}: {what}"),
        note: format!(
            "the row's answers are {key}; the lane's log has its readers' ends as {JUDGED}"
        ),
        asks: asks.to_owned(),
        rule: "serves BUILDER_STEP_WEIGHED.row_judged".to_owned(),
        saves_tokens: refused,
        // every builder pays for it until this is done
        first: true,
        ..Filing::default()
    }
}

// A task filed for each row whose reading has ended without an `adopt`, once `develop` holds the row with those answers. No refusal
// holds a promotion back.
fn settled(at: At<'_>, lines: &[Value]) -> Vec<Value> {
    let done = |(step, key): &Row| {
        let same = |l: &&Value| l["step"] == **step && l["key"] == **key;
        log::read(at.common)
            .iter()
            .filter(|l| l["move"] == SETTLED)
            .any(|l| same(&l))
    };
    let ended = lines.iter().filter(|l| l["move"] == JUDGED);
    let mut left: BTreeSet<(Row, bool)> = BTreeSet::new();
    for (step, key) in ended.flat_map(rows_of) {
        let refused = match reading(lines, &step, &key) {
            Reading::Said(verdict) if verdict != "adopt" => true,
            Reading::Nobody(_) => false,
            _ => continue,
        };
        left.insert(((step, key), refused));
    }
    let filed = left
        .into_iter()
        .filter(|(row, _)| !done(row))
        .filter_map(|(row, refused)| {
            let (step, key) = &row;
            held(at.common, DEVELOP, step, key)?;
            task(step, key, refused).keep(at.common).ok()?;
            wrote(at, json!({"move": SETTLED, "step": step, "key": key}))
        });
    filed.collect()
}
