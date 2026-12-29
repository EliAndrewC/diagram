// Why promotion is stuck and where its repair stands, `stuck - <cause>: <repair state>`, so that the reader sees what it waits
// for and whether anyone is on it. It is read from the snapshot's `owed` lines, the repair that each names, the `take-main` line,
// the runner's `woke` lines, the pool's log and the registry of the trees; from files and refs alone, never `ps`.
//
// The causes, with what clears each:
//
// - `main merge red`: the merge that took main into `staging` fails the checks (`main_red` in
//   `rust/gate/crates/lane_tier/src/snapshot/red.rs`).
// - `hand-ins red`: a red that remains beside a red merge of main and is not the merge's own (`red/hand_ins.rs` there).
// - `develop red`: `develop` is red by itself, with no change to blame.
// - `revert failed`: the change that the red was placed on could not be reverted (`cannot` in
//   `rust/gate/crates/land_carry/src/eject_revert.rs`).
// - `revert too wide, fix on top`: its revert would have reached past the change's own files (`on_top` there), so nothing is
//   reverted and the red is fixed on top of `staging`.
// - `red left on staging`: the tripwire holds the change for the round arbiter, and nothing was reverted for either reason above.
// - `main conflict`: main does not merge into `staging` (`rust/gate/crates/land_carry/src/take_main.rs`). It holds no snapshot,
//   since the tier goes on over `staging` without main, so it is never said as promotion's cause ([`Conflict`]). It stands until
//   `staging` holds that tip of main or a later tip merges clean.
// - `task ID clash`: the snapshot puts a task id on a second task line. Nothing clears it automatically: the coordinator removes
//   the second line and runs `make file-staged`.
// - `closing owed`: the snapshot closes a feature that owes its report or another thing closing owes
//   (`rust/gate/crates/lane_tier/src/snapshot/closes.rs`). Nothing clears it automatically: the coordinator pays it and runs
//   `make file-staged`.
// - `can't eject`: the bisection ends on an earlier ejection or on its revert (`red/stuck.rs` there). The round arbiter is asked
//   once, and nothing clears it automatically but a fix on `staging` whose snapshot runs green.
// - `ejected change`: a hand-in on `staging` was built on a change that has been ejected since, or is itself a red change that
//   could not be reverted ([`super::waits`]). The repair's hand-in clears it.
//
// The first six wait for a repair. With `lane-dispatch` at `runner`, the tier's runner starts its builder, whose hand-in moves
// `staging`, and the next snapshot runs it; at `session` the coordinator briefs it. A builder that ends with nothing handed in
// wakes the coordinator, and nothing more happens automatically.
//
// A repair's state ([`Repairs::state`]) is what the newest of its own lines says: `handed in`, `ended, coordinator alerted` (its
// builder ended with nothing handed in), `running` (it was briefed and its tree is still held), else `queued`.

use std::collections::BTreeSet;
use std::path::Path;

use karo_lane::lane_log::kept::lines_kept;
use karo_lane::lane_log::promotion;
use karo_text::builder_pool;
use serde_json::Value;

use super::format::Value as Field;
use crate::asks::Asks;

// The `why` of an `eject` line that ejected nothing, its revert having failed, or not made because it would reach past the
// change's own files.
pub(super) const NO_REVERT: &str = "revert";

// A conflict of main's merge into `staging`, by whether validation waits for it: validation's cause, or a part of the line by
// itself, with the repair it waits on where one is named. Said as promotion's cause, it would tell the reader that promotion was
// blocked while it went on.
pub(super) enum Conflict {
    HoldsValidation(Held),
    MainWaits(Option<Repair>),
}

// A repair and its state: `r635` and `running`, `queued`, `handed in` or `ended, coordinator alerted`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Repair {
    pub(super) id: String,
    pub(super) state: &'static str,
}

// What holds a stage's queue: its cause and the repair it waits on, or what stands in for one (`arbiter asked`), where there is
// either.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Held {
    pub(super) cause: &'static str,
    pub(super) repair: Option<Repair>,
    pub(super) state: Option<&'static str>,
}

