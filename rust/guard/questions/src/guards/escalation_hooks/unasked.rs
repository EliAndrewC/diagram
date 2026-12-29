// The prompt's line on a turn that the GM did not start: that they are shown all it writes, and that it says only what is news.
//
// A prompt also comes with a background job's end, a hook's wake, the session's own timer and another session's message, and those are
// most of the coordinating session's turns. The harness asks the prompt hook on each. The line is said once a turn, at the prompt that
// opens it: a notice that arrives while a turn runs says nothing more, and one that arrives in a turn of the GM's leaves it theirs.

use serde_json::Value;

use super::backward;
use super::woken::{woken, JUDGE};
use karo_base::state::field;

// The line itself; where a hook's wake opened the turn, [`JUDGE`] says the same and asks for a verdict on it.
// PROCESS: GM_ESCALATIONS_FILTERED.unasked_turn_quiet
const LINE: &str = "The GM did not start this turn, and is shown everything you write in it. Say only what is news to them; where nothing is, do the \
work and end in a word.";

// How a prompt that nobody typed opens: a notice of the harness's, a message of another session or of the session's own
// helper, as sent, and either message as the transcript has it.
const SENT: [&str; 4] = [
    "<task-notification>",
    "<cross-session-message",
    "<agent-message",
    "Another Claude session sent a message:",
];

// Whether the transcript's record `rec` says who started the turn now opening, or that one runs already: true where it was not the GM,
// false where it was or where a turn runs, none where it says neither. A record of another prompt's, whose turn the GM broke off
// before a word was written, says nothing of this one, so the prompt's own words are held against it.
//
// The harness may or may not have written the prompt's own record when the hook is asked, so both ends are read: that record, or what
// stands before it, the last turn's end or a timer's mark.
fn unasked(rec: &Value, prompt: &str) -> Option<bool> {
    let sent = sent(prompt);
    match (field(rec, "type"), field(rec, "subtype")) {
        ("system", "turn_duration") => Some(sent),
        ("system", "scheduled_task_fire") => {
            let own = field(rec, "prompt");
            Some(same(own, prompt) || cut(own, prompt))
        }
        // the prompt's own record; a tool's result, a held Stop and a compaction's summary have neither mark, and a turn runs there
        ("user", _) => {
            let origin = rec.pointer("/origin/kind").and_then(Value::as_str);
            let timed = !field(rec, "scheduledTaskId").is_empty();
            let own = rec.pointer("/message/content").and_then(Value::as_str);
            Some(
                (timed && same(own.unwrap_or_default(), prompt))
                    || (sent && matches!(origin, Some("task-notification" | "peer"))),
            )
        }
        ("assistant", _) => Some(false),
        // a message or a notice taken in while a turn runs
        ("attachment", _) => {
            (rec.pointer("/attachment/type")? == "queued_command").then_some(false)
        }
        _ => None,
    }
}

// Whether the record's words `own` are the prompt's; a record with none is taken as its own.
fn same(own: &str, prompt: &str) -> bool {
    own.is_empty() || own.trim() == prompt.trim()
}

// Whether a timer's mark `own` is the start of `prompt`, cut off: the harness keeps no more than a prompt's first characters there. A
// shorter one is whole, and must be the prompt itself.
fn cut(own: &str, prompt: &str) -> bool {
    own.encode_utf16().count() >= MARK_KEEPS && prompt.trim().starts_with(own.trim())
}

// How many characters of a timer's prompt its mark keeps, as Claude Code 2.1.358 writes it.
// PROCESS: NONE
const MARK_KEEPS: usize = 200;

// Whether `prompt` is a notice or another session's message, by how it opens.
pub(crate) fn sent(prompt: &str) -> bool {
    SENT.iter().any(|s| prompt.trim_start().starts_with(s))
}

// The line, where `prompt` opens a turn of the session at `transcript` that the GM did not start.
pub(crate) fn note(prompt: &str, transcript: &str) -> Option<String> {
    let mut found = false;
    let _ = backward(transcript, &mut |rec| {
        let said = unasked(rec, prompt);
        found = said == Some(true);
        said.is_some()
    });
    let line = if woken(prompt) { JUDGE } else { LINE };
    found.then(|| line.to_owned())
}

#[cfg(test)]
mod tests;
