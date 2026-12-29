// THE GM'S CORRECTIONS, ANSWERED ONCE A DAY BY ONE HELPER. A correction of theirs opens a row in a record of the clone (the escalation
// guard's `miss.rs`), and which question of our lists should have caught it is no decision of the session's alone, so no row wakes it. The
// runner starts one headless agent, [`AGENT`] (`.claude/agents/question-miss.md`), for all the rows that stand open, and once it has ended closes
// the day by `make question-day`, which files a task for the rows left too long and writes the page the session is told of.
//
// Each step is a `move` line of the lane's log:
//
// - [`ASKED`]: the helper started.
// - [`CLOSED`]: the day closed, whatever the helper came to, with what the command said where it refused.
//
// A row left open for two days files its task whether or not a helper ever ran: where none can be started, for the knob, the memory or a start
// that failed, the day is closed without one. Nothing here is made twice in [`DAY_S`], so a close the lane declines is tried again the next day.

use std::path::Path;

use serde_json::{json, Value};

use super::restart::{agent_command, bounded, is, text, At, REVIEW_S};
use crate::{log, moves};

// The helper's agent type, and its marker.
pub const AGENT: &str = "question-miss";
// The move a helper started logs.
pub const ASKED: &str = "misses-asked";
// The move a day closed logs.
pub const CLOSED: &str = "misses-closed";
// The seconds between two helpers, or two closes without one. A list's wording waits on nobody, and a day's rows show what they share.
// PROCESS: GUESS
const DAY_S: f64 = 86_400.0;
// How long a row may stand open before the day is closed for it with no helper; `make question-day` files it by the same two days.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
const LEFT_S: f64 = 2.0 * DAY_S;

// When each row still open in the record of `common` was opened, in seconds.
fn open_since(common: &Path) -> Vec<f64> {
    let rows = log::lines_of(&common.join("karo-question-misses.jsonl"));
    let open = rows.iter().filter(|r| r["state"] == "open");
    open.map(super::started_at).collect()
}

// Whether the helper last started still lives: the runner does not count as idle while one does.
#[must_use]
pub fn in_flight(lines: &[Value], proc: &Path) -> bool {
    unclosed(lines).is_some_and(|a| super::lives(proc, a))
}

// The helper started last, where its day is not closed yet.
fn unclosed(lines: &[Value]) -> Option<&Value> {
    let last = |l: &&Value| is(l, ASKED) || is(l, CLOSED);
    lines.iter().rfind(last).filter(|l| is(l, ASKED))
}

// Closes the day that began at `since`, `failed` saying why no helper gave its answers; the move written.
fn close(at: At<'_>, since: &str, failed: &str) -> Vec<Value> {
    let quoted = failed.replace('\'', " ");
    let hand = format!("make question-day SINCE={since} FAILED='{quoted}'");
    let refused = super::launch::release(at.common, at.env, &hand).err();
    let mv = json!({"move": CLOSED, "since": since, "failed": failed, "refused": refused});
    let written = log::append(at.common, at.now, moves::MOVE, &mv);
    written.ok().map(|()| mv).into_iter().collect()
}

// The sweep at `at`: the helper's end read and its day closed, one past its bound ended, and a new one started where a row stands open and a
// day has gone by. The move lines written.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
#[must_use]
pub fn sweep(at: At<'_>, proc: &Path) -> Vec<Value> {
    let lines = log::read(at.common);
    if let Some(a) = unclosed(&lines) {
        if super::lives(proc, a) {
            let past = (REVIEW_S, "it answered the GM's corrections past its bound");
            return bounded(at, proc, &lines, a, past).into_iter().collect();
        }
        let said = std::fs::read_to_string(text(a, "agent_log")).unwrap_or_default();
        let failed = if said.trim().is_empty() {
            "it ended with no final message"
        } else {
            ""
        };
        return close(at, &text(a, "since"), failed);
    }
    let open = open_since(at.common);
    let clock = karo_os::iso::parse(at.now).unwrap_or(0.0);
    let last = lines.iter().rfind(|l| is(l, CLOSED));
    if open.is_empty() || last.is_some_and(|l| clock - super::started_at(l) < DAY_S) {
        return Vec::new();
    }
    let program = crate::dispatch::program(at.env, crate::gate::exe().is_none())
        .filter(|_| karo_lane::tiers::run_dispatches(at.common) && super::room(at.common, at.env));
    let failed = match program.map(|p| start(at, &p)) {
        Some(Ok(mv)) => return vec![mv],
        Some(Err(why)) => format!("it did not start: {why}"),
        None => {
            "the runner could start no agent, by make tiers (run-dispatch) or for want of memory"
                .to_owned()
        }
    };
    if open.iter().any(|since| clock - since > LEFT_S) {
        return close(at, at.now, &failed);
    }
    Vec::new()
}

// Starts the helper by `program` in the coordinator's tree, whose filings then go the way the session's do; the move written.
fn start(at: At<'_>, program: &str) -> Result<Value, String> {
    let tree = karo_text::layout::Layout::from_common(at.common).coordinator();
    let prompt = "Answer the GM's corrections that stand open, as your instructions say.";
    let cmd = agent_command(at, &tree, (program, AGENT), prompt);
    let sent = crate::dispatch::start_said(at.common, &tree, AGENT, &cmd)?;
    let mv = json!({"move": ASKED, "since": at.now, "pid": sent.pid, "marker": AGENT, "agent_log": sent.log.to_string_lossy()});
    log::append(at.common, at.now, moves::MOVE, &mv).map_err(|e| e.to_string())?;
    Ok(mv)
}
