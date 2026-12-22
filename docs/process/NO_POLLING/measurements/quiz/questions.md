sources:
- docs/process/NO_POLLING/refs.json
- rust/guard/command_rules/src/guards/no_poll_hooks.rs
- rust/guard/command_rules/src/guards/no_poll_hooks/pace.rs
- rust/guard/command_rules/src/guards/no_poll_hooks/tests.rs
- specs/481-guard-process-idents/archive/tasks-done/005-T08-T08.md
- specs/481-guard-process-idents/archive/tasks-done/006-T09-T09.md
- specs/481-guard-process-idents/archive/tasks-done/003-T06-T06.md
- specs/481-guard-process-idents/archive/tasks-done/012-T15-T15.md
- specs/483-process-ident-format/archive/plan-done/021-T33-T33.md
- specs/483-process-ident-format/archive/tasks-done/017-T33-T33.md
- specs/449-rust-codebase/archive/tasks-done/001-T001-T147.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/001-T01-T88.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/002-T89-T160.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/003-T161-T240.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/005-T301-T344.md
- specs/451-time-retro-and-efficiency/plan.md
- specs/451-time-retro-and-efficiency/spec.md
- specs/451-time-retro-and-efficiency/research.md
- specs/467-guard-hook-correctness/tasks-done.md
- specs/470-builder-throughput/tasks-done.md
- specs/164-guards-that-correct/spec.md
- specs/164-guards-that-correct/research.md
- specs/164-guards-that-correct/request.md
- specs/165-three-rulings/spec.md
- specs/165-three-rulings/request.md
- specs/212-guards-that-do-the-right-thing/spec.md
- specs/295-hook-misfires-and-silent-stalls/spec.md

## Q1
kind: scenario
question: A session runs, as a foreground Bash call, `make static & until test -f x; do sleep 5; done  # POLL_OK: the file is external`. What does the no-poll guard do, would running the same call with run_in_background: true change that, and what should the session do instead?
answer: It is refused as a run the harness cannot track: a make (or cargo) job put in the background with a lone `&` that no `wait` covers. This check runs first, before any escape is read, so POLL_OK (or CRON_OK) is no way past it, and run_in_background is no exemption either, since a `&` inside a backgrounded call still returns before its job ends. Instead, run the make itself as the Bash call with run_in_background: true and act on its completion notice; or keep the job in the call with a covering `wait` (same shell, unconditional, not backgrounded; bare `wait`, `wait $!` with no other `&` between, or `wait %N` naming it). The escape is DETACH_OK="<reason>".
source: rust/guard/command_rules/src/guards/no_poll_hooks.rs, the exit at lines 180-181 (`detach` called first in `judge`) and its refusal at lines 289-291 (`detach_refusal`, lines 691-702); task 451 T15 (plan D12, FR-008); pinned in tests.rs lines 334-338.

## Q2
kind: scenario
question: Two variants of a backgrounded make: (a) `make static & P=$!; wait $P` and (b) `make static & disown -h; wait`. Each does in fact wait for the make in bash. Does the guard let either through, and why?
answer: Both are refused. (a) A wait on a saved pid is not one of the three covering forms (bare `wait`, `wait $!` with no other `&` between, `wait %N`), so the job counts as uncovered (detached-amp); rewrite it as `wait $!` or bare `wait`, or carry DETACH_OK. (b) Any `disown` after a make or cargo job's `&` is refused (detached-disown) whatever `wait` follows: a disowned job usually leaves the job table so no wait covers it, and although `disown -h` alone keeps it in the table, FR-008 names `disown` without exception, and the guard does not work out which job a disown names.
source: rust/guard/command_rules/src/guards/no_poll_hooks.rs, `detached` lines 326-337 (detached-disown at 328-332, detached-amp at 334-336) and `covers` lines 681-688; task 451 T15 (plan D12); pinned in tests.rs lines 248 and 256.

