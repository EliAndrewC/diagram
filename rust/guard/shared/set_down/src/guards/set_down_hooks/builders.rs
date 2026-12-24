// Whether the runner's builders run, and the brief of a running agent. Which agents are builders, and of which tasks, is
// `l7r_event_log::agents`.

use std::path::Path;

use serde_json::Value;

use l7r_event_log::agents::{meta, prompt_text};

// Whether a builder that the lane's runner started still runs: a held builders' tree in the pool under `common`, for which the
// runner's launch record names a builder whose process lives ([`l7r_lane::lane_wake::launched::working`]; `SET_DOWN_PROC` is a
// test's `/proc`). Such a builder is a process of its own, in no list of the session's, so without this the session would be told
// that nothing runs while the runner's builders are at work.
// PROCESS: SESSION_SET_DOWN_CHECKED.runner_counted
pub(super) fn runner_builds(common: &Path) -> bool {
    let proc = l7r_base::env::opt("SET_DOWN_PROC").unwrap_or_else(|| "/proc".to_owned());
    let record = l7r_lane::lane_wake::launched::path(common);
    l7r_base::builder_pool::read(common).iter().any(|t| {
        !t.free()
            && l7r_lane::lane_wake::launched::working(&record, Path::new(&proc), &t.tree).is_some()
    })
}

// Agent `id`'s description, from its meta, and its prompt as one text. `dir` is the session's `subagents` directory.
pub(super) fn brief_text(dir: &Path, id: &str) -> String {
    let meta = meta(dir, id).unwrap_or(Value::Null);
    let description = meta
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let prompt = prompt_text(&dir.join(format!("agent-{id}.jsonl")));
    format!("{description}\n{prompt}")
}
