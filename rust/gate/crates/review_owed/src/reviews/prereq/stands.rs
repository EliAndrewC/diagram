// Which owed units owe no new review round: a unit whose last verdict STANDS is named as answered by `make verify`
// (`scripts/gates/review-tree.sh`) and left out of the dispatch count. A builder told to dispatch every owed unit would otherwise pay for
// a whole review of a sheet that has not changed since the last one.
//
// A verdict stands where it is a PASS or NEEDS-WORK carried to its sheet as the sheet reads now ([`super::carried`]) and every finding it
// raised is minor ([`MINOR`]) or recorded by `make review-accept` as left. A fixed error or questionable finding owes a round even on an
// unchanged sheet, since its fix may be in the docs; a finding of no severity, or of one this table does not know, owes one too (fail
// closed). A nitpick fixed on the sheet itself moves the sheet, so it is `scoped.rs`'s case, not this one's.
//
// Research: a standing verdict owes no round - NONE: review bookkeeping, no map decision

use std::path::Path;

use super::super::readings::Readings;
use super::{accepted_ids, carried, latest_verdict, raised_findings, round_key, text_of, unit_key};

// The severities whose finding, fixed, owes no new round: a nitpick (building-review's wording or small finding), an `outside` finding
// (on a part the occasion did not change, filed, never the verdict's), a `confirmation` (an earlier round's finding confirmed fixed).
pub const MINOR: [&str; 3] = ["nitpick", "outside", "confirmation"];

// Whether `unit`'s last verdict stands on its sheet as the sheet reads now, so a round owes nothing.
#[must_use]
pub fn stands(clone: &Path, unit: &str, by: &Readings) -> bool {
    let Some(v) = latest_verdict(clone, unit) else {
        return false;
    };
    let left = accepted_ids(clone, unit, &round_key(&v));
    raised_findings(&v).iter().all(|f| {
        MINOR.contains(&text_of(f, "severity", "").as_str())
            || left.contains(&text_of(f, "id", "None"))
    }) && carried(&v, || unit_key(clone, unit, by))
}

// The units of `units` whose verdict [`stands`], one a line (`reviews prereq standing --maps "<units>"`).
#[must_use]
pub fn standing(clone: &Path, units: &str, by: &Readings) -> String {
    let named: Vec<&str> = units
        .split_whitespace()
        .filter(|u| stands(clone, u, by))
        .collect();
    named.iter().map(|u| (*u).to_owned() + "\n").collect()
}

#[cfg(test)]
mod tests;
