// `foreground-hooks`: the coordinating session's long Bash calls leave its turn. While a foreground call runs, the GM's questions wait
// behind it, for as long as the `timeout` the session chose call by call. Two rewrites, neither a refusal (the compliant call is this
// one with a field changed):
//
// - A call that runs a target of [`SLOW`] starts with `run_in_background`, its `timeout` dropped: in the background a `timeout` is how
//   long the call may live, so a kept one would stop the run it was meant to wait for.
// - Any other foreground call has its `timeout` lowered to the cap, the knob `coordinator-foreground-s` (`l7r_lane_facts::knobs`), an unset
//   one (the harness's own 120 s) with it. Past its timeout Claude Code moves a call to the background, still running, and wakes the
//   session at its end; it does not kill it. A `timeout` at or under the cap stands.
//
// Before either, a filing, a hand-in or a landing is run as a quiet job, sent in the background or not (`filing.rs`): its good end asks
// nothing of the session and would wake it. `WAKE_OK="<why>"` in the command keeps it as it was sent, for one whose result is needed next.
//
// The counts behind it: `docs/process/audits/coordinator-foreground-cap.md`.
//
// WHO: the coordinating session alone (`coordinator_hooks::coordinating`). A builder, whose checks are held in its foreground
// (`builder_confine_hooks/background.rs`), any subagent, a session the lane's runner started and a clone with no pool pass.
//
// It comes last in the guards' order, so that every other guard reads the command and not the job it becomes; `no-poll-hooks`' own
// backgrounding of `make wait-for` reaches it as a background call and passes. No other escape: nothing is refused, and `make tiers SET=coordinator-foreground-s=0` lifts the cap.

use std::path::Path;

use serde_json::Value;

use crate::guards::coordinator_hooks::{common_of, coordinating};
use l7r_base::state::field;
use l7r_hooks::protocol::{notice_once, Answer, Event, Guard};
use l7r_lane_facts::{knobs::foreground_s, knobs::COORDINATOR_FOREGROUND_S};
use l7r_os::log;
use l7r_os::session::Session;

mod filing;

// The guard.
pub const GUARD: Guard = Guard {
    name: "foreground-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn
// The make targets known to be slow: most calls of the first three run past 15 s.
pub(crate) const SLOW: [&str; 5] = ["file-staged", "task-add", "prioritize", "owe", "wait-for"];

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let root = l7r_text::env::opt("COORDINATOR_ROOT").map(std::path::PathBuf::from);
    judge(event, session, root.as_deref().or(session.clone_dir()))
}

// The part of `cmd` a record holds.
fn shown(cmd: &str) -> String {
    cmd.chars().take(200).collect()
}

// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn
pub(crate) fn judge(event: &Event, session: &Session, clone: Option<&Path>) -> Vec<Answer> {
    let Some(input) = event.input.get("tool_input") else {
        return Vec::new();
    };
    let Some(clone) = clone.filter(|c| coordinating(&event.input, c)) else {
        return Vec::new();
    };
    let cmd = field(input, "command");
    let fire = |kind: &str, detail: &str, rule: &str| {
        log::fire("foreground", kind, detail, rule, &event.input, session);
    };
    let record = |rule: &str| fire("rewrote", &shown(cmd), rule);
    if let Some(answers) = filing::answer(event, input, clone, &fire) {
        return answers;
    }
    if l7r_base::wait::background(input) {
        return Vec::new();
    }
    let slow = l7r_base::make::invoked(cmd)
        .into_iter()
        .find(|t| SLOW.contains(&t.as_str()));
    if let Some(target) = slow {
        record("slow-target");
        return vec![
            Answer::Rewrite(backgrounded(input)),
            Answer::Notice(format!(
                "foreground: `make {target}` was started in the background. Its completion notice wakes you: go on, and do not run \
                 it again."
            )),
        ];
    }
    let common = common_of(clone);
    let Some((cap, ti)) = foreground_s(&common).and_then(|s| Some((s, capped(input, s)?))) else {
        return Vec::new();
    };
    // a row only for a call that asked for longer itself: nearly every call is capped, about a thousand a day
    if input.get("timeout").is_some() {
        record("cap");
    }
    let mut answers = vec![Answer::Rewrite(ti)];
    let text = notice(cap);
    // said once until the cap changes or a compaction forgets it: the harness says each move itself
    let said = l7r_base::once::file(&common, &event.input);
    answers.extend(notice_once(
        said.as_deref(),
        "foreground",
        &text,
        text.clone(),
    ));
    answers
}

// The call `input` started in the background, with no `timeout` to stop it there.
fn backgrounded(input: &Value) -> Value {
    let mut ti = input.clone();
    ti["run_in_background"] = Value::Bool(true);
    if let Some(fields) = ti.as_object_mut() {
        fields.remove("timeout");
    }
    ti
}

// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn
// The call `input` with its `timeout` at `cap` seconds; None where it already asks for that or less.
fn capped(input: &Value, cap: u64) -> Option<Value> {
    let ms = cap.saturating_mul(1000);
    let asked = input.get("timeout").and_then(Value::as_u64);
    if asked.is_some_and(|t| t <= ms) {
        return None;
    }
    let mut ti = input.clone();
    ti["timeout"] = Value::from(ms);
    Some(ti)
}

// What the session is told of the cap.
fn notice(cap: u64) -> String {
    format!(
        "foreground: your foreground Bash calls are capped at {cap} s (to change: make tiers \
         SET={COORDINATOR_FOREGROUND_S}=<s> REASON=\"<why>\"). One still running then is moved to the background, not killed, and its \
         completion notice wakes you: go on, and do not run it again."
    )
}

#[cfg(test)]
mod tests;
