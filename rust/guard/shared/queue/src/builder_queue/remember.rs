// PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
// A `SCHED_OK` PASS'S STATE: what a pass kept in `crate::sched_pass` (`sched-pass.json`) is held to - a task's state ([`HandIns`])
// and what its line waits on ([`Waits`]). The policy passes its pick over while that reads the same (`policy::passed`). Nothing
// records a new pass, so these readers serve the ones already kept.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use karo_lane::lane_log;

// Whether `skip` names `n` whole: `461 T8` passes over no `461 T83`.
pub(super) fn named(skip: &str, n: &str) -> bool {
    skip.match_indices(n)
        .any(|(i, _)| !skip[i + n.len()..].starts_with(|c: char| c.is_ascii_alphanumeric()))
}

// Whether `line` names `n` whole on both sides, so that a tree `b0` is not read in `lab0`; an empty `n` never.
fn word(line: &str, n: &str) -> bool {
    let edge = |c: char| c.is_ascii_alphanumeric();
    !n.is_empty()
        && line
            .match_indices(n)
            .any(|(i, _)| !line[..i].ends_with(edge) && !line[i + n.len()..].starts_with(edge))
}

// THE REPAIRS AND TREES A TASK'S PASS WAITS ON. Of the repairs the lane owes a tree now (`crate::handout::owed`, for which the
// handout holds room), each whose id a `SCHED_OK` line names whole is said after the task's state. So a task set aside because an
// owed repair held no tree yet is named again once that repair holds its tree, though its own command and hand-ins read the same. A
// line naming none adds nothing. The owed list is read once, and only for a line naming an `r<n>`. The trees are [`Self::trees`]'s.
pub(super) struct Waits<'a> {
    common: &'a Path,
    held: &'a [karo_text::builder_pool::Tree],
    owed: Option<Vec<String>>,
}

impl<'a> Waits<'a> {
    // Over the git common directory `common`, `held` the pool's trees (a free one is left out).
    pub(super) fn new(common: &'a Path, held: &'a [karo_text::builder_pool::Tree]) -> Self {
        Self {
            common,
            held,
            owed: None,
        }
    }

    // What `line` waits on, as a state's suffix: the owed repairs it names (` waits on r291`), then the held pool trees it names
    // ([`Self::trees`]); empty where it names none.
    pub(super) fn on(&mut self, line: &str) -> String {
        let trees = self.trees(line);
        if !crate::handout::names_id(line) {
            return trees;
        }
        self.owed(line) + &trees
    }

    // THE TREES A PASS WAITS ON: each pool tree held for a builder's work whose name (`b2`) or one of whose tasks (`477 T198`)
    // `line` names whole, said with what holds it - ` waits on b2 477 T198` - so a pick set aside while that tree or its job was
    // busy is named again once the tree frees or is taken for other work. The lane's, the correctness tier's and the coordinator's
    // trees are no builder's job and are left out.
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

// A TASK'S STATE as a remembered `SCHED_OK` stands over it: its handout command, then each hand-in ref naming it
// ([`karo_lane::task_refs::read`], a done ref or a task branch) with its commit and its hand-in's state on the lane
// ([`lane_log::HandInState`]; `origin/main` is not asked, as in [`lane_log::waiting_unasked`]). So the pass ends when its hand-in
// moves - a ref made or deleted, a batch formed over it, an ejection, a landing - which the command alone would not show. The state
// is kept and not a count of the log's lines naming the commit, since each `run` and `push` of its batch names it again while its
// state stands. The refs are read once, when first asked, in the clone and not its git directory, where no task map stands and a moved
// task's ref would keep its old name; the logs and the hand-ins are the caller's own parse, for speed.
pub(super) struct HandIns<'a> {
    clone: &'a Path,
    all: &'a [lane_log::HandIn],
    lane: &'a [serde_json::Value],
    read: Option<Vec<(karo_lane::task_refs::TaskRef, lane_log::HandInState)>>,
}

impl<'a> HandIns<'a> {
    pub(super) fn new(
        clone: &'a Path,
        all: &'a [lane_log::HandIn],
        lane: &'a [serde_json::Value],
    ) -> Self {
        Self {
            clone,
            all,
            lane,
            read: None,
        }
    }

    // The state of `key`'s task `task`, handed out by `command`, as [`HandIns`] states it; refs that cannot be read read as none.
    pub(super) fn state(&mut self, key: &str, task: &str, command: &str) -> String {
        let (clone, all, lane) = (self.clone, self.all, self.lane);
        let refs = self.read.get_or_insert_with(|| on_lane(clone, all, lane));
        let (f, t) = karo_text::names::own(key, task);
        let name = format!("{f}-{t}");
        let mut out = command.to_owned();
        for (r, state) in refs.iter().filter(|(r, _)| r.name == name) {
            let _ = write!(out, " hand-in {} {} {state}", r.refname, r.commit);
        }
        out
    }
}

// Each hand-in ref of `clone` with its commit's state on the lane, all read through one [`lane_log::states`]. A ref's hand-in
// is the pool log's one of its commit, or one naming no task where the log holds none (its state is then read from the lane's log
// alone). `all` is the pool's hand-ins and `log` the lane's log, as read.
fn on_lane(
    clone: &Path,
    all: &[lane_log::HandIn],
    log: &[serde_json::Value],
) -> Vec<(karo_lane::task_refs::TaskRef, lane_log::HandInState)> {
    let refs = karo_lane::task_refs::read(clone).unwrap_or_default();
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
