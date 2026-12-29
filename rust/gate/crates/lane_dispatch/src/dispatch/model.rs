// The model a run-list builder is started on. The knob `builder-model` is read at each start and resume (`super::run`):
//
// - `session`: no `--model` is passed, so every builder runs on the session's model.
// - `measurements-on-sonnet`: a builder whose tasks are all plain measurements ([`plain`]) runs on Sonnet, every other on the
//   session's. The GM asked for it ahead of a trial (S2591); S2582 reads how it went.
//   A task marked [`MECHANICAL`] in its own file runs on Sonnet too, under this value and each below (S2864): it moves files, renames, or
//   repeats a change whose pattern is settled. S2868 reads how it went.
// - `small-by-turns`: that, and a trial (S2596): of the tasks whose filing shows a small change to tooling ([`small`]), one whose first
//   id has a 1 for its second binary digit (2 and 3 of every four ids) is started on Sonnet, any other on the session's model. The
//   last binary digit, odd or even, is the effort trial's (`super::effort`), so neither trial's arms lean to one of the other's.
// - `small-on-sonnet`: every such task on Sonnet, for when the trial says so.
//
// A builder whose whole work is to mend failing tests is started on Sonnet by a setting of its own, whatever this one says ([`mends`]).
// Any other that mends a red (a repair; a batch's fix-up, which `super::builder` starts) is given none. A plain
// measurement that [`STOPS`] Sonnet builders have worked on goes to the session's model, a small change or a marked task after one builder. The
// dispatch line keeps the model in its field [`FIELD`], and a trial task's arm in [`ARM`]: its file may read otherwise by the time the trial is read.
// A Sonnet builder runs at the knob [`EFFORT_KNOB`]'s effort, whatever `builder-effort` says.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named

use std::path::Path;

use karo_gate_plan::plan::questions::MEASUREMENT;
use karo_lane::lane_wake::silent::repair_of;
use karo_lane_facts::knobs::{clone_of, value};
use karo_records::features::lookup::{task, At};
use karo_records::features::task_file::{self, TaskFile};
use serde_json::Value;

use super::run::restart::{feature_ids, is};
use super::run::{stop, DISPATCHED};

// The setting's name.
pub const KNOB: &str = "builder-model";
// The dispatch line's field that keeps the model.
pub const FIELD: &str = "model";
// The cheaper model.
// no setting: the harness's name for the model the setting `builder-model`'s values speak of
pub const SONNET: &str = "sonnet";
// The setting of every Sonnet builder's effort, apart from `builder-effort` so that the effort trial tries the session's model alone.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.set_without_a_task
pub const EFFORT_KNOB: &str = "sonnet-builder-effort";
// Its default: the GM's for the small changes' trial and the plain measurements.
// no setting: the default of the setting above, which `make tiers SET=` moves
pub const EFFORT: &str = "medium";
// The dispatch line's field that keeps the arm of a small change's first builder, [`SONNET`] or [`SESSION`].
pub const ARM: &str = "small_trial";
// The field of a task's own file that marks it mechanical, `mechanical: yes`; which tasks are marked is said by
// docs/process/question-lists/overhaul.md.
pub const MECHANICAL: &str = "mechanical";
// The arm on the session's model.
const SESSION: &str = "session";
// How many Sonnet builders of a plain measurement may end with it still to do before the session's model takes it: the GM's.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named
const STOPS: usize = 2;

// What a builder is started on: its model, none where it is the session's, and its task's arm of the trial, none where it is in none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Start {
    pub model: Option<&'static str>,
    pub arm: Option<&'static str>,
    // Whether it mends failing tests, and is told when to give them back ([`mends::GIVE_BACK`]).
    pub mends: bool,
}

// The effort a Sonnet builder is started at in the clone whose git common directory is `common` ([`EFFORT_KNOB`]); the default where
// the record does not read.
#[must_use]
pub fn effort(common: &Path) -> &'static str {
    effort_by(common, EFFORT_KNOB, EFFORT)
}

