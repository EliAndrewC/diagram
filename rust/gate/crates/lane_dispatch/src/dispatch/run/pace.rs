// THE LOOK AT FINISHED TASKS, STARTED BY THE RUNNER: every [`EVERY_S`] `make pace` (the `pace` crate) holds what the tasks finished since the last
// look took against what their changes needed, and writes a row. Where the row names a figure past its limit, one headless reader is started,
// [`AGENT`] (`.claude/agents/pace-look.md`), on the look's page; once it has ended, `make pace-answered` takes its answers and files what has none. A
// look with nothing past starts nobody.
//
// Each step is a `move` line of the lane's log: [`LOOKED`], a look started; [`ASKED`], its reader started; [`CLOSED`], its answers taken.
//
// Nothing of the lane waits for it: the look runs apart at a low priority, and builds nothing. It is noticed when it stops: starts that have
// left no row for [`LATE_S`] are filed as a task ([`late`]), and a look that no reader could be started on by the time the next is due is closed
// with no answer, by which each of its figures is filed.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::path::Path;

use karo_lane_facts::watch_filing::Filing;
use karo_text::names::lane_dir;
use serde_json::{json, Value};

use super::super::builder::SHELL;
use super::restart::{agent_command, bounded, is, text, At, REVIEW_S};
use crate::{log, moves};

// The reader's agent type, and its marker.
pub const AGENT: &str = "pace-look";
pub const LOOKED: &str = "pace-looked";
pub const ASKED: &str = "pace-asked";
pub const CLOSED: &str = "pace-closed";
// The seconds between two looks: the GM's "every 4 hours or something" (2026-12-26).
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
const EVERY_S: f64 = 14_400.0;
// The seconds without a row after which a task is filed: three looks.
// PROCESS: GUESS
const LATE_S: f64 = 3.0 * EVERY_S;
// The lane log's event of a promotion (`lane_tier`'s `snapshot::promoted::EVENT`, a crate this one does not stand on).
const PROMOTED: &str = "promoted";
// The look, let go at once: its words go to a file of their own, since a pipe held open would hold the runner.
const LOOK: &str = "setsid -f nice -n 10 make -s pace KEEP=1 > \"$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/pace.out\" 2>&1 < /dev/null";

// The reader started last, where its look is not closed yet.
fn unclosed(lines: &[Value]) -> Option<&Value> {
    let last = |l: &&Value| is(l, ASKED) || is(l, CLOSED);
    lines.iter().rfind(last).filter(|l| is(l, ASKED))
}

// Whether the reader last started still lives: the runner does not count as idle while one does.
#[must_use]
pub fn in_flight(lines: &[Value], proc: &Path) -> bool {
    unclosed(lines).is_some_and(|a| super::lives(proc, a))
}

// The time of the newest look with a figure past its limit that no reader has been given and none has closed.
fn unread(rows: &[Value], lines: &[Value]) -> Option<String> {
    let look = rows.iter().rfind(|r| r["utc"].is_string())?;
    let past = look["past"].as_object().is_some_and(|p| !p.is_empty());
    let utc = text(look, "utc");
    let given = |l: &Value| (is(l, ASKED) || is(l, CLOSED)) && l["look"] == *utc;
    (past && !lines.iter().any(given)).then_some(utc)
}

// The task for looks that have long left no row, `since` when the first start after the last row was.
fn late(since: &str) -> Filing {
    Filing {
        key: format!("pace-late-{since}"),
        mark: "the look at finished tasks gives no row".to_owned(),
        title: format!("make pace, the four-hourly look that shows what slows builders, has written no row since {since}: find why (karo-lane/pace.out) and mend it"),
        note: format!("no row in karo-lane/pace.jsonl since {since}"),
        asks: "It is done when `make pace-report` shows a new look.".to_owned(),
        ..Filing::default()
    }
}

// The first start since the last row, where it lies further back than [`LATE_S`] at `clock`.
fn failing(rows: &[Value], lines: &[Value], clock: f64) -> Option<String> {
    let look = rows.iter().rfind(|r| r["utc"].is_string());
    // a row is stamped as its look begins, a moment after the start
    let last = look.map_or(0.0, super::started_at);
    let after = |l: &&Value| is(l, LOOKED) && super::started_at(l) > last;
    let first = lines.iter().find(after)?;
    (clock - super::started_at(first) > LATE_S).then(|| text(first, "utc"))
}