impl Held {
    // A cause that waits on `state`, no repair filed for it.
    fn on(cause: &'static str, state: &'static str) -> Self {
        Self {
            cause,
            repair: None,
            state: Some(state),
        }
    }

    // The three as the template's values, the repair or the state empty where there is none.
    pub(super) fn parts(self) -> [Field; 3] {
        let (id, state) = match self.repair {
            Some(r) => (r.id, r.state),
            None => (String::new(), self.state.unwrap_or_default()),
        };
        [Field::from(self.cause), Field::from(id), Field::from(state)]
    }

    // One of `promoting_causes`: `c.cause`, `c.repair` and `c.state` in the template.
    pub(super) fn value(self) -> Field {
        Field::from_pairs(["cause", "repair", "state"].into_iter().zip(self.parts()))
    }
}

// The lines a repair's state is read from, by a text each holds: of the pool's log its briefs and the hand-ins that answer it, of the
// lane's the moves that said its builder ended.
const REPAIR_READ: [&str; 2] = ["\"repair\"", "\"repair_of\""];
const WOKE_READ: [&str; 1] = ["\"woke\""];

// What a stuck cause's repair state is read from, each file read once and only where a cause needs it.
pub(super) struct Repairs<'a> {
    common: &'a Path,
    entries: Option<Vec<Value>>,
    pool: Option<Vec<Value>>,
    lane: Option<Vec<Value>>,
    // The repairs read as running, whose builders the line's head leaves out.
    pub(super) running: BTreeSet<String>,
}

impl<'a> Repairs<'a> {
    pub(super) fn new(common: &'a Path) -> Self {
        Self {
            common,
            entries: None,
            pool: None,
            lane: None,
            running: BTreeSet::new(),
        }
    }

    fn entries(&mut self) -> &[Value] {
        let common = self.common;
        self.entries
            .get_or_insert_with(|| crate::repairs::read(common))
    }

    // The `why` of repair `repair`'s entry; none where no entry holds it.
    fn why(&mut self, repair: &str) -> Option<String> {
        let e = self
            .entries()
            .iter()
            .rev()
            .find(|e| e["repair"] == repair)?;
        e["why"].as_str().map(str::to_owned)
    }

    // Repair `repair` with its state, as one phrase: `r634 running`.
    pub(super) fn state(&mut self, repair: &str) -> String {
        format!("{repair} {}", self.status(repair))
    }

    // Repair `repair` with its state.
    pub(super) fn repair(&mut self, repair: &str) -> Repair {
        Repair {
            id: repair.to_owned(),
            state: self.status(repair),
        }
    }

