// What the session's Agent calls say of the agents they start, kept beside the logs in `<events dir>-dispatches/`, outside the
// events directory that every reader lists. Three things are kept.
//
// The calls themselves, in `<sid>.jsonl`. A subagent's first `SubagentStart` fires some tens of milliseconds before its meta file
// is written, so its brief cannot be read there and the line would be filed by feature.json. So each call's `PreToolUse` (its id,
// its `subagent_type`, its `description`) and its `PostToolUse` (the agent it launched) are kept, and a start with no meta file is
// filed by:
//
// - the call whose launch returned this agent, where that came first;
// - else the session's calls of its type in the [`WINDOW_S`] before it whose launch has not returned, taken only where all their
//   briefs agree (the caller's rule).
//
// The corrections, in `<sid>.tasks/<aid>`. A builder that the coordinator gives another number would keep its brief's task on every
// line, and its edits would be taken for that task's. So the task that its later lines are filed under is kept, one file an agent
// and the last word only, written by [`record`] from what `filed::renumbered` reads and read back by [`corrected`].
//
// The tree a builder works in, in `<sid>.trees/<call id>`. The status line counts a tree's builder as active by a `claude` process
// working in the tree, or by a recent line that carries the tree. A builder that runs inside the session has no process of its own
// there, so only its lines can show it. So where an Agent call's prompt opens with a `BUILDER-BRIEF` naming `TREE=<path>`, that
// tree is kept, and each line of the agent it starts carries it as `tree` ([`agent_tree`]).

use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::text_of;

// GUESS knob: how far back a call whose launch has not returned counts. Over 4,527 first starts, no window from 2 to 300 seconds
// named a wrong feature or left the briefs in disagreement, and a longer one found more starts their call: 910 found none at 2
// seconds and 284 at 300.
pub(super) const WINDOW_S: f64 = 300.0;
// How much of the side file's end is read at a start: some 300 calls at about 200 bytes each, where a window holds a few at most.
const TAIL: u64 = 64 * 1024;

// Whether a session's or an agent's id can stand as a file name: not empty, no separator, not hidden.
pub(super) fn plain(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\']) && !name.starts_with('.')
}

// The session's file of calls, beside `events`; None where the session's id cannot be a file name.
pub(super) fn path(events: &Path, sid: &str) -> Option<PathBuf> {
    if !plain(sid) {
        return None;
    }
    let name = events.file_name()?.to_string_lossy().into_owned();
    Some(
        events
            .with_file_name(format!("{name}-dispatches"))
            .join(format!("{sid}.jsonl")),
    )
}

// Keep what a payload says of an agent: an Agent call's half, a correction, a builder's tree. Any other payload, and any write that
// fails, is nothing: the hook never refuses.
pub(super) fn record(events: &Path, payload: &Value, t: &str) {
    if let Some((file, row)) = row(events, payload, t) {
        let _ = file.parent().map(std::fs::create_dir_all);
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file)
            .and_then(|mut f| f.write_all(format!("{row}\n").as_bytes()));
    }
    let sid = text_of(payload.get("session_id"));
    if let Some((file, task)) = super::filed::renumbered(payload, events)
        .and_then(|(aid, task)| Some((task_file(events, &sid, &aid)?, task)))
    {
        let _ = file.parent().map(std::fs::create_dir_all);
        let _ = karo_os::file_swap::put(&file, format!("{task}\n").as_bytes());
    }
    if let Some((file, tree)) = briefed(events, payload) {
        let _ = file.parent().map(std::fs::create_dir_all);
        let _ = karo_os::file_swap::put(&file, format!("{tree}\n").as_bytes());
    }
}

// The tree a `BUILDER-BRIEF`'s first line names as `TREE=`, an absolute path; None for any other prompt.
fn brief_tree(prompt: &str) -> Option<&str> {
    let first = prompt.lines().next()?;
    if !first.starts_with("BUILDER-BRIEF ") {
        return None;
    }
    first
        .split_whitespace()
        .find_map(|w| w.strip_prefix("TREE="))
        .filter(|t| t.starts_with('/'))
}

// The file holding the tree of the agent that Agent call `call` starts; None where an id cannot be a file name.
fn tree_file(events: &Path, sid: &str, call: &str) -> Option<PathBuf> {
    if !plain(call) {
        return None;
    }
    Some(path(events, sid)?.with_extension("trees").join(call))
}

// An Agent call's `PreToolUse` whose brief names a builder's tree: the file it is kept in and the tree; None for any other payload.
fn briefed(events: &Path, payload: &Value) -> Option<(PathBuf, String)> {
    if text_of(payload.get("tool_name")) != "Agent"
        || text_of(payload.get("hook_event_name")) != "PreToolUse"
    {
        return None;
    }
    let prompt = text_of(payload.get("tool_input").and_then(|i| i.get("prompt")));
    let tree = brief_tree(&prompt)?.to_owned();
    let sid = text_of(payload.get("session_id"));
    let file = tree_file(events, &sid, &text_of(payload.get("tool_use_id")))?;
    Some((file, tree))
}