fn wrote(at: At<'_>, mv: Value) -> Option<Value> {
    let written = log::append(at.common, at.now, moves::MOVE, &mv);
    written.ok().map(|()| mv)
}

// Closes the look `utc` with what its reader said in `said`, a file, which is "" where it had none; the move written.
fn close(at: At<'_>, utc: &str, said: &str, failed: &str) -> Option<Value> {
    let hand = format!("make pace-answered LOOK='{utc}' LOG='{said}'");
    let refused = super::launch::release(at.common, at.env, &hand).err();
    wrote(
        at,
        json!({"move": CLOSED, "look": utc, "failed": failed, "refused": refused}),
    )
}

// The sweep at `at`: a reader's end read and its look closed, one past its bound ended, one started on a look that names a figure, and a new
// look started where its hours are up. The move lines written.
#[must_use]
pub fn sweep(at: At<'_>, proc: &Path) -> Vec<Value> {
    // a test harness is no runner, unless it names the shell
    if crate::gate::exe().is_none() && (at.env)(SHELL).is_none() {
        return Vec::new();
    }
    let lines = log::read(at.common);
    if let Some(a) = unclosed(&lines) {
        if super::lives(proc, a) {
            let past = (
                REVIEW_S,
                "it read the look at finished tasks past its bound",
            );
            return bounded(at, proc, &lines, a, past).into_iter().collect();
        }
        return close(at, &text(a, "look"), &text(a, "agent_log"), "")
            .into_iter()
            .collect();
    }
    let rows = log::lines_of(&lane_dir(at.common).join("pace.jsonl"));
    let clock = karo_os::iso::parse(at.now).unwrap_or(0.0);
    let started = lines.iter().rfind(|l| is(l, LOOKED));
    let due = started.is_none_or(|l| clock - super::started_at(l) >= EVERY_S);
    if let Some(utc) = unread(&rows, &lines) {
        let program = crate::dispatch::program(at.env, crate::gate::exe().is_none()).filter(|_| {
            karo_lane::tiers::run_dispatches(at.common) && super::room(at.common, at.env)
        });
        let failed = match program.map(|p| start(at, &p, &utc)) {
            Some(Ok(mv)) => return vec![mv],
            Some(Err(why)) => format!("its reader did not start: {why}"),
            None => "the runner could start no reader, by make tiers (run-dispatch) or for want of memory".to_owned(),
        };
        // it is tried at each sweep until the next look is due
        return if due {
            close(at, &utc, "", &failed).into_iter().collect()
        } else {
            Vec::new()
        };
    }
    // where nothing was ever promoted there is no finished task to look at
    if !due || !lines.iter().any(|l| l["event"] == PROMOTED) {
        return Vec::new();
    }
    let filed = failing(&rows, &lines, clock).map(|since| late(&since).keep(at.common));
    let unfiled = filed.and_then(Result::err).map(|e| e.to_string());
    let refused = super::launch::release(at.common, at.env, LOOK).err();
    wrote(
        at,
        json!({"move": LOOKED, "refused": refused, "unfiled": unfiled}),
    )
    .into_iter()
    .collect()
}

// Starts the reader of the look `utc` by `program` in the coordinator's tree, whose filings then go the way the session's do; the move written.
fn start(at: At<'_>, program: &str, utc: &str) -> Result<Value, String> {
    let tree = karo_text::layout::Layout::from_common(at.common).coordinator();
    let page = lane_dir(at.common).join(format!("pace-{}.md", utc.replace(':', "")));
    let prompt = format!(
        "Judge the look at finished tasks in {} as your instructions say.",
        page.display()
    );
    let cmd = agent_command(at, &tree, (program, AGENT), &prompt);
    let sent = crate::dispatch::start_said(at.common, &tree, AGENT, &cmd)?;
    let mv = json!({"move": ASKED, "look": utc, "pid": sent.pid, "marker": AGENT, "agent_log": sent.log.to_string_lossy()});
    log::append(at.common, at.now, moves::MOVE, &mv).map_err(|e| e.to_string())?;
    Ok(mv)
}
