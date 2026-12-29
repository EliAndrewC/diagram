// A TASK WHOSE PROCEDURE REPLACES THE PLAN REVIEW: its line tags a procedure (`[procedure: <name>]`, [`karo_records::procedure`]) whose
// file says `replaces: plan review`. Its plan review is judged on its close-out record, the row `make procedure-close` writes into
// plan review record (`"as": "procedure"`), never on a CLEAR verdict: the plan crate's judgment ([`super::status`]) holds the tick, the
// push and the landing's first pass (`karo-gate plan decided`) until that row is written, and leaves the task's own section out of every
// block it owes (`make plan-delta` bundles none of it). The builder-stop hold and the hand-in ask neither: the close-out's
// process-format runs and triage are the session's dispatches after the hand-in, so a hold there would wait on what cannot run yet.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK`

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use karo_records::procedure::{self, Replaces};
use serde_json::Value;

use super::status::text_of;

// The trailer a hand-in that wrote its ledger rows puts in its commit's message (`hand_in/rows.rs` of the `land_hand_in` crate writes
// it): what tells a hand-in from a session's commit once a carry has settled its ref away.
pub const HAND_IN_MARK: &str = "Ledger-rows: written by the hand-in (486 T09)";

// The value of a close-out row's `as`, beside the reviewers' names a verdict row carries.
pub const AS: &str = "procedure";

// The tree a spec directory stands in, open or closed.
pub(super) fn root_of(spec_dir: &Path) -> PathBuf {
    karo_records::features::lookup::place_of(spec_dir).0
}

// A feature's tasks whose procedure replaces the plan review ([`replacing`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Replacing {
    // the feature's number, which a hold's command names
    pub number: String,
    // each such task and its procedure's name
    pub tasks: BTreeMap<String, String>,
    // each close-out task and the conversion it closes (its feature and task): `make procedure-close` of the conversion records both
    pub closes: BTreeMap<String, (String, String)>,
}

// Each task of `tasks` (feature `number`'s task lines) whose tag names a procedure under `root` that replaces the plan review, with
// the procedure's name. A tag with no file, or a file the reader refuses, replaces nothing here: the task runs the default, its plan
// review owed as any other's.
pub(super) fn replacing(root: &Path, tasks: &str, number: &str) -> Replacing {
    let mut closes = BTreeMap::new();
    let tasks = tasks
        .lines()
        .filter_map(|line| {
            let task = super::sections::boxed(line)?.1.to_owned();
            if let Some(closed) = procedure::close_out::closes(line) {
                closes.insert(task.clone(), closed);
            }
            let name = procedure::of(line)?.ok()?;
            let found = procedure::find(root, &name).ok()??;
            (found.replaces == Replaces::PlanReview).then_some((task, name))
        })
        .collect();
    Replacing {
        number: number.to_owned(),
        tasks,
        closes,
    }
}

// [`replacing`] of a feature's directory: its tasks.md and tasks-done.md read whole, the procedures under its tree.
pub(super) fn replacing_in(spec_dir: &Path) -> Replacing {
    let tasks = karo_records::features::tasks::joined(
        &super::once::tasks(spec_dir),
        &super::once::tasks_done(spec_dir),
    );
    let dir = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    replacing(
        &root_of(spec_dir),
        &tasks,
        dir.split('-').next().unwrap_or_default(),
    )
}

// Whether `review` (a feature's plan review record) holds `task`'s close-out: its row written by `make procedure-close`.
pub(super) fn closed(review: &Value, task: &str) -> bool {
    review
        .get("tasks")
        .and_then(|t| t.get(task))
        .is_some_and(|row| {
            text_of(row, "as") == Some(AS) && text_of(row, "verdict") == Some("CLEAR")
        })
}

// What a hold says of `task`, one of `found`, its procedure `name` and its close-out unrecorded.
pub(super) fn owed_reason(found: &Replacing, task: &str, name: &str) -> String {
    let closes = found.closes.get(task);
    let (number, closed) = closes.map_or((found.number.as_str(), task), |(f, t)| (f, t));
    format!("{task} runs procedure {name}, which replaces the plan review: its close-out is unrecorded - run the close-out its file names (docs/process/procedures/{name}.md), then make procedure-close F={number} T={closed} FORMAT=<verdict file> TRIAGE=<claims-triaged reply>")
}

