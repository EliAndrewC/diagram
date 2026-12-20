// ONE REPAIR, ONE DISPATCHING PATH (489 T60): the runner starts a lane repair's builder by two paths - the path that filed it (a
// batch's fix-up, `crate::dispatch::builder::owe_with`; the correctness tier's repair, `crate::dispatch::builder::tier::owe`) and
// the run list's sweep ([`super::next`], its resume too), whose walk offers every open repair (477 T482). The walk passes over a
// repair whose `owed` line is moved, but that line is written only once the builder is started, so between the filing and it both
// paths briefed one repair: on 2026-12-18 r621 was briefed by the tier at 15:10:18Z and by the run list at 15:10:21Z into the one
// tree b2, and the launch refused second freed b2 under the first's builder (`super::launch`). Now each path takes the repair's
// TURN ([`turn`]: `flock` on `briefing/repair-<id>.lock` in the agents' directory, beside 477 T611's) from before its brief to
// after its log line, and holding it asks whether the other has started the builder: the sweep by the walk's own rule
// (`repairs::runner_owned`), and where the turn is taken passes the repair over until its next sweep; the filing path by the run
// list's open dispatch of it whose builder lives ([`at_work`]), its `owed` line then naming that builder and written `INFO`, no
// second brief - that builder's end is the run list's to say ([`super::ended`]). A holder that dies gives its turn back.
//
// LABELS: the sweep never waiting, the filing path waiting [`WAIT_S`] at most, then going on (the launch's own refusal, 477 T556,
// still stands behind it) is a DECISION (unmeasured): the sweep comes again in seconds, the filing's line is written once.
//
// THE FILING PATH'S TURN SAYS ITS BRIEF IS UNDER WAY ([`Turn::briefs`], 497 T08): marked as the brief begins, so the tree the brief
// is making ready stands outside the builder count (`l7r_lane::lane_wake::briefing`); the run list's turn is never marked, its
// tree outside the count from its `run-dispatch` move (`silent::repairs_sent`, 497 T40): its brief is an ordinary one, which a mark
// would refuse as the runner's (`repair_of.rs`'s `one_builder`). The mark is cleared as the turn is let go, and as one is taken after a holder that was killed.

use std::fs::File;
use std::io::Write as _;
use std::path::Path;

pub use l7r_lane::lane_wake::briefing::path;
use l7r_lane::lane_wake::{briefing, INFO};
use serde_json::{json, Value};

use crate::dispatch::builder::FIELD;
use crate::log;

// GUESS knob: the seconds the path that filed a repair waits for the run list's dispatch of it under way; r621's two, brief to
// launch, took 15 s and 12 s.
// PROCESS: GUESS
pub const WAIT_S: f64 = 120.0;

// A repair's turn, let go when dropped; holding nothing where its lock could not be asked (the dispatch then goes on as before).
#[derive(Debug)]
pub struct Turn(Option<File>);

impl Turn {
    // This turn's holder, the path that filed the repair, begins its brief now; a mark that cannot be written leaves the tree
    // counted, as before 497 T08.
    pub fn briefs(&self) {
        if let Some(mut f) = self.0.as_ref() {
            let _ = f.write_all(briefing::MARK.as_bytes());
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        // let go by `flock -u`, not the close: a child another thread forks holds a copy of the descriptor (461 T14)
        if let Some(f) = &self.0 {
            let _ = f.set_len(0);
            let _ = l7r_base::tool::flock(f, "-u");
        }
    }
}

// Repair `repair`'s turn (the module's doc), waited for `wait` seconds; none where another path still holds it then.
#[must_use]
pub fn turn(common: &Path, repair: &str, wait: f64) -> Option<Turn> {
    match l7r_base::tool::flock_within(&path(common, repair), wait) {
        Ok(None) => None,
        got => {
            let lock = got.ok().flatten();
            if let Some(f) = &lock {
                let _ = f.set_len(0);
            }
            Some(Turn(lock))
        }
    }
}

// The run list's open dispatch of repair `repair` in the lane's log whose builder lives under `proc`; none where none is.
#[must_use]
pub fn at_work(common: &Path, proc: &Path, repair: &str) -> Option<Value> {
    super::open(&log::read(common))
        .into_iter()
        .find(|d| super::repair_of(d["task"].as_str().unwrap_or_default()) == Some(repair))
        .filter(|d| super::lives(proc, d))
        .cloned()
}

// The `owed` line's `fields` of a repair the run list's builder of dispatch line `d` works: its `line` naming that builder, and
// [`INFO`], so it wakes no session.
pub fn yielded(fields: &mut Value, d: &Value) {
    let text = |k: &str| d[k].as_str().unwrap_or_default();
    fields["line"] = json!(format!(
        "{} - the run list's builder {} (pid {}, output {}) works it in {}, so no second one is started (489 T60); its end is said as the run list's",
        fields["line"].as_str().unwrap_or_default(),
        text("marker"),
        d["pid"],
        text("agent_log"),
        text(FIELD)
    ));
    fields[INFO] = json!(true);
}

#[cfg(test)]
mod tests;
