// PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
// A `SCHED_OK` PASS'S STATE READ (468 T163, T173; 477 T18, T240): the readers a pass already kept in `crate::sched_pass`
// (`sched-pass.json`) is held to - a task's state ([`HandIns`]) and what its line waits on ([`Waits`]) - so the policy passes its pick
// over while it reads the same (`policy::passed`). NOTHING RECORDS A PASS NOW (490 T66, 490 T02's process-drift): the writer
// `remember`, called by the Stop's walk for a `SCHED_OK` line, was reached by no live path once the turn-end demand retired
// - every caller of the walk passed no line - and is deleted, as the decision says.
// GUARD_EDIT_OK: feature 490 T66 - the dead writer of a SCHED_OK pass removed, its state readers kept

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use l7r_lane::lane_log;

// Whether `skip` names `n` whole: `461 T8` passes over no `461 T83`.
pub(super) fn named(skip: &str, n: &str) -> bool {
    skip.match_indices(n)
        .any(|(i, _)| !skip[i + n.len()..].starts_with(|c: char| c.is_ascii_alphanumeric()))
}

// GUARD_EDIT_OK: feature 477 T240 - a name whole on both sides, so `b0` is not read in `lab0`
// Whether `line` names `n` whole on both sides (477 T240): a tree `b0` is not read in `lab0`; an empty `n` never.
fn word(line: &str, n: &str) -> bool {
    let edge = |c: char| c.is_ascii_alphanumeric();
    !n.is_empty()
        && line
            .match_indices(n)
            .any(|(i, _)| !line[..i].ends_with(edge) && !line[i + n.len()..].starts_with(edge))
}

// GUARD_EDIT_OK: feature 477 T18 - a task's pass names the owed repairs its line names, so it ends once they hold their trees
// THE REPAIRS A TASK'S PASS WAITS ON (477 T18): of the repairs the lane owes a tree now (`crate::handout::owed`, the handout's
// yield), each whose id a `SCHED_OK` line names whole, said after the task's state - so a task set aside because the handout yielded
// to a repair holding no tree ("the lane's owed repair 476 T60 (repair r291) holds no tree yet") is named again once that repair
// holds its tree, though its own command and hand-ins read the same; a line naming none adds nothing, so a pass on any other ground
// stands as before. WHY: on 2026-12-06 476 T56, set aside at 19:53Z for r291, sat passed over from r291's tree (~20:3xZ) until the
// session cleared it by hand (~20:5xZ); again 476 T89 for r292. The owed list is read once, and only for a line naming an `r<n>`.
pub(super) struct Waits<'a> {
    common: &'a Path,
    held: &'a [l7r_base::builder_pool::Tree],
    owed: Option<Vec<String>>,
}

impl<'a> Waits<'a> {
    // Over the git common directory `common`, `held` the pool's trees (a free one is left out).
    pub(super) fn new(common: &'a Path, held: &'a [l7r_base::builder_pool::Tree]) -> Self {
        Self {
            common,
            held,
            owed: None,
        }
    }

    // The owed repairs `line` names, as a state's suffix: ` waits on r291`, or nothing; then the held pool trees it names
    // ([`Self::trees`]).
    pub(super) fn on(&mut self, line: &str) -> String {
        let trees = self.trees(line);
        if !crate::handout::names_id(line) {
            return trees;
        }
        self.owed(line) + &trees
    }

    // GUARD_EDIT_OK: feature 477 T240 - a pass's line naming a held pool tree, or a task one holds, waits on that tree
    // THE TREES A PASS WAITS ON (477 T240): each pool tree held for a builder's work whose name (`b2`) or one of whose tasks
    // (`477 T198`) `line` names whole, said with what holds it - ` waits on b2 477 T198` - so a pick set aside while that tree or
    // its job was busy is named again once the tree frees or is taken for other work. The lane's, the correctness tier's and the
    // coordinator's trees are no builder's job and are left out.
    fn trees(&self, line: &str) -> String {
        let mut out = String::new();
        for t in self
            .held
            .iter()
            .filter(|t| !t.free() && !t.lane() && !t.check() && !t.coordinator())
        {
            let base = t
                .tree
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let tasks: Vec<String> = t
                .tasks
                .iter()
                .map(|x| format!("{} {x}", t.feature))
                .collect();
            if word(line, &base) || tasks.iter().any(|n| word(line, n)) {
                let _ = write!(out, " waits on {base} {}", tasks.join(" "));
            }
        }
        out
    }