## Q3
kind: scenario
question: The main session (a payload with no agent_id) backgrounds `until grep -q DONE /tmp/a.log; do sleep 480; done`. What happens? What if the sleep were 60, or `sleep $N` with N set nowhere in the command, or if the same loop came from a builder subagent?
answer: The 480 s loop is refused: on the file-watching path (and on the POLL_OK path) a main-session loop whose longest `sleep` is over POLL_CHECK_S (60 s) is refused, naming the same loop with every sleep at 60 s; SLOW_POLL_OK="<reason>" escapes. `sleep 60` (exactly at the knob) passes the pace check and the file wait is made safe as usual. A sleep whose length cannot be read (a variable the command never sets, an arithmetic, a substitution) is judged endless and refused. A subagent (payload carrying agent_id) is not held to the pace rule at all.
source: rust/guard/command_rules/src/guards/no_poll_hooks/pace.rs, `slow_poll` lines 50-52 (the agent_id exemption), 53 (over the knob) and the refusal at lines 70-75, the knob POLL_CHECK_S at line 45, unreadable lengths judged infinite at line 178; called from no_poll_hooks.rs lines 224 and 252; task 451 T16 (plan D13, FR-008); pinned in tests.rs lines 512-577.

## Q4
kind: scenario
question: A session waits on a remote queue with `while pgrep -f "x y"; do sleep 5; done  # POLL_OK: the remote queue`. POLL_OK carries a reason of two words or more. Does the escape mean the command runs exactly as written?
answer: No. POLL_OK permits the wait but does not fix it: the literal pgrep -f pattern, which would match the searching shell's own command line and never end, is bracketed (a wait on a make run is scoped to this tree via `l7r-gate.sh own-make <target>` instead), and a 90-minute ceiling is added to the loop (past it it prints WAIT TIMED OUT and exits 4). A pattern that still matches the command's own text after every correction is refused. If it came from the main session with a sleep over 60 s it would also meet the pace refusal.
source: rust/guard/command_rules/src/guards/no_poll_hooks.rs, the POLL_OK branch lines 223-241: `bracket_self_match` at line 235 (lines 765-791, self-match refusal at 774-776) and `add_ceiling` at lines 238-240; ported by 449 T009, the rule from the GM's 2026-09-08 ruling (commit 7cb721e11f) and the ceiling from 2026-09-30 (commit 535223b811); pinned in tests.rs `poll_ok_stands_aside_and_still_brackets_and_ceils`.

## Q5
kind: scenario
question: Without any escape, a session runs in the foreground (a) `until grep -q x /tmp/a.log; do sleep 5; done` and (b) `until curl -sf https://h/x; do sleep 5; done`. What does the guard do with each?
answer: (a) A loop whose condition reads a file is the one permitted wait: it is not refused but rewritten - backgrounded (run_in_background set to true, its output arriving as a completion notice), given a proof-of-life check (writer-alive.sh on the watched file) and a 90-minute ceiling. (b) A loop on anything else (a network call, a process) is a busy-wait and is refused, told to run the work with run_in_background and act on its completion notification, or for external state the harness cannot see to put POLL_OK="<what you are waiting for, two words or more>" in the command.
source: rust/guard/command_rules/src/guards/no_poll_hooks.rs, lines 251-252 (`file_watching_loop` -> `file_wait`, lines 706-737) and the busy-wait refusal at lines 254-258 (`block`, lines 741-748); the 449 T009 port of features 165 FR-002 and 212 FR-004; pinned in tests.rs `a_file_wait_is_made_safe_rather_than_refused`.

## Q6
kind: scenario
question: A session backgrounds `while true; do date; sleep 1800; done  # POLL_OK="every 30 minutes"` to give the GM a progress report every half hour. What does the guard do, and what happens if it instead writes `# CRON_OK: a one-off watch` with a 60 s sleep?
answer: A backgrounded periodic report is refused (POLL_OK does not stand it aside; the CRON_OK check runs first) with the exact CronCreate call for the same period - here cron "*/30 * * * *", recurring, its prompt "every 30 minutes: check the state once and report it" - since a cron keeps its schedule across a usage-limit window where a backgrounded watcher loses it. CRON_OK with a reason only stands the periodic-report refusal aside; the loop then falls through to the other rules, and a sleep loop that is not a file wait is still refused as a busy-wait. An event-driven wait (a file watch) is never caught by the periodic rule.
source: rust/guard/command_rules/src/guards/no_poll_hooks.rs, the backgrounded branch lines 189-213 (CRON_OK escape at 190-202, the periodic refusal at 204-212, `periodic_refusal` lines 793-801), then the busy-wait exit at lines 254-258; feature 295 FR-006 (spec item 5, User Story 5), ported by 449 T009; pinned in tests.rs `a_periodic_report_goes_to_a_cron` lines 170-190.

