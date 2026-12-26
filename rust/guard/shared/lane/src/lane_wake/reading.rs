// One reading of the lane for one asking, such as a Stop (the hook at the end of a session's turn): the lane's log, the pool's log
// and the hand-ins waiting on the lane, each read at its first use and kept for the rest of it. The pool-idle Stop's rules ask the
// owed dispatch ([`super::owed`]), the heartbeat's stall ([`super::heartbeat`]), what the lane holds ([`super::holds`]) and the
// standing hold ([`crate::lane_hold::standing_in`]) one after another, and a ranking asks the count of the runners' trees
// ([`l7r_queue::builder_queue::repairs::runner_held_in`]) beside its own reads; each parsing the logs for itself was most of what
// the asking cost, so what a field here keeps is made once. A long-lived process makes a new reading each time, so nothing it keeps
// grows stale.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;

use super::POOL_LOG;
use crate::lane_log::kept::{lines_slim, rows_kept};
use crate::lane_log::{DoneLines, DONE_LINES_READ};
use crate::repair_type::Repair;
use l7r_base::kept_file::folded;
use l7r_text::names::{lane_dir, LANE_LOG};

// The name the pool's [`DoneLines`] fold is kept under: a change to its shape or its reading bumps the number, and every kept
// fold is folded afresh.
const DONE_LINES_FOLD: &str = "done-lines-2";
use crate::lane_log::tail::Rows;
use crate::lane_log::{lines_of, Batch, HandIn};

// The lane under one git common directory, read once: its log, the pool's log and its waiting hand-ins, each at its first use.
#[derive(Debug)]
pub struct Reading {
    common: PathBuf,
    // Whether the lane's lines are read without the fields only a session's words need ([`Reading::slim`]).
    slim: bool,
    lane: OnceCell<Arc<Rows>>,
    pool: OnceCell<Arc<Rows>>,
    waiting: OnceCell<Vec<HandIn>>,
    batches: OnceCell<Vec<Batch>>,
    hand_ins: OnceCell<Vec<HandIn>>,
    done_lines: OnceCell<DoneLines>,
    owned: OnceCell<Vec<(String, &'static str)>>,
    runners: OnceCell<(BTreeSet<String>, Vec<Repair>)>,
    repairs: OnceCell<Vec<Value>>,
    open: OnceCell<Vec<Repair>>,
    on_main: OnceCell<HashSet<String>>,
    on_develop: OnceCell<HashSet<String>>,
}

impl Reading {
    // The reading of the lane under the git common directory `common`; nothing is read until asked.
    #[must_use]
    pub fn new(common: PathBuf) -> Self {
        Self {
            common,
            slim: false,
            lane: OnceCell::new(),
            pool: OnceCell::new(),
            waiting: OnceCell::new(),
            batches: OnceCell::new(),
            hand_ins: OnceCell::new(),
            done_lines: OnceCell::new(),
            owned: OnceCell::new(),
            runners: OnceCell::new(),
            repairs: OnceCell::new(),
            open: OnceCell::new(),
            on_main: OnceCell::new(),
            on_develop: OnceCell::new(),
        }
    }

    // [`Reading::new`] for the status line, whose process should stay small: the lane's lines in less memory
    // ([`crate::lane_log::kept::lines_slim`]). Its [`Reading::lane`] holds no owed line's words, so the Stop reads by no such reading.
    #[must_use]
    pub fn slim(common: PathBuf) -> Self {
        Self {
            slim: true,
            ..Self::new(common)
        }
    }

    // A test's reading, `n` hand-ins waiting on its lane and no log read.
    #[cfg(test)]
    pub(crate) fn waited(n: usize) -> Self {
        let one = HandIn {
            feature: "461".to_owned(),
            tasks: vec!["T12".to_owned()],
            commit: "abcdef1".to_owned(),
            at: String::new(),
            repair_of: None,
            build_half: false,
        };
        let r = Self::new(PathBuf::new());
        let _ = r.waiting.set(vec![one; n]);
        r
    }

    // The git common directory read.
    #[must_use]
    pub fn common(&self) -> &Path {
        &self.common
    }

    // The lane's log as every reader of this reading reads it, parsed at the first ask: its lines holding a token of
    // [`LANE_READ`], kept by the log's growth ([`crate::lane_log::kept`]).
    #[must_use]
    pub fn lane(&self) -> &[Value] {
        self.lane.get_or_init(|| {
            let log = lane_dir(&self.common).join(LANE_LOG);
            if self.slim {
                return Arc::new(lines_slim(&log, &self.common, &LANE_READ).into());
            }
            rows_kept(&log, &self.common, &LANE_READ)
        })
    }

