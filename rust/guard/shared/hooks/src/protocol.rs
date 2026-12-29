// Claude Code's hook protocol as the repository's guards speak it: the event is read once, each guard answers it, and the answers
// are merged into one reply that says every refusal together, applies the rewrites in order and joins the notices.

use std::path::Path;

use serde_json::{json, Value};

use karo_os::session::Session;

// A hook event: its name (`PreToolUse`, `Stop`, ...) and the input Claude Code handed it, rewritten in place as guards rewrite it.
pub struct Event {
    pub name: String,
    pub input: Value,
}

impl Event {
    // The tool the event is about, or "" for an event without one.
    #[must_use]
    pub fn tool(&self) -> &str {
        self.input
            .get("tool_name")
            .and_then(Value::as_str)
            .unwrap_or("")
    }
}

// One guard's answer.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    // The call is refused: exit 2, the reason on stderr.
    Refuse(String),
    // The tool's input is replaced (`updatedInput`): the guards after this one see it.
    Rewrite(Value),
    // A line added to the session's context (`additionalContext`).
    Notice(String),
    // A `Stop` or `SubagentStop` held: `decision: "block"` with the reason.
    StopBlock(String),
    // Plain text, printed as it is where it is the whole reply: the answer of a hand-run mode (`gate-hooks status`), or a guard's
    // line at a prompt or a Stop.
    Print(String),
    // A line shown to the GM on the screen (`systemMessage`), and not to the model. A refusal or a held Stop goes without it.
    Show(String),
    // A write kept until the call has passed every guard: applied once the merge finds no refusal and no stop-block, so that a
    // count a guard keeps is never spent on a call another guard refused.
    OnPass(OnPass),
}

// A guard's deferred write: the function and the facts it writes, held as data so that the answer can still be compared.
#[derive(Debug, Clone, PartialEq)]
pub struct OnPass {
    pub apply: fn(&Value),
    pub with: Value,
}

// The notice `line`, said once in the session's said-once record `file` (`karo_base::once`) under `key` while `text` is unchanged: none
// where it was said, else the notice and the record of it. The record is written only where the call passes, since a refusal by any
// guard drops the notice: recorded at the decision, it would never be said.
#[must_use]
pub fn notice_once(file: Option<&Path>, key: &str, text: &str, line: String) -> Vec<Answer> {
    let Some(file) = file else {
        return vec![Answer::Notice(line)];
    };
    if karo_base::once::since(file, key, text).is_some() {
        return Vec::new();
    }
    let noted = |with: &Value| {
        let of = |k: &str| with[k].as_str().unwrap_or_default();
        karo_base::once::note(Path::new(of("file")), of("key"), of("text"), 0);
    };
    vec![
        Answer::Notice(line),
        Answer::OnPass(OnPass {
            apply: noted,
            with: json!({"file": file, "key": key, "text": text}),
        }),
    ]
}

// A guard: its name as the guard log names it, the events it decides, the tools it takes (a settings matcher: `*`, or names joined
// by `|`), and its decider - a function of the event returning its answers, none for an allow.
pub struct Guard {
    pub name: &'static str,
    pub events: &'static [&'static str],
    pub matcher: &'static str,
    pub decide: fn(&Event, &Session) -> Vec<Answer>,
}

impl Guard {
    // Does this guard decide `event`?
    #[must_use]
    pub fn takes(&self, event: &Event) -> bool {
        // an event that carries no tool (Stop, UserPromptSubmit) is matched by its name alone, as Claude Code matches it
        self.events.contains(&event.name.as_str())
            && (event.tool().is_empty()
                || self.matcher == "*"
                || self.matcher.split('|').any(|m| m == event.tool()))
    }
}

// The reply to Claude Code: what goes to stdout and stderr, and the exit code.
#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

