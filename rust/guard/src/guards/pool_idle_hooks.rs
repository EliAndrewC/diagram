// PROCESS: `COORDINATOR_KEPT_AWAKE`
// PROCESS: `LANE_HOLD_RELEASED`
// PROCESS: `POOL_TREES_KEPT_BUSY.wake_elsewhere`
//
// `pool-idle-hooks` (feature 451 T313): the coordinating session's `Stop`, held where the lane or its hold needs the session's act,
// and the `PreToolUse` refusals of a second wait, tier cycle or spec cycle. The name is the first rule's, which is gone.
//
// THE POOL RULE'S DEMAND IS RETIRED (477 T633; the GM 2026-12-16, 477's request, "the per-turn scheduler demand"): from 451 T313
// to 477 T633 a Stop over a free pool tree and the scheduling policy's pick was held, naming the pick's `make builder-brief`, and
// passed by a `SCHED_OK: <pick> <why>` or `POOL_IDLE_OK: <why>` line of the final message. Each such Stop was a turn of the
// session's whole context. WHY RETIRED: over 2026-12-10 to 12-17 it held 66 Stops, 45 of them after the lane's runner took the run
// list (`run-dispatch` = `runner`, 2026-12-13T03:48Z); of those 45, 32 were answered by a `SCHED_OK` or a recorded wait restating
// what the runner or the handout already knew (the runner briefs it, memory or the count refuses it, the soft cap, a refused
// base), 8 by a brief the runner had made, was about to make or had been refused (its refusal waking the session itself), 2 by
// nothing, and 3 by the lane repairs the session briefed at 13:58-14:01Z on 12-13 - before the runner briefed repairs, from
// 17:21Z that day; none since (`docs/process/POOL_TREES_KEPT_BUSY/measurements/`). What a Stop alone covered is the watchdog's:
// its `pick` wake (`l7r-lane`'s `watchdog::find`, the same walk) names a free tree's pick to a session idle a minute, and a pick
// the session sets aside is recorded by `make pool-hold` or the queue line's `waits=`.
//
// IT DOES NOT FIRE: in a builder or any subagent (a payload with an `agent_id` passes); in a session the lane's runner started
// (468 T78: its environment marker, `shared::lane_wake::agent`); in a session whose tree has no clone.
// GUARD_EDIT_OK: feature 477 T633 - the module's doc: the pool rule's Stop demand retired, its count and where it moved
//
// THE POOL'S PAUSE (468 T140; `shared::pool_hold::paused`): while `make pool-pause REASON=` stands the coordinator's Stop is not held
// by the hold rule, the pass recorded (`pool-paused`); the lane rule, every wake layer, still holds it (477 T400). WHY: from
// 15:40Z on 2026-12-03, the run stopped, each newly filed task held a Stop once, ~10 forced turns of the coordinator's whole context.
// The coordinator's Stop is still noted for `make coordinator-handover` under it (`handover`; its hold retired by 477 T269).
// GUARD_EDIT_OK: feature 477 T633 - the module's doc: the pause silences the hold rule, the pool rule gone
// GUARD_EDIT_OK: feature 477 T401 - the module's doc: a soft cap's pause lifted at the Stop once its cap passes its usage
// A soft cap's pause (`make pool-pause SOFT_CAP=1`) whose account's cap is raised above the figure it was made at stands no more,
// and the Stop takes it out of the file, said once (`paused`, 477 T401); the GM's own pause never lifts itself.
//
// THE LANE'S HOLD (461 T152; `shared::lane_hold`): where hand-ins wait under a `make lane-hold` older than `LANE_HOLD_STALE_S` (30
// minutes, a GUESS knob) the coordinator's Stop is HELD with `make lane-release`, so a hold placed for a hand landing is not
// forgotten once the landing ends; a line that starts `LANE_HOLD_OK: <reason>` escapes, recorded. A hold with nothing waiting
// under it holds no Stop however old: it delays no one's work. A PASSING Stop says nothing of a hold - a Stop hook's plain output
// is not read by the model, so the standing hold is named at every PROMPT instead (`clone-sync-hooks`, the lane's lines there) -
// and where another rule of this guard holds the Stop, its block ends with the hold's ONE line (`lane_hold::Standing::line`: its
// age, holder and reason, the hand-ins waiting under it and the release command).
//
// AN OWED REVIEW DISPATCH (464 T66; FR-012 as amended 2026-11-29): while the lane's open batch awaits a tier review or a fix-up
// check whose reply is not recorded and neither this session's transcript nor the clone's event logs (464 T85) hold a dispatch of
// its bundle (`shared::lane_wake::owed`), the Stop is held naming the `owed` line - a `make lane-wait` running or not, since that line was already shown and wakes nothing
// again - and `LANE_WAIT_OK` passes it only with a reason naming a stop the GM asked for or the soft cap's set-down, recorded.
//
// THE HEARTBEAT (464 T160, T158's part 3; 477 T744): while the lane's work has waited `LANE_HEARTBEAT_S` (an hour, a GUESS knob) to
// reach `develop` - `staging` ahead of it, a batch open, a hand-in `develop` lacks (`shared::lane_wake::heartbeat`; `origin/main`
// unmoved behind `develop` holds nothing, a report line of `make lane`) - the Stop is held naming
// what the lane waits on, unless a `make watchdog` (477 T548: it steps the wait) or a `make lane-wait` of the clone runs (it
// writes the stall's line each ceiling, and so wakes the session); `LANE_WAIT_OK` passes it only on the GM's stop or the soft cap's set-down, never on a claim that the runners will wake
// the session - lane-43 held the lane 12 h with no runner's line said.
//
// THE OWED LIST NEEDS A WAKE SOURCE (477 T385; `unwoken`): where the lane is otherwise quiet and the owed list holds an open item,
// the Stop is held naming `make watchdog` alone (477 T398; first by 477 T488, alone by 477 T548), unless a wait or watchdog of the clone, or an agent or
// background task of the session, runs to wake it; `LANE_WAIT_OK: <reason>` passes it, under the pool's pause too (477 T400). WHY:
// the coordinator idle about 15 hours from 2026-12-11 ~12:50Z over owed #234 with nothing running to wake it; all 78 coordinator
// Stops after it landed passed under a pause.
// GUARD_EDIT_OK: feature 477 T385 - the module's doc names the owed list's wake source

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use crate::protocol::timing::part; // GUARD_EDIT_OK: 477 T627 - the Stop's parts timed
use crate::protocol::{Answer, Event, Guard};
use crate::shared::escape::enough;
use crate::shared::lane_hold;
use crate::shared::lane_wake;
use crate::shared::layout;
use crate::shared::log::fire;
use crate::shared::session::Session;
use crate::shared::state::field;

