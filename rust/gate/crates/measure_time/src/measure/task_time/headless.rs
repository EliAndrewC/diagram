// THE HEADLESS BUILDERS (477 T746): the lane runner's run-list builders (477 T416) are `claude` sessions of their own, one a pool
// tree, never a session's subagents, so no `SubagentStart` names them and no `make task-start` marks their task: their hooks log
// their lines under whatever feature the tree fell back to, with no task, and the breakdown booked them to no landed task (2026-12-17:
// `SINCE=24h` named builder minutes for 2 of 52 landed tasks, while ten sampled runner builders carried ~716 min). Each such
// session is known by its transcript's (`<projects>/<project>/<sid>.jsonl`) first prompt, whose first line is a brief's marker
// (`BUILDER-BRIEF <feature> <task> ...`, `l7r_shared::builder_brief`): its lines are retagged with that feature and task and
// marked [`MARK`], and the booking books its turns as a builder's (`builders: ...`) and its span as the task's builder minutes,
// its blocking walked as a session's own.

use std::collections::HashMap;
use std::hash::BuildHasher;
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde_json::Value;

use super::super::events::{names, or_s, s, Event};
use super::book::Key;

// The field a headless builder's retagged lines carry.
pub const MARK: &str = "headless";

// How many of a transcript's opening records are read for its first prompt: a session's opening records before it (its agent
// setting, owner, route and queue lines) were 6 in 477 T746's own runner transcript (2026-12-17); 40 is a GUESS margin over
// them.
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

// Each of `sids` whose transcript under `projects` opens on a brief's marker, with the (feature, task) it names - its feature the
// one of `features` whose number it is, else the number as written.
#[must_use]
pub fn briefed(sids: &[String], projects: &Path, features: &[String]) -> HashMap<String, Key> {
    let projects_in = names(projects);
    let mut out = HashMap::new();
    for sid in sids.iter().filter(|s| !s.is_empty()) {
        let marker = projects_in
            .iter()
            .find_map(|p| first_prompt(&projects.join(p).join(format!("{sid}.jsonl"))))
            .and_then(|text| l7r_shared::builder_brief::parse(text.lines().next()?));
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

// `lines` of a briefed session retagged: its feature, its task where the line named none (or only the mark's), and [`MARK`].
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