// Runs `guards`, in their order, on `event` and merges their answers. A refusal wins, and every refusal is reported. A rewrite
// replaces the tool's input before the next guard decides. Notices are joined. The reasons of stop-blocks are joined, and win
// over a printed text, which they carry. A printed text beside a notice or a rewrite is said with them, first among the notices.
// A write kept for the call's passing is applied only where nothing refused or held the call.
pub fn run(event: &mut Event, guards: &[Guard]) -> Reply {
    let (reply, on_pass) = asked(event, guards, "");
    for write in on_pass {
        (write.apply)(&write.with);
    }
    reply
}

// [`run`] with what the guards would write now that the call has passed handed back and not written; nothing of a call they refused or
// held. For a program whose caller has guards of its own still to ask.
pub fn judged(event: &mut Event, guards: &[Guard]) -> (Reply, Vec<OnPass>) {
    // its time is a part of the guard that started it, whose run records the whole
    asked(event, guards, "listed-hooks/")
}

// The key on the input of `karo-guard --only <guard>` for a guard that a listed program holds: which of its guards the program asks.
pub const ONLY: &str = "only_guard";

// The key on the input, `true` for the guards asked after one that refused the call: every guard is still asked, so that all refusals are
// said together, but one that counts the call as it judges it must not count a call that never runs.
pub const REFUSED: &str = "refused_before";

// [`judged`], the rows of its guards' times named with `part_of` before them.
fn asked(event: &mut Event, guards: &[Guard], part_of: &str) -> (Reply, Vec<OnPass>) {
    let (mut refusals, mut notices, mut held, mut printed) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut shown: Vec<String> = Vec::new();
    let mut on_pass: Vec<OnPass> = Vec::new();
    let mut rewritten = false;
    // which guards decide is fixed by the event's name and tool, which no rewrite changes: chosen before any guard runs
    let takers: Vec<&Guard> = guards.iter().filter(|g| g.takes(event)).collect();
    // the session's facts, read once for every guard
    let session = Session::from_input(&event.input);
    // the program asked for one guard of its own keeps what that guard said, under that guard's name
    let corpus =
        karo_text::env::opt("KARO_MESSAGE_CORPUS").filter(|_| event.input.get(ONLY).is_none());
    let timed = timing::timed();
    let mut timings = Vec::new();
    for guard in takers {
        let began = std::time::Instant::now();
        // parts timed outside a run, as by a decision called alone, are thrown away here so that they are not taken for this
        // guard's
        let _ = timing::parts();
        let answers = (guard.decide)(event, &session);
        let parts = timing::parts();
        if timed {
            timings.push((
                format!("{part_of}{}", guard.name),
                began.elapsed().as_secs_f64(),
            ));
            timings.extend(
                parts
                    .into_iter()
                    .map(|(p, took)| (format!("{part_of}{}/{p}", guard.name), took)),
            );
        }
        for answer in answers {
            if let Some(dir) = corpus.as_deref() {
                keep(Path::new(dir), guard.name, &event.name, &answer);
            }
            match answer {
                Answer::Refuse(why) => {
                    refusals.push(why);
                    event.input[REFUSED] = json!(true);
                }
                Answer::Rewrite(input) => {
                    event.input["tool_input"] = input;
                    rewritten = true;
                }
                Answer::Notice(line) => notices.push(line),
                Answer::StopBlock(why) => held.push(why),
                Answer::Print(text) => printed.push(text),
                Answer::Show(line) => shown.push(line),
                Answer::OnPass(write) => on_pass.push(write),
            }
        }
    }
    let timings: Vec<(&str, f64)> = timings
        .iter()
        .map(|(n, took)| (n.as_str(), *took))
        .collect();
    let tool = event.input["tool_name"].as_str().unwrap_or_default();
    timing::record((&event.name, tool), &session, &timings);
    if !refusals.is_empty() {
        let reply = Reply {
            stdout: String::new(),
            stderr: refusals.join("\n\n"),
            code: 2,
        };
        return (reply, Vec::new());
    }
    // A stop-block is answered before the printed text and carries it after its reasons: were the text the reply, the block of
    // another guard at the same Stop would be dropped unsaid.
    if !held.is_empty() {
        held.extend(printed);
        let reply = Reply {
            stdout: json!({"decision": "block", "reason": held.join("\n\n")}).to_string(),
            stderr: String::new(),
            code: 0,
        };
        return (reply, Vec::new());
    }
    // A printed text alone is the reply as it is: the plain text of a hand-run mode, or of a prompt. Beside another guard's
    // notice or rewrite it goes first among the notices, in the one `additionalContext`, since as the reply it would drop them
    // unsaid. So too at a Stop, where the plain text reaches no model and a notice keeps the turn going for the model to read it.
    // A line for the screen makes the reply JSON as well.
    if !printed.is_empty() && notices.is_empty() && !rewritten && shown.is_empty() {
        let reply = Reply {
            stdout: printed.join("\n"),
            stderr: String::new(),
            code: 0,
        };
        return (reply, on_pass);
    }
    printed.append(&mut notices);
    let notices = printed;
    let mut out = serde_json::Map::new();
    if rewritten {
        out.insert("updatedInput".to_owned(), event.input["tool_input"].clone());
    }
    if !notices.is_empty() {
        out.insert(
            "additionalContext".to_owned(),
            Value::String(notices.join("\n\n")),
        );
    }
    if out.is_empty() && shown.is_empty() {
        let reply = Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 0,
        };
        return (reply, on_pass);
    }
    let mut reply = json!({});
    if !shown.is_empty() {
        reply["systemMessage"] = json!(shown.join("\n"));
    }
    if !out.is_empty() {
        out.insert("hookEventName".to_owned(), json!(event.name));
        reply["hookSpecificOutput"] = Value::Object(out);
    }
    let reply = Reply {
        stdout: reply.to_string(),
        stderr: String::new(),
        code: 0,
    };
    (reply, on_pass)
}

