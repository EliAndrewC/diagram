//! A `SCHED_OK` REMEMBERED (468 T163; the GM 2026-12-05: "I keep seeing this stop hook error over and over again, which looks like it
//! is costing us a lot of extra turns and tokens"): a `SCHED_OK` satisfied one Stop only, so from ~04:10Z on 2026-12-05 463 T151
//! (repair r224) and 470 T115 were named at alternate Stops, each a forced turn of the coordinator's whole context. Each pick the line
//! names is now kept in `make pool-hold`'s record with its state, and passed over until it changes ([`remember`]).
// GUARD_EDIT_OK: feature 468 T163 - adding an operation, the SCHED_OK remembered for each pick it names

use std::fmt::Write as _;
use std::path::Path;

use super::policy;

/// Whether `skip` names `n` whole: `461 T8` passes over no `461 T83`.
pub(super) fn named(skip: &str, n: &str) -> bool {
    skip.match_indices(n)
        .any(|(i, _)| !skip[i + n.len()..].starts_with(|c: char| c.is_ascii_alphanumeric()))
}

// GUARD_EDIT_OK: feature 468 T163 - a SCHED_OK remembered for each pick it names, with its state, in make pool-hold's record
/// A `SCHED_OK` REMEMBERED (468 T163): each piece of `r`'s work the line `skip` names whole set aside in `make pool-hold`'s record
/// (`crate::pool_hold::aside`) with the line as its reason and its state - a repair by its id with its state and its feature's open
/// tooling fixes (`super::repairs::Aside::state`, 468 T173), a task by its name with its handout command and its hand-ins
/// ([`HandIns::state`], 468 T173) - so the policy passes it over at later Stops until it changes; unwritten, nothing kept
/// (a hold only silences a nudge).
pub(super) fn remember(common: &Path, r: &policy::Ranking, skip: &str) {
    let mut picks = Vec::new();
    let mut aside = super::repairs::Aside::new(common);
    let mut hand_ins = HandIns::new(common);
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
    let _ = crate::pool_hold::aside(common, &picks, &format!("SCHED_OK: {skip}"), &utc);
}

// GUARD_EDIT_OK: feature 468 T173 - a task's remembered state carries its hand-in refs and their moves on the lane (tier finding f238)
/// A TASK'S STATE as a remembered `SCHED_OK` stands over it (468 T173, tier finding f238 on T163): its handout command, then each
/// hand-in ref naming it ([`super::task_refs::read`], a done ref or a task branch) with its commit and how many lines of the lane's
/// log name that commit ([`crate::lane_log::mentioned`]) - so the memory ends when its hand-in moves (a ref made or deleted at a
/// carry, a batch, a run, an ejection, a landing), which the command alone never showed. Both read once, asked.
pub(super) struct HandIns<'a> {
    common: &'a Path,
    read: Option<(Vec<super::task_refs::TaskRef>, Vec<serde_json::Value>)>,
}

impl<'a> HandIns<'a> {
    pub(super) fn new(common: &'a Path) -> Self {
        Self { common, read: None }
    }

    /// `key`'s task `task`, handed out by `command`, as the module's doc states it; refs that cannot be read read as none.
    pub(super) fn state(&mut self, key: &str, task: &str, command: &str) -> String {
        let common = self.common;
        let (refs, log) = self.read.get_or_insert_with(|| {
            (
                super::task_refs::read(common).unwrap_or_default(),
                crate::lane_log::lines_of(&common.join("l7r-lane/lane.jsonl")),
            )
        });
        let (f, t) = crate::lane_log::own(key, task);
        let name = format!("{f}-{t}");
        let mut out = command.to_owned();
        for r in refs.iter().filter(|r| r.name == name) {
            let moves = crate::lane_log::mentioned(&r.commit, log);
            let _ = write!(out, " hand-in {} {} {moves}", r.refname, r.commit);
        }
        out
    }
}

#[cfg(test)]
mod tests;
