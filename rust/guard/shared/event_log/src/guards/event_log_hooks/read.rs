// The event log's reading half: the lines of a log or a transcript, a session's transcript turned into the events that the hooks
// would have written, and the reversals (A -> B -> A) that a log records. It stands beside the writer so that there is one reader
// for the guards and for the gate's reports and the round arbiter's bundle, since the guards cannot build on the gate's crates.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{Map, Value};

use super::{first_group, line, now_stamp, re, truthy, typed_prompt};
use karo_text::py_text::strip;
use karo_text::pyjson::py_str;

static NOTIFICATION: LazyLock<Regex> = LazyLock::new(|| re(r"<task-id>([^<]+)</task-id>"));
// the end of the text, or the place before its last newline, which Rust's `\z` alone does not match
static RESULT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?s)<result>(.*?)(?:</result>|(?=\n\z)|\z)"));

// Text with every line ended by `\n`: a `\r\n` and a lone `\r` both end a line.
#[must_use]
pub fn universal(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

// Each line of a JSONL file, parsed; a line that does not parse is skipped, and bytes that are not UTF-8 are replaced.
//
// # Errors
//
// Where the file cannot be read.
pub fn read_jsonl(path: &Path) -> std::io::Result<Vec<Value>> {
    pick_jsonl(path, &mut |l| serde_json::from_str(l).ok())
}

// The rows `pick` takes of a JSONL file, handed each line's text as [`read_jsonl`] reads it, one line held at a time. A hook reads an
// event log by this and keeps the rows it asks alone: a feature's log passes 100 MB, and all its rows parsed hold nine times its bytes,
// past the guard's own bound (S1870).
//
// # Errors
//
// Where the file cannot be read.
pub fn pick_jsonl(
    path: &Path,
    pick: &mut dyn FnMut(&str) -> Option<Value>,
) -> std::io::Result<Vec<Value>> {
    let mut from = BufReader::new(File::open(path)?);
    let (mut rows, mut line) = (Vec::new(), Vec::new());
    while from.read_until(b'\n', &mut line)? > 0 {
        let text = String::from_utf8_lossy(&line);
        let texts = text.split(['\r', '\n']).map(strip);
        rows.extend(texts.filter(|l| !l.is_empty()).filter_map(&mut *pick));
        line.clear();
    }
    Ok(rows)
}

// A value as text, "" where it does not count as given ([`truthy`]).
fn or_str(v: Option<&Value>) -> String {
    v.filter(|x| truthy(x)).map_or_else(String::new, py_str)
}

// The value where it counts as given, else an empty object.
fn or_object(v: Option<&Value>) -> Value {
    v.filter(|x| truthy(x))
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()))
}

// A value read as an object, or an error naming `what` it is.
fn mapping<'a>(v: &'a Value, what: &str) -> Result<&'a Map<String, Value>, String> {
    v.as_object()
        .ok_or_else(|| format!("AttributeError: the transcript's {what} is no object"))
}

// The items of a list. None for a string or an object, which hold no block of a message; an error for a number or `true`.
fn blocks<'a>(v: Option<&'a Value>, what: &str) -> Result<&'a [Value], String> {
    match v.filter(|x| truthy(x)) {
        None | Some(Value::String(_) | Value::Object(_)) => Ok(&[]),
        Some(Value::Array(items)) => Ok(items),
        Some(_) => Err(format!(
            "TypeError: the transcript's {what} is not iterable"
        )),
    }
}

fn payload(pairs: &[(&str, Value)]) -> Value {
    Value::Object(
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone()))
            .collect(),
    )
}

