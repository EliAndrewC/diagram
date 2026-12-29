// WHETHER A HOLD'S CONDITIONS STILL HOLD IT: each word of a hold's `"on"` (`karo_lane::pool_hold::on`) judged from the record it names -
// the GM's question by `karo_records::gm_questions`, the lane's batch by [`super::lane`], the tools' build by [`super::tool_wait`], a feature by whether it is open. A word that names nothing
// holds nothing: `make pool-hold` refuses one when it is given, and one gone since costs one more naming.

use std::path::Path;

use karo_lane::lane_log::{self, BatchState};
use karo_lane::pool_hold::on::{read, Cond, Filing, SESSION};
use karo_lane::pool_hold::Held;
use karo_records::features::lookup::{features, At, Which};
use karo_records::gm_questions;

use super::lane;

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
        // the runner takes the hold off itself, once a new price stands
        Cond::Price => Some("a new price".to_owned()),
        // held only while the question is open: once it is answered, or where no question has that id, nothing is waited for
        Cond::Gm(id) => gm_questions::open(clone)
            .into_iter()
            .find(|q| q.id == id)
            .map(|q| format!("the GM (question {})", q.id)),
        Cond::Lane(id) => {
            let read = super::memo::reading(common);
            let (b, s) = lane::resolve(&id, read.batches(), &lane_log::write::repairs(common))?;
            (s != BatchState::Landed).then(|| format!("the lane (batch {b} {s})"))
        }
        Cond::Tools(sha) => super::tool_wait::lacks(clone, &sha)
            .then(|| format!("the shared tools (built without {sha} yet)")),
        Cond::Feature(n) => features(At::Tree(clone), Which::Open)
            .unwrap_or_default()
            .iter()
            .any(|f| karo_text::names::key_of(&f.name) == n)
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
