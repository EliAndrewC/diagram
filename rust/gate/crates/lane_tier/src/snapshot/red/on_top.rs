// A RED AN UNREVERTED CHANGE'S REPAIR ALREADY NAMES (497 T61; `unreverted.rs`): where every failing case of a red unit is one the change's
// own red showed, the unit is that change's, and the record places it on no other ([`take`]).
//
// - Its repair not in the snapshot: nothing is ejected, one line that owes nothing said; the next snapshot waits for the repair.
// - Its repair in the snapshot and the case still red: placed on no change by the record, and bisected (`red.rs`, step 2c) - the repair is
//   ejected where it did not mend the case, a later change where that change broke it again.
//
// A CASE, not a unit: check-3359's unit `hooks l7r-gate.sh` named 497 T09, the one placeable change of that suite, while its one failing
// case was 494 T22's. A unit with no case read, or with one the change's red did not show, is placed as before.
//
// THE CHANGE'S CASES ([`cases_of`]) are read from the run that charged it - its own prefix's where a bisection ended on it, else the
// snapshot's - and, where the record placed it, of its entry's units alone: a red snapshot's output holds other changes' cases too.
//
// A CHANGE THAT WAITS ([`held`]) in a snapshot carried past its wait is missing what it was built on, so it is ejected for nothing here
// and no prefix over it is bisected.

use std::path::Path;

use serde_json::{json, Value};

use super::{line, short, Snap, Tier, RED};
use crate::attribute::{cases, Case, Red};
use crate::log;
use crate::snapshot::unreverted::Unreverted;

// The failing cases that charged `u` (the module's doc), from the run lines of `lane` and the attempts under `common`.
fn cases_of(common: &Path, lane: &[Value], u: &Unreverted) -> Vec<Case> {
    let batch = u.entry["batch"].as_str().unwrap_or_default();
    let own = lane.iter().rev().find(|l| {
        l["event"] == "run"
            && l["id"] == batch
            && l["code"] != 0
            && l["prefix"]
                .as_str()
                .is_some_and(|p| log::names(p, &u.change))
    });
    let whole = || {
        let dir = common.join(log::DIR).join(crate::ask::ATTEMPTS);
        dir.join(format!("{batch}.log"))
    };
    let attempt = own
        .and_then(|l| l["attempt"].as_str())
        .map_or_else(whole, Into::into);
    let read = cases(&std::fs::read_to_string(attempt).unwrap_or_default());
    let units: Vec<&str> = u.entry["units"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let placed = |c: &Case| units.iter().any(|x| c.is_of(x));
    if read.iter().any(placed) {
        return read.into_iter().filter(placed).collect();
    }
    read
}

// The units of `reds` that are an unreverted change's, taken out of them: each change with its units (the module's doc), read against
// the failing cases of the snapshot's `output`.
pub(super) fn take<'a>(
    common: &Path,
    lane: &[Value],
    unreverted: &'a [Unreverted],
    output: &str,
    reds: &mut Vec<Red>,
) -> Vec<(&'a Unreverted, Vec<String>)> {
    let here = cases(output);
    let mut out = Vec::new();
    for u in unreverted {
        let theirs = cases_of(common, lane, u);
        let mut units = Vec::new();
        reds.retain(|r| {
            let mut own = here.iter().filter(|c| c.is_of(&r.unit)).peekable();
            let is_theirs = own.peek().is_some() && own.all(|c| theirs.contains(c));
            if is_theirs {
                units.push(r.unit.clone());
            }
            !is_theirs
        });
        if !units.is_empty() {
            out.push((u, units));
        }
    }
    out
}

// Of the units [`take`] took, those whose repair the snapshot lacks: one line each that owes nothing (the module's doc).
pub(super) fn said(
    t: &Tier,
    snap: &Snap,
    taken: &[(&Unreverted, Vec<String>)],
) -> Result<(), String> {
    for (u, units) in taken.iter().filter(|(u, _)| u.fixed.is_none()) {
        let text = format!(
            "lane: the correctness tier's snapshot {} ({}) is red in {} - the failing case repair {} is filed for, of {}, whose revert could not be made: no other change is ejected for it; the next snapshot waits for that repair; its output {}",
            snap.id,
            short(snap.s),
            units.join(", "),
            u.repair,
            short(&u.change),
            snap.attempt.display()
        );
        line(
            t.common,
            "owed",
            &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": u.repair, "line": text, "info": true}),
        )?;
    }
    Ok(())
}

// A red no change is placed for, over a snapshot that holds the waiting `held` (each a change and the repair it waits for): not
// bisected, one line that owes nothing.
pub(super) fn held(t: &Tier, snap: &Snap, held: &[(String, String)]) -> Result<(), String> {
    let waiting: Vec<String> = held
        .iter()
        .map(|(c, r)| format!("{} for {r}", short(c)))
        .collect();
    let text = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {}; not bisected: it was carried past changes that wait for a repair not yet in it ({}), and is run again once staging moves; its output {}",
        snap.id,
        short(snap.s),
        snap.red.join(", "),
        waiting.join(", "),
        snap.attempt.display()
    );
    line(
        t.common,
        "owed",
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "line": text, "info": true}),
    )
}
