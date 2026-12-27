// PROCESS: `COORDINATOR_KEPT_AWAKE`
// PROCESS: `LANE_HOLD_RELEASED`
// PROCESS: `POOL_TREES_KEPT_BUSY.wake_elsewhere`
//
// `pool-idle-hooks`: the coordinating session's `Stop`, held where the lane or its hold needs the session's act, and the `PreToolUse`
// refusals of a second wait, watchdog, tier cycle or spec cycle. A free pool tree holds no Stop, whatever the guard's name says: the
// watchdog's `pick` wake (`rust/gate/crates/lane_watch/src/watchdog/find.rs`) names its task to a session that has gone idle.
//
// IT DOES NOT FIRE: in a builder or any subagent (a payload with an `agent_id` passes); in a session the lane's runner started or a
// child session (`l7r_lane::lane_wake::agent`); in a session with no clone, but for the refusal of a second spec cycle ([`amending`]),
// which reads the session's transcript alone. Two refusals are asked of a subagent's call too, a second lane-wait's or watchdog's
// ([`again`]) and a second tier cycle's ([`twice`]), since whoever makes it doubles the work.
//
// THE POOL'S PAUSE (`l7r_lane::pool_hold::paused`): while `make pool-pause REASON=` stands, the lane hold's bound for waiting hand-ins
// (`LANE_HOLD_STALE_S`, below) is not read, and the pause is recorded (`pool-paused`). The hold's bound on age
// (`DELIBERATE_STOP_REMIND_S`) still holds the coordinator's Stop, paused or not (`LANE_HOLD_RELEASED.standing_bound`), and under a
// pause the GM made so does the lane rule, every part of it: such a pause stops handouts, not the lane.
//
// A soft cap's pause (`make pool-pause SOFT_CAP=1`) whose account's cap is raised above the figure it was made at stands no more,
// and the Stop takes it out of the file, said once ([`paused`]); a pause the GM made never lifts itself. While a soft cap's pause
// stands the lane rule is not asked: the session has been told to wind down, and a block at every Stop would spend what the cap
// saves.
//
// THE LANE'S HOLD, A DELIBERATE STOP (`l7r_lane::lane_hold`, [`deliberate`]): a standing `make lane-hold` is a stop someone chose, and it
// stops every runner, so while it stands the lane rule's stall holds are not asked (`Lane::Stalled`, `Lane::Held`) and a passing Stop
// prints the hold's one line, once a day where the hold is the GM's own. An owed dispatch, or an owed list with nothing to wake the session, still blocks the Stop, since the lane's
// hold stopped neither. Where hand-ins wait under it past `LANE_HOLD_STALE_S` (30 minutes, a GUESS knob), or it has stood
// `DELIBERATE_STOP_REMIND_S` (two hours, a GUESS knob), the Stop is held ONCE a hold with a reminder naming it and `make lane-release`,
// so a hold placed for a hand landing is not forgotten once the landing ends; no escape is asked. The reminder is for the session
// standing in the coordinator's tree alone ([`deliberate::coordinators`]): another session's Stop is not held by it and does not use it
// up. The standing hold is also named at the PROMPT, once (`clone-sync-hooks`).
//
// AN OWED REVIEW DISPATCH: while the lane's open batch awaits a tier review or a fix-up check whose reply is not recorded and neither
// this session's transcript nor the clone's event logs hold a dispatch of its bundle (`l7r_lane::lane_wake::owed`), the Stop is held
// naming the `owed` line. A `make lane-wait` running does not pass it, since that line was already shown and wakes nothing again, and
// `LANE_WAIT_OK` passes it only with a reason naming a stop the GM asked for or the soft cap's set-down, recorded.
//
// THE HEARTBEAT: while the lane's work has waited `LANE_HEARTBEAT_S` (an hour, a GUESS knob) to reach `develop` - `staging` ahead of it,
// a batch open, a hand-in `develop` lacks (`l7r_lane::lane_wake::heartbeat`) - the Stop is held naming what the lane waits on, unless a
// `make watchdog` or a `make lane-wait` of the clone runs (either writes the stall's line again each time `LANE_HEARTBEAT_S` passes, and
// so wakes the session). `LANE_WAIT_OK` passes it only on the GM's stop or the soft cap's set-down, never on a claim that the runners
// will wake the session: a lane can stand still for hours with no runner writing a line.
//
// THE OWED LIST NEEDS A WAKE SOURCE ([`lane`]'s `unwoken`): where the lane is otherwise quiet and the owed list holds an open item, the
// Stop is held naming `make watchdog`, unless a wait or watchdog of the clone, or an agent or background task of the session, runs to
// wake it; else the session would sit idle over the item until someone wrote to it. `LANE_WAIT_OK: <reason>` passes it. It holds under a
// pause the GM made and under a lane hold too.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use fancy_regex::Regex;

