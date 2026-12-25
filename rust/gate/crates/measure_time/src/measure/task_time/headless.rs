// The headless builders: the lane runner's run-list builders. Each is a `claude` session of its own, one a pool tree, and no
// session's subagent. So no `SubagentStart` names it and no `make task-start` marks its task, and its hooks log its lines with
// no task, under whatever feature the tree fell back to. Read as they stand, those lines would book its work to no landed task.
//
// Such a session is known by the first prompt of its transcript (`<projects>/<project>/<sid>.jsonl`), whose first line is a
// brief's marker (`BUILDER-BRIEF <feature> <task> ...`, `l7r_lane_facts::builder_brief`). Its lines are retagged with that feature
// and task and marked [`MARK`]. The booking then books its turns as a builder's (`builders: ...`) and its span as the task's
// builder minutes, and walks its blocking as a session's own.

use std::collections::HashMap;
use std::hash::BuildHasher;
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde_json::Value;

use super::super::events::{names, or_s, s, Event};
use super::book::Key;

// The field a headless builder's retagged lines carry.
pub const MARK: &str = "headless";

// How many of a transcript's opening records are read to find its first prompt. A runner's transcript had 6 records before it
// (agent setting, owner, route and queue lines); 40 is a GUESS at a safe margin.
// PROCESS: NONE
const OPENING: usize = 40;

// The first prompt of the transcript at `path`: its first `user` record's text, a string or its first text block.
fn first_prompt(path: &Path) -> Option<String> {
    let file = std::fs::File::open(path).ok()?;
    let user = BufReader::new(file)
        .lines()
        .take(OPENING)
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .find(|v| v.get("type").and_then(Value::as_str) == Some("user"))?;
    let content = user.pointer("/message/content")?;
    match content {
        Value::String(text) => Some(text.clone()),
        Value::Array(blocks) => blocks
            .iter()
            .find_map(|b| b.get("text").and_then(Value::as_str))
            .map(str::to_owned),
        _ => None,
    }
}

// Each of `sids` whose transcript under `projects` opens on a brief's marker, with the (feature, task) it names. The feature is
// the one of `features` with that number, else the number as written.
#[must_use]
pub fn briefed(sids: &[String], projects: &Path, features: &[String]) -> HashMap<String, Key> {
    let projects_in = names(projects);
    let mut out = HashMap::new();
    for sid in sids.iter().filter(|s| !s.is_empty()) {
        let marker = projects_in
            .iter()
            .find_map(|p| first_prompt(&projects.join(p).join(format!("{sid}.jsonl"))))
            .and_then(|text| l7r_lane_facts::builder_brief::parse(text.lines().next()?));
        if let Some(m) = marker {
            let feature = features
                .iter()
                .find(|f| f.split('-').next() == Some(m.feature.as_str()))
                .cloned()
                .unwrap_or(m.feature);
            out.insert(sid.clone(), (feature, m.task));
        }
    }
    out
}

// `lines` of a briefed session retagged: its feature, its task where the line named none (or only the mark did), and [`MARK`].
pub fn retag<S: BuildHasher>(lines: &mut [Event], briefed: &HashMap<String, Key, S>) {
    for e in lines.iter_mut() {
        let Some((feature, task)) = briefed.get(&s(e, "sid")) else {
            continue;
        };
        e.insert("feature".to_owned(), Value::String(feature.clone()));
        if or_s(e, "task").is_empty() || e.get("fallback").and_then(Value::as_bool) == Some(true) {
            e.insert("task".to_owned(), Value::String(task.clone()));
            e.remove("fallback");
        }
        e.insert(MARK.to_owned(), Value::Bool(true));
    }
}
