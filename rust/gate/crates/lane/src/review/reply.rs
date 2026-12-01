//! THE REVIEWER'S REPLY, AWAITED (468 T26): `l7r-gate lane review reply <output-file> <reply-file>`, `make tier-review DO=reply
//! OUTPUT= REPLY=` - the `tier-cycle` agent's wait for its own `spec-fidelity` reply, in its own turn.
//!
//! WHY: a subagent's Agent dispatch is ALWAYS asynchronous - asked for the foreground or not, it returns "Async agent launched"
//! with the reviewer's `output_file` (measured 2026-12-01 over this session's subagent transcripts: every nested dispatch that
//! launched under Claude Code 2.1.321 to 2.1.332 did so, the only synchronous results being guard refusals and forks). A reviewer
//! that ends its own turn on background work of its own sends an INTERIM notice ("waiting on its own background work"); the
//! tier-cycle that then ended its turn to wait was gone when the real reply came, so that notice woke the coordinating session
//! instead, the reply went unrecorded and lane-71 sat over an hour with 29 hand-ins behind it. This command waits for the reply
//! where the tier-cycle can: in a Bash call of its own turn, at most [`WAIT`] a call (under the 180 s at which a subagent's
//! foreground call is moved to the background, 464 T86), exit 3 to be run again, and saves the reply WHOLE as it reads it.
//!
//! The reply is the reviewer's FINAL message - the text of the last assistant message in its transcript (the records sharing that
//! message's id, a streamed message's blocks) - and only where it holds a `VERDICT:` line, the bundle's form; an interim stop
//! holds none.

use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use l7r_gate_reviews::reviews::tier_review::VERDICT;
use serde_json::Value;

/// A call's longest wait (GUESS knob: under the 180 s at which a subagent's foreground call is moved to the background, 464 T86).
pub const WAIT: Duration = Duration::from_secs(160);
/// How often the transcript is read again while it waits (GUESS knob: a reading is a file of well under a megabyte).
pub const STEP: Duration = Duration::from_secs(2);

/// An assistant record's message id and text blocks; None for any other record.
fn texts(record: &Value) -> Option<(Option<String>, Vec<String>)> {
    if record.get("type").and_then(Value::as_str) != Some("assistant") {
        return None;
    }
    let message = record.get("message")?;
    let said = message
        .get("content")?
        .as_array()?
        .iter()
        .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|b| b.get("text").and_then(Value::as_str))
        .map(str::to_owned)
        .collect();
    Some((
        message.get("id").and_then(Value::as_str).map(str::to_owned),
        said,
    ))
}

/// The reviewer's final reply in its JSONL `transcript` (the module's doc), or None while it has none.
#[must_use]
pub fn final_reply(transcript: &str) -> Option<String> {
    let records: Vec<(Option<String>, Vec<String>)> = transcript
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|r| texts(&r))
        .collect();
    let at = records.iter().rposition(|(_, t)| !t.is_empty())?;
    let reply = match &records[at].0 {
        Some(id) => records
            .iter()
            .filter(|(i, _)| i.as_ref() == Some(id))
            .flat_map(|(_, t)| t.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join("\n\n"),
        None => records[at].1.join("\n\n"),
    };
    reply
        .lines()
        .any(|l| l.trim_start().starts_with(VERDICT))
        .then(|| reply.trim().to_owned())
}

/// The last words of a transcript with no reply yet, for the owed line: its last assistant text, cut.
fn last_words(transcript: &str) -> String {
    let words = transcript
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|r| texts(&r))
        .filter_map(|(_, t)| t.last().cloned())
        .next_back()
        .unwrap_or_else(|| "none yet".to_owned());
    words
        .chars()
        .take(160)
        .collect::<String>()
        .replace('\n', " ")
}

/// Wait up to `wait` for the reviewer's final reply in its transcript `out`, reading it every `step`; once it is there, write it
/// WHOLE to `reply` (exit 0), else say it is owed and how to wait on (exit 3). A transcript not yet written reads as no reply.
///
/// # Errors
///
/// The reply's file that cannot be written.
pub fn await_reply(
    out: &Path,
    reply: &Path,
    wait: Duration,
    step: Duration,
) -> Result<(String, i32), String> {
    let start = Instant::now();
    loop {
        let transcript = std::fs::read_to_string(out).unwrap_or_default();
        if let Some(text) = final_reply(&transcript) {
            std::fs::write(reply, format!("{text}\n")).map_err(|e| {
                format!(
                    "tier review: cannot write the reply to {}: {e}\n",
                    reply.display()
                )
            })?;
            return Ok((
                format!(
                    "tier review: the reviewer's reply saved to {} ({} bytes) - record it: make tier-review DO=record (a review) or DO=fixed COMMIT= (a fix-up check) with REPLY={}\n",
                    reply.display(),
                    text.len() + 1,
                    reply.display()
                ),
                0,
            ));
        }
        if start.elapsed() >= wait {
            return Ok((
                format!(
                    "tier review: no final reply yet in {} (its last words: \"{}\") - run the same command again; it waits up to {} s a call. never end your turn on the reviewer: its later notice would wake the coordinating session, not you (468 T26)\n",
                    out.display(),
                    last_words(&transcript),
                    WAIT.as_secs()
                ),
                3,
            ));
        }
        sleep(step);
    }
}

#[cfg(test)]
mod tests;
