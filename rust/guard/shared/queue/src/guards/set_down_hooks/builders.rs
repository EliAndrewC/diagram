// THE BUILDERS AND THE GM'S QUESTIONS (449 T268): which open tasks an open GM question holds, whether the runner's builders run, and a
// running agent's brief; split out of `set_down_hooks.rs` past the file-scale bar. Which agents are builders, and of which tasks, is
// `l7r_event_log::agents` (497 T93).

use std::path::Path;

use serde_json::Value;

use super::{re, rows};
use l7r_base::state::field;
use l7r_event_log::agents::{meta, prompt_text};

// Does a task wait on the GM's answer (449 T268, the session's note 2026-11-22: "a task whose line waits on the GM (T252, filed for his
// answer) shouldn't be named as the next to start")? An open question of the feature's GM-review queue (`gm-review.jsonl`, a
// `question` row `owed` or `kept`, `make gm-review`'s two open states, the GM not yet reviewing it: [`crate::builder_queue::gm::open`],
// the one reading) names it in its text - T252's kept question ends "(T252)". Its end is recorded: the GM's answer moves the row out
// of those states or gives it a `reviewed` date (477 T507: `make gm-reviewed` leaves it `kept`), and the task can start. The
// question's text alone is read, not its `source`, which names the task that asked it (T252's names T228).
// GUARD_EDIT_OK: feature 477 T507 - one open-question reading, a reviewed one holding nothing
pub(super) fn asks_the_gm(root: &Path, feature: &str, id: &str) -> Result<bool, String> {
    let named = re(&format!(r"\b{}\b", fancy_regex::escape(id)));
    Ok(
        rows(&root.join("specs").join(feature).join("gm-review.jsonl"))?
            .iter()
            .any(|r| {
                crate::builder_queue::gm::open(r)
                    && named.is_match(field(r, "question")).unwrap_or(false)
            }),
    )
}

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
