//! PROCESS: `COORDINATOR_KEPT_AWAKE` - The coordinating session never ends a turn with work owed and nothing set to wake it
//! PROCESS: `POOL_TREES_KEPT_BUSY`, `LANE_HOLD_RELEASED`
//!
//! THE LANE RULE of the pool-idle Stop (461 T21, D9; the owed dispatch, 464 T66; the heartbeat, 464 T160; the owed list's wake
//! source, 477 T385, T398) - the module's doc in `pool_idle_hooks.rs` says each - moved whole out of `pool_idle_hooks.rs` by 477
//! T398, which took that file past the 1,000-line bar.
// GUARD_EDIT_OK: feature 477 T398 - the lane rule moved whole to its own module, past the 1,000-line bar

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

#[cfg(test)]
use super::common_of;
use super::{launched, re, reason};
use crate::guards::stall_watchdog_hooks::pass;
use crate::shared::escape::enough;
use crate::shared::guards::event_log_hooks;
use crate::shared::lane_wake;
use crate::shared::state::field;

/// The lane rule's escape, which starts its line as [`ESCAPE`] does.
static LANE_ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*LANE_WAIT_OK[ \t]*[=:][ \t]*(.*)$"));

pub(super) const LANE_TOKEN: &str = "LANE_WAIT_OK";

/// What the lane rule (461 T21, D9) says of one stop: its `Held` and `Stalled` holds are `COORDINATOR_KEPT_AWAKE.lane_wait_running`,
/// its `Unwoken` hold `COORDINATOR_KEPT_AWAKE.unwoken_stop`, its `Owed` hold `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Lane {
    /// Not held, nothing recorded.
    Quiet,
    /// Not held, recorded: the escape's reason.
    Escaped(String),
    /// The escape with no reason: held.
    NoReason,
    /// Held: what the lane holds, and the clone whose `make lane-wait` would wake the session.
    Held { why: String, clone: PathBuf },
    // GUARD_EDIT_OK: feature 464 T66 - an owed tier review or fix-up check dispatch holds the Stop
    /// Held: a tier review or fix-up check is owed and this session has not dispatched it - the lane's `owed` line naming it.
    Owed(String),
    // GUARD_EDIT_OK: feature 464 T160 - origin/main unmoved past the heartbeat's ceiling while the lane has work holds the Stop
    /// Held: `origin/main` has not moved for the heartbeat's ceiling while the lane has work (`shared::lane_wake::heartbeat`) and no
    /// `make lane-wait` of the clone runs, or a `LANE_WAIT_OK` claims the runners will wake the session - the stall's line, the clone.
    Stalled { line: String, clone: PathBuf },
    // GUARD_EDIT_OK: feature 477 T385 - adding an operation: open owed items with nothing to wake the session hold the Stop
    /// Held: the owed list holds open items (their ids) and nothing runs to wake the session - no `make lane-wait` of the clone, no
    /// agent or background task of the session's own (477 T385) - the ids, and the clone whose `make lane-wait` would wake it.
    Unwoken { ids: Vec<usize>, clone: PathBuf },
}

/// Whether a `LANE_WAIT_OK` reason names what passes an owed dispatch (464 T66, FR-012: "save a stop the GM asked for or the soft
/// cap's set-down"): the GM, or the soft cap or its set-down.
/// PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop` - The coordinating session never ends a turn with work owed and nothing set to wake it
/// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running` - The coordinating session never ends a turn with work owed and nothing set to wake it
fn excuses(why: &str) -> bool {
    let low = why.to_lowercase();
    why.contains("GM")
        || [
            "soft cap",
            "soft-cap",
            "set-down",
            "set down",
            "setting down",
        ]
        .iter()
        .any(|w| low.contains(w))
}

/// The verdict of the lane rule on one stop of the session whose clone is `clone`, `/proc` at `proc`: held where the clone's lane holds
/// an open batch or a waiting hand-in (`shared::lane_wake::holds`) and no `make lane-wait` of the clone runs - its `make` (from its
/// start, while `l7r-gate.sh` may still build the binary) or `l7r-gate lane wait` itself, its working directory in the clone. Any
/// process of the clone counts, not only the session's own: one session a clone (the plan's Scale; several, feature 459).
#[cfg(test)]
pub(crate) fn judge_lane(input: &Value, clone: Option<&Path>, proc: &Path) -> Lane {
    let read = clone.map(|c| lane_wake::Reading::new(common_of(c)));
    judge_lane_in(input, clone, proc, read.as_ref())
}

