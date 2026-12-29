// THE CHECK'S OWN TASK. Several builders work in one clone, whose one `active-task` mark names whichever task started last, so a check
// judged by the mark may be judged on another builder's section. A check is judged on the task it serves, the first of these that says:
// - its OWN WORDS: the first task id of the Agent call's `description`, else of its prompt's first line - the feature the number before
//   it (`449 T265's claims re-check`), else the feature whose task start names it, else `.tooling/feature.json`'s;
// - its BUILDER: the agent that dispatched it, read from its prompt's `BUILDER-BRIEF` marker, else its meta file's description, as the
//   Stop hook reads a builder (`crate::agents::builder_brief`, a bundle's builder every member);
// - its PAGE SESSION's brief (`KARO_PAGE_SESSION`, the `make page-session` runner's id, looked up in the clone's
//   `page-sessions/index.txt`): the feature its `specs/open/features/<feature>/` path names, the task its first line names (`# Brief - feature 449
//   task T197, ...`), else its file name's (`t197-g2-checks.md`).
//
// Where none of them says, [`undecided`] falls back to the mark and tells the check to name its task. The record checks' guard
// (`check_bundle_hooks`) and the review checks' (`pair_hooks`) both ask it, so one check is judged as the other is.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use crate::agents::{builder_brief, page_session_brief};
use crate::guards::event_log_hooks::{started, starts};
use karo_base::state::field;

// The task a check serves: its feature (a number or a `specs/` directory name, as `plan decided` resolves either) and its tasks (a
// bundle's builder names each member; they share one section).
#[derive(Debug, PartialEq, Eq)]
struct Own {
    feature: String,
    tasks: Vec<String>,
}

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A task id, and the feature number before it where one stands there (`449 T265`, `F449.T265`); or a standalone task's id, with the word
// `standalone` or `task` before it, since a page session's own steps are named `S1` too.
static NAMED: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?:\bF?(\d{3})(?:\s+|\.))?\b(T\d+[a-z]?)\b|\b(?:standalone|task)\s+(S\d+[a-z]?)\b")
});

// What a check that names no task is told.
const NAME_IT: &str = "Serving another task? Name it in the description (`<feature> T<n>: ...`) or the prompt's first line.";

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.decided_first
// Why the check dispatched in `input` must wait, or None: ITS OWN task's decisions, asked of the gate as `plan decided <root> <feature>
// <task>`. `refused` is the gate's refusal of those words, where it refuses. A check nothing names a task for is held by the clone's
// mark (`plan decided <root>`) and told to name the task it serves: passing it would let any check skip this rule by saying nothing.
pub fn undecided(
    input: &Value,
    root: &Path,
    refused: impl Fn(&[&str]) -> Option<String>,
) -> Option<String> {
    let at = root.to_string_lossy();
    if let Some(own) = own_task(input, root) {
        return own
            .tasks
            .iter()
            .find_map(|task| refused(&["plan", "decided", &at, &own.feature, task]));
    }
    let mark = refused(&["plan", "decided", &at])?;
    Some(format!(
        "it names no task it serves, so the clone's started task is judged: {mark}\n{NAME_IT}"
    ))
}

// The gate's refusal in what it `said`: code 1 with something said. A gate not built (`tool::UNBUILT`) refuses nothing.
pub fn refusal(said: &karo_os::tool::Said) -> Option<String> {
    let out = said.out.trim();
    (said.code == 1 && !out.is_empty()).then(|| out.to_owned())
}

// The task the dispatch in `input` serves, in the clone at `root`; None where nothing names one.
fn own_task(input: &Value, root: &Path) -> Option<Own> {
    let ti = input.get("tool_input").unwrap_or(&Value::Null);
    let head = field(ti, "prompt").lines().next().unwrap_or_default();
    [field(ti, "description"), head]
        .iter()
        .find_map(|text| named(text, root))
        .or_else(|| builder(input))
        .or_else(|| page_session(root))
}

// The first task `text` names, its feature the number before it or the one that started it.
fn named(text: &str, root: &Path) -> Option<Own> {
    let c = NAMED.captures(text).ok().flatten()?;
    if let Some(own) = c.get(3) {
        return Some(Own {
            feature: karo_text::names::STANDALONE.to_owned(),
            tasks: vec![own.as_str().to_owned()],
        });
    }
    let task = c[2].to_owned();
    let feature = c
        .get(1)
        .map(|n| n.as_str().to_owned())
        .or_else(|| started(&starts(root), &task, None).or_else(|| feature_json(root)))?;
    Some(Own {
        feature,
        tasks: vec![task],
    })
}

// `.tooling/feature.json`'s feature directory's name.
fn feature_json(root: &Path) -> Option<String> {
    let text = std::fs::read_to_string(karo_os::tooling_home::pointer(root)).ok()?;
    let parsed: Value = serde_json::from_str(&text).ok()?;
    let dir = parsed["feature_directory"].as_str()?.trim_end_matches('/');
    let name = dir.rsplit('/').next().unwrap_or_default();
    (!name.is_empty()).then(|| name.to_owned())
}

// The dispatching builder's (feature, tasks): the payload's `agent_id`, read in the session's `subagents` directory.
fn builder(input: &Value) -> Option<Own> {
    let aid = field(input, "agent_id");
    let transcript = field(input, "transcript_path");
    if aid.is_empty() || transcript.is_empty() {
        return None;
    }
    let dir =
        PathBuf::from(transcript.strip_suffix(".jsonl").unwrap_or(transcript)).join("subagents");
    let (feature, tasks) = builder_brief(&dir, aid)?;
    Some(Own { feature, tasks })
}

// The feature and task the page session's brief names, where the hook runs in a page session. The event log uses the same reader.
fn page_session(root: &Path) -> Option<Own> {
    let sid = karo_text::env::var("KARO_PAGE_SESSION");
    if sid.is_empty() {
        return None;
    }
    let (feature, task) = page_session_brief(root, &sid)?;
    Some(Own {
        feature,
        tasks: vec![task],
    })
}

#[cfg(test)]
mod tests;
