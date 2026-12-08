//! A BUILDER'S LONG MAKE RUNS IN THE FOREGROUND (468 T263): a builder's Bash call with `run_in_background` that runs `make
//! crate-checks`, `lint-fix`, `builder-checks` or `rust-test` is REWRITTEN to the same call in the foreground, its `timeout` the
//! harness's longest (600000 ms), and the builder told so in a notice naming the wait for a run the harness moves to the background.
//!
//! WHY: Claude Code's harness kills a `run_in_background` Bash call at 10 minutes in a headless run, and the run is lost: lane-224's
//! fix-up r273 started a `make crate-checks` in the background at 05:16:18Z, killed at 05:26:18.9Z with its tests green and shared's
//! cover build under way, and ran it again whole (05:28:09-05:36:13Z) - 9.9 min lost with 1.7 min idle; 2 such kills, both `make
//! crate-checks`, in 79 headless builder transcripts since 2026-12-04, while a foreground call the harness moved to the background
//! ran on to its end (r273's 15.9 and 14.1 min runs; `docs/records/measurements/2026-12-06/468-t252-partial-rerun/results.md`). common.md's
//! FOREGROUND rule (464 T68) said so in words alone.
//!
//! WHY A REWRITE, NOT A REFUSAL (`docs/guidance/process/guards/CLAUDE.md`, "a guard that can produce the compliant command should produce it"): the compliant
//! call is this one with two fields changed, rebuilt exactly, so a refusal would cost the builder a turn for nothing. Every builder
//! is held, at every review tier: a moved foreground call gives the builder its turn back at 180 s, so a plan section can still be
//! written beside it, and a headless builder's background run dies at 10 minutes at any tier. A call the confinement refuses is
//! refused first (its write is the decision); a call it lets through is rewritten. A mention (`echo make crate-checks`) runs no
//! target (`shared::make::invoked`).
// GUARD_EDIT_OK: 468 T263 - a builder's long make runs in the foreground

use serde_json::Value;

use crate::protocol::Answer;
use crate::shared::make::invoked;
use crate::shared::state::field;

/// The make targets a builder runs that can pass 10 minutes.
pub(crate) const LONG: [&str; 4] = ["crate-checks", "lint-fix", "builder-checks", "rust-test"];

/// The harness's longest Bash timeout, in ms: the call's own wait before the harness moves it to the background.
pub(crate) const TIMEOUT_MS: u64 = 600_000;

/// The long target a backgrounded Bash call `input` (the tool input) runs, if any.
pub(crate) fn long(input: &Value) -> Option<String> {
    if input.get("run_in_background") != Some(&Value::Bool(true)) {
        return None;
    }
    invoked(field(input, "command"))
        .into_iter()
        .find(|t| LONG.contains(&t.as_str()))
}

/// The call `input` in the foreground, and what the builder is told of `target`.
pub(crate) fn rewrite(input: &Value, target: &str) -> Vec<Answer> {
    let mut ti = input.clone();
    ti["run_in_background"] = Value::Bool(false);
    ti["timeout"] = Value::from(TIMEOUT_MS);
    vec![
        Answer::Rewrite(ti),
        Answer::Notice(format!(
            "builder-confine: `make {target}` runs in the foreground (run_in_background dropped, timeout {TIMEOUT_MS} ms): a headless \
             run's background call is killed at 10 min and its run lost. A call the harness moves to the background runs on to its \
             end: wait in `timeout 170 tail --pid=<pid> -f /dev/null` calls (the pid: `fuser <its output file>`), repeated until it \
             ends, not ending your turn."
        )),
    ]
}
