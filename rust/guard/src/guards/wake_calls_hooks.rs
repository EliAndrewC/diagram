//! `wake-calls-hooks` (feature 470 T60; the GM 2026-12-02, on the session's "I can start this now; no tooling needed": "doesn't that
//! require you to remember to do it right?"): THE COORDINATOR'S CALLS PER WAKE, COUNTED AND SAID. WHY: the reviewer notes' fiftieth
//! entry (`specs/449-rust-codebase/port-talk-gm-goal.md`, measured 2026-12-02 from the coordinating session's own transcript) found
//! builder and lane notifications caused 75-87% of its model calls, at 8.6-10.1 calls a wake, each call re-reading 430-590k tokens of
//! context: the cost is context size times calls per wake, and a routine wake's reads, brief and dispatch fit in one call.
//!
//! WHO: the coordinating session alone - a payload with no `agent_id`, in no session the lane's runner started (468 T81, its
//! environment marker, `shared::lane_wake::agent`), in a clone (`COORDINATOR_ROOT` in a suite, else the session's)
//! whose builder pool holds a tree that is not the coordinator's own entry, as `coordinator_hooks` tells it. Everyone else passes
//! before the transcript is read.
//!
//! A WAKE is the transcript's last record that starts a turn (`escalation_hooks::promise::boundary`: a user record of words, not a tool
//! result) - a task-notification, a GM message, a Stop hook's re-prompt (its `Stop hook feedback`, an `isMeta` record `boundary`
//! rejects, so told by its words in `stop_feedback`), a compaction's summary. Its TURNS
//! are the distinct assistant messages since it that call a tool, read backward from the transcript's end (a main transcript runs to
//! hundreds of MB): the call being asked is already written there (observed 2026-12-02 on a subagent's own transcript), and counted
//! once more where it is not.
//!
//! THE NOTICE (`PreToolUse`): past the bar - `WAKE_CALLS_BAR`, a GUESS knob starting at 4 (the task line's) - on the FIRST tool call
//! of a turn only (a turn's parallel calls are one turn, so are told once), and on the first such turn of a wake only (468 T107, the
//! wake's time kept in the session's said-once record, `shared::once`), naming the count, the wake and the one-call batch. It
// GUARD_EDIT_OK: feature 468 T107 - the doc names the once-a-wake rule
//! never refuses: a long wake can be right (a GM's question that needs reading), and the count is what the reviewer reads.
//!
// GUARD_EDIT_OK: feature 477 T353 - the doc names the mid-turn GM notice
//! THE GM'S MID-TURN MESSAGE (477 T353; the GM 2026-12-10, 477 request.md: "I had to wait for several minutes for an
//! acknowledgement to what I've said to you"): a message the GM types while a turn runs reaches the session beside a tool result
//! (a `queued_command` attachment, origin human), and on 2026-12-10 13:25:34Z one waited 82 s and 3 calls for a line of text and
//! 315 s for its answer, its first line of text a progress line. Where the wake's walk meets such a message, `PreToolUse` says so on
//! the next call, below the bar too, once a message (its time in the said-once record), quoting it: acknowledge it in one line before
//! the next call if no line has. Whatever text came before is no bar to it: a hook cannot tell a line that acknowledges the message
//! from a progress line (the plan review of T353, round 1). The walk is the one the count already pays, so it costs no read of its own.
//!
//! THE LOG (`Stop`): one event-log line a wake end - a `Phase` line of `src` [`SRC`], `step` the wake's kind, `t0` the wake, `t` now
//! (the writer's own), `turns` (tool-calling turns) and `calls` (every assistant message, the final words' too: the fiftieth entry's
//! "calls"). A `Phase` line, as `soft_cap.rs` reasons: a new `ev` would join the time-gap stream every reader books
//! (`measure::events::ASIDE`), and no category takes this `src`, so it books no seconds. `make task-time` and the fiftieth entry's
//! measure read the feature's log.
// GUARD_EDIT_OK: feature 470 T60 - adding a guard, the coordinator's calls per wake; fix-up r159 - a guard that missed a Stop re-prompt
// as a wake (lane-111 review f162, f163)

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value};

use crate::guards::coordinator_hooks::common_of;
use crate::guards::escalation_hooks::backward;
use crate::guards::escalation_hooks::promise::boundary;
use crate::guards::event_log_hooks::append_row_with;
use crate::protocol::{Answer, Event, Guard};
use crate::shared::log;
use crate::shared::session::Session;
use crate::shared::state::field;

/// The guard.
pub const GUARD: Guard = Guard {
    name: "wake-calls-hooks",
    events: &["PreToolUse", "Stop"],
    matcher: "*",
    decide,
};

/// The log line's `src`.
pub const SRC: &str = "coordinator-wake";

/// The bar a wake's turns pass before the notice speaks: a GUESS (the task line's "start 4"), `WAKE_CALLS_BAR` over it.
const BAR: u64 = 4;

