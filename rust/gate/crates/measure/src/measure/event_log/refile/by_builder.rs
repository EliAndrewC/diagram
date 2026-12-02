//! The re-file's within-log rule (feature 471 T01, 451 T163): an agent's line booked to the clone's mark, whose own description names
//! no task, re-booked to the task its builder's reading names - as 451 T161's writer books such a line now
//! (`event_log_hooks/filed.rs`, "A LINE IS ITS EDITOR'S"; the one reader `set_down_hooks::agent_builder`). WHY: the writer before
//! T161 booked those lines to the mark, so the sheet bundle's edits of `reviews/owed.rs`, `prereq.rs`, their tests and
//! `gen_tests_seat.rs` (agent a6ed2241ba6a59166, described `449 sheet bundle (fresh 3): ...`, its prompt `449 bundle T312, ...`) sat
//! under T317 in 449's log, and the re-file's other rules move lines between features and never re-task one within its log (observed
//! 2026-11-22; counted 2026-12-01, method: `make events-refile DRY=1` on this clone's logs, its `re-tasked` lines).
//!
//! A line is re-booked only where all hold: its agent (an Agent call's or a `SubagentStart`/`Stop`'s `aid`, else its `by`) has a
//! description naming no task (one that names one is the BY BRIEF rule's); its builder's reading names a feature that is the log's own
//! and at least one task; and the line's task is the log's feature's task in force at the line's time (the mark), none of those
//! tasks. Its task becomes the reading's first, as the writer's. Idempotent: a re-booked line carries a task of the reading, which the
//! rule leaves.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::{first, text_m, Facts};

/// The `subagents` directory of session `sid` under `projects` (`<projects>/<project>/<sid>/subagents`), the first that exists.
pub(super) fn subagents(projects: &Path, sid: &str) -> Option<PathBuf> {
    super::super::super::events::names(projects)
        .into_iter()
        .map(|p| projects.join(p).join(sid).join("subagents"))
        .find(|d| d.is_dir())
}

/// The agent a line is of: an Agent call's or a subagent start or stop's `aid`, else the line's `by`; "" for the main session's own.
fn agent(e: &Map<String, Value>) -> String {
    let ev = text_m(e, "ev");
    let aid = text_m(e, "aid");
    if !aid.is_empty()
        && (text_m(e, "tool") == "Agent" || ev == "SubagentStart" || ev == "SubagentStop")
    {
        return aid;
    }
    text_m(e, "by")
}

/// Line `raw` of `feature`'s log, re-booked to its builder's task where the rule above places it; None to leave it as written.
pub(super) fn retask(facts: &mut Facts, feature: &str, raw: &str) -> Option<String> {
    let Ok(Value::Object(mut e)) = serde_json::from_str::<Value>(raw) else {
        return None;
    };
    let task = text_m(&e, "task");
    let id = agent(&e);
    if task.is_empty() || id.is_empty() {
        return None;
    }
    let at = super::ts(&text_m(&e, "t")).ok()?;
    if facts.in_force(feature, at).as_deref() != Some(task.as_str()) {
        return None;
    }
    let brief = facts.brief(&e);
    if first(&facts.task_named, &brief).is_some() {
        return None;
    }
    let sid = text_m(&e, "sid");
    let dir = facts
        .subagents
        .entry(sid.clone())
        .or_insert_with(|| subagents(&facts.projects, &sid))
        .clone()?;
    let (number, tasks) = l7r_shared::guards::set_down_hooks::agent_builder(&dir, &id)?;
    if facts.named(&number).as_deref() != Some(feature) || tasks.contains(&task) {
        return None;
    }
    e.insert("task".into(), Value::from(tasks.first()?.clone()));
    Some(Value::Object(e).to_string())
}

#[cfg(test)]
mod tests;