// The events that a session's transcript records, in time order, as the hook would have written them: a `tool_use` gives a
// `PreToolUse`, its `tool_result` a `PostToolUse`, an async agent's launch a `SubagentStart`, that agent's queued
// `<task-notification>` a `SubagentStop`, a typed prompt a `UserPromptSubmit` and an `end_turn` a `Stop`.
//
// # Errors
//
// Where a row, a message or an Agent call's input is no object, or a content is a number or `true`.
// PROCESS: HOOK_EVENTS_LOGGED.report_reads_log
pub fn from_transcript(rows: &[Value]) -> Result<Vec<Map<String, Value>>, String> {
    let mut out: Vec<Map<String, Value>> = Vec::new();
    let mut calls: HashMap<String, (String, Value)> = HashMap::new();
    let mut agent_types: HashMap<String, String> = HashMap::new();
    let null = Value::Null;
    for d in rows {
        let d = mapping(d, "row")?;
        if d.get("isSidechain").is_some_and(truthy) {
            continue;
        }
        let stamp = or_str(d.get("timestamp"));
        // a row with no time is stamped now
        let t = if stamp.is_empty() {
            now_stamp(std::time::SystemTime::now())
        } else {
            stamp
        };
        let sid = Value::from(or_str(d.get("sessionId")));
        let kind = d.get("type").unwrap_or(&null);
        if kind == "assistant" {
            let msg = or_object(d.get("message"));
            let msg = mapping(&msg, "message")?;
            for b in blocks(msg.get("content"), "content")? {
                if b.get("type") == Some(&Value::from("tool_use")) {
                    let input = or_object(b.get("input"));
                    calls.insert(
                        py_str(b.get("id").unwrap_or(&null)),
                        (py_str(b.get("name").unwrap_or(&null)), input.clone()),
                    );
                    out.push(line(
                        &payload(&[
                            ("hook_event_name", Value::from("PreToolUse")),
                            ("session_id", sid.clone()),
                            ("tool_name", b.get("name").cloned().unwrap_or(Value::Null)),
                            ("tool_use_id", b.get("id").cloned().unwrap_or(Value::Null)),
                            ("tool_input", input),
                        ]),
                        &t,
                    ));
                }
            }
            if msg.get("stop_reason") == Some(&Value::from("end_turn")) {
                out.push(line(
                    &payload(&[
                        ("hook_event_name", Value::from("Stop")),
                        ("session_id", sid.clone()),
                    ]),
                    &t,
                ));
            }
        } else if kind == "user" && !d.get("isMeta").is_some_and(truthy) {
            let msg = or_object(d.get("message"));
            let content = mapping(&msg, "message")?.get("content").unwrap_or(&null);
            for b in content.as_array().map_or(&[][..], Vec::as_slice) {
                if b.get("type") == Some(&Value::from("tool_result")) {
                    user_result(b, d, &sid, &t, &calls, &mut agent_types, &mut out)?;
                }
            }
            if typed_prompt(content) {
                let mut row = line(
                    &payload(&[
                        ("hook_event_name", Value::from("UserPromptSubmit")),
                        ("session_id", sid.clone()),
                    ]),
                    &t,
                );
                row.insert("gm".into(), Value::Bool(true));
                out.push(row);
            }
        } else if kind == "queue-operation" && d.get("operation") == Some(&Value::from("enqueue")) {
            let content = or_str(d.get("content"));
            let Some(id) = first_group(&NOTIFICATION, &content) else {
                continue;
            };
            let Some(atype) = agent_types.get(&id) else {
                continue;
            };
            let result = first_group(&RESULT, &content).unwrap_or_default();
            out.push(line(
                &payload(&[
                    ("hook_event_name", Value::from("SubagentStop")),
                    ("session_id", sid.clone()),
                    ("agent_type", Value::from(atype.clone())),
                    ("agent_id", Value::from(id)),
                    ("last_assistant_message", Value::from(result)),
                ]),
                &t,
            ));
        }
    }
    out.sort_by(|a, b| a["t"].as_str().cmp(&b["t"].as_str()));
    Ok(out)
}

// A `tool_result` block's `PostToolUse`. An Agent call's agent and its type are remembered for the agent's end, and one launched in
// the background gives its `SubagentStart` too.
fn user_result(
    b: &Value,
    d: &Map<String, Value>,
    sid: &Value,
    t: &str,
    calls: &HashMap<String, (String, Value)>,
    agent_types: &mut HashMap<String, String>,
    out: &mut Vec<Map<String, Value>>,
) -> Result<(), String> {
    let null = Value::Null;
    let use_id = b.get("tool_use_id").unwrap_or(&null);
    let (name, ti) = calls
        .get(&py_str(use_id))
        .cloned()
        .unwrap_or_else(|| (String::new(), Value::Object(Map::new())));
    let resp = d
        .get("toolUseResult")
        .filter(|r| r.is_object())
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    out.push(line(
        &payload(&[
            ("hook_event_name", Value::from("PostToolUse")),
            ("session_id", sid.clone()),
            ("tool_name", Value::from(name.clone())),
            ("tool_use_id", use_id.clone()),
            ("tool_input", ti.clone()),
            ("tool_response", resp.clone()),
        ]),
        t,
    ));
    let Some(aid) = resp.get("agentId").filter(|a| truthy(a)) else {
        return Ok(());
    };
    if name != "Agent" {
        return Ok(());
    }
    let atype = or_str(mapping(&ti, "tool input")?.get("subagent_type"));
    let atype = if atype.is_empty() {
        "general-purpose".to_owned()
    } else {
        atype
    };
    agent_types.insert(py_str(aid), atype.clone());
    if resp.get("status") == Some(&Value::from("async_launched")) {
        out.push(line(
            &payload(&[
                ("hook_event_name", Value::from("SubagentStart")),
                ("session_id", sid.clone()),
                ("agent_type", Value::from(atype)),
                ("agent_id", aid.clone()),
            ]),
            t,
        ));
    }
    Ok(())
}

// The path and time of every Edit that put back a passage which an earlier Edit of the same file had replaced.
#[must_use]
pub fn reversals(events: &[&Map<String, Value>]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut replaced: HashMap<String, HashSet<String>> = HashMap::new();
    let null = Value::Null;
    for e in events {
        if e.get("ev") != Some(&Value::from("PreToolUse"))
            || e.get("tool") != Some(&Value::from("Edit"))
            || !e.get("old").is_some_and(truthy)
        {
            continue;
        }
        let path = py_str(e.get("path").unwrap_or(&null));
        let seen = replaced.entry(path.clone()).or_default();
        if e.get("new")
            .and_then(Value::as_str)
            .is_some_and(|n| seen.contains(n))
        {
            out.push((path, py_str(e.get("t").unwrap_or(&null))));
        }
        seen.insert(py_str(e.get("old").unwrap_or(&null)));
    }
    out
}

#[cfg(test)]
mod tests;
