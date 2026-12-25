// The prompt's line on a turn that the GM did not start: that they are shown none of what it writes but a message under a mark, and which
// mark is for what. The display hook does the withholding (`l7r_lane_facts::shown`).
//
// A prompt also comes with a background job's end, a hook's wake, the session's own timer and another session's message, and those are
// most of the coordinating session's turns. The harness asks the prompt hook on each. The line is said once a turn, at the prompt that
// opens it: a notice that arrives while a turn runs says nothing more, and one that arrives in a turn of the GM's leaves it theirs.

use serde_json::Value;

use super::backward;
use l7r_base::state::field;

// The line itself.
// PROCESS: GM_ESCALATIONS_FILTERED.unasked_turn_quiet
const LINE: &str = "The GM did not start this turn, so nothing you write in it is shown to them, except a message that opens with a mark: \
`ANSWER:` what they asked and no message has answered; `CHANGED:` a thing they asked for is finished, or works otherwise than they were told; \
`FAULT:` work is stopped and only they can free it; `QUESTION:` one put to them, by its id. A step of a thing, a count that moved, a save, a \
filing, a refused or repeated command, a job started or ended and what you do next are none of these: do the work and end, in a word or none.";

// What a refused Stop of such a turn adds, since its rewritten message is held too.
pub(crate) const MARKED: &str =
    "The GM is not shown this turn's text: open the message they must see with its mark (`QUESTION:`, `CHANGED:`).";

// The prompt's line on the texts held back since the GM last wrote, `held` their first lines; none where there are none. The last ones are
// named, the others counted.
// PROCESS: GM_ESCALATIONS_FILTERED.unasked_turn_quiet
pub(crate) fn listed(held: &[String]) -> Option<String> {
    let last = &held[held.len().saturating_sub(NAMED)..];
    (!held.is_empty()).then(|| {
        format!(
            "NOT SHOWN TO THE GM since they last wrote, {} of your messages, the last {} by their first lines:\n- {}\nSay in your answer only what they still need of these.",
            held.len(),
            last.len(),
            last.join("\n- ")
        )
    })
}

// How many held texts the line names.
// PROCESS: GUESS
const NAMED: usize = 5;

// How a prompt that nobody typed opens: a notice of the harness's, or a message of another session, as sent and as the transcript has it.
const SENT: [&str; 3] = [
    "<task-notification>",
    "<cross-session-message",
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
    found.then(|| LINE.to_owned())
}

#[cfg(test)]
mod tests;
