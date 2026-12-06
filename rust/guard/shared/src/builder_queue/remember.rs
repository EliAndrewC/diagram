//! A `SCHED_OK` REMEMBERED (468 T163; the GM 2026-12-05: "I keep seeing this stop hook error over and over again, which looks like it
//! is costing us a lot of extra turns and tokens"): a `SCHED_OK` satisfied one Stop only, so from ~04:10Z on 2026-12-05 463 T151
//! (repair r224) and 470 T115 were named at alternate Stops, each a forced turn of the coordinator's whole context. Each pick the line
//! names is kept with its state and passed over until it changes ([`remember`]) - since 470 T158 in a record of its own,
//! `crate::sched_pass` (`sched-pass.json`), never `make pool-hold`'s, whose entries read as held for the GM's go (470 T151 retired
//! the memory for that; the tier review of lane-221, finding f284, restored it outside the hold).
// GUARD_EDIT_OK: feature 470 T158 - the SCHED_OK remembered for each pick it names, in sched-pass.json, not pool-hold.json

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use super::policy;
use crate::lane_log;

/// Whether `skip` names `n` whole: `461 T8` passes over no `461 T83`.
pub(super) fn named(skip: &str, n: &str) -> bool {
    skip.match_indices(n)
        .any(|(i, _)| !skip[i + n.len()..].starts_with(|c: char| c.is_ascii_alphanumeric()))
}

// GUARD_EDIT_OK: feature 470 T158 - a SCHED_OK remembered for each pick it names, with its state, in its own record
/// A `SCHED_OK` REMEMBERED (468 T163, 470 T158): each piece of `r`'s work the line `skip` names whole kept in `crate::sched_pass`'s
/// record (`sched-pass.json`, never the pool's hold) with the line and its state - a repair by its id with its state and its feature's open
/// tooling fixes (`super::repairs::Aside::state`, 468 T173), a task by its name with its handout command and its hand-ins
/// ([`HandIns::state`], 468 T173) - so the policy passes it over at later Stops until it changes; unwritten, nothing kept
/// (a pass only silences a nudge).
pub(super) fn remember(
    common: &Path,
    r: &policy::Ranking,
    skip: &str,
    read: &crate::lane_wake::Reading,
) {
    let mut picks = Vec::new();
    let mut aside = super::repairs::Aside::new(common);
    // 470 T145: the hand-ins' states over the Stop's one reading of the logs
    let mut hand_ins = HandIns::new(common, read.pool(), read.lane());
    for w in r.work.iter().filter(|w| named(skip, &w.work.name())) {
        if let policy::Source::Repair(id) = &w.work.source {
            if let Some(rep) = r.offered.ready.iter().find(|x| x.id == *id) {
                picks.push((id.clone(), aside.state(rep)));
            }
        } else {
            for t in &w.work.tasks {
                picks.push((
                    format!("{} {t}", w.work.key),
                    hand_ins.state(&w.work.key, t, &w.work.command),
                ));
            }
        }
    }
    if picks.is_empty() {
        return;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    let utc = crate::handover::utc(crate::checks::now() as u64);
    let _ = crate::sched_pass::record(common, &picks, skip.trim(), &utc);
}

// GUARD_EDIT_OK: feature 468 T178 - a task's remembered state carries its hand-ins' lane states, not a count of the lines naming them (tier finding f244)
/// A TASK'S STATE as a remembered `SCHED_OK` stands over it (468 T173, tier finding f238 on T163): its handout command, then each
/// hand-in ref naming it ([`super::task_refs::read`], a done ref or a task branch) with its commit and its hand-in's state on the lane
/// ([`lane_log::HandInState`], `origin/main` not asked: the Stop rule's reading, [`lane_log::waiting_unasked`]) - so the memory ends
/// when its hand-in moves (a ref made or deleted, a batch formed over it, an ejection, a landing), which the command alone never
/// showed. WHY THE STATE, NOT A COUNT (468 T178, tier finding f244): T173 kept how many lines of the lane's log named the commit, and
/// every `run` and `push` of the batch holding it named it again while its state stood, so a task set aside as waiting on its
/// hand-in's batch was named again at the Stop after each. All read once, asked; the pool's log and the lane's are the caller's
/// parse (470 T145: they were parsed again here, beside the ranking's).
pub(super) struct HandIns<'a> {
    common: &'a Path,
    pool: &'a [serde_json::Value],
    lane: &'a [serde_json::Value],
    read: Option<Vec<(super::task_refs::TaskRef, lane_log::HandInState)>>,
}

impl<'a> HandIns<'a> {
    pub(super) fn new(
        common: &'a Path,
        pool: &'a [serde_json::Value],
        lane: &'a [serde_json::Value],
    ) -> Self {
        Self {
            common,
            pool,
            lane,
            read: None,
        }
    }

    /// `key`'s task `task`, handed out by `command`, as the module's doc states it; refs that cannot be read read as none.
    pub(super) fn state(&mut self, key: &str, task: &str, command: &str) -> String {
        let (common, pool, lane) = (self.common, self.pool, self.lane);
        let refs = self.read.get_or_insert_with(|| on_lane(common, pool, lane));
        let (f, t) = lane_log::own(key, task);
        let name = format!("{f}-{t}");
        let mut out = command.to_owned();
        for (r, state) in refs.iter().filter(|(r, _)| r.name == name) {
            let _ = write!(out, " hand-in {} {} {state}", r.refname, r.commit);
        }
        out
    }
}

/// Each hand-in ref under `common` with its commit's state on the lane, read through one [`lane_log::states`]: the pool log's
/// hand-in of the commit, or one naming no task where the log holds none (its state then read from the lane's log alone). `pool`
/// and `log` are the pool's log and the lane's, as parsed.
fn on_lane(
    common: &Path,
    pool: &[serde_json::Value],
    log: &[serde_json::Value],
) -> Vec<(super::task_refs::TaskRef, lane_log::HandInState)> {
    let refs = super::task_refs::read(common).unwrap_or_default();
    let all = lane_log::hand_ins(pool);
    let mine: Vec<lane_log::HandIn> = refs
        .iter()
        .map(|r| {
            all.iter()
                .find(|h| h.commit == r.commit)
                .cloned()
                .unwrap_or_else(|| lane_log::HandIn {
                    feature: String::new(),
                    tasks: Vec::new(),
                    commit: r.commit.clone(),
                    at: String::new(),
                    repair_of: None,
                    build_half: false,
                })
        })
        .collect();
    let batches = lane_log::batches(log);
    let none = BTreeSet::new();
    let states = lane_log::states(&lane_log::World {
        hand_ins: &mine,
        all: &all,
        on_main: &none,
        log,
        batches: &batches,
    });
    refs.into_iter().zip(states).collect()
}

#[cfg(test)]
mod tests;
