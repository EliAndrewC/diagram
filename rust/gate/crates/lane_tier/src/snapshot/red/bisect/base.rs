// A red that `develop` holds itself, asked where a bisection would charge a change on `develop`'s green alone (`red.rs`'s doc, step 4).
//
// The search takes `develop` as green and runs no check there. A red of `develop`'s own is in every prefix, so the search ends on the
// chain's first change, or on the first one after commits that took `develop`'s answer (`known.rs`), and that change would be ejected for
// it. So where no prefix was run between `develop` and the change found, the snapshot's red checks are run on `develop`, with the
// `[blocking]` cures the snapshot holds. A search that passed a prefix it ran has its evidence, and asks nothing.
//
// Where a cure was built on a change of the chain, a run of `develop` with it may be red for that absence alone, and one that does not
// apply on `develop` mends nothing there. `develop` is then run without the cures, and its red counts only where both outputs name a
// failing case: the snapshot holds the cure, so a case still red there is not one the cure mends.
//
// Where a `develop` repair of these reds stands already, `develop` is asked before the search, which could only end there again.

use serde_json::Value;

use super::{
    attempt_of, attribute, cases, lacking, prefix, rootless, stands, uncured, End, Own, Ran, Run,
    Runs, Snap, Tier, With,
};
use crate::log;
use crate::tier::DEVELOP_RED;

// The red as `develop`'s own before the search, where a repair of it stands; none where there is no such repair, or `develop` is not
// red in it now.
pub(super) fn standing(t: &Tier, snap: &Snap, with: &With) -> Result<Option<Own>, End> {
    match stood(t, snap, &owed(snap, with.units.to_vec())) {
        Some(_) => own(t, snap, with),
        None => Ok(None),
    }
}

// The red as `develop`'s own where the search ended on the change at chain index `found` and rests on `develop` unrun; none where a
// prefix before it was run, or a run of `develop` for this snapshot was not red already.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_asked_first
pub(super) fn under(t: &Tier, snap: &Snap, with: &With, found: usize) -> Result<Option<Own>, End> {
    let lane = log::read(t.common);
    let runs: Vec<&Value> = lane
        .iter()
        .filter(|l| l["event"] == "run" && l["id"] == snap.id)
        .collect();
    let rests = found == 0 || runs.iter().any(|r| r["k"] == found && r["same"] == snap.d);
    if !rests || asked_already(t, snap) {
        return Ok(None);
    }
    own(t, snap, with)
}

// Whether a run of `develop` for this snapshot was not red in its red already. The hook suites' own (`before`) and one with a repair
// applied do not ask it.
pub(super) fn asked_already(t: &Tier, snap: &Snap) -> bool {
    log::read(t.common).iter().any(|r| {
        let develops = r["event"] == "run" && r["id"] == snap.id && r["k"] == 0;
        let asks = r["before"] == false && r["repaired"] == Value::Array(Vec::new());
        develops && asks && (r["code"] == 0 || r["another"] == true)
    })
}

// The checks the snapshot is red in, or the runs that answer the part of its red searched for.
pub(super) fn red_checks(t: &Tier, snap: &Snap) -> Vec<String> {
    if let Some(p) = snap.part {
        return p.runs.targets();
    }
    let red = t.checks.iter().filter(|c| snap.red.contains(c));
    red.cloned().collect()
}

// `develop` run in the snapshot's red checks: its own red, or none where it is not red in the snapshot's red.
fn own(t: &Tier, snap: &Snap, with: &With) -> Result<Option<Own>, End> {
    let checks = red_checks(t, snap);
    // no repair, which mends a change `develop` lacks; and run, not answered by the search's store, which begins with it green
    let with = With {
        repairs: &[],
        checks: &checks,
        known: &Runs::default(),
        ..*with
    };
    let red = |with: &With, run| prefix(t, snap, with, 0, run).map(|p| p.0 == Ran::Red);
    let cures = lacking(with.cures, 0).len();
    let mut absent = rootless(with.cures, 0);
    if !absent {
        if !red(&with, Run::Search)? {
            return Ok(None);
        }
        absent = applied(t, snap) < cures;
    }
    // red with a cure and not without: the cure's own red, charged to it as ever
    if cures > 0 && !red(&uncured(&with), Run::Alone)? {
        return Ok(None);
    }
    let attempt = attempt_of(snap, 0, if absent { Run::Alone } else { Run::Search });
    let read = |p| std::fs::read_to_string(p).unwrap_or_default();
    let (whole, now) = (read(snap.attempt), read(&attempt));
    if absent && (cases(&whole).is_empty() || cases(&now).is_empty()) {
        return Ok(None);
    }
    let shown = |u: &&String| attribute::shown(&whole, &now, u);
    let units = owed(snap, with.units.iter().filter(shown).cloned().collect());
    Ok(Some(Own {
        stands: stood(t, snap, &units),
        units,
        attempt: attempt.to_string_lossy().into_owned(),
        same: super::super::Shared::No,
    }))
}

// How many cures the last run of the snapshot's bisection had applied, by its `run` line.
pub(super) fn applied(t: &Tier, snap: &Snap) -> usize {
    let lane = log::read(t.common);
    let last = lane
        .iter()
        .rfind(|l| l["event"] == "run" && l["id"] == snap.id);
    last.and_then(|l| l["cured"].as_array()).map_or(0, Vec::len)
}

// The `develop` repair the red `units` stand on, if any.
fn stood(t: &Tier, snap: &Snap, units: &[String]) -> Option<stands::Stands> {
    stands::on(t.common, snap.tree, snap.s, DEVELOP_RED, units)
}

// What a repair of `units` is filed for: the snapshot's red checks where the record names no unit, so that a later snapshot's same red
// joins it.
fn owed(snap: &Snap, units: Vec<String>) -> Vec<String> {
    if units.is_empty() {
        return snap.red.to_vec();
    }
    units
}
