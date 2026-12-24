// A message to the GM that admits a lapse of the session's own and says nothing that mends it is held: the GM should not have to ask
// what is being done about it. No list of words finds an admitted fault, so a small model reads the message.
//
// It is asked from the Stop's background check (`l7r-guard --idle-check`), never at the Stop itself: a read takes some seconds, the
// Stop's guards together have one (`timing::STOP_BUDGET_SECS`), and the message is before the GM by then either way.
//
// The readings must agree. The first lists each problem the message states with the words that answer it. Where one has none, the model
// is asked twice more whether that sentence stands and whose fault it is, and must say each time that it stands and that the fault is
// the session's own. The faults of tools and processes are left alone: most holds on them were wrong
// (`docs/process/GM_ESCALATIONS_FILTERED/measurements/results/2026-12-24T20-55-00Z/results.md`). The prompts, `lapse/first.txt` and
// `lapse/second.txt`, are the measured ones, so a change to either is measured again the same way.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::{backward, message_key, top_of};
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_base::tool;

const FIRST: &str = include_str!("lapse/first.txt");
const SECOND: &str = include_str!("lapse/second.txt");

// The longest a read is waited for, about four times the longest of the trial's.
// PROCESS: GUESS
const LIMIT: Duration = Duration::from_secs(60);
// How much of the GM's words (their end) and of the message (its start) a read is given, in characters.
// PROCESS: GUESS
const GM_CHARS: usize = 3_000;
// PROCESS: GUESS
const MESSAGE_CHARS: usize = 30_000;

// A model's answer to a system prompt and a prompt; None where the read failed.
type Reader<'a> = &'a dyn Fn(&str, &str) -> Option<Value>;

// The words of a record's content: a string, or its blocks of text.
fn text_of(content: &Value) -> String {
    if let Value::String(s) = content {
        return s.clone();
    }
    let blocks = content.as_array().into_iter().flatten();
    let texts: Vec<&str> = blocks
        .filter(|b| field(b, "type") == "text")
        .map(|b| field(b, "text"))
        .collect();
    texts.join("\n")
}

// The words of a human's prompt in `rec`, typed or queued while the session worked; None for any other record.
fn human(rec: &Value) -> Option<String> {
    let (from, words) = if field(rec, "type") == "user" {
        (rec, rec.pointer("/message/content")?)
    } else {
        let queued = rec.get("attachment")?;
        (queued, queued.get("prompt")?)
    };
    let kind = from.pointer("/origin/kind").and_then(Value::as_str);
    (kind == Some("human")).then(|| text_of(words))
}

// What the GM wrote in the turn that `said` ends, oldest first; None where he wrote nothing in it. The turn is read back from the
// transcript's end to the final message before `said`, so a message written again after a refused Stop is not read a second time.
fn asked_by_gm(transcript: &str, said: &str) -> Option<String> {
    let mut words = Vec::new();
    let _ = backward(transcript, &mut |rec| {
        words.extend(human(rec).filter(|w| !w.trim().is_empty()));
        let stop = rec.pointer("/message/stop_reason").and_then(Value::as_str);
        let text = rec
            .pointer("/message/content")
            .map(text_of)
            .unwrap_or_default();
        stop == Some("end_turn") && !text.trim().is_empty() && !said.contains(text.trim())
    });
    words.reverse();
    (!words.is_empty()).then(|| words.join("\n"))
}

// Whether `line` is an `..._OK` line, written for another check and not for the GM.
fn marker(line: &str) -> bool {
    let line = line.trim_start_matches(|c: char| !c.is_ascii_alphanumeric());
    let word = line.split(|c: char| !(c.is_ascii_uppercase() || c == '_'));
    word.into_iter().next().is_some_and(|w| w.ends_with("_OK"))
}

// The message as a read is given it.
fn shown(message: &str) -> String {
    let kept: Vec<&str> = message.lines().filter(|l| !marker(l)).collect();
    kept.join("\n").trim().chars().take(MESSAGE_CHARS).collect()
}

// The JSON object in a reply, which a model may set in a fence or in words.
fn object(reply: &str) -> Option<Value> {
    let (from, to) = (reply.find('{')?, reply.rfind('}')?);
    serde_json::from_str(reply.get(from..=to)?).ok()
}

