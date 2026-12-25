// WHETHER A HOLD'S CONDITIONS STILL HOLD IT: each word of a hold's `"on"` (`l7r_lane::pool_hold::on`) judged from the record it names -
// the GM's question by [`super::gm`], the lane's batch by [`super::lane`], a feature by whether it is open. A word that names nothing
// holds nothing, as a queue line's does: `make pool-hold` refuses one when it is given, and one gone since costs one more naming.

use std::path::Path;

use l7r_lane::lane_log::{self, BatchState};
use l7r_lane::pool_hold::on::{read, Cond, Filing, SESSION};
use l7r_lane::pool_hold::Held;
use l7r_records::features::lookup::{features, At, Which};

use super::{gm, lane, Entry};

// What the condition `word` still waits for, in the clone at `clone` whose git common directory is `common`; none where it is met or
// names nothing.
#[must_use]
pub fn unmet(clone: &Path, common: &Path, word: &str) -> Option<String> {
    let cond = read(word)?;
    match cond {
        Cond::Run | Cond::Pause | Cond::Filings => Filing::of(common)
            .holds(&cond)
            .filter(|on| *on)
            .map(|_| word.to_owned()),
        Cond::Session => Some(SESSION.to_owned()),
        Cond::Gm(f, row) => {
            let e = Entry {
                gm: true,
                gm_row: format!("{f}#{row}"),
                ..Entry::default()
            };
            gm::asked(clone, &f, &e).map(|q| format!("the GM (question {q})"))
        }
        Cond::Lane(id) => {
            let batches = lane_log::batches(&lane_log::lines_of(&lane_log::write::path(common)));
            let (b, s) = lane::resolve(&id, &batches, &lane_log::write::repairs(common))?;
            (s != BatchState::Landed).then(|| format!("the lane (batch {b} {s})"))
        }
        Cond::Feature(n) => features(At::Tree(clone), Which::Open)
            .unwrap_or_default()
            .iter()
            .any(|f| l7r_base::names::key_of(&f.name) == n)
            .then(|| format!("feature {n}")),
    }
}

// Whether `h` still holds: it names no condition, or one of its conditions is unmet.
#[must_use]
pub fn stands(clone: &Path, common: &Path, h: &Held) -> bool {
    h.on.is_empty() || h.on.iter().any(|w| unmet(clone, common, w).is_some())
}

#[cfg(test)]
mod tests;
