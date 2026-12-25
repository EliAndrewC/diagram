// The prompt's line on a turn that the GM did not start: do the work without telling it, and what may be told.
//
// A prompt also comes with a background job's end, a hook's wake, the session's own timer and another session's message, and those are
// most of the coordinating session's turns. The harness asks the prompt hook on each. The line is said once a turn, at the prompt that
// opens it: a notice that arrives while a turn runs says nothing more, and one that arrives in a turn of the GM's leaves it theirs.

use serde_json::Value;

use super::backward;
use l7r_base::state::field;

// The line itself.
// PROCESS: GM_ESCALATIONS_FILTERED.unasked_turn_quiet
const LINE: &str = "The GM did not start this turn: do its work without telling them, except an answer you owe them, something that changed for \
them, or a fault only they can settle. Write no line before a command. With none of these to tell, end with no text at all, never a lone \
mark; told that your response had no visible output, end with no text again.";

// How a prompt that nobody typed opens: a notice of the harness's, or a message of another session, as sent and as the transcript has it.
const SENT: [&str; 3] = [
    "<task-notification>",
    "<cross-session-message",
    "Another Claude session sent a message:",
];

// Whether the transcript's record `rec` says who started the turn now opening, or that one runs already: true where it was not the GM,
// false where it was or where a turn runs, none where it says neither. `sent` is whether the prompt opens as one of [`SENT`].
//
// The harness may or may not have written the prompt's own record when the hook is asked, so both ends are read: that record, or what
// stands before it, the last turn's end or a timer's mark.
fn unasked(rec: &Value, sent: bool) -> Option<bool> {
    match (field(rec, "type"), field(rec, "subtype")) {
        ("system", "turn_duration") => Some(sent),
        ("system", "scheduled_task_fire") => Some(true),
        // the prompt's own record; a tool's result, a held Stop and a compaction's summary have neither mark, and a turn runs there
        ("user", _) => {
            let origin = rec.pointer("/origin/kind").and_then(Value::as_str);
            let timed = !field(rec, "scheduledTaskId").is_empty();
            Some(timed || matches!(origin, Some("task-notification" | "peer")))
        }
        ("assistant", _) => Some(false),
        // a message or a notice taken in while a turn runs
        ("attachment", _) => {
            (rec.pointer("/attachment/type")? == "queued_command").then_some(false)
        }
        _ => None,
    }
}

// Whether `prompt` is a notice or another session's message, by how it opens.
pub(crate) fn sent(prompt: &str) -> bool {
    SENT.iter().any(|s| prompt.trim_start().starts_with(s))
}

// The line, where `prompt` opens a turn of the session at `transcript` that the GM did not start.
pub(crate) fn note(prompt: &str, transcript: &str) -> Option<String> {
    let sent = sent(prompt);
    let mut found = false;
    let _ = backward(transcript, &mut |rec| {
        let said = unasked(rec, sent);
        found = said == Some(true);
        said.is_some()
    });
    found.then(|| LINE.to_owned())
}

#[cfg(test)]
mod tests;
