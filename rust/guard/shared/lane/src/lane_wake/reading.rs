// ONE READING OF THE LANE A STOP (feature 470 T141): the lane's log, the pool's log and the hand-ins waiting on the lane, each read
// at its first use and kept for the rest of the Stop. WHY: the pool-idle Stop's lane and hold rules asked the owed dispatch
// ([`super::owed`]), the heartbeat's stall ([`super::heartbeat`]), what the lane holds ([`super::holds`]) and the standing hold
// ([`crate::lane_hold::standing`]) one after another, and each parsed the lane's log (9,677 lines on 2026-12-05) and the pool's log
// again: 6 parses of the one and 3 of the other where a stall and a hold stood, 424M of a 1.08G-instruction Stop with neither
// (callgrind, 2026-12-05). 470 T143 shares it with the full rule's and the idle rule's count of the runners' trees
// ([`l7r_queue::builder_queue::repairs::runner_held_in`]), which parsed the lane's log twice more and the pool's once a call (654M of
// a 913M-instruction Stop). A reading is a Stop's alone: a long-lived process makes a new one, so nothing it keeps grows stale.
// GUARD_EDIT_OK: feature 470 T143 - the pool's log kept in the Stop's one reading, for the runners' trees' count

use std::borrow::Cow; // GUARD_EDIT_OK: 477 T323 - the runners' repairs lent or made
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc; // GUARD_EDIT_OK: feature 477 T265 - the batches' cell shared with the ranking's reads
use std::sync::Arc;

use serde_json::Value;

use super::POOL_LOG;
use crate::lane_log::kept::lines_kept; // GUARD_EDIT_OK: 477 T371 - the read lines kept by the logs' growth
use crate::lane_log::{DoneLines, DONE_LINES_READ}; // GUARD_EDIT_OK: 477 T377
use crate::repair_type::Repair;
use l7r_base::kept_file::folded; // GUARD_EDIT_OK: 477 T377 - the pool's done lines folded by its growth
use l7r_base::names::{lane_dir, LANE_LOG};

// GUARD_EDIT_OK: 477 T377 - the done lines' fold's name, its version with it
// The name the pool's [`DoneLines`] fold is kept under: a change to its shape or its reading bumps the number, and every kept
// fold is folded afresh.
// 499 T81: 2, the repair each tree's brief names folded too
const DONE_LINES_FOLD: &str = "done-lines-2";
use crate::lane_log::{lines_of, Batch, HandIn}; // GUARD_EDIT_OK: feature 477 T257 - the lane's batches kept once a Stop

// The lane under one git common directory, read once: its log, the pool's log and its waiting hand-ins, each at its first use.
#[derive(Debug)]
pub struct Reading {
    common: PathBuf,
    lane: OnceCell<Arc<Vec<Value>>>,
    pool: OnceCell<Arc<Vec<Value>>>,
    waiting: OnceCell<Vec<HandIn>>,
    // GUARD_EDIT_OK: feature 477 T257 - the lane's batches kept once a Stop
    // GUARD_EDIT_OK: feature 477 T265 - shared with the ranking's reads, whose lane waits formed them again
    batches: Rc<OnceCell<Vec<Batch>>>,
    hand_ins: OnceCell<Vec<HandIn>>, // GUARD_EDIT_OK: feature 477 T257 - the pool's hand-ins kept once a Stop
    // GUARD_EDIT_OK: 477 T377 - the pool's done lines folded by its growth, the hand-ins and the fix-ups read from one fold
    done_lines: OnceCell<DoneLines>,
    // GUARD_EDIT_OK: feature 477 T265 - the repairs the lane's runner owns, read once a Stop
    owned: OnceCell<Vec<(String, &'static str)>>,
    // GUARD_EDIT_OK: 477 T323 - the runners' open repairs kept with the held trees' features they were asked for
    runners: OnceCell<(BTreeSet<String>, Vec<Repair>)>,
    repairs: OnceCell<Vec<Value>>, // GUARD_EDIT_OK: 477 T323 - the repairs ledger parsed once a Stop
    open: OnceCell<Vec<Repair>>,
    // GUARD_EDIT_OK: feature 477 T249 - the waiting hand-ins origin/main holds, asked once a Stop in two spawns
    on_main: OnceCell<HashSet<String>>,
    // GUARD_EDIT_OK: feature 477 T744 - the waiting hand-ins develop holds, the heartbeat's work asked of develop
    on_develop: OnceCell<HashSet<String>>,
}

impl Reading {
    // The reading of the lane under the git common directory `common`; nothing is read until asked.
    #[must_use]
    pub fn new(common: PathBuf) -> Self {
        Self {
            common,
            lane: OnceCell::new(),
            pool: OnceCell::new(),
            waiting: OnceCell::new(),
            batches: Rc::default(), // GUARD_EDIT_OK: feature 477 T265 - the lane's batches kept once a Stop, shared
            hand_ins: OnceCell::new(), // GUARD_EDIT_OK: feature 477 T257 - the pool's hand-ins kept once a Stop
            done_lines: OnceCell::new(), // GUARD_EDIT_OK: 477 T377
            owned: OnceCell::new(), // GUARD_EDIT_OK: feature 477 T265 - the runner's repairs kept once a Stop
            runners: OnceCell::new(),
            repairs: OnceCell::new(), // GUARD_EDIT_OK: 477 T323 - the ledger parsed once a Stop
            open: OnceCell::new(),
            on_main: OnceCell::new(),
            on_develop: OnceCell::new(), // GUARD_EDIT_OK: feature 477 T744
        }
    }