// GUARD_EDIT_OK: feature 470 T141 - the lane rule asks the Stop's one reading of the lane (`read`, the clone's), parsed once a Stop
/// [`judge_lane`] asking `read`, the Stop's one reading of the clone's lane (470 T141), which the hold rule shares.
/// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running` - The coordinating session never ends a turn with work owed and nothing set to wake it
/// PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop` - The coordinating session never ends a turn with work owed and nothing set to wake it
/// PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop` - The coordinating session never ends a turn with work owed and nothing set to wake it
pub(super) fn judge_lane_in(
    input: &Value,
    clone: Option<&Path>,
    proc: &Path,
    read: Option<&lane_wake::Reading>,
) -> Lane {
    if !field(input, "agent_id").is_empty() {
        return Lane::Quiet;
    }
    let (Some(clone), Some(read)) = (clone, read) else {
        return Lane::Quiet;
    };
    // GUARD_EDIT_OK: feature 464 T66 - the owed dispatch read first: a lane-wait running does not pass it, the escape only on its ground
    let transcript = Path::new(field(input, "transcript_path"));
    // GUARD_EDIT_OK: feature 464 T85 - the dispatch also read from the clone's event logs, any session's or agent's
    let events = event_log_hooks::log_path(clone, "");
    let events = events.parent().unwrap_or(clone);
    // GUARD_EDIT_OK: feature 463 T021 - the common directory from the layout resolver: a tree of the new layout has a `.git` FILE
    let owed = lane_wake::owed::dispatch_owed_in(read).filter(|o| {
        // GUARD_EDIT_OK: 477 T323 - the transcript read back to the owed line's time, as the event logs are
        !lane_wake::owed::dispatched(transcript, &o.bundle, &o.since)
            && !lane_wake::owed::logged(events, &o.bundle, &o.since)
    });
    // GUARD_EDIT_OK: feature 464 T160 - the heartbeat: main unmoved past its ceiling while the lane has work, read once a stop
    // GUARD_EDIT_OK: feature 464 T168 - a held stall records its ceiling as shown, so the wait its block asks for stays quiet
    let stalled = |s: lane_wake::heartbeat::Stall| {
        // the block shows the line: that ceiling said, so the wait it asks for sleeps to the next (lane-45's f78); a log that cannot
        // be written costs only the wake the wait then gives
        let _ = s.record_shown_in(read, crate::shared::checks::now());
        Lane::Stalled {
            line: s.line(),
            clone: clone.to_path_buf(),
        }
    };
    let stall = || {
        lane_wake::heartbeat::stall_in(
            read,
            crate::shared::checks::now(),
            lane_wake::heartbeat::bound(),
        )
    };
    // GUARD_EDIT_OK: feature 470 T33 - a lane-wait the transcript says still runs counts: `/proc` read after it exited, its notice on its way
    // (477 T543: only while its output was written lately - a dead wait's record counts no more)
    let waiting = || waits(proc, clone) || launched::launched(transcript, clone, proc);
    // GUARD_EDIT_OK: feature 477 T494 - a running watchdog passes the Held hold as a lane-wait does, and the Stalled one where no runner lives
    // GUARD_EDIT_OK: feature 477 T548 - one wake-up a session: the watchdog steps the wait itself, so it passes the stall a runner alive or not
    // A RUNNING WATCHDOG (477 T494, T548): it steps `make lane-wait`'s own wait (the lane crate's `wake::step`) - the lane's owed
    // lines past the read mark taken, the heartbeat written each ceiling the stall lasts - so it passes the Held and Stalled holds
    // GUARD_EDIT_OK: feature 477 T560 - a watchdog this Stop's own entry is starting counts once its lock is taken (`starting.rs`)
    let seen = std::cell::OnceCell::new();
    let watched = || {
        *seen.get_or_init(|| {
            super::starting::watched(read.common(), clone, proc, super::starting::START_WAIT_S)
        })
    };
    let stall_watched = watched;
    if let Some(why) = reason(&LANE_ESCAPE, field(input, "last_assistant_message")) {
        return match owed {
            _ if !enough(&why) => Lane::NoReason,
            Some(o) if !excuses(&why) => Lane::Owed(o.line),
            // while the stall stands, a claim that the runners will wake the session is refused: no line of theirs has for an hour -
            // unless a lane-wait of the clone runs, which wakes it each ceiling (464 T170, lane-45's f80), or a watchdog that sees it
            None if !excuses(&why) && !waiting() && !stall_watched() => {
                stall().map_or(Lane::Escaped(why), stalled)
            }
            _ => Lane::Escaped(why),
        };
    }
    if let Some(o) = owed {
        return Lane::Owed(o.line);
    }
    // a lane-wait running passes the stall too: the wait writes its line each ceiling the stall lasts, and so wakes the session
    // (one match, r93: a `let ... else` after the checks above was a branch no input reaches)
    match (stall(), lane_wake::holds_in(read)) {
        // GUARD_EDIT_OK: feature 477 T385 - a quiet lane with open owed items and no wake source holds the Stop
        (None, None) => unwoken(read, clone, transcript, &waiting, &watched),
        _ if waiting() => Lane::Quiet,
        // GUARD_EDIT_OK: feature 477 T494 - a running watchdog a wake source for the stall it finds (no runner) and the lane's lines
        (Some(_), _) if stall_watched() => Lane::Quiet,
        (Some(s), _) => stalled(s),
        (None, Some(_)) if watched() => Lane::Quiet,
        (None, Some(why)) => Lane::Held {
            why,
            clone: clone.to_path_buf(),
        },
    }
}

