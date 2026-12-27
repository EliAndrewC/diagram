// A red that an unreverted change's repair already names (`unreverted.rs`): where every failing case of a red unit is one the
// change's own red showed, the unit is that change's, and the record places it on no other ([`take`]).
//
// - Its repair not in the snapshot: nothing is ejected for that unit, and one line that owes nothing is said; the next snapshot
//   waits for the repair.
// - Its repair in the snapshot and the case still red: placed on no change by the record, and bisected (`red.rs`, step 2c). The
//   repair is ejected where it did not mend the case, and a later change where that change broke it again.
//
// It is asked of each case and not of the unit, because one suite's unit may name another change while its one failing case is
// the unreverted change's. A unit with no case read, or with one the change's red did not show, is placed as any other.
//
// A shell check's finding (`lane_base`'s `attribute/cases.rs`) is a case at its file and line. Its summary line, which names a
// path but no line, is a unit of that check with no case ([`by_check`]): it goes with the check's cases where they are all the
// change's.
//
// The change's cases ([`cases_of`]) are read from the run that charged it: its own prefix's where a bisection ended on it, else
// the snapshot's. Where the record placed it, only the cases of its entry's units are read, since a red snapshot's output holds
// other changes' cases too.
//
// A change that waits ([`held`]), in a snapshot carried past its wait, is missing what it was built on. So it is ejected for
// nothing here, and no prefix over it is bisected.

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
            // one before the charge asks a single crate, and the change may be red in more
            && l["before"] != true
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
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.known_red_charged_once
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
        by_check(&here, &mut units, reds);
        if !units.is_empty() {
            out.push((u, units));
        }
    }
    out
}

// The check a finding's unit names (`<file> named by <check>`), where it is no test's (`<file> test`).
fn check_of(unit: &str) -> Option<&str> {
    unit.rsplit_once(" named by ")
        .map(|(_, c)| c)
        .filter(|c| !c.ends_with(" test"))
}

// The units of `reds` with no case in `here` whose check one of `taken` names (the module's doc), moved into `taken`.
fn by_check(here: &[Case], taken: &mut Vec<String>, reds: &mut Vec<Red>) {
    let checks: Vec<String> = taken
        .iter()
        .filter_map(|t| check_of(t).map(str::to_owned))
        .collect();
    reds.retain(|r| {
        let goes = check_of(&r.unit).is_some_and(|c| checks.iter().any(|x| x == c))
            && !here.iter().any(|c| c.is_of(&r.unit));
        if goes {
            taken.push(r.unit.clone());
        }
        !goes
    });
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