    // The git common directory read.
    #[must_use]
    pub fn common(&self) -> &Path {
        &self.common
    }

    // GUARD_EDIT_OK: 477 T371 - a slow guard: the logs' lines a reader of the reading reads, kept by the logs' growth
    // The lane's log as every reader of this reading reads it, parsed at the first ask: its lines holding a token of
    // [`LANE_READ`], kept by the log's growth ([`crate::lane_log::kept`], 477 T371).
    #[must_use]
    pub fn lane(&self) -> &[Value] {
        self.lane.get_or_init(|| {
            Arc::new(lines_kept(
                &lane_dir(&self.common).join(LANE_LOG),
                &self.common,
                &LANE_READ,
            ))
        })
    }

    // The pool's log as every reader of this reading reads it, parsed at the first ask (470 T143): its lines holding a token of
    // [`POOL_READ`], kept by the log's growth (477 T371).
    #[must_use]
    pub fn pool(&self) -> &[Value] {
        self.pool.get_or_init(|| {
            Arc::new(lines_kept(
                &self.common.join(POOL_LOG),
                &self.common,
                &POOL_READ,
            ))
        })
    }

    // The lane's log and the pool's, parsed at the first ask, shared with the ranking's reads (470 T148:
    // [`l7r_queue::builder_queue::Reads`] parsed both again beside this reading, 905M of a 1.79G-instruction Stop).
    #[must_use]
    pub fn logs(&self) -> (Arc<Vec<Value>>, Arc<Vec<Value>>) {
        let _ = (self.lane(), self.pool());
        let shared = |c: &OnceCell<Arc<Vec<Value>>>| c.get().cloned().unwrap_or_default();
        (shared(&self.lane), shared(&self.pool))
    }

    // GUARD_EDIT_OK: feature 477 T257 - the lane's batches formed once a Stop, the owed dispatch, the stall and the holds alike
    // The lane's batches ([`crate::lane_log::batches`]), formed at the first ask (477 T257): the owed dispatch, the heartbeat's
    // stall and what the lane holds each formed them again, 53M a time of a 2.42G-instruction pool-idle Stop (callgrind 2026-12-09).
    #[must_use]
    pub fn batches(&self) -> &[Batch] {
        self.batches
            .get_or_init(|| crate::lane_log::batches(self.lane_read())) // GUARD_EDIT_OK: 477 T356 - every batch line is a rule's
    }

    // GUARD_EDIT_OK: feature 477 T265 - the batches' cell handed to the ranking's reads, formed once between them
    // The cell [`Reading::batches`] forms the lane's batches in, shared (477 T265): the ranking's reads
    // ([`l7r_queue::builder_queue::facts::Reads`]) form them there for its lane waits, where each wait formed them again beside this
    // reading, 37M a time of a 1.76G-instruction pool-idle Stop (callgrind 2026-12-09). Whichever asks first forms them, over the
    // one lane's log both hold.
    #[must_use]
    pub fn batches_cell(&self) -> Rc<OnceCell<Vec<Batch>>> {
        Rc::clone(&self.batches)
    }

