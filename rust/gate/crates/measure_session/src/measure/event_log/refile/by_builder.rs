// The re-file's within-log rule: an agent's line that was booked to the mark (the task its log's feature had started last), because its
// own description names no task, re-booked to the task its builder's reading names. That reading is the feature and tasks its description
// opens with, else its prompt's first line, else those of the builder that dispatched it.
//
// WHY. The oldest lines of such agents were booked to the mark, so a builder's edits stood under whatever task the feature had started
// last. The writer now files such a line by its builder's reading (`event_log_hooks/filed.rs`), through the same reader as this rule,
// `karo_event_log::agents::agent_builder`. No other rule of the re-file corrects a wrong task within a log.
//
// THE RULE. A line is re-booked only where all of these hold:
// - its agent (an Agent call's or a `SubagentStart`/`Stop`'s `aid`, else its `by`) has a description that names no task;
// - its builder's reading names the log's own feature and at least one task;
// - the line's task is the mark, the task the log's feature had in force at the line's time, and is none of those tasks.
//
// Its task becomes the first the reading names, as the writer's does. A re-booked line carries a task of the reading, so a second run
// leaves it.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::{first, text_m, Facts};

// The `subagents` directory of session `sid` under `projects` (`<projects>/<project>/<sid>/subagents`), the first that exists.
pub(super) fn subagents(projects: &Path, sid: &str) -> Option<PathBuf> {
    super::super::super::events::names(projects)
        .into_iter()
        .map(|p| projects.join(p).join(sid).join("subagents"))
        .find(|d| d.is_dir())
}

// The agent a line is of: an Agent call's or a subagent start or stop's `aid`, else the line's `by`; "" for the main session's own.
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

// Line `raw` of `feature`'s log, re-booked to its builder's task where the rule above places it; None to leave it as written.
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
    let (number, tasks) = karo_event_log::agents::agent_builder(&dir, &id)?;
    if facts.named(&number).as_deref() != Some(feature) || tasks.contains(&task) {
        return None;
    }
    e.insert("task".into(), Value::from(tasks.first()?.clone()));
    Some(Value::Object(e).to_string())
}

#[cfg(test)]
mod tests;
