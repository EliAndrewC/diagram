// The quiet wait. Where the clone's `run-dispatch` knob is `runner` ([`on`]), the runner that starts the builders briefs the run
// list's tasks, or the ranking's where no list stands, dispatches the fix-ups and repairs and says a list's end itself
// (`crate::dispatch::run`). Reports of that work
// would only cost the session turns, so `make lane-wait` then ends only for these:
//
// - What is owed the session: every `owed` line but a stall that something alive works on and a line of a repair that a builder
//   takes, both told of below. Among them are a run-list builder's end that owes something, a dead runner, the runner's own
//   `stopped` line, a tick the lane could not make, and a batch silent past its bound. They wake whether a runner lives or not,
//   since a live runner that makes no progress is no work. So do two wakes from outside the log, an owed item come due and the
//   runner stopped on an error (`super::wait`).
// - The run list wholly on `develop`, and then on `origin/main`: the runner's `run-landed` lines.
// - A stall with nothing alive working on it. An `owed` line whose `why` is in [`STALLS`] is held while [`Quiet::alive`] says
//   that something works the lane. It is read again every poll, so a line written while the lane worked wakes once nothing does.
// - A promotion's red whose cause is being searched ([`UNNAMED`]) with no runner left to search on. The search's own end is said by
//   a line of its own, whether it names a change or finds the red mended, so the first line asks nothing meanwhile ([`searched`]).
// - The claims a hand-in owes ([`CLAIMS`]) while validation is on. Off, no batch takes the change and nothing waits for the round.
//   This too is read every poll, so the line wakes at the first one after validation is on.
//
// A line that names the one `repair` it filed or appended to ([`builders`]) is held and never wakes on its own: a builder takes
// that work, and the lines that wake where none does are written apart (a repair no builder holds, a fix-up awaited past its
// bound). Held lines are printed ahead of the next line that wakes, and the prompt hook still shows each at the session's next
// prompt. A pick offered and the lane drained wake nothing (`super::outside`), since the runner takes the list's picks and its
// landing is said.
//
// A line of a kind not named here wakes, because most of the lane's other lines ask something of the session itself. A session
// that hands out work by hand has the knob at `session`, so it is woken for everything.

use std::cell::OnceCell;
use std::path::Path;

use serde_json::Value;

use super::promotion;
use crate::lines::STOPPED;

// The `why` of each `owed` line that reports a stall, which wakes a quiet wait only with nothing alive working the lane.
// PROCESS: `COORDINATOR_KEPT_AWAKE.woken_only_to_act`
pub const STALLS: [&str; 1] = [karo_lane::lane_wake::heartbeat::WHY];

// The field of the `owed` line written as the search for a promotion red's cause starts (`lane_tier`'s `snapshot/red/unnamed.rs`).
pub const UNNAMED: &str = "unnamed";
// The field of the `owed` line of a hand-in that owes a claims check: the claims (`land_hand_in`'s `hand_in/claims_owed.rs`).
pub const CLAIMS: &str = "claims";

// What a quiet wait asks beside the log, handed in so a test drives it.
#[derive(Clone, Copy)]
pub struct Quiet<'a> {
    // Whether anything alive works the lane ([`alive`]).
    pub alive: &'a dyn Fn() -> bool,
    // Whether promotion's runner lives, or is about to be started again ([`searches`]).
    pub searches: &'a dyn Fn() -> bool,
    // Whether validation is stopped ([`unvalidated`]).
    pub unvalidated: &'a dyn Fn() -> bool,
}

// Whether the `owed` line `l` ends the quiet wait of `q`, each reading of which is asked only of the line it bears on.
// PROCESS: `COORDINATOR_KEPT_AWAKE.woken_only_to_act`
#[must_use]
pub fn wakes(l: &Value, q: &Quiet) -> bool {
    if l[STOPPED] == true {
        return true;
    }
    if STALLS.contains(&l["why"].as_str().unwrap_or_default()) {
        return !(q.alive)();
    }
    if l[UNNAMED] == true {
        return !(q.searches)();
    }
    if l[CLAIMS].is_array() {
        return !(q.unvalidated)();
    }
    !builders(l)
}

