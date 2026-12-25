// Reads which running agents are builders and of which tasks, what a page session's brief names, and which agent dispatched
// another. The event log and the guards on builders, set-downs and checks all need this. It lives in this crate because those
// guards' crates build on it and it builds on none of them.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use serde_json::Value;

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A builder's brief opens with its feature number. Only the description of an agent that the session dispatched is asked
// ([`builder_brief`]).
static BRIEF: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(\d{3})\b"));
// A task id in a brief, or a range of them (`T289-T300`): the first id's number and letter, then the last's.
static TASK_ID: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b([ST])(\d+)([a-z]?)(?:-[ST](\d+)([a-z]?))?\b"));

// The feature number and the tasks that agent `id` builds, read from its meta file in the session's `subagents` directory `dir`;
// None for any agent but a builder, which is one that the session itself dispatched.
//
// A pool builder's prompt holds the marker that `make builder-brief` prints (`BUILDER-BRIEF 451 T340 KIND=fix ... TREE=...`), and
// that is asked first, because such a builder's description need not open with its feature number (`Fix: 451 T340 orphaned
// sleeps`). A marker that names no task id falls to the description.
//
// A description must open with the feature number. Its tasks are the ids before its first colon (`449 T271: ...`, `449 bundle T258,
// T268, T269: ...`). The brief of a bundle may name none there (`449 record bundle: nine ...`); its ids are then taken from the
// first line of the prompt, which is the first record of the agent's own transcript.
#[must_use]
pub fn builder_brief(dir: &Path, id: &str) -> Option<(String, Vec<String>)> {
    let description = dispatched(dir, id)?;
    let prompt = prompt_text(&dir.join(format!("agent-{id}.jsonl")));
    if let Some(marker) = l7r_lane_facts::builder_brief::parse(&prompt) {
        let tasks = task_ids(&marker.task);
        if !tasks.is_empty() {
            return Some((marker.feature, tasks));
        }
    }
    let number = BRIEF.captures(&description).ok().flatten()?[1].to_owned();
    let head = description.split(':').next().unwrap_or_default();
    let mut tasks = task_ids(head);
    if tasks.is_empty() {
        tasks = task_ids(prompt.lines().next().unwrap_or_default());
    }
    (!tasks.is_empty()).then_some((number, tasks))
}

// A task id, and the feature number before it where one stands there.
static NAMED: LazyLock<Regex> = LazyLock::new(|| re(r"(?:\b(\d{3})\s+)?\b(T\d+[a-z]?)\b"));
// A page-session brief's file name: `t197-g2-checks.md`.
static BRIEF_FILE: LazyLock<Regex> = LazyLock::new(|| re(r"^t(\d+[a-z]?)-"));

// The brief that `page-sessions/index.txt`, in the common git directory of the clone at `root`, lists for session `sid` (its last
// line for `sid`); None where it lists none. It says whether a session is a page session at all, which holds even where the brief
// names no task.
#[must_use]
pub fn page_session_listed(root: &Path, sid: &str) -> Option<PathBuf> {
    let index = std::fs::read_to_string(
        l7r_text::layout::common_git_dir(root).join("page-sessions/index.txt"),
    )
    .ok()?;
    index.lines().rev().find_map(|l| {
        l.split_once(' ')
            .filter(|(id, _)| *id == sid)
            .map(|(_, path)| PathBuf::from(path.trim()))
    })
}

// The feature directory and the task that page session `sid`'s brief names. The brief is found through the index
// ([`page_session_listed`]), whose lines are `<sid> <brief path>`. The feature is the one that the brief's `specs/open/features/<feature>/` path
// names; the task is the one its first line names (`# Brief - feature 449 task T197, ...`), else its file name's
// (`t197-g2-checks.md`). None where the brief, the feature or the task is missing.
#[must_use]
pub fn page_session_brief(root: &Path, sid: &str) -> Option<(String, String)> {
    let brief = page_session_listed(root, sid)?;
    let feature = l7r_records::features::spec_dir::feature_in(&brief.to_string_lossy())?
        .0
        .to_owned();
    let first = std::fs::read_to_string(&brief).unwrap_or_default();
    let line = first.lines().next().unwrap_or_default();
    let task = NAMED
        .captures(line)
        .ok()
        .flatten()
        .map(|c| c[2].to_owned())
        .or_else(|| {
            let name = brief.file_name()?.to_string_lossy().into_owned();
            BRIEF_FILE
                .captures(&name)
                .ok()
                .flatten()
                .map(|c| format!("T{}", &c[1]))
        })?;
    Some((feature, task))
}

// The feature number and tasks of agent `id` as a builder ([`builder_brief`]), else those of the agent that dispatched it, so that
// a review which a builder launched counts as that builder's.
#[must_use]
pub fn agent_builder(dir: &Path, id: &str) -> Option<(String, Vec<String>)> {
    builder_brief(dir, id).or_else(|| builder_brief(dir, &parent_of(dir, id)?))
}

// Agent `id`'s meta file, read from the session's `subagents` directory `dir`.
#[must_use]
pub fn meta(dir: &Path, id: &str) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(dir.join(format!("agent-{id}.meta.json"))).ok()?)
        .ok()
}

// The agent that dispatched agent `id` (its meta's `parentAgentId`): None for one the session dispatched, or one with no meta.
#[must_use]
pub fn parent_of(dir: &Path, id: &str) -> Option<String> {
    Some(meta(dir, id)?.get("parentAgentId")?.as_str()?.to_owned())
}

// Whether the session itself dispatched agent `id` (its meta's `spawnDepth` is 1), and not another agent.
#[must_use]
pub fn session_dispatched(dir: &Path, id: &str) -> bool {
    meta(dir, id).is_some_and(|m| m.get("spawnDepth").and_then(Value::as_u64) == Some(1))
}

// The description of agent `id` where the session itself dispatched it; None for any other.
fn dispatched(dir: &Path, id: &str) -> Option<String> {
    let meta = meta(dir, id)?;
    if meta.get("spawnDepth").and_then(Value::as_u64) != Some(1) {
        return None;
    }
    Some(meta.get("description")?.as_str()?.to_owned())
}

// CONVENTION: the widest range read member by member, set well past any bundle of tasks. A longer range, or one written backwards
// or with a letter, is read as its two ends.
const SPAN: u64 = 200;

// Every task id in `text`, in order, each once. A range (`T278-T281`) gives each of its members, at the width of its first id
// (`T02-T04`): read as its two ends alone, the tasks between would look free to start while their builder runs.
#[must_use]
pub fn task_ids(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in TASK_ID.captures_iter(text).map_while(Result::ok) {
        let (kind, from, a) = (&c[1], &c[2], &c[3]);
        let mut each = vec![format!("{kind}{from}{a}")];
        if let Some(to) = c.get(4).map(|m| m.as_str()) {
            let b = c.get(5).map_or("", |m| m.as_str());
            let (lo, hi) = (from.parse().unwrap_or(0_u64), to.parse().unwrap_or(0_u64));
            if a.is_empty() && b.is_empty() && hi > lo && hi - lo <= SPAN {
                each = (lo..=hi)
                    .map(|n| format!("{kind}{n:0w$}", w = from.len()))
                    .collect();
            } else {
                each.push(format!("{kind}{to}{b}"));
            }
        }
        for t in each {
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    out
}

// An agent's prompt, the text of the first record of its own transcript; "" where it has none.
#[must_use]
pub fn prompt_text(transcript: &Path) -> String {
    l7r_lane_facts::builder_brief::live::prompt(transcript)
}

#[cfg(test)]
#[path = "agents_tests.rs"]
mod tests;
