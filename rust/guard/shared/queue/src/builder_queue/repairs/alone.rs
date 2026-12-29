// A RED ALONE BATCH'S REPAIR, AS THE QUEUE READS IT: a batch of develop's own commits with no hand-in (the lane's
// `lane_snapshot/src/run/snapshot/alone.rs`) that ends red - its tier review's findings, its gate's red, its push refused - files
// ONE `integrate` entry, `why` `review`, `red` or `push`, with NO `eject` line: nothing is ejected, the commits stay on develop.
// Rule 1 of the parent module's doc would never offer it, and the tip would stand held for a builder nobody was told to send, so it
// is open by the rule here.
//
// WHICH ENTRY: kind `integrate`, `why` one of [`WHYS`], and its `batch` one whose `batch` line in the lane's log is `alone`. A push
// that failed twice is `why` `push` too, but of a batch of hand-ins, with eject lines, and rule 1's. A `why` `main` entry of an
// alone batch (its merge with main not clean) is `staged::main_open`'s, read before this.
//
// OPEN while no done (or `moot`) line answers it, and while `origin/main` as the clone last fetched it lacks the snapshot the batch
// was formed over: a later batch that landed it reviewed and gated the whole span, and leaves nothing to repair.
//
// ITS HOLDER is a `why` `main` entry's: its id its task, `staged::MAIN_KEY` its feature (`make builder-brief REPAIR=r<n>`). The
// commits are no task's, and the entry's own `feature` says only where the gate was filed. The `main` holder already briefs with no
// task line, stands its tree at `staging`'s tip and hands in ONE ordinary commit there (the land crate's `hand_in/integrate.rs`),
// which the correctness tier carries onto develop - the move the held tip waits for.

use serde_json::Value;

use super::staged::{Ancestry, MAIN_KEY};
use super::Repair;
pub use karo_lane::repair_type::ALONE_WHYS as WHYS;

// Where the clone last fetched main: a snapshot on it has landed.
// NAMES MAIN: whether a validation's snapshot landed
const ORIGIN_MAIN: &str = "refs/remotes/origin/main";

// The `batch` line of the alone batch `batch` in the lane's log `lane`; none where it formed otherwise.
fn formed(lane: &[Value], batch: &str) -> Option<String> {
    lane.iter()
        .find(|l| l["event"] == "batch" && l["batch"] == batch)
        .filter(|l| l["alone"] == true)
        .map(|l| l["snapshot"].as_str().unwrap_or_default().to_owned())
}

// Whether `e` is an alone batch's red entry (WHICH ENTRY, above).
pub(super) fn is(e: &Value, lane: &[Value]) -> bool {
    e["kind"] == super::INTEGRATE
        && WHYS.iter().any(|w| e["why"] == *w)
        && formed(lane, e["batch"].as_str().unwrap_or_default()).is_some()
}

// An alone batch's red entry `e` as a repair, none where it is not open (OPEN, above). `answered` says whether a done or moot line
// names a repair.
pub(super) fn open(
    known: &Ancestry,
    e: &Value,
    lane: &[Value],
    answered: &dyn Fn(&str) -> bool,
) -> Option<Repair> {
    let id = e["repair"].as_str().filter(|i| !i.is_empty())?;
    if answered(id) {
        return None;
    }
    let batch = e["batch"].as_str().unwrap_or_default();
    let snapshot = formed(lane, batch)?;
    if known.holds(&snapshot, ORIGIN_MAIN) {
        return None;
    }
    let text = |k: &str| e[k].as_str().unwrap_or_default().to_owned();
    Some(Repair {
        id: id.to_owned(),
        key: MAIN_KEY.to_owned(),
        tasks: vec![id.to_owned()],
        kind: super::INTEGRATE.to_owned(),
        batch: batch.to_owned(),
        why: text("why"),
        units: super::strings(&e["units"]),
        attempt: text("attempt"),
        snapshot,
        ..Repair::default()
    })
}

// The commit [`open`] asks of `origin/main` for the alone entry `e`, where it asks one: the caller asks all of them in one read
// ([`Ancestry`]).
pub(super) fn ask(e: &Value, lane: &[Value]) -> Option<(&'static str, String)> {
    formed(lane, e["batch"].as_str().unwrap_or_default()).map(|s| (ORIGIN_MAIN, s))
}
