// A dispatch that a guard refused is sent again, or recorded as dropped, before a turn ends. A session that sends several agents at
// once and has some refused can send the others again and miss one, then end its turn waiting on an agent that never ran.
//
// What is read is the Stop payload's transcript from its last turn end: a `system` entry of subtype `turn_duration`, which the
// harness writes only for a turn that ended. A turn end this guard blocks writes none, so a refusal stays in the window until it is
// answered. The last prompt would not do as the window's start, since a prompt can be queued and taken into the running turn, past
// a refusal still unanswered.
//
// A refusal is answered by a later `Agent` call of the same type and key that was not refused, or by `make dispatch-dropped`, which
// appends to `<gitdir>/dropped-dispatches.jsonl`. One that the context cap refused is asked nothing, and a builder past the cap's
// ceiling is asked nothing at all: the cap lets it neither send nor record, and what is still owed goes on in its handoff.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use karo_base::escape::enough;
use karo_base::listed;
use karo_base::state::field;
use karo_hooks::protocol::Reply;
use karo_lane_facts::context::{past_ceiling, PAST_CAP};
use karo_lane_facts::knobs::context_cap_at;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static BUNDLE: LazyLock<Regex> =
    LazyLock::new(|| re(r#"[^\s`'"]*/MANIFEST\.md|/tmp/karo-check/[^\s`'")]+"#));
static BLOCKED: LazyLock<Regex> = LazyLock::new(|| re(r"BLOCKED: ([^\n]*)"));
const REFUSED: &str = "PreToolUse:Agent hook error";
const DROPPED: &str = "dropped-dispatches.jsonl";

// The git common directory of the tree at `root`, where the drops are kept: the layout resolver's answer from the files alone,
// since a worktree's `.git` is a file; `<root>/.git` where no `.git` stands at or above it.
fn gitdir(root: &Path) -> PathBuf {
    karo_text::layout::common_dir(root).unwrap_or_else(|| root.join(".git"))
}

fn key_of(input: &Value) -> String {
    let prompt = field(input, "prompt");
    match BUNDLE.find(prompt) {
        Ok(Some(m)) => m.as_str().to_owned(),
        _ => field(input, "description").to_owned(),
    }
}

// The rows this guard reads, in order, and the bytes read for them. A transcript can reach hundreds of megabytes: holding all its
// rows takes gigabytes of memory, and reading it whole takes seconds at every turn's end. So it is read a line at a time from its
// end back to the last turn end, only the rows wanted kept. With no turn end the whole of it is read.
fn rows_of(transcript: &Path) -> (Vec<Value>, u64) {
    let mut rows = Vec::new();
    let read = karo_base::transcript::backward::lines(transcript, &mut |raw| {
        let line = String::from_utf8_lossy(raw);
        let may = ["turn_duration", "\"Agent\"", "is_error"]
            .iter()
            .any(|k| line.contains(k));
        let Some(row) = may
            .then(|| serde_json::from_str::<Value>(&line).ok())
            .flatten()
            .filter(wanted)
        else {
            return false;
        };
        let end = row["type"] == "system" && row["subtype"] == "turn_duration";
        rows.push(row);
        end
    });
    rows.reverse();
    (rows, read.unwrap_or(0))
}

// A turn's end, an `Agent` call or a failed tool result: all that `last_turn_end` and `calls` read.
fn wanted(row: &Value) -> bool {
    (row["type"] == "system" && row["subtype"] == "turn_duration")
        || content(row).iter().any(|b| {
            (b["type"] == "tool_use" && b["name"] == "Agent")
                || (b["type"] == "tool_result" && b["is_error"] == true)
        })
}

fn content(entry: &Value) -> &[Value] {
    entry["message"]["content"]
        .as_array()
        .map_or(&[], Vec::as_slice)
}

fn last_turn_end(rows: &[Value]) -> String {
    let mut ended = rows
        .iter()
        .filter(|r| r["type"] == "system" && r["subtype"] == "turn_duration");
    ended
        .next_back()
        .map_or_else(String::new, |r| field(r, "timestamp").to_owned())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub t: String,
    pub kind: String,
    pub key: String,
    pub refused: bool,
    // Refused by the context cap, which would refuse the answer too.
    pub capped: bool,
    pub why: String,
}

// Every Agent call in order.
fn calls(rows: &[Value]) -> Vec<Call> {
    let (mut out, mut by_id): (Vec<Call>, HashMap<&str, usize>) = (Vec::new(), HashMap::new());
    for row in rows {
        for block in content(row) {
            if block["type"] == "tool_use" && block["name"] == "Agent" {
                let input = &block["input"];
                let call = Call {
                    t: field(row, "timestamp").to_owned(),
                    kind: field(input, "subagent_type").to_owned(),
                    key: key_of(input),
                    refused: false,
                    capped: false,
                    why: String::new(),
                };
                by_id.insert(field(block, "id"), out.len());
                out.push(call);
            } else if block["type"] == "tool_result" && block["is_error"] == true {
                let Some(call) = by_id.get(field(block, "tool_use_id")).map(|i| &mut out[*i])
                else {
                    continue;
                };
                let text = block["content"]
                    .as_str()
                    .map_or_else(|| block["content"].to_string(), str::to_owned);
                if text.contains(REFUSED) {
                    call.refused = true;
                    let reason = BLOCKED
                        .captures(&text)
                        .ok()
                        .flatten()
                        .and_then(|m| m.get(1))
                        .map_or("", |m| m.as_str());
                    call.capped = reason.starts_with(PAST_CAP);
                    call.why = reason.chars().take(160).collect();
                }
            }
        }
    }
    out
}

fn dropped(root: &Path) -> HashSet<(String, String)> {
    let text = std::fs::read_to_string(gitdir(root).join(DROPPED)).unwrap_or_default();
    let rows = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok());
    rows.map(|d| (field(&d, "type").to_owned(), field(&d, "bundle").to_owned()))
        .collect()
}

fn unanswered(rows: &[Value], since: &str, gone: &HashSet<(String, String)>) -> Vec<Call> {
    let seq = calls(rows);
    let same = |a: &Call, b: &Call| a.kind == b.kind && a.key == b.key;
    let mut left: Vec<Call> = Vec::new();
    for (i, call) in seq.iter().enumerate() {
        let answered = seq[i + 1..]
            .iter()
            .any(|d| (!d.refused || d.capped) && same(d, call));
        let recorded = gone.contains(&(call.kind.clone(), call.key.clone()));
        if call.refused
            && !call.capped
            && call.t.as_str() > since
            && !recorded
            && !answered
            && !left.iter().any(|d| same(d, call))
        {
            left.push(call.clone());
        }
    }
    left
}

// The refusal: each dispatch left and its drop command. The list grows with the dispatches, so past the first few it names the file
// holding them all.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
#[must_use]
pub fn refusal(left: &[Call], git_dir: &Path) -> String {
    let sent: Vec<String> = left
        .iter()
        .map(|c| {
            let why = if c.why.is_empty() {
                String::new()
            } else {
                format!(" - refused: {}", c.why)
            };
            format!("    {} on {}{why}", c.kind, c.key)
        })
        .collect();
    // one dispatch left: its drop command as it runs; several: one form over the list above, since a second list would repeat the
    // first
    let drop = match left {
        [c] => format!(
            "    make dispatch-dropped TYPE={} BUNDLE=\"{}\" WHY=\"<why it is not owed>\"",
            c.kind, c.key
        ),
        _ => "    make dispatch-dropped TYPE=<type> BUNDLE=\"<its key, as listed above>\" WHY=\"<why it is not owed>\"".to_owned(),
    };
    [
        format!(
            "BLOCKED: {} dispatch(es) refused, neither sent again nor recorded dropped:",
            left.len()
        ),
        listed::capped_kept(&sent, "    ", git_dir),
        "Send each again once its refusal is met, or drop it:".to_owned(),
        drop,
    ]
    .join("\n")
}

// The refusal that holds a turn's end: none for a builder past the context cap's ceiling, whose only call left is its handoff.
// `lane` is whether the hook runs in a headless session (`karo_lane_facts::agent::headless_here`).
// PROCESS: REVIEW_OWED_ON_OCCASION.dispatch_answered
pub(crate) fn held(root: &Path, payload: &Value, lane: bool) -> Option<String> {
    refusal_for(root, payload).filter(|_| !past_ceiling(payload, lane, context_cap_at(root)))
}

// The refusal for a turn's end, or None when every refused dispatch is answered.
// PROCESS: REVIEW_OWED_ON_OCCASION.dispatch_answered
fn refusal_for(root: &Path, payload: &Value) -> Option<String> {
    let transcript = Path::new(field(payload, "transcript_path"));
    if !transcript.is_file() {
        return None;
    }
    let rows = rows_of(transcript).0;
    let left = unanswered(&rows, &last_turn_end(&rows), &dropped(root));
    (!left.is_empty()).then(|| refusal(&left, &gitdir(root)))
}

// PROCESS: REVIEW_OWED_ON_OCCASION.dispatch_answered
fn drop_one(root: &Path, kind: &str, bundle: &str, why: &str) -> Reply {
    if !enough(why) {
        return Reply { stdout: String::new(), stderr: "dispatch-dropped: WHY=\"<reason>\" needs two words and eight characters, so the audit says why\n".to_owned(), code: 2 };
    }
    let t = karo_os::iso::utc(u64::try_from(super::state::wall()).unwrap_or(0));
    let row = json!({"type": kind, "bundle": bundle, "why": why, "t": t});
    let path = gitdir(root).join(DROPPED);
    let kept = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = std::fs::write(&path, format!("{kept}{row}\n"));
    Reply {
        stdout: format!("dispatch-dropped: {kind} on {bundle} recorded - {why}\n"),
        stderr: String::new(),
        code: 0,
    }
}

// `karo-maps-guards dropped drop --root <clone> --type <t> --bundle <key> --why "<reason>"`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .map_or("", String::as_str)
    };
    if args.first().map(String::as_str) != Some("drop") {
        return Reply { stdout: String::new(), stderr: "usage: karo-maps-guards dropped drop --root <clone> --type <t> --bundle <key> --why \"<reason>\"\n".to_owned(), code: 2 };
    }
    let root = value("--root");
    drop_one(
        Path::new(if root.is_empty() { "." } else { root }),
        value("--type"),
        value("--bundle"),
        value("--why"),
    )
}

#[cfg(test)]
mod tests;