// GUARD_EDIT_OK: feature 477 T385 - adding an operation: the owed list's open items need a wake source at the coordinator's Stop
// GUARD_EDIT_OK: feature 477 T399 - citations only (here, the module's and the lane rule's): the wake rules cite COORDINATOR_KEPT_AWAKE
/// PROCESS: `COORDINATOR_KEPT_AWAKE` - The coordinating session never ends a turn with work owed and nothing set to wake it
///
/// THE OWED LIST NEEDS A WAKE SOURCE (477 T385; `COORDINATOR_KEPT_AWAKE.unwoken_stop`): where the lane is otherwise quiet and the
/// owed list under `read`'s common directory holds an open item - due or not: one that waits on an event is the session's to act on when the event comes - the Stop is held
/// unless something runs to wake the session: a `make lane-wait` of `clone` (`waiting`: `/proc`, or the transcript's background
/// call with no notice yet), a `make watchdog` of the clone (477 T398: its lock held; it wakes the session when it finds it idle
/// over work), or an agent or background task of the session's own (`set_down_hooks::running_briefs`), whose notice
/// wakes it. The cheap reads first: the list (one file), then the wait, then the transcript's kept reading. A scheduled wakeup is not
/// read: `wakeup_hooks` refuses one outside a live `/loop`, and a cron is said by `LANE_WAIT_OK`. WHY: on 2026-12-11 the coordinator
/// ended its turn about 12:50Z with owed #234 waiting on 477 T384's line reaching develop, no builder and no wait running, and sat
/// idle about 15 hours until the GM asked (477 request.md).
/// PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop` - The coordinating session never ends a turn with work owed and nothing set to wake it
fn unwoken(
    read: &lane_wake::Reading,
    clone: &Path,
    transcript: &Path,
    waiting: &dyn Fn() -> bool,
    watched: &dyn Fn() -> bool,
) -> Lane {
    let ids = crate::shared::owed_due::open_ids(read.common());
    let own = || {
        let path = Some(transcript).filter(|t| !t.as_os_str().is_empty());
        path.is_some_and(|t| {
            crate::shared::guards::set_down_hooks::running_briefs(t).is_ok_and(|b| !b.is_empty())
        })
    };
    // GUARD_EDIT_OK: feature 477 T398 - a running make watchdog of the clone (its lock held) is a wake source
    // GUARD_EDIT_OK: feature 477 T560 - `watched` the lane rule's own reading, a starting watchdog counted (`starting.rs`)
    if ids.is_empty() || waiting() || watched() || own() {
        return Lane::Quiet;
    }
    Lane::Unwoken {
        ids,
        clone: clone.to_path_buf(),
    }
}

/// Whether a `make lane-wait`, or the `l7r-gate lane wait` it runs, works in `clone` (461 T47's and T12's matchers).
/// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running` - The coordinating session never ends a turn with work owed and nothing set to wake it
fn waits(proc: &Path, clone: &Path) -> bool {
    waiter(proc, clone).is_some()
}

// GUARD_EDIT_OK: feature 468 T216 - the running wait's pid, which a second start's refusal names
/// The lowest pid of a `make lane-wait`, or the `l7r-gate lane wait` it runs, working in `clone` (the make, which starts first).
pub(super) fn waiter(proc: &Path, clone: &Path) -> Option<u64> {
    process(proc, clone, &|argv| {
        pass::waits_on_lane(argv) || pass::lane_wait_make(argv)
    })
}

