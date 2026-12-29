// PROCESS: `POOL_TREES_KEPT_BUSY.repair_one_dispatcher`
// ONE REPAIR, ONE DISPATCHING PATH: the runner can start a lane repair's builder by two paths. One is the path that filed it (a
// batch's fix-up, `crate::dispatch::builder::owe_with`; the correctness tier's repair, `crate::dispatch::builder::tier::owe`).
// The other is the run list's sweep ([`super::next`], its resume too), whose walk offers every open repair. The walk passes over
// a repair whose `owed` line is marked `moved` (the runner has started its builder), but that line is written only once the
// builder is started, so in between both paths could brief one repair into one tree.
//
// So each path takes the repair's turn ([`turn`]: `flock` on `briefing/repair-<id>.lock` in the agents' directory) from before
// its brief until after its log line, and while it holds the turn asks whether the other has started the builder:
//
// - The sweep asks by the walk's own rule (`repairs::runner_owned`). Where the turn is taken, a new pick of the repair is passed
//   over until the next sweep.
// - The filing path asks for the run list's open dispatch of the repair whose builder lives ([`at_work`]). Its `owed` line then
//   names that builder, is written `INFO`, and no second brief is made; the run list says that builder's end ([`super::ended`]).
//
// A holder that dies gives its turn back. A new pick never waits, since the sweep comes again in seconds. The filing path, which
// writes its line once, and a resume wait up to [`WAIT_S`] and then go on without the turn; the launch itself still refuses a
// tree a builder works (`crate::dispatch::alone`). These waits are decisions that no measurement backs.
//
// The filing path marks its turn as its brief begins ([`Turn::briefs`]), so that the tree the brief is making ready stands
// outside the builder count (`karo_lane::lane_wake::briefing`). The run list's turn is never marked: its brief is an ordinary one,
// which a mark would refuse as the runner's (`one_builder` in `rust/gate/crates/task_brief/src/builder_brief/repair_of.rs`), and
// its tree is outside the count from its `run-dispatch` move on (`silent::repairs_sent`). The mark is cleared as the turn is let
// go, and as a turn is taken after a holder that was killed.

use std::fs::File;
use std::io::Write as _;
use std::path::Path;

pub use karo_lane::lane_wake::briefing::path;
use karo_lane::lane_wake::{briefing, INFO};
use serde_json::{json, Value};

use crate::dispatch::builder::FIELD;
use crate::log;

// GUESS knob: the seconds the path that filed a repair, or a resume of its builder, waits for another path's dispatch of it under
// way. The two dispatches timed, brief to launch, took 15 s and 12 s.
// PROCESS: `POOL_TREES_KEPT_BUSY.repair_one_dispatcher`
pub const WAIT_S: f64 = 120.0;

// A repair's turn, let go when dropped. It holds nothing where its lock could not be asked, and the dispatch then goes on without
// it.
#[derive(Debug)]
pub struct Turn(Option<File>);

impl Turn {
    // Marks that this turn's holder, the path that filed the repair, begins its brief now. A mark that cannot be written only
    // leaves the tree inside the builder count, so its error is ignored.
    pub fn briefs(&self) {
        if let Some(mut f) = self.0.as_ref() {
            let _ = f.write_all(briefing::MARK.as_bytes());
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        // let go by `flock -u` and not by the close: a child that another thread forks holds a copy of the descriptor, which
        // would keep the lock
        if let Some(f) = &self.0 {
            let _ = f.set_len(0);
            let _ = karo_os::tool::flock(f, "-u");
        }
    }
}

// Repair `repair`'s turn, waited for `wait` seconds; none where another path still holds it then.
#[must_use]
pub fn turn(common: &Path, repair: &str, wait: f64) -> Option<Turn> {
    match karo_os::tool::flock_within(&path(common, repair), wait) {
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

// Rewrites the `owed` line's `fields` for a repair that the run list's builder of dispatch line `d` works: its `line` names that
// builder, and [`INFO`] keeps it from waking the session.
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
