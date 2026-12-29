// `wake-calls-hooks`: THE COORDINATOR'S CALLS PER WAKE, COUNTED. Notifications from builders and the lane cause most of
// the coordinating session's model calls, and each call reads its whole context again, so the cost is the context's size times
// the calls per wake. This guard counts them. It says nothing of the count: its notice past 4 turns was followed by a turn of
// several calls 18.6% of the time, against 35.7% after any other notice, and was retired.
// PROCESS: TOOL_CALLS_BATCHED.wake_count_logged
//
// WHO: the coordinating session alone - a payload with no `agent_id`, in no session that the lane's runner started and in no
// child session (`karo_lane_facts::agent::headless_here`), in a clone (`COORDINATOR_ROOT` in a suite, else the session's)
// whose builder pool holds a tree that is not the coordinator's own entry, as `coordinator_hooks` tells it. Everyone else passes
// before the transcript is read.
//
// A WAKE is the transcript's last record that starts a turn: a task-notification, a message from the GM, a Stop hook's re-prompt
// or a compaction's summary. `escalation_hooks::promise::boundary` finds each as a user record that holds words and no tool
// result. It rejects the re-prompt, which `stop_feedback` finds by its words. The wake's TURNS are the distinct assistant
// messages since it that call a tool. They are read backward from the transcript's end, since a main transcript runs to hundreds
// of megabytes.
//
// A HUNT OR A MEND BY HAND is refused past a setting's commands in a row (`by_hand`), whatever the wake's own count.
//
// THE GM'S MID-TURN MESSAGE. A message that the GM types while a turn runs reaches the session beside a tool result (a
// `queued_command` attachment, origin human), and can wait minutes for a line in reply. Where the walk over the wake meets such a
// message, `PreToolUse` says so on the next call, once a message (its time in the session's said-once record, `karo_base::once`), and
// quotes it: acknowledge it in one line before the next call if no line has. Text that came after the message does not silence
// the notice, because a hook cannot tell a line that acknowledges the message from a progress line.
//
// THE LOG (`Stop`): one event-log line for each wake's end - a `Phase` line with `src` [`SRC`], `step` the wake's kind, `t0` the
// wake, `t` now (the writer's own), `turns` (tool-calling turns) and `calls` (every assistant message, the final words' too). It
// is a `Phase` line because a new `ev` would join the time-gap stream that every reader books (`measure::events::ASIDE`), while
// no category takes this `src`, so it books no seconds.

mod by_hand;

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value};

use crate::guards::escalation_hooks::backward;
use crate::guards::escalation_hooks::promise::boundary;
use karo_base::state::field;
use karo_event_log::guards::event_log_hooks::append_row_with;
use karo_hooks::protocol::{notice_once, Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;
use karo_text::layout::common_git_dir;

// The guard.
pub const GUARD: Guard = Guard {
    name: "wake-calls-hooks",
    events: &["PreToolUse", "Stop"],
    matcher: "*",
    decide,
};

// The log line's `src`.
pub const SRC: &str = "coordinator-wake";

// What the transcript says since the last wake.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Wake {
    // The wake's kind: `task-notification`, `gm`, `stop` or `compact`; "" where none was found.
    pub kind: String,
    // The wake's timestamp, as the transcript writes it.
    pub at: String,
    // The distinct assistant messages since it that call a tool.
    pub turns: u64,
    // Every distinct assistant message since it.
    pub calls: u64,
    // The timestamp of the GM's last message typed mid-turn since the wake; "" where none.
    pub heard: String,
    // That message's opening words, which the notice quotes so that the session knows which message is meant.
    pub heard_words: String,
}

// A record's words, the leading space trimmed.
fn text(rec: &Value) -> String {
    let text: String = match rec.pointer("/message/content") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(c)) => c.iter().map(|x| field(x, "text")).collect(),
        _ => String::new(),
    };
    text.trim_start().to_owned()
}

// Whether `rec` is a Stop hook's re-prompt. Its record carries `isMeta: true`, which `boundary` rejects, so it needs a check of
// its own; without it a re-prompt's turns would be added to the wake before it and logged again at each Stop.
fn stop_feedback(rec: &Value) -> bool {
    field(rec, "type") == "user" && text(rec).starts_with("Stop hook feedback")
}