// The guard.
pub const GUARD: Guard = Guard {
    name: "pool-idle-hooks",
    // GUARD_EDIT_OK: feature 468 T216 - PreToolUse: a second make lane-wait of the clone refused while one runs
    // GUARD_EDIT_OK: feature 477 T269 - SessionStart dropped with the /clear hand-off it served
    events: &["Stop", "PreToolUse"],
    matcher: "*",
    decide,
};

// GUARD_EDIT_OK: feature 451 T313 - adding a guard, the pool-idle Stop check: its pattern's builder on one line, as builder_brief_hooks' is
fn re(pattern: &str) -> Regex {
    crate::shared::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// GUARD_EDIT_OK: feature 463 T021 - the clone's git common directory asked of the layout resolver, never `.git` joined onto it
// The git common directory of the session's clone or coordinator's tree, from the layout resolver (463 T021): `<clone>/.git` today,
// the checkout's `.git` in the develop branch layout, whose trees' `.git` is a file; `<clone>/.git` where no repository holds it.
fn common_of(clone: &Path) -> PathBuf {
    layout::common_dir(clone).unwrap_or_else(|| clone.join(".git"))
}

// The work tree the directory `cwd` stands in (the nearest ancestor holding a `.git`), or None for an empty `cwd` or none above it.
// GUARD_EDIT_OK: feature 470 T88 - the handover rule's reading of the session's own tree
fn own_tree(cwd: &str) -> Option<PathBuf> {
    Path::new(cwd)
        .ancestors()
        .filter(|_| !cwd.is_empty())
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// GUARD_EDIT_OK: feature 461 T152 - adding an operation, the lane's hold: the Stop held once hand-ins wait under an old one, its line ending any block
// The hold rule's escape, which starts its line as [`ESCAPE`] does.
static HOLD_ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*LANE_HOLD_OK[ \t]*[=:][ \t]*(.*)$"));

const HOLD_TOKEN: &str = "LANE_HOLD_OK";

// What the hold rule (461 T152) says of one stop.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Hold {
    // No hold stands (or the stop is a subagent's, or of no clone): nothing said.
    Quiet,
    // A hold stands and this rule passes the stop: its one line, said only as the last line of another rule's block.
    Named(String),
    // A stale hold's escape with its reason: this rule passes the stop, recorded; its line as [`Hold::Named`]'s.
    Escaped {
        why: String,
        line: String,
    },
    // The escape with no reason: held.
    NoReason,
    // Held: hand-ins wait under a hold past the bound - what it is, how many wait, and the clone whose `make lane-release` lifts it.
    Held {
        said: String,
        waiting: usize,
        clone: PathBuf,
    },
}

// The bound a hold with hand-ins waiting may reach before the stop is held: `LANE_HOLD_STALE_S`, else [`lane_hold::STALE_S`] (a
// GUESS knob); a value that is no number is the default's.
fn stale_s() -> f64 {
    crate::shared::env::opt("LANE_HOLD_STALE_S")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(lane_hold::STALE_S)
}

// The verdict of the hold rule on one stop of the session whose clone is `clone`, at `now` (seconds since the epoch), the bound
// `bound` seconds: a standing hold (`shared::lane_hold::standing`, one read of a missing file where none stands) carries its one
// line for another rule's block, and where hand-ins wait under one past the bound the stop is held with the release command.
#[cfg(test)]
pub(crate) fn judge_hold(input: &Value, clone: Option<&Path>, now: f64, bound: f64) -> Hold {
    let read = clone.map(|c| lane_wake::Reading::new(common_of(c)));
    judge_hold_in(input, clone, now, bound, read.as_ref())
}

// GUARD_EDIT_OK: feature 470 T141 - the hold rule asks the Stop's one reading of the lane, the lane rule's
// [`judge_hold`] asking `read`, the Stop's one reading of the clone's lane (470 T141), the lane rule's.
fn judge_hold_in(
    input: &Value,
    clone: Option<&Path>,
    now: f64,
    bound: f64,
    read: Option<&lane_wake::Reading>,
) -> Hold {
    if !field(input, "agent_id").is_empty() {
        return Hold::Quiet;
    }
    let (Some(clone), Some(read)) = (clone, read) else {
        return Hold::Quiet;
    };
    let Some(s) = lane_hold::standing_in(read, now) else {
        return Hold::Quiet;
    };
    let line = format!("pool-idle: {}", s.line(clone));
    if !s.stale(bound) {
        return Hold::Named(line);
    }
    match reason(&HOLD_ESCAPE, field(input, "last_assistant_message")) {
        Some(why) if enough(&why) => Hold::Escaped { why, line },
        Some(_) => Hold::NoReason,
        None => Hold::Held {
            said: s.said,
            waiting: s.waiting,
            clone: clone.to_path_buf(),
        },
    }
}

// The hold rule's block; none where the stop passes.
pub(crate) fn hold_refusal(hold: &Hold) -> Option<String> {
    match hold {
        Hold::Quiet | Hold::Named(_) | Hold::Escaped { .. } => None,
        Hold::NoReason => Some(format!(
            "pool-idle: {HOLD_TOKEN} with no reason. Start a line with: {HOLD_TOKEN}: <why the lane stays held, two words or more>\n"
        )),
        Hold::Held { said, waiting, clone } => Some(format!(
            "pool-idle: the lane is HELD ({said}) and {waiting} hand-in(s) wait under it. Release it before this turn ends (it starts the runner):\n  make -C {} lane-release\nOr start a line of your final message with: {HOLD_TOKEN}: <why the lane stays held, two words or more>\n",
            clone.display()
        )),
    }
}

// The reason after an escape token that starts a line of `message`, quotes trimmed; none where no line starts with it.
fn reason(escape: &Regex, message: &str) -> Option<String> {
    let m = escape.captures(message).ok().flatten()?;
    let why = m.get(1).map_or("", |g| g.as_str()).trim();
    Some(why.trim_matches(['"', '\'']).to_owned())
}

// The coordinator's Stop noted for `make coordinator-handover` (470 T59; its hold retired by 477 T269). (Out of `decide`, which
// outgrew clippy's line bar: lane-161's fix-up r210.)
fn handover_stop(event: &Event, root: Option<&Path>, clone: Option<&Path>) {
    let now = crate::shared::checks::now();
    // GUARD_EDIT_OK: feature 470 T88 - the session's own tree, the work tree its `cwd` stands in (a suite's: its named clone): in the
    // new layout `clone_dir` answers the coordinator's tree from every tree, so it cannot tell the coordinator from another session
    let here = root
        .map(Path::to_path_buf)
        .or(own_tree(field(&event.input, "cwd")));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds, whole and after 1970"
    )]
    note_stop(
        &event.input,
        clone.map(common_of).as_deref(),
        here.as_deref(),
        now as u64,
    );
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    // GUARD_EDIT_OK: feature 468 T78 - a session the lane's runner started (its environment marker) is no coordinator, as a
    // subagent is not: its Stop held over the lane or the heartbeat would hold the runner's own dispatch
    // PROCESS: `COORDINATOR_KEPT_AWAKE.coordinator_alone`
    if lane_wake::agent::started() {
        return Vec::new();
    }
    // a suite names its clone; a session's is the one it resolves to
    let root = crate::shared::env::opt("POOL_IDLE_ROOT").map(std::path::PathBuf::from);
    // (said eagerly: the suites always name their clone, so a closure here is a line no test reaches)
    let clone = root.as_deref().or(session.clone_dir());
    // GUARD_EDIT_OK: feature 468 T216 - a second make lane-wait of the clone refused while one runs
    // GUARD_EDIT_OK: feature 477 T401 - lane-433 fix-up r472: the PreToolUse rules in `pre_tool`, `decide` under clippy's line bar
    if event.name == "PreToolUse" {
        return pre_tool(event, session, clone);
    }
    // GUARD_EDIT_OK: feature 477 T401 - the pause read in its own module, a soft cap's lifted there once its cap passes its usage
    // GUARD_EDIT_OK: 477 T627 - the Stop's reads timed as parts, each a row of stop-timing.tsv beside the guard's (`timing::part`)
    let (paused, lifted) = part("paused", || paused::read(event, session, clone));
    // GUARD_EDIT_OK: feature 477 T400 - the pause silences the hold rule alone (quiet with no clone); the lane rule reads it
    // GUARD_EDIT_OK: feature 477 T633 - the pool rule's Stop demand retired: no queue, walk or SCHED_OK read at the Stop
    // PROCESS: `COORDINATOR_KEPT_AWAKE.pause_holds_wake`
    // PROCESS: `POOL_TREES_KEPT_BUSY.pause_silences`
    let ruled = clone.filter(|_| paused.is_none());
    // GUARD_EDIT_OK: feature 470 T143 - one reading of the clone's lane and pool logs for every rule of the Stop
    let read = part("reading", || {
        clone.map(|c| lane_wake::Reading::new(common_of(c)))
    });
    let log = |kind: &str, detail: &str, rule: &str| {
        fire("pool-idle", kind, detail, rule, &event.input, session);
    };
    // the lane rule (461 T21, D9): a suite names its `/proc`
    let proc = crate::shared::env::opt("POOL_IDLE_PROC").unwrap_or_else(|| "/proc".to_owned());
    // GUARD_EDIT_OK: feature 470 T141 - the lane and hold rules share one reading of the clone's lane, its logs parsed once a Stop
    // PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
    // PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop`
    // PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop`
    let lane = part("lane", || {
        judge_lane_in(&event.input, clone, Path::new(&proc), read.as_ref())
    });
    match &lane {
        Lane::Quiet => {}
        Lane::Escaped(why) => log("escaped", why, LANE_TOKEN),
        Lane::NoReason => log(
            "blocked",
            "LANE_WAIT_OK with no reason",
            "LANE_WAIT_OK-no-reason",
        ),
        Lane::Held { why, .. } => log("blocked", why, "lane-unwatched"),
        Lane::Owed(owed) => log("blocked", owed, "lane-dispatch-owed"),
        Lane::Stalled { line, .. } => log("blocked", line, "lane-stalled"),
        // GUARD_EDIT_OK: feature 477 T385 - open owed items with no wake source recorded as held
        Lane::Unwoken { ids, .. } => log("blocked", &format!("{ids:?}"), "owed-unwoken"),
    }
    // GUARD_EDIT_OK: feature 461 T152 - the hold rule: the stop held once hand-ins wait under an old hold, a standing one's line ending another rule's block
    let now = crate::shared::checks::now();
    let hold_said = part("hold", || {
        judge_hold_in(&event.input, ruled, now, stale_s(), read.as_ref())
    });
    let named = match &hold_said {
        Hold::Quiet | Hold::NoReason | Hold::Held { .. } => None,
        Hold::Named(one) | Hold::Escaped { line: one, .. } => Some(one),
    };
    // GUARD_EDIT_OK: feature 468 T230 - fix-up r264: the hold rule's record in `hold_logged`, `decide` under clippy's line bar
    hold_logged(&hold_said, &log);
    part("handover", || handover_stop(event, root.as_deref(), clone));
    // ONE block for every rule: each refused stop is a wake of the coordinator's whole context (540k-966k tokens, D9)
    let mut block: String = [lane_refusal(&lane), hold_refusal(&hold_said)]
        .into_iter()
        .flatten()
        .collect();
    // the hold's one line ends the block where another rule holds the stop; a passing stop says nothing of it (a Stop's plain
    // output is not read by the model: the prompt names a standing hold, `clone-sync-hooks`)
    if let Some(one) = named.filter(|_| !block.is_empty()) {
        let _ = writeln!(block, "{one}");
    }
    // GUARD_EDIT_OK: feature 477 T401 - a soft cap's pause lifted this Stop ends its block, else is printed
    let lifted = lifted.filter(|one| block.is_empty() || writeln!(block, "{one}").is_err());
    // GUARD_EDIT_OK: feature 477 T257 - the Stop's reading left to the process's exit, its decisions unchanged
    // THE READING IS NOT FREED (477 T257): freeing the two logs' parsed values was 113M of a 2.42G-instruction Stop (callgrind,
    // 2026-12-09), and the hook's process ends with its answer; it holds no file or lock, so leaving it to the exit loses nothing.
    std::mem::forget(read);
    (!block.is_empty())
        .then_some(Answer::StopBlock(block))
        .into_iter()
        .chain(lifted.map(Answer::Print))
        .collect()
}

