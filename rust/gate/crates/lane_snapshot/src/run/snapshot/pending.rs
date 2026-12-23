// A tick held by a fix that is pending elsewhere, found before the gate. A feature may have a round-arbiter tooling fix open in the
// candidate that is made and pending on a task this batch does not carry: its `pending` row in the candidate's own `arbiter.jsonl`
// names that task (`reviews::closing::landing::waiting`). The first pass would refuse the ticks of a change of that feature, and
// the change would be held out only after a whole attempt. It is held out before the gate the same way ([`super::out::hold_out`]),
// its row naming the task the fix is pending on, and stays on `staging` for the batch that carries that task.
//
// A fix open and not yet made holds nothing here: the first pass refuses the ticks, since no batch is known to carry it. This hold
// must agree with the first pass, so it lets through two kinds of change which that pass lands:
//
// - A change whose tasks are all ticked in the candidate, promoted and ticked on develop, ticks nothing at its landing: `land`'s
//   `ticked::drop_ticked` drops its tasks before the first pass.
// - A change of two features may have its task ticked in the one a fix holds and open in the other. It ticks only the other, so
//   only the features of its still-open tasks are asked.
//
// PROCESS: TASK_TICK_BRANCH.landing_ticks_nothing

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use l7r_gate_reviews::reviews::closing::landing::{self, Ticked};
use serde_json::Value;

use super::HandIn;

// Each change of `todo` whose ticks wait on a fix pending outside the batch, by its index, and one row a change. The candidate is
// in `tree`, and its HEAD says what the batch carries, as everywhere (`builder_done::holds`).
pub(super) fn held(tree: &Path, todo: &[&HandIn]) -> Vec<(usize, String)> {
    let dir = |f: &str| l7r_gate_task_base::place::spec_dir(tree, f);
    let name = |d: &Path| {
        d.file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
    };
    let batch: Vec<Ticked> = todo
        .iter()
        .flat_map(|h| h.owned())
        .filter_map(|(f, t)| Some((name(&dir(&f)?), t)))
        .collect();
    let mut out = Vec::new();
    for (i, h) in todo.iter().enumerate() {
        // each feature it still ticks tasks of, with those tasks: a fix that a builder is working on holds only some of them
        let mut dirs: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
        for (f, t) in h.owned().into_iter().filter(|o| !ticked(o, &dir)) {
            if let Some(d) = dir(&f) {
                dirs.entry(d).or_default().push(t);
            }
        }
        let waits: Vec<Value> = dirs
            .iter()
            .flat_map(|(d, ticks)| landing::waiting(d, tree, &batch, ticks))
            .collect();
        if waits.is_empty() {
            continue;
        }
        let on: Vec<String> = waits.iter().map(said).collect();
        out.push((
            i,
            format!(
                "{} {}: tick held before the gate - the round arbiter's tooling fix {} (477 T196)",
                h.feature,
                h.tasks.join(" "),
                on.join("; ")
            ),
        ));
    }
    out
}

// Whether the task `(f, t)` is ticked in the candidate, by the same reading as `land`'s `ticked::drop_ticked`: `tasks.md` and the
// archived tasks, flat or in parts under `archive/` (`l7r_records::features::tasks::all_text`). The first pass drops such a task
// from the landing's tick, so its feature is asked nothing.
fn ticked((f, t): &(String, String), dir: &dyn Fn(&str) -> Option<std::path::PathBuf>) -> bool {
    dir(f).is_some_and(|d| {
        l7r_records::features::tasks::archived(
            &l7r_records::features::tasks::all_text(&d).unwrap_or_default(),
            t,
        )
    })
}

// A pending row as the hold's row says it: its fix and the task it is pending on (`<feature number> <task>`).
fn said(e: &Value) -> String {
    let s = |k: &str| e[k].as_str().unwrap_or_default().to_owned();
    format!(
        "{} is made and pending on {}, which this batch does not tick",
        s("fix_of"),
        s("task")
    )
}

#[cfg(test)]
mod tests;
