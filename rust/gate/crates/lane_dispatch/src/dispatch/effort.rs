// The effort a run-list builder is started at. The knob `builder-effort` is read at each start and resume (`super::run`):
//
// - `session`: no `--effort` is passed, so the user's settings file decides.
// - `low`, `medium`: every run-list builder.
// - `by-turns`: a trial. A task whose first id is odd is built at low, one whose id is even at medium. The arm is read from the
//   id and not drawn at each start, so a task's second builder has its first one's arm, and a task's whole price belongs to one.
//
// A builder that mends a red (a repair on the run list; a batch's fix-up, which `super::builder` starts) is given none, since a
// red may be what low effort cost. A builder started on Sonnet (`super::model`) runs at the setting `sonnet-builder-effort`, whatever stands here. The dispatch line keeps the effort in its field [`FIELD`], which the trial's reader counts by.

use std::path::Path;

use l7r_lane::lane_wake::silent::repair_of;
use l7r_lane_facts::knobs::{clone_of, value};

// The setting's name.
pub const KNOB: &str = "builder-effort";
// The dispatch line's field that keeps the effort.
pub const FIELD: &str = "effort";

// The effort the builder of the run list's `name` (`standalone S12`, `499 T26,T27`) is started at in the clone whose git common
// directory is `common`; none where the user's settings decide, a record that does not read among them.
#[must_use]
pub fn of(common: &Path, name: &str) -> Option<&'static str> {
    if repair_of(name).is_some() {
        return None;
    }
    match value(&clone_of(common), KNOB).ok()?.as_str() {
        "low" => Some("low"),
        "medium" => Some("medium"),
        "by-turns" => by_turns(name),
        _ => None,
    }
}

// The arm of the task `name`, by its first id's last digit; none where it names no id.
fn by_turns(name: &str) -> Option<&'static str> {
    let id = name.split_whitespace().nth(1)?.split(',').next()?;
    let digit = id.chars().last()?.to_digit(10)?;
    Some(if digit % 2 == 1 { "low" } else { "medium" })
}

#[cfg(test)]
mod tests;
