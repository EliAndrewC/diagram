// A red snapshot that a `[blocking]` cure stands past the end of (`red.rs`'s doc, step 1a). `staging` holds the cure and the snapshot
// lacks it: the snapshot was cut before a cure that waits (`waits.rs`), it is the prefix of an earlier `[blocking]` hand-in
// (`first.rs`), or the cure was handed in while it ran. The red the cure mends, `develop`'s own, is then in every prefix, so placing or
// bisecting it would charge a sound change.
//
// So `develop` is run first, with the cures the snapshot itself holds. The cure is not run there: it may have been built on a change
// since ejected, and be red for that absence alone.

use l7r_gate_land_base::branches::{short, STAGING};
use serde_json::{json, Value};

use super::{asked, cures, ejectable, fixed, spans, End, Ran, Runs, Snap, Tier, With};
use crate::log;
use crate::snapshot::{chain, direct, RED};
use crate::tier::line;

// Whether the snapshot's red `units` end here, nothing ejected and the one line said: a cure stands past its end and `develop` is red
// in them too, or a fix on `staging` names them.
//
// `develop` is asked with none of the chain's repairs: they mend changes it does not hold. And it is run, never answered as known: a
// bisection's store of answers begins with `develop` green (`known.rs`), which is what is asked here.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_asked_first
pub(in crate::snapshot::red) fn stands(
    t: &Tier,
    snap: &Snap,
    (lane, hand_ins): (&[Value], &[log::HandIn]),
    units: &[String],
) -> Result<bool, String> {
    let past = beyond(snap, lane, hand_ins);
    if past.is_empty() {
        return Ok(false);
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
    match asked(t, snap, &with, 0) {
        Ok(((Ran::Red, ..), _)) => said(t, snap, &past).map(|()| true),
        Ok(_) => Ok(false),
        Err(End::Fixed(f)) => fixed::said(t, snap, &f).map(|()| true),
        Err(End::Failed(e)) => Err(e),
    }
}

// The `[blocking]` hand-ins on `staging` after the snapshot's end, as `staging` stands now, each its `<feature> <tasks>` and commit. One
// ejected is no cure.
fn beyond(snap: &Snap, lane: &[Value], hand_ins: &[log::HandIn]) -> Vec<(String, String)> {
    let after = chain(snap.tree, snap.s, STAGING);
    let mut past = direct::blocking(snap.tree, STAGING, &after, hand_ins);
    past.retain(|(_, c)| ejectable(snap.tree, c, lane));
    past
}

// The one line of a red that is `develop`'s own while its cure stands past the snapshot, owing nothing.
fn said(t: &Tier, snap: &Snap, past: &[(String, String)]) -> Result<(), String> {
    let cures: Vec<String> = past
        .iter()
        .map(|(tasks, c)| format!("{tasks} ({})", short(c)))
        .collect();
    let text = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {}, and so is develop {}: not bisected, nothing ejected - the [blocking] {} stands on staging past the snapshot, and the snapshot that holds it judges the red; its output {}",
        snap.id,
        short(snap.s),
        snap.red.join(", "),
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
