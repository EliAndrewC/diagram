// WHY PROMOTION IS STUCK, AND WHERE ITS REPAIR STANDS (470 T130; the GM 2026-12-05: "If it's different things, then I probably
// would want to see that"; the format the coordinator relayed the same day): a stuck promotion reads `(stuck - <cause>: <repair
// state>)`, from the snapshot's `owed` lines, the repair entry each names (`repairs.jsonl`), the take-main line, the pool's log
// and the registry - files and refs alone, never `ps` or `/proc`. THE CAUSES, each with what clears it:
//
// - `main merge red` - the merge that took main into `staging` fails the checks (`lane_tier/src/snapshot/red.rs`'s `main_red`: its `integrate`
//   entry `why` `main`);
// - `main conflict` - main's merge into `staging` conflicts (`land`'s `take_main`: its `take-main` line names a `conflict`, its
//   entry `why` `main`). It holds no snapshot - the tier goes on over `staging` without main - so it stands until `staging` holds
//   that tip of main, or a later tip merges clean (a `take-main` line with `to`). NEVER SAID AS PROMOTION STUCK (494 T60): it is a part
//   of the line by itself, `main change waiting on r635 (running)`, but VALIDATION's cause while the lane declines to form a batch for
//   that main ([`Conflict`], 497 T31), the stage it holds. WHY: on 2026-12-19 `stuck - main conflict: r635 running` told the GM for 80
//   minutes that promotion was blocked by it, while promotion went on;
// - `revert failed` - the change the red was placed on cannot be reverted (`eject_revert`'s `cannot`: its entry `why` `revert`);
// - `revert too wide, fix on top` - its stacked revert would reach past its change's own files (477 T587, `eject_revert`'s `on_top`:
//   its entry `why` `on-top`), so nothing is reverted and the red is fixed on top of `staging`;
// - `develop red` - `develop` red alone, no change to blame (`lane_tier/src/snapshot/red.rs` step 4: its entry `why` `develop`);
//
//   each of these five CLEARED AUTOMATICALLY at `lane-dispatch=runner`: the repair is owed through the tier's repair builder
//   (`dispatch::builder::tier::owe`), started headless by the tier's runner (468 T98, 468 T150), whose hand-in moves `staging`, and
//   the next snapshot runs it (at `session`, the coordinator briefs it). Where that builder ends with nothing handed in, the runner
//   wakes the coordinator (`tier::wake`), and nothing more is automatic;
// - `task ID clash` - the snapshot puts a task id on a second task line (464 T131, `snapshot::TAKEN`): NOTHING CLEARS IT
//   AUTOMATICALLY - its owed line alerts the coordinator, who removes the second line and runs `make file-staged`;
// - `can't eject` - the bisection ends on an earlier ejection or its revert (468 T76, `lane_tier/src/snapshot/red/stuck.rs`: its owed line's
//   `stuck` or `sources`; not in the GM's four, kept so it is not read as no cause): the round arbiter is asked once; NOTHING
//   CLEARS IT AUTOMATICALLY but a fix on `staging` whose snapshot runs green through it.
//
// A STANDING WAIT IS A CAUSE TOO (494 T52, `waits.rs`): `ejected change` - a hand-in on `staging` was built on a change ejected since, and
// promotion is held for that change's repair; cleared by the repair's hand-in.
//
// THE REPAIR STATE ([`Repairs::state`]), the newest of the repair's own lines deciding: `r<n> handed in` (a `done` line of the
// pool's log answers it, `repair_of`: on `staging`, waiting for the next snapshot), `r<n> ended, coordinator alerted` (the lane's
// `woke` move for it: its builder ended with nothing handed in), `r<n> running` (a `brief` line naming it, its tree still held in
// the registry; the tree unnamed since 489 T72, the GM 2026-12-18: "I don't need to see which builder something is running in"), else `r<n> queued` (filed, no builder started). The clash reads `coordinator alerted` and the bisection's
// end `arbiter asked`, having no repair.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_base::builder_pool;
use l7r_lane::lane_log::promotion;
use serde_json::Value;

use super::format::Value as Field;

// The `why` of an `eject` line that ejected nothing: a revert that could not be made (`eject_revert`'s `cannot`).
pub(super) const NO_REVERT: &str = "revert";

