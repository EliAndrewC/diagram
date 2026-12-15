//! THE QUIET WAIT (477 T446, RN-191; the GM 2026-12-12: "is it just better to not have that stuff report to you unless you are
//! specifically waiting for either a particular task or for all tasks to be done?"): where the clone's `run-dispatch` knob is
//! `runner` and a run list stands ([`on`]), the lane's runner briefs the list's tasks, dispatches its fix-ups and repairs and
//! says the list's end itself (`crate::dispatch::run`), so `make lane-wait` ends only for what the session owes or asked for:
//!
//! - (a) A REPAIR OR QUESTION OWED THE SESSION: every `owed` line but the two kinds below wakes it as ever - a run-list builder's
//!   end that owes (`run`; a brief refused and an end owing nothing are written `info` since 477 T486), a dead runner
//!   (`runner`), the runner's own `stopped` line, a tick the lane could not make, a first pass's refusal that filed nothing, a batch
//!   silent past its bound (`stalled`) and the runner declining to form a batch past its bound (`declines`), each whether a
//!   runner lives or not - a live runner that makes no progress is no work; and, outside the log, an owed item come due and the
//!   runner stopped on an error (`super::wait`).
//! - (b), (c) THE RUN LIST WHOLLY ON `develop`, THEN ON `origin/main`: the runner's `run-landed` lines, `why` `run`.
//! - (d) A STALL PAST A CEILING WITH NOTHING ALIVE WORKING IT: an `owed` line whose `why` is in [`STALLS`] (the heartbeat's 60
//!   minutes, the correctness tier frozen) is held while [`Quiet::alive`] says a runner of
//!   either tier lives, a run-list builder is in flight or a repair builder the runner started lives (477 T486), read again every poll,
//!   so one written while the lane worked wakes the moment nothing does.
//!
//! HELD, never waking on its own: a line naming the one `repair` it filed or appended to ([`builders`]: a fix-up started, its
//! appended reds, the correctness tier's red or take of main filed as a repair) - work a builder takes, the runner's or the tier's,
//! with its own backstops that wake (a repair no builder holds, `unheld`; a fix-up unbuilt or awaited past its ceiling). Held lines
//! are printed ahead of the next line that wakes, and the prompt hook still shows each at the session's next prompt. A pick
//! offered, a handout served again and the lane drained wake nothing (`super::outside`): the runner takes the list's picks, and
//! the list's landing is (b) and (c). Labels: a DECISION, the easier route - classified by each line's fields and the runners'
//! locks; wake by default, since 24 of 38 lines a first draft held (measured 2026-12-13, `jq` over `l7r-lane/lane.jsonl`'s owed
//! lines of 2026-12-12T04:43Z to 2026-12-13T05:09Z) were mostly the session's own (refused ticks, refusals that filed nothing);
//! quiet only while a run list stands, so a session handing out work by hand is woken as before.

use std::path::Path;

use serde_json::Value;

use super::{promotion, STOPPED};

/// The `why` of an `owed` line that is a stall past a ceiling, waking a quiet wait only with nothing alive working the lane ((d)).
pub const STALLS: [&str; 2] = [l7r_shared::lane_wake::heartbeat::WHY, promotion::FROZEN];

/// What a quiet wait asks beside the log, handed in so a test drives it.
#[derive(Clone, Copy)]
pub struct Quiet<'a> {
    /// Whether anything alive works the lane: a runner of either tier, or a run-list builder in flight ([`alive`]).
    pub alive: &'a dyn Fn() -> bool,
}

/// Whether the `owed` line `l` ends a quiet wait, `alive` asked - only of a stall - whether anything works the lane now (the
/// module's doc).
#[must_use]
pub fn wakes(l: &Value, alive: &dyn Fn() -> bool) -> bool {
    if l[STOPPED] == true {
        return true;
    }
    if STALLS.contains(&l["why"].as_str().unwrap_or_default()) {
        return !alive();
    }
    !builders(l)
}

/// Whether the `owed` line `l` names work a builder takes: the one `repair` it filed or appended to, or reds `appended` to a fix-up.
#[must_use]
pub fn builders(l: &Value) -> bool {
    l["repair"].is_string() || l["appended"].is_array()
}

/// Whether any line of `unread` (the `owed` lines past the mark that owe an action, [`super::unread_owed`]) ends the wait of `q`.
#[must_use]
pub fn owes(unread: &[Value], q: &Quiet) -> bool {
    // the runners' locks asked once a poll, and only where a stall is held
    let alive = std::cell::OnceCell::new();
    let asked = || *alive.get_or_init(|| (q.alive)());
    unread.iter().any(|l| wakes(l, &asked))
}

/// Whether the wait on `common` is quiet: the clone's `run-dispatch` knob `runner` and a run list standing (`make pool-run`).
#[must_use]
pub fn on(common: &Path) -> bool {
    l7r_shared::tiers::run_dispatches(common) && l7r_shared::pool_hold::run::read(common).is_some()
}

/// Whether anything alive works the lane of `common`: the lane's runner, the correctness tier's, a run-list builder the runner
/// started, or a repair's builder the runner started - a batch's fix-up or the correctness tier's repair (`proc`, the `/proc` read
/// of each by its pid and marker).
///
/// WHY the repair builders (477 T486, the GM's RN-191: no stall alarm "while something alive is working it (a running check, a held
/// repair)"): a builder at work on a repair is work under way, its runner's liveness aside. Only a builder whose process the lane
/// knows counts: a pool tree's hold alone is no sign of life (a holder that died would mute the alarm until its tree is freed, the
/// plan review of T486), so a repair builder the session briefed by hand - no pid the lane knows - leaves the alarm waking.
#[must_use]
pub fn alive(common: &Path, proc: &Path) -> bool {
    crate::runner::held(common)
        // 486 T12: a supervisor in its grace, about to start its runner again
        || crate::runner::supervise::held(common, crate::runner::supervise::Which::Lane)
        || crate::runner::supervise::held(common, crate::runner::supervise::Which::Check)
        || (promotion::tier_alive_of(common))()
        || crate::dispatch::run::in_flight(common, proc)
        || crate::dispatch::builder::running(common, proc)
        || crate::dispatch::builder::tier::running(common, proc)
}

#[cfg(test)]
mod tests;