    // The pool's log as every reader of this reading reads it, parsed at the first ask: its lines holding a token of
    // [`POOL_READ`], kept by the log's growth.
    #[must_use]
    pub fn pool(&self) -> &[Value] {
        self.pool.get_or_init(|| {
            let log = self.common.join(POOL_LOG);
            rows_kept(&log, &self.common, &POOL_READ)
        })
    }

    // The lane's log and the pool's, parsed at the first ask, shared with the ranking's reads
    // ([`l7r_queue::builder_queue::Reads`]).
    #[must_use]
    pub fn logs(&self) -> (Arc<Rows>, Arc<Rows>) {
        let _ = (self.lane(), self.pool());
        let shared = |c: &OnceCell<Arc<Rows>>| c.get().cloned().unwrap_or_default();
        (shared(&self.lane), shared(&self.pool))
    }

    // The lane's batches ([`crate::lane_log::batches`]), formed at the first ask, for the owed dispatch, the heartbeat's stall and
    // what the lane holds alike.
    #[must_use]
    pub fn batches(&self) -> &[Batch] {
        self.batches
            .get_or_init(|| crate::lane_log::batches(self.lane_read()))
    }

    // The repairs the lane's runner owns, each with why, made by `read` at the first ask
    // ([`l7r_queue::builder_queue::repairs::runner_owned_read`]).
    pub fn runner_owned(
        &self,
        read: impl FnOnce() -> Vec<(String, &'static str)>,
    ) -> &[(String, &'static str)] {
        self.owned.get_or_init(read)
    }

    // The hand-ins waiting on the lane, `origin/main` not asked (`super::waiting_over`), assembled at the first ask.
    #[must_use]
    pub fn waiting(&self) -> &[HandIn] {
        self.waiting
            .get_or_init(|| super::waiting_over(self, self.hand_ins()))
    }

    // The pool's hand-ins ([`crate::lane_log::hand_ins`]), read at the first ask, for the waiting hand-ins and the ranking's reads
    // ([`l7r_queue::builder_queue::Reads`]) alike.
    #[must_use]
    pub fn hand_ins(&self) -> &[HandIn] {
        self.hand_ins
            .get_or_init(|| self.done_lines().hand_ins(false))
    }

    // The pool's `done` lines and the briefs' kinds ([`DoneLines`]), folded over only the lines appended since the last reading
    // ([`l7r_base::kept_file::folded`]) at the first ask: the hand-ins and the owed tick's fix-ups are read from it.
    #[must_use]
    pub fn done_lines(&self) -> &DoneLines {
        self.done_lines.get_or_init(|| {
            folded(
                &self.common.join(POOL_LOG),
                &self.common,
                DONE_LINES_FOLD,
                &DONE_LINES_READ,
                DoneLines::fold,
            )
        })
    }

    // Whether `origin/main` holds the waiting hand-in commit `commit` by ancestry: every waiting one asked at the first ask, in two
    // git spawns ([`super::ancestry::contained`]).
    #[must_use]
    pub fn on_main(&self, commit: &str) -> bool {
        self.on_main
            .get_or_init(|| {
                let waiting = self.waiting().iter().map(|h| h.commit.as_str());
                super::ancestry::contained(&self.common, waiting, super::heartbeat::MAIN)
            })
            .contains(commit)
    }

    // Whether `develop` holds the waiting hand-in commit `commit` by ancestry, asked of every waiting one at the first ask as
    // [`Self::on_main`] asks of main.
    #[must_use]
    pub fn on_develop(&self, commit: &str) -> bool {
        self.on_develop
            .get_or_init(|| {
                let waiting = self.waiting().iter().map(|h| h.commit.as_str());
                super::ancestry::contained(&self.common, waiting, super::heartbeat::DEVELOP)
            })
            .contains(commit)
    }

    // The open repairs the lane's runners own that a tree of a feature of `keys` could hold, made by `open` at the first ask
    // ([`l7r_queue::builder_queue::repairs::runner_held_in`]) and lent while a later ask's features are among the first's; made
    // again, unkept, for one asking another, since `open` reads only the entries those features could hold.
    pub fn runners(
        &self,
        keys: &BTreeSet<String>,
        open: &dyn Fn(&BTreeSet<String>) -> Vec<Repair>,
    ) -> Cow<'_, [Repair]> {
        let (asked, kept) = self.runners.get_or_init(|| (keys.clone(), open(keys)));
        if keys.is_subset(asked) {
            Cow::Borrowed(kept)
        } else {
            Cow::Owned(open(keys))
        }
    }

    // The lane's repairs ledger (`repairs.jsonl`), parsed at the first ask: the runners' count reads the entries its held trees
    // could hold, the ranking's offer every one.
    #[must_use]
    pub fn repairs(&self) -> &[Value] {
        self.repairs
            .get_or_init(|| lines_of(&lane_dir(&self.common).join(crate::repair_type::FILE)))
    }

    // The lane's open repairs, every one, made by `open` at the first ask: the runners' count filters them and the ranking's offer
    // sorts them.
    pub fn open_repairs(&self, open: impl FnOnce() -> Vec<Repair>) -> &[Repair] {
        self.open.get_or_init(open)
    }

    // The lane's log as its Stop rules read it: [`Reading::lane`], whose lines (a token of [`LANE_READ`]) hold every one of
    // [`LANE_RULES`]', so the rules and the ranking share one parse of one kept reading.
    #[must_use]
    pub fn lane_read(&self) -> &[Value] {
        self.lane()
    }

    // The pool's log as the lane's Stop rules read it: [`Reading::pool`], its `done` lines; the rules' hand-ins and their kinds are
    // [`Reading::done_lines`]'.
    #[must_use]
    pub fn pool_read(&self) -> &[Value] {
        self.pool()
    }

    // Whether the lane's log holds any line, which the Stop asks where no hand-in starts the runner ([`super::holds_at`]): asked of
    // [`Reading::lane`], and of the whole log only where none of its lines is a reader's.
    #[must_use]
    pub fn lane_has_lines(&self) -> bool {
        !self.lane().is_empty() || !lines_of(&lane_dir(&self.common).join(LANE_LOG)).is_empty()
    }
}

// The lane log's lines a reading's readers read, a superset by quoted text: [`LANE_RULES`]' and the ranking's - the runner's owed
// and linted repairs (`repair`, `repairs::runner`), a taking's conflict (`take-main`, `repairs::staged`), a revert's changes
// (`with`, `staged::revert_of`), a fold (`into`, `repairs::folded`), the run list's dispatches and their ends (`run-dispatch`,
// `run-ended`, `silent::repairs_sent`: they name their repair in `task` alone) and a run-list task held off as too early
// (`run-early`, the queue crate's `policy::early`). A fixup, an arbiter's `stop` and a reviewed `owed` line carry their `batch`.
// Read by none through a reading, and so not kept, a large part of the log: the correctness tier's `run` and `moved` (whose last
// the heartbeat reads from the log itself), `rebuilt`, the runner's own `start` and `stop`, `knob`, an `owed` line naming no batch
// or repair.
pub const LANE_READ: [&str; 14] = [
    "\"batch\"",
    "\"changes\"",
    "\"set\"",
    "\"landed\"",
    "\"ejected\"",
    "\"change\"",
    "\"heartbeat\"",
    "\"repair\"",
    "\"take-main\"",
    "\"with\"",
    "\"into\"",
    "\"run-dispatch\"",
    "\"run-ended\"",
    "\"run-early\"",
];

// The pool log's lines a reading's readers read: the `done` lines (the ranking's reads, the offer's answers) and the moots the
// ranking reads (`moot`, [`crate::lane_log::moots`]). The hand-ins and the lines that settle their kinds (`take`, `make`, `adopt`,
// `brief`) are folded apart ([`Reading::done_lines`]); read by none: `lane`, `release` and the refusals.
pub const POOL_READ: [&str; 2] = ["\"done\"", "\"moot\""];

// The lane log's lines the Stop's rules read, a superset by quoted text: the batches (a line carrying `batch`,
// [`crate::lane_log::batches`]), the lines naming a commit ([`crate::lane_log::Mentions`]' keys `changes`, `set`, `landed`,
// `ejected` and `change`: the lane's hand-ins, their `landed` and `eject` lines) and the heartbeat's said lines
// ([`super::heartbeat::Quiet::said`], `why` `heartbeat`). The owed dispatch reads its batch's lines. A line of none of these
// (the correctness tier's `run`, `moved`, `rebuilt`, the runner's `start` and `stop`, `knob`) is read by no rule of the Stop
// through the reading; the heartbeat reads the last `moved` line from the log itself.
pub const LANE_RULES: [&str; 7] = [
    "\"batch\"",
    "\"changes\"",
    "\"set\"",
    "\"landed\"",
    "\"ejected\"",
    "\"change\"",
    "\"heartbeat\"",
];

#[cfg(test)]
mod tests;