// GUARD_EDIT_OK: feature 477 T253 - the /proc reading shared by the lane-wait and the brief, each naming the argv it wants
/// The lowest pid in `proc` whose argv `is` takes and whose working directory lies in `clone`.
pub(super) fn process(proc: &Path, clone: &Path, is: &dyn Fn(&[String]) -> bool) -> Option<u64> {
    let all = std::fs::read_dir(proc).into_iter().flatten().flatten();
    all.filter_map(|d| {
        let pid = d.file_name().to_string_lossy().parse::<u64>().ok()?;
        Some((pid, d))
    })
    .filter(|(_, d)| {
        let bytes = std::fs::read(d.path().join("cmdline")).unwrap_or_default();
        let argv: Vec<String> = bytes
            .split(|c| *c == 0)
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect();
        is(&argv) && std::fs::read_link(d.path().join("cwd")).is_ok_and(|c| c.starts_with(clone))
    })
    .map(|(pid, _)| pid)
    .min()
}

/// The lane rule's block; none where the stop passes.
/// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running` - The coordinating session never ends a turn with work owed and nothing set to wake it
/// PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop` - The coordinating session never ends a turn with work owed and nothing set to wake it
/// PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop` - The coordinating session never ends a turn with work owed and nothing set to wake it
pub(crate) fn lane_refusal(lane: &Lane) -> Option<String> {
    match lane {
        Lane::Quiet | Lane::Escaped(_) => None,
        Lane::NoReason => Some(format!(
            "pool-idle: {LANE_TOKEN} with no reason. Start a line with: {LANE_TOKEN}: <why nothing need wake this session, two words or more>\n"
        )),
        Lane::Held { why, clone } => Some(format!(
            // GUARD_EDIT_OK: feature 477 T548 - one wake-up a session: the block names the watchdog, which steps the wait
            "pool-idle: {why} on the lane, and no watchdog of this clone runs, so nothing wakes this session when the lane owes it a line. Start it before this turn ends, with run_in_background: true:\n  make -C {} watchdog\nOr start a line of your final message with: {LANE_TOKEN}: <why not, two words or more>\n",
            clone.display()
        )),
        Lane::Owed(owed) => Some(format!(
            "pool-idle: a tier review dispatch is owed on the lane, and this session has not made it - the batch's critical path waits on it (464 T66):\n  {owed}\nDispatch it before this turn ends. {LANE_TOKEN} passes it only with a reason naming a stop the GM asked for or the soft cap's set-down.\n"
        )),
        // GUARD_EDIT_OK: feature 464 T160 - the stall's block: its line, the wait that wakes the session each ceiling, the escape's one ground
        Lane::Stalled { line, clone } => Some(format!(
            // GUARD_EDIT_OK: feature 477 T548 - the stall's block names the watchdog, which writes the heartbeat each ceiling
            "pool-idle: the lane has stalled, and no runner's line has said so (464 T160):\n  {line}\nAct on what it waits on, and start the watchdog, which wakes this session each hour the stall lasts, with run_in_background: true:\n  make -C {} watchdog\n{LANE_TOKEN} passes it only with a reason naming a stop the GM asked for or the soft cap's set-down.\n",
            clone.display()
        )),
        // GUARD_EDIT_OK: feature 477 T385 - the owed list's block: the open ids, the wait that wakes the session, the escape (message-check's cuts)
        Lane::Unwoken { ids, clone } => {
            let ids: Vec<String> = ids.iter().map(|i| format!("#{i}")).collect();
            Some(format!(
                // GUARD_EDIT_OK: feature 477 T398 - the block names the watchdog as the other wake source to start
                // GUARD_EDIT_OK: feature 477 T488 - the watchdog named first, the session's standing wake source; the wait second
                // GUARD_EDIT_OK: feature 477 T548 - the watchdog named alone: it steps the wait, a lane-wait beside it a second wake
                "pool-idle: the owed list holds open item(s) {} (make owed names them), and nothing will wake this session (no watchdog, agent or background task). Start the watchdog now, which wakes it when it sits idle over work, with run_in_background: true:\n  make -C {} watchdog\nOr start a line of your final message with: {LANE_TOKEN}: <why nothing need wake this session, two words or more>\n",
                ids.join(", "),
                clone.display()
            ))
        }
    }
}