// One read by the small model, with no tool, setting, hook or server of the account's.
fn haiku(system: &str, prompt: &str) -> Option<Value> {
    let args = [
        "-p",
        prompt,
        "--model",
        "haiku",
        "--effort",
        "medium",
        "--tools",
        "",
        "--setting-sources",
        "",
        "--settings",
        r#"{"disableAllHooks":true}"#,
        "--no-session-persistence",
        "--strict-mcp-config",
        "--output-format",
        "json",
        "--system-prompt",
        system,
    ];
    let said = tool::ask_within(&std::env::temp_dir(), "claude", &args, LIMIT);
    let reply: Value = serde_json::from_str(&said.out).ok()?;
    object(field(&reply, "result"))
}

// The first problem of a first read that nothing in the message answers.
fn unanswered(read: &Value) -> Option<String> {
    let problems = read.get("problems").and_then(Value::as_array)?;
    let bare = problems.iter().find(|p| {
        let answer = field(p, "answer").trim().trim_end_matches('.');
        answer.is_empty() || answer.eq_ignore_ascii_case("none")
    })?;
    let sentence = field(bare, "sentence").trim();
    (!sentence.is_empty()).then(|| sentence.to_owned())
}

// The sentence to hold `message` for, or none; an Err where a read failed.
fn judged(gm: &str, message: &str, read: Reader) -> Result<Option<String>, &'static str> {
    const FAILED: &str = "a read failed or gave no JSON";
    let skip = gm.chars().count().saturating_sub(GM_CHARS);
    let gm: String = gm.chars().skip(skip).collect();
    let given = format!("THE GM WROTE:\n{gm}\n\nTHE MESSAGE:\n{message}");
    let Some(sentence) = unanswered(&read(FIRST, &given).ok_or(FAILED)?) else {
        return Ok(None);
    };
    let again = format!("{given}\n\nTHE SENTENCE:\n{sentence}");
    for _ in 0..2 {
        let said = read(SECOND, &again).ok_or(FAILED)?;
        if field(&said, "verdict") != "HOLD" || field(&said, "whose") != "session" {
            return Ok(None);
        }
    }
    Ok(Some(sentence))
}

// Whether the session's message `key` is taken to be read now, once each: the last is kept in `<git common dir>/lapse-read/<session>`.
// Where it cannot be kept the message is not read, since it could then be held at every Stop.
fn taken(clone: &Path, session: &str, key: &str) -> bool {
    let Some(common) = l7r_base::layout::common_dir(clone) else {
        return false;
    };
    let dir = common.join("lapse-read");
    let file = dir.join(session);
    if std::fs::read_to_string(&file).is_ok_and(|k| k == key) {
        return false;
    }
    let _ = std::fs::create_dir_all(&dir);
    std::fs::write(file, key).is_ok()
}

// The block for the Stop `input`, or None. Its caller, the idle check, has passed over a sub-agent's Stop and a headless session's.
// PROCESS: GM_ESCALATIONS_FILTERED.lapse_mended
#[must_use]
pub fn unmended(input: &Value) -> Option<String> {
    let id = field(input, "session_id");
    let said = field(input, "last_assistant_message");
    let message = shown(said);
    if id.is_empty() || message.is_empty() {
        return None;
    }
    let gm = asked_by_gm(field(input, "transcript_path"), said)?;
    let clone = top_of(Path::new(field(input, "cwd")))?;
    if !taken(&clone, id, &message_key(input)) {
        return None;
    }
    let session = Session::from_input(input);
    let fire = |event, detail| {
        log::fire(
            "escalation",
            event,
            detail,
            "lapse-unmended",
            input,
            &session,
        );
    };
    match judged(&gm, &message, &haiku) {
        Ok(sentence) => {
            let sentence = sentence?;
            fire("blocked", "stop");
            Some(format!("LAPSE, NO FIX NAMED: your last message to the GM admits this and says nothing that mends it:\n  {sentence}\nTell him now, in a line or two: the fix in hand, the task that holds it, or why nothing is owed.\nNo task yet: `make task-add F=<feature> KIND=<kind>/tooling PRIORITY=no TITLE=\"<what mends it>\"`.\nA small model read the message. If it is wrong, do nothing and say nothing of this to him."))
        }
        Err(why) => {
            fire("failed-open", why);
            None
        }
    }
}

#[cfg(test)]
mod tests;
