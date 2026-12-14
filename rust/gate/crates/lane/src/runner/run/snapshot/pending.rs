//! A TICK A FIX PENDING ELSEWHERE HOLDS, HELD BEFORE THE GATE (477 T196): a change whose feature has a round-arbiter tooling fix
//! open in the candidate, made and pending (`arbiter-fix-landing.json`) on a task this batch does not carry
//! (`reviews::closing::landing::waiting`), would have its ticks refused by the first pass for the fix - an ordering wait (468 T164),
//! held out after a whole attempt. It is held out before the gate the same way ([`super::out::hold_out`]), its row naming the task
//! the fix is pending on, and stays on `staging` for the batch that carries that task. WHY: lane-327 (2026-12-08 14:30Z) ran 3.5
//! minutes, nothing landed, to have 484 T25-T27 and T29 refused for `ask:r376-t24-unrevertable`, made and pending on 477 T187 at
//! f90e39e56b, which develop's snapshot f712f523da lacked (the ruling reached develop by a spec-only lay).
//!
//! A fix open and not yet made is left to the first pass: no batch is known to carry it.
//!
//! A CHANGE WHOSE TASKS ARE ALL TICKED IN THE CANDIDATE IS NOT HELD (477 T210, the tier review of lane-331's f404): promoted and
//! ticked on develop (477 T198), it ticks nothing at its landing - `land`'s `ticked::drop_ticked` drops its tasks before the first
//! pass (461 T254) - so the first pass would land it, and the hold, which must agree with that pass, lets it through too.
//!
//! Nor is one held by a feature whose tasks of it are all ticked (477 T218, seen by 477 T209): a change of two features, its task in
//! the feature a fix holds ticked and its task in the other open, ticks only the other at its landing - the first pass drops the
//! ticked feature's group and asks its fix hold nothing - so only the features of its still-open tasks are asked.

use std::path::Path;

use l7r_gate_reviews::reviews::closing::landing::{self, Ticked};
use serde_json::Value;

use super::HandIn;

/// Each change of `todo` whose ticks wait on a fix pending outside the batch, by its index, and one row a change - the candidate in
/// `tree`, its HEAD the one rule of what the batch carries (`builder_done::holds`).
pub(super) fn held(tree: &Path, todo: &[&HandIn]) -> Vec<(usize, String)> {
    let dir = |f: &str| l7r_gate_task::tick::spec_dir(tree, f);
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
        let mut dirs: Vec<std::path::PathBuf> = h
            .owned()
            .iter()
            .filter(|o| !ticked(o, &dir))
            .filter_map(|(f, _)| dir(f))
            .collect();
        dirs.dedup();
        let waits: Vec<Value> = dirs
            .iter()
            .flat_map(|d| landing::waiting(d, tree, &batch, &l7r_gate_task::builder_done::holds_at))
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

/// Whether the task `(f, t)` is ticked in the candidate, as `land`'s `ticked::drop_ticked` reads a box (tasks.md and the archived
/// tasks, flat or folded into `archive/` parts - `l7r_shared::speckit::tasks::all_text`, 477 T227): the first pass drops it from the
/// landing's tick, so its feature is asked nothing.
fn ticked((f, t): &(String, String), dir: &dyn Fn(&str) -> Option<std::path::PathBuf>) -> bool {
    dir(f).is_some_and(|d| {
        l7r_shared::speckit::tasks::archived(
            &l7r_shared::speckit::tasks::all_text(&d).unwrap_or_default(),
            t,
        )
    })
}

/// A pending entry as a row says it: its trigger, the task it is pending on and its commit.
fn said(e: &Value) -> String {
    let s = |k: &str| e[k].as_str().unwrap_or_default().to_owned();
    let commit: String = s("commit").chars().take(10).collect();
    let at = if commit.is_empty() {
        String::new()
    } else {
        format!(" ({commit})")
    };
    format!(
        "{} is made and pending on {} {}{at}, which this batch does not tick",
        s("trigger"),
        s("feature"),
        s("task")
    )
}

#[cfg(test)]
mod tests {
    /// A pending entry with no commit is said with none: no empty `()` after its task.
    #[test]
    fn an_entry_with_no_commit_is_said_without_one() {
        let e = serde_json::json!({"trigger": "ask:r1", "feature": "477-x", "task": "T9"});
        assert_eq!(
            super::said(&e),
            "ask:r1 is made and pending on 477-x T9, which this batch does not tick"
        );
    }
}