use l7r_base::state::field;
use l7r_hooks::protocol::timing::part;
use l7r_hooks::protocol::{Answer, Event, Guard, OnPass};
use l7r_lane::lane_hold;
use l7r_lane::lane_wake;
use l7r_lane_facts::agent;
use l7r_os::log::fire;
use l7r_os::session::Session;
use l7r_text::layout;

// The guard.
pub const GUARD: Guard = Guard {
    name: "pool-idle-hooks",
    events: &["Stop", "PreToolUse"],
    matcher: "*",
    decide,
};

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The git common directory of the session's clone or coordinator's tree, asked of the layout resolver, since in the develop branch
// layout a tree's `.git` is a file and the directory is the checkout's. Only where no repository holds the clone is it `<clone>/.git`.
fn common_of(clone: &Path) -> PathBuf {
    layout::common_dir(clone).unwrap_or_else(|| clone.join(".git"))
}

// The work tree the directory `cwd` stands in (the nearest ancestor holding a `.git`), or None for an empty `cwd` or none above it.
fn own_tree(cwd: &str) -> Option<PathBuf> {
    Path::new(cwd)
        .ancestors()
        .filter(|_| !cwd.is_empty())
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// The bound a hold with hand-ins waiting may reach before the stop is held: `LANE_HOLD_STALE_S`, else [`lane_hold::STALE_S`] (a
// GUESS knob); a value that is no number is the default's.
// PROCESS: `LANE_HOLD_RELEASED.stale_bound`
fn stale_s() -> f64 {
    l7r_text::env::opt("LANE_HOLD_STALE_S")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(lane_hold::STALE_S)
}

// The reason after an escape token that starts a line of `message`, quotes trimmed; none where no line starts with it.
fn reason(escape: &Regex, message: &str) -> Option<String> {
    let m = escape.captures(message).ok().flatten()?;
    let why = m.get(1).map_or("", |g| g.as_str()).trim();
    Some(why.trim_matches(['"', '\'']).to_owned())
}

// PROCESS: `COORDINATOR_HANDOVER_NOTE.stop_noted`
// The coordinator's Stop noted for `make coordinator-handover`; `here` is the session's own tree ([`decide`]'s reading).
fn handover_stop(event: &Event, here: Option<&Path>, clone: Option<&Path>) {
    let now = l7r_os::iso::now();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds, whole and after 1970"
    )]
    note_stop(
        &event.input,
        clone.map(common_of).as_deref(),
        here,
        now as u64,
    );
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    // a session the lane's runner started, or a child session, is no coordinator, as a subagent is not: its Stop held over the lane or
    // the heartbeat would hold the runner's own dispatch
    // PROCESS: `COORDINATOR_KEPT_AWAKE.coordinator_alone`
    if agent::headless_here() {
        return Vec::new();
    }
    // a suite names its clone; a session's is the one it resolves to
    let root = l7r_text::env::opt("POOL_IDLE_ROOT").map(std::path::PathBuf::from);
    // (said eagerly: the suites always name their clone, so a closure here is a line no test reaches)
    let clone = root.as_deref().or(session.clone_dir());
    if event.name == "PreToolUse" {
        return pre_tool(event, session, clone);
    }
    let (paused, lifted) = part("paused", || paused::read(event, session, clone));
    // a pause silences the hold's stale bound; a soft cap's pause silences the lane rule too, below
    // PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
    // PROCESS: `LANE_HOLD_RELEASED.stale_bound`
    let ruled = clone.filter(|_| paused.is_none());
    // one reading of the clone's lane and pool logs for every rule of the Stop, so each log is parsed once
    let read = part("reading", || {
        clone.map(|c| lane_wake::Reading::new(common_of(c)))
    });
    let log = |kind: &str, detail: &str, rule: &str| {
        fire("pool-idle", kind, detail, rule, &event.input, session);
    };
    // a suite names its `/proc`
    let proc = l7r_text::env::opt("POOL_IDLE_PROC").unwrap_or_else(|| "/proc".to_owned());
    // PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
    // PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop`
    // PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop`
    // PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
    let now = l7r_os::iso::now();
    let held = part("hold", || {
        deliberate::read(&event.input, clone, read.as_ref(), now)
    });
    // a soft cap's pause ends the turn quietly: the lane rule is not asked while it stands
    // PROCESS: `COORDINATOR_KEPT_AWAKE.pause_holds_wake`
    let capped = paused.as_ref().is_some_and(|z| z.soft_cap.is_some());
    let lane = if capped {
        Lane::Quiet
    } else {
        part("lane", || {
            judge_lane_in(
                &event.input,
                clone,
                Path::new(&proc),
                read.as_ref(),
                held.is_some(),
            )
        })
    };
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
        Lane::Unwoken { ids, .. } => log("blocked", &format!("{ids:?}"), "owed-unwoken"),
    }
    // The session's own tree, the work tree its `cwd` stands in (a suite's: its named clone). In the develop branch layout `clone_dir`
    // answers the coordinator's tree from every tree, so it cannot tell the coordinator from another session.
    let here = root.clone().or(own_tree(field(&event.input, "cwd")));
    part("handover", || handover_stop(event, here.as_deref(), clone));
    // the reminder's stale bound is not read under a pause, which silences it
    // PROCESS: `LANE_HOLD_RELEASED.reminded_once`
    let reminder = held
        .as_ref()
        .zip(clone)
        .zip(read.as_ref())
        .and_then(|((s, c), r)| {
            deliberate::remind(c, r.common(), here.as_deref(), s, ruled.map(|_| stale_s()))
        });
    if let Some(r) = &reminder {
        log("blocked", r, "lane-held-remind");
    }
    // one block for every rule: each refused stop is a wake of the coordinator's whole context
    let mut block: String = [lane_refusal(&lane), reminder]
        .into_iter()
        .flatten()
        .collect();
    // the line saying that this Stop lifted a soft cap's pause goes last in the block, or is printed where nothing blocks
    let lifted = lifted.filter(|one| block.is_empty() || writeln!(block, "{one}").is_err());
    // a passing Stop under a hold prints its one line; the GM's own hold is said to the coordinator alone, once a day
    let said = held
        .zip(clone)
        .zip(read.as_ref())
        .filter(|_| block.is_empty())
        .and_then(|((s, c), r)| deliberate::passing(c, r.common(), here.as_deref(), &s));
    let (said, record) = said.unzip();
    let said = said.map(|line| format!("pool-idle: {line}"));
    // the day's saying is recorded once the Stop passes: another guard's refusal drops the line
    let record = record.flatten().map(|with| {
        Answer::OnPass(OnPass {
            apply: l7r_lane::deliberate::said,
            with,
        })
    });
    // THE READING IS NOT FREED: freeing the two logs' parsed values was a measurable share of the whole Stop's work, and the hook's
    // process ends with its answer; it holds no file or lock, so leaving it to the exit loses nothing.
    std::mem::forget(read);
    (!block.is_empty())
        .then_some(Answer::StopBlock(block))
        .into_iter()
        .chain(said.into_iter().chain(lifted).map(Answer::Print))
        .chain(record)
        .collect()
}

// The `PreToolUse` rules of [`decide`]: a second make lane-wait or watchdog, a tier-cycle over the runner's, a second spec-cycle.
// PROCESS: `ONE_AGENT_PER_JOB.one_tier_cycle_a_batch`
// PROCESS: `ONE_AGENT_PER_JOB.one_drafter_a_feature`
fn pre_tool(event: &Event, session: &Session, clone: Option<&Path>) -> Vec<Answer> {
    let mut answers = again::decide(event, session, clone);
    answers.extend(twice::decide(event, session, clone));
    answers.extend(amending::decide(event, session));
    answers
}

mod again;

mod launched;
mod twice;

mod amending;

mod lane;
#[cfg(test)]
pub(crate) use lane::judge_lane;
use lane::{judge_lane_in, process, waiter, LANE_TOKEN};
pub(crate) use lane::{lane_refusal, Lane};

mod handover;
use handover::note_stop;

mod paused;

mod deliberate;

pub mod autostart;
mod starting;
pub mod watchdog_guard;

#[cfg(test)]
mod tests;
