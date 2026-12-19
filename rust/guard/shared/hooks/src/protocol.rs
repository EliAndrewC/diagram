// Claude Code's hook protocol as the repository's guards speak it (`specs/449-rust-codebase/contracts/guard-protocol.md`, research
// R3): the event read once, each guard's answers, and their merge into one reply - every refusal together, the rewrites in order,
// the notices joined.

use std::path::Path;

use serde_json::{json, Value};

use l7r_base::session::Session;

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

// One guard's answer (data-model.md, "The answer").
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
    // Plain text for a person, printed as it is: a hand-run mode's answer (`gate-hooks status`), never a hook event's.
    Print(String),
    // A write kept for the call's passing every guard (477 T566): applied once the merge finds no refusal and no stop-block, so
    // a count a guard keeps is never spent on a call another guard refused.
    OnPass(OnPass),
}

// A guard's deferred write: the function and the facts it writes, held as data so the answer stays comparable (477 T566: a
// spec review's round, counted by `review-round-hooks`, was spent on a dispatch `agent-prefix-hooks` refused, 2026-12-15).
#[derive(Debug, Clone, PartialEq)]
pub struct OnPass {
    pub apply: fn(&Value),
    pub with: Value,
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

// Run `guards`, in their order, on `event`, merging their answers by the contract: a refusal wins and every refusal is reported;
// a rewrite replaces the tool's input before the next guard decides; notices are joined; a stop-block's reasons are joined, and
// win over a printed text, which they carry; a printed text beside a notice or a rewrite is said with them, first among the
// notices (461 T152); a write kept for the call's passing is applied only where nothing refused or held it (477 T566).
pub fn run(event: &mut Event, guards: &[Guard]) -> Reply {
    let (mut refusals, mut notices, mut held, mut printed) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut on_pass: Vec<OnPass> = Vec::new(); // GUARD_EDIT_OK: 477 T566 - a guard's write kept for the call's passing
    let mut rewritten = false;
    // which guards decide is fixed by the event's name and tool, which no rewrite changes: chosen before any guard runs
    let takers: Vec<&Guard> = guards.iter().filter(|g| g.takes(event)).collect();
    // the session's facts, read once for every guard (D6)
    let session = Session::from_input(&event.input);
    let corpus = l7r_base::env::opt("L7R_MESSAGE_CORPUS");
    // GUARD_EDIT_OK: 477 T258 - a new operation: each Stop guard's seconds kept as a row, no decision changed
    let timed = timing::timed(); // GUARD_EDIT_OK: 477 T284 - every event's guards timed, a row kept past SLOW_SECS
    let mut timings = Vec::new();
    for guard in takers {
        let began = std::time::Instant::now();
        let _ = timing::parts(); // GUARD_EDIT_OK: 477 T627 - parts timed outside a run (a decision called alone) not taken as this guard's
        let answers = (guard.decide)(event, &session);
        // GUARD_EDIT_OK: 477 T627 - a guard's parts kept as rows of their own after its row, no decision changed
        let parts = timing::parts();
        if timed {
            timings.push((guard.name.to_owned(), began.elapsed().as_secs_f64()));
            timings.extend(
                parts
                    .into_iter()
                    .map(|(p, took)| (format!("{}/{p}", guard.name), took)),
            );
        }
        for answer in answers {
            if let Some(dir) = corpus.as_deref() {
                keep(Path::new(dir), guard.name, &event.name, &answer);
            }
            match answer {
                Answer::Refuse(why) => refusals.push(why),
                Answer::Rewrite(input) => {
                    event.input["tool_input"] = input;
                    rewritten = true;
                }
                Answer::Notice(line) => notices.push(line),
                Answer::StopBlock(why) => held.push(why),
                Answer::Print(text) => printed.push(text),
                Answer::OnPass(write) => on_pass.push(write),
            }
        }
    }
    let timings: Vec<(&str, f64)> = timings
        .iter()
        .map(|(n, took)| (n.as_str(), *took))
        .collect();
    timing::record(&event.name, &session, &timings); // GUARD_EDIT_OK: 477 T258 - the Stop guards' rows written, no decision changed
    if !refusals.is_empty() {
        return Reply {
            stdout: String::new(),
            stderr: refusals.join("\n\n"),
            code: 2,
        };
    }
    // GUARD_EDIT_OK: feature 461 T152 - fixing a lost block: a stop-block is asked before the printed text, which it carries
    // A STOP-BLOCK BEFORE THE PRINTED TEXT (461 T152): a guard that prints at a passing Stop (finished-run's reminder, pool-idle's
    // standing hold) used to return here first, so another guard's block of the same Stop was dropped unsaid; the block now wins
    // and carries the printed lines after its reasons (GUARD_EDIT_OK: 461 T152 - fixing a lost block, the red-first stub taken out)
    if !held.is_empty() {
        held.extend(printed);
        return Reply {
            stdout: json!({"decision": "block", "reason": held.join("\n\n")}).to_string(),
            stderr: String::new(),
            code: 0,
        };
    }
    // GUARD_EDIT_OK: 477 T566 - the writes kept for the call's passing, applied now that no guard refused or held it
    for write in on_pass {
        (write.apply)(&write.with);
    }
    // GUARD_EDIT_OK: feature 461 T152 - fixing a lost notice: a printed text beside a notice or a rewrite is said with them
    // A PRINTED TEXT DROPS NO OTHER ANSWER (461 T152, T158's finding): alone it is the reply as it is, a hand-run mode's and a
    // prompt's plain text; beside another guard's notice or rewrite it used to return here first and drop them unsaid (clone-sync's
    // or escalation's printed prompt line over scratch-sweep's disk note - at every prompt once a standing lane hold prints
    // there), so it now goes first among the notices, in the one `additionalContext`. Not at a Stop, whose `additionalContext`
    // keeps the turn going (461 T143): there the printed text is the reply as before, and no guard answers a Stop with a notice
    let stop = ["Stop", "SubagentStop"].contains(&event.name.as_str());
    if !printed.is_empty() && (stop || (notices.is_empty() && !rewritten)) {
        return Reply {
            stdout: printed.join("\n"),
            stderr: String::new(),
            code: 0,
        };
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
    if out.is_empty() {
        return Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 0,
        };
    }
    out.insert(
        "hookEventName".to_owned(),
        Value::String(event.name.clone()),
    );
    Reply {
        stdout: json!({"hookSpecificOutput": out}).to_string(),
        stderr: String::new(),
        code: 0,
    }
}

// EVERY MESSAGE A SUITE RENDERS IS KEPT FOR ITS BUDGET (451 T170): with `L7R_MESSAGE_CORPUS` set - by `tests/hooks/hookrun.sh`,
// for a suite's run, never by a session - each refusal, block, notice and prompt text is a line of `<dir>/messages.jsonl`, which
// `l7r-guard messages check` holds to its budget and its review (`suite_tools::messages`). A rewrite says nothing to the reader, and
// a hand-run mode's printed answer is no hook's.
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

// 477 T129: an answer said outside [`run`] is kept as [`keep`] keeps a hook's: the Stop's background idle check
// (`l7r-guard --idle-check`, 451 T183) speaks set-down-hooks' block with no hook path, so its suite rendered none of it and its
// rows of `docs/records/guard-messages.tsv` could be neither judged nor pruned.
pub fn keep_said(guard: &str, event: &str, answer: &Answer) {
    if let Some(dir) = l7r_base::env::opt("L7R_MESSAGE_CORPUS") {
        keep(Path::new(&dir), guard, event, answer);
    }
}

pub mod timing; // GUARD_EDIT_OK: 477 T258 - each Stop guard's seconds (a new operation)

#[cfg(test)]
mod tests;
