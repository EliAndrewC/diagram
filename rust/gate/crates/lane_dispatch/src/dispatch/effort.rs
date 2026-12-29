// The effort a builder is started at. The knob `builder-effort` is read at each start and resume (`super::run`, `super::builder`):
//
// - `session`: no `--effort` is passed, so the user's settings file decides.
// - `low`, `medium`: every builder, one that mends a red among them (S2879).
// - `by-turns`: a trial. A task whose first id is odd is built at low, one whose id is even at medium. The arm is read from the
//   id and not drawn at each start, so a task's second builder has its first one's arm, and a task's whole price belongs to one.
//
// A batch's fix-up and the correctness tier's repair, which `super::builder` starts, name no task ([`NO_TASK`]) and so have no arm:
// by turns they start at the user's own. A builder started on Sonnet (`super::model`) runs at the setting `sonnet-builder-effort`, whatever stands here. The dispatch line keeps the effort in its field [`FIELD`], which the trial's reader counts by.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named

use std::path::Path;

use karo_lane_facts::knobs::{clone_of, value};

// The setting's name.
pub const KNOB: &str = "builder-effort";
// The dispatch line's field that keeps the effort.
pub const FIELD: &str = "effort";
// The name [`of`] is asked by for a builder that has no task of the run list.
pub const NO_TASK: &str = "";

// The effort the builder of the run list's `name` (`standalone S12`, `499 T26,T27`) is started at in the clone whose git common
// directory is `common`; none where the user's settings decide, a record that does not read among them.
#[must_use]
pub fn of(common: &Path, name: &str) -> Option<&'static str> {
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
