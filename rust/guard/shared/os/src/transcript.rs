// What the session's transcript says: every message the GM wrote - typed prompts, the messages he sent while the session worked
// (`queued_command` attachments), and his answers to `AskUserQuestion` - each with its curly quotes made straight and its whitespace
// collapsed ([`norm`]). Also its last record ([`last_record`]).

use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

// The harness's words for an answered question, when the result carries no `answers`.
static ANSWERED: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(
        r"^\s*(?:Your questions have been answered|User has answered your questions)\b",
    )
    .unwrap()
});

// `text` with curly quotes straightened and its whitespace collapsed to single spaces.
#[must_use]
pub fn norm(text: &str) -> String {
    let straight: String = text
        .chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' => '\'',
            '\u{201c}' | '\u{201d}' => '"',
            other => other,
        })
        .collect();
    straight.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(t)) => !t.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        _ => false,
    }
}

// A `user` record the GM typed, not one the harness or an SDK caller wrote.
fn typed(rec: &Value) -> bool {
    if ["isMeta", "isSidechain", "isCompactSummary"]
        .iter()
        .any(|k| truthy(rec.get(*k)))
    {
        return false;
    }
    let origin = rec.get("origin").map_or("", |o| s(o, "kind"));
    if !origin.is_empty() || truthy(rec.get("promptSource")) {
        return origin == "human" || s(rec, "promptSource") == "typed";
    }
    !s(rec, "entrypoint").starts_with("sdk")
}

// The text of a tool result's content: a string, or its parts' `text` joined by spaces.
fn result_text(body: Option<&Value>) -> String {
    match body {
        Some(Value::String(t)) => t.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter(|p| p.is_object())
            .map(|p| s(p, "text"))
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

// A queued message the GM sent while the session worked, or None.
fn queued(rec: &Value) -> Option<String> {
    let att = rec.get("attachment")?;
    let human = att.get("origin").is_some_and(|o| s(o, "kind") == "human");
    (human && !truthy(att.get("isMeta")))
        .then(|| att.get("prompt").and_then(Value::as_str).map(str::to_owned))?
}

// The answers a `user` record carries to the questions `asked`.
fn answers(rec: &Value, content: &[Value], asked: &HashSet<String>) -> Vec<String> {
    let result = rec.get("toolUseResult");
    content
        .iter()
        .filter(|c| s(c, "type") == "tool_result" && asked.contains(s(c, "tool_use_id")))
        .map(|c| result_text(c.get("content")))
        // an ANSWER, not the harness's note that the GM declined to answer
        .filter(|text| match result {
            Some(r @ Value::Object(_)) => truthy(r.get("answers")),
            _ => ANSWERED.is_match(text).unwrap_or(false),
        })
        .collect()
}

// Every message the GM wrote in the transcript `text` (JSON lines), in order and normalized.
#[must_use]
pub fn gm_messages(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut asked = HashSet::new();
    for rec in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let content = rec.get("message").and_then(|m| m.get("content"));
        let parts = content
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        match s(&rec, "type") {
            "attachment"
                if rec
                    .get("attachment")
                    .is_some_and(|a| s(a, "type") == "queued_command") =>
            {
                out.extend(queued(&rec));
            }
            "assistant" => asked.extend(
                parts
                    .iter()
                    .filter(|c| s(c, "type") == "tool_use" && s(c, "name") == "AskUserQuestion")
                    .map(|c| s(c, "id").to_owned()),
            ),
            "user" => {
                if let Some(Value::String(t)) = content {
                    if typed(&rec) {
                        out.push(t.clone());
                    }
                }
                out.extend(answers(&rec, parts, &asked));
            }
            _ => {}
        }
    }
    out.iter().map(|m| norm(m)).collect()
}

// Whether the record `rec` holds words of the GM's own: a typed prompt, a message sent while the session worked, or an answer to a
// question. These are [`gm_messages`]' three, read of one record with no look back, so any answered question counts as his.
#[must_use]
pub fn gm_wrote(rec: &Value) -> bool {
    let content = rec.get("message").and_then(|m| m.get("content"));
    let parts = content
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let ids: HashSet<String> = parts
        .iter()
        .map(|c| s(c, "tool_use_id").to_owned())
        .collect();
    match s(rec, "type") {
        "attachment" => queued(rec).is_some(),
        "user" => {
            (content.is_some_and(Value::is_string) && typed(rec))
                || !answers(rec, parts, &ids).is_empty()
        }
        _ => false,
    }
}

// The first read back from a transcript's end: about two of the median last line, which is 2.1 KB.
// PROCESS: GUESS - a knob: a short last record in one read, a long one in a few doubling reads.
const FIRST_STEP: u64 = 4_096;
// The largest read back from a transcript's end.
// PROCESS: GUESS - a knob: a long last record in few reads, little memory a read.
const MAX_STEP: u64 = 65_536;

// A transcript's last JSON record, read back from its end until that line is whole; `None` when unreadable.
#[must_use]
pub fn last_record(path: &Path) -> Option<Value> {
    serde_json::from_slice(&last_line(path)?.0).ok()
}

// A file's last non-empty line and the bytes read from its end to find it: a first step of [`FIRST_STEP`], each later one twice the
// last, up to [`MAX_STEP`]. The steps start small because a prompt may read hundreds of transcripts, and most end on a short line.
// PROCESS: AGENT_STALL_REPORTED.moved_alone_read
#[must_use]
pub fn last_line(path: &Path) -> Option<(Vec<u8>, u64)> {
    let mut f = File::open(path).ok()?;
    let mut pos = f.seek(SeekFrom::End(0)).ok()?;
    let mut buf: Vec<u8> = Vec::new();
    let trimmed = |b: &[u8]| b.len() - b.iter().rev().take_while(|c| **c == b'\n').count();
    let mut next = FIRST_STEP;
    while pos > 0 {
        let step = next.min(pos);
        next = (next * 2).min(MAX_STEP);
        pos -= step;
        f.seek(SeekFrom::Start(pos)).ok()?;
        let mut chunk = vec![0; usize::try_from(step).ok()?];
        f.read_exact(&mut chunk).ok()?;
        chunk.extend_from_slice(&buf);
        buf = chunk;
        if buf[..trimmed(&buf)].contains(&b'\n') {
            break;
        }
    }
    let read = buf.len() as u64;
    let body = &buf[..trimmed(&buf)];
    let line = body.rsplit(|c| *c == b'\n').next()?;
    Some((line.to_vec(), read))
}

#[cfg(test)]
mod tests;
