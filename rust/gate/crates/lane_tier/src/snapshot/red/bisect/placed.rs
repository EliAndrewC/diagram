// A red that `develop` holds itself, asked before a change is charged with it on the record (`red.rs`'s doc, step 4).
//
// The record places a red on the change that edited the file it names. That says who edited the file and not who broke it: a shell
// check's finding that `develop` held already is placed on whichever change edits its file next. So the snapshot's red checks are run once
// on `develop`, with the `[blocking]` cures the snapshot holds, and a unit that run names too is `develop`'s own. A red there that
// names other units, or none, spares nothing, since the record's evidence stands against the change.
//
// Asked here is every placed unit that nothing else asks of `develop`: not a hook suite's, which the prefix before the change answers
// (`stands_before`), nor one a crate's probe answers (`Red::probed_crates`).
//
// Where a cure is held, a unit counts only where it is red without the cures too, or the red is the cure's. A cure whose base is absent
// on `develop`, or that does not apply there, is not judged by: the run without the cures counts alone. The snapshot holds the cure and
// still shows the unit, so the cure does not mend it.

use std::time::SystemTime;

use super::base::{applied, asked_already, red_checks};
use super::{
    attempt_of, cures, fixed, lacking, now_stamp, owe_develop, prefix, rootless, spans, stands,
    uncured, units_of, End, Own, Ran, Run, Runs, Snap, Tier, With,
};
use crate::log;
use crate::tier::DEVELOP_RED;

// The placed `units` that are `develop`'s own, their one repair owed; none of them where `develop` does not show them. Nothing at all
// where a fix on `staging` names the red meanwhile, its line said: the snapshot's red ends there.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_asked_first
pub(in crate::snapshot::red) fn develops(
    t: &Tier,
    snap: &Snap,
    hand_ins: &[log::HandIn],
    units: &[String],
) -> Result<Option<Vec<String>>, String> {
    if units.is_empty() || asked_already(t, snap) {
        return Ok(Some(Vec::new()));
    }
    let (own, run) = match shown(t, snap, hand_ins, units) {
        Ok(shown) => shown,
        Err(End::Fixed(f)) => return fixed::said(t, snap, &f).map(|()| None),
        Err(End::Failed(e)) => return Err(e),
    };
    if !own.is_empty() {
        let repair = Own {
            stands: stands::on(t.common, snap.tree, snap.s, DEVELOP_RED, &own),
            units: own.clone(),
            attempt: attempt_of(snap, 0, run).to_string_lossy().into_owned(),
        };
        owe_develop(t, snap, &repair)?;
    }
    Ok(Some(own))
}

// The `units` that `develop` shows, and the last run that shows them.
fn shown(
    t: &Tier,
    snap: &Snap,
    hand_ins: &[log::HandIn],
    units: &[String],
) -> Result<(Vec<String>, Run), End> {
    let lane = log::read(t.common);
    let cures = cures::of(t.common, snap, &lane, hand_ins)?;
    let checks = red_checks(t, snap);
    // no repair, which mends a change `develop` lacks; and run, not answered by the search's store, which begins with it green
    let with = With {
        lane: &lane,
        spans: &spans(snap.chain, &lane),
        cures: &cures,
        repairs: &[],
        units,
        checks: &checks,
        known: &Runs::default(),
    };
    let held = lacking(&cures, 0).len();
    let mut own = units.to_vec();
    if !rootless(&cures, 0) {
        let named = named(t, snap, &with, Run::Search, units)?;
        // a cure that did not apply mended nothing in that run, which is then not judged by
        if applied(t, snap) == held {
            own = named;
        }
        if held == 0 || own.is_empty() {
            return Ok((own, Run::Search));
        }
    }
    let own = named(t, snap, &uncured(&with), Run::Alone, &own)?;
    Ok((own, Run::Alone))
}

// The `units` that `develop`, run as `run`, is red in too, by its output and the red Phase lines of its span.
fn named(
    t: &Tier,
    snap: &Snap,
    with: &With,
    run: Run,
    units: &[String],
) -> Result<Vec<String>, End> {
    let t0 = now_stamp(SystemTime::now());
    let (ran, tree, ..) = prefix(t, snap, with, 0, run)?;
    let t1 = now_stamp(SystemTime::now());
    if ran == Ran::Green {
        return Ok(Vec::new());
    }
    let now = std::fs::read_to_string(attempt_of(snap, 0, run)).unwrap_or_default();
    let here = units_of(t, &tree, (&t0, &t1), &now);
    Ok(units.iter().filter(|u| here.contains(u)).cloned().collect())
}