    // Repair `repair`'s state alone.
    fn status(&mut self, repair: &str) -> &'static str {
        let common = self.common;
        let pool = self.pool.get_or_insert_with(|| {
            let log = common.join(karo_text::names::POOL_LOG);
            lines_kept(&log, common, &REPAIR_READ)
        });
        // the newest of its own lines: (utc, what, tree)
        let mut newest: Option<(String, &str, String)> = None;
        let mut see = |utc: &Value, what: &'static str, tree: &Value| {
            let utc = utc.as_str().unwrap_or_default().to_owned();
            if newest.as_ref().is_none_or(|(u, _, _)| utc >= *u) {
                newest = Some((utc, what, tree.as_str().unwrap_or_default().to_owned()));
            }
        };
        for l in pool.iter() {
            if l["event"] == "brief" && l["repair"] == repair {
                see(&l["utc"], "brief", &l["tree"]);
            } else if l["event"] == "done" && l["repair_of"] == repair {
                see(&l["utc"], "done", &Value::Null);
            }
        }
        let lane = self
            .lane
            .get_or_insert_with(|| lines_kept(&crate::log::path(common), common, &WOKE_READ));
        for l in lane.iter() {
            if l["event"] == crate::moves::MOVE
                && l["move"] == crate::dispatch::WOKE
                && l["repair"] == repair
            {
                see(&l["utc"], "woke", &Value::Null);
            }
        }
        match newest {
            Some((_, "done", _)) => "handed in",
            Some((_, "woke", _)) => "ended, coordinator alerted",
            Some((_, _, tree)) if held(common, &tree) => {
                self.running.insert(repair.to_owned());
                "running"
            }
            _ => "queued",
        }
    }

    // The cause of owed line `x` with its repair's state; none for a line that names nothing this reads. Where the red was filed
    // twice (`duplicate_of`), the repair is the first one, which a builder works on.
    pub(super) fn cause(&mut self, x: &Value) -> Option<Held> {
        if x["why"] == crate::tier::TAKEN {
            return Some(Held::on("task ID clash", "coordinator alerted"));
        }
        if x["why"] == crate::tier::CLOSES {
            return Some(Held::on("closing owed", "coordinator alerted"));
        }
        if x["stuck"].is_string() || x["sources"].is_array() {
            return Some(Held::on("can't eject", "arbiter asked"));
        }
        // a change the tripwire holds that nothing reverted: no repair is filed until the ruling
        if x["held"].is_string() {
            return Some(Held::on("red left on staging", "arbiter asked"));
        }
        let repair = x["duplicate_of"].as_str().or(x["repair"].as_str())?;
        let cause = match self.why(repair)?.as_str() {
            "main" => "main merge red",
            w if w == crate::tier::DEVELOP_RED => "develop red",
            w if w == karo_queue::builder_queue::repairs::staged::WHY_HAND_INS => "hand-ins red",
            NO_REVERT => "revert failed",
            w if w == karo_queue::builder_queue::repairs::staged::WHY_ON_TOP => {
                "revert too wide, fix on top"
            }
            _ => return None,
        };
        Some(Held {
            cause,
            repair: Some(self.repair(repair)),
            state: None,
        })
    }

    // The tree repair `repair`'s builder works in, where [`Repairs::state`] read it as running.
    pub(super) fn tree(&self, repair: &str) -> Option<String> {
        let pool = self
            .pool
            .as_ref()
            .filter(|_| self.running.contains(repair))?;
        let brief = |l: &&Value| l["event"] == "brief" && l["repair"] == repair;
        pool.iter().rev().find(brief)?["tree"]
            .as_str()
            .map(str::to_owned)
    }

    // The cause of the wait `v` that holds promotion: `ejected change` and its repair, or the round arbiter asked where the
    // ejection named no repair.
    pub(super) fn waited(&mut self, v: &Value) -> Held {
        let repair = v["repair"].as_str().filter(|r| !r.is_empty());
        Held {
            cause: "ejected change",
            state: repair.is_none().then_some("arbiter asked"),
            repair: repair.map(|r| self.repair(r)),
        }
    }

    // The conflict of main's merge that stands, from `lines` (the lane's log, newest first) and `staging` as `asks` gives it.
    // None where the newest `take-main` line names no conflict, or `staging` holds that tip of main by now.
    pub(super) fn conflict(&mut self, lines: &[&str], asks: &dyn Asks) -> Option<Conflict> {
        let v = lines
            .iter()
            .filter(|l| l.contains("\"event\":\"take-main\""))
            .find_map(|l| serde_json::from_str::<Value>(l).ok())?;
        let main = v["main"].as_str().filter(|_| v["conflict"].is_array())?;
        if asks.holds("staging", main) {
            return None;
        }
        let lane = lines
            .iter()
            .filter(|l| {
                ["declines", "batch"]
                    .map(event)
                    .iter()
                    .any(|e| l.contains(e))
            })
            .filter_map(|l| serde_json::from_str::<Value>(l).ok());
        let holds = promotion::declined_for(self.common, lane, main);
        let repair = v["repair"].as_str().map(|r| self.repair(r));
        Some(if holds {
            Conflict::HoldsValidation(Held {
                cause: "main conflict",
                repair,
                state: None,
            })
        } else {
            Conflict::MainWaits(repair)
        })
    }
}

// A log line's `event` field as it is written.
fn event(name: &str) -> String {
    format!("\"event\":\"{name}\"")
}

// Whether the registry under `common` holds `tree` for a task.
fn held(common: &Path, tree: &str) -> bool {
    builder_pool::read(common)
        .iter()
        .any(|t| !t.free() && t.tree == Path::new(tree))
}
