// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed
//
// A RUNNER-STARTED BUILDER'S WAIT ENDS BEFORE ITS PROMPT CACHE DOES. Such a builder keeps its cache five minutes; a turn that
// starts later writes its whole context again (2.63 M tokens in 14 turns of 7.5 hours, S2770). Two ways led there: one call given up
// to 590 s, and two or three waits sent in one message, which run one after another. So a call that waits on a run is given no
// longer than what its message has left of [`MOST_S`], counted from the message's first call in the builder's own transcript.
//
// A REWRITE AND NOT A REFUSAL: a check of `last_run_hooks`' `SLOW` runs on without its call (`scripts/gates/last-run.sh`), as
// `wait-reply` and `tail --pid` only watch, so a wait cut short loses nothing and the same command again follows it. `lint-fix`
// runs inside its call and is left alone. A refusal would cost the turn this saves.
//
// A RUN OF THE BUILDER'S OWN IS REFUSED INSTEAD, since a cut would lose it: a call that says it waits past the limit, by a shell
// `timeout` over [`MOST_S`], or one whose own `timeout` would end it past the limit in a message that has waited [`BEGUN_S`].

use std::io::{BufRead, BufReader};
use std::path::Path;

use serde_json::Value;

use crate::guards::last_run_hooks::SLOW;
use karo_base::make::invoked;
use karo_base::state::field;
use karo_hooks::protocol::Answer;

// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed
// The longest a message's waits may last, in seconds: a minute under the cache's five.
const MOST_S: f64 = 240.0;
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed
// The least a call is given: enough to start its run, where the message has already spent its time.
const FLOOR_S: f64 = 30.0;
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed
// A message this far on has waited already: a call it holds after that is not the quick one of a batch.
const BEGUN_S: f64 = 60.0;
// PROCESS: NONE (the harness's own default)
// Claude Code's Bash timeout where a call names none, in ms.
const DEFAULT_MS: u64 = 120_000;

// Whether `cmd` waits on a run that goes on without its call.
fn kept(cmd: &str, targets: &[String]) -> bool {
    cmd.contains("tail --pid")
        || targets
            .iter()
            .any(|t| t == "wait-reply" || SLOW.contains(&t.as_str()))
}

// Whether `cmd` holds a shell `timeout` over the limit.
fn says_long(cmd: &str) -> bool {
    let words: Vec<&str> = cmd.split_whitespace().collect();
    words.windows(2).any(|w| {
        w[0].ends_with("timeout") && w[1].parse::<f64>().is_ok_and(|seconds| seconds > MOST_S)
    })
}

// The time of the first tool call of the message holding the call `id`, in the transcript `own`; none where `id` is not in it.
fn message_began(own: &Path, id: &str) -> Option<f64> {
    let file = std::fs::File::open(own).ok()?;
    let mut first: (String, f64) = (String::new(), 0.0);
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        if !line.contains("\"tool_use\"") {
            continue;
        }
        let row: Value = serde_json::from_str(&line).unwrap_or_default();
        let message = row.pointer("/message/id").and_then(Value::as_str);
        let at = karo_os::iso::parse(field(&row, "timestamp"));
        let content = row.pointer("/message/content").and_then(Value::as_array);
        let (Some(message), Some(at), Some(content)) = (message, at, content) else {
            continue;
        };
        if first.0 != message {
            first = (message.to_owned(), at);
        }
        if content.iter().any(|part| field(part, "id") == id) {
            return Some(first.1);
        }
    }
    None
}

// What is done with a call that would end past the limit.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Held {
    // cut to this `timeout` in ms: the run goes on
    Cut(u64),
    // refused: the call may end this many seconds after its message began, and a cut would lose its run
    Refused(u64),
}

// What the call `input`, of id `id`, gets at `now`; none where it ends in time or is `lint-fix`, which is left alone.
pub(crate) fn held(input: &Value, id: &str, own: &Path, now: f64) -> Option<Held> {
    let cmd = field(input, "command");
    let targets = invoked(cmd);
    if targets.iter().any(|t| t == "lint-fix") {
        return None;
    }
    let named = input.get("timeout").and_then(Value::as_u64);
    let run = kept(cmd, &targets);
    // an ordinary call, which neither waits nor names a time, is never held: no transcript is read for it
    if !run && named.is_none() && !says_long(cmd) {
        return None;
    }
    let spent = message_began(own, id).map_or(0.0, |at| (now - at).max(0.0));
    // whole seconds, so the figure is one a reader can check
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (limit, spent_s) = ((MOST_S - spent).max(FLOOR_S) as u64 * 1000, spent as u64);
    let given = named.unwrap_or(DEFAULT_MS);
    if given <= limit {
        return None;
    }
    if run {
        return Some(Held::Cut(limit));
    }
    (says_long(cmd) || (named.is_some() && spent >= BEGUN_S))
        .then_some(Held::Refused(spent_s + given / 1000))
}

// The call `input` cut to `ms`, and what the builder is told.
pub(crate) fn rewrite(input: &Value, ms: u64) -> Vec<Answer> {
    let mut ti = input.clone();
    ti["timeout"] = Value::from(ms);
    vec![Answer::Rewrite(ti), Answer::Notice(notice(ms))]
}

// What a builder is told of a wait cut to `ms`.
fn notice(ms: u64) -> String {
    format!(
        "builder-confine: this wait is cut to {} s. A check or hand-in goes on: if it has not ended, send the same command again, alone in its message.",
        ms / 1000
    )
}

// The refusal of a call that may end `ends` seconds after its message began.
pub(crate) fn refusal(ends: u64) -> String {
    format!(
        "BLOCKED (builder-confine): this call may end {ends} s after its message began; 240 s at most (AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed). Send it alone with a timeout under that, or with run_in_background: true and wait `timeout 170 tail --pid=<pid> -f /dev/null` (the pid: `fuser <its output file>`). Must block longer: BUILDER_CONFINE_OK=\"<reason: 2+ words, 8+ characters>\" in the command."
    )
}
