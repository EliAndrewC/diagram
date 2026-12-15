//! PROCESS: `COORDINATOR_KEPT_AWAKE.one_wake_up` - The coordinating session never ends a turn with work owed and nothing set to wake it
//!
//! ONE LANE-WAIT AT A TIME (468 T216): a Bash call that starts a `make lane-wait` of the session's clone while one already runs - in
//! `/proc`, or a background call of this session's transcript with no notice yet (`launched`) - is refused at `PreToolUse`, naming the
//! running one's pid (or background task) and that it already wakes the session. WHY: on 2026-12-05 the coordinator started one at
//! ~17:55Z (after 468 T199's hand-in) and another at ~18:05Z (after briefing T200) while the first still waited, and the GM saw two in
//! his task list; the Stop rule (`judge_lane`) already read the running wait and passed, so the second one only doubled the wake.
//!
//! THE ESCAPE: `LANE_WAIT_OK="<why, two words or more>"` in the command (`shared::escape`), recorded - the Stop rule's token, used
//! where a command's escape goes. A subagent's call is judged too: a second wait wakes twice whoever starts it.
//!
//! ONE WAKE-UP A SESSION (477 T548): a lane-wait is refused too while the clone's watchdog runs (its lock held) - the watchdog steps
//! the same wait (the lane crate's `wake::step`), so a lane-wait beside it wakes the session twice for one lane line.
// GUARD_EDIT_OK: feature 468 T216 - adding an operation, a second make lane-wait of the clone refused while one runs
// GUARD_EDIT_OK: feature 477 T548 - a lane-wait refused beside a running watchdog

use std::path::Path;

use super::{launched, waiter, LANE_TOKEN};
use crate::protocol::{Answer, Event};
use crate::shared::escape::{escape_or_refuse, Escape};
use crate::shared::lane_wake;
use crate::shared::log::fire;
use crate::shared::session::Session;
use crate::shared::state::field;

/// The verdict on one `PreToolUse` call of the session whose clone is `clone`: a refusal where it starts a second lane-wait.
pub(crate) fn decide(event: &Event, session: &Session, clone: Option<&Path>) -> Vec<Answer> {
    let command = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    let cwd = Path::new(field(&event.input, "cwd"));
    let Some(clone) =
        clone.filter(|c| event.tool() == "Bash" && launched::runs_wait(command, cwd, c))
    else {
        return Vec::new();
    };
    let proc = crate::shared::env::opt("POOL_IDLE_PROC").unwrap_or_else(|| "/proc".to_owned());
    let watched = || {
        let common = super::common_of(clone);
        lane_wake::lock_held(&common, lane_wake::WATCHDOG_LOCK).then(|| WATCHDOG.to_owned())
    };
    let transcript = Path::new(field(&event.input, "transcript_path"));
    let running = waiter(Path::new(&proc), clone).map(|p| format!("pid {p}"));
    let Some(which) = running
        .or_else(|| {
            launched::running(transcript, clone, Path::new(&proc))
                .map(|t| format!("background task {t}"))
        })
        .or_else(watched)
    else {
        return Vec::new();
    };
    let log = |kind: &str, detail: &str, rule: &str| {
        fire("pool-idle", kind, detail, rule, &event.input, session);
    };
    match escape_or_refuse(command, LANE_TOKEN) {
        Escape::Escaped(why) => {
            log("escaped", &why, "lane-wait-again-ok");
            Vec::new()
        }
        Escape::Refused(text) => {
            log("blocked", &which, "LANE_WAIT_OK-no-reason-again");
            vec![Answer::Refuse(text)]
        }
        Escape::None => {
            log("blocked", &which, "lane-wait-again");
            vec![Answer::Refuse(refusal(&which))]
        }
    }
}

/// What `which` reads where the clone's watchdog runs, no lane-wait (477 T548).
const WATCHDOG: &str = "watchdog";

/// The refusal of a second start, `which` the running wait's pid or background task, or [`WATCHDOG`].
fn refusal(which: &str) -> String {
    if which == WATCHDOG {
        // GUARD_EDIT_OK: feature 477 T548 - adding an operation: the refusal of a lane-wait beside the watchdog
        return format!(
            "pool-idle: the watchdog of this clone runs and steps the lane's wait itself, so a make lane-wait beside it wakes this session twice. Start none. To start one anyway: {LANE_TOKEN}=\"<why, two words or more>\" before the command.\n"
        );
    }
    format!(
        // GUARD_EDIT_OK: message-check a4ea6baf07c543f60 - BREVITY: the twice-woken clause restated the one before it
        "pool-idle: a make lane-wait of this clone already runs ({which}) and wakes this session when the lane owes it a line. Start none. To start one anyway: {LANE_TOKEN}=\"<why, two words or more>\" before the command.\n"
    )
}

#[cfg(test)]
mod tests;
