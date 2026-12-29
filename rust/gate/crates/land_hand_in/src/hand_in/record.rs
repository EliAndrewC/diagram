// A measurement's record at its hand-in.

use karo_text::measurements::{self, PLACES};

use super::{must, Asked};

// A measurement hands in its record, beside its plan section: its hand-in is refused where the work, staged against `base`, holds
// no saved measurement (`karo_text::measurements`, the places the brief's STOP POINT names). Only that a file is there is asked; what it says is for its reviewers.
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
    if staged.lines().any(|p| measurements::unit(p).is_some()) {
        return None;
    }
    Some(format!("a measurement hands in its record beside its plan section, and the work holds none in {PLACES} - write the record (its commands, figures and units) at <date>/<topic>/results.md there, in {}, then run make builder-done again", asked.tree.display()))
}
