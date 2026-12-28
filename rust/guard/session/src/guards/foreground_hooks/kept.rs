// ONE MATTER, ONE WAKE: the end of every background job of the session's opens a turn on the GM's screen. A matter that the session carries
// itself goes through them one after another, the end of each starting the next: 73 of the 214 jobs of 2026-12-25T20:48Z to 12-28T14:56Z were
// such further steps. So a job sent in a turn that the end of one of its own opened, within [`WINDOW`] of the last, is refused, with the
// command that gives the whole matter to a helper of its desk.
//
// A JOB is a command sent in the background, or one with [`TOKEN`], which keeps the wake of a filing. A filing without it runs as a quiet
// job, and a make of [`WAITS`] is a wait on a condition: neither is one. A foreground call that outlasts the cap wakes the session too,
// but nobody can tell beforehand. A turn the GM opened, or wrote in, refuses none, nor does one that the watchdog, the desk or a timer opened.
//
// A job another guard refuses is not counted, since it is written once the call has passed. No escape: the refusal says when the next
// is free. Where the runner starts no helpers (`run-dispatch` at `session`) none is refused.
// PROCESS: `COORDINATOR_KEPT_AWAKE.one_wake_kept`

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::make::invoked;
use l7r_base::once::hhmm;
use l7r_base::state::field;
use l7r_base::transcript::backward;
use l7r_hooks::protocol::{Answer, OnPass};

// The escape's token, in the command.
pub(super) const TOKEN: &str = "WAKE_OK";

// The make targets that wait on a condition.
const WAITS: [&str; 3] = ["wait-for", "lane-wait", "watchdog"];

// How long after a job the next is a second one, in seconds.
// PROCESS: GUESS
pub(super) const WINDOW: i64 = 30 * 60;

// The file of the last job, seconds past the epoch.
pub(super) fn file(common: &Path) -> PathBuf {
    l7r_text::names::lane_dir(common).join("wake-kept")
}

// The reason `cmd` gives for keeping its wake: none where it has no token, an error where the reason is wanting.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`
pub(super) fn reason(cmd: &str) -> Result<Option<String>, String> {
    match escape_or_refuse(cmd, TOKEN) {
        Escape::None => Ok(None),
        Escape::Refused(text) => Err(text),
        Escape::Escaped(why) => Ok(Some(why)),
    }
}

// Whether the background command `cmd` is a job, and no wait on a condition.
pub(super) fn job(cmd: &str) -> bool {
    !invoked(cmd).iter().any(|t| WAITS.contains(&t.as_str()))
}

// Whether the record `rec` opened the turn, and then whether it is the end of a job or an agent of the session's own. The harness's other
// notices of the kind are its hooks', and name no task.
fn opened(rec: &Value) -> Option<bool> {
    let origin = |at: &str| rec.pointer(at).and_then(Value::as_str);
    match field(rec, "type") {
        "user" if !field(rec, "scheduledTaskId").is_empty() => Some(false),
        "user" => {
            let ended = origin("/origin/kind")? == "task-notification";
            let said = origin("/message/content").unwrap_or_default();
            Some(ended && said.starts_with("<task-notification>\n<task-id>"))
        }
        // what the GM writes while a turn runs makes it theirs
        "attachment" => (origin("/attachment/origin/kind") == Some("human")).then_some(false),
        _ => None,
    }
}

// Whether the end of one of the session's own opened the turn that the transcript at `path` ends in.
fn after_own(path: &str) -> bool {
    let mut own = false;
    let _ = backward::lines(Path::new(path), &mut |raw| {
        let rec: Value = serde_json::from_slice(raw).unwrap_or_default();
        let by = opened(&rec);
        own = by == Some(true);
        by.is_some()
    });
    own
}

// What a job sent at `now` comes to, in the clone whose git common directory is `common` and the session whose transcript is at `path`:
// the write of its time, or the words of its refusal.
// PROCESS: `COORDINATOR_KEPT_AWAKE.one_wake_kept`
pub(super) fn sent(common: &Path, path: &str, now: i64) -> Result<Answer, String> {
    let file = file(common);
    let last = std::fs::read_to_string(&file).unwrap_or_default();
    let last = last.trim().parse::<i64>().ok();
    // a time ahead of the clock is none of the last half hour
    let last = last.filter(|t| (0..WINDOW).contains(&(now - t)));
    if let Some(last) = last {
        if l7r_lane::tiers::run_dispatches(common) && after_own(path) {
            return Err(refusal(last));
        }
    }
    let with = json!({"file": file, "at": now});
    Ok(Answer::OnPass(OnPass { apply: note, with }))
}

// The job written; one that cannot be is not counted.
fn note(with: &Value) {
    let file = Path::new(with["file"].as_str().unwrap_or_default());
    let _ = file.parent().map(std::fs::create_dir_all);
    let _ = std::fs::write(file, with["at"].to_string());
}

fn refusal(last: i64) -> String {
    format!(
        "BLOCKED (foreground): a job of yours ended and opened this turn, and this one would open another (last job sent {}Z; next job \
         allowed {}Z). Hand a helper every step left of the matter:\n\
         make desk ASK=\"<what to do, and what the GM must hear>\"\n\
         It wakes you once or not at all. WAKE_OK= does not pass this; a filing without it still runs, as a quiet job.",
        hhmm(last),
        hhmm(last + WINDOW)
    )
}

#[cfg(test)]
mod tests;
