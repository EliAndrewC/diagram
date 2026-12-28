// A message to the GM that admits a lapse of the session's own, or names a fault of a tool or a process, and says nothing that mends it
// is held: the GM should not have to ask what is being done about it. No list of words finds an admitted fault, so models read the message.
//
// It is asked from the Stop's background check (`l7r-guard --idle-check`), never at the Stop itself: a read takes some seconds, the
// Stop's guards together have one (`timing::STOP_BUDGET_SECS`), and the message is before the GM by then either way.
//
// The readings must agree. The first lists each problem the message states with the words that answer it. Of each that has none, the same
// small model is asked twice more whether that sentence stands and whose fault it is, and must say each time that it stands and that the
// fault is the session's own. Of each such sentence that does not hold, a large model is asked twice whether it names a fault of a tool
// or a process that nothing in the message answers: the small one held those wrongly. The first lists three problems
// at most, so where it lists three it is asked again for them all, and the sentences that adds go to the large model alone, since the small
// one's holds on them were mostly wrong. The prompts, `lapse/first.txt`,
// `lapse/second.txt` and `lapse/tooling.txt`, and the model each is given to (the default of its setting) are the measured ones, so a change to any is measured again
// the same way (`docs/process/GM_ESCALATIONS_FILTERED/measurements/results/`, 2026-12-24T20-55-00Z, 2026-12-25T10-30-00Z and
// 2026-12-25T18-00-00Z).

use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::{backward, complaint, message_key, miss, top_of};
use l7r_base::state::field;
use l7r_lane_facts::knobs::{clone_of, value};
use l7r_os::log;
use l7r_os::session::Session;
use l7r_os::tool;

const FIRST: &str = include_str!("lapse/first.txt");
const SECOND: &str = include_str!("lapse/second.txt");
const TOOLING: &str = include_str!("lapse/tooling.txt");

// The most problems the first prompt lets a read list.
// PROCESS: GM_ESCALATIONS_FILTERED.lapse_mended
const LISTED: usize = 3;

// The two sizes of reader, which a [`Reader`] is asked for; [`model_of`] says which model each is.
const SMALL: &str = "small";
pub(super) const LARGE: &str = "large";

// The rule a hold is logged under: a lapse of the session's own, or a tool's or a process's fault.
const LAPSE: &str = "lapse-unmended";
const FAULT: &str = "fault-unmended";
// The rule of a correction of the GM's that no question is named for.
const UNNAMED: &str = "question-unnamed";
// The rule of a complaint of the GM's.
const COMPLAINT: &str = "complaint-open";

// The longest a read is waited for, about four times the longest of the trial's.
// PROCESS: GUESS
const LIMIT: Duration = Duration::from_secs(60);
// How much of the GM's words (their end) and of the message (its start) a read is given, in characters.
// PROCESS: GUESS
const GM_CHARS: usize = 3_000;
// PROCESS: GUESS
const MESSAGE_CHARS: usize = 30_000;

// The model that reads at `size`, by the settings `lapse-small-model` and `lapse-large-model` of the clone holding `tree`; the
// measured model where the record does not read.
fn model_of(tree: &Path, size: &str) -> String {
    let (knob, measured) = if size == SMALL {
        ("lapse-small-model", "haiku")
    } else {
        ("lapse-large-model", "opus")
    };
    let common = l7r_text::layout::common_dir(tree);
    let set = common.and_then(|c| value(&clone_of(&c), knob).ok());
    set.unwrap_or_else(|| measured.to_owned())
}

// A model's answer, by its size, to a system prompt and a prompt; None where the read failed.
pub(super) type Reader<'a> = &'a dyn Fn(&str, &str, &str) -> Option<Value>;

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
pub(super) fn human(rec: &Value) -> Option<String> {
    let (from, words) = if field(rec, "type") == "user" {
        (rec, rec.pointer("/message/content")?)
    } else {
        let queued = rec.get("attachment")?;
        (queued, queued.get("prompt")?)
    };
    let kind = from.pointer("/origin/kind").and_then(Value::as_str);
    (kind == Some("human")).then(|| text_of(words))
}

