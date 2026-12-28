// EACH VERDICT ON A TASK'S PROCESS RULE, KEPT AS A ROW, so that `make process-changes` can say what the reviewer's strictness is worth. The
// record holds the last verdict alone where the answers did not change, and so forgets a block that was withdrawn.
//
// A ROW: `task`, `reviewed` (the day), `by`, `rule` (the task's field), `answers_sha256` (the field and the answers judged), and `blocked`,
// which of the criterion's four ids the verdict blocked on, none where the rule was clear. A block followed by a clear row on other answers
// was borne out; one followed by a clear row on the same answers was withdrawn, or overruled where the round arbiter wrote that row.
// A row that blocked on `Attempts` says of each whether it asked more of the work (`left_out`), and a clear row by `make decide` ends a block
// settled by naming them, with no review (`alone/named.rs`).
//
// A verdict on a rule judged alone is marked so (`alone`) and holds its decisions: those rows are counted against the round cap, and the round
// arbiter reads them (`review_record::alone_rounds`).
//
// A section's verdict may be recorded twice, by its task and by its blocks: the same row twice, which the reader takes for one.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_verdicts_kept

use std::path::Path;

use l7r_records::features::review_record::{ALONE, ARBITER, RULE_ROUNDS};
use serde_json::{json, Value};

use super::super::lint::task_line::line_of;
use super::super::once;
use super::super::rule;
use super::super::sections::task_sections;
use super::alone::{answers_sha, named::LEFT_OUT};
use super::FOUND;

// The ids of the criterion (`PROCESS_CHANGE_NAMES_ITS_RULE/criteria.md`), one a way in which the rule can be wrong.
const IDS: [&str; 4] = ["Process rule", "Attempts", "Reasons", "No rule"];

// Which of [`IDS`] the `decisions` of a verdict block on.
fn blocked(decisions: &Value) -> Vec<&'static str> {
    let against = |id: &str| {
        let all = decisions.as_array().into_iter().flatten();
        let mut own = all.filter(|d| d["id"] == id);
        own.any(|d| d["ruling"] == "NOT LEGITIMATE")
    };
    IDS.into_iter().filter(|id| against(id)).collect()
}

// The row of `task` as its line and section stand in `spec_dir`.
fn row(spec_dir: &Path, task: &str, by: &str, day: &str, blocked: &[&str]) -> Value {
    let boxes = once::text(&spec_dir.join("tasks.md"));
    let line = line_of(&boxes, task).unwrap_or_default();
    let section = task_sections(&once::text(&spec_dir.join("plan.md")))
        .remove(task)
        .unwrap_or_default();
    json!({
        "task": task, "reviewed": day, "by": by, "rule": rule::of_line(line).unwrap_or_default(),
        "answers_sha256": answers_sha(line, &section), "blocked": blocked,
    })
}

fn push(out: &mut Value, row: Value) {
    let rows = out.as_object_mut();
    let rows = rows.map(|o| o.entry(RULE_ROUNDS).or_insert(json!([])));
    if let Some(rows) = rows.and_then(Value::as_array_mut) {
        rows.push(row);
    }
}

// A row in `out` for each task that the verdict `review` says its reviewer searched for, by its `decisions`.
pub(in crate::plan) fn keep(
    out: &mut Value,
    spec_dir: &Path,
    review: &Value,
    (by, day): (&str, &str),
) {
    let blocked = blocked(&review["decisions"]);
    let found = review[FOUND].as_array().into_iter().flatten();
    let decisions = review["decisions"].as_array().into_iter().flatten();
    let left: Vec<&Value> = decisions
        .filter(|d| d["ruling"] == "NOT LEGITIMATE")
        .filter_map(|d| d[LEFT_OUT].as_array())
        .flatten()
        .collect();
    for task in found.filter_map(|r| r["task"].as_str()) {
        let mut row = row(spec_dir, task, by, day, &blocked);
        if !left.is_empty() {
            row[LEFT_OUT] = json!(left);
        }
        if review[ALONE] == true {
            row[ALONE] = json!(true);
            row["verdict"] = review["verdict"].clone();
            row["decisions"] = review["decisions"].clone();
        }
        push(out, row);
    }
}

// A clear row of `task`, whose block its own answers settled.
pub(super) fn cleared(out: &mut Value, spec_dir: &Path, task: &str, (by, day): (&str, &str)) {
    push(out, row(spec_dir, task, by, day, &[]));
}

// The round arbiter's acceptance of `tasks`: a clear row for each whose rule had been judged.
pub(in crate::plan) fn accepted(out: &mut Value, spec_dir: &Path, tasks: &[String], day: &str) {
    for task in tasks {
        let rows = out[RULE_ROUNDS].as_array().into_iter().flatten();
        if rows.into_iter().any(|r| r["task"] == task.as_str()) {
            push(out, row(spec_dir, task, ARBITER, day, &[]));
        }
    }
}

#[cfg(test)]
mod tests;