/// What the transcript says since the last wake.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Wake {
    /// The wake's kind: `task-notification`, `gm`, `stop` or `compact`; "" where none was found.
    pub kind: String,
    /// The wake's timestamp, as the transcript writes it.
    pub at: String,
    /// The distinct assistant messages since it that call a tool.
    pub turns: u64,
    /// Every distinct assistant message since it.
    pub calls: u64,
    /// Whether the asked call's id was found, and whether it is the first tool call of its message.
    pub found: bool,
    pub first: bool,
    // GUARD_EDIT_OK: feature 477 T353 - the GM's mid-turn message the notice tells
    /// The timestamp of the GM's last message typed mid-turn since the wake; "" where none.
    pub heard: String,
    // GUARD_EDIT_OK: feature 477 T353 - the message's words, so the notice names which message (message-check, FIDELITY)
    /// That message's opening words, as the notice quotes them.
    pub heard_words: String,
}

/// A record's words, the leading space trimmed.
fn text(rec: &Value) -> String {
    let text: String = match rec.pointer("/message/content") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(c)) => c.iter().map(|x| field(x, "text")).collect(),
        _ => String::new(),
    };
    text.trim_start().to_owned()
}

/// Whether `rec` is a Stop hook's re-prompt. The live record carries `isMeta: true`, which `boundary` rejects, so it is a check of
/// its own beside it (lane-111's review, f162: a re-prompt's turns were added to the wake before it, logged again at each Stop).
// GUARD_EDIT_OK: fix-up r159 - a guard that missed a Stop re-prompt as a wake (f162)
fn stop_feedback(rec: &Value) -> bool {
    field(rec, "type") == "user" && text(rec).starts_with("Stop hook feedback")
}

// GUARD_EDIT_OK: feature 477 T353 - the GM's mid-turn message, read in the wake's one walk
/// Whether `rec` is a message the GM typed while a turn ran: the harness writes it as an `attachment` of type `queued_command`, its
/// origin human (a background task's notification comes the same way, its origin `task-notification`; observed in the coordinator's
/// transcript, 2026-12-10 13:25:34Z).
fn mid_turn_gm(rec: &Value) -> bool {
    field(rec, "type") == "attachment"
        && rec.pointer("/attachment/type").and_then(Value::as_str) == Some("queued_command")
        && rec
            .pointer("/attachment/origin/kind")
            .and_then(Value::as_str)
            == Some("human")
}

/// The kind of a wake's record.
fn kind(rec: &Value) -> &'static str {
    if rec.get("isCompactSummary") == Some(&Value::Bool(true)) {
        return "compact";
    }
    let text = text(rec);
    if text.starts_with("<task-notification>") {
        "task-notification"
    } else if text.starts_with("Stop hook feedback") {
        "stop"
    } else {
        "gm"
    }
}

