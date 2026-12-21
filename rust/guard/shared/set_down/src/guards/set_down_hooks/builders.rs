// THE BUILDERS (449 T268): whether the runner's builders run, and a running agent's brief (which open tasks an open GM question
// holds moved to `l7r_queue::builder_queue::readings` with the waits it answers, 499 T90); split out of `set_down_hooks.rs` past the file-scale bar. Which agents are builders, and of which tasks, is
// `l7r_event_log::agents` (497 T93).

use std::path::Path;

use serde_json::Value;

use l7r_event_log::agents::{meta, prompt_text};

// DOES A BUILDER THE LANE'S RUNNER STARTED STILL RUN (494 T46): a builders' tree the pool under `common` holds, where the runner's
// launch record names a builder whose process lives ([`l7r_lane::lane_wake::launched::working`]; `SET_DOWN_PROC`, a test's
// `/proc`). Such a builder is a process of its own, in no list of the session's. WHY: at 01:08Z on 2026-12-19 the coordinator's
// Stop was refused as "nothing is running" on the start 496 T01's builder made in its pool tree, five runner builders at work.
// GUARD_EDIT_OK: feature 494 T46 - fixing a guard that holds correct work: the runner's live builders count as running
pub(super) fn runner_builds(common: &Path) -> bool {
    let proc = l7r_base::env::opt("SET_DOWN_PROC").unwrap_or_else(|| "/proc".to_owned());
    let record = l7r_lane::lane_wake::launched::path(common);
    l7r_base::builder_pool::read(common).iter().any(|t| {
        !t.free()
            && l7r_lane::lane_wake::launched::working(&record, Path::new(&proc), &t.tree).is_some()
    })
}

// GUARD_EDIT_OK: feature 468 T142 - an agent's description and prompt, for the owed list's in-flight pass
// Agent `id`'s description (its meta's) and prompt as one text, in the session's `subagents` directory `dir` (468 T142).
pub(super) fn brief_text(dir: &Path, id: &str) -> String {
    let meta = meta(dir, id).unwrap_or(Value::Null);
    let description = meta
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let prompt = prompt_text(&dir.join(format!("agent-{id}.jsonl")));
    format!("{description}\n{prompt}")
}
