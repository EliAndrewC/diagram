// A dispatch a guard refused is sent again or recorded dropped before a turn ends (feature 385 T22, plan D44; ported from `hm_dropped.py`, feature 449 T051).
// GUARD_EDIT_OK: 477 T288 - the window read from the transcript's end, no decision changed
//
// WHY. Measured on feature 385 T05 (2026-10-18, the session transcript): of seven agents sent at 03:57, the decide-first guard refused four with identical lines that named
// no check. The session re-sent three at 04:02; the fourth, impl-drift round 2, was never re-sent, and the session ended its turn "waiting on" it - about 5 h idle until the
// GM came back.
//
// WHAT IS READ. The Stop payload's transcript, from its last TURN END - a `system` entry of subtype `turn_duration`, which the harness writes only for a turn that ended (a
// turn end this guard blocks writes none, so a refusal stays in the window until answered) - never from the GM's last prompt: the incident's refusals came after a prompt
// queued and taken into the running turn, so that window would have missed them. A refusal is answered by a later Agent call of the same type and key that was not refused,
// or by `make dispatch-dropped`, which appends to `<gitdir>/dropped-dispatches.jsonl`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use crate::protocol::Reply;
use l7r_base::escape::enough;
use l7r_base::listed;
use l7r_base::state::field;
use l7r_base::tool::ask;

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static BUNDLE: LazyLock<Regex> =
    LazyLock::new(|| re(r#"[^\s`'"]*/MANIFEST\.md|/tmp/l7r-check/[^\s`'")]+"#));
static BLOCKED: LazyLock<Regex> = LazyLock::new(|| re(r"BLOCKED: ([^\n]*)"));
const REFUSED: &str = "PreToolUse:Agent hook error";
const DROPPED: &str = "dropped-dispatches.jsonl";

// The git common directory of the tree at `root`, where the drops are kept: the layout resolver's answer from the files alone (463
// T020; a worktree's `.git` is a file - the coordinator's tree in the develop branch layout - so it is never `<root>/.git` there),
// and `<root>/.git` where no `.git` stands at or above it, as `git rev-parse --git-common-dir` answered before.
fn gitdir(root: &Path) -> PathBuf {
    l7r_base::layout::common_dir(root).unwrap_or_else(|| root.join(".git"))
}

fn key_of(input: &Value) -> String {
    let prompt = field(input, "prompt");
    match BUNDLE.find(prompt) {
        Ok(Some(m)) => m.as_str().to_owned(),
        _ => field(input, "description").to_owned(),
    }
}

// The rows this guard reads, a line at a time and only those kept: a session's transcript reached 658 MB on 2026-11-08, and held whole, every row parsed, the guard grew to 2.3 GB at a turn's end and the laptop's
// memory guard killed it. FROM THE END BACK TO THE LAST TURN END ALONE (477 T288): only the window after it is judged, and the whole
// 765 MB transcript read took the Stop 1.6 to 6.6 s (2026-12-09); with no turn end, the whole of it. Its rows in order, and the bytes
// read.
fn rows_of(transcript: &Path) -> (Vec<Value>, u64) {
    let mut rows = Vec::new();
    let read = l7r_base::transcript::backward::lines(transcript, &mut |raw| {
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
pub(crate) struct Call {
    pub(crate) t: String,
    pub(crate) kind: String,
    pub(crate) key: String,
    pub(crate) refused: bool,
    pub(crate) why: String,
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
        let answered = seq[i + 1..].iter().any(|d| !d.refused && same(d, call));
        let recorded = gone.contains(&(call.kind.clone(), call.key.clone()));
        if call.refused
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

// The refusal: each dispatch left and its drop command - the first few of each and the file holding them all past them (451 T170: a
// turn's three left reached a session at 1,591 characters, 2026-11-23, and the list grows a pair of lines a dispatch).
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
pub(crate) fn refusal(left: &[Call], git_dir: &Path) -> String {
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
    // One dispatch left: its drop command as it runs; several: one form over the list above (451 T170, message-check's cut, where a
    // second list repeated the first). Why the block exists - a refused impl-drift never re-sent, the session idle 5 h waiting on it
    // (feature 385 T22) - is the code's.
    let drop = match left {
        [c] => format!(
            "    make dispatch-dropped TYPE={} BUNDLE=\"{}\" WHY=\"<why it is not owed>\"",
            c.kind, c.key
        ),
        _ => "    make dispatch-dropped TYPE=<type> BUNDLE=\"<its key, as listed above>\" WHY=\"<why it is not owed>\"".to_owned(),
    };
    [
        format!("BLOCKED: {} dispatch(es) a guard refused this turn were neither sent again nor recorded dropped:", left.len()),
        listed::capped_kept(&sent, "    ", git_dir),
        "Send each again once its refusal is met, or, if it is no longer wanted:".to_owned(),
        drop,
    ]
    .join("\n")
}

// The refusal for a turn's end, or None when every refused dispatch is answered.
// PROCESS: REVIEW_OWED_ON_OCCASION.dispatch_answered
pub(crate) fn refusal_for(root: &Path, payload: &Value) -> Option<String> {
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
    let t = ask(root, "date", &["-u", "+%FT%TZ"], "")
        .out
        .trim()
        .to_owned();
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

// `l7r-guard dropped drop --root <clone> --type <t> --bundle <key> --why "<reason>"`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .map_or("", String::as_str)
    };
    if args.first().map(String::as_str) != Some("drop") {
        return Reply { stdout: String::new(), stderr: "usage: l7r-guard dropped drop --root <clone> --type <t> --bundle <key> --why \"<reason>\"\n".to_owned(), code: 2 };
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
