//! A TICK A FIX PENDING ELSEWHERE HOLDS, HELD BEFORE THE GATE (477 T196): a change whose feature has a round-arbiter tooling fix
//! open in the candidate, made and pending (`arbiter-fix-landing.json`) on a task this batch does not carry
//! (`reviews::closing::landing::waiting`), would have its ticks refused by the first pass for the fix - an ordering wait (468 T164),
//! held out after a whole attempt. It is held out before the gate the same way ([`super::out::hold_out`]), its row naming the task
//! the fix is pending on, and stays on `staging` for the batch that carries that task. WHY: lane-327 (2026-12-08 14:30Z) ran 3.5
//! minutes, nothing landed, to have 484 T25-T27 and T29 refused for `ask:r376-t24-unrevertable`, made and pending on 477 T187 at
//! f90e39e56b, which develop's snapshot f712f523da lacked (the ruling reached develop by a spec-only lay).
//!
//! A fix open and not yet made is left to the first pass: no batch is known to carry it.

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
        let mut dirs: Vec<std::path::PathBuf> =
            h.owned().iter().filter_map(|(f, _)| dir(f)).collect();
        dirs.dedup();
        let waits: Vec<Value> = dirs
            .iter()
            .flat_map(|d| landing::waiting(d, tree, &batch, &l7r_gate_task::builder_done::holds))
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
