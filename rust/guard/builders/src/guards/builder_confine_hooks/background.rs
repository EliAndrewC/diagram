// PROCESS: CHECK_OUTLIVES_ITS_CALL.long_make_foreground
//
// A BUILDER'S LONG MAKE RUNS IN THE FOREGROUND: a builder's Bash call with `run_in_background` that runs one of [`LONG`] is REWRITTEN to
// the same call in the foreground, with the longest `timeout` Claude Code allows (a runner-started builder's wait: `wait.rs`'s), and a notice tells the builder how to wait for it.
//
// Claude Code stops a background Bash call at 10 minutes in a headless run, and the run is lost, however near its end. It moves a
// foreground call to the background at 180 s and stops it 10 minutes after the move, so that call is cut off too. A check of
// `last_run_hooks`' [`SLOW`] outlives its call all the same: it runs in a session of its own, and the same command again follows it
// (`scripts/gates/last-run.sh`). `lint-fix`, which writes, runs inside its call and is lost. What the foreground gives every one of them is
// that the builder's turn is held while it waits.
//
// A REWRITE AND NOT A REFUSAL: the compliant call is this one with two fields changed, so a refusal would cost the builder a turn for
// nothing. Every builder is held, at every review tier: a moved call gives the builder its turn back at 180 s, so it can still write a
// plan section beside the run. A call the confinement refuses is refused first, since its write is what matters; one it lets through is
// rewritten. A mention (`echo make crate-checks`) runs no target (`karo_base::make::invoked`).

use serde_json::Value;

use crate::guards::last_run_hooks::SLOW;
use karo_base::make::invoked;
use karo_base::state::field;
use karo_hooks::protocol::Answer;

// The make targets a builder runs that can pass 10 minutes.
pub(crate) const LONG: &[&str] = &[
    "crate-checks",
    "lint-fix",
    "builder-checks",
    "rust-test",
    "builder-done",
];

// Claude Code's longest Bash timeout, in ms.
pub(crate) const TIMEOUT_MS: u64 = 600_000;

// The long target a backgrounded Bash call `input` (the tool input) runs, if any.
pub(crate) fn long(input: &Value) -> Option<String> {
    if input.get("run_in_background") != Some(&Value::Bool(true)) {
        return None;
    }
    invoked(field(input, "command"))
        .into_iter()
        .find(|t| LONG.contains(&t.as_str()))
}

// The call `input` in the foreground with a `timeout` of `ms`, and what the builder is told of `target`.
pub(crate) fn rewrite(input: &Value, target: &str, ms: u64) -> Vec<Answer> {
    let mut ti = input.clone();
    ti["run_in_background"] = Value::Bool(false);
    ti["timeout"] = Value::from(ms);
    let wait = if SLOW.contains(&target) {
        format!("Wait for it with `timeout 170 make {target} <the same arguments>`, repeated until it ends: each call joins the one run and starts no new one.")
    } else {
        "If the harness moves it to the background, wait in `timeout 170 tail --pid=<pid> -f /dev/null` calls (the pid: `fuser <the \
         output file the harness names>`), repeating the call until the run ends, not ending your turn. The harness stops it 10 min \
         after the move: its run is lost, run it again."
            .to_owned()
    };
    vec![
        Answer::Rewrite(ti),
        Answer::Notice(format!(
            "builder-confine: `make {target}` runs in the foreground (run_in_background dropped, timeout {ms} ms). {wait}"
        )),
    ]
}
