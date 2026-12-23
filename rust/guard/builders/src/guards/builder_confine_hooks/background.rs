// A BUILDER'S LONG MAKE RUNS IN THE FOREGROUND (468 T263): a builder's Bash call with `run_in_background` that runs `make
// crate-checks`, `lint-fix`, `builder-checks`, `rust-test` or `builder-done` is REWRITTEN to the same call in the foreground, its `timeout` the
// harness's longest (600000 ms), and the builder told so in a notice naming the wait for a run the harness moves to the background.
//
// WHY: Claude Code's harness kills a `run_in_background` Bash call at 10 minutes in a headless run, and the run is lost: lane-224's
// fix-up r273 started a `make crate-checks` in the background at 05:16:18Z, killed at 05:26:18.9Z with its tests green and shared's
// cover build under way, and ran it again whole (05:28:09-05:36:13Z) - 9.9 min lost with 1.7 min idle; 2 such kills, both `make
// crate-checks`, in 79 headless builder transcripts since 2026-12-04 (`docs/records/measurements/2026-12-06/468-t252-partial-rerun/results.md`).
// common.md's FOREGROUND rule (464 T68) said so in words alone.
//
// A FOREGROUND CALL IS STOPPED TOO, 10 MINUTES AFTER ITS MOVE (489 T68, T97; the harness's own words at a move, 2026-12-18: "If it is
// still running after 10m in the background, it will be stopped"), where this file said it ran on to its end. So a check of
// `last_run_hooks`' [`SLOW`] runs in a session of its own and the same command again follows it (`scripts/gates/last-run.sh`); the
// foreground keeps its worth, the builder's turn held while it waits. `lint-fix`, which writes, runs inside its call and is lost.
//
// WHY A REWRITE, NOT A REFUSAL (`docs/process/guards/CLAUDE.md`, "a guard that can produce the compliant command should produce it"): the compliant
// call is this one with two fields changed, rebuilt exactly, so a refusal would cost the builder a turn for nothing. Every builder
// is held, at every review tier: a moved foreground call gives the builder its turn back at 180 s, so a plan section can still be
// written beside it, and a headless builder's background run dies at 10 minutes at any tier. A call the confinement refuses is
// refused first (its write is the decision); a call it lets through is rewritten. A mention (`echo make crate-checks`) runs no
// target (`l7r_base::make::invoked`).
// GUARD_EDIT_OK: 468 T263 - a builder's long make runs in the foreground
// GUARD_EDIT_OK: 489 T68 - the notice corrected, no decision changed
// GUARD_EDIT_OK: 497 T14 - the hand-in joins them: it outlives its call too, so it is waited on the same way
// GUARD_EDIT_OK: 494 T95 - a kept check's one wait named (common.md's FOREGROUND): `timeout 170 make ...` again and again, never moved

use serde_json::Value;

use crate::guards::last_run_hooks::SLOW;
use l7r_base::make::invoked;
use l7r_base::state::field;
use l7r_hooks::protocol::Answer;

// The make targets a builder runs that can pass 10 minutes.
pub(crate) const LONG: [&str; 5] = [
    "crate-checks",
    "lint-fix",
    "builder-checks",
    "rust-test",
    "builder-done",
];

// The harness's longest Bash timeout, in ms: the call's own wait before the harness moves it to the background.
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

// The call `input` in the foreground, and what the builder is told of `target`.
pub(crate) fn rewrite(input: &Value, target: &str) -> Vec<Answer> {
    let mut ti = input.clone();
    ti["run_in_background"] = Value::Bool(false);
    ti["timeout"] = Value::from(TIMEOUT_MS);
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
            "builder-confine: `make {target}` runs in the foreground (run_in_background dropped, timeout {TIMEOUT_MS} ms). {wait}"
        )),
    ]
}