// The effort that the setting `knob` names in the clone of `common`; `default` where the record does not read.
fn effort_by(common: &Path, knob: &str, default: &'static str) -> &'static str {
    let set = value(&clone_of(common), knob).unwrap_or_default();
    let words = ["low", "medium", "high", "xhigh", "max"];
    words.into_iter().find(|w| *w == set).unwrap_or(default)
}

// What the builder of the run list's `name` (`standalone S12`, `499 T26,T27`) is started on in `tree`, which its brief took, in the
// clone whose git common directory is `common`, the lane's log being `lines`.
#[must_use]
pub fn of(common: &Path, tree: &Path, lines: &[Value], name: &str) -> Start {
    if mends_tests(common, tree, lines, name) {
        return Start {
            model: Some(SONNET),
            arm: None,
            mends: true,
        };
    }
    let state = value(&clone_of(common), KNOB).unwrap_or_default();
    let small_too = matches!(state.as_str(), "small-by-turns" | "small-on-sonnet");
    if repair_of(name).is_some() || !(small_too || state == "measurements-on-sonnet") {
        return Start::default();
    }
    let (feature, ids) = feature_ids(name);
    let all = |fits: fn(&TaskFile) -> bool, on: Option<&str>, most: usize| {
        ids.split(',').all(|id| {
            read(tree, &format!("{feature} {id}")).is_some_and(|t| fits(&t))
                && builders(lines, (feature, id), on) < most
        })
    };
    if all(plain, Some(SONNET), STOPS) {
        return Start {
            model: Some(SONNET),
            arm: None,
            mends: false,
        };
    }
    // before the trial's arms are dealt, so that a marked task is in neither
    if all(mechanical, None, 1) {
        return Start {
            model: Some(SONNET),
            arm: None,
            mends: false,
        };
    }
    // one builder before it, on either model, leaves a small change on the session's: a task's price then belongs to its first one's arm
    if !small_too || !all(small, None, 1) {
        return Start::default();
    }
    if state == "small-on-sonnet" || second_bit(ids) {
        Start {
            model: Some(SONNET),
            arm: Some(SONNET),
            mends: false,
        }
    } else {
        Start {
            model: None,
            arm: Some(SESSION),
            mends: false,
        }
    }
}

// Whether `name` is a repair of tests alone, or tasks that each mend tests and have had no builder, where the setting starts such on Sonnet.
fn mends_tests(common: &Path, tree: &Path, lines: &[Value], name: &str) -> bool {
    if let Some(r) = repair_of(name) {
        return mends::repair(common, lines, r);
    }
    let (feature, ids) = feature_ids(name);
    mends::on(common)
        && ids.split(',').all(|id| {
            read(tree, &format!("{feature} {id}")).is_some_and(|t| mends::mends_tests(&t))
                && builders(lines, (feature, id), None) == 0
        })
}

// Whether the second binary digit of the first of `ids` is 1. No decimal digit but the last alternates fast enough: tasks filed in one
// ten are alike, and by the tens digit the halves differed by 21% in price before the trial.
fn second_bit(ids: &str) -> bool {
    let first = ids.split(',').next().unwrap_or_default();
    let number: String = first.chars().filter(char::is_ascii_digit).collect();
    number.parse::<u64>().is_ok_and(|n| n / 2 % 2 == 1)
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

// Whether `t` is marked as mechanical work. The mark alone says it, whatever its kind, its rule or its title.
fn mechanical(t: &TaskFile) -> bool {
    t.other(MECHANICAL) == Some("yes")
}

// Whether the filing of `t` shows a small change to tooling: its kind `local`, its rule served or none (one it changes or adds, or has not
// settled, is not), its first type no Measurement, nothing waiting on it (`blocking`), and its title of no red to mend. Of 244 such
// tasks begun 2026-12-26 to 28, 201 were small by their sections (docs/process/audits/small-changes-on-sonnet.md).
fn small(t: &TaskFile) -> bool {
    let field = |key: &str| t.other(key).unwrap_or_default();
    let rule = field("rule");
    let red = ["is red", "are red", "stands red", "stand red"];
    field("kind") == "local/tooling"
        && (rule.starts_with("serves ") || rule.starts_with("none"))
        && field("blocking") != "yes"
        && !t
            .work_type
            .as_deref()
            .unwrap_or_default()
            .starts_with(MEASUREMENT)
        && !red.iter().any(|r| t.title.contains(r))
}

// How many builders the task `id` of `feature` has had in `lines`, alone or beside others: those started on the model `on`, or all.
// One the session stopped is left out, since that is no stop of its own.
fn builders(lines: &[Value], (feature, id): (&str, &str), on: Option<&str>) -> usize {
    let its = |l: &&Value| {
        let (f, ids) = feature_ids(l["task"].as_str().unwrap_or_default());
        is(l, DISPATCHED)
            && on.is_none_or(|m| l[FIELD] == m)
            && f == feature
            && ids.split(',').any(|i| i == id)
            && stop::of(lines, l).is_none()
    };
    lines.iter().filter(its).count()
}

pub mod mends;

#[cfg(test)]
mod tests;
