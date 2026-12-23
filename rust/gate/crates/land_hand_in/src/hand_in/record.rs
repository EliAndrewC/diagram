// A measurement's record at its hand-in.

use super::{must, Asked};

// Where the record a measurement hands in stands (`builder_brief.rs`'s measurement STOP POINT).
pub(super) const RECORDS: &str = "docs/records/measurements/";

// A measurement hands in its record, beside its plan section: its hand-in is refused where the work, staged against `base`, holds
// nothing under [`RECORDS`]. Only that a file is there is asked; what it says is for its reviewers.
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