/// The wake at the transcript's end, `asked` the tool call's id being asked ("" at a Stop).
pub(crate) fn read(path: &str, asked: &str) -> Wake {
    let mut w = Wake::default();
    let (mut tools, mut all) = (BTreeSet::new(), BTreeSet::new());
    // walking backward, the asked id's message, and the oldest tool call seen of that message so far
    let (mut mine, mut oldest) = (String::new(), String::new());
    let _ = backward(path, &mut |rec| {
        // GUARD_EDIT_OK: fix-up r159 - a Stop re-prompt is a wake though `boundary` rejects its isMeta record (f162)
        if boundary(rec) || stop_feedback(rec) {
            kind(rec).clone_into(&mut w.kind);
            field(rec, "timestamp").clone_into(&mut w.at);
            return true;
        }
        // GUARD_EDIT_OK: feature 477 T353 - the wake's newest mid-turn GM message and its opening words, quoted by the notice
        if w.heard.is_empty() && mid_turn_gm(rec) {
            field(rec, "timestamp").clone_into(&mut w.heard);
            w.heard_words = opening(
                rec.pointer("/attachment/prompt")
                    .and_then(Value::as_str)
                    .unwrap_or(""),
            );
        }
        if field(rec, "type") != "assistant" {
            return false;
        }
        let id = rec
            .pointer("/message/id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let uses: Vec<&str> = rec
            .pointer("/message/content")
            .and_then(Value::as_array)
            .map(|c| {
                c.iter()
                    .filter(|x| field(x, "type") == "tool_use")
                    .map(|x| field(x, "id"))
                    .collect()
            })
            .unwrap_or_default();
        if !asked.is_empty() && uses.contains(&asked) {
            w.found = true;
            mine.clone_from(&id);
        }
        if !mine.is_empty() && id == mine {
            if let Some(u) = uses.first() {
                (*u).clone_into(&mut oldest);
            }
        }
        if !uses.is_empty() {
            tools.insert(id.clone());
        }
        all.insert(id);
        false
    });
    w.turns = tools.len() as u64;
    w.calls = all.len() as u64;
    w.first = !w.found || oldest == asked;
    if !w.found && !asked.is_empty() {
        w.turns += 1;
        w.calls += 1;
    }
    w
}

/// Whether this is the coordinating session in `clone` (the module's doc).
fn coordinator(event: &Event, clone: Option<&Path>) -> bool {
    // GUARD_EDIT_OK: feature 468 T81 - a session the lane's runner started (its environment marker) is not counted
    field(&event.input, "agent_id").is_empty()
        && !crate::shared::lane_wake::agent::started()
        && clone.is_some_and(|c| {
            crate::shared::builder_pool::read_all(&common_of(c))
                .iter()
                .any(|t| !t.coordinator())
        })
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let root = crate::shared::env::opt("COORDINATOR_ROOT").map(std::path::PathBuf::from);
    let clone = root.as_deref().or(session.clone_dir());
    judge(event, session, clone, &crate::shared::env::opt)
}

/// The notice's text.
pub(crate) fn notice(w: &Wake, bar: u64) -> String {
    let at: String = w.at.chars().skip(11).take(5).collect();
    format!(
        "WAKE NOTICE: turn {} since the {at}Z {} woke you (bar {bar}). Batch what you already know you need (reads, brief, dispatch) \
as parallel calls in ONE message.",
        w.turns, w.kind
    )
}

// GUARD_EDIT_OK: feature 477 T353 - the mid-turn notice's text
/// How many characters of the GM's message the notice quotes: enough to tell which message it is (message-check's FIDELITY), a GUESS.
/// PROCESS: NONE (a display length: no process decision lies behind it)
// GUARD_EDIT_OK: feature 477 T353 - the setting's PROCESS citation
const QUOTED: usize = 80;

/// The words of a message the notice quotes: its first line, at most [`QUOTED`] characters, `...` where cut.
fn opening(text: &str) -> String {
    let line = text.trim().lines().next().unwrap_or("");
    let cut: String = line.chars().take(QUOTED).collect();
    if cut.len() < line.len() {
        cut + "..."
    } else {
        cut
    }
}

/// The mid-turn notice's text: the GM's message by its time (`w.heard`) and its opening words.
pub(crate) fn heard(w: &Wake) -> String {
    let hhmm: String = w.heard.chars().skip(11).take(5).collect();
    format!(
        "GM MESSAGE ({hhmm}Z, mid-turn): \"{}\". If no line of yours has acknowledged it yet, acknowledge it in one line of text \
before your next tool call.",
        w.heard_words
    )
}

pub(crate) fn judge(
    event: &Event,
    session: &Session,
    clone: Option<&Path>,
    env: &dyn Fn(&str) -> Option<String>,
) -> Vec<Answer> {
    let path = field(&event.input, "transcript_path");
    let Some(clone) = clone.filter(|_| !path.is_empty() && coordinator(event, clone)) else {
        return Vec::new();
    };
    if event.name == "Stop" {
        let w = read(path, "");
        let mut row = Map::new();
        for (k, v) in [
            ("sid", Value::from(field(&event.input, "session_id"))),
            ("ev", Value::from("Phase")),
            ("src", Value::from(SRC)),
            ("step", Value::from(w.kind.as_str())),
            (
                "t0",
                Value::from(w.at.chars().take(19).collect::<String>() + "Z"),
            ),
            ("turns", Value::from(w.turns)),
            ("calls", Value::from(w.calls)),
            ("clone", Value::from(clone.to_string_lossy().into_owned())),
        ] {
            row.insert(k.into(), v);
        }
        if !w.kind.is_empty() {
            let _ = append_row_with(clone, None, row, env);
        }
        return Vec::new();
    }
    let bar = env("WAKE_CALLS_BAR")
        .and_then(|b| b.parse().ok())
        .unwrap_or(BAR);
    let w = read(path, field(&event.input, "tool_use_id"));
    let said = crate::shared::once::file(&common_of(clone), &event.input);
    // GUARD_EDIT_OK: feature 477 T353 - the GM's mid-turn message told once, below the bar too, ahead of the wake's count
    let mut answers = Vec::new();
    if !w.heard.is_empty()
        && crate::shared::once::repeat(said.as_deref(), "gm-mid-turn", &w.heard, 0).is_none()
    {
        log::fire(
            "wake-calls",
            "reminded",
            &format!("the GM's mid-turn message at {} unanswered", w.heard),
            "gm-mid-turn",
            &event.input,
            session,
        );
        answers.push(Answer::Notice(heard(&w)));
    }
    if w.kind.is_empty() || w.turns <= bar || !w.first {
        return answers;
    }
    // GUARD_EDIT_OK: feature 468 T107 - the notice said once a wake (the GM 2026-12-03: "make each say a thing once until it
    // changes"): 50 notices in the coordinator's three hours to 2026-12-03 05:20Z, 8,465 bytes, over 10 wakes
    if crate::shared::once::repeat(said.as_deref(), "wake-calls", &w.at, 0).is_some() {
        return answers;
    }
    let detail = format!("turn {} since the {} at {}", w.turns, w.kind, w.at);
    log::fire(
        "wake-calls",
        "reminded",
        &detail,
        "calls-per-wake",
        &event.input,
        session,
    );
    // GUARD_EDIT_OK: feature 477 T353 - the wake's count after the mid-turn notice
    answers.push(Answer::Notice(notice(&w, bar)));
    answers
}

#[cfg(test)]
mod tests;