// The hold on `task` of `spec_dir`: None where its line tags no procedure replacing the plan review, or its close-out is recorded.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
pub(super) fn held(spec_dir: &Path, task: &str) -> Option<String> {
    let mut found = replacing_in(spec_dir);
    let name = found.tasks.remove(task)?;
    let review = super::once::record(spec_dir);
    if closed(&review, task) {
        return None;
    }
    Some(owed_reason(&found, task, &name))
}

// The tick's ask of a procedure task: `(permitted, what to print)`. Its close-out owed and no `escaped` reason, refused on [`held`]'s
// reason; a reason under the floor every escape shares, refused for it; one at the floor opens `procedure-close-owed` as any row the
// gate holds (`escape_when_held`), logged and written to the bypass records with the hold, as `tick_gate_in` writes its own. Nothing
// owed, the tick proceeds and a reason given is told to go, written nowhere.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.escape_when_held`
pub fn gate_in(spec_dir: &Path, root: &Path, escaped: Option<&str>, task: &str) -> (bool, String) {
    let escaped = escaped.filter(|e| !e.is_empty());
    let Some(why_held) = held(spec_dir, task) else {
        let said = escaped.map_or_else(String::new, |_| {
            "tick: the plan gate owes nothing - drop PLAN_REVIEW_OK".to_owned()
        });
        return (true, said);
    };
    let Some(why) = escaped else {
        return (false, why_held);
    };
    if !karo_base::escape::enough(why.trim()) {
        super::guard_log("blocked", why, "PLAN_REVIEW_OK-no-reason");
        return (false, "tick: PLAN_REVIEW_OK needs a REASON, not just a value - two words and eight characters.".to_owned());
    }
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    // ESCAPE RECORDED HERE: PLAN_REVIEW_OK as procedure
    super::guard_log("escaped", &format!("{name}: {why}"), "plan-review-ok");
    let held = serde_json::json!([super::held_row(
        &karo_records::features::lookup::place_of(spec_dir).1,
        "procedure-close-owed",
        &[]
    )]);
    super::bypass_record(root, &format!("tick {name}"), why, Some(held), Some(task));
    (true, format!("tick: {task}'s close-out BYPASSED - {why} (recorded in the bypass records - `make audit` lists them)"))
}

// Whether `task` of `spec_dir` runs a procedure that replaces the plan review, recorded or not.
pub(super) fn replaces_review(spec_dir: &Path, task: &str) -> bool {
    procedure_of(spec_dir, task).is_some()
}

// The procedure `task` of `spec_dir` runs in the plan review's place, by its name; none where its line tags no such one.
#[must_use]
pub fn procedure_of(spec_dir: &Path, task: &str) -> Option<String> {
    of_task(spec_dir, task).tasks.remove(task)
}

// [`replacing_in`] as far as `task` asks it: a standalone task's own line answers, and the thousands of others are not read.
fn of_task(spec_dir: &Path, task: &str) -> Replacing {
    karo_records::features::task_view::own_lines(spec_dir, task).map_or_else(
        || replacing_in(spec_dir),
        |own| replacing(&root_of(spec_dir), &own, ""),
    )
}

// The rows the push of `range` owes, each its file, rule and reason (`karo-gate plan push`). At a review tier past the builder's no
// builder's plan review is owed at the push: the tier's own batched review is asked in its place, [`super::tier_review_owed`]. But a
// procedure task's close-out is no builder's review and is held at every tier: the push's `procedure-close-owed` rows are asked beside it.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
pub(super) fn push_rows(root: &Path, range: &str) -> Vec<(String, &'static str, String)> {
    let tier = karo_lane_facts::knobs::review_tier_at(root);
    let owed = super::task::push_owed(root, range, "HEAD");
    if tier.at_builder() {
        return owed;
    }
    let mut rows: Vec<_> = owed
        .into_iter()
        .filter(|(_, rule, _)| *rule == "procedure-close-owed")
        .collect();
    rows.extend(super::tier_review_owed(root, range, tier));
    rows
}

#[cfg(test)]
mod tests;
