// `wake-calls-hooks`: THE COORDINATOR'S CALLS PER WAKE, COUNTED AND SAID. Notifications from builders and the lane cause most of
// the coordinating session's model calls, and each call reads its whole context again, so the cost is the context's size times
// the calls per wake. A routine wake's reads, brief and dispatch fit in one call. The session does not hold to that by
// remembering it, so this guard counts and says it.
//
// WHO: the coordinating session alone - a payload with no `agent_id`, in no session that the lane's runner started and in no
// child session (`l7r_lane_facts::agent::headless_here`), in a clone (`COORDINATOR_ROOT` in a suite, else the session's)
// whose builder pool holds a tree that is not the coordinator's own entry, as `coordinator_hooks` tells it. Everyone else passes
// before the transcript is read.
//
// A WAKE is the transcript's last record that starts a turn: a task-notification, a message from the GM, a Stop hook's re-prompt
// or a compaction's summary. `escalation_hooks::promise::boundary` finds each as a user record that holds words and no tool
// result. It rejects the re-prompt, which `stop_feedback` finds by its words. The wake's TURNS are the distinct assistant
// messages since it that call a tool. They are read backward from the transcript's end, since a main transcript runs to hundreds
// of megabytes. The call being asked is normally written there already, and is counted as one more where it is not.
//
// THE NOTICE (`PreToolUse`) speaks past the bar, `WAKE_CALLS_BAR`. It comes on the FIRST tool call of a turn only, since a turn's
// parallel calls are one turn, and on the first such turn of a wake only: the wake's time is kept in the session's said-once
// record (`l7r_base::once`). It names the count and the wake, and advises sending the calls together in one message. It never
// refuses, because a long wake can be right, as for a question from the GM that needs reading.
//
// A HUNT OR A MEND BY HAND is refused past a setting's commands in a row (`by_hand`), whatever the wake's own count.
//
// THE GM'S MID-TURN MESSAGE. A message that the GM types while a turn runs reaches the session beside a tool result (a
// `queued_command` attachment, origin human), and can wait minutes for a line in reply. Where the walk over the wake meets such a
// message, `PreToolUse` says so on the next call, below the bar too, once a message (its time in the said-once record), and
// quotes it: acknowledge it in one line before the next call if no line has. Text that came after the message does not silence
// the notice, because a hook cannot tell a line that acknowledges the message from a progress line. The walk is the one the count
// already pays for, so this costs no read of its own.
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
use l7r_base::state::field;
use l7r_event_log::guards::event_log_hooks::append_row_with;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_os::log;
use l7r_os::session::Session;
use l7r_text::layout::common_git_dir;

// The guard.
pub const GUARD: Guard = Guard {
    name: "wake-calls-hooks",
    events: &["PreToolUse", "Stop"],
    matcher: "*",
    decide,
};

// The log line's `src`.
pub const SRC: &str = "coordinator-wake";

// The bar that a wake's turns pass before the notice speaks: a GUESS. The environment variable `WAKE_CALLS_BAR` replaces it.
// PROCESS: TOOL_CALLS_BATCHED.wake_turns_noticed
const BAR: u64 = 4;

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
    // Whether the asked call's id was found, and whether it is the first tool call of its message.
    pub found: bool,
    pub first: bool,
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

// The wake at the transcript's end; `asked` is the id of the tool call being asked, "" at a Stop.
pub(crate) fn read(path: &str, asked: &str) -> Wake {
    let mut w = Wake::default();
    let (mut tools, mut all) = (BTreeSet::new(), BTreeSet::new());
    // Since the walk goes backward: the message of the asked id, and the oldest tool call of that message seen so far.
    let (mut mine, mut oldest) = (String::new(), String::new());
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

// Whether this is the coordinating session in `clone` (the module's doc).
fn coordinator(event: &Event, clone: Option<&Path>) -> bool {
    field(&event.input, "agent_id").is_empty()
        && !l7r_lane_facts::agent::headless_here()
        && clone.is_some_and(|c| {
            l7r_text::builder_pool::read_all(&common_git_dir(c))
                .iter()
                .any(|t| !t.coordinator())
        })
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let root = l7r_text::env::opt("COORDINATOR_ROOT").map(std::path::PathBuf::from);
    let clone = root.as_deref().or(session.clone_dir());
    judge(event, session, clone, &l7r_text::env::opt)
}

// The text of the notice on the wake's count.
pub(crate) fn notice(w: &Wake, bar: u64) -> String {
    let at: String = w.at.chars().skip(11).take(5).collect();
    format!(
        "WAKE NOTICE: turn {} since the {at}Z {} woke you (bar {bar}). Batch what you already know you need (reads, brief, dispatch) \
as parallel calls in ONE message.",
        w.turns, w.kind
    )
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
    if let Some(said) = by_hand::judged(&common_git_dir(clone), &event.input) {
        let (did, detail, answers) = match said {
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
    let bar = env("WAKE_CALLS_BAR")
        .and_then(|b| b.parse().ok())
        .unwrap_or(BAR);
    let w = read(path, field(&event.input, "tool_use_id"));
    let said = l7r_base::once::file(&common_git_dir(clone), &event.input);
    // Said below the bar too, and ahead of the wake's count: the GM waits on it.
    // PROCESS: GM_MESSAGE_ACKNOWLEDGED.mid_turn_message_told
    // PROCESS: GM_MESSAGE_ACKNOWLEDGED.text_is_no_bar
    let mut answers = Vec::new();
    if !w.heard.is_empty()
        && l7r_base::once::repeat(said.as_deref(), "gm-mid-turn", &w.heard, 0).is_none()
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
    // PROCESS: TOOL_CALLS_BATCHED.wake_turns_noticed
    if w.kind.is_empty() || w.turns <= bar || !w.first {
        return answers;
    }
    // Once a wake: repeated on each later turn, the notice would only add to the context it is meant to spare.
    if l7r_base::once::repeat(said.as_deref(), "wake-calls", &w.at, 0).is_some() {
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
    answers.push(Answer::Notice(notice(&w, bar)));
    answers
}

#[cfg(test)]
mod tests;