// Keeps each message a suite renders, so that it can be held to its budget. With `KARO_MESSAGE_CORPUS` set - by
// `tests/hooks/hookrun.sh` for a suite's run, never by a session - each refusal, block, notice and prompt text is a line of
// `<dir>/messages.jsonl`, which `karo-guard messages check` holds to its budget and its review (`suite_tools::messages`). A
// rewrite is not kept, since it says nothing to the reader. A printed text is kept only at a prompt or a session's start, where
// it is context.
// PROCESS: GUARD_MESSAGE_TERSE.budget_by_kind
fn keep(dir: &Path, guard: &str, event: &str, answer: &Answer) {
    let (kind, text) = match answer {
        Answer::Refuse(t) => ("refuse", t),
        Answer::StopBlock(t) => ("block", t),
        Answer::Notice(t) => ("notice", t),
        Answer::Print(t) if ["UserPromptSubmit", "SessionStart"].contains(&event) => ("notice", t),
        _ => return,
    };
    let line =
        json!({"guard": guard, "event": event, "kind": kind, "text": text}).to_string() + "\n";
    let _ = std::fs::create_dir_all(dir);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("messages.jsonl"))
    {
        // one write a line, so the suite's parallel parts never interleave within one
        let _ = std::io::Write::write_all(&mut f, line.as_bytes());
    }
}

// Keeps an answer said outside [`run`] as [`keep`] keeps a hook's. The background idle check of the Stop (`karo-guard
// --idle-check`) speaks the block of set-down-hooks with no hook run, so without this its messages could be neither judged nor
// pruned in `.tooling/logs/guard-messages.tsv`.
pub fn keep_said(guard: &str, event: &str, answer: &Answer) {
    if let Some(dir) = karo_text::env::opt("KARO_MESSAGE_CORPUS") {
        keep(Path::new(&dir), guard, event, answer);
    }
}

pub mod timing;

#[cfg(test)]
mod tests;