// Whether the search that the line `l` says has started is over by the lane's lines `after` it: promotion's runner wrote another
// `owed` line of the same snapshot, moved `develop`, took a new snapshot or stopped. An `owed` line says itself what
// it asks, and a runner that stopped takes a new snapshot when it starts again, whose own red is searched and said anew.
#[must_use]
pub fn searched(l: &Value, after: &[Value]) -> bool {
    l[UNNAMED] == true
        && after.iter().filter(|x| x["tier"] == l["tier"]).any(|x| {
            let event = x["event"].as_str().unwrap_or_default();
            ["snapshot", "moved", "kept", "stop"].contains(&event)
                || event == "owed" && x["id"] == l["id"]
        })
}

// Whether the `owed` line `l` names work a builder takes: the one `repair` it filed or appended to, or reds `appended` to a fix-up.
#[must_use]
pub fn builders(l: &Value) -> bool {
    l["repair"].is_string() || l["appended"].is_array()
}

// Whether any line of `unread` (the `owed` lines past the mark that owe an action, [`super::unread_owed`]) ends the wait of `q`.
#[must_use]
pub fn owes(unread: &[Value], q: &Quiet) -> bool {
    // each asked once a poll, and only where a line it bears on is held
    let [alive, searches, unvalidated] = [const { OnceCell::new() }; 3];
    let q = Quiet {
        alive: &|| *alive.get_or_init(|| (q.alive)()),
        searches: &|| *searches.get_or_init(|| (q.searches)()),
        unvalidated: &|| *unvalidated.get_or_init(|| (q.unvalidated)()),
    };
    unread.iter().any(|l| wakes(l, &q))
}

// Whether the wait on `common` is quiet: the clone's `run-dispatch` knob is `runner`, and a run list (`make pool-run`) or its
// stand-in, the policy's ranking, is worked.
#[must_use]
pub fn on(common: &Path) -> bool {
    karo_lane::tiers::run_dispatches(common)
        && karo_lane::pool_hold::run::dispatching(common).is_some()
}

// Whether anything alive works the lane of `common`: a runner by its lock - the lane's, the correctness tier's, or a supervisor about to
// start either again - or a builder, which `builds` ([`builds`]) is asked only where no runner lives.
#[must_use]
pub fn alive(common: &Path, builds: &dyn Fn() -> bool) -> bool {
    crate::locks::held(common)
        // a supervisor holds its lock while it waits to start its runner again
        || crate::supervised::held(common, crate::supervised::Which::Lane)
        || searches(common)
        || builds()
}

// Whether promotion's runner of `common` lives, by its lock, or its supervisor, which starts it again.
#[must_use]
pub fn searches(common: &Path) -> bool {
    crate::supervised::held(common, crate::supervised::Which::Check)
        || (promotion::tier_alive_of(common))()
}

// Whether validation of `common` is stopped: its switch is off, or `make lane-hold` stands and no runner of the lane is left finishing
// a batch.
#[must_use]
pub fn unvalidated(common: &Path) -> bool {
    karo_lane::validation::off(common)
        || (crate::hold::standing(common).is_some() && !crate::locks::held(common))
}

// Whether a builder the runner started lives, of the run list or of a repair, read by its pid and marker under `proc` (`/proc`). It reads
// the lane's log whole, so the watchdog asks it of a child (`crate::watchdog::apart`).
//
// A repair's builder counts because its repair is work under way whether or not a runner lives. Only a builder whose process the
// lane knows counts. A pool tree's hold alone is no sign of life, since a holder that died would mute the alarm until its tree is
// freed; so a repair builder that the session briefed by hand, whose pid the lane does not know, leaves the alarm waking.
#[must_use]
pub fn builds(common: &Path, proc: &Path) -> bool {
    crate::dispatch::run::in_flight(common, proc)
        || crate::dispatch::builder::running(common, proc)
        || crate::dispatch::builder::tier::running(common, proc)
}

#[cfg(test)]
mod tests;
