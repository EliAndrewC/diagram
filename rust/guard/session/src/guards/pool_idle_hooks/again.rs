// PROCESS: `COORDINATOR_KEPT_AWAKE.one_wake_up`
//
// ONE LANE-WAIT AT A TIME (468 T216): a Bash call that starts a `make lane-wait` of the session's clone while one already runs - in
// `/proc`, or a background call of this session's transcript with no notice yet (`launched`) - is refused at `PreToolUse`, naming the
// running one's pid (or background task) and that it already wakes the session. WHY: on 2026-12-05 the coordinator started one at
// ~17:55Z (after 468 T199's hand-in) and another at ~18:05Z (after briefing T200) while the first still waited, and the GM saw two in
// his task list; the Stop rule (`judge_lane`) already read the running wait and passed, so the second one only doubled the wake.
//
// THE ESCAPE: `LANE_WAIT_OK="<why, two words or more>"` in the command (`l7r_base::escape`), recorded - the Stop rule's token, used
// where a command's escape goes. A subagent's call is judged too: a second wait wakes twice whoever starts it.
//
// ONE WAKE-UP A SESSION (477 T548): a lane-wait is refused too while the clone's watchdog runs (its lock held) - the watchdog steps
// the same wait (the lane crate's `wake::step`), so a lane-wait beside it wakes the session twice for one lane line.
// GUARD_EDIT_OK: feature 468 T216 - adding an operation, a second make lane-wait of the clone refused while one runs
// GUARD_EDIT_OK: feature 477 T548 - a lane-wait refused beside a running watchdog

use std::path::Path;

use super::{launched, waiter, LANE_TOKEN};
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::log::fire;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event};
use l7r_lane::lane_wake;

// The verdict on one `PreToolUse` call of the session whose clone is `clone`: a refusal where it starts a second lane-wait, or a
// second watchdog ([`watchdog_again`], 494 T44; GUARD_EDIT_OK: 494 T44 the doc names it).
pub(crate) fn decide(event: &Event, session: &Session, clone: Option<&Path>) -> Vec<Answer> {
    let command = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    let cwd = Path::new(field(&event.input, "cwd"));
    // GUARD_EDIT_OK: feature 494 T44 - adding an operation: a hand start of make watchdog beside a running one refused
    if let Some(refused) = clone.and_then(|c| watchdog_again(event, session, command, cwd, c)) {
        return vec![refused];
    }
    let Some(clone) =
        clone.filter(|c| event.tool() == "Bash" && launched::runs_wait(command, cwd, c))
    else {
        return Vec::new();
    };
    let proc = l7r_base::env::opt("POOL_IDLE_PROC").unwrap_or_else(|| "/proc".to_owned());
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

// ONE WATCHDOG BY HAND (494 T44): a Bash call starting the clone's `make watchdog` (never `watchdog-stop` or `watchdog-report`)
// while its lock is held is refused here, before it launches. WHY: the watchdog's own lock refused such a start only once it ran
// (`lane_watch`'s `watchdog.rs`, exit 2), each returning as a failed background task and costing the session a turn, several times
// 2026-12-18 23:20Z to 12-19 00:25Z. No escape: the lock refuses a second start all the same.
fn watchdog_again(
    event: &Event,
    session: &Session,
    command: &str,
    cwd: &Path,
    clone: &Path,
) -> Option<Answer> {
    let held = event.tool() == "Bash"
        && launched::runs_watchdog(command, cwd, clone)
        && lane_wake::lock_held(&super::common_of(clone), lane_wake::WATCHDOG_LOCK);
    held.then(|| {
        fire("pool-idle", "blocked", WATCHDOG, "watchdog-again", &event.input, session);
        // GUARD_EDIT_OK: feature 494 T44 - adding an operation: the refusal of a second make watchdog
        Answer::Refuse(
            "pool-idle: the watchdog of this clone already runs (its lock held), and the turn's end starts it again by itself once it wakes. Start none.\n"
                .to_owned(),
        )
    })
}

// What `which` reads where the clone's watchdog runs, no lane-wait (477 T548).
const WATCHDOG: &str = "watchdog";

// The refusal of a second start, `which` the running wait's pid or background task, or [`WATCHDOG`].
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