    // GUARD_EDIT_OK: feature 477 T265 - the runner's repairs kept once a Stop
    // The repairs the lane's runner owns, each with why, made by `read` at the first ask
    // ([`l7r_queue::builder_queue::repairs::runner_owned_read`], 477 T265).
    pub fn runner_owned(
        &self,
        read: impl FnOnce() -> Vec<(String, &'static str)>,
    ) -> &[(String, &'static str)] {
        self.owned.get_or_init(read)
    }

    // The hand-ins waiting on the lane, `origin/main` not asked ([`super::waiting`]), assembled at the first ask.
    #[must_use]
    pub fn waiting(&self) -> &[HandIn] {
        self.waiting
            // GUARD_EDIT_OK: feature 477 T356 - over the rules' lines and the reading's own batches
            .get_or_init(|| super::waiting_over(self, self.hand_ins()))
    }

    // GUARD_EDIT_OK: feature 477 T257 - the pool's hand-ins read once a Stop, the waiting ones and the ranking's alike
    // The pool's hand-ins ([`crate::lane_log::hand_ins`]), read at the first ask (477 T257): the waiting hand-ins and the ranking's
    // reads ([`l7r_queue::builder_queue::Reads`]) each read them again, 41M a time of a 2.42G-instruction pool-idle Stop (callgrind
    // 2026-12-09).
    #[must_use]
    pub fn hand_ins(&self) -> &[HandIn] {
        // GUARD_EDIT_OK: 477 T377 - read from the pool's done lines folded by its growth
        self.hand_ins
            .get_or_init(|| self.done_lines().hand_ins(false))
    }

    // GUARD_EDIT_OK: 477 T377 - a slow guard: the pool's done lines folded by its growth, never parsed whole again
    // The pool's `done` lines and the briefs' kinds ([`DoneLines`]), folded over only the lines appended since the last reading
    // ([`l7r_base::kept_file::folded`], 477 T377) at the first ask: the hand-ins and the owed tick's fix-ups are read from it.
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

    // Whether `origin/main` holds the waiting hand-in commit `commit` by ancestry (477 T249): every waiting one asked at the first
    // ask, in two git spawns ([`super::ancestry::contained`]), where what the lane holds and the heartbeat's stall each spawned one
    // `merge-base --is-ancestor` a hand-in.
    #[must_use]
    pub fn on_main(&self, commit: &str) -> bool {
        self.on_main
            .get_or_init(|| {
                let waiting = self.waiting().iter().map(|h| h.commit.as_str());
                super::ancestry::contained(&self.common, waiting, super::heartbeat::MAIN)
            })
            .contains(commit)
    }

    // GUARD_EDIT_OK: feature 477 T744 - the heartbeat's waiting work is what develop lacks, not what origin/main lacks
    // Whether `develop` holds the waiting hand-in commit `commit` by ancestry (477 T744: work need only reach `develop`), asked of
    // every waiting one at the first ask as [`Self::on_main`] asks of main.
    #[must_use]
    pub fn on_develop(&self, commit: &str) -> bool {
        self.on_develop
            .get_or_init(|| {
                let waiting = self.waiting().iter().map(|h| h.commit.as_str());
                super::ancestry::contained(&self.common, waiting, super::heartbeat::DEVELOP)
            })
            .contains(commit)
    }

    // GUARD_EDIT_OK: 477 T323 - the runners' open repairs asked for the held trees' features, kept with them
    // The open repairs the lane's runners own that a tree of a feature of `keys` could hold, made by `open` at the first ask
    // ([`l7r_queue::builder_queue::repairs::runner_held_in`], 470 T143) and lent while a later ask's features are among the first's;
    // made again, unkept, for one asking another (477 T323: `open` reads only the entries those features could hold).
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

    // GUARD_EDIT_OK: 477 T323 - the repairs ledger parsed once a Stop, the runners' count and the offer alike
    // The lane's repairs ledger (`repairs.jsonl`), parsed at the first ask (477 T323): the runners' count reads the entries its
    // held trees could hold, the ranking's offer every one.
    #[must_use]
    pub fn repairs(&self) -> &[Value] {
        self.repairs
            .get_or_init(|| lines_of(&lane_dir(&self.common).join(crate::repair_type::FILE)))
    }

    // GUARD_EDIT_OK: feature 470 T149 - the lane's open repairs built once a Stop, the runners' count and the ranking's offer alike
    // The lane's open repairs, every one, made by `open` at the first ask (470 T149): the runners' count filters them and the
    // ranking's offer sorts them, where each built them again (208M and 203M of a 1.48G-instruction Stop, callgrind 2026-12-05).
    pub fn open_repairs(&self, open: impl FnOnce() -> Vec<Repair>) -> &[Repair] {
        self.open.get_or_init(open)
    }

    // GUARD_EDIT_OK: feature 477 T356 - a slow guard: the lane and hold rules parse only the lines they read
    // GUARD_EDIT_OK: 477 T371 - one parse of the read lines for the rules and the ranking alike, kept by the log's growth
    // The lane's log as its Stop rules read it (477 T356): [`Reading::lane`], whose lines (a token of [`LANE_READ`]) hold every one
    // of [`LANE_RULES`]', so the rules and the ranking share one parse of one kept reading (477 T371). WHY: a Stop with no tree free
    // asks the lane and hold rules alone, and parsing the whole 6 MB log was most of its 697M instructions (callgrind 2026-12-10).
    #[must_use]
    pub fn lane_read(&self) -> &[Value] {
        self.lane()
    }

    // GUARD_EDIT_OK: 477 T377 - the rules' hand-ins read from the done lines' fold
    // The pool's log as the lane's Stop rules read it (477 T356): [`Reading::pool`], its `done` lines; the rules' hand-ins and
    // their kinds are [`Reading::done_lines`]' (477 T377).
    #[must_use]
    pub fn pool_read(&self) -> &[Value] {
        self.pool()
    }

    // Whether the lane's log holds any line (what the lane holds in phase 1 asks): asked of [`Reading::lane`], and of the whole log
    // only where none of its lines is a reader's.
    #[must_use]
    pub fn lane_has_lines(&self) -> bool {
        !self.lane().is_empty() || !lines_of(&lane_dir(&self.common).join(LANE_LOG)).is_empty()
    }
}

// GUARD_EDIT_OK: 477 T371 - the tokens of the lines every reader of a reading reads, the ranking's beside the rules'
// THE LANE LOG'S LINES A READING'S READERS READ (477 T371), a superset by quoted text: [`LANE_RULES`]' and the ranking's - the
// runner's owed and linted repairs (`repair`, `repairs::runner`), a taking's conflict (`take-main`, `repairs::staged`), a revert's
// changes (`with`, `staged::revert_of`), a fold (`into`, `repairs::folded`) and the run list's dispatches and their ends
// (`run-dispatch`, `run-ended`, `silent::repairs_sent`, 497 T40: they name their repair in `task` alone) and a run-list task held
// off as too early (`run-early`, the queue crate's `policy::early`, 499 T73). A fixup, an arbiter's `stop` and a reviewed `owed`
// line carry their `batch`. Read by none: the correctness tier's `run` and `moved`, `rebuilt`, the runner's own `start` and
// `stop`, `knob`, an `owed` line naming no batch or repair (about 44% of the log's bytes on 2026-12-10).
// GUARD_EDIT_OK: feature 499 T73 - the run-early holds read by the ranking from the one reading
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

// GUARD_EDIT_OK: 477 T377 - the briefs' kinds folded with the hand-ins, so no reading parses a take, make, adopt or brief line
// THE POOL LOG'S LINES A READING'S READERS READ (477 T371, T377): the `done` lines (the ranking's reads, the offer's answers) and
// the moots the ranking reads (`moot`, [`crate::lane_log::moots`]). The hand-ins and the lines that settle their kinds (`take`,
// `make`, `adopt`, `brief`) are folded apart ([`Reading::done_lines`]); read by none: `prewarm`, `lane`, `release` and the
// refusals.
pub const POOL_READ: [&str; 2] = ["\"done\"", "\"moot\""];

// GUARD_EDIT_OK: feature 477 T356 - the tokens of the lines the lane and hold rules read
// THE LANE LOG'S LINES THE STOP'S RULES READ (477 T356), a superset by quoted text: the batches (a line carrying `batch`,
// [`crate::lane_log::batches`]), the lines naming a commit ([`crate::lane_log::Mentions`]' keys `changes`, `set`, `landed`,
// `ejected` and `change`: the lane's hand-ins, their `landed` and `eject` lines) and the heartbeat's said lines
// ([`super::heartbeat::Quiet::said`], `why` `heartbeat`). The owed dispatch reads its batch's lines. A line of none of these
// (the correctness tier's `run`, `moved`, `rebuilt`, the runner's `start` and `stop`, `knob`) is read by no rule of the Stop.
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