// Whether `rec` is a message the GM typed while a turn ran. The harness writes it as an `attachment` of type `queued_command`
// whose origin is human; a background task's notification comes the same way, its origin `task-notification`.
fn mid_turn_gm(rec: &Value) -> bool {
    field(rec, "type") == "attachment"
        && rec.pointer("/attachment/type").and_then(Value::as_str) == Some("queued_command")
        && rec
            .pointer("/attachment/origin/kind")
            .and_then(Value::as_str)
            == Some("human")
}

// The kind of a wake's record.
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

// The wake at the transcript's end.
pub(crate) fn read(path: &str) -> Wake {
    let mut w = Wake::default();
    let (mut tools, mut all) = (BTreeSet::new(), BTreeSet::new());
    let _ = backward(path, &mut |rec| {
        if boundary(rec) || stop_feedback(rec) {
            kind(rec).clone_into(&mut w.kind);
            field(rec, "timestamp").clone_into(&mut w.at);
            return true;
        }
        // The walk goes backward, so the first message met is the newest.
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
        let calls = rec
            .pointer("/message/content")
            .and_then(Value::as_array)
            .is_some_and(|c| c.iter().any(|x| field(x, "type") == "tool_use"));
        if calls {
            tools.insert(id.clone());
        }
        all.insert(id);
        false
    });
    w.turns = tools.len() as u64;
    w.calls = all.len() as u64;
    w
}

// Whether this is the coordinating session in `clone` (the module's doc).
fn coordinator(event: &Event, clone: Option<&Path>) -> bool {
    field(&event.input, "agent_id").is_empty()
        && !karo_lane_facts::agent::headless_here()
        && clone.is_some_and(|c| {
            karo_text::builder_pool::read_all(&common_git_dir(c))
                .iter()
                .any(|t| !t.coordinator())
        })
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let root = karo_text::env::opt("COORDINATOR_ROOT").map(std::path::PathBuf::from);
    let clone = root.as_deref().or(session.clone_dir());
    judge(event, session, clone, &karo_text::env::opt)
}

// How many characters of the GM's message the notice quotes, enough to tell which message it is: a GUESS.
// PROCESS: NONE (a display length: no process decision lies behind it)
const QUOTED: usize = 80;

// The words of a message the notice quotes: its first line, at most [`QUOTED`] characters, `...` where cut.
fn opening(text: &str) -> String {
    let line = text.trim().lines().next().unwrap_or("");
    let cut: String = line.chars().take(QUOTED).collect();
    if cut.len() < line.len() {
        cut + "..."
    } else {
        cut
    }
}

// The text of the notice on a mid-turn message: its time (`w.heard`) and its opening words.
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
    // PROCESS: TOOL_CALLS_BATCHED.wake_count_logged
    if event.name == "Stop" {
        let w = read(path);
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
    if let Some(said) = by_hand::judged(&common_git_dir(clone), &event.input) {
        let (did, detail, answers) = match said {
            // ESCAPE RECORDED HERE: BY_HAND_OK
            by_hand::Said::Escaped(why) => ("escaped", why, Vec::new()),
            by_hand::Said::Refused(text, n) => (
                "blocked",
                format!("{n} in a row"),
                vec![Answer::Refuse(text)],
            ),
        };
        log::fire("wake-calls", did, &detail, "by-hand", &event.input, session);
        if !answers.is_empty() {
            return answers;
        }
    }
    let w = read(path);
    let said = karo_base::once::file(&common_git_dir(clone), &event.input);
    // PROCESS: GM_MESSAGE_ACKNOWLEDGED.mid_turn_message_told
    // PROCESS: GM_MESSAGE_ACKNOWLEDGED.text_is_no_bar
    if w.heard.is_empty() {
        return Vec::new();
    }
    let answers = notice_once(said.as_deref(), "gm-mid-turn", &w.heard, heard(&w));
    if !answers.is_empty() {
        log::fire(
            "wake-calls",
            "reminded",
            &format!("the GM's mid-turn message at {} unanswered", w.heard),
            "gm-mid-turn",
            &event.input,
            session,
        );
    }
    answers
}

#[cfg(test)]
mod tests;
