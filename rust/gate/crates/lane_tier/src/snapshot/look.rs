// A LOOK AT HOW RIGHTLY NEW TASKS ARE LABELED IS FILED WHEN IT IS DUE, so that nobody has to remember it. As each batch's run begins the task files
// added on `staging` since the last look's base are counted, and at the setting `filing-look-every` the look is filed as a standalone
// task, by the program behind `make task-add`, unless one is open (its header says [`HEADER`]). A builder makes the look with
// `make filing-labels`, and its hand-in moves the base. With no look on record nothing is due. A filing that fails writes an `owed` line
// with its command, one a [`SAID_S`], and is tried again beside the first batch past [`AGAIN_S`].
// PROCESS: TASK_IS_ITS_OWN_FILE.labels_looked_at

use karo_gate_land_base::branches::STAGING;
use karo_gate_measure_where::measure::filing_look::{
    added, answers, base, setting, EVERY, KEPT, TEXT,
};
use karo_text::layout::Layout;
use serde_json::json;

use super::again::{open_with, Filing};
use super::beside::Files;
use crate::git::git;
use crate::log;
use crate::tier::{at, line, lines};

const HEADER: &str = "look: filing-labels";
const EVENT: &str = "filing-look";

// How long a failed filing is not said again, in seconds.
// PROCESS: GUESS - a day
const SAID_S: f64 = 86_400.0;

// The event of a try that failed again and was not said.
const UNFILED: &str = "unfiled";

// How long a failed filing is not tried again, in seconds. Made between two batches, where a filing then stood, the few that failed on
// 2026-12-26 were tried after every one, and each then stood 83 to 173 s where it had stood 6 to 12. Beside a run they would still take a
// processor from its checks.
// PROCESS: GUESS - an hour
const AGAIN_S: f64 = 3600.0;

// Whether a filing under `event` failed less than [`AGAIN_S`] ago, so that this batch does not try it.
pub(super) fn put_off(t: &Files, event: &str) -> bool {
    let now = t.now;
    lines(t.common).iter().any(|r| {
        (r["event"] == "owed" || r["event"] == UNFILED)
            && r["why"] == event
            && r["at"].as_f64().is_some_and(|at| now - at < AGAIN_S)
    })
}

// Files the look where it is due.
//
// # Errors
// A file or a line of the log that could not be written.
pub(super) fn filed(t: &Files) -> Result<(), String> {
    let tree = Layout::from_common(t.common).coordinator();
    let kept = git(&tree, &["show", &format!("{STAGING}:{KEPT}")]).unwrap_or_default();
    let Some(since) = base(&kept) else {
        return Ok(());
    };
    let new = added(&|args| git(&tree, args), &since, STAGING).len();
    if new < setting(&tree, EVERY) || open_with(&tree, HEADER).is_some() || put_off(t, EVENT) {
        return Ok(());
    }
    let section = t.common.join(log::DIR).join("filing-look.md");
    at(&section, std::fs::write(&section, TEXT))?;
    let filing = filing(new, &section.display().to_string());
    let Err(why) = filing.filed(t.common) else {
        return Ok(());
    };
    unfiled(
        t,
        EVENT,
        "the look at how rightly new tasks are typed",
        (&why, &filing),
    )
}

// The `owed` line of a `filing` that is due and failed for `why`: `what` it files, under `event`, one a [`SAID_S`]; between two, a
// line that wakes no one, which [`put_off`] reads.
//
// # Errors
// A line of the log that could not be written.
pub(super) fn unfiled(
    t: &Files,
    event: &str,
    what: &str,
    (why, filing): (&str, &Filing),
) -> Result<(), String> {
    let now = t.now;
    let said = |r: &serde_json::Value| {
        r["event"] == "owed" && r["why"] == event && now - r["at"].as_f64().unwrap_or(0.0) < SAID_S
    };
    if lines(t.common).iter().any(said) {
        return line(t.common, UNFILED, &json!({"why": event, "at": now}));
    }
    let said = format!(
        "lane: {what} is due and could not be filed ({why}) - file it from the coordinator's tree, {}: {}",
        Layout::from_common(t.common).coordinator().display(),
        filing.command()
    );
    line(
        t.common,
        "owed",
        &json!({"why": event, "at": now, "line": said}),
    )
}

// The filing of a look over `new` tasks, its text at `section`.
fn filing(new: usize, section: &str) -> Filing {
    Filing {
        args: ["task-add", "--form", "file", "--section", section]
            .map(str::to_owned)
            .to_vec(),
        env: answers(new),
        into: None,
    }
}