// GUARD_EDIT_OK: feature 477 T401 - lane-433 fix-up r472: moved out of `decide`, past clippy's line bar
// The `PreToolUse` rules of [`decide`]: a second make lane-wait, a tier-cycle over the runner's, a second spec-cycle.
fn pre_tool(event: &Event, session: &Session, clone: Option<&Path>) -> Vec<Answer> {
    // GUARD_EDIT_OK: feature 477 T216 - a session's tier-cycle over the runner's running or recorded one refused
    let mut answers = again::decide(event, session, clone);
    answers.extend(twice::decide(event, session, clone));
    // GUARD_EDIT_OK: feature 477 T295 - a session's second spec-cycle on a feature refused while one runs
    answers.extend(amending::decide(event, session));
    answers
}

// GUARD_EDIT_OK: feature 468 T230 - fix-up r264 (lane-220): the hold rule's record moved out of `decide`, past clippy's line bar
// The hold rule's answer on the guard log (`log`, [`decide`]'s): an escape, a missing reason or a stale hold's block; a quiet or
// named hold records nothing.
fn hold_logged(said: &Hold, log: &dyn Fn(&str, &str, &str)) {
    match said {
        Hold::Quiet | Hold::Named(_) => {}
        Hold::Escaped { why, .. } => log("escaped", why, HOLD_TOKEN),
        Hold::NoReason => log(
            "blocked",
            "LANE_HOLD_OK with no reason",
            "LANE_HOLD_OK-no-reason",
        ),
        Hold::Held { said, .. } => log("blocked", said, "lane-held-stale"),
    }
}