// A taking of main in conflict, by whether it holds validation (497 T31): validation's cause, or the line's own part - the repair
// it waits on where one is named; the format's words around them (499 T44).
pub(super) enum Conflict {
    HoldsValidation(Held),
    MainWaits(Option<Repair>),
}

// A repair and its state as fields (499 T44): `r635` and `running`, `queued`, `handed in` or `ended, coordinator alerted`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Repair {
    pub(super) id: String,
    pub(super) state: &'static str,
}

// What holds a stage's queue, as fields (499 T44): its cause - `ejected change`, `main conflict` - and the repair it waits on, or
// what stands in for one (`arbiter asked`), where there is either.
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

    // One of `promoting_causes`: `c.cause`, `c.repair`, `c.state` in the template (502 T02).
    pub(super) fn value(self) -> Field {
        Field::from_pairs(["cause", "repair", "state"].into_iter().zip(self.parts()))
    }
}

// What a stuck cause's repair state is read from, each file read once and only where a cause needs it.
pub(super) struct Repairs<'a> {
    common: &'a Path,
    entries: Option<Vec<Value>>,
    pool: Option<Vec<Value>>,
    lane: Option<Vec<Value>>,
    // The repairs read as running (489 T87): the line's head marks none of their builders.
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

    // Repair `repair` and its state as fields ([`Repair`]).
    pub(super) fn repair(&mut self, repair: &str) -> Repair {
        Repair {
            id: repair.to_owned(),
            state: self.status(repair),
        }
    }

    // Repair `repair`'s state (the module's doc), its words alone.
    fn status(&mut self, repair: &str) -> &'static str {
        let common = self.common;
        let pool = self
            .pool
            .get_or_insert_with(|| crate::log::pool(common).to_vec());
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
            .get_or_insert_with(|| crate::log::read(common).to_vec());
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

    // The cause of owed line `x` with its repair state (the module's doc): none for a line naming nothing this reads. A red filed
    // twice (468 T141, the line's `duplicate_of`) is its first repair's, the one a builder works (489 T87).
    pub(super) fn cause(&mut self, x: &Value) -> Option<Held> {
        if x["why"] == crate::tier::TAKEN {
            return Some(Held::on("task ID clash", "coordinator alerted"));
        }
        if x["stuck"].is_string() || x["sources"].is_array() {
            return Some(Held::on("can't eject", "arbiter asked"));
        }
        let repair = x["duplicate_of"].as_str().or(x["repair"].as_str())?;
        let cause = match self.why(repair)?.as_str() {
            "main" => "main merge red",
            w if w == crate::tier::DEVELOP_RED => "develop red",
            w if w == l7r_queue::builder_queue::repairs::staged::WHY_HAND_INS => "hand-ins red",
            NO_REVERT => "revert failed",
            w if w == l7r_queue::builder_queue::repairs::staged::WHY_ON_TOP => {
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

    // THE CAUSE OF A WAIT that holds promotion (494 T52, `waits.rs`), `v` its line: `ejected change` and its repair, or the round
    // arbiter asked where the ejection named no repair - fields the format says as `ejected change: r634 running` (499 T44).
    pub(super) fn waited(&mut self, v: &Value) -> Held {
        let repair = v["repair"].as_str().filter(|r| !r.is_empty());
        Held {
            cause: "ejected change",
            state: repair.is_none().then_some("arbiter asked"),
            repair: repair.map(|r| self.repair(r)),
        }
    }

    // A TAKING OF MAIN IN CONFLICT that stands (the module's doc): `main conflict` and its repair where it holds validation, else
    // the repair alone for `main change waiting on ...` (fields, 499 T44), from `lines` (the lane's log, newest first) and `staging` read from `cwd`;
    // none where the newest `take-main` line names no conflict or `staging` holds that tip of main.
    pub(super) fn conflict(&mut self, lines: &[&str], cwd: &Path) -> Option<Conflict> {
        let v = lines
            .iter()
            .filter(|l| l.contains("\"event\":\"take-main\""))
            .find_map(|l| serde_json::from_str::<Value>(l).ok())?;
        let main = v["main"].as_str().filter(|_| v["conflict"].is_array())?;
        if crate::git::git(cwd, &["merge-base", "--is-ancestor", main, "staging"]).is_some() {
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
