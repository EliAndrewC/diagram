// THE TASK THAT TAKES A REFUSED STEP OUT, PUT NEXT. A step that its reader refused runs in every builder until some task removes it, so the task
// its row names goes to the head of the priority's list as the verdict is filed. On 2026-12-28 readers refused 27 standing steps, and the tasks
// that remove them stood behind speed-ups of steps all morning.
//
// Ahead of it go only the names the GM called a priority that head the list, and the removals on the list whose refused rows take more minutes a day.
// PROCESS: BUILDER_STEP_WEIGHED.refused_taken_out_next

use std::collections::BTreeMap;
use std::path::Path;

use karo_gate_task_brief::pool_hold::run::prioritize;
use karo_lane::pool_hold::{self, named, run};
use serde_json::Value;

// A task as the lists name it, `standalone S9` or `529 T05`, by the id its row gives, `S9` or `F529.T05`.
fn listed(id: &str) -> String {
    match id.split_once('.') {
        Some((feature, task)) => format!("{} {task}", feature.trim_start_matches('F')),
        None => format!("standalone {id}"),
    }
}

// Each task that a refused row of `rows` names, with the minutes a day of the refused rows that name it.
fn removals(rows: &[Value]) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    for r in rows {
        let stands = r["judged"]["verdict"] == "refuse" && r["state"] != "out";
        if let Some(task) = r["task"].as_str().filter(|_| stands) {
            *out.entry(listed(task)).or_default() += r["minutes_day"].as_f64().unwrap_or_default();
        }
    }
    out
}

// What stands ahead of `name` on the list `on`, in its order, `gm` the names the GM called a priority.
fn ahead(name: &str, on: &[String], gm: &[String], of: &BTreeMap<String, f64>) -> Vec<String> {
    let mut out: Vec<String> = on.iter().take_while(|n| gm.contains(n)).cloned().collect();
    let minutes = |n: &str| of.get(n).copied().unwrap_or_default();
    let more = |n: &&String| minutes(n) > minutes(name) && !out.contains(n);
    let mut dearer: Vec<String> = on.iter().filter(more).cloned().collect();
    dearer.sort_by(|a, b| minutes(b).total_cmp(&minutes(a)));
    out.extend(dearer);
    out
}

// The task that the refused row of `step` in the list `text` names, put on the priority's list of `tree`'s clone at `utc`; what was done, in words.
pub(super) fn placed(tree: &Path, text: &str, step: &str, utc: &str) -> String {
    let whole: Value = serde_json::from_str(text).unwrap_or_default();
    let rows = whole["steps"].as_array().cloned().unwrap_or_default();
    let row = rows.iter().find(|r| r["step"] == step);
    let Some(id) = row.and_then(|r| r["task"].as_str()) else {
        return "; its row names no task, so nothing is put first: file the task that takes the step out, name it in the row's \"task\", and run this again".to_owned();
    };
    let name = listed(id);
    let first = |n: &str| {
        let (feature, task) = n.split_once(' ').unwrap_or(("", n));
        prioritize::run(tree, (task, feature, false), utc)
    };
    let common = karo_gate_core::codeid::common_git_dir(tree).unwrap_or_default();
    let list =
        || run::worked(&common).map_or_else(|| run::standing_priority(&common), |r| r.priority);
    let gm: Vec<String> = named::read(&common).into_iter().map(|n| n.name).collect();
    let mut before = ahead(&name, &list(), &gm, &removals(&rows));
    // a task put first is let go of a hold, and one held is held for a reason of its own
    let held = pool_hold::read(&common);
    before.retain(|n| pool_hold::holding(&held, n).is_none());
    if before.contains(&name) {
        return format!("; {name}, which takes it out, heads the list on the GM's word already");
    }
    let put = first(&name);
    if put.code != 0 {
        return format!("; {name}, which its row names, was not put first ({}): name the open task that takes the step out in the row's \"task\", and run this again", put.stderr.trim());
    }
    for n in before.iter().rev() {
        first(n);
    }
    let at = list().iter().position(|n| *n == name).map_or(0, |i| i + 1);
    format!("; {name}, which takes it out, stands at place {at} of the priority's list")
}

#[cfg(test)]
mod tests;