// GUARD_EDIT_OK: feature 468 T216 - a second lane-wait's refusal, its own module
mod again;

// GUARD_EDIT_OK: feature 470 T33 - the transcript's reading of a background lane-wait, its own module
mod launched;
// GUARD_EDIT_OK: feature 477 T216 - adding an operation, a second tier-cycle of a batch refused
mod twice;
// GUARD_EDIT_OK: feature 477 T295 - adding an operation, a second spec-cycle on a feature refused
mod amending;

// GUARD_EDIT_OK: feature 477 T398 - the lane rule, its own module, moved whole past the 1,000-line bar
mod lane;
#[cfg(test)]
pub(crate) use lane::judge_lane;
use lane::{judge_lane_in, process, waiter, LANE_TOKEN};
pub(crate) use lane::{lane_refusal, Lane};

// GUARD_EDIT_OK: feature 470 T59 - the handover rule, its own module
mod handover;
use handover::note_stop;
// GUARD_EDIT_OK: feature 477 T401 - the pause's reading, its own module, the soft cap's lift beside it
mod paused;
// GUARD_EDIT_OK: feature 477 T488 - adding an operation: the coordinator's watchdog started at session start, its own module
pub(crate) mod autostart;
// GUARD_EDIT_OK: feature 477 T560 - adding an operation: a watchdog the Stop is starting waited for, its own module
mod starting;

#[cfg(test)]
mod tests;