// What the GM wrote in the turn that `said` ends, oldest first, each message with its time, and the message he was answering; None where he
// wrote nothing in it. The turn is read back from the
// transcript's end to the final message before `said`, so a message written again after a refused Stop is not read a second time.
fn asked_by_gm(transcript: &str, said: &str) -> Option<(Vec<(String, String)>, String)> {
    let (mut words, mut before) = (Vec::new(), String::new());
    let _ = backward(transcript, &mut |rec| {
        let own = human(rec).filter(|w| !w.trim().is_empty());
        words.extend(own.map(|w| (complaint::moment::utc(rec), w)));
        let stop = rec.pointer("/message/stop_reason").and_then(Value::as_str);
        let text = rec
            .pointer("/message/content")
            .map(text_of)
            .unwrap_or_default();
        let ended =
            stop == Some("end_turn") && !text.trim().is_empty() && !said.contains(text.trim());
        if ended {
            before = text;
        }
        ended
    });
    words.reverse();
    (!words.is_empty()).then_some((words, before))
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

// One read by `model`, with no tool, setting, hook or server of the account's.
// Its unchanging text is the whole system prompt and nothing of the account's is loaded, so the lane's flags would drop nothing more:
// with `--disable-slash-commands` a read wrote the same tokens (S1635).
fn claude(model: &str, system: &str, prompt: &str) -> Option<Value> {
    let args = [
        "-p",
        prompt,
        "--model",
        model,
        "--effort",
        // no setting: the effort is the measured one of every reading here, with its prompts, and no one moves it alone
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

// The problems of a first read that nothing in the message answers, in its order, each once.
fn unanswered(read: &Value) -> Vec<String> {
    let mut bare: Vec<String> = Vec::new();
    let problems = read.get("problems").and_then(Value::as_array);
    for p in problems.into_iter().flatten() {
        let answer = field(p, "answer").trim().trim_end_matches('.');
        let sentence = field(p, "sentence").trim();
        let open = answer.is_empty() || answer.eq_ignore_ascii_case("none");
        if open && !sentence.is_empty() && !bare.iter().any(|b| b == sentence) {
            bare.push(sentence.to_owned());
        }
    }
    bare
}

pub(super) const FAILED: &str = "a read failed or gave no JSON";

fn holds(said: &Value) -> bool {
    field(said, "verdict") == "HOLD"
}

fn holds_own(said: &Value) -> bool {
    holds(said) && field(said, "whose") == "session"
}

// Whether two reads both hold, the second asked only where the first does; an Err where one failed.
fn twice(ask: &dyn Fn() -> Option<Value>, held: fn(&Value) -> bool) -> Result<bool, &'static str> {
    Ok(held(&ask().ok_or(FAILED)?) && held(&ask().ok_or(FAILED)?))
}

// The first read's prompt asking for every problem, not the three worst.
fn every() -> String {
    FIRST.replace(
        "at most the three worst problems,",
        "every problem in the order they stand,",
    )
}

// Puts in `held` each sentence to hold `message` for, with the rule that holds it; an Err where a read failed, what was held kept.
fn judge(
    gm: &str,
    message: &str,
    read: Reader,
    held: &mut Vec<(&'static str, String)>,
) -> Result<(), &'static str> {
    let skip = gm.chars().count().saturating_sub(GM_CHARS);
    let gm: String = gm.chars().skip(skip).collect();
    let given = format!("THE GM WROTE:\n{gm}\n\nTHE MESSAGE:\n{message}");
    let about = |s: &str| format!("{given}\n\nTHE SENTENCE:\n{s}");
    let first = read(SMALL, FIRST, &given).ok_or(FAILED)?;
    let mut bare = unanswered(&first);
    // before the longer list adds to `bare`: the small model's holds on what that adds were mostly wrong
    for s in &bare {
        if twice(&|| read(SMALL, SECOND, &about(s)), holds_own)? {
            held.push((LAPSE, s.clone()));
        }
    }
    // a list as long as the first read may make it can have left a tool's fault out
    let listed = first.get("problems").and_then(Value::as_array);
    if listed.is_some_and(|l| l.len() >= LISTED) {
        for s in unanswered(&read(SMALL, &every(), &given).ok_or(FAILED)?) {
            if !bare.contains(&s) {
                bare.push(s);
            }
        }
    }
    for s in bare {
        let named = held.iter().any(|(_, h)| *h == s);
        if !named && twice(&|| read(LARGE, TOOLING, &about(&s)), holds)? {
            held.push((FAULT, s));
        }
    }
    Ok(())
}

// Whether the session's message `key` is taken to be read now, once each: the last is kept in `<git common dir>/lapse-read/<session>`.
// Where it cannot be kept the message is not read, since it could then be held at every Stop.
fn taken(clone: &Path, session: &str, key: &str) -> bool {
    let Some(common) = l7r_text::layout::common_dir(clone) else {
        return false;
    };
    let dir = common.join("lapse-read");
    let file = dir.join(session);
    if std::fs::read_to_string(&file).is_ok_and(|k| k == key) {
        return false;
    }
    let _ = std::fs::create_dir_all(&dir);
    l7r_os::file_swap::put(&file, key.as_bytes()).is_ok()
}

// The block for the Stop `input`, or None. Its caller, the idle check, has passed over a sub-agent's Stop and a headless session's.
// PROCESS: GM_ESCALATIONS_FILTERED.lapse_mended
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn unmended(input: &Value) -> Option<String> {
    let id = field(input, "session_id");
    let said = field(input, "last_assistant_message");
    let message = shown(said);
    if id.is_empty() || message.is_empty() {
        return None;
    }
    let (wrote, before) = asked_by_gm(field(input, "transcript_path"), said)?;
    let texts: Vec<&str> = wrote.iter().map(|(_, w)| w.as_str()).collect();
    let gm = texts.join("\n");
    let clone = top_of(Path::new(field(input, "cwd")))?;
    if !taken(&clone, id, &message_key(input)) {
        return None;
    }
    let session = Session::from_input(input);
    let fire = |event, detail, rule| {
        log::fire("escalation", event, detail, rule, input, &session);
    };
    let read =
        |size: &str, system: &str, prompt: &str| claude(&model_of(&clone, size), system, prompt);
    let mut held = Vec::new();
    if let Err(why) = judge(&gm, &message, &read, &mut held) {
        fire("failed-open", why, LAPSE);
    }
    for (rule, _) in &held {
        fire("blocked", "stop", rule);
    }
    let mut told = Vec::new();
    if !held.is_empty() {
        let named: Vec<&str> = held.iter().map(|(_, s)| s.as_str()).collect();
        let named = named.join("\n  ");
        told.push(format!("NO FIX NAMED: your last message to the GM states this and says nothing that mends it:\n  {named}\nTell him now, in a line or two for each: the fix in hand, the task that holds it, or why nothing is owed.\nNo task yet: `make task-add F=<feature> KIND=<kind>/tooling PRIORITY=no TITLE=\"<what mends it>\"`.\nModels read the message. If they are wrong, do nothing and say nothing of this to him."));
    }
    // the GM's own words, read beside the session's: a row in a record, or in two, and no wake
    if let Err(why) = miss::heard(&clone, &gm, &before, &read) {
        fire("failed-open", why, UNNAMED);
    }
    if let Err(why) = complaint::heard::heard(&clone, &wrote, &before, &read) {
        fire("failed-open", why, COMPLAINT);
    }
    (!told.is_empty()).then(|| told.join("\n\n"))
}

#[cfg(test)]
mod tests;
