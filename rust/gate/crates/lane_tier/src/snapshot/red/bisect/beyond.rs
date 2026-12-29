// A red snapshot that a `[blocking]` cure stands past the end of (`red.rs`'s doc, step 1a). `staging` holds the cure and the snapshot
// lacks it: the snapshot was cut before a cure that waits (`waits.rs`), it is the prefix of an earlier `[blocking]` hand-in
// (`first.rs`), or the cure was handed in while it ran. The red the cure mends, `develop`'s own, is then in every prefix, so placing or
// bisecting it would charge a sound change.
//
// So `develop` is run first, with the cures the snapshot itself holds. The cure is not run there: it may have been built on a change
// since ejected, and be red for that absence alone.
//
// That run may show only some of the snapshot's red units. The others may be a change's, which the next snapshot holds too, so they go on
// through the steps of `red.rs` without the cure's (its step 4a). A red run that names nothing is taken as the whole red.

use std::time::SystemTime;

use karo_gate_land_base::branches::{short, STAGING};
use serde_json::{json, Value};

use super::{
    asked, attempt_of, cures, ejectable, fixed, now_stamp, spans, units_of, End, Ran, Runs, Snap,
    Tier, With,
};
use crate::log;
use crate::snapshot::red::tip;
use crate::snapshot::{chain, direct, RED};
use crate::tier::line;

// Those of the snapshot's red `units` that end here, nothing ejected for them and the one line said: a cure stands past its end and `develop`
// is red in them too, or a fix on `staging` names them. None where no cure stands there or `develop` is green.
//
// `develop` is asked with none of the chain's repairs: they mend changes it does not hold. And it is run, never answered as known: a
// bisection's store of answers begins with `develop` green (`known.rs`), which is what is asked here.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_asked_first
pub(in crate::snapshot::red) fn stands(
    t: &Tier,
    snap: &Snap,
    (lane, hand_ins): (&[Value], &[log::HandIn]),
    units: &[String],
) -> Result<Option<Vec<String>>, String> {
    let past = beyond(snap, lane, hand_ins);
    if past.is_empty() {
        return Ok(None);
    }
    let with = With {
        lane,
        spans: &spans(snap.chain, lane),
        cures: &cures::of(t.common, snap, lane, hand_ins)?,
        repairs: &[],
        units,
        checks: t.checks,
        known: &Runs::default(),
    };
    let t0 = now_stamp(SystemTime::now());
    let (tree, judged) = match asked(t, snap, &with, 0) {
        Ok(((Ran::Red, tree, ..), judged)) => (tree, judged),
        Ok(_) => return Ok(None),
        Err(End::Fixed(f)) => {
            fixed::said(t, snap, &f)?;
            // the units it does not name go on
            let left = tip::unanswered(t, snap, units, &f.of);
            let own = units.iter().filter(|u| !left.contains(u));
            return Ok(Some(own.cloned().collect()));
        }
        Err(End::Failed(e)) => return Err(e),
    };
    let t1 = now_stamp(SystemTime::now());
    let now = std::fs::read_to_string(attempt_of(snap, 0, judged)).unwrap_or_default();
    let here = units_of(t, &tree, (&t0, &t1), &now);
    let mut own = units.to_vec();
    // where either run names nothing, no part can be told from the whole
    if units.is_empty() || here.is_empty() {
        return said(t, snap, &past, snap.red).map(|()| Some(own));
    }
    own.retain(|u| here.contains(u));
    if !own.is_empty() {
        said(t, snap, &past, &own)?;
    }
    Ok(Some(own))
}

// The `[blocking]` hand-ins on `staging` after the snapshot's end, as `staging` stands now, each its `<feature> <tasks>` and commit. One
// ejected is no cure.
fn beyond(snap: &Snap, lane: &[Value], hand_ins: &[log::HandIn]) -> Vec<(String, String)> {
    let after = chain(snap.tree, snap.s, STAGING);
    let mut past = direct::blocking(snap.tree, STAGING, &after, hand_ins);
    past.retain(|(_, c)| ejectable(snap.tree, c, lane));
    past
}

// The one line of the red units `own` that are `develop`'s own while their cure stands past the snapshot, owing nothing.
fn said(t: &Tier, snap: &Snap, past: &[(String, String)], own: &[String]) -> Result<(), String> {
    let cures: Vec<String> = past
        .iter()
        .map(|(tasks, c)| format!("{tasks} ({})", short(c)))
        .collect();
    let text = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {}, and so is develop {}: not bisected, nothing ejected - the [blocking] {} stands on staging past the snapshot, and the snapshot that holds it judges the red; its output {}",
        snap.id,
        short(snap.s),
        own.join(", "),
        short(snap.d),
        cures.join(", "),
        snap.attempt.display()
    );
    line(
        t.common,
        "owed",
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "line": text, "info": true}),
    )
}