## Q7
kind: history
question: Why is "don't poll a backgrounded command" enforced by a hook rather than left as a written rule, and what was the original incident?
answer: A transcript profile of a 31-minute feature (2026-07-25) found the largest single cost was the session polling two gates that had already finished - about 35% of the wall clock - because its wait loop's `pgrep -f "make done"` matched its own shell, so the break never fired and each wait ran its full budget. Polling was never needed (a backgrounded Bash command notifies the session when it exits), and "background the final gate" was already documented: the session followed it and then blocked on the gate anyway. So it was made a control, not a rule: a PreToolUse hook refusing sleep loops, literal pgrep/pkill -f patterns and the disguised sleep forms, with POLL_OK for genuine external state.
source: commit 638b972aaf (2026-07-25), "make 'never poll a backgrounded command' a control, not a rule"; ported to Rust by 449 T009.

## Q8
kind: history
question: A session proposes simply exempting any sleep loop run with run_in_background: true from the busy-wait rule, since a backgrounded wait costs no turns. Has this been weighed, and what was decided?
answer: Yes - it was option A of feature 164's question to the GM (164 itself declined to change what the guard forbids on its own judgment) and the GM declined it as usable for a general bypass: a session could set the flag purely to get past the guard. He took option C instead: permit a sleep loop only when it is backgrounded AND its condition reads a file (the detached-run shape and nothing else), with no command substitution, pipeline or output redirection (an output redirect would make any condition a bypass). When feature 212 later widened what counts as a file-reading condition and backgrounded foreground file waits, it stated explicitly that the "permit whenever backgrounded" rule stays declined and the boundary does not move.
source: specs/164-guards-that-correct/research.md R5 (options A, B, C) and spec.md FR-002; specs/165-three-rulings/request.md item 2 and spec.md FR-002; specs/212-guards-that-do-the-right-thing/spec.md FR-004 and D4.

## Q9
kind: history
question: Why does a wait escaped with POLL_OK still get its pgrep pattern bracketed, and why is a wait on a make run scoped to the session's own tree rather than just bracketed?
answer: POLL_OK used to skip the self-match correction; an escaped waiter on a detached page-check carried a literal `pgrep -f`, matched its own shell and looped for hours on a gate that finished in 7 s, so the GM ruled (2026-09-08) that the escape permits the wait but does not skip the fix. A bracketed pattern like "[m]ake done" still matched other clones' gates across the host and held a waiter six hours past its own (failed) gate, so make waits were scoped to the asking tree with own-make (GM 2026-09-28). Neither was recorded by a feature.
source: commits 7cb721e11f (GM 2026-09-08) and 937960da3b (approved by the GM 2026-09-28, the commit's message its one record); the reasons also kept in no_poll_hooks.rs comment lines 810-815 and the ESCAPED_BRACKET / SCOPED texts.

## Q10
kind: history
question: Why did feature 451 add the detached-run refusal (DETACH_OK) to this guard, and why is the saved-pid form `P=$!; ...; wait $P` refused rather than followed?
answer: A make run put in the background inside a Bash call outlives the call so nothing tracks its end (T225's `make static &` sat untracked; R4 counted the session's detached make/cargo runs). The refusal names run_in_background. A wait that covers the job is accepted in three forms; following a pid assignment to `wait $P` was priced and not taken: more parsing for one observed run (one of five tracked runs re-read), and the plan review's fix named the three forms - so that run is written `wait $!` or bare `wait`, or carries DETACH_OK. `nohup`/`setsid`/`disown` are read only at a command position, since a mention (a `setsid` word in a for list) was a false hit.
source: 451 T15; specs/451-time-retro-and-efficiency/plan.md D12; research.md R4; spec.md FR-008.

## Q11
kind: history
question: Why does the slow-wait (pace) rule exist, why does it hold only the main session, and what is its 60 s figure based on - may a later session change it?
answer: Feature 451 found the main session's waits on an agent's output (POLL_OK-escaped backgrounded loops) slept for many minutes between checks before declaring the agent idle, so an agent gone idle sat unnoticed for minutes; these were the main session's waits on an agent waiting on its own background work, so the rule binds a payload with no agent_id and a builder subagent is not held to it. 60 s (POLL_CHECK_S) is a GUESS - the spec's knob, not a measured target - to be retuned from the waits FR-004's data records; SLOW_POLL_OK escapes a single case.
source: 451 T16; specs/451-time-retro-and-efficiency/plan.md D13, research.md R5, spec.md FR-008; pace.rs lines 41-45.