// The tree the agent whose line `payload` is works in, as its dispatch's brief named it ([`briefed`]); None for the main session's
// line, an agent with no meta file yet (its first start) or one no builder's brief started.
// PROCESS: HOOK_EVENTS_LOGGED.line_fields
pub(super) fn agent_tree(events: &Path, payload: &Value) -> Option<String> {
    let aid = text_of(payload.get("agent_id"));
    if aid.is_empty() {
        return None;
    }
    let call = super::filed::meta_call(payload, &aid)?;
    let sid = text_of(payload.get("session_id"));
    let text = std::fs::read_to_string(tree_file(events, &sid, &call)?).ok()?;
    Some(text.trim().to_owned()).filter(|t| !t.is_empty())
}

// The file holding the task that agent `aid`'s later lines are filed under; None where an id cannot be a file name.
fn task_file(events: &Path, sid: &str, aid: &str) -> Option<PathBuf> {
    if !plain(aid) {
        return None;
    }
    Some(path(events, sid)?.with_extension("tasks").join(aid))
}

// The task that agent `aid`'s later lines are filed under, as the coordinator or its own closing step last said; None where neither
// has.
// PROCESS: HOOK_EVENTS_LOGGED.correction_followed
pub(super) fn corrected(events: &Path, sid: &str, aid: &str) -> Option<String> {
    let text = std::fs::read_to_string(task_file(events, sid, aid)?).ok()?;
    let task = text.trim();
    super::filed::is_task(task).then(|| task.to_owned())
}

// The side file and the row an Agent call's half keeps there: its `PreToolUse` the call, its `PostToolUse` the agent its launch
// returned; None for any other payload, or one with no call id or session.
fn row(events: &Path, payload: &Value, t: &str) -> Option<(PathBuf, Value)> {
    let id = text_of(payload.get("tool_use_id"));
    if text_of(payload.get("tool_name")) != "Agent" || id.is_empty() {
        return None;
    }
    let file = path(events, &text_of(payload.get("session_id")))?;
    let input = |k: &str| text_of(payload.get("tool_input").and_then(|i| i.get(k)));
    let aid = text_of(payload.get("tool_response").and_then(|r| r.get("agentId")));
    let row = match text_of(payload.get("hook_event_name")).as_str() {
        "PreToolUse" => {
            let kind = Some(input("subagent_type")).filter(|k| !k.is_empty());
            json!({"t": t, "id": id, "type": kind.unwrap_or_else(|| "general-purpose".to_owned()), "brief": input("description")})
        }
        "PostToolUse" if !aid.is_empty() => json!({"t": t, "id": id, "aid": aid}),
        _ => return None,
    };
    Some((file, row))
}

// The side file's last [`TAIL`] bytes as rows, a partial first line dropped; none where it cannot be read.
fn tail(file: &Path) -> Vec<Value> {
    let read = std::fs::File::open(file).and_then(|mut f| {
        let from = f.metadata()?.len().saturating_sub(TAIL);
        f.seek(SeekFrom::Start(from))?;
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes)?;
        Ok((from, bytes))
    });
    let Ok((from, bytes)) = read else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&bytes);
    text.lines()
        .skip(usize::from(from > 0))
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

// Whether a call of `kind` can start an agent of `started`: the same type, or the review-round guard's twin (`spec-fidelity` routed to
// `spec-fidelity-verify`).
fn compatible(kind: &str, started: &str) -> bool {
    kind == started || started.strip_suffix("-verify") == Some(kind)
}

// The briefs a start with no meta file may have come from, at `now`: its returned call's alone, else every pending candidate's.
// PROCESS: HOOK_EVENTS_LOGGED.own_task_filed
pub(super) fn briefs_at_start(events: &Path, payload: &Value, now: &str) -> Vec<String> {
    let aid = text_of(payload.get("agent_id"));
    let Some(file) = path(events, &text_of(payload.get("session_id"))) else {
        return Vec::new();
    };
    let Some(at) = karo_os::iso::parse(now) else {
        return Vec::new();
    };
    let rows = tail(&file);
    let returned = |r: &Value| !text_of(r.get("aid")).is_empty();
    let brief_of = |id: &str| {
        rows.iter()
            .find(|r| !returned(r) && text_of(r.get("id")) == id)
            .map(|r| text_of(r.get("brief")))
    };
    if let Some(own) = rows
        .iter()
        .rev()
        .find(|r| !aid.is_empty() && text_of(r.get("aid")) == aid)
        .and_then(|r| brief_of(&text_of(r.get("id"))))
    {
        return vec![own];
    }
    let started = text_of(payload.get("agent_type"));
    let done: Vec<String> = rows
        .iter()
        .filter(|r| returned(r))
        .map(|r| text_of(r.get("id")))
        .collect();
    rows.iter()
        .filter(|r| !returned(r) && !done.contains(&text_of(r.get("id"))))
        .filter(|r| compatible(&text_of(r.get("type")), &started))
        .filter(|r| {
            karo_os::iso::parse(&text_of(r.get("t"))).is_some_and(|t| t <= at && at - t <= WINDOW_S)
        })
        .map(|r| text_of(r.get("brief")))
        .collect()
}
