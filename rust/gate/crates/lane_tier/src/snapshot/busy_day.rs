// A DAY ON WHICH THE COORDINATING SESSION WAS WOKEN, OR WORKED BY HAND, PAST ITS LINE FILES A TASK BY ITSELF, so that nobody has to notice
// it: the day waits in the lane's directory (`karo_lane_facts::busy_day`) and beside the next batch's run is filed as a standalone task, by the
// program behind `make task-add`. One such task is open at a time (its header says [`HEADER`]); a day past the line meanwhile is dropped,
// its figures still in `make session-turns`. A filing that fails is said once a day and tried again beside the first batch an hour on.
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed

use karo_lane_facts::busy_day;
use karo_text::layout::Layout;

use super::again::{open_with, Filing};
use super::beside::Files;
use super::look::{put_off, unfiled};
use crate::log;
use crate::tier::at;

const HEADER: &str = "watch: coordinator-day";
const EVENT: &str = "busy-day";

// Files the day that waits, where one does.
//
// # Errors
// A file or a line of the log that could not be written.
pub(super) fn filed(t: &Files) -> Result<(), String> {
    let Some([day, said, figures]) = busy_day::waiting(t.common) else {
        return Ok(());
    };
    let tree = Layout::from_common(t.common).coordinator();
    if open_with(&tree, HEADER).is_some() {
        busy_day::done(t.common);
        return Ok(());
    }
    if put_off(t, EVENT) {
        return Ok(());
    }
    let section = t.common.join(log::DIR).join("busy-day.md");
    at(&section, std::fs::write(&section, text(&day, &figures)))?;
    let section = section.display().to_string();
    let filing = Filing {
        args: ["task-add", "--form", "file", "--section", &section]
            .map(str::to_owned)
            .to_vec(),
        env: busy_day::answers(&day, &said),
        into: None,
    };
    match filing.filed(t.common) {
        Ok(_) => {
            busy_day::done(t.common);
            Ok(())
        }
        Err(why) => unfiled(
            t,
            EVENT,
            &format!("the coordinating session's day past its line ({day})"),
            (&why, &filing),
        ),
    }
}

fn text(day: &str, figures: &str) -> String {
    format!(
        "---\n{HEADER}\n---\n\n### {{T}} (a day of the coordinating session's past its line, {day})\n\n{figures}\n\
1. Is the number wrong at all? Set the turns and the commands beside the tasks landed that day and on the days before (`make task-time`): \
more work landed may well wake it more. Where the number is right, move the setting, say why, and close the task.\n\
2. Take the largest cause. Read 20 of its turns: which needed the session, which a runner or a helper could have taken, which nobody.\n\
3. Take that cause away. Never hold a true finding back, and never silence one: the GM, 2026-12-25, \"If there is genuinely something \
valid that the watchdog lets you know about, then it's bad to wait!\"\n"
    )
}
