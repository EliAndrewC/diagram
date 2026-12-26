// A HUNT OR A MEND IS HANDED OVER. The coordinating session that looks for a fault's cause or mends it itself, command after command, is
// closed to the GM meanwhile, and each command that ends in the background wakes it again. So past `coordinator-by-hand` commands of its own
// in a row the next is refused, and the refusal prints the one command that hands the whole of it to a builder ([`HAND_OVER`]).
//
// A ROW is counted backward in the transcript from the asked call. A COMMAND OF ITS OWN is a message that calls a tool of [`OWN`] or runs a
// Bash command with no `make` target in it: a message's parallel calls are one, so that batching them never costs. The row goes on over the
// end of a background command, which wakes the session into the same work, and over a Stop that a hook held. It ends at a message from the
// GM or another session, any other wake (the watchdog, an agent's end, a timer), a compaction, a hand-over (an agent, a message to one, a
// target of [`HANDED`]), or [`TOKEN`] with its reason, after which as many again pass.
//
// A `make` target, an agent and a message to one are never refused: they are how the work is handed over, and the lane is run by them.
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over

use std::path::Path;

use serde_json::Value;

use super::{mid_turn_gm, stop_feedback, text};
use crate::guards::escalation_hooks::backward;
use crate::guards::escalation_hooks::promise::boundary;
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::make::invoked;
use l7r_base::state::field;
use l7r_lane_facts::hand_over::HAND_OVER;
use l7r_lane_facts::knobs;

// The setting, and its value where the record does not read.
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over
pub(super) const KNOB: &str = "coordinator-by-hand";
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over
const UNREAD: usize = 8;

// The escape, whose reason opens as many commands again.
pub(super) const TOKEN: &str = "BY_HAND_OK";

// The tools beside Bash that look or write by hand.
const OWN: [&str; 6] = ["Read", "Grep", "Glob", "Edit", "Write", "NotebookEdit"];

// The tools and the make targets that hand work to another.
const AGENTS: [&str; 4] = ["Agent", "Task", "Workflow", "SendMessage"];
const HANDED: [&str; 3] = ["task-add", "quick", "builder-brief"];

// What one call is to the row.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Call {
    // A command of the session's own.
    Own,
    // The row's end: work handed over, or an escape with its reason.
    Ends,
    // Neither: a make target, or a tool that does no such work.
    Beside,
}

fn call(tool: &str, input: &Value) -> Call {
    if AGENTS.contains(&tool) {
        return Call::Ends;
    }
    if tool != "Bash" {
        return if OWN.contains(&tool) {
            Call::Own
        } else {
            Call::Beside
        };
    }
    let cmd = field(input, "command");
    if matches!(escape_or_refuse(cmd, TOKEN), Escape::Escaped(_)) {
        return Call::Ends;
    }
    let targets = invoked(cmd);
    if targets.iter().any(|t| HANDED.contains(&t.as_str())) {
        Call::Ends
    } else if targets.is_empty() {
        Call::Own
    } else {
        Call::Beside
    }
}

// Whether `rec` wakes the session into other work, which ends a row: any wake but the end of a background command and a held Stop.
fn other_work(rec: &Value) -> bool {
    // a timer's prompt and another session's message are `isMeta`, which `boundary` passes over
    let peer = rec.pointer("/origin/kind").and_then(Value::as_str) == Some("peer");
    if mid_turn_gm(rec) || peer || !field(rec, "scheduledTaskId").is_empty() {
        return true;
    }
    if !boundary(rec) || stop_feedback(rec) {
        return false;
    }
    let said = text(rec);
    let id = said
        .split_once("<task-id>")
        .and_then(|(_, rest)| rest.split_once('<'))
        .map_or("", |(id, _)| id);
    let agent = id.len() == 17 && id.starts_with('a');
    let hook = said.contains("<summary>Stop hook feedback</summary>");
    !said.starts_with("<task-notification>") || agent || hook
}

// The session's own commands in a row before the call `asked`, read back no further than `bar` of them.
fn row(path: &str, asked: &str, bar: usize) -> usize {
    let (mut n, mut last) = (0, String::new());
    let _ = backward(path, &mut |rec| {
        if other_work(rec) {
            return true;
        }
        if field(rec, "type") != "assistant" {
            return false;
        }
        let id = rec.pointer("/message/id").and_then(Value::as_str);
        let blocks = rec.pointer("/message/content").and_then(Value::as_array);
        for b in blocks.into_iter().flatten().rev() {
            if field(b, "type") != "tool_use" {
                continue;
            }
            // the asked call and those sent beside it are the one being judged
            if !asked.is_empty() && field(b, "id") == asked {
                (n, last) = (0, id.unwrap_or_default().to_owned());
                continue;
            }
            match call(field(b, "name"), &b["input"]) {
                Call::Ends => return true,
                Call::Own if id != Some(last.as_str()) => {
                    id.unwrap_or_default().clone_into(&mut last);
                    n += 1;
                }
                _ => {}
            }
        }
        n >= bar
    });
    n
}

// What a call past the setting is answered: the refusal and how many stand in the row, or the escape's reason, for the log.
pub(super) enum Said {
    Refused(String, usize),
    Escaped(String),
}

pub(super) fn judged(common: &Path, input: &Value) -> Option<Said> {
    let args = &input["tool_input"];
    let tool = field(input, "tool_name");
    if tool == "Bash" {
        match escape_or_refuse(field(args, "command"), TOKEN) {
            Escape::Escaped(why) => return Some(Said::Escaped(why)),
            Escape::Refused(said) => return Some(Said::Refused(said, 0)),
            Escape::None => {}
        }
    }
    if call(tool, args) != Call::Own {
        return None;
    }
    let bar = knobs::count(common, KNOB, UNREAD);
    if bar == 0 {
        return None;
    }
    let n = row(
        field(input, "transcript_path"),
        field(input, "tool_use_id"),
        bar,
    );
    (n >= bar).then(|| Said::Refused(refusal(bar), n))
}

pub(crate) fn refusal(bar: usize) -> String {
    format!(
        "BLOCKED (by-hand): {bar} commands of your own in a row. Finding a cause or mending it is a builder's work; \
yours is the GM and the lane. Hand it over whole:\n\n    {HAND_OVER}\n\nBLOCKING=1 where it stops the lane. Agents and make targets still pass. Work only you can do: \
{TOKEN}=\"<why, two words and eight characters or more>\" in a Bash command opens {bar} more.\n"
    )
}

#[cfg(test)]
mod tests;
