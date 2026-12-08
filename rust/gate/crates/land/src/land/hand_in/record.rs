//! A measurement's record at hand-in (461 T44, T75), split out of `hand_in.rs` at the 1,000-line bar (477 T90).

use super::{must, Asked};

/// Where the record a measurement hands in stands (`builder_brief.rs`'s measurement STOP POINT).
pub(super) const RECORDS: &str = "docs/records/measurements/";

/// A MEASUREMENT HANDS IN ITS RECORD (461 T44, a decision: the algorithmically easier ask, a file present, its content the
/// reviewers'; since 461 T75 beside its plan section, no longer in its place): a measurement's hand-in whose work, staged against
/// `base`, holds nothing under [`RECORDS`] is refused.
pub(super) fn record_refusal(asked: &Asked) -> Option<String> {
    if asked.kind != "measurement" {
        return None;
    }
    let staged = match must(
        asked.tree,
        &["diff", "--cached", "--name-only", asked.base, "--"],
    ) {
        Ok(staged) => staged,
        Err(why) => {
            return Some(format!(
                "a measurement's record could not be looked for: {why}"
            ))
        }
    };
    if staged.lines().any(|p| p.starts_with(RECORDS)) {
        return None;
    }
    Some(format!("a measurement hands in its record beside its plan section, and the work holds nothing under {RECORDS} - write the record (its commands, figures and units) at {RECORDS}<date>/<topic>/results.md in {}, then run make builder-done again", asked.tree.display()))
}