    // The owed repairs `line` names, as a state's suffix.
    fn owed(&mut self, line: &str) -> String {
        let (common, held) = (self.common, self.held);
        let owed = self.owed.get_or_insert_with(|| {
            let held: Vec<_> = held.iter().filter(|t| !t.free()).cloned().collect();
            crate::handout::owed(common, &held)
                .into_iter()
                .map(|r| r.id)
                .collect()
        });
        owed.iter()
            .filter(|id| named(line, id))
            .fold(String::new(), |mut out, id| {
                let _ = write!(out, " waits on {id}");
                out
            })
    }
}

// GUARD_EDIT_OK: feature 468 T178 - a task's remembered state carries its hand-ins' lane states, not a count of the lines naming them (tier finding f244)
// A TASK'S STATE as a remembered `SCHED_OK` stands over it (468 T173, tier finding f238 on T163): its handout command, then each
// hand-in ref naming it ([`super::task_refs::read`], a done ref or a task branch) with its commit and its hand-in's state on the lane
// ([`lane_log::HandInState`], `origin/main` not asked: the Stop rule's reading, [`lane_log::waiting_unasked`]) - so the memory ends
// when its hand-in moves (a ref made or deleted, a batch formed over it, an ejection, a landing), which the command alone never
// showed. WHY THE STATE, NOT A COUNT (468 T178, tier finding f244): T173 kept how many lines of the lane's log named the commit, and
// every `run` and `push` of the batch holding it named it again while its state stood, so a task set aside as waiting on its
// hand-in's batch was named again at the Stop after each. All read once, asked; the pool's log and the lane's are the caller's
// parse (470 T145: they were parsed again here, beside the ranking's), the hand-ins the caller's reading's (477 T377: its fold of
// the pool's done lines, [`l7r_lane::lane_wake::Reading::hand_ins`]).
pub(super) struct HandIns<'a> {
    common: &'a Path,
    all: &'a [lane_log::HandIn], // GUARD_EDIT_OK: 477 T377 - the reading's hand-ins, not the pool's lines again
    lane: &'a [serde_json::Value],
    read: Option<Vec<(l7r_lane::task_refs::TaskRef, lane_log::HandInState)>>,
}

impl<'a> HandIns<'a> {
    pub(super) fn new(
        common: &'a Path,
        all: &'a [lane_log::HandIn],
        lane: &'a [serde_json::Value],
    ) -> Self {
        Self {
            common,
            all,
            lane,
            read: None,
        }
    }

    // `key`'s task `task`, handed out by `command`, as the module's doc states it; refs that cannot be read read as none.
    pub(super) fn state(&mut self, key: &str, task: &str, command: &str) -> String {
        let (common, all, lane) = (self.common, self.all, self.lane);
        let refs = self.read.get_or_insert_with(|| on_lane(common, all, lane));
        let (f, t) = l7r_base::names::own(key, task);
        let name = format!("{f}-{t}");
        let mut out = command.to_owned();
        for (r, state) in refs.iter().filter(|(r, _)| r.name == name) {
            let _ = write!(out, " hand-in {} {} {state}", r.refname, r.commit);
        }
        out
    }
}

// Each hand-in ref under `common` with its commit's state on the lane, read through one [`lane_log::states`]: the pool log's
// hand-in of the commit, or one naming no task where the log holds none (its state then read from the lane's log alone). `all`
// is the pool's hand-ins and `log` the lane's log, as read.
fn on_lane(
    common: &Path,
    all: &[lane_log::HandIn], // GUARD_EDIT_OK: 477 T377 - the reading's hand-ins
    log: &[serde_json::Value],
) -> Vec<(l7r_lane::task_refs::TaskRef, lane_log::HandInState)> {
    let refs = l7r_lane::task_refs::read(common).unwrap_or_default();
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
        all,
        on_main: &none,
        log,
        batches: &batches,
    });
    refs.into_iter().zip(states).collect()
}

#[cfg(test)]
mod tests;
