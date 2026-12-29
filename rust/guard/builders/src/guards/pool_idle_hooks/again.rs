// PROCESS: `COORDINATOR_KEPT_AWAKE.one_wake_up`
//
// ONE LANE-WAIT AT A TIME: a Bash call that starts a `make lane-wait` of the session's clone while one already runs - in `/proc`, or
// a background call of this session's transcript with no notice yet (`launched`) - is refused at `PreToolUse`, naming the running
// one's pid (or background task) and that it already wakes the session. A second one would only double the wake.
//
// THE ESCAPE: `LANE_WAIT_OK="<why, two words or more>"` in the command (`karo_base::escape`), recorded - the Stop rule's token, used
// where a command's escape goes. A subagent's call is judged too: a second wait wakes twice whoever starts it.
//
// ONE WAKE-UP A SESSION: a lane-wait is refused too while the clone's watchdog runs - the watchdog steps the same wait (the lane
// crate's `wake::step`), so a lane-wait beside it wakes the session twice for one lane line.

use std::path::Path;

use super::{launched, waiter, LANE_TOKEN};
use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event};
use karo_lane::lane_wake;
use karo_os::log::fire;
use karo_os::session::Session;

// The verdict on one `PreToolUse` call of the session whose clone is `clone`: a refusal where it starts a second lane-wait, or a
// second watchdog ([`watchdog_again`]).
pub(crate) fn decide(event: &Event, session: &Session, clone: Option<&Path>) -> Vec<Answer> {
    let command = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    let cwd = Path::new(field(&event.input, "cwd"));
    if let Some(refused) = clone.and_then(|c| watchdog_again(event, session, command, cwd, c)) {
        return vec![refused];
    }
    let Some(clone) =
        clone.filter(|c| event.tool() == "Bash" && launched::runs_wait(command, cwd, c))
    else {
        return Vec::new();
    };
    let proc = karo_text::env::opt("POOL_IDLE_PROC").unwrap_or_else(|| "/proc".to_owned());
    let watched = || {
        let common = super::common_of(clone);
        lane_wake::watchdog::attended(&common).then(|| WATCHDOG.to_owned())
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

// ONE WATCHDOG BY HAND: a Bash call starting the clone's `make watchdog` (never `watchdog-stop` or `watchdog-report`) while one
// runs is refused here, before it launches. The watchdog's own lock would refuse it too, but only once it ran, and each such start
// comes back as a failed background task that costs the session a turn. No escape: the lock refuses a second start all the same.
fn watchdog_again(
    event: &Event,
    session: &Session,
    command: &str,
    cwd: &Path,
    clone: &Path,
) -> Option<Answer> {
    let held = event.tool() == "Bash"
        && launched::runs_watchdog(command, cwd, clone)
        && lane_wake::watchdog::attended(&super::common_of(clone));
    held.then(|| {
        fire("pool-idle", "blocked", WATCHDOG, "watchdog-again", &event.input, session);
        Answer::Refuse(
            "pool-idle: the watchdog of this clone already runs (its lock held), and the turn's end starts it again by itself once it wakes. Start none.\n"
                .to_owned(),
        )
    })
}

// What `which` reads where the clone's watchdog runs and no lane-wait does.
const WATCHDOG: &str = "watchdog";

// The refusal of a second start, `which` the running wait's pid or background task, or [`WATCHDOG`].
fn refusal(which: &str) -> String {
    if which == WATCHDOG {
        return format!(
            "pool-idle: the watchdog of this clone runs and steps the lane's wait itself, so a make lane-wait beside it wakes this session twice. Start none. To start one anyway: {LANE_TOKEN}=\"<why: 2+ words, 8+ characters>\" before the command.\n"
        );
    }
    format!(
        "pool-idle: a make lane-wait of this clone already runs ({which}) and wakes this session when the lane owes it a line. Start none. To start one anyway: {LANE_TOKEN}=\"<why: 2+ words, 8+ characters>\" before the command.\n"
    )
}

#[cfg(test)]
mod tests;
