// The model a run-list builder is started on. The knob `builder-model` is read at each start and resume (`super::run`):
//
// - `session`: no `--model` is passed, so every builder runs on the session's model.
// - `measurements-on-sonnet`: a builder whose tasks are all plain measurements ([`plain`]) runs on Sonnet, every other on the
//   session's. The GM asked for it ahead of a trial (S2591); S2582 reads how it went.
//
// A builder that mends a red (a repair on the run list; a batch's fix-up, which `super::builder` starts) is given none. A task that
// [`STOPS`] Sonnet builders have worked on goes to the session's model. The dispatch line keeps the model in its field [`FIELD`].
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named

use std::path::Path;

use l7r_gate_plan::plan::questions::MEASUREMENT;
use l7r_lane::lane_wake::silent::repair_of;
use l7r_lane_facts::knobs::{clone_of, value};
use l7r_records::features::lookup::{task, At};
use l7r_records::features::task_file::{self, TaskFile};
use serde_json::Value;

use super::run::restart::{feature_ids, is};
use super::run::{stop, DISPATCHED};

// The setting's name.
pub const KNOB: &str = "builder-model";
// The dispatch line's field that keeps the model.
pub const FIELD: &str = "model";
// The model of a plain measurement's builder.
pub const SONNET: &str = "sonnet";
// How many Sonnet builders of a task may end with it still to do before the session's model takes it: the GM's.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named
const STOPS: usize = 2;

// The model the builder of the run list's `name` (`standalone S12`, `499 T26,T27`) is started on in `tree`, which its brief took,
// in the clone whose git common directory is `common`, the lane's log being `lines`; none where it is the session's.
#[must_use]
pub fn of(common: &Path, tree: &Path, lines: &[Value], name: &str) -> Option<&'static str> {
    if repair_of(name).is_some() || value(&clone_of(common), KNOB).ok()? != "measurements-on-sonnet"
    {
        return None;
    }
    let (feature, ids) = feature_ids(name);
    let on_sonnet = ids.split(',').all(|id| {
        read(tree, &format!("{feature} {id}")).is_some_and(|t| plain(&t))
            && stops(lines, (feature, id)) < STOPS
    });
    on_sonnet.then_some(SONNET)
}

// The file of the task `name` in `tree`; none where it stands as a line of a list, which says no sort.
fn read(tree: &Path, name: &str) -> Option<TaskFile> {
    let word = name.strip_prefix("standalone ").unwrap_or(name);
    let path = tree.join(task(At::Tree(tree), word).ok()?.path);
    let text = std::fs::read_to_string(&path).ok()?;
    task_file::read(path.file_name()?.to_str()?, &text).ok()
}

// Whether `t` is a plain measurement: its first type is Measurement, its kind is `docs`, so that it lands no code (no new tool and
// no repair), and the heading of its question list says `one figure` or `quick count` and nothing beside it (an analysis and a
// comparison are sorts of their own, docs/process/question-lists/measurements.md).
fn plain(t: &TaskFile) -> bool {
    let types = t.work_type.as_deref().unwrap_or_default();
    let first = types.split(',').next().unwrap_or_default().trim();
    let docs = t.other("kind").is_some_and(|k| k.starts_with("docs/"));
    let heading = format!(" Questions: {MEASUREMENT}, ");
    let sort = t.text.lines().find_map(|l| {
        let (_, rest) = l.strip_prefix("### ")?.split_once(&heading)?;
        // `quick count: 11` names a question it is asked besides
        rest.split([':', '(']).next().map(str::trim)
    });
    first == MEASUREMENT && docs && matches!(sort, Some("one figure" | "quick count"))
}

// How many Sonnet builders the task `id` of `feature` has had in `lines`, alone or beside others. One the session stopped is left
// out, since that is no stop of its own.
fn stops(lines: &[Value], (feature, id): (&str, &str)) -> usize {
    let its = |l: &&Value| {
        let (f, ids) = feature_ids(l["task"].as_str().unwrap_or_default());
        is(l, DISPATCHED)
            && l[FIELD] == SONNET
            && f == feature
            && ids.split(',').any(|i| i == id)
            && stop::of(lines, l).is_none()
    };
    lines.iter().filter(its).count()
}

#[cfg(test)]
mod tests;
